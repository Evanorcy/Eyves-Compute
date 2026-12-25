// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/apiratelimit/apiratelimit.go:16-92`.
// Apache-2.0. See NOTICE.

//! The API-key sliding-window limiter: two namespaces, one bounded map, fail-open at the edges.
//!
//! Upstream uses it at exactly one place — `apikey.go:674`, where a denial becomes
//! `Retry-After: 60` plus a 429 — and the rest of the surface (`Allow`, `RetryAfter`) is package
//! API that the panel does not currently call. Both are ported anyway because the *bucket key
//! format* is what a future shared-Redis port has to agree with, and because a limiter that only
//! half works is a rate-limit bypass.
//!
//! Four behaviours are load-bearing and therefore pinned by `tests/auth_contract.rs`:
//!
//! 1. **The window is a sliding log, not a counter.** Buckets hold timestamps and the prune keeps
//!    `t.After(cutoff)` (apiratelimit.go:71), so an entry *exactly* at `now-60s` is dropped. A
//!    fixed-window reimplementation would let a burst through at the minute boundary.
//! 2. **A rejected request is not recorded.** `allow` appends only on the accepting branch
//!    (apiratelimit.go:76-79). Flooding an already-limited key does not push its own window out —
//!    which also means `RetryAfter` cannot be inflated by an attacker.
//! 3. **Pruning happens even on rejection.** `l.win[bucketKey] = kept` (apiratelimit.go:75) runs
//!    before the `len(kept) >= perMinute` test, so the trimmed slice is what stays in the map.
//!    Skipping that step would leave dead timestamps behind and make a limited key permanently
//!    limited.
//! 4. **`perMinute <= 0` means unlimited**, checked before any locking (apiratelimit.go:62) — such a
//!    call does not create a bucket and does not consume quota.
//!
//! Three representation choices, none of which changes a verdict:
//!
//! - Time is `i64` **microseconds** rather than Go's `time.Time`/nanosecond `time.Duration`, per
//!   manual constraint A-6. Every upstream input to this limiter comes from `time.Now()`, so the
//!   low three digits were never load-bearing; `RetryAfter` in particular can now only be accurate
//!   to 1 µs. The panel does not read it (it writes the constant `"60"`).
//! - Go injects its clock through the exported `Now func() time.Time` field. Here the instant is an
//!   explicit argument instead, which removes both the `nil` case (`New` always sets it, but a
//!   hand-built `Limiter{}` panics on the first call in Go) and the shared-mutable-field hazard.
//! - Upstream serialises with a `sync.Mutex`; the port takes `&mut self`, so the caller owns the
//!   lock. That is required anyway: Go's `Limiter` would `nil`-map panic if built without `New`.

use std::collections::BTreeMap;

/// `windowSeconds` (apiratelimit.go:16): the fixed window length, in seconds.
pub const WINDOW_SECONDS: i64 = 60;

/// `len(l.win) > 5000` (apiratelimit.go:80): the bucket count above which a sweep runs.
///
/// The sweep is what keeps an attacker-controlled key namespace from growing the map without
/// bound, and it is *not* the same test as the per-bucket prune — see [`Limiter::allow`].
pub const GC_THRESHOLD: usize = 5000;

const MICROS_PER_SEC: i64 = 1_000_000;

/// `Limiter` (apiratelimit.go:19-24): bucket key → accepted timestamps, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Limiter {
    win: BTreeMap<String, Vec<i64>>,
}

impl Limiter {
    /// `New` (apiratelimit.go:27-32).
    pub fn new() -> Self {
        Self { win: BTreeMap::new() }
    }

    /// `Allow` (apiratelimit.go:35-37) — the per-client-IP quota, bucket namespace `ip:`.
    pub fn allow(&mut self, client_key: &str, per_minute: i32, now_us: i64) -> bool {
        self.allow_bucket(&format!("ip:{client_key}"), per_minute, now_us)
    }

    /// `AllowKey` (apiratelimit.go:40-42) — the per-API-key quota, bucket namespace `key:`.
    ///
    /// The namespaces are why the same identifier cannot exhaust both: `Allow("a", n)` and
    /// `AllowKey("a", n)` are different buckets upstream (apiratelimit.go:36, 41).
    pub fn allow_key(&mut self, key_id: &str, per_minute: i32, now_us: i64) -> bool {
        self.allow_bucket(&format!("key:{key_id}"), per_minute, now_us)
    }

    /// `RetryAfter` (apiratelimit.go:45-59), in microseconds.
    ///
    /// Takes the **composed** bucket key (`ip:`/`key:` prefix included), exactly as Go does — that
    /// is an upstream footgun, not a porting choice, and no caller in the panel passes it a bare
    /// identifier. It is a pure read: unlike [`Limiter::allow`] it never prunes, so a stale bucket
    /// yields 0 through the `oldest.After(cutoff)` test rather than being cleaned up.
    pub fn retry_after_us(&self, bucket_key: &str, now_us: i64) -> i64 {
        let Some(ts) = self.win.get(bucket_key) else {
            return 0;
        };
        let Some(&oldest) = ts.first() else {
            return 0;
        };
        let cutoff = now_us - WINDOW_SECONDS * MICROS_PER_SEC;
        if oldest > cutoff {
            // Go: oldest.Add(window).Sub(now) — a positive duration, sub-second precision intact.
            oldest + WINDOW_SECONDS * MICROS_PER_SEC - now_us
        } else {
            0
        }
    }

    /// `Limiter.allow` (apiratelimit.go:61-84).
    fn allow_bucket(&mut self, bucket_key: &str, per_minute: i32, now_us: i64) -> bool {
        if per_minute <= 0 {
            return true;
        }
        let cutoff = now_us - WINDOW_SECONDS * MICROS_PER_SEC;
        // Go: `kept := l.win[bucketKey][:0]` then append the survivors, which reuses the backing
        // array. A missing bucket is `nil[:0]` — empty, and still written back as an entry.
        let mut kept = match self.win.remove(bucket_key) {
            Some(mut ts) => {
                ts.retain(|&t| t > cutoff);
                ts
            }
            None => Vec::new(),
        };
        if kept.len() >= per_minute as usize {
            // Rejected: the request is *not* recorded (the append at apiratelimit.go:79 is only
            // reached on the accepting branch), but the pruned slice is what stays in the map.
            self.win.insert(bucket_key.to_string(), kept);
            return false;
        }
        kept.push(now_us);
        self.win.insert(bucket_key.to_string(), kept);
        if self.win.len() > GC_THRESHOLD {
            self.gc_locked(cutoff);
        }
        true
    }

    /// `gcLocked` (apiratelimit.go:86-92): drop buckets whose *newest* entry has aged out.
    ///
    /// `Before(cutoff)` is strict, matching the per-bucket prune, and an empty bucket is dropped
    /// unconditionally — Go guards the index with `len(times) == 0 ||` first.
    fn gc_locked(&mut self, cutoff_us: i64) {
        self.win.retain(|_, times| match times.last() {
            Some(&last) => last >= cutoff_us,
            None => false,
        });
    }

    /// Number of live buckets — the quantity [`GC_THRESHOLD`] bounds.
    ///
    /// Not in the Go surface (the map is unexported), but without it the sweep is unobservable, and
    /// an unbounded map here is a memory DoS on an attacker-chosen key namespace.
    pub fn bucket_count(&self) -> usize {
        self.win.len()
    }
}
