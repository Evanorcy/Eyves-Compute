// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/config/config.go:1281-1342`
// (`DefaultAdminPath`, `reservedAdminPathPrefixes`, `NormalizeAdminPath`,
// `CurrentAdminPath`, `AdminPathForRequest`) (Apache-2.0). See NOTICE.

//! The configurable admin entry path — the thing that makes "guess the panel URL"
//! useless, and the single most delicate part of contract **F-1**.
//!
//! Upstream keeps this in `internal/config` behind `AppConfigMu`. This port takes the
//! value as a parameter instead of reading a global: the rules are pure, so they can be
//! unit-tested without a config singleton, and the caller (RS-06/RS-07) decides where the
//! value comes from. That is also the RA-1 direction rule — nothing here may reach back
//! into a store.

/// `DefaultAdminPath` (`config.go:1281`): the panel mounts admin routes at the root.
pub const DEFAULT_ADMIN_PATH: &str = "/";

/// `reservedAdminPathPrefixes` (`config.go:1284`), verbatim order.
///
/// `/favicon` and `/favicon.svg` both appear because the static handler serves the real
/// file at `/favicon.svg`; an admin path colliding with it would be shadowed by the file.
pub const RESERVED_ADMIN_PATH_PREFIXES: &[&str] =
    &["/api", "/user", "/assets", "/favicon", "/favicon.svg", "/index.html"];

/// A rejected admin path, with the reason kept structured so the API can tell the
/// operator *what* to fix (`HandleAdminPathSettings` returns text).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdminPathError {
    /// A path segment was empty, `.` or `..` — i.e. a traversal or an encoding trick.
    BadSegment(String),
    /// A character outside `[A-Za-z0-9._~-]`.
    BadChar(char),
    /// The path (or a sub-path of it) is reserved by the API or the static asset tree.
    Reserved(&'static str),
}

impl std::fmt::Display for AdminPathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AdminPathError::BadSegment(s) => write!(f, "路径段不合法: {s:?}"),
            AdminPathError::BadChar(c) => write!(f, "仅允许字母、数字与 -_.~，出现 {c:?}"),
            AdminPathError::Reserved(r) => write!(f, "{r} 为保留前缀，不能作为管理入口"),
        }
    }
}

/// `NormalizeAdminPath` (`config.go:1293-1325`).
///
/// Empty or `/` normalises to `/`. A missing leading slash is added; trailing slashes are
/// stripped. Every segment must be non-empty, not `.`/`..`, and made only of
/// `[A-Za-z0-9._~-]`. The result may not collide with a reserved prefix.
pub fn normalize_admin_path(raw: &str) -> Result<String, AdminPathError> {
    let mut p = raw.trim().to_string();
    if p.is_empty() || p == "/" {
        return Ok(DEFAULT_ADMIN_PATH.to_string());
    }
    if !p.starts_with('/') {
        p.insert(0, '/');
    }
    p = p.trim_end_matches('/').to_string();
    if p.is_empty() {
        return Ok(DEFAULT_ADMIN_PATH.to_string());
    }
    for seg in p.trim_start_matches('/').split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return Err(AdminPathError::BadSegment(seg.to_string()));
        }
        for c in seg.chars() {
            let ok = c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~');
            if !ok {
                return Err(AdminPathError::BadChar(c));
            }
        }
    }
    let lower = p.to_lowercase();
    for reserved in RESERVED_ADMIN_PATH_PREFIXES {
        if lower == *reserved || lower.starts_with(&format!("{reserved}/")) {
            return Err(AdminPathError::Reserved(reserved));
        }
    }
    Ok(p)
}

/// `AdminPathForRequest` (`config.go:1400-1409`).
///
/// `configured` must already be normalised (i.e. the output of
/// [`normalize_admin_path`]). Returns the path to inject, or `""` when this request did
/// not arrive on the admin entry — in which case the served page contains **no** admin
/// routes at all, which is the whole point of the feature.
pub fn admin_path_for_request(request_path: &str, configured: &str) -> String {
    if configured == DEFAULT_ADMIN_PATH {
        return DEFAULT_ADMIN_PATH.to_string();
    }
    if request_path == configured || request_path.starts_with(&format!("{configured}/")) {
        return configured.to_string();
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_root_normalise_to_root() {
        for raw in ["", "   ", "/", " / "] {
            assert_eq!(normalize_admin_path(raw), Ok("/".to_string()), "{raw:?}");
        }
        // Trailing slashes collapse; "/" is what remains after stripping "/admin//".
        assert_eq!(normalize_admin_path("/admin//"), Ok("/admin".to_string()));
        assert_eq!(normalize_admin_path("admin"), Ok("/admin".to_string()));
    }

    #[test]
    fn traversal_and_odd_characters_are_refused() {
        assert_eq!(normalize_admin_path("/a/../b"), Err(AdminPathError::BadSegment("..".into())));
        assert_eq!(normalize_admin_path("/a//b"), Err(AdminPathError::BadSegment(String::new())));
        assert_eq!(normalize_admin_path("/."), Err(AdminPathError::BadSegment(".".into())));
        assert_eq!(normalize_admin_path("/a b"), Err(AdminPathError::BadChar(' ')));
        assert_eq!(normalize_admin_path("/a%2fb"), Err(AdminPathError::BadChar('%')));
        assert_eq!(normalize_admin_path("/a?x=1"), Err(AdminPathError::BadChar('?')));
        // The documented alphabet.
        assert_eq!(normalize_admin_path("/Adm_01.x~y"), Ok("/Adm_01.x~y".to_string()));
    }

    #[test]
    fn reserved_prefixes_are_blocked_case_insensitively() {
        assert_eq!(normalize_admin_path("/API"), Err(AdminPathError::Reserved("/api")));
        assert_eq!(normalize_admin_path("/api/v2/x"), Err(AdminPathError::Reserved("/api")));
        assert_eq!(normalize_admin_path("/user"), Err(AdminPathError::Reserved("/user")));
        assert_eq!(normalize_admin_path("/favicon.svg"), Err(AdminPathError::Reserved("/favicon.svg")));
        // /fav is not /favicon: prefix matching is per-segment, not per-string.
        assert_eq!(normalize_admin_path("/fav"), Ok("/fav".to_string()));
        // "/api" must not be blocked by the "/favicon" rule and vice versa.
        assert_eq!(normalize_admin_path("/apix"), Ok("/apix".to_string()));
    }

    #[test]
    fn request_path_decides_whether_admin_routes_exist() {
        // config.go:1400-1409
        assert_eq!(admin_path_for_request("/anything", "/"), "/");
        assert_eq!(admin_path_for_request("/admin-x", "/admin-x"), "/admin-x");
        assert_eq!(admin_path_for_request("/admin-x/sub", "/admin-x"), "/admin-x");
        // Enumeration of common paths must not reveal the entry.
        assert_eq!(admin_path_for_request("/login", "/admin-x"), "");
        assert_eq!(admin_path_for_request("/admin", "/admin-x"), "");
        // A prefix that merely *looks* like the entry is not enough.
        assert_eq!(admin_path_for_request("/admin-xray", "/admin-x"), "");
        assert_eq!(admin_path_for_request("/", "/admin-x"), "");
    }
}
