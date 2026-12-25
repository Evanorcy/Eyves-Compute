// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/server/server.go:645-692`
// (`adminPathPlaceholder`, `adminNoncePlaceholder`, `serveSPAIndex`) and the four
// assertions of `backend/internal/server/spa_root_test.go` (Apache-2.0). See NOTICE.

//! SPA entry page: the only place where the built frontend and the running config meet.
//!
//! Contract **F-1**, and the reason the Rust backend can be swapped underneath the
//! existing React UI without rebuilding it. `frontend/index.html` ships two literals:
//!
//! ```text
//! <script nonce="__EYVES_ADMIN_NONCE__">window.__EYVES_ADMIN_PATH__ = "__EYVES_ADMIN_PATH_VALUE__";</script>
//! ```
//!
//! If either survives into the response the UI silently degrades: `panelPath.ts` treats an
//! unreplaced placeholder as "dev mode / default root" and mounts the admin routes at `/`,
//! which is exactly the regression `spa_root_test.go` was written for (the static handler
//! used to serve the raw file for directories, including `/`).
//!
//! The function here is pure — the nonce is a parameter — so the four upstream assertions
//! run without an HTTP server, a filesystem or a config global.

use crate::admin_path::admin_path_for_request;

/// `adminPathPlaceholder` (`server.go:647`). Deliberately *not* the JS global's name
/// (`__EYVES_ADMIN_PATH__`), or the replacement would eat the variable too.
pub const ADMIN_PATH_PLACEHOLDER: &str = "__EYVES_ADMIN_PATH_VALUE__";

/// `adminNoncePlaceholder` (`server.go:653`).
pub const ADMIN_NONCE_PLACEHOLDER: &str = "__EYVES_ADMIN_NONCE__";

/// What `serveSPAIndex` must hand back: body plus the headers it sets itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaIndex {
    pub body: String,
    /// `text/html; charset=utf-8`, always.
    pub content_type: &'static str,
    /// `no-store`, always: the body differs per request path, so caching one path would
    /// leak the admin entry to another.
    pub cache_control: &'static str,
    /// The CSP after the nonce has been folded into `script-src 'self'`.
    pub csp: Option<String>,
}

/// `serveSPAIndex` (`server.go:660-692`).
///
/// * `raw` — the embedded `index.html`.
/// * `request_path` — `r.URL.Path` of the incoming request.
/// * `configured_admin_path` — already normalised ([`crate::admin_path::normalize_admin_path`]).
/// * `nonce` — per-response value. Empty means "no nonce available": the placeholder is
///   then *removed* rather than left in place, because a literal
///   `__EYVES_ADMIN_NONCE__` in a `nonce` attribute is a nonce the browser will never
///   match, i.e. the script is blocked anyway — and leaving it would break the
///   "placeholder must not survive" assertion.
/// * `csp` — the value already written to the response header, if any.
pub fn serve_spa_index(
    raw: &str,
    request_path: &str,
    configured_admin_path: &str,
    nonce: &str,
    csp: Option<&str>,
) -> SpaIndex {
    let injected = admin_path_for_request(request_path, configured_admin_path);
    let mut body = raw.replace(ADMIN_PATH_PLACEHOLDER, &injected);

    let mut out_csp = csp.map(str::to_string);
    if body.contains(ADMIN_NONCE_PLACEHOLDER) {
        if nonce.is_empty() {
            body = body.replace(&format!("nonce=\"{ADMIN_NONCE_PLACEHOLDER}\""), "");
            body = body.replace(ADMIN_NONCE_PLACEHOLDER, "");
        } else {
            body = body.replace(ADMIN_NONCE_PLACEHOLDER, nonce);
            // Only the first occurrence is rewritten, exactly like upstream's
            // `strings.Replace(csp, "script-src 'self'", …, 1)`.
            if let Some(policy) = out_csp.as_mut()
                && let Some(at) = policy.find("script-src 'self'")
            {
                let head = &policy[..at + "script-src 'self'".len()];
                let tail = &policy[at + "script-src 'self'".len()..];
                *policy = format!("{head} 'nonce-{nonce}'{tail}");
            }
        }
    }

    SpaIndex {
        body,
        content_type: "text/html; charset=utf-8",
        cache_control: "no-store",
        csp: out_csp,
    }
}

