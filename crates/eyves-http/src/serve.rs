// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/server/server.go:1094-1160`
// (`serveHTTPToHTTPSRedirect`, `httpToHTTPSRedirectHandler`, `sslEnabled`),
// `backend/internal/server/access_policy.go` (the refusal shape) and Go 1.26.11
// `net/http.Redirect`/`RedirectHandler`/`http.Error`/`hexEscapeNonASCII` (Apache-2.0). See NOTICE.

//! RS-07c, parts 3-5: what the edge writes when it redirects, refuses, or refuses to start.
//!
//! Three small response shapes, all of them reachable without a database, a session, or a container,
//! and therefore all of them things an operator judges a port on:
//!
//! * the HTTP→HTTPS 301 (`server.go:1105-1125`) — the only absolute `Location` the panel writes, built
//!   by concatenating a **client header** into a URL;
//! * the panel-access refusal (`access_policy.go`) — two shapes, not one, picked by a literal
//!   `/api/` prefix test on the *decoded* path;
//! * `sslEnabled`'s three states (`server.go:1141`) — the gate that decides whether a misconfigured
//!   panel starts in plaintext or fails loudly.
//!
//! Pinned by `tests/https_redirect.csv` (1,440 rows), `tests/denial_shape.csv` (85 rows),
//! `tests/json_string.csv` (26 rows) and `tests/ssl_state.csv` (17 rows), each produced by calling the
//! real Go function.

use std::time::Duration;

use eyves_core::gourl::net_split_host_port;

use crate::policy::ServerTimeouts;

/// `net/http`'s `hexEscapeNonASCII`: percent-encode every byte at or above 0x80 with **lower-case** hex.
///
/// This is the last thing before the `Location` header goes out, and it runs on the finished string —
/// query included, which `gourl::escape_path` never reaches, because `URL.String` appends `RawQuery`
/// verbatim. So `?a=日本` leaves as `?a=%e6%97%a5%e6%9c%ac` while an already-escaped `%FF` stays `%FF`:
/// ASCII is untouched. Both cases are fixtures (`tests/adapter_target.csv`).
pub fn hex_escape_non_ascii(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for byte in s {
        if byte.is_ascii() {
            out.push(*byte);
        } else {
            out.push(b'%');
            out.push(LOWER_HEX[usize::from(byte >> 4)]);
            out.push(LOWER_HEX[usize::from(byte & 0x0f)]);
        }
    }
    out
}

/// The text-shaped convenience wrapper over [`hex_escape_non_ascii`].
pub fn hex_escape_non_ascii_str(s: &str) -> String {
    hex_escape_non_ascii(s.as_bytes()).into_iter().map(char::from).collect()
}

const LOWER_HEX: &[u8; 16] = b"0123456789abcdef";

/// `net/http`'s `htmlReplacer`, applied to the redirect body's `href`.
///
/// The entities are the numeric ones Go's table uses, in Go's order, and the comment in `server.go`
/// explains why `&#34;`/`&#39;` rather than `&quot;`/`&apos;`: the first is shorter, the second was not
/// in HTML before HTML5.
pub fn html_escape(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for byte in s {
        match byte {
            b'&' => out.extend_from_slice(b"&amp;"),
            b'<' => out.extend_from_slice(b"&lt;"),
            b'>' => out.extend_from_slice(b"&gt;"),
            b'"' => out.extend_from_slice(b"&#34;"),
            b'\'' => out.extend_from_slice(b"&#39;"),
            _ => out.push(*byte),
        }
    }
    out
}

/// `http.StatusText`, for the codes this edge can put in a redirect.
///
/// Deliberately not exhaustive: an unmapped code returns `None`, and `redirect` then writes no body at
/// all rather than inventing one — a wrong `StatusText` would be a frozen string nobody checks.
pub fn status_text(status: u16) -> Option<&'static str> {
    match status {
        301 => Some("Moved Permanently"),
        302 => Some("Found"),
        307 => Some("Temporary Redirect"),
        308 => Some("Permanent Redirect"),
        403 => Some("Forbidden"),
        404 => Some("Not Found"),
        _ => None,
    }
}

