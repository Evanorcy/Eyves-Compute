// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/api/ratelimit.go:17-147`, with the shared-window
// contract read out of `backend/internal/api/redisgate.go:22-35` and
// `backend/internal/redisclient/redisclient.go:256-293`. Apache-2.0. See NOTICE.

//! The failed-login throttle: one sliding window per identity, one fixed window in Redis, and a
//! deliberate refusal to remember anything the caller did not earn.
//!
//! Upstream keeps this out of `internal/apiratelimit` on purpose — that limiter, ported as
//! `eyves-auth`'s `ratelimit`, is the *API-key* quota with its own two namespaces and its own
//! 60-second window. This one guards
//! the login form, keyed by `client IP + username / access code` as composed by the caller, and its
//! whole security value is in the two branches that *do not* write anything.
//!
//! Six behaviours are load-bearing and therefore pinned by `tests/http_contract.rs`:
//!
//! 1. **An untracked identity is allowed without creating a bucket** (ratelimit.go:54-60). Go returns
//!    before the map is touched, so a flood of 400s and malformed logins from spoofed IPs cannot grow
//!    `fails`. This is the reason `allow` is not "read the bucket, default to empty".
//! 2. **`recordFail` never prunes** (ratelimit.go:84). It appends unconditionally, so a denied
//!    identity keeps accumulating timestamps and its bucket only shrinks inside `allow`. A port that
//!    prunes here would silently extend the window for a client that is already locked out.
//! 3. **`maxFail <= 0` is not "disabled"** (ratelimit.go:72). Once an identity is tracked, `len(kept)
//!    < maxFail` is false for every kept count, so *any* recorded failure locks it out forever — while
//!    an untracked identity still passes rule 1. The production defaults (5 / 10 minutes) never hit
//!    this, but a mis-set limiter does.
//! 4. **The identity cap has two passes and only `recordFail` runs them** (ratelimit.go:104-137):
//!    first drop the entries that aged out and delete the buckets that went empty, then, *if still*
//!    over budget, delete `len - maxKeys` identities outright. `allow` prunes its own bucket but never
//!    calls the cap, so the map can sit one key over budget until the next recorded failure.
//! 5. **With Redis answering, the shared count is the only truth** (ratelimit.go:34-49). A missing key
//!    allows, a non-numeric value allows, and none of those paths touch the memory map. The fallback to
//!    the in-process window happens *only* on a transport or server error — that asymmetry is what
//!    stops `fails` from growing with attacker-chosen keys while Redis is up.
//! 6. **The reply type decides whether a value exists at all** (`redisclient.go:256-264`): `Get`
//!    type-asserts the RESP reply to `string`, so a nil bulk, an integer, or an array all mean
//!    "missing" and allow. `strconv.Atoi` then rejects spaces and anything outside `i64`, so
//!    `9223372036854775808` also allows. A principal that can write the window key can therefore turn
//!    the throttle off; the port reproduces that rather than "fixing" it, because a fixed port would
//!    disagree with every other replica still running Go.
//!
//! Three representation choices, none of which changes a verdict:
//!
//! - Time is `i64` **microseconds** rather than Go's `time.Time` (manual constraint A-6). Upstream
//!   reads `time.Now()` three times per call — in `allow`, in `recordFail`, and again inside
//!   `enforceCapLocked` — and the port is handed one instant per call instead. The comparisons are
//!   against a 10-minute window, so collapsing those reads to one cannot change any outcome the
//!   panel can reach.
//! - Go's `allow` keeps `kept := hits[:0]`, reusing the backing array. The filter is expressed as a
//!   `Vec` rebuild; same survivors, same order.
//! - `LoginLimiter::enforce_cap`'s (i.e. `enforceCapLocked`'s) second pass deletes `overflow`
//!   identities, and Go picks them by map iteration order, which is **randomised**. The port walks a
//!   `BTreeMap` and so picks the lexicographically smallest. Only the *number* of surviving
//!   identities is a contract — the corpus records bucket-size multisets for exactly this reason, and
//!   no caller may rely on which identities were dropped.
//!

