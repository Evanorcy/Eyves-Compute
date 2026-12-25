// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/api/session_cookie.go:80-135`
// (`sessionRevocations`, `sessionRevocationKey`, `sessionRevoked`, `revokeSession`).
// Apache-2.0. See NOTICE.

//! Session revocation: the local table, its one-minute sweep, and the key handed to Redis.
//!
//! Upstream keeps a package-level `struct { sync.Mutex; expires map[string]time.Time;
//! sweep time.Time }` plus an optional shared (Redis) store, and it is the mechanism that makes
//! logout mean something for a 24 h JWT: the token itself stays cryptographically valid, so
//! every auth path has to consult this table.
//!
//! Three properties of the original are load-bearing and therefore pinned by
//! `tests/auth_contract.rs` rather than "improved":
//!
//! 1. **The credential is never stored.** [`session_revocation_key`] hashes the raw token and
//!    the digest — not the token — becomes the map key and the Redis key. A dump of either store
//!    is not a dump of live sessions.
//! 2. **TTLs are rounded *up*.** `revokeSession` computes
//!    `ceil((exp - now) / 1s)`, so Redis can never outlive the JWT, and the local table stores
//!    the absolute expiry rather than a TTL, which is why a clock step between two revocations
//!    cannot shorten a ban.
//! 3. **A shared-store read error means "not revoked".** `sessionRevoked` returns
//!    `err == nil && found`. That is fail-*open*: if Redis is down and the entry was only ever
//!    written to Redis (because this node's local table was restarted), a logged-out token is
//!    accepted again. The port reproduces it so that behaviour stays comparable during the
//!    grey-rollout, and the trait boundary below is where a stricter policy would be added —
//!    an implementation can log or count the error, which is what A-8 requires of us.
//!
//! Two representation choices differ from Go without changing any verdict:
//!
//! - Go's zero `time.Time` is year 1, so `now.Before(sweep)` on a fresh table is always false.
//!   The sweep instant here is `Option<i64>` and `None` plays that role; the two readings differ
//!   only for a clock set before year 1, which no `i64` microsecond value can express.
//! - Upstream never holds the mutex across a Redis call (`Unlock` before `c.Get`, and the lock is
//!   taken only after `SetEx`). The guard here is likewise scoped, so a store implementation that
//!   re-enters this module cannot deadlock.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Prefix of the shared-store key, verbatim from `sessionRevocationKey`.
pub const REVOCATION_KEY_PREFIX: &str = "eyves:rev:session:";

/// How long a swept table is left alone. `session_cookie.go:127` (`time.Minute`).
pub const SWEEP_INTERVAL_US: i64 = 60 * 1_000_000;

const MICROS_PER_SEC: i64 = 1_000_000;

/// Wall-clock source, in microseconds since the Unix epoch.
///
/// Injected so the replay test can drive the exact `now` sequence upstream would have seen;
/// `SystemClock` matches `eyves-core::clock::now_us` without pulling that crate in.
pub trait Clock {
    fn now_us(&self) -> i64;
}

/// The production clock.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_us(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_micros()).unwrap_or(i64::MAX))
            .unwrap_or(0)
    }
}

/// The shared (Redis) layer, reduced to what `sessionRevoked`/`revokeSession` actually use.
///
/// `get` returns *existence* only: the upstream value is the literal `"1"` and is never read.
/// `set_ex` gets the already-rounded TTL in whole seconds, so the rounding rule lives in one
/// place and cannot be re-implemented differently by the Redis adapter.
pub trait SharedRevocations {
    fn get(&self, key: &str) -> Result<bool, String>;
    fn set_ex(&self, key: &str, ttl_secs: i64) -> Result<(), String>;
}

/// Why a revocation could not be recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevokeError {
    /// The verified JWT carried no usable `exp`. Upstream: `errors.New("session has no valid
    /// expiration")`, which `HandleLogout` turns into a 503 — it is *not* a silent success.
    MissingExpiry,
    /// The shared store refused the write. The local table was left untouched, exactly as in
    /// Go, where the `SetEx` error returns before the map assignment.
    Shared(String),
}