/// The complete response `http.Redirect` writes for one target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redirect {
    /// `StatusMovedPermanently` for the HTTPS redirect, `StatusTemporaryRedirect` for the mux.
    pub status: u16,
    /// `Location`: the target after [`hex_escape_non_ascii`].
    pub location: Vec<u8>,
    /// `Some` only for `GET`/`HEAD`; Go skips the whole `Content-Type` for other methods.
    pub content_type: Option<&'static str>,
    /// The HTML body, `GET` only.
    pub body: Vec<u8>,
}

/// `net/http.Redirect(w, r, target, status)`, for the case where `w`'s header map is still empty.
///
/// That precondition holds at both call sites: `httpToHTTPSRedirectHandler` writes nothing first, and
/// `ServeMux`'s `RedirectHandler` is reached before any handler runs. It matters because Go checks
/// `_, hadCT := h["Content-Type"]` and *skips both the header and the body* when the caller already set
/// one — a port that always writes the HTML would put a body on a `POST` response.
///
/// `target` is the argument Go was handed, **not** the header value: the header goes through
/// [`hex_escape_non_ascii`] while the `href` in the body goes through [`html_escape`], on the
/// un-escaped string. For an already-ASCII target the two agree, which is why the difference is easy to
/// miss and why the corpus has a non-ASCII row.
pub fn redirect(status: u16, method: &str, target: &[u8]) -> Redirect {
    let get = method == "GET";
    Redirect {
        status,
        location: hex_escape_non_ascii(target),
        content_type: if get || method == "HEAD" { Some("text/html; charset=utf-8") } else { None },
        // `fmt.Fprintln(w, body)` — the `\n` after `</a>.` is Go's, not part of the HTML.
        body: match (get, status_text(status)) {
            (true, Some(text)) => {
                let mut body = b"<a href=\"".to_vec();
                body.extend_from_slice(&html_escape(target));
                body.extend_from_slice(b"\">");
                body.extend_from_slice(text.as_bytes());
                body.extend_from_slice(b"</a>.\n\n");
                body
            }
            _ => Vec::new(),
        },
    }
}

/// The panel's HTTPS port, spliced into a `Host` header and a request URI.
///
/// `server.go:1107-1117`, verbatim: trim, split off the port *only if the split succeeds*, fall back to
/// `localhost` when nothing is left. The "only if it succeeds" rule is the interesting one —
/// `::1`, `a:b:c`, `[::1`, `localhost]`, `example.com:65536` and `example.com:port` all fail
/// `net.SplitHostPort` and are therefore used **as written**, brackets and colons intact, in a URL that
/// is then no longer valid. Upstream ships that behaviour; `tests/https_redirect.csv` has a row for each
/// shape, and RS-07d must not "fix" it silently.
pub fn https_redirect_target(host_header: &str, panel_port: u16, request_uri: &[u8]) -> Vec<u8> {
    let trimmed = host_header.trim();
    let host = match net_split_host_port(trimmed) {
        Some((host, _port)) => host,
        None => trimmed,
    };
    let host = if host.is_empty() { "localhost" } else { host };
    let mut out = b"https://".to_vec();
    out.extend_from_slice(host.as_bytes());
    out.push(b':');
    out.extend_from_slice(panel_port.to_string().as_bytes());
    out.extend_from_slice(request_uri);
    out
}

/// `StatusMovedPermanently`: what `httpToHTTPSRedirectHandler` passes to `http.Redirect`.
pub const MOVED_PERMANENTLY: u16 = 301;
/// `StatusTemporaryRedirect`, written by the mux and by `Match::Redirect` (**RS-07b**).
pub const TEMPORARY_REDIRECT: u16 = crate::routes::TEMPORARY_REDIRECT;
/// `StatusForbidden`, the only status `panelAccessMiddleware` denies with.
pub const FORBIDDEN: u16 = 403;

