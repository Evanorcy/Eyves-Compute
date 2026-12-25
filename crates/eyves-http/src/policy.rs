// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/server/server.go:693-719,734-815,879-899,904,1010-1019`
// (`recoverPanicMiddleware`, `limitRequestBody`, `gzipMiddleware`, `isHashedAsset`,
// `shouldCompressPath`, `apiRateLimitMiddleware`, `agentGatewayHandler`, the `http.Server`
// timeouts) and `backend/internal/server/access_policy.go:11-44` (`panelAccessMiddleware`)
// (Apache-2.0). See NOTICE.

//! Edge policy: what wraps a request, in which order, and how much of it is allowed.
//!
//! Everything here is a **decision function over data**, not middleware. RS-07 will attach
//! these to axum layers; having the rules as pure functions means the contract is testable
//! without a socket, and the order is written down once instead of being re-derived from a
//! nesting of `.layer()` calls at review time (**RA-13**).
//!
//! Two upstream habits are preserved deliberately because callers depend on them:
//!
//! * two error bodies are hand-written literals rather than envelopes
//!   ([`eyves_core::PANIC_BODY`], [`eyves_core::RATE_LIMIT_BODY`]) and both go out through
//!   the equivalent of Go's `http.Error`, i.e. `Content-Type: text/plain; charset=utf-8`
//!   with a JSON body;
//! * body limits are matched with a raw string prefix, so `/api/isos/upload-2` inherits the
//!   20 GiB budget. Kept as-is so the port cannot break an upload that works today.

use std::time::Duration;

/// The layers of a request, outermost first — the order Go nests them in (`server.go:1010`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// `recoverPanicMiddleware`: must be outermost, otherwise a panic in a lower layer
    /// kills the connection instead of producing a 500.
    RecoverPanic,
    /// `limitRequestBody`: before any layer that could read the body.
    LimitRequestBody,
    /// `panelAccessMiddleware`: source-IP allow/deny. Not applied to the agent gateway.
    PanelAccess,
    /// `apiRateLimitMiddleware`: `/api/v1/` only.
    ApiRateLimit,
    /// `gzipMiddleware`: also sets the immutable cache header on hashed assets.
    Gzip,
    /// `http.ServeMux` / the axum `Router`.
    Router,
}

/// The panel chain (`server.go:1010`).
///
/// `corsMiddleware` is **not** in this list: upstream applies it per route
/// (`mux.HandleFunc("/api/login", corsMiddleware(...))`, and `RegisterAPIV2(mux,
/// corsMiddleware)`), which makes it the innermost wrapper and the place security headers
/// are written for API responses (`server.go:85`). The static catch-all calls
/// `setSecurityHeaders` itself (`server.go:616`) for the same reason.
pub const PANEL_CHAIN: &[Layer] = &[
    Layer::RecoverPanic,
    Layer::LimitRequestBody,
    Layer::PanelAccess,
    Layer::ApiRateLimit,
    Layer::Gzip,
    Layer::Router,
];

/// The node-facing gateway chain (`server.go:904`): no panel access policy.
///
/// The Go comment is the reason and is worth keeping in mind when RS-07 wires this:
/// `panelAccessMiddleware` would demand the random admin path / access code, and a node has
/// neither — it authenticates with a node token compared in constant time inside
/// `handleNodeHeartbeat`.
pub const AGENT_GATEWAY_CHAIN: &[Layer] =
    &[Layer::RecoverPanic, Layer::LimitRequestBody, Layer::Gzip, Layer::Router];

/// `maxBodyBytes` (`server.go:707`): 64 MiB.
pub const MAX_BODY_BYTES: u64 = 64 << 20;

/// `maxStreamingUpload` (`server.go:708`): 20 GiB of ISO plus 1 GiB of headroom.
pub const MAX_STREAMING_UPLOAD_BYTES: u64 = (20 << 30) + (1024 << 20);

/// The three prefixes exempt from the general limit (`server.go:712-714`).
///
/// `strings.HasPrefix`, not a segment match — see [`body_limit_for`].
pub const STREAMING_UPLOAD_PREFIXES: &[&str] =
    &["/api/isos/upload", "/api/v1/isos/upload", "/api/custom-images/upload"];

