// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/config/store_fingerprint.go:29-234` — the `fpNode`
// plan, the `fpHasher` FNV-1a loop and `fingerprint`/`fpFeed`.
//
// The generated half (the per-struct feeds) is `cfg_model/<group>_fp.rs`, written by
// /tmp/eyves-impl/tools/gen_cfg_model.py from the same field inventory as the JSON writers.
//
// Differential fixture: crates/eyves-core/tests/cfg_fingerprint.csv, recorded by
// refbackend/internal/config/rustoracle_fingerprint_test.go against the real `fingerprint()`. See NOTICE.

//! The `app_meta` **change detector**: a stable hash of a plaintext config value, and the reason an
//! unchanged panel does not rewrite (or re-encrypt) ~80 rows on every save.
//!
//! Upstream's comment (store_fingerprint.go:12-27) records the cost that produced this design: the first
//! version marshalled to JSON and hashed that — about 9.5 µs per `Container`, inside `AppConfigMu`'s *write*
//! lock. So the encoder here is not JSON and the order is not declaration order: each type is compiled once
//! into a plan that groups its fields by `reflect.Kind`, and the steady-state loop does `v.Field(idx)` plus
//! fixed-width writes — no `FieldByName`, no string escaping, no allocation.
//!
//! ```text
//! struct  → all string fields, then all int, then uint, then float64, then bool,
//!           then every remaining field (slice / map / pointer / struct) in declaration order
//! slice   → uint64(len), then each element
//! map     → uint64(len), then key and value per entry, entries ordered by the printed key
//! pointer → marker 2 when nil, else marker 3 then the pointee
//! string  → uint64(len) then the raw bytes
//! int, uint → 8 bytes, least significant first;  float64 → math.Float64bits;  bool → marker 1 / 0
//! ```
//!
//! The grouping is `buildFPPlan`'s `switch f.Type.Kind()` (store_fingerprint.go:73-86) and the emission order
//! is the five loops in `fpFeed` (`:170-191`) — strings before ints before uints before floats before bools
//! before sub-nodes. None of that is stylistic: the hash is the *only* thing `diffMeta` looks at, so a port
//! that fed fields in declaration order would still write valid JSON and still be wrong, and the wrongness
//! would be a full table rewrite on every save rather than an error. It is therefore a **second** standard
//! over the same struct, distinct from [`crate::goenc`]'s declaration-order JSON; `cfg_model.csv` pins one and
//! `cfg_fingerprint.csv` pins the other.
//!
//! # Two properties an operator needs to know
//!
//! * **`nil` and empty are the same hash.** A slice node writes `uint64(v.Len())`, and Go's `Len()` is 0 for a
//!   nil slice, so `Containers == nil` and `Containers == []Container{}` fingerprint identically — and the
//!   incremental save then skips a row whose stored text really does change from `null` to `[]`. Same for a
//!   nil vs empty map. A *pointer* is the opposite case: it writes a marker first, so `nil` and
//!   `&false` differ. Pinned by the fixture's `zero` / `empty` rows, which share a hash for exactly this
//!   reason.
//! * **The plan is complete but not tag-aware.** `buildFPPlan` walks `NumField()` with no `json` tag filter,
//!   so a `json:"-"` field participates in the hash even though the writer never emits it. That direction is
//!   harmless — a changed hidden field costs one rewrite of identical bytes — and it is why this port feeds
//!   `SubUser.Token` as well.
//!
//! # What is not ported, and why nothing reaches it
//!
//! Go has two degradation arms. A struct with any **unexported** field becomes `opaque` and hashes as
//! `fmt.Sprintf("%v", …)` (`:64-68`), and any kind outside the list above — `interface`, array, `complex`,
//! `chan`, `func`, a non-string map key — falls through `buildFPPlan`'s `default` to the same `%v` encoding
//! (`:106-107`, `:230-232`). Neither is reachable from the `app_meta` closure: the generator's inventory
//! reports 943 fields over 76 structs, none unexported, none an interface, none a fixed-size array, and every
//! map keyed by `string` (the three aliases `Action`/`Direction`/`Protocol` are `string` kinds, so they join
//! the string group). `emit_fp` asserts that census on every run and stops rather than emitting an approximate
//! feed if a field ever needs the `%v` arm — a `%v` of a Go struct is not a defined format (it prints
//! `{a b 0}` with no field names), so approximating it would be guessing.