impl std::fmt::Display for RevokeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RevokeError::MissingExpiry => f.write_str("session has no valid expiration"),
            RevokeError::Shared(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for RevokeError {}

/// `sessionRevocationKey`: `"eyves:rev:session:"` + lowercase hex SHA-256 of the raw token.
pub fn session_revocation_key(raw: &str) -> String {
    let digest = <sha2::Sha256 as sha2::Digest>::digest(raw.as_bytes());
    let mut out = String::with_capacity(REVOCATION_KEY_PREFIX.len() + digest.len() * 2);
    out.push_str(REVOCATION_KEY_PREFIX);
    for byte in digest {
        // A `String` formatter never fails, so the result is discarded explicitly rather than
        // with an `unwrap` the gate forbids.
        let _ = write!(out, "{byte:02x}");
    }
    out
}

struct Local {
    expires: BTreeMap<String, i64>,
    sweep: Option<i64>,
}

/// The local half of the revocation table.
///
/// Equivalent to `sessionRevocations` as a receiver instead of a global. The shared store is a
/// per-call argument because upstream looks it up per call too — `sharedRedis()` may legitimately
/// return `nil` on one request and a client on the next (operator configures Redis at runtime),
/// and single-node installs never have one at all.
pub struct Revocations<C: Clock> {
    clock: C,
    local: Mutex<Local>,
}

impl<C: Clock> Revocations<C> {
    pub fn new(clock: C) -> Self {
        Self {
            clock,
            local: Mutex::new(Local {
                expires: BTreeMap::new(),
                sweep: None,
            }),
        }
    }

    /// `sessionRevoked`.
    pub fn is_revoked<S: SharedRevocations + ?Sized>(
        &self,
        raw: &str,
        shared: Option<&S>,
    ) -> bool {
        let key = session_revocation_key(raw);
        let now = self.clock.now_us();
        let local = {
            let guard = self.lock();
            guard.expires.get(&key).is_some_and(|&exp| now < exp)
        };
        if local {
            return true;
        }
        // Fail-open on error — see the module doc, point 3. This is upstream's
        // `return err == nil && found`.
        match shared {
            Some(store) => store.get(&key).unwrap_or(false),
            None => false,
        }
    }

    /// `revokeSession`. `None` expiry reproduces the "no valid expiration" error rather than
    /// being treated as "never expires".
    /// `expiry` is the `exp` claim of the verified token in microseconds; `None` stands for
    /// "missing or unparseable" (`claims.GetExpirationTime()` returning `nil` or an error).
    pub fn revoke<S: SharedRevocations + ?Sized>(
        &self,
        raw: &str,
        expiry: Option<i64>,
        shared: Option<&S>,
    ) -> Result<(), RevokeError> {
        let Some(exp) = expiry else {
            return Err(RevokeError::MissingExpiry);
        };
        let now = self.clock.now_us();
        if now >= exp {
            // Already dead: nothing to revoke, and nothing must be written. Upstream returns
            // *before* touching Redis here, so a logout of an expired token is not a store
            // round-trip.
            return Ok(());
        }
        let key = session_revocation_key(raw);
        if let Some(shared) = shared {
            // `ceil((exp - now) / 1s)` — the same expression, on microsecond inputs.
            let ttl = ceil_secs(exp - now);
            shared.set_ex(&key, ttl).map_err(RevokeError::Shared)?;
        }
        let mut guard = self.lock();
        if !guard.sweep.is_some_and(|sweep| now < sweep) {
            guard.expires.retain(|_, at| now < *at);
            guard.sweep = now.checked_add(SWEEP_INTERVAL_US);
        }
        guard.expires.insert(key, exp);
        Ok(())
    }

    /// Sorted snapshot of the local table, for tests and for whatever replaces the debug endpoint.
    pub fn snapshot(&self) -> Vec<(String, i64)> {
        self.lock().expires.iter().map(|(k, v)| (k.clone(), *v)).collect()
    }

    /// When the next sweep is allowed; `None` while no revocation has ever been recorded.
    pub fn next_sweep_us(&self) -> Option<i64> {
        self.lock().sweep
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Local> {
        // A poisoned mutex means a previous holder panicked while mutating the table; upstream
        // would have crashed the process at that point anyway. Recovering the guard keeps a
        // panic in the Redis adapter from taking the panel down, and the map itself cannot
        // produce a mid-operation panic (no user code runs under the lock).
        self.local.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Round a positive microsecond span up to whole seconds.
fn ceil_secs(us: i64) -> i64 {
    (us + MICROS_PER_SEC - 1) / MICROS_PER_SEC
}