/// `httpToHTTPSRedirectHandler` end to end: the 301, with its `Location`, headers and body.
pub fn https_redirect(host_header: &str, panel_port: u16, request_uri: &[u8], method: &str) -> Redirect {
    redirect(
        MOVED_PERMANENTLY,
        method,
        &https_redirect_target(host_header, panel_port, request_uri),
    )
}

/// The listener `serveHTTPToHTTPSRedirect` builds (`server.go:1096-1103`).
///
/// Upstream sets the three timeouts and leaves `MaxHeaderBytes` at zero, which `http.Server` fills in
/// with `DefaultMaxHeaderBytes` — the same 1 MiB the panel server configures explicitly, so the struct
/// can carry it directly rather than through a "unset" variant.
pub const REDIRECT_SERVER_TIMEOUTS: ServerTimeouts = ServerTimeouts {
    read_header: Duration::from_secs(15),
    read: Duration::from_secs(30),
    idle: Duration::from_secs(120),
    max_header_bytes: 1 << 20,
};

/// `fmt.Sprintf("0.0.0.0:%d", redirectPort)`: the redirect listener is deliberately **not** v6-capable.
pub fn redirect_listen_addr(port: u16) -> String {
    format!("0.0.0.0:{port}")
}

/// The refusal message when the address is merely not on the allowlist.
pub const PANEL_ACCESS_DENIED_MESSAGE: &str = "Access denied by panel source policy";
/// The refusal message when the address matches `blocked_sources` — a different sentence on purpose,
/// so an operator reading a log line can tell a missing allowlist entry from an explicit block.
pub const PANEL_ACCESS_BLOCKED_MESSAGE: &str = "Access denied: source address is blocked by panel policy";

/// The prefix that decides the refusal *shape*: `strings.HasPrefix(r.URL.Path, "/api/")`.
///
/// Note the trailing slash, and that Go tests `r.URL.Path` — the **decoded** path, not the escaped one
/// the matcher uses. `/api` without the slash therefore takes the plain-text branch (a fixture row),
/// and so does anything whose slash only exists in escaped form.
pub const PANEL_JSON_PATH_PREFIX: &str = "/api/";

/// The refusal `panelAccessMiddleware` writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Denial {
    /// Always 403: the middleware has one status.
    pub status: u16,
    pub content_type: &'static str,
    /// Both branches set it; the allow path sets nothing.
    pub cache_control: &'static str,
    /// Only the `http.Error` branch sets `X-Content-Type-Options`, and dropping it is silent.
    pub nosniff: bool,
    pub body: Vec<u8>,
}

/// `panelAccessMiddleware`'s two branches, given that the decision was "deny".
///
/// The decision itself is `config.EvaluatePanelAccess` (**RS-04**); only the shape is `internal/server`'s.
pub fn denial_response(path: &str, blocked: bool) -> Denial {
    let message = if blocked { PANEL_ACCESS_BLOCKED_MESSAGE } else { PANEL_ACCESS_DENIED_MESSAGE };
    if path.starts_with(PANEL_JSON_PATH_PREFIX) {
        return Denial {
            status: 403,
            content_type: "application/json",
            cache_control: "no-store",
            nosniff: false,
            // `json.Encoder` on a `map[string]any` sorts the keys — so `message` really does come
            // first, unlike the frozen `{"success":false,...}` bodies elsewhere in this port — and
            // `Encode` appends a newline.
            body: format!("{{\"message\":{},\"success\":false}}\n", go_json_string(message))
                .into_bytes(),
        };
    }
    // `http.Error(message, 403)`.
    Denial {
        status: 403,
        content_type: "text/plain; charset=utf-8",
        cache_control: "no-store",
        nosniff: true,
        body: [message.as_bytes(), b"\n"].concat(),
    }
}

/// `encoding/json`'s string encoding, including the HTML escaping that `json.Marshal` turns on by
/// default and that a Rust `format!` would not think to do.
///
/// Text-shaped wrapper over [`go_json_string_bytes`]; use the byte form for anything that came off a
/// socket, because a Go `string` is a byte string and survives a non-UTF-8 percent-decode.
pub fn go_json_string(s: &str) -> String {
    go_json_string_bytes(s.as_bytes())
}