use std::collections::BTreeMap;

/// `fpFNVOffset` (store_fingerprint.go:115).
pub const FNV_OFFSET: u64 = 14695981039346656037;
/// `fpFNVPrime` (store_fingerprint.go:116).
pub const FNV_PRIME: u64 = 1099511628211;

/// The one-byte discriminants `fpFeed` writes (`store_fingerprint.go:146-151`). These are stored-key
/// semantics, not internals: changing one silently changes every fingerprint, i.e. every row rewrites once.
pub const MARK_FALSE: u8 = 0;
pub const MARK_TRUE: u8 = 1;
pub const MARK_NIL: u8 = 2;
pub const MARK_SOME: u8 = 3;

/// How many write tokens `cfg_fingerprint.csv`'s trace column holds. Longer streams are cut at this count and
/// marked with `...`, which keeps the fixture readable while still naming the field group that produced a
/// difference; the hash column covers everything the trace leaves out.
pub const TRACE_TOKENS: usize = 200;

/// `fpHasher` — FNV-1a 64, inline: one `xor` and one wrapping multiply per byte (`:121-124`).
///
/// The second field exists only for the fixture. [`Self::hex`] is the answer Go stores; the token list is a
/// diagnostic that says *which* write differed, and it records the three field-level calls
/// (`write_string`/`write_uint64`/`write_marker`) rather than the eight byte steps a `uint64` expands into.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FpHasher {
    sum: u64,
    tokens: Option<Vec<String>>,
}

impl Default for FpHasher {
    fn default() -> Self {
        Self::new()
    }
}

impl FpHasher {
    /// `newFPHasher()`.
    pub fn new() -> Self {
        FpHasher { sum: FNV_OFFSET, tokens: None }
    }

    /// The same hasher, recording write tokens for the fixture's second column.
    pub fn tracing() -> Self {
        FpHasher { sum: FNV_OFFSET, tokens: Some(Vec::new()) }
    }

    /// Whether the stream overran the trace budget.
    pub fn truncated(&self) -> bool {
        self.tokens.as_ref().is_some_and(|t| t.len() > TRACE_TOKENS)
    }

    fn step(&mut self, b: u8) {
        self.sum ^= u64::from(b);
        self.sum = self.sum.wrapping_mul(FNV_PRIME);
    }

    fn token(&mut self, text: String) {
        if let Some(list) = &mut self.tokens {
            list.push(text);
        }
    }

    /// `(*fpHasher).writeUint64`: eight bytes, least significant first (`:127-132`).
    pub fn write_uint64(&mut self, u: u64) {
        let mut v = u;
        for _ in 0..8 {
            self.step(v as u8);
            v >>= 8;
        }
        self.token(format!("u{u:x};"));
    }

    /// `(*fpHasher).writeString`: length prefix, then the raw bytes. The prefix is what keeps `("a","bc")`
    /// from colliding with `("ab","c")` (`:135-141`), and the length is in **bytes**, because a Go string is a
    /// byte slice rather than a sequence of runes.
    pub fn write_string(&mut self, s: &[u8]) {
        self.write_uint64(s.len() as u64);
        for &b in s {
            self.step(b);
        }
        self.token(format!("s{}:{};", s.len(), String::from_utf8_lossy(s)));
    }

    /// `(*fpHasher).writeMarker` — one byte (`:144`), no length prefix.
    pub fn write_marker(&mut self, m: u8) {
        self.step(m);
        self.token(format!("m{m};"));
    }

    /// `strconv.FormatUint(h.sum, 16)` — lowercase, unpadded, no `0x`.
    pub fn hex(&self) -> String {
        format!("{:x}", self.sum)
    }

