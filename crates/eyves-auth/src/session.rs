// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/api/auth.go:68-69,273-392` (token extraction and
// `validatedSessionClaims`), `backend/internal/api/redisgate.go:31-33,108-121` (the shared version
// signal) and `backend/internal/config/{config.go:4753,4759-4766,store_index.go:147-172}`.
// Apache-2.0. See NOTICE.

//! The session policy: which bearer token the panel accepts, and what it demands of the claims.
//!
//! This is the whole of "is this request authenticated" minus the HTTP layer. It is deliberately
//! *not* a JWT validator — [`crate::gojwt`] is that — but the panel's opinion on top of it, and the
//! opinion is where the security lives:
//!
//! - **A blank secret is a hard reject** (`auth.go:299-302`). `config.GetJWTSecret()` returns
//!   whatever is in the snapshot; if the decryption of it failed, or nothing was configured, the
//!   result is `""`. Go's HMAC accepts an empty key, so continuing would let anyone mint an
//!   admin token that verifies against a secret they chose — namely none. `strings.TrimSpace` is
//!   part of that guard, so a secret of `"   "` is blank too.
//! - **CR and LF are rejected before parsing** (`auth.go:296`). The token arrives from a header or
//!   a cookie, and base64url decoding *ignores* newlines, so without this a token could carry a
//!   folded header inside its own segments and still verify.
//! - **`sub_user` wins.** If a token carries both `sub_user` and `admin_id`, the `admin_id` is
//!   never read (`auth.go:322` returns first). A `sub_user` that names an existing account with a
//!   matching version is therefore also the thing that decides whether a bogus `admin_id` matters.
//! - **The `stored > 0` gate is asymmetric.** For sub-users, an account whose `TokenVersion` is
//!   still 0 accepts a token with *no* `token_version` claim at all; for extra admins there is no
//!   such gate, so a legacy admin token is refused as soon as the account exists. A port that
//!   unifies the two rules changes who can be logged out by rotating a password.
//! - **The shared store is consulted only after the local verdict passes, and it fails open**
//!   ([`redis_confirm_shared_version`]). Redis being down never locks a user out; it also means a
//!   revocation performed on another replica is invisible until this replica reloads. That is
//!   upstream's documented P4 trade-off, reproduced rather than improved.
//! - **`int(float64)` is Go's conversion, not Rust's.** `token_version: 1e300` becomes
//!   `-9223372036854775808` on amd64 and then fails to match any stored version; `as i64` in Rust
//!   saturates to `i64::MAX`, which would also mismatch — but `token_version: 9.3e18` differs
//!   between the two, and the claim is compared against small integers anyway. [`crate::gojwt`]
//!   keeps the rule for `exp`; this module uses the same helper for `token_version` so both sites
//!   agree.
//!
//! Two things are *not* modelled, because upstream cannot reach them either: `ClaimsValidator`
//! (MapClaims has none) and any parser option beyond the four `auth.go` passes.
//!
//! # Why `&str` for the token
//!
//! Go's `tokenString` is a `string`, which may hold invalid UTF-8; a Rust `&str` may not. The
//! substitution is verdict-lossless, and it is worth knowing why: every byte that matters is
//! compared or decoded before any lossy step. A token with a non-UTF-8 byte cannot be a
//! base64url-strict token — the alphabet is ASCII — so such a token is `Malformed` in Go and is
//! rejected here as well; and the pre-parse rejects (`empty`, `\r\n`, blank secret) are byte
//! tests that the caller has already applied. The `Vec<u8>` secret keeps its exact bytes, since
//! those *are* the HMAC key.

use crate::gojson::{Object, Value};
use crate::gojwt;
use crate::revocation::{Clock, Revocations, SharedRevocations};

/// `jwtIssuer` (`auth.go:68`).
pub const JWT_ISSUER: &[u8] = b"eyvescloud";

/// `jwtAudience` (`auth.go:69`).
pub const JWT_AUDIENCE: &[u8] = b"eyvescloud-panel";