use std::collections::BTreeMap;

/// `redisLoginWindowKey` (redisgate.go:34). The prefix is a cross-process contract: a Redis-shared
/// panel and a restarting replica must count into the same key.
pub const LOGIN_WINDOW_KEY_PREFIX: &str = "eyves:rl:login:";

/// `loginLimiter.window` (ratelimit.go:26): ten minutes, in microseconds.
pub const DEFAULT_WINDOW_US: i64 = 10 * 60 * 1_000_000;

/// `loginLimiter.maxFail` (ratelimit.go:27).
pub const DEFAULT_MAX_FAIL: i64 = 5;

/// `loginLimiter.maxKeys` (ratelimit.go:28): tracked identities before the cap runs.
pub const DEFAULT_MAX_KEYS: i64 = 10_000;

/// The status `loginRateLimited` writes (ratelimit.go:143).
pub const LOGIN_RATE_LIMITED_STATUS: u16 = 429;

/// `jsonResponse` sets this exact value (`auth.go:262`) — no `charset` parameter, unlike
/// `http.Error`'s `text/plain; charset=utf-8`.
pub const JSON_CONTENT_TYPE: &str = "application/json";

/// The frozen 429 message. `loginRateLimited` is the only writer, and `apiv2_auth.go:63,143` emits
/// the same text through `v2Error`, so v1 and v2 disagree only in envelope shape, never in wording.
pub const LOGIN_RATE_LIMITED_MESSAGE: &str = "登录尝试过于频繁，请稍后再试";

/// The body Go actually puts on the wire: `APIResponse{Success:false, Message:…}` through
/// `json.NewEncoder`, which omits the empty `code`/`data` fields and appends a newline.
///
/// A literal rather than an encoder call, because that is what it is upstream too — the message is a
/// constant, so the whole body is. `login_denial_body_is_the_envelope_encoding` re-derives it from
/// `eyves_core::error::LegacyEnvelope` to prove the two have not drifted apart, and
/// `tests/http_contract.rs` compares it against the bytes `httptest` recorded.
///
/// `json.Encoder` also escapes `<`, `>` and `&` by default; `serde_json` does not. This message
/// contains none of them, so the two encoders agree byte-for-byte, and the test would catch it if a
/// rewording ever broke that.
pub const LOGIN_RATE_LIMITED_BODY: &str =
    "{\"success\":false,\"message\":\"登录尝试过于频繁，请稍后再试\"}\n";

/// `sharedRedis()`'s error channel. Go returns an `error` and every caller tests only
/// `err == nil`, so the port keeps the text for logs without pretending to classify it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedError(pub String);

/// The Redis seam this limiter needs — the three methods `redisgate.go` reaches for.
///
/// `get` returns `Ok(None)` for *anything that is not a bulk/simple-string reply*, which is what
/// `redisclient.go:256-264`'s `reply.(string)` type assertion means in Go: `$-1`, `:7` and `*…` all
/// collapse into "the key is not there".
pub trait SharedWindow {
    /// `(val, ok, err)` from `(*Client).Get`.
    fn get(&self, key: &str) -> Result<Option<String>, SharedError>;

    /// `(*Client).IncrWindow`: `EVAL <fixed-window lua> 1 <key> <ttl-seconds>`.
    fn incr_window(&self, key: &str, ttl_secs: i64) -> Result<i64, SharedError>;

    /// `(*Client).Del`.
    fn del(&self, key: &str) -> Result<(), SharedError>;
}

/// `loginRateLimiter` (ratelimit.go:17-23): identity → failure instants, oldest first.
///
/// Go serialises with a `sync.Mutex`; the port takes `&mut self` so the caller owns the lock, which
/// is also what makes the state inspectable from a test.
#[derive(Clone, Debug)]
pub struct LoginLimiter {
    window_us: i64,
    max_fail: i64,
    max_keys: i64,
    fails: BTreeMap<String, Vec<i64>>,
}