    /// The first [`TRACE_TOKENS`] tokens, plus `...` when there were more.
    pub fn trace(&self) -> String {
        match &self.tokens {
            None => String::new(),
            Some(list) if list.len() <= TRACE_TOKENS => list.concat(),
            Some(list) => format!("{}...", list[..TRACE_TOKENS].concat()),
        }
    }
}

/// The value-side of the plan: "the bytes Go would feed for this value".
///
/// There is no plan *object* here, deliberately. Upstream needs a `sync.Map` keyed by `reflect.Type` because
/// its plan is discovered at run time; here the grouping comes out of the same generator pass that declares
/// the fields, so a plan and its type cannot disagree (RD-20) and a run-time cache would only be a second
/// answer to one question.
pub trait Fp {
    /// `fpFeed(h, fpPlanFor(type), v)`.
    fn fp_feed(&self, h: &mut FpHasher);
}

impl Fp for String {
    fn fp_feed(&self, h: &mut FpHasher) {
        h.write_string(self.as_bytes());
    }
}

impl Fp for str {
    fn fp_feed(&self, h: &mut FpHasher) {
        h.write_string(self.as_bytes());
    }
}

impl Fp for bool {
    fn fp_feed(&self, h: &mut FpHasher) {
        h.write_marker(if *self { MARK_TRUE } else { MARK_FALSE });
    }
}

impl Fp for i64 {
    /// `uint64(v.Int())`: a negative int keeps all its one bits, so the cast is `as u64` and not a
    /// truncation, an absolute value, or a sign-bit marker of its own.
    fn fp_feed(&self, h: &mut FpHasher) {
        h.write_uint64(*self as u64);
    }
}

impl Fp for u64 {
    fn fp_feed(&self, h: &mut FpHasher) {
        h.write_uint64(*self);
    }
}

impl Fp for f64 {
    /// `math.Float64bits`, so `-0.0` and `0.0` are different hashes and a `NaN` hashes as its own bit
    /// pattern. Go's `Float()` widens `float32` first; this closure declares no `float32` field, so there is
    /// no widening to reproduce.
    fn fp_feed(&self, h: &mut FpHasher) {
        h.write_uint64(self.to_bits());
    }
}

impl<T: Fp> Fp for Vec<T> {
    fn fp_feed(&self, h: &mut FpHasher) {
        h.write_uint64(self.len() as u64);
        for item in self {
            item.fp_feed(h);
        }
    }
}

impl<T: Fp> Fp for Option<Vec<T>> {
    /// No nil marker, unlike [`Option<Box<T>>`]: this is where a nil slice and an empty one become the same
    /// hash, and the module docs name that as a property rather than a bug fixed here.
    fn fp_feed(&self, h: &mut FpHasher) {
        match self {
            Some(list) => list.fp_feed(h),
            None => h.write_uint64(0),
        }
    }
}

impl<T: Fp> Fp for BTreeMap<String, T> {
    /// Go collects `MapKeys()` and sorts them by `fmt.Sprint(key)` (`:213-217`). For a `string` key that
    /// printed form is the key itself, so the order is byte order — which is what `BTreeMap` iterates in.
    fn fp_feed(&self, h: &mut FpHasher) {
        h.write_uint64(self.len() as u64);
        for (key, value) in self {
            key.fp_feed(h);
            value.fp_feed(h);
        }
    }
}

impl<T: Fp> Fp for Option<BTreeMap<String, T>> {
    fn fp_feed(&self, h: &mut FpHasher) {
        match self {
            Some(map) => map.fp_feed(h),
            None => h.write_uint64(0),
        }
    }
}

impl<T: Fp> Fp for Option<Box<T>> {
    /// A pointer node writes a marker *before* anything else, so nil and "pointer to a zero value" are
    /// different hashes. `{"Ptr":{}}` therefore does change a row where `{"Slice":[]}` does not.
    fn fp_feed(&self, h: &mut FpHasher) {
        match self {
            None => h.write_marker(MARK_NIL),
            Some(value) => {
                h.write_marker(MARK_SOME);
                value.fp_feed(h);
            }
        }
    }
}