/// A per-response CSP nonce: 128 bits of entropy, hex-encoded so it is always a valid
/// CSP source token.
///
/// # Divergence (RA-21)
/// Upstream uses `base64.StdEncoding` of 16 random bytes (`server.go:679`). Same entropy,
/// and base64 can emit `+` and `/`, which are legal in a nonce but awkward in headers.
/// Hex avoids that and reuses the one CSP-safe alphabet already available in
/// `eyves-core::ids::random_hex`.
pub fn random_nonce() -> String {
    // 16 bytes → 32 hex chars. `random_hex` only fails if the CSPRNG is broken, in which
    // case a panel that serves an admin entry is the least of the operator's problems;
    // fall back to a value that makes the inline script fail closed (no nonce match).
    eyves_core::ids::random_hex(16).unwrap_or_default()
}

/// The static-file decision from `server.go:625-641`: a **directory** must never be
/// served by the file server, because that path bypasses injection.
///
/// `path_is_dir` is what the caller learned from `stat`; `is_asset_path` marks a real
/// hashed asset (`/assets/index-abc123.js`), which is safe to serve raw.
pub fn must_serve_spa_index(path: &str, path_is_dir: bool, is_asset_path: bool) -> bool {
    if path == "/" || path.is_empty() {
        return true;
    }
    if path_is_dir {
        return true;
    }
    !is_asset_path && !path.contains('.')
}

/// `setSecurityHeaders` (`server.go:103-115`), byte for byte.
///
/// Turnstile needs `challenges.cloudflare.com` in script/frame/connect; `style-src` keeps
/// `'unsafe-inline'` because the frontend injects style tags.
///
/// This is the value before any nonce is folded in — [`serve_spa_index`] rewrites the
/// *first* `script-src 'self'` in it, so the constant must keep that exact spelling.
pub const DEFAULT_CSP: &str = "default-src 'self'; script-src 'self' https://challenges.cloudflare.com; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:; connect-src 'self' ws: wss: https://challenges.cloudflare.com; frame-src https://challenges.cloudflare.com; worker-src 'self' blob:; frame-ancestors 'none'; base-uri 'self'; form-action 'self'; object-src 'none'";