/// Which body limit applies to `path`.
pub fn body_limit_for(path: &str) -> u64 {
    if STREAMING_UPLOAD_PREFIXES.iter().any(|p| path.starts_with(p)) {
        MAX_STREAMING_UPLOAD_BYTES
    } else {
        MAX_BODY_BYTES
    }
}

/// `http.Server` timeouts (`server.go:1015-1018`), the H-7 baseline.
///
/// There is **no** write timeout on purpose: WebSSH / VNC / log streaming are long-lived
/// and a `WriteTimeout` would kill healthy sessions (Go comment at `:1012-1014`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerTimeouts {
    pub read_header: Duration,
    pub read: Duration,
    pub idle: Duration,
    pub max_header_bytes: u64,
}

pub const SERVER_TIMEOUTS: ServerTimeouts = ServerTimeouts {
    read_header: Duration::from_secs(15),
    read: Duration::from_secs(30),
    idle: Duration::from_secs(120),
    max_header_bytes: 1 << 20,
};

/// The 429 body written by `apiRateLimitMiddleware` (`server.go:891`).
///
/// Rate limiting covers `/api/v1/` **only** — `/api/instances` (the legacy spelling) is not
/// governed, which is why the v2 routes have their own quota helpers.
pub const RATE_LIMIT_PATH_PREFIX: &str = "/api/v1/";

/// Whether `apiRateLimitMiddleware` inspects this request at all (`server.go:882`).
pub fn rate_limit_applies(path: &str, enabled: bool, per_minute: u32) -> bool {
    enabled && per_minute > 0 && path.starts_with(RATE_LIMIT_PATH_PREFIX)
}

/// Paths whose response must never be gzipped: websocket upgrades and console relays
/// (`server.go:740-742`). Compressing them corrupts the protocol.
pub const NEVER_GZIP_PREFIXES: &[&str] =
    &["/api/ssh", "/api/vnc", "/api/console", "/api/v1/vnc", "/api/v1/ssh"];

/// `gzipMiddleware`'s first branch (`server.go:740`).
pub fn gzip_skipped_for_path(path: &str) -> bool {
    NEVER_GZIP_PREFIXES.iter().any(|p| path.starts_with(p))
}

/// `public, max-age=31536000, immutable` for content-hashed assets (`server.go:746`).
pub const CACHE_CONTROL_IMMUTABLE: &str = "public, max-age=31536000, immutable";

/// `isHashedAsset` (`server.go:776-784`) — including its two quirks, which decide real
/// cache behaviour and must not be "improved" by accident:
///
/// * the extension test is `Contains(base, ".js")`, so a hashed **`.json`** asset matches
///   too (`.json` contains `.js`);
/// * the only other requirement is a `-` anywhere in the basename, so
///   `strings/index-locales.json` is treated as content-hashed and cached for a year.
///
/// RS-14 regenerates filenames through Dioxus/Vite-style hashing, where every emitted asset
/// does carry a digest; this function is ported verbatim so the cache headers of an existing
/// deployment stay identical across the swap.
pub fn is_hashed_asset(path: &str) -> bool {
    let base = match path.rfind('/') {
        Some(at) => &path[at + 1..],
        None => path,
    };
    (base.contains(".js") || base.contains(".css")) && base.contains('-')
}

/// `shouldCompressPath` (`server.go:792-815`), by extension then by prefix.
pub fn should_compress_path(path: &str) -> bool {
    const TEXTUAL: &[&str] = &[
        ".html", ".js", ".css", ".json", ".svg", ".xml", ".txt", ".md", ".woff2", ".woff",
        ".ttf",
    ];
    let lower = path.to_lowercase();
    if TEXTUAL.iter().any(|suffix| lower.ends_with(suffix)) {
        return true;
    }
    // Every API response is JSON or HTML.
    if path.starts_with("/api/") {
        return true;
    }
    // The SPA fallback page: "/" and any extension-less route.
    path == "/" || !lower.contains('.')
}

/// `shouldCompressContentType` (`server.go:857-872`). `text/` and the explicit list;
/// everything else (png, jpg, zip, gz) is left alone.
pub fn should_compress_content_type(content_type: &str) -> bool {
    const HINTS: &[&str] = &[
        "text/",
        "application/json",
        "application/javascript",
        "application/x-javascript",
        "application/xml",
        "image/svg+xml",
        "font/ttf",
        "font/woff",
    ];
    HINTS.iter().any(|hint| content_type.contains(hint))
}

