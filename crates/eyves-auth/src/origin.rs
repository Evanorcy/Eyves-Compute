// SPDX-License-Identifier: Apache-2.0
//
// Ports behaviour from EyvesCloud v3.6.37+db49fdb `backend/internal/config/origins.go:10-141`
// (Apache-2.0). See NOTICE for the full provenance statement.

//! Origin allowlist: the decision behind CORS, the WebSocket handshake and the CSRF guard.
//!
//! Upstream shape: `IsOriginAllowed(origin, r.Host)` reads the process-global
//! `AppConfig.WebSSHAllowedOrigins` under `AppConfigMu` (A-1 forbids a config dependency in
//! `api`, and this port has no global at all). The allowlist is therefore a parameter here,
//! which also makes the whole module testable — see `tests/auth_contract.rs`.
//!
//! The setting is named `webssh_allowed_origins` but is *not* limited to Web SSH: it is the
//! single origin policy for
//!
//! | site | file:line | effect if it returns true wrongly |
//! |---|---|---|
//! | CORS simple request | `internal/server/server.go:77` | `Access-Control-Allow-Origin` + `Allow-Credentials: true` |
//! | CORS preflight | `internal/server/server.go:88` | 200 instead of 403 |
//! | WebSocket upgrade | `internal/api/websocket.go:19` | cross-site socket (terminal, console) |
//! | cookie CSRF guard | `internal/api/session_cookie.go:182,189` | state-changing request accepted |
//!
//! Three behaviours of the original are surprising and are preserved on purpose; each has a
//! named test:
//!
//! 1. **Same-host beats everything.** `isSameRequestOrigin` is consulted *before*
//!    normalisation and compares hostnames only. So `ws://a.com`, `ftp://a.com`, `//a.com` and
//!    `https://a.com/x` are all "allowed" against `Host: a.com` even with an empty allowlist
//!    and even though `NormalizeAllowedOrigin` rejects them. The scheme is not checked, so a
//!    stored HTTPS allowlist does not stop an HTTP origin on the same host, and the port is
//!    ignored, so `http://a.com:9999` counts as same-origin.
//! 2. **Loopback hosts are interchangeable.** `localhost`, `127.0.0.1`, `::1` and
//!    `[::ffff:127.0.0.1]` all match each other. `127.1` and `0177.0.0.1` do *not* (they are
//!    not parseable IPs, so they stay hostnames).
//! 3. **Only the request host is trusted.** Nothing here validates that `Host` came from a
//!    trusted proxy; combined with (1) a spoofed `Host` header would be an origin bypass, which
//!    is why the port keeps upstream's `ResolveForwardedIPForRequest` gating for the identity
//!    of the peer (RS-07 wiring note).

use std::fmt;

use crate::gonetip;
use crate::gourl;

/// Why [`normalize_allowed_origin`] refused a value.
///
/// The messages are byte-for-byte the upstream `fmt.Errorf` strings: the setting handler
/// surfaces them to an operator through the API, so they are part of the contract, not
/// decoration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OriginError {
    /// `url.Parse` failed, or the value had no scheme or no host.
    MissingSchemeOrHost(String),
    /// Scheme is not `http`/`https`.
    BadScheme(String),
    /// Path (other than `/`), query or fragment present.
    HasPathQueryFragment(String),
    /// Host empty after normalisation.
    EmptyHost(String),
}

impl fmt::Display for OriginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSchemeOrHost(v) => {
                write!(f, "Origin must include scheme and host: {v}")
            }
            Self::BadScheme(v) => write!(f, "Origin scheme must be http or https: {v}"),
            Self::HasPathQueryFragment(v) => {
                write!(f, "Origin must not include path, query, or fragment: {v}")
            }
            Self::EmptyHost(v) => write!(f, "Origin host is required: {v}"),
        }
    }
}

impl std::error::Error for OriginError {}