impl Default for LoginLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl LoginLimiter {
    /// `loginLimiter` (ratelimit.go:25-30), the package-global instance.
    pub fn new() -> Self {
        Self {
            window_us: DEFAULT_WINDOW_US,
            max_fail: DEFAULT_MAX_FAIL,
            max_keys: DEFAULT_MAX_KEYS,
            fails: BTreeMap::new(),
        }
    }

    /// A limiter with explicit fields, for the corpus. Go has no constructor — the struct is built
    /// by the package-level composite literal above and mutated directly by tests.
    pub fn with_limits(window_us: i64, max_fail: i64, max_keys: i64) -> Self {
        Self { window_us, max_fail, max_keys, fails: BTreeMap::new() }
    }

    /// `l.allow` (ratelimit.go:33-73): may this identity attempt a login right now?
    ///
    /// `shared` is `None` when `EYVESCLOUD_REDIS_ADDR` is unset, which is exactly what
    /// `sharedRedis()` returns in that case (`redisgate.go:22`).
    pub fn allow(&mut self, key: &str, now_us: i64, shared: Option<&dyn SharedWindow>) -> bool {
        if let Some(c) = shared {
            match c.get(&login_window_key(key)) {
                // Redis answered: the shared count is the only truth. Every branch here returns, so
                // a Redis *hit* can never fall through to the memory window.
                Ok(None) => return true,
                Ok(Some(val)) => match val.parse::<i64>() {
                    Ok(cur) => return cur < self.max_fail,
                    Err(_) => return true,
                },
                // Redis failed: fall back to this process's sliding window (fail-open by design).
                Err(_) => {}
            }
        }
        let cutoff = now_us - self.window_us;
        let Some(hits) = self.fails.get(key) else {
            // Rule 1: no bucket, no write. Creating one here would let an attacker size the map.
            return true;
        };
        let kept: Vec<i64> = hits.iter().copied().filter(|&t| t > cutoff).collect();
        let live = kept.len() as i64;
        if kept.is_empty() {
            self.fails.remove(key);
        } else {
            self.fails.insert(key.to_string(), kept);
        }
        live < self.max_fail
    }

    /// `l.recordFail` (ratelimit.go:76-86): register a failed attempt.
    ///
    /// The window handed to Redis is `int64(l.window/time.Second)` (ratelimit.go:78) — 600 seconds at
    /// the production default — and it is the *whole* window, not the time left in it.
    pub fn record_fail(&mut self, key: &str, now_us: i64, shared: Option<&dyn SharedWindow>) {
        if let Some(c) = shared {
            if c.incr_window(&login_window_key(key), self.window_us / 1_000_000).is_ok() {
                return;
            }
        }
        // Unconditional append: no prune, no cap check on this line.
        self.fails.entry(key.to_string()).or_default().push(now_us);
        self.enforce_cap(now_us);
    }

    /// `l.reset` (ratelimit.go:89-98): a successful login clears the identity.
    pub fn reset(&mut self, key: &str, shared: Option<&dyn SharedWindow>) {
        if let Some(c) = shared {
            if c.del(&login_window_key(key)).is_ok() {
                return;
            }
        }
        self.fails.remove(key);
    }

    /// `enforceCapLocked` (ratelimit.go:104-137).
    fn enforce_cap(&mut self, now_us: i64) {
        if self.max_keys <= 0 || (self.fails.len() as i64) <= self.max_keys {
            return;
        }
        let cutoff = now_us - self.window_us;
        // 1) reclaim the identities whose failures have all aged out.
        self.fails.retain(|_, hits| {
            hits.retain(|&t| t > cutoff);
            !hits.is_empty()
        });
        // 2) still over budget: drop `overflow` identities outright.
        if (self.fails.len() as i64) <= self.max_keys {
            return;
        }
        let overflow = self.fails.len() as i64 - self.max_keys;
        for _ in 0..overflow {
            let Some(first) = self.fails.keys().next().cloned() else {
                break;
            };
            self.fails.remove(&first);
        }
    }

