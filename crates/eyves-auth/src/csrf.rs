// SPDX-License-Identifier: Apache-2.0
//
// Ports behaviour from EyvesCloud v3.6.37+db49fdb `backend/internal/api/session_cookie.go:159-193`
// (Apache-2.0). See NOTICE for the full provenance statement.

//! The cookie CSRF guard, as a pure decision.
//!
//! Upstream needs an `*http.Request`; this takes the six facts it reads, so the whole matrix
//! can be replayed (410 rows in `tests/auth_contract.rs`) and so RS-07 can wire it as an axum
//! middleware without dragging `http` types into the policy layer.
//!
//! The logic is a defence-in-depth pair to `SameSite=Lax` (`session_cookie.go:168-172`): Lax
//! already stops cross-site POSTs from carrying the cookie, and this check catches the older
//! browsers and the `SameSite=None` paths. Deliberately, and preserved here:
//!
//! * **Safe methods are exempt** — `GET`, `HEAD`, `OPTIONS`, compared exactly, so a lowercase
//!   `get` from a non-compliant client is *not* exempt.
//! * **A bearer token opts out**: if `Authorization` starts with `Bearer ` the request is not
//!   cookie-authenticated and CSRF does not apply. The prefix test is case-sensitive, so
//!   `bearer <jwt>` does *not* opt out (and would fail authentication anyway).
//! * **No `Origin` and no `Referer` means allow**: curl, the CLI and the agent have no CSRF
//!   semantics. That is also why an attacker who can craft a header-less same-site request is
//!   not stopped here — the cookie plus `HttpOnly` is.
//! * **`Referer` is reduced to `scheme://host`** before the allowlist check, and an
//!   unparseable `Referer` is denied outright.

use crate::gourl;
use crate::origin::is_origin_allowed;

/// The request facts `cookieAuthRequest` and `cookieCSRFGuard` read.
#[derive(Debug, Clone, Copy)]
pub struct RequestFacts<'a> {
    /// `r.Method`, verbatim: Go compares against `"GET"`/`"HEAD"`/`"OPTIONS"` case-sensitively.
    pub method: &'a str,
    /// `r.Header.Get("Authorization")`; Go's `Get` yields `""` when absent.
    pub authorization: &'a str,
    /// Whether `r.Cookie(sessionCookieName)` found the cookie. An **empty** value still counts
    /// as present, which is what `clearSessionCookie` leaves behind.
    pub has_session_cookie: bool,
    /// `r.Header.Get("Origin")`.
    pub origin: &'a str,
    /// `r.Header.Get("Referer")`.
    pub referer: &'a str,
    /// `r.Host`.
    pub host: &'a str,
}

impl RequestFacts<'_> {
    /// `cookieAuthRequest` (`session_cookie.go:160-166`).
    pub fn cookie_auth_request(&self) -> bool {
        if self.authorization.starts_with("Bearer ") {
            return false;
        }
        self.has_session_cookie
    }

    /// `cookieCSRFGuard` (`session_cookie.go:173-193`). `true` = the request may proceed.
    pub fn csrf_guard(&self, allowed_origins: &[String]) -> bool {
        if matches!(self.method, "GET" | "HEAD" | "OPTIONS") {
            return true;
        }
        if !self.cookie_auth_request() {
            return true;
        }
        let origin = self.origin.trim();
        if !origin.is_empty() {
            return is_origin_allowed(origin, self.host, allowed_origins);
        }
        let referer = self.referer.trim();
        if !referer.is_empty() {
            let Some(u) = gourl::parse(referer) else {
                return false;
            };
            // Rebuild the origin the way a browser would send it; an empty authority produces
            // the string "://", which `is_origin_allowed` then rejects.
            let rebuilt = format!("{}://{}", u.scheme, u.host);
            return is_origin_allowed(&rebuilt, self.host, allowed_origins);
        }
        true
    }
}