/// `encoding/json.appendString(dst, src, escapeHTML = true)` — Go 1.26.11 `encode.go:999-1064`.
///
/// RS-05b-2 moved the loop into [`eyves_core::gojson::json_string`], because the STS session-token
/// builder in `eyves-auth` had meanwhile written a second copy of the same standard-library function and
/// one question may not have two answers (RD-20). What stays here is the `String` shape the error
/// envelope needs, and the four behaviours `tests/json_string.csv` pins:
///
/// * `0x08` and `0x0c` are `\b` and `\f`, not `\u0008`/`\u000c`;
/// * the `htmlSafeSet` gate leaves **0x7f verbatim** — upstream's table marks DEL safe — while escaping
///   `"`, `\`, `<`, `>`, `&` and every other byte below 0x20 as `\u00xx` with **lower-case** hex;
/// * U+2028/U+2029 are escaped *unconditionally*, i.e. even with `escapeHTML` off, because they break
///   JSONP;
/// * an undecodable byte becomes the six characters `\ufffd` and advances **one byte**, so `\xC0\x80` is
///   two of them and a literal U+FFFD (valid, three bytes) is copied verbatim. That asymmetry is
///   `size == 1` in upstream's condition, and it is why this takes `&[u8]`.
pub fn go_json_string_bytes(src: &[u8]) -> String {
    eyves_core::gojson::json_string(src)
}

/// The three `config` calls `sslEnabled` makes, as one seam.
///
/// `ResolveSSLConfigPaths` (mode → which pair to use), `ResolveSSLPath` (is this pair inside the
/// allowed certificate directories?) and `ReadableFileStat` (is it actually there?) are all
/// `internal/config`, i.e. **RS-04**. What belongs to `internal/server` is the *order* they run in, the
/// Chinese wrapper each error gets, and the rule that a declared-but-unusable certificate is a start
/// failure rather than a plaintext fallback (#230 family).
pub trait SslPaths {
    /// `config.ResolveSSLConfigPaths(ssl)`; the `Err` text is config's own.
    fn resolve_paths(&self) -> Result<(String, String), String>;

    /// `config.ResolveSSLPath(path)`; the returned path is the one to stat.
    fn allow_path(&self, path: &str) -> Result<String, String>;

    /// `config.ReadableFileStat(path)`. Upstream uses `os.Stat`, so a **directory** passes.
    fn readable(&self, path: &str) -> Result<(), String>;
}

/// `sslEnabled()`: ready, not requested, or refused.
///
/// `Ok(true)` = serve HTTPS. `Ok(false)` = the operator never asked for TLS, so plaintext is intended.
/// `Err(text)` = TLS was asked for and cannot be had — `Run` must fail, and the text is what shows up in
/// the systemd log and in the install docs, so it is frozen here and pinned by `tests/ssl_state.csv`.
///
/// `enabled` short-circuits everything: even `mode=self_signed` with material on disk reports `Ok(false)`
/// while the flag is off. That is the row an implementer gets wrong by testing the mode first.
pub fn ssl_enabled(enabled: bool, paths: &dyn SslPaths) -> Result<bool, String> {
    if !enabled {
        return Ok(false);
    }
    let (cert_path, key_path) =
        paths.resolve_paths().map_err(|inner| format!("SSL 路径无效：{inner}"))?;
    let safe_cert = paths
        .allow_path(&cert_path)
        .map_err(|inner| format!("SSL 证书路径不被允许：{inner}"))?;
    let safe_key = paths
        .allow_path(&key_path)
        .map_err(|inner| format!("SSL 私钥路径不被允许：{inner}"))?;
    paths
        .readable(&safe_cert)
        .map_err(|inner| format!("SSL 证书不可读（{safe_cert}）：{inner}"))?;
    paths
        .readable(&safe_key)
        .map_err(|inner| format!("SSL 私钥不可读（{safe_key}）：{inner}"))?;
    Ok(true)
}