/// `redisgate.go:31` — `redisRevSubKey(name)`. The name is a claim value, so the key is bytes, not
/// a `&str`: Go would happily build `"eyves:rev:sub:" + "\xff"`.
pub fn redis_rev_sub_key(name: &[u8]) -> Vec<u8> {
    let mut key = Vec::with_capacity(b"eyves:rev:sub:".len() + name.len());
    key.extend_from_slice(b"eyves:rev:sub:");
    key.extend_from_slice(name);
    key
}

/// `redisgate.go:32` — `redisRevAdminKey(username)`. Note it is keyed by *username*, unlike the
/// sub-user key, so renaming an admin orphans their signal and re-arms their old tokens.
pub fn redis_rev_admin_key(username: &[u8]) -> Vec<u8> {
    let mut key = Vec::with_capacity(b"eyves:rev:adm:".len() + username.len());
    key.extend_from_slice(b"eyves:rev:adm:");
    key.extend_from_slice(username);
    key
}

/// `redisgate.go:33` — `redisRevAdminGlobalKey()`, the primary admin's rotated password.
pub const REDIS_REV_ADMIN_GLOBAL_KEY: &[u8] = b"eyves:rev:admver";

/// The version-signal half of `redisclient.Client`, as `redisConfirmSharedVersion` uses it.
///
/// Separate from [`SharedRevocations`] because the two need different read shapes: the session
/// table only asks *whether* a key exists, whereas a version signal has to return the value to
/// compare. `Err` covers a transport failure; `Ok(None)` is "key absent", which upstream treats as
/// "never rotated on any replica".
pub trait SharedVersions {
    fn get_version(&self, key: &[u8]) -> Result<Option<Vec<u8>>, String>;
}

/// `redisConfirmSharedVersion`: allow unless the shared store *positively* disagrees.
///
/// Three fail-open exits — read error, key absent, value not an integer — and one comparison. The
/// tombstone value `-1` is deliberately not special-cased here: it simply never equals a real
/// `token_version`, which is how a deleted account's tokens die on other replicas.
pub fn redis_confirm_shared_version(
    store: &dyn SharedVersions, key: &[u8], claim_version: i64,
) -> bool {
    match store.get_version(key) {
        Err(_) => true,
        Ok(None) => true,
        // `strconv.Atoi` of the value; a value like "3 " or "0x3" is an error, hence fail-open.
        Ok(Some(value)) => match atoi(&value) {
            Some(shared) => claim_version == shared,
            None => true,
        },
    }
}

/// `strconv.Atoi` on bytes: optional sign, then ASCII digits only, then `int` (64-bit) range.
pub(crate) fn atoi(value: &[u8]) -> Option<i64> {
    // Invalid UTF-8 cannot be an integer in Go either — `ParseInt` iterates runes and a
    // `RuneError` is not a digit — so refusing here matches rather than approximates.
    std::str::from_utf8(value).ok()?.parse::<i64>().ok()
}

/// One row of `config.AppConfig.SubUsers`, as far as this policy reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubUser {
    pub username: Vec<u8>,
    /// Go `int`. Negative is the deletion tombstone written by `notifySubUserDeleted`.
    pub token_version: i64,
    pub totp_required: bool,
    pub totp_enabled: bool,
}

/// One row of `config.AppConfig.Admins`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdminAccount {
    pub id: Vec<u8>,
    pub username: Vec<u8>,
    pub token_version: i64,
    pub disabled: bool,
}

/// The part of `config.AppConfig` this policy reads, as a value instead of a global under a mutex.
///
/// Upstream takes `AppConfigMu.RLock()` around exactly the field reads below; handing the snapshot
/// in by reference moves that requirement to whoever builds the value, which is RS-04's job.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub jwt_secret: Vec<u8>,
    pub admin_token_version: i64,
    pub sub_users: Vec<SubUser>,
    pub admins: Vec<AdminAccount>,
}

impl Snapshot {
    /// `config.GetJWTSecret()` guarded by `strings.TrimSpace(secret) == ""`.
    fn secret_is_blank(&self) -> bool {
        trim_space(&self.jwt_secret).is_empty()
    }