/// The five headers `setSecurityHeaders` writes, in the order it writes them — a response
/// that sets them in another order is still correct HTTP, but the diff against upstream
/// then stops being reviewable.
pub const SECURITY_HEADERS: &[(&str, &str)] = &[
    ("X-Content-Type-Options", "nosniff"),
    ("X-Frame-Options", "DENY"),
    ("Referrer-Policy", "no-referrer"),
    ("Content-Security-Policy", DEFAULT_CSP),
    ("Strict-Transport-Security", "max-age=31536000; includeSubDomains"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admin_path::DEFAULT_ADMIN_PATH;

    /// The fixture from `spa_root_test.go:19-21`, unchanged.
    const INDEX: &str = r#"<!DOCTYPE html><html><head>
<script nonce="__EYVES_ADMIN_NONCE__">window.__EYVES_ADMIN_PATH__ = "__EYVES_ADMIN_PATH_VALUE__";</script>
</head><body><div id="root"></div></body></html>"#;

    fn served(path: &str, configured: &str) -> SpaIndex {
        serve_spa_index(INDEX, path, configured, "NONCE123", Some(DEFAULT_CSP))
    }

    // --- the four upstream assertions, one test each -------------------------------

    #[test]
    fn spa_1_admin_path_request_gets_the_real_path_and_a_nonce() {
        let r = served("/admin-x", "/admin-x");
        assert!(r.body.contains(r#"window.__EYVES_ADMIN_PATH__ = "/admin-x";"#), "{}", r.body);
        assert!(!r.body.contains(ADMIN_PATH_PLACEHOLDER));
        assert!(!r.body.contains(ADMIN_NONCE_PLACEHOLDER));
        assert!(r.body.contains(r#"nonce="NONCE123""#), "{}", r.body);
        let csp = r.csp.clone().unwrap_or_default();
        assert!(csp.contains("'nonce-NONCE123'"), "{csp}");
        // body nonce and CSP nonce must agree, or the browser blocks the script.
        let nonce_in_body = nonce_attribute(&r.body);
        assert_eq!(nonce_in_body.as_deref(), Some("NONCE123"));
        assert!(csp.contains(&format!("'nonce-{}'", nonce_in_body.unwrap_or_default())));
    }

    #[test]
    fn spa_2_root_never_leaks_the_raw_placeholder() {
        // This is the regression the Go test exists for: "/" used to be served by
        // http.FileServer and returned the unreplaced file.
        let r = served("/", "/admin-x");
        assert!(!r.body.contains(ADMIN_PATH_PLACEHOLDER), "root served raw index.html: {}", r.body);
        assert!(r.body.contains(r#"window.__EYVES_ADMIN_PATH__ = """#), "{}", r.body);
        assert!(!r.body.contains(ADMIN_NONCE_PLACEHOLDER));
        assert!(r.csp.clone().unwrap_or_default().contains("'nonce-NONCE123'"));
    }

    #[test]
    fn spa_3_other_routes_get_an_empty_admin_path() {
        for path in ["/user", "/login"] {
            let r = served(path, "/admin-x");
            assert!(r.body.contains(r#"window.__EYVES_ADMIN_PATH__ = """#), "{path}: {}", r.body);
        }
        // Default deployment: admin lives at "/", so every route sees "/".
        let r = served("/login", DEFAULT_ADMIN_PATH);
        assert!(r.body.contains(r#"window.__EYVES_ADMIN_PATH__ = "/""#), "{}", r.body);
    }

    #[test]
    fn spa_4_static_assets_are_served_raw() {
        assert!(!must_serve_spa_index("/favicon.svg", false, false));
        assert!(!must_serve_spa_index("/assets/index-3f9a.js", false, true));
        assert!(must_serve_spa_index("/", true, false));
        assert!(must_serve_spa_index("/user", false, false), "no extension = SPA route");
        assert!(must_serve_spa_index("/admin-x", false, false));
    }

    // --- header contract ----------------------------------------------------------

    #[test]
    fn injection_headers_match_upstream() {
        let r = served("/admin-x", "/admin-x");
        assert_eq!(r.content_type, "text/html; charset=utf-8");
        assert_eq!(r.cache_control, "no-store");
    }

    #[test]
    fn csp_rewrite_touches_only_the_first_script_src() {
        let two = "script-src 'self' a; x; script-src 'self' b";
        let r = serve_spa_index(INDEX, "/admin-x", "/admin-x", "N", Some(two));
        assert_eq!(r.csp.as_deref(), Some("script-src 'self' 'nonce-N' a; x; script-src 'self' b"));
    }

    #[test]
    fn missing_nonce_fails_closed_instead_of_publishing_the_placeholder() {
        let r = serve_spa_index(INDEX, "/admin-x", "/admin-x", "", Some(DEFAULT_CSP));
        assert!(!r.body.contains(ADMIN_NONCE_PLACEHOLDER), "{}", r.body);
        assert!(!r.body.contains("nonce=\"\""), "empty nonce attribute would still be a nonce: {}", r.body);
        assert!(r.csp.as_deref().unwrap_or_default().contains("script-src 'self' https://"));
        assert!(!r.csp.as_deref().unwrap_or_default().contains("'nonce-'"));
    }

    #[test]
    fn index_without_a_nonce_placeholder_is_returned_untouched() {
        let raw = "<html><body><div id=\"root\"></div></body></html>";
        let r = serve_spa_index(raw, "/admin-x", "/admin-x", "N", Some(DEFAULT_CSP));
        assert_eq!(r.body, raw);
        // No nonce in the document ⇒ no reason to widen the CSP.
        assert_eq!(r.csp.as_deref(), Some(DEFAULT_CSP));
    }

    #[test]
    fn nonce_is_long_and_hex() {
        let a = random_nonce();
        let b = random_nonce();
        assert_eq!(a.len(), 32, "{a}");
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()), "{a}");
        assert_ne!(a, b, "two nonces must differ");
    }

    #[test]
    fn security_headers_are_the_upstream_set_in_order() {
        let keys: Vec<&str> = SECURITY_HEADERS.iter().map(|(k, _)| *k).collect();
        assert_eq!(
            keys,
            [
                "X-Content-Type-Options",
                "X-Frame-Options",
                "Referrer-Policy",
                "Content-Security-Policy",
                "Strict-Transport-Security"
            ]
        );
        assert_eq!(
            SECURITY_HEADERS.iter().find(|(k, _)| *k == "X-Frame-Options").map(|(_, v)| *v),
            Some("DENY")
        );
        // The standalone constant and the table entry must not drift apart, otherwise the
        // nonce rewrite is applied to a CSP that is never sent.
        assert_eq!(
            SECURITY_HEADERS.iter().find(|(k, _)| *k == "Content-Security-Policy").map(|(_, v)| *v),
            Some(DEFAULT_CSP)
        );
        assert!(DEFAULT_CSP.contains("script-src 'self' "), "nonce rewrite anchors on this");
        // The default admin path must be the documented "/" or F-1 injection changes meaning.
        assert_eq!(DEFAULT_ADMIN_PATH, "/");
    }

    fn nonce_attribute(body: &str) -> Option<String> {
        let at = body.find("nonce=\"")? + "nonce=\"".len();
        let rest = &body[at..];
        let end = rest.find('"')?;
        Some(rest[..end].to_string())
    }
}