    /// Tracked identities — the quantity `maxKeys` bounds. Not in the Go surface (the map is
    /// unexported), but without it rules 1 and 4 are unobservable, and an unbounded map here is a
    /// memory DoS on an attacker-chosen identity namespace.
    pub fn identities(&self) -> usize {
        self.fails.len()
    }

    /// Bucket lengths, ascending. Mirrors what the corpus stores, so the eviction-order caveat above
    /// is visible in the fixture rather than hidden in a Rust-only detail.
    pub fn bucket_sizes(&self) -> Vec<usize> {
        let mut sizes: Vec<usize> = self.fails.values().map(Vec::len).collect();
        sizes.sort_unstable();
        sizes
    }

    /// The stored instants for one identity, for assertions.
    pub fn bucket(&self, key: &str) -> Option<&[i64]> {
        self.fails.get(key).map(Vec::as_slice)
    }

    /// Put a failure history into the map, which is what the corpus's `s|<key>|<offsets>` op does by
    /// reaching into the unexported field from inside package `api`.
    ///
    /// Not production API: it exists so the differential replay can start from the same state the
    /// Go harness started from. Production only ever grows the map through [`LoginLimiter::record_fail`].
    pub fn seed_bucket(&mut self, key: &str, instants: Vec<i64>) {
        if instants.is_empty() {
            self.fails.remove(key);
        } else {
            self.fails.insert(key.to_string(), instants);
        }
    }

    /// Drop every tracked identity — the corpus's keyless `c` op, which models a process restart.
    ///
    /// Same test-only caveat as [`LoginLimiter::seed_bucket`]: upstream has no way to empty `fails`
    /// short of replacing the limiter, and that is exactly why the replay needs one.
    pub fn clear(&mut self) {
        self.fails.clear();
    }
}

/// `loginWindowKey` (redisgate.go:34).
pub fn login_window_key(identity: &str) -> String {
    format!("{LOGIN_WINDOW_KEY_PREFIX}{identity}")
}

/// `loginRateLimited` (ratelimit.go:141-147): the whole HTTP-visible decision, minus the writer.
///
/// `Some(denial)` means the request was answered with 429 and must not proceed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginDenial {
    /// Always [`LOGIN_RATE_LIMITED_STATUS`].
    pub status: u16,
    /// Always [`JSON_CONTENT_TYPE`].
    pub content_type: &'static str,
    /// Always [`LOGIN_RATE_LIMITED_BODY`].
    pub body: &'static str,
}

/// `loginRateLimited` (ratelimit.go:141-147).
pub fn login_rate_limited(
    limiter: &mut LoginLimiter, identity: &str, now_us: i64, shared: Option<&dyn SharedWindow>,
) -> Option<LoginDenial> {
    if limiter.allow(identity, now_us, shared) {
        return None;
    }
    Some(LoginDenial {
        status: LOGIN_RATE_LIMITED_STATUS,
        content_type: JSON_CONTENT_TYPE,
        body: LOGIN_RATE_LIMITED_BODY,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use eyves_core::error::LegacyEnvelope;

    /// The literal above must stay what the envelope type encodes. If `APIResponse`'s field order,
    /// the `omitempty` set, or the wording ever changes, this is where it surfaces — not in a
    /// production response.
    #[test]
    fn login_denial_body_is_the_envelope_encoding() {
        let envelope: LegacyEnvelope<()> = LegacyEnvelope::err("", LOGIN_RATE_LIMITED_MESSAGE);
        let encoded = serde_json::to_string(&envelope).expect("infallible for this envelope");
        assert_eq!(encoded + "\n", LOGIN_RATE_LIMITED_BODY);
    }
}