    /// `FindSubUserIndexByNameUnlocked`, reduced to the row.
    ///
    /// Upstream answers from a name→index cache that is *not* reset when the config snapshot is
    /// swapped, and whose rebuild path (`rebuildSubUserIndexLocked`) keeps the **last** row of a
    /// duplicated username while the cold linear scan it replaces keeps the **first**. The two
    /// agree unless a config carries two sub-users with the same name, which the write paths
    /// forbid (`SubUsernameTaken`). The port takes the first match, i.e. the cold-path answer, and
    /// records the divergence instead of reproducing a cache whose entries depend on the history of
    /// previous loads.
    fn find_sub_user(&self, username: &[u8]) -> Option<&SubUser> {
        if username.is_empty() {
            return None;
        }
        self.sub_users.iter().find(|u| u.username == username)
    }

    /// `FindAdminAccountByID`. The id is trimmed before matching, which is what makes the
    /// `admin-id-space` case (`" A1 "`) resolve to account `A1`.
    fn find_admin_by_id(&self, id: &[u8]) -> Option<&AdminAccount> {
        let id = trim_space(id);
        if id.is_empty() {
            return None;
        }
        self.admins.iter().find(|a| a.id == id)
    }
}

/// Everything `validatedSessionClaims` reads that is not an argument.
///
/// `now_us` is passed rather than taken from the clock inside `jwt.Parse`: upstream calls
/// `time.Now()` twice — once in the validator, once in `sessionRevoked` — and those two instants
/// could differ by microseconds. Pinning one is strictly more deterministic and changes no verdict,
/// because every corpus expiry is either 2001 or 2096.
pub struct Env<'a, C: Clock> {
    pub snap: &'a Snapshot,
    pub now_us: i64,
    pub revocations: &'a Revocations<C>,
    /// The shared session-revocation store, i.e. `sharedRedis()` for `sessionRevoked`.
    pub shared_sessions: Option<&'a dyn SharedRevocations>,
    /// The same client for the version signals. Split from `shared_sessions` only because the read
    /// shapes differ; a real adapter implements both.
    pub shared_versions: Option<&'a dyn SharedVersions>,
}

/// `tokenFromRequest` (`auth.go:273-285`).
///
/// `authorization` is `r.Header.Get("Authorization")` — `None` stands for "header absent", which Go
/// reports as `""`, and an empty value is not a `Bearer` token. `cookie` is the value of the
/// `eyvescloud_session` cookie ([`crate::cookie::SESSION_COOKIE_NAME`]) as `r.Cookie` found it, or
/// `None`.
///
/// The precedence is load-bearing: a client that sends both an `Authorization: Bearer` header and a
/// session cookie is authenticated by the header, *even when the header is not a valid token* — the
/// cookie is never consulted as a fallback, so the request fails rather than silently downgrading to
/// a different identity.
pub fn token_from_request(authorization: Option<&str>, cookie: Option<&str>) -> String {
    // Go's `strings.HasPrefix` + `TrimPrefix`, on the literal "Bearer " (7 bytes, one space).
    // `Bearer b` (no space), `bearer x` (wrong case) and `Bearerx` all fall through to the cookie.
    if let Some(rest) = authorization.filter(|h| h.starts_with("Bearer ")) {
        return rest["Bearer ".len()..].to_string();
    }
    cookie.map(|v| v.trim().to_string()).unwrap_or_default()
}

