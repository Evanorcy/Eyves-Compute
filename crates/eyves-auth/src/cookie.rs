// SPDX-License-Identifier: Apache-2.0
//
// Ports behaviour from EyvesCloud v3.6.37+db49fdb `backend/internal/api/session_cookie.go:34-78`
// and the Go 1.26.11 serialiser in `net/http/cookie.go` — `Cookie.String` (261),
// `sanitizeCookieValue` (510), `validCookieValueByte` (518), `sanitizeOrWarn` (532) (Apache-2.0).
// See NOTICE for the full provenance statement.

//! The session cookie: audit finding H-6's mitigation, rendered byte-for-byte.
//!
//! Upstream moved the JWT out of `localStorage` into an `HttpOnly` cookie so that XSS cannot
//! read a 24-hour admin token, and left `Authorization: Bearer` working for CLI/API-key
//! clients. The protection is entirely in the attribute set, so an attribute that drifts —
//! or a value that gets silently rewritten — defeats the fix while looking like a login that
//! works. `tests/auth_contract.rs` therefore compares the rendered `Set-Cookie` string against
//! what `http.SetCookie` emits, for 30 token/TLS/proxy combinations — replayed from the real
//! `setSessionCookie`/`clearSessionCookie` in `eyves-impl/refbackend`, not from a transcription.
//!
//! Two things worth knowing before changing anything here:
//!
//! * **Attribute order is fixed by Go**: `name=value; Path=…; [Domain=…]; [Expires=…];
//!   [Max-Age=…]; [HttpOnly]; [Secure]; [SameSite=…]`. `HttpOnly` comes *before* `Secure`.
//! * **A negative `MaxAge` renders as the literal `Max-Age=0`**, with no `Expires` attribute
//!   (Go's `Cookie.String()` drops the sign). Login and logout therefore differ only in
//!   `Max-Age=86400` vs `Max-Age=0` plus the empty value.
//!
//! Go 1.24 added `Cookie.Quoted`, so `sanitizeCookieValue` is now `(v, quoted)` and quotes the
//! value when the caller asks even if it holds no space or comma. Neither upstream call site sets
//! it, so this type has no such field; if a future cookie ever needs one, the quoting rule is the
//! `|| quoted` at cookie.go:512.

/// `sessionCookieName` (`session_cookie.go:34`).
pub const SESSION_COOKIE_NAME: &str = "eyvescloud_session";

/// `sessionCookieMaxAge` — 24 h, deliberately equal to the JWT lifetime (`session_cookie.go:37`).
pub const SESSION_COOKIE_MAX_AGE: i64 = 24 * 60 * 60;

/// `http.SameSite` values, in Go's numeric order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SameSite {
    /// Emit no attribute.
    Default,
    Lax,
    Strict,
    /// Emit `SameSite=None`; browsers require `Secure` alongside it.
    None,
}

/// The fields upstream sets. `Domain` and `Expires` are absent because no call site sets
/// them, and Go's `Cookie.String()` skips both when empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cookie<'a> {
    pub name: &'a str,
    pub value: &'a str,
    pub path: &'a str,
    /// Go's `MaxAge`: `>0` prints the number, `<0` prints `Max-Age=0`, `0` prints nothing.
    pub max_age: i64,
    pub http_only: bool,
    pub secure: bool,
    pub same_site: SameSite,
}

impl Cookie<'_> {
    /// `(*net/http.Cookie).String`.
    pub fn render(&self) -> String {
        let mut out = String::with_capacity(self.name.len() + self.value.len() + 64);
        out.push_str(&sanitize_cookie_name(self.name));
        out.push('=');
        out.push_str(&sanitize_cookie_value(self.value));
        if !self.path.is_empty() {
            out.push_str("; Path=");
            out.push_str(&sanitize_cookie_path(self.path));
        }
        if self.max_age > 0 {
            out.push_str("; Max-Age=");
            out.push_str(&self.max_age.to_string());
        } else if self.max_age < 0 {
            out.push_str("; Max-Age=0");
        }
        if self.http_only {
            out.push_str("; HttpOnly");
        }
        if self.secure {
            out.push_str("; Secure");
        }
        match self.same_site {
            SameSite::Default => {}
            SameSite::Lax => out.push_str("; SameSite=Lax"),
            SameSite::Strict => out.push_str("; SameSite=Strict"),
            SameSite::None => out.push_str("; SameSite=None"),
        }
        out
    }
}

