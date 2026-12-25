// SPDX-License-Identifier: Apache-2.0
//
// Origin/CSRF/session-cookie policy for the EyvesCloud Rust port.
//
// Provenance: EyvesCloud v3.6.37+db49fdb `backend/internal/config/origins.go`,
// `backend/internal/api/{session_cookie,auth,redisgate}.go` and
// `backend/internal/config/{config,store_index}.go`, `backend/internal/rbac/rbac.go`,
// `backend/internal/apiratelimit/apiratelimit.go`, `backend/internal/sts/sts.go` and
// `backend/internal/kms/kms.go`, plus the parts of Go 1.26.11's `net/url`,
// `net/netip`, `net`, `net/http/cookie.go`, `encoding/json`, `encoding/base64`, `strings`, `strconv`,
// `unicode`, `unicode/utf8`, `crypto/aes`, `crypto/cipher`, `crypto/rand`, `crypto/hmac` and
// `crypto/subtle` whose behaviour those files depend on, plus
// `github.com/golang-jwt/jwt/v5` v5.2.2 (all Apache-2.0 / BSD-3-Clause where applicable).
// 1.26.11 is what `backend/go.mod:3` names; the stdlib subset is pinned to it, not to whatever
// toolchain happens to be installed. See NOTICE.

//! Authentication-adjacent pure logic: who may call, and how the session token is carried.
//!
//! No database, no HTTP framework, no secrets. Everything takes its inputs as arguments —
//! the allowlist, the request facts, the TLS flag — which is what makes the whole module
//! replayable against upstream in `tests/auth_contract.rs`.
//!
//! | module | upstream | question it answers |
//! |---|---|---|
//! | [`origin`] | `config/origins.go` | is this `Origin` header acceptable for this `Host`? |
//! | [`cookie`] | `api/session_cookie.go` + `net/http` | what exact `Set-Cookie` text does login/logout emit? |
//! | [`csrf`] | `api/session_cookie.go` | may this state-changing cookie request proceed? |
//! | [`gourl`] | Go stdlib | the parsing primitives the three above assume |
//! | [`revocation`] | `api/session_cookie.go:80-135` | is this token logged out, and how is the
//! shared-store key derived? |
//! | [`gojwt`] | `golang-jwt/jwt/v5` v5.2.2 | does this signature verify, and which `errors.Is`
//! sentinels does a failure reach? |
//! | [`gojson`] | Go `encoding/json` | does this segment decode into `map[string]interface{}`, and
//! what type did each claim end up as? |
//! | [`session`] | `api/auth.go:273-392` | given verified claims, is this *account* allowed to be
//! using this token right now? |
//! | [`rbac`] | `rbac/rbac.go` | does this subject hold this permission point, as a role or as a
//! resource grant? |
//! | [`ratelimit`] | `apiratelimit/apiratelimit.go` | is this key inside its sliding per-minute
//! window, and how long until a slot frees? |
//! | [`gob64`] | Go `encoding/base64` (`StdEncoding`) | does this key material / envelope / signed
//! blob decode, and at which byte offset does Go refuse it? |
//! | [`kms`] | `kms/kms.go` | does this `enc:v1:<版本>:<密钥ID>:…` blob parse, and does it
//! authenticate under *this* key ID and version? |
//! | [`sts`] | `sts/sts.go` | may this principal assume this role, and what bytes does the
//! resulting session token hold? |
//! | [`license`] | `license/license.go` | does this `license.dat` authenticate, and is it still in
//! date on *this* machine? |
//!
//! [`gojson`] and [`gojwt`] exist because the claim *policy* in [`session`] is decided by library
//! behaviour as much as by panel code: whether `{"exp":"1700000000"}` is a valid expiry, whether
//! `{"aud":[]}` satisfies an audience, and whether `{"alg":"none"}` fails as `Unverifiable` or as
//! `InvalidKey` all come from golang-jwt, not from `auth.go`. A Rust crate that implemented the
//! same *intent* differently would be a new security policy, so the dependency is ported rather than
//! substituted.
//!
//! The external dependencies are `sha2` and — from RS-06e on — `ring` (RD-15, and gate C-90's
//! review). `sha2` was the only one the JWT path needed: `jsonwebtoken` and `hmac` are absent from
//! the offline registry, and `ring`'s HMAC entry point would still have needed golang-jwt's exact
//! failure vocabulary around it (a bare `errors.New("signature is invalid")` from `hmac.go` that
//! reaches *no* sentinel, the `key.([]byte)` type assertion checked *before* `Hash.Available()`, the
//! `none` disallowance folded into `ErrTokenUnverifiable`), so it would have saved the 40-line pad
//! construction in `gojwt`'s `hmac` and nothing else. `kms` and `license` are different: AES-256-GCM
//! and Ed25519 are not something to re-derive, and `ring` 0.17.14 is the one candidate whose whole
//! dependency closure (4 crates) was already vendored offline, so the crate adds no download and no
//! new supply chain. It does add a build-time C compiler and one duplicated transitive version
//! (`getrandom` 0.2 alongside 0.3), which is the recorded `cargo tree -d` baseline.

pub mod cookie;
pub mod csrf;
pub mod gojwt;
pub use eyves_core::{gojson, gob64, gonetip, gourl};
pub mod kms;
pub mod license;
pub mod origin;
pub mod ratelimit;
pub mod rbac;
pub mod revocation;
pub mod session;
pub mod sts;

pub use cookie::{
    Cookie, SameSite, SESSION_COOKIE_MAX_AGE, SESSION_COOKIE_NAME, clear_session_cookie,
    request_is_https, session_cookie,
};
pub use csrf::RequestFacts;
pub use revocation::{
    Clock, REVOCATION_KEY_PREFIX, RevokeError, Revocations, SWEEP_INTERVAL_US, SharedRevocations,
    SystemClock, session_revocation_key,
};
pub use origin::{
    OriginError, is_loopback_host, is_origin_allowed, is_same_request_origin,
    normalize_allowed_origin, normalize_allowed_origins, normalize_host_only,
    normalize_origin_host_port,
};