/// `gzipResponseWriter.WriteHeader` (`server.go:820-840`): when the stream is dropped, the
/// writer is set to nil and **never** closed — closing would emit the 23-byte empty gzip
/// frame, turning a `204` into `200 + application/x-gzip` plus trailing garbage.
///
/// `status` is the response status; returns `true` when `Content-Encoding: gzip` must be set
/// and `Content-Length` removed.
pub fn gzip_adopted(status: u16, content_type: &str, path: &str) -> bool {
    if status == 204 || status == 304 {
        return false;
    }
    should_compress_content_type(content_type) || should_compress_path(path)
}

/// What the static catch-all (`server.go:613-641`) does with a request that no `/api/*`
/// route matched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticAction {
    /// Unknown `/api/...` path: `http.NotFound` — plain text, **not** the JSON envelope.
    ApiNotFound,
    /// `serveSPAIndex`, with F-1 injection. Also the answer for any directory, including
    /// the root, which is the bug `spa_root_test.go` pins.
    SpaIndex,
    /// A real file: hand it to the static server untouched.
    ServeFile,
}

/// `open_ok` models `webFS.Open(path)` succeeding; `is_dir` models the following `Stat`.
pub fn static_action(path: &str, open_ok: bool, is_dir: bool) -> StaticAction {
    if path.starts_with("/api/") {
        return StaticAction::ApiNotFound;
    }
    if !open_ok || is_dir {
        return StaticAction::SpaIndex;
    }
    StaticAction::ServeFile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_1_panel_chain_is_the_go_nesting() {
        assert_eq!(
            PANEL_CHAIN,
            &[
                Layer::RecoverPanic,
                Layer::LimitRequestBody,
                Layer::PanelAccess,
                Layer::ApiRateLimit,
                Layer::Gzip,
                Layer::Router,
            ]
        );
        // Panic recovery first, body limit before anything that can read the body.
        assert_eq!(PANEL_CHAIN.first(), Some(&Layer::RecoverPanic));
        assert!(PANEL_CHAIN.contains(&Layer::LimitRequestBody) && PANEL_CHAIN.contains(&Layer::Router));
        let limit_at = PANEL_CHAIN.iter().position(|l| *l == Layer::LimitRequestBody);
        let router_at = PANEL_CHAIN.iter().position(|l| *l == Layer::Router);
        assert!(limit_at < router_at, "请求体限制必须先于路由");
    }

    #[test]
    fn policy_2_agent_gateway_chain_has_no_panel_access() {
        assert!(
            !AGENT_GATEWAY_CHAIN.contains(&Layer::PanelAccess),
            "节点没有浏览器会话，套用面板访问策略会把整个 agent 网关挡死"
        );
        assert_eq!(AGENT_GATEWAY_CHAIN.first(), Some(&Layer::RecoverPanic));
        assert!(AGENT_GATEWAY_CHAIN.contains(&Layer::Gzip));
    }

    #[test]
    fn policy_3_body_limits() {
        assert_eq!(MAX_BODY_BYTES, 67_108_864);
        assert_eq!(MAX_STREAMING_UPLOAD_BYTES, 22_548_578_304);
        assert!(MAX_STREAMING_UPLOAD_BYTES > MAX_BODY_BYTES * 300);
        for p in [
            "/api/isos/upload",
            "/api/isos/upload/",
            "/api/v1/isos/upload",
            "/api/custom-images/upload",
        ] {
            assert_eq!(body_limit_for(p), MAX_STREAMING_UPLOAD_BYTES, "{p}");
        }
        // A prefix match, not a segment match — faithful to `strings.HasPrefix`.
        assert_eq!(body_limit_for("/api/isos/upload-2"), MAX_STREAMING_UPLOAD_BYTES);
        assert_eq!(body_limit_for("/api/isos"), MAX_BODY_BYTES);
        assert_eq!(body_limit_for("/api/instances"), MAX_BODY_BYTES);
        assert_eq!(body_limit_for("/api/v2/instances"), MAX_BODY_BYTES);
    }

    #[test]
    fn policy_4_server_timeouts_have_no_write_timeout() {
        assert_eq!(SERVER_TIMEOUTS.read_header, Duration::from_secs(15));
        assert_eq!(SERVER_TIMEOUTS.read, Duration::from_secs(30));
        assert_eq!(SERVER_TIMEOUTS.idle, Duration::from_secs(120));
        assert_eq!(SERVER_TIMEOUTS.max_header_bytes, 1_048_576);
        // H-7: Slowloris defence without killing WebSSH/VNC sessions.
        assert!(SERVER_TIMEOUTS.read > SERVER_TIMEOUTS.read_header);
    }

    #[test]
    fn policy_5_rate_limit_only_covers_api_v1() {
        assert!(rate_limit_applies("/api/v1/instances", true, 60));
        assert!(!rate_limit_applies("/api/instances", true, 60), "legacy spelling is exempt");
        assert!(!rate_limit_applies("/api/v1/instances", false, 60), "开关关闭 = 现状不变");
        assert!(!rate_limit_applies("/api/v1/instances", true, 0));
        assert!(!rate_limit_applies("/api/v1", true, 60), "需要斜杠，/api/v1 本身不算");
    }

    #[test]
    fn policy_6_streams_that_must_not_be_compressed() {
        for p in ["/api/ssh", "/api/ssh/term", "/api/vnc", "/api/console", "/api/v1/vnc", "/api/v1/ssh"] {
            assert!(gzip_skipped_for_path(p), "{p}");
        }
        assert!(!gzip_skipped_for_path("/api/instances"));
        // `strings.HasPrefix` again: a hypothetical `/api/sshd` route would be skipped too.
        assert!(gzip_skipped_for_path("/api/sshd"));
    }

    #[test]
    fn policy_7_hashed_asset_detection_keeps_the_upstream_quirks() {
        assert!(is_hashed_asset("/assets/index-3f9a2b.js"));
        assert!(is_hashed_asset("/assets/index-3f9a2b.css"));
        assert_eq!(CACHE_CONTROL_IMMUTABLE, "public, max-age=31536000, immutable");
        // `.json` contains `.js`: quoted from `server.go:782`.
        assert!(is_hashed_asset("/assets/locales-zh.json"));
        // No dash ⇒ no digest ⇒ must not be cached immutably.
        assert!(!is_hashed_asset("/assets/index.js"));
        assert!(!is_hashed_asset("/assets/app.png"));
    }

    #[test]
    fn policy_8_compressibility_decisions() {
        assert!(should_compress_path("/index.html"));
        assert!(should_compress_path("/API/Whatever.JSON"));
        assert!(should_compress_path("/api/instances"), "any /api/ response");
        assert!(should_compress_path("/"), "SPA fallback page");
        assert!(should_compress_path("/user/instances"), "extension-less route");
        assert!(!should_compress_path("/assets/app.png"));
        assert!(should_compress_content_type("application/json; charset=utf-8"));
        assert!(should_compress_content_type("text/html; charset=utf-8"));
        assert!(!should_compress_content_type("image/png"));
        assert!(!should_compress_content_type("application/zip"));
    }

    #[test]
    fn policy_9_empty_gzip_frame_is_never_written() {
        // 204/304 must stay byte-free; the Go code nils the writer instead of closing it.
        assert!(!gzip_adopted(204, "application/json", "/api/v2/x"));
        assert!(!gzip_adopted(304, "application/json", "/api/v2/x"));
        assert!(gzip_adopted(200, "application/json", "/api/v2/x"));
        assert!(gzip_adopted(200, "image/png", "/index.html"), "path alone is enough");
        assert!(!gzip_adopted(200, "image/png", "/assets/app.png"));
    }

    #[test]
    fn policy_10_static_catch_all_decisions() {
        // Unknown API paths reach the `/` handler and get a text 404, not the envelope.
        assert_eq!(static_action("/api/does-not-exist", false, false), StaticAction::ApiNotFound);
        // The regression `spa_root_test.go` exists for.
        assert_eq!(static_action("/", true, true), StaticAction::SpaIndex);
        assert_eq!(static_action("/admin-x", true, true), StaticAction::SpaIndex);
        // Unopenable path ⇒ SPA fallback.
        assert_eq!(static_action("/user/instances", false, false), StaticAction::SpaIndex);
        // A real file is served raw.
        assert_eq!(static_action("/assets/index-3f9a.js", true, false), StaticAction::ServeFile);
        assert_eq!(static_action("/favicon.svg", true, false), StaticAction::ServeFile);
    }
}