/// `validatedSessionClaims(tokenString, allowEnrollment)` (`auth.go:295-392`).
///
/// `Some(claims)` is upstream's `(claims, true)`; `None` covers every `(nil, false)`, and the
/// distinction between the reasons is recorded in `claims_matrix.csv` rather than in the return
/// value — as in Go, where the caller sees only a bool.
pub fn validated_session_claims<C: Clock>(
    token: &str, allow_enrollment: bool, env: &Env<'_, C>,
) -> Option<Object> {
    // 1. Shape of the credential itself.
    if token.is_empty() || token.contains(['\r', '\n']) {
        return None;
    }
    // 2. The fail-open guard.
    if env.snap.secret_is_blank() {
        return None;
    }

    // 3. `jwt.Parse` with the panel's four options and its keyFunc. `err != nil || !token.Valid`.
    let validation = gojwt::Validation {
        expected_iss: Some(JWT_ISSUER),
        expected_aud: Some(JWT_AUDIENCE),
        require_exp: true,
        leeway_us: 0,
    };
    let outcome = gojwt::parse_with_key(
        token,
        env.now_us,
        &validation,
        gojwt::hmac_keyfunc(&env.snap.jwt_secret),
    );
    if !outcome.is_valid() {
        return None;
    }

    // `claims, ok := token.Claims.(jwt.MapClaims)` — `ok` is true for every token `jwt.Parse`
    // returns as valid, but the map is still an `Option` here because that is what `gojwt` models.
    let Some(claims) = outcome.token.and_then(|t| t.claims) else {
        return None;
    };

    // 4. Logout. Checked before any account lookup, so a revoked token cannot reach a branch whose
    // verdict would depend on config state.
    if env.revocations.is_revoked(token, env.shared_sessions) {
        return None;
    }

    // 5. Sub-user tokens.
    if let Some(sub_user) = claim_str(&claims, b"sub_user") {
        let (has_version, claim_version) = claim_version(&claims);
        let Some(account) = env.snap.find_sub_user(sub_user) else {
            return None;
        };
        let via = claim_str(&claims, b"via").unwrap_or(b"");
        let enrollment = via == b"totp_enrollment";
        // The exact boolean expression from auth.go:332-334. Read it as: an enrollment token is
        // only good while enrollment is allowed *and* the account still has TOTP to finish; a
        // TOTP-bound account may not be entered by an `access_code` session, and may not be
        // entered at all while TOTP is required and not yet enrolled.
        if (enrollment && (!allow_enrollment || !account.totp_required || account.totp_enabled))
            || (account.totp_required && (!account.totp_enabled || via == b"access_code")
                && !enrollment)
        {
            return None;
        }
        if account.token_version > 0 && (!has_version || claim_version != account.token_version) {
            return None;
        }
        // The comment in Go is the reason this is not inside the `> 0` branch: a tombstone (-1)
        // must be able to stop a *v0* legacy token, which the local check waved through.
        if let Some(store) = env.shared_versions {
            if !redis_confirm_shared_version(store, &redis_rev_sub_key(sub_user), claim_version) {
                return None;
            }
        }
        return Some(claims);
    }

    // 6. Extra-admin tokens.
    if let Some(admin_id) = claim_str(&claims, b"admin_id") {
        let Some(account) = env.snap.find_admin_by_id(admin_id) else {
            return None;
        };
        if account.disabled {
            return None;
        }
        let (has_version, claim_version) = claim_version(&claims);
        // No `> 0` gate: an extra admin at version 0 still needs the claim to be present.
        if !has_version || claim_version != account.token_version {
            return None;
        }
        if let Some(store) = env.shared_versions {
            if !redis_confirm_shared_version(
                store,
                &redis_rev_admin_key(&account.username),
                account.token_version,
            ) {
                return None;
            }
        }
        return Some(claims);
    }

    // 7. Primary admin. `admin_token_version` starts at 0 and only becomes non-zero when the
    // password or username is rotated, at which point every token lacking the claim dies.
    let admin_version = env.snap.admin_token_version;
    if admin_version > 0 {
        let (has_version, claim_version) = claim_version(&claims);
        if !has_version || claim_version != admin_version {
            return None;
        }
        if let Some(store) = env.shared_versions {
            if !redis_confirm_shared_version(store, REDIS_REV_ADMIN_GLOBAL_KEY, admin_version) {
                return None;
            }
        }
    }

    Some(claims)
}

/// `claims[key].(string)`, non-empty — the `if s, _ := …; s != ""` idiom. A non-string value and an
/// empty string both mean "branch not taken", which is why `sub-user-num-claim` falls through to the
/// admin branches instead of being rejected.
fn claim_str<'a>(claims: &'a Object, key: &[u8]) -> Option<&'a [u8]> {
    claims
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// `v, hasVersion := claims["token_version"].(float64)` followed by `int(v)`.
fn claim_version(claims: &Object) -> (bool, i64) {
    match claims.get(b"token_version").and_then(Value::as_number) {
        Some(f) => (true, gojwt::float_to_int64(f)),
        None => (false, 0),
    }
}

/// `strings.TrimSpace` now lives in [`eyves_core::gostrings`] with the rest of the Go `strings`/`utf8`
/// primitives, so the config store and this crate share one implementation (RD-20). It stays re-exported
/// here because every call site in this crate reaches it through `crate::session`.
pub use eyves_core::gostrings::trim_space;