/// `NormalizeAllowedOrigin`.
///
/// `Ok(String)` is the canonical `scheme://host[:port]`. `Ok(String)` that is **empty** is
/// upstream's `("", nil)`: a blank value is legal and means "nothing to store" — the caller in
/// [`normalize_allowed_origins`] drops it, and the caller in [`is_origin_allowed`] never sees
/// it because that function returns early on a blank origin.
pub fn normalize_allowed_origin(value: &str) -> Result<String, OriginError> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(String::new());
    }
    let Some(u) = gourl::parse(value) else {
        return Err(OriginError::MissingSchemeOrHost(value.to_owned()));
    };
    if u.scheme.is_empty() || u.host.is_empty() {
        return Err(OriginError::MissingSchemeOrHost(value.to_owned()));
    }
    let scheme = u.scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err(OriginError::BadScheme(value.to_owned()));
    }
    if (!u.path.is_empty() && u.path != "/") || !u.raw_query.is_empty() || !u.fragment.is_empty()
    {
        return Err(OriginError::HasPathQueryFragment(value.to_owned()));
    }
    let host = normalize_origin_host_port(&u.host, &scheme);
    if host.is_empty() {
        return Err(OriginError::EmptyHost(value.to_owned()));
    }
    Ok(format!("{scheme}://{host}"))
}

/// `NormalizeAllowedOrigins`: validate every entry (fail on the first bad one), drop blanks,
/// deduplicate keeping first-seen order.
pub fn normalize_allowed_origins(values: &[String]) -> Result<Vec<String>, OriginError> {
    let mut result: Vec<String> = Vec::with_capacity(values.len());
    for value in values {
        let origin = normalize_allowed_origin(value)?;
        if origin.is_empty() || result.iter().any(|seen| seen == &origin) {
            continue;
        }
        result.push(origin);
    }
    Ok(result)
}

/// `IsOriginAllowed`. `allowed` is the operator's `webssh_allowed_origins` list.
pub fn is_origin_allowed(origin: &str, request_host: &str, allowed: &[String]) -> bool {
    let origin = origin.trim();
    if origin.is_empty() {
        return true;
    }
    if is_same_request_origin(origin, request_host) {
        return true;
    }
    let Ok(normalized) = normalize_allowed_origin(origin) else {
        return false;
    };
    for entry in allowed {
        // An unparseable allowlist entry can never match; upstream keeps such entries in the
        // config (they only fail at save time when the handler validates them).
        if let Ok(allowed) = normalize_allowed_origin(entry)
            && allowed == normalized
        {
            return true;
        }
    }
    false
}

/// `isSameRequestOrigin` — see caveat (1) in the module doc.
pub fn is_same_request_origin(origin: &str, request_host: &str) -> bool {
    let Some(u) = gourl::parse(origin) else {
        return false;
    };
    if u.host.is_empty() {
        return false;
    }
    let origin_host = normalize_host_only(&u.hostname());
    let host = normalize_host_only(request_host);
    if origin_host.is_empty() || host.is_empty() {
        return false;
    }
    if origin_host == host {
        return true;
    }
    is_loopback_host(&origin_host) && is_loopback_host(&host)
}

/// `normalizeOriginHostPort`: strip a default port for the scheme, canonicalise the host, and
/// re-bracket a literal IPv6 — but only when it parses as one.
pub fn normalize_origin_host_port(raw: &str, scheme: &str) -> String {
    let mut host = raw;
    let mut port = "";
    if let Some((h, p)) = gourl::net_split_host_port(raw) {
        host = h;
        port = p;
    }
    let host = normalize_host_only(host);
    if host.is_empty() {
        return String::new();
    }
    if (scheme == "https" && port == "443") || (scheme == "http" && port == "80") {
        port = "";
    }
    if !port.is_empty() {
        return gourl::net_join_host_port(&host, port);
    }
    if host.contains(':') && gonetip::parse_ip(&host).is_some() {
        return format!("[{host}]");
    }
    host
}

/// `normalizeHostOnly`: drop the port, drop brackets, render an IP literal canonically,
/// otherwise lower-case and drop one trailing dot (FQDN root).
pub fn normalize_host_only(raw: &str) -> String {
    let mut raw = raw.trim();
    if raw.is_empty() {
        return String::new();
    }
    if let Some((h, _)) = gourl::net_split_host_port(raw) {
        raw = h;
    }
    // strings.Trim(raw, "[]")
    raw = raw.trim_matches(|c| c == '[' || c == ']');
    if let Some(ip) = gonetip::parse_ip(raw) {
        return gonetip::ip_string(&ip).to_lowercase();
    }
    let lowered = raw.to_lowercase();
    lowered.strip_suffix('.').unwrap_or(&lowered).to_owned()
}

/// `isLoopbackHost`: the literal name `localhost`, or an IP whose loopback flag is set.
pub fn is_loopback_host(host: &str) -> bool {
    if host == "localhost" {
        return true;
    }
    gonetip::parse_ip(host).is_some_and(|ip| gonetip::is_loopback_ip(&ip))
}