/// `fingerprint(v any)` — the hex `seedMetaFingerprints` (store_meta.go:339) and `diffMeta` (:369) store and
/// compare.
pub fn fingerprint<T: Fp + ?Sized>(value: &T) -> String {
    let mut h = FpHasher::new();
    value.fp_feed(&mut h);
    h.hex()
}

/// The same feed plus the token stream: the two columns of `cfg_fingerprint.csv`.
pub fn fingerprint_traced<T: Fp + ?Sized>(value: &T) -> (String, String) {
    let mut h = FpHasher::tracing();
    value.fp_feed(&mut h);
    (h.hex(), h.trace())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv_is_the_inline_loop_go_runs() {
        // An empty stream is the offset itself, which is what an all-zero struct hashes *near*.
        assert_eq!(FpHasher::new().hex(), format!("{FNV_OFFSET:x}"));
        let mut h = FpHasher::new();
        h.write_marker(MARK_FALSE);
        assert_eq!(h.hex(), format!("{:x}", FNV_OFFSET.wrapping_mul(FNV_PRIME)));
    }

    #[test]
    fn uint64_is_little_endian_and_the_length_prefix_is_what_separates_fields() {
        let mut joined = FpHasher::new();
        joined.write_string(b"a");
        joined.write_string(b"bc");
        let mut other = FpHasher::new();
        other.write_string(b"ab");
        other.write_string(b"c");
        assert_ne!(joined.hex(), other.hex());
        // The prefix is per *feed*, not per run of bytes: splitting one string across two feeds changes the
        // hash, which is why the plan cannot merge adjacent string fields into one write.
        assert_ne!(joined.hex(), fingerprint("abc"));
        assert_ne!(other.hex(), fingerprint("abc"));

        // One uint64 is eight byte-steps, least significant first: a port that wrote big-endian or one byte
        // per small value changes every hash.
        let mut direct = FpHasher::new();
        for b in [1u8, 2, 0, 0, 0, 0, 0, 0] {
            direct.step(b);
        }
        let mut through = FpHasher::new();
        through.write_uint64(513);
        assert_eq!(direct.hex(), through.hex());
    }

    #[test]
    fn nil_slice_and_empty_slice_are_the_same_hash_but_nil_pointer_is_not() {
        let none: Option<Vec<String>> = None;
        let empty: Option<Vec<String>> = Some(Vec::new());
        assert_eq!(fingerprint(&none), fingerprint(&empty));
        let nmap: Option<BTreeMap<String, String>> = None;
        let emap: Option<BTreeMap<String, String>> = Some(BTreeMap::new());
        assert_eq!(fingerprint(&nmap), fingerprint(&emap));
        let flag: Option<Box<bool>> = None;
        let held: Option<Box<bool>> = Some(Box::new(false));
        assert_ne!(fingerprint(&flag), fingerprint(&held));
    }

    #[test]
    fn float_bits_keep_the_sign_of_zero_and_int_sign_extends() {
        assert_ne!(fingerprint(&0.0f64), fingerprint(&-0.0f64));
        assert_eq!(fingerprint(&-0.0f64), fingerprint(&f64::from_bits(1u64 << 63)));
        assert_eq!(fingerprint(&-1i64), fingerprint(&u64::MAX));
    }

    #[test]
    fn trace_names_each_write_and_caps_at_the_fixture_budget() {
        let mut h = FpHasher::tracing();
        h.write_string(b"hi");
        h.write_uint64(0);
        h.write_marker(MARK_SOME);
        assert_eq!(h.trace(), "u2;s2:hi;u0;m3;");
        assert!(!h.truncated());

        let mut big = FpHasher::tracing();
        for i in 0..(TRACE_TOKENS as u64 + 5) {
            big.write_uint64(i);
        }
        assert!(big.truncated());
        assert_eq!(big.trace().matches('u').count(), TRACE_TOKENS);
        assert!(big.trace().ends_with("..."));
    }
}