/// `requestIsHTTPS` (`session_cookie.go:40-48`): TLS-terminated here, or a reverse proxy that
/// says so. The comparison is against the lower-cased, trimmed header, so ` HTTPS ` counts and
/// `wss` does not.
pub fn request_is_https(tls: bool, x_forwarded_proto: Option<&str>) -> bool {
    if tls {
        return true;
    }
    x_forwarded_proto.is_some_and(|p| p.trim().to_lowercase() == "https")
}

/// `setSessionCookie`. `None` means "no `Set-Cookie` header at all", which is what upstream
/// does for a blank token — the response keeps its JSON body and the client simply stays
/// logged out.
pub fn session_cookie(token: &str, tls: bool, x_forwarded_proto: Option<&str>) -> Option<String> {
    if token.trim().is_empty() {
        return None;
    }
    Some(
        Cookie {
            name: SESSION_COOKIE_NAME,
            value: token,
            path: "/",
            max_age: SESSION_COOKIE_MAX_AGE,
            http_only: true,
            secure: request_is_https(tls, x_forwarded_proto),
            same_site: SameSite::Lax,
        }
        .render(),
    )
}

/// `clearSessionCookie` (`session_cookie.go:68-78`) — note there is no `Secure`, so over plain
/// HTTP the deletion is still accepted, and over HTTPS it is sent on an HTTPS connection
/// anyway.
pub fn clear_session_cookie() -> String {
    Cookie {
        name: SESSION_COOKIE_NAME,
        value: "",
        path: "/",
        max_age: -1,
        http_only: true,
        secure: false,
        same_site: SameSite::Lax,
    }
    .render()
}

/// `net/http.sanitizeCookieValue`: drop bytes outside `0x20..0x7E` plus `"` `;` `\`, then wrap
/// in double quotes **iff** what is left contains a space or a comma.
///
/// Dropping rather than escaping is the part that matters: a token containing a quote,
/// semicolon or backslash is silently shortened, so two different tokens can produce the same
/// cookie. JWTs are base64url + `.` and never hit this, and `validatedSessionClaims` rejects
/// CR/LF before parsing, so the behaviour is unreachable for real tokens — reproduced here so
/// the header text matches Go for every input the corpus feeds it.
pub fn sanitize_cookie_value(v: &str) -> String {
    let kept: String = v
        .bytes()
        .filter(|b| (0x20..0x7f).contains(b) && !matches!(b, b'"' | b';' | b'\\'))
        .map(|b| b as char)
        .collect();
    if kept.is_empty() {
        return kept;
    }
    if kept.contains([' ', ',']) {
        return format!("\"{kept}\"");
    }
    kept
}

/// `net/http.sanitizeCookiePath`: like the value filter but `;` is the only banned byte.
pub fn sanitize_cookie_path(v: &str) -> String {
    v.bytes()
        .filter(|b| (0x20..0x7f).contains(b) && *b != b';')
        .map(|b| b as char)
        .collect()
}

/// `net/http.sanitizeCookieName`: spaces, tabs and newlines are replaced with `-`. Upstream's
/// name contains none of them; implemented so `render()` cannot emit a split header.
pub fn sanitize_cookie_name(v: &str) -> String {
    v.bytes()
        .map(|b| match b {
            b' ' | b'\t' | b'\n' | b'\r' => b'-',
            c => c,
        })
        .map(|b| b as char)
        .collect()
}
