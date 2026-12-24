// SPDX-License-Identifier: Apache-2.0
//
// Ported from the Go 1.26.11 standard library: strings (TrimSpace, EqualFold, ToUpper, ToLower), unicode
// (IsSpace, ToUpper, SimpleFold) and utf8 (DecodeRune, DecodeLastRune, RuneStart). The differential
// fixture is crates/eyves-core/tests/gostrings.csv (711 rows), generated and replayed by
// refbackend/internal/rs05oracle. See NOTICE.

//! The `strings`/`unicode` slice the config store is written on, with Go's Unicode tables attached.
//!
//! This module exists because `internal/config` reaches for four Go string primitives and each one is
//! a *security or correctness* decision rather than cosmetics:
//!
//! - **`strings.TrimSpace`** decides whether a stored value counts as blank. Go's set is the
//!   `White_Space` property — NBSP, U+2028, U+3000 and U+0085 are blank, while U+200B is *not* — so an
//!   ASCII-only trim would let a secret padded with a no-break space pass a "no secret set" check.
//! - **`strings.EqualFold`** decides whether a meta value reads as `true`.
//! - **`unicode.ToUpper`** decides whether a firewall default action reads as `ACCEPT`.
//! - **`unicode.ToLower`** decides which of the four update platforms and the two UI languages a stored
//!   value is read as ([`to_lower_is`]).
//!
//! The three fold/mapping functions are deliberately narrower than the Go originals, and the narrowness
//! is provable rather than convenient: an exhaustive sweep of U+0080..U+10FFFF against Go's own
//! `unicode.SimpleFold`, `unicode.ToUpper` and `unicode.ToLower` yields exactly **two** non-ASCII runes
//! whose orbit or uppercase reaches into ASCII — U+017F (ſ, orbit of `s`/`S`) and U+212A (K, orbit of
//! `k`/`K`) for folding, plus U+0131 (ı, uppercase `I`) for mapping — and exactly **two** whose lowercase
//! does: U+0130 (İ → `i`) and U+212A (K → `k`). That is the whole table, so a comparison whose target is
//! ASCII can be answered exactly with it. Anything wider belongs in a Unicode table crate, not in a hand
//! port.

/// `unicode.RuneError` / U+FFFD, the value Go substitutes for any invalid encoding.
pub const REPLACEMENT: u32 = 0xFFFD;

/// Go's `utf8.DecodeRune`. On any invalid encoding it returns `(RuneError, 1)` — one byte consumed,
/// never the "maximal subpart" skipping `String::from_utf8_lossy` does. The distinction is visible
/// on a truncated 4-byte sequence: Go writes two U+FFFD there, Rust's lossy conversion writes one.
///
/// The one exception is the empty input: Go hands back `(RuneError, 0)`, because there is no byte to
/// consume. That is not pedantry — a caller doing `i += decode_rune(&s[i..]).1` in a loop would spin
/// forever on a zero width, which is precisely why the callers below only ever pass a non-empty tail.
pub fn decode_rune(data: &[u8]) -> (u32, usize) {
    let Some(&first) = data.first() else {
        return (REPLACEMENT, 0);
    };
    if first < 0x80 {
        return (u32::from(first), 1);
    }
    // (sequence length, allowed range of the second byte). The ranges are what make overlong
    // encodings, surrogates and >U+10FFFF unreachable, so no value check is needed afterwards —
    // exactly as in Go, where these bounds live in `utf8Table`.
    let (want, lo, hi) = match first {
        0xC2..=0xDF => (2, 0x80, 0xBF),
        0xE0 => (3, 0xA0, 0xBF),
        0xE1..=0xEC | 0xEE..=0xEF => (3, 0x80, 0xBF),
        0xED => (3, 0x80, 0x9F),
        0xF0 => (4, 0x90, 0xBF),
        0xF1..=0xF3 => (4, 0x80, 0xBF),
        0xF4 => (4, 0x80, 0x8F),
        _ => return (REPLACEMENT, 1),
    };
    if data.len() < want {
        return (REPLACEMENT, 1);
    }
    if data[1] < lo || data[1] > hi {
        return (REPLACEMENT, 1);
    }
    for &b in &data[2..want] {
        if b & 0xC0 != 0x80 {
            return (REPLACEMENT, 1);
        }
    }
    let mut value = u32::from(first) & (0xFF >> (want + 1));
    for &b in &data[1..want] {
        value = (value << 6) | u32::from(b & 0x3F);
    }
    (value, want)
}

/// `strings.TrimSpace`, Unicode-aware and byte-exact on invalid UTF-8.
///
/// Needed because the blank-secret guard is a security check: `""`, `"   "` and a lone NBSP must all
/// count as blank, and Go's set is the `White_Space` property, not ASCII. The composition is Go's —
/// `TrimFunc(s, f)` is `TrimRightFunc(TrimLeftFunc(s, f), f)` — including the rule that an all-space
/// input yields the empty string.
pub fn trim_space(s: &[u8]) -> &[u8] {
    let start = trim_left_len(s);
    &s[start..start + trim_right_len(&s[start..])]
}

/// Where the leading run of spaces ends: `TrimLeftFunc`, i.e. `indexFunc(s, IsSpace, false)`.
fn trim_left_len(s: &[u8]) -> usize {
    let mut i = 0;
    while i < s.len() {
        let (r, w) = decode_rune(&s[i..]);
        if !is_space(r) {
            return i;
        }
        i += w;
    }
    s.len()
}

/// Length remaining after the trailing run of spaces: `TrimRightFunc`, i.e. `lastIndexFunc` for the
/// last *non*-space rune, plus the width adjustment that keeps a multi-byte rune whole.
fn trim_right_len(s: &[u8]) -> usize {
    let mut end = s.len();
    loop {
        if end == 0 {
            // No non-space rune at all: `lastIndexFunc` returns -1 and `TrimRightFunc`'s `i++`
            // turns that into an empty result.
            return 0;
        }
        let (r, w) = decode_last_rune(&s[..end]);
        end -= w;
        if !is_space(r) {
            // Go re-decodes *forward* from here, so a truncated tail keeps its bytes: the width
            // used for the cut is the one `DecodeRune` reports, not the one `DecodeLastRune` did.
            return if s[end] >= 0x80 {
                end + decode_rune(&s[end..]).1
            } else {
                end + 1
            };
        }
    }
}

/// `unicode.IsSpace`: the Latin-1 special case (`isExcludingLatin` is what the `r <= 0xFF` branch
/// exists to skip), then the non-Latin half of `White_Space` spelled out as the seven ranges.
fn is_space(r: u32) -> bool {
    if r <= 0xFF {
        return matches!(r, 0x09..=0x0D | 0x20 | 0x85 | 0xA0);
    }
    matches!(r, 0x1680 | 0x2000..=0x200A | 0x2028..=0x2029 | 0x202F | 0x205F | 0x3000)
}

/// `utf8.DecodeLastRune`, including its two oddities: the four-byte look-back bound, so a long run of
/// continuation bytes cannot make the scan quadratic, and the rule that a sequence which does not
/// end exactly at the input's end is `(RuneError, 1)` rather than a partial decode.
fn decode_last_rune(p: &[u8]) -> (u32, usize) {
    let end = p.len();
    if end == 0 {
        return (REPLACEMENT, 0);
    }
    let last = p[end - 1];
    if last < 0x80 {
        return (u32::from(last), 1);
    }
    // `for start--; start >= lim; start--`, with `start` allowed to fall below `lim` and then clamped.
    let lim = (end as isize - 4).max(0);
    let mut start = end as isize - 2;
    while start >= lim {
        if is_rune_start(p[start as usize]) {
            break;
        }
        start -= 1;
    }
    let start = start.max(0) as usize;
    let (r, w) = decode_rune(&p[start..end]);
    if start + w != end {
        return (REPLACEMENT, 1);
    }
    (r, w)
}

/// `utf8.RuneStart`: any byte that is not a continuation byte, which is why a lone 0x80..=0xBF can
/// begin a "rune" and still decode to `RuneError`.
fn is_rune_start(b: u8) -> bool {
    b & 0xC0 != 0x80
}

/// `strings.EqualFold(s, target)` — but only for an ASCII `target`.
///
/// The structure is Go's, including its two oddities: the byte-wise fast path stops at the first
/// non-ASCII byte on *either* side and hands over to a rune-wise loop that decodes `s` with
/// `for _, sr := range s` (so a stray continuation byte is one U+FFFD, not an error) while taking
/// `target` one byte at a time, and a shorter `s` loses even when it is a prefix of `target`.
///
/// Restricting the target to ASCII is what makes this exact rather than approximate: the rune-wise
/// branch can only match a non-ASCII rune against an ASCII one through `unicode.SimpleFold`, and by
/// the sweep recorded above the only such runes are U+017F (`s`) and U+212A (`K`). A target made of
/// other letters therefore never needs the Unicode tables at all — and `FOLD_ASCII_RUNES` below *is*
/// that sweep, so the ASCII-target restriction is checked, not assumed: a caller passing an `s` or `k`
/// gets the two-entry table, which is correct for those too. What would be wrong is a non-ASCII
/// target, and that is asserted instead of silently approximate.
pub fn equal_fold(s: &[u8], target: &[u8]) -> bool {
    debug_assert!(
        target.iter().all(u8::is_ascii),
        "equal_fold only answers an ASCII target; a Unicode one needs the full SimpleFold table"
    );
    let mut i = 0usize;
    while i < s.len() && i < target.len() {
        let (sr, tr) = (s[i], target[i]);
        if sr | tr >= 0x80 {
            return equal_fold_unicode(&s[i..], &target[i..]);
        }
        if tr == sr {
            i += 1;
            continue;
        }
        let (lo, hi) = if tr < sr { (tr, sr) } else { (sr, tr) };
        if ('A' as u8..='Z' as u8).contains(&lo) && hi == lo + ('a' as u8 - 'A' as u8) {
            i += 1;
            continue;
        }
        return false;
    }
    s.len() == target.len()
}

/// The tail of Go's `EqualFold`, from the first non-ASCII byte onwards.
fn equal_fold_unicode(rest: &[u8], target: &[u8]) -> bool {
    let mut t = target;
    let mut i = 0usize;
    while i < rest.len() {
        if t.is_empty() {
            return false;
        }
        let (sr, w) = decode_rune(&rest[i..]);
        i += w;
        let (tr, tw) = if t[0] < 0x80 { (u32::from(t[0]), 1) } else { decode_rune(t) };
        t = &t[tw..];
        if tr == sr {
            continue;
        }
        let (lo, hi) = if tr < sr { (tr, sr) } else { (sr, tr) };
        if hi < 0x80 {
            // Both ASCII: only the case pair matches.
            if (0x41..=0x5A).contains(&lo) && hi == lo + 32 {
                continue;
            }
            return false;
        }
        // `unicode.SimpleFold` walked upward from the smaller rune until it reaches or passes the
        // larger one. With an ASCII `lo` the orbit is the ASCII case pair plus the two runes below.
        if fold_orbit_reaches(lo, hi) {
            continue;
        }
        return false;
    }
    t.is_empty()
}

/// The sweep result: for each ASCII rune, the non-ASCII runes sharing its `SimpleFold` orbit.
const FOLD_ASCII_RUNES: [(u32, &[u32]); 4] = [
    (b's' as u32, &[0x01_7F]),
    (b'S' as u32, &[0x01_7F]),
    (b'k' as u32, &[0x21_2A]),
    (b'K' as u32, &[0x21_2A]),
];

fn fold_orbit_reaches(ascii: u32, other: u32) -> bool {
    // `ascii` is the smaller of the pair, so it is the one inside ASCII range.
    ascii < 0x80
        && other < 0x11_00_00
        && FOLD_ASCII_RUNES
            .iter()
            .find(|(a, _)| *a == ascii)
            .is_some_and(|(_, rest)| rest.contains(&other))
}

/// `strings.ToUpper(s) == upper`, for an ASCII `upper`.
///
/// Same argument as [`equal_fold`]: Go's `unicode.ToUpper` sends only U+0131 (ı) and U+017F (ſ) from
/// outside ASCII to inside it, so an ASCII comparison needs no table beyond those two, and every other
/// non-ASCII rune maps to a non-ASCII rune and therefore cannot match. Unlike Rust's
/// `char::to_uppercase`, no expansion happens either — Go maps rune to rune, so `ß` stays `ß` rather than
/// becoming the two ASCII letters `SS`, and `ﬀ` stays `ﬀ` rather than becoming `FF`. The two are not
/// interchangeable in either direction; see RD-25.
pub fn to_upper_is(s: &[u8], upper: &[u8]) -> bool {
    debug_assert!(
        upper.iter().all(u8::is_ascii) && upper.iter().all(|c| !c.is_ascii_lowercase()),
        "to_upper_is compares against an already-uppercase ASCII literal"
    );
    let mut at = 0usize;
    let mut i = 0usize;
    while i < s.len() {
        let (r, w) = decode_rune(&s[i..]);
        i += w;
        let up = to_upper_ascii(r);
        let Some(&want) = upper.get(at) else { return false };
        if u32::from(want) != up {
            return false;
        }
        at += 1;
    }
    at == upper.len()
}

/// `unicode.ToUpper` restricted to the result range that matters: an ASCII byte, or the rune itself.
fn to_upper_ascii(r: u32) -> u32 {
    if (0x61..=0x7A).contains(&r) {
        return r - 32;
    }
    match r {
        // The sweep's other two answers: ı is the only rune whose uppercase is `I`, ſ the only one
        // whose uppercase is `S`. The Kelvin sign is deliberately absent — it is already uppercase, so
        // Go leaves it at U+212A and it never reads as an ASCII `K`.
        0x01_31 => u32::from(b'I'),
        0x01_7F => u32::from(b'S'),
        _ => r,
    }
}

/// `strings.ToLower(s)`.
///
/// The walk is Go's `Map(unicode.ToLower, s)` (`strings/strings.go:532-589`), including the part a
/// `char::to_lowercase`-based port gets wrong in both directions: an invalid byte is *replaced* by
/// U+FFFD (Go's `r == c && c != utf8.RuneError` guard at `:543` deliberately does not skip it, so
/// `ToLower("\xff")` is `"\u{fffd}"`, measured in `/tmp/probe/lower2`), and a rune is mapped to at most
/// one rune — `ß` stays `ß` and `ﬁ` stays `ﬁ`, where Rust's `to_lowercase` would write `ss`-like or
/// multi-rune expansions for other inputs (see RD-25).
///
/// The mapping itself, `to_lower_ascii`, covers ASCII plus the two runes the sweep found to reach ASCII
/// from outside it. A cased non-ASCII letter (`Å`, `Ǎ`, `А`) therefore survives here unchanged where Go
/// would lower it: exact for ASCII input and for the case lists this crate compares against, and the
/// boundary is RD-25④'s — a caller that needs the *lowered bytes* of arbitrary text needs Go's
/// `CaseRanges` table, not a wider `debug_assert`.
pub fn to_lower(s: &[u8]) -> Vec<u8> {
    if s.iter().all(|&b| b < 0x80) {
        // Go's ASCII fast path (`:738-761`): only `A..=Z` changes, and nothing is ever replaced.
        return s.iter().map(|&b| b.to_ascii_lowercase()).collect();
    }
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0usize;
    while i < s.len() {
        let (r, w) = decode_rune(&s[i..]);
        let lowered = to_lower_ascii(r);
        push_rune(&mut out, lowered);
        // A truncated or invalid sequence is one byte wide, and Go emits one U+FFFD for it.
        i += w.max(1);
    }
    out
}

/// `utf8.EncodeRune`. An out-of-range rune (surrogate, > U+10FFFF) becomes U+FFFD, as Go's encoder does.
fn push_rune(out: &mut Vec<u8>, r: u32) {
    if let Some(c) = char::from_u32(r) {
        let mut buf = [0u8; 4];
        out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
    } else {
        out.extend_from_slice("\u{fffd}".as_bytes());
    }
}

/// `strings.ToLower(s) == lower`, for an ASCII `lower`.
///
/// Delegates to [`to_lower`] rather than re-walking `s`, because there is one lowering and it should
/// answer once (RD-20). Same closed form as [`to_upper_is`]: exactly two runes leave ASCII to enter
/// `a..=z` — U+0130 (İ) becomes `i` and U+212A (the Kelvin sign) becomes `k` — and every other non-ASCII
/// rune lowers to a non-ASCII rune or stands, so it can never equal an ASCII target byte. The callers are
/// the two switches that decide what the panel persists — `NormalizeLanguage`
/// (`en`/`en-us`/`en_us`/`english` → English, everything else Chinese) and `NormalizeUpdateSource`
/// (`github`/`codeberg`/`gitee`/`gitlab`) — both of which store a literal from the case list, so the
/// comparison is all they need and the lowered text never has to be materialised.
pub fn to_lower_is(s: &[u8], lower: &[u8]) -> bool {
    debug_assert!(
        lower.iter().all(u8::is_ascii) && lower.iter().all(|c| !c.is_ascii_uppercase()),
        "to_lower_is compares against an already-lowercase ASCII literal"
    );
    to_lower(s) == lower
}

/// `unicode.ToLower`, restricted by [`to_lower`]'s documented boundary to the runes this crate can answer
/// without Go's `CaseRanges` table.
fn to_lower_ascii(r: u32) -> u32 {
    if (0x41..=0x5A).contains(&r) {
        return r + 32;
    }
    match r {
        // The sweep's two answers, both real: `GİTHUB` lowers to `github` and `K` (Kelvin) to `k`.
        0x01_30 => u32::from(b'i'),
        0x21_2A => u32::from(b'k'),
        _ => r,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `trim_space` corpus rows that carry Go's `White_Space` property rather than ASCII blanks.
    ///
    /// Each pair is a *security* answer, not formatting: a value padded with NBSP is blank to Go, and
    /// a value padded with U+200B is not. Getting the second one wrong would make a "no secret stored"
    /// check pass on a secret that is there.
    #[test]
    fn trim_space_uses_go_whitespace_set() {
        assert_eq!(trim_space("\u{a0}".as_bytes()), b"");
        assert_eq!(trim_space("\u{85}".as_bytes()), b"");
        assert_eq!(trim_space("\u{a0}\u{2028}\u{3000}".as_bytes()), b"");
        assert_eq!(trim_space("\u{a0}\u{a0}".as_bytes()), b"");
        assert_eq!(trim_space("1\u{a0}".as_bytes()), b"1");
        assert_eq!(trim_space("x\u{85}".as_bytes()), b"x");
        assert_eq!(trim_space("\u{3000}true\t".as_bytes()), b"true");
        assert_eq!(trim_space("\u{2028}\u{2029}x\u{2028}".as_bytes()), b"x");
        // Not blank, whatever a `char::is_whitespace`-based port would say.
        assert_eq!(trim_space("\u{200b}".as_bytes()), "\u{200b}".as_bytes());
        assert_eq!(trim_space("\u{feff}".as_bytes()), "\u{feff}".as_bytes());
        assert_eq!(
            trim_space("\u{a0}\u{200b}\u{a0}x".as_bytes()),
            "\u{200b}\u{a0}x".as_bytes()
        );
    }

    /// Invalid UTF-8 survives the trim byte for byte, and a truncated sequence is never dropped: Go
    /// reports `RuneError` with size 1, so the bytes stay in place.
    #[test]
    fn trim_space_is_byte_exact_on_invalid_input() {
        assert_eq!(trim_space(b"\xff"), b"\xff");
        assert_eq!(trim_space(b"a\xffb"), b"a\xffb");
        assert_eq!(trim_space(b"\xc2"), b"\xc2");
        assert_eq!(trim_space(b"\xf0\x9f"), b"\xf0\x9f");
        assert_eq!(trim_space(b"\xed\xa0\x80"), b"\xed\xa0\x80");
        // Longer than DecodeLastRune's four-byte look-back; the scan gives up and the rune stays.
        assert_eq!(trim_space(b"a\x80\x80\x80\x80\x80"), b"a\x80\x80\x80\x80\x80");
        assert_eq!(trim_space("  \u{1f600}  ".as_bytes()), "\u{1f600}".as_bytes());
        assert_eq!(trim_space("\u{fffd}".as_bytes()), "\u{fffd}".as_bytes());
    }

    /// `DecodeRune`'s one-byte-on-error rule, which is what the two functions above depend on — and its
    /// zero on the empty input, which the fixture's first `decode_rune` row is there to catch.
    #[test]
    fn decode_rune_consumes_one_byte_on_error() {
        assert_eq!(decode_rune(b""), (REPLACEMENT, 0));
        assert_eq!(decode_rune(b"A"), (u32::from(b'A'), 1));
        assert_eq!(decode_rune(b"\xff"), (REPLACEMENT, 1));
        assert_eq!(decode_rune(b"\x80"), (REPLACEMENT, 1));
        assert_eq!(decode_rune(b"\xc2"), (REPLACEMENT, 1));
        // Overlong, surrogate and out-of-range encodings are rejected by the second-byte bounds alone.
        assert_eq!(decode_rune(b"\xc0\x80"), (REPLACEMENT, 1));
        assert_eq!(decode_rune(b"\xf0\x80\x80\x80"), (REPLACEMENT, 1));
        assert_eq!(decode_rune(b"\xed\xa0\x80"), (REPLACEMENT, 1));
        assert_eq!(decode_rune(b"\xf4\x90\x80\x80"), (REPLACEMENT, 1));
        assert_eq!(decode_rune(b"\xf5\x80\x80\x80"), (REPLACEMENT, 1));
        assert_eq!(decode_rune(b"\xf4\x8f\xbf\xbf"), (0x10_FFFF, 4));
        assert_eq!(decode_rune("\u{1f600}".as_bytes()), (0x1_F6_00, 4));
    }

    /// The ASCII fast path, including the two rules that make it Go and not a case-insensitive compare:
    /// only the `A`..=`Z` / `a`..=`z` pair folds, and a prefix is not a match.
    #[test]
    fn equal_fold_ascii_arms() {
        assert!(equal_fold(b"TRUE", b"true"));
        assert!(equal_fold(b"tRuE", b"TRUE"));
        assert!(equal_fold(b"", b""));
        assert!(!equal_fold(b"true", b"TRUE1"));
        assert!(!equal_fold(b"true1", b"TRUE"));
        // Not letters, so not foldable: '-' vs '_' is a plain mismatch.
        assert!(!equal_fold(b"-", b"_"));
    }

    /// The handover point: Go leaves the byte loop at the *first* non-ASCII byte on either side and
    /// restarts both strings from that index in the rune loop.
    #[test]
    fn equal_fold_hands_over_at_the_first_non_ascii_byte() {
        assert!(equal_fold("a\u{17f}\u{17f}".as_bytes(), b"ass"));
        // The fold consumed one `s`, so the next pair is `b` against `s` — and the rune loop's own
        // ASCII arm only knows the A..Z/a..z pair.
        assert!(!equal_fold("a\u{17f}b".as_bytes(), b"ass"));
        assert!(!equal_fold("a\u{17f}\u{17f}".as_bytes(), b"ast"));
        assert!(!equal_fold("a\u{17f}".as_bytes(), b"s"));
        // A rune whose orbit does not contain the ASCII letter fails on the first pair.
        assert!(!equal_fold("\u{1d40}rue".as_bytes(), b"true"));
    }

    /// One pair *after* the handover: the rune loop has its own ASCII arm, narrower than the outer loop's
    /// only in that it compares runes rather than bytes, and a port that implements only the fold table
    /// gets all three of these wrong.
    #[test]
    fn equal_fold_case_pairs_after_a_handover() {
        assert!(equal_fold("\u{17f}S".as_bytes(), b"ss"));
        assert!(equal_fold("a\u{17f}S".as_bytes(), b"ass"));
        assert!(equal_fold("\u{212a}k".as_bytes(), b"KK"));
        assert!(equal_fold("\u{212a}\u{212a}".as_bytes(), b"KK"));
        // The orbit and the ASCII pair are different arms; neither rescues the other.
        assert!(!equal_fold("\u{17f}S".as_bytes(), b"KK"));
        assert!(!equal_fold("a\u{17f}S".as_bytes(), b"ast"));
        assert!(!equal_fold("\u{17f}s".as_bytes(), b"KK"));
    }

    /// The whole reason an ASCII-target `EqualFold` can be answered without Unicode tables: the sweep's
    /// two runes, against both cases of their ASCII pair. U+0131 is in the table's *neighbourhood* — it
    /// uppercases into ASCII — and folds into none of it.
    #[test]
    fn equal_fold_unicode_arms_are_the_sweep() {
        assert!(equal_fold("\u{17f}".as_bytes(), b"s"));
        assert!(equal_fold("\u{17f}".as_bytes(), b"S"));
        assert!(equal_fold("\u{212a}".as_bytes(), b"k"));
        assert!(equal_fold("\u{212a}".as_bytes(), b"K"));
        assert!(!equal_fold("\u{131}".as_bytes(), b"i"));
        assert!(!equal_fold("\u{131}".as_bytes(), b"I"));
        // Same letters, one rune too many: the orbit does not rescue a length mismatch.
        assert!(!equal_fold("\u{17f}\u{17f}".as_bytes(), b"s"));
        assert!(!equal_fold("\u{17f}k".as_bytes(), b"k"));
        assert!(!equal_fold("\u{212a}s".as_bytes(), b"s"));
    }

    #[test]
    fn fold_table_is_the_sweep_and_nothing_more() {
        assert_eq!(
            FOLD_ASCII_RUNES,
            [
                (u32::from(b's'), &[0x01_7F][..]),
                (u32::from(b'S'), &[0x01_7F][..]),
                (u32::from(b'k'), &[0x21_2A][..]),
                (u32::from(b'K'), &[0x21_2A][..]),
            ]
        );
        assert!(fold_orbit_reaches(u32::from(b's'), 0x01_7F));
        assert!(fold_orbit_reaches(u32::from(b'K'), 0x21_2A));
        // An ASCII rune outside the table has an orbit of its own, so it reaches nothing.
        assert!(!fold_orbit_reaches(u32::from(b't'), 0x01_7F));
        assert!(!fold_orbit_reaches(u32::from(b's'), 0x21_2A));
        // A non-ASCII `ascii` argument would mean the target was not ASCII at all.
        assert!(!fold_orbit_reaches(0x01_7F, 0x01_7F));
    }

    /// `ToUpper` maps rune to rune; it does not do the full case *conversion* Rust's
    /// `char::to_uppercase` does. This is why `normalizeFirewallDefaultAction("ß")` is `DROP`.
    #[test]
    fn to_upper_is_does_not_expand_or_translate() {
        assert!(to_upper_is(b"accept", b"ACCEPT"));
        assert!(to_upper_is(b"aCcEpT", b"ACCEPT"));
        assert!(!to_upper_is("ß".as_bytes(), b"S"));
        assert!(!to_upper_is("ß".as_bytes(), b"ACCEPT"));
        assert!(!to_upper_is("\u{ff21}CCEPT".as_bytes(), b"ACCEPT"));
        assert!(!to_upper_is(b"accept ", b"ACCEPT"));
        assert!(!to_upper_is(b"", b"ACCEPT"));
    }

    /// The mapping side of the sweep: two runes reach ASCII, the Kelvin sign deliberately does not.
    #[test]
    fn to_upper_is_accepts_only_the_sweep_runes() {
        assert!(to_upper_is("\u{17f}".as_bytes(), b"S"));
        assert!(to_upper_is("\u{131}".as_bytes(), b"I"));
        assert!(!to_upper_is("\u{212a}".as_bytes(), b"K"));
        assert!(!to_upper_is("\u{212a}\u{212a}".as_bytes(), b"K"));
        assert!(!to_upper_is("\u{17f}k".as_bytes(), b"S"));
        assert!(!to_upper_is(b"ACCEP\xff", b"ACCEPT"));
        assert!(to_upper_is(b"", b""));
    }

    /// `ToLower` maps rune to rune, so nothing expands and nothing outside the sweep reaches ASCII. These
    /// are the four arms the two `Normalize*` switches depend on.
    #[test]
    fn to_lower_is_does_not_expand_or_translate() {
        assert!(to_lower_is(b"EN", b"en"));
        assert!(to_lower_is(b"ENGLISH", b"english"));
        assert!(to_lower_is(b"EN-US", b"en-us"));
        assert!(to_lower_is(b"", b""));
        assert!(!to_lower_is("ß".as_bytes(), b"ss"));
        assert!(!to_lower_is("\u{fb01}".as_bytes(), b"fi"));
        // Full-width letters lower to full-width letters, so they never read as an ASCII word.
        assert!(!to_lower_is("\u{ff25}\u{ff2e}".as_bytes(), b"en"));
        assert!(!to_lower_is(b"en ", b"en"));
        assert!(!to_lower_is(b"en", b"en "));
        assert!(!to_lower_is(b"EN", b""));
    }

    /// The sweep result, in both directions: the two runes that reach ASCII do, and the two that only
    /// *uppercase* into ASCII deliberately do not.
    #[test]
    fn to_lower_is_accepts_only_the_sweep_runes() {
        assert!(to_lower_is("G\u{130}THUB".as_bytes(), b"github"));
        assert!(to_lower_is("\u{130}TE".as_bytes(), b"ite"));
        assert!(to_lower_is("\u{212a}".as_bytes(), b"k"));
        assert!(!to_lower_is("\u{212a}\u{212a}".as_bytes(), b"k"));
        assert!(to_lower_is("K\u{212a}".as_bytes(), b"kk"));
        assert!(!to_lower_is("\u{131}".as_bytes(), b"i"));
        assert!(!to_lower_is("\u{17f}".as_bytes(), b"s"));
        assert!(!to_lower_is("codeber\u{17f}".as_bytes(), b"codeberg"));
        assert!(!to_lower_is(b"ACCEP\xff", b"accep"));
    }

    #[test]
    fn to_lower_arms_are_exactly_the_sweep() {
        assert_eq!(to_lower_ascii(u32::from(b'A')), u32::from(b'a'));
        assert_eq!(to_lower_ascii(u32::from(b'Z')), u32::from(b'z'));
        assert_eq!(to_lower_ascii(0x01_30), u32::from(b'i'));
        assert_eq!(to_lower_ascii(0x21_2A), u32::from(b'k'));
        // Uppercase ASCII is the only ASCII change; a lowercase rune and the replacement rune stand.
        assert_eq!(to_lower_ascii(u32::from(b'a')), u32::from(b'a'));
        assert_eq!(to_lower_ascii(REPLACEMENT), REPLACEMENT);
        assert_eq!(to_lower_ascii(0x01_31), 0x01_31);
        assert_eq!(to_lower_ascii(0x01_7F), 0x01_7F);
        // ẞ really does lowercase to ß in Go; the port stops at the ASCII-target boundary (RD-25), so an
        // out-of-ASCII rune stands unchanged and can only ever answer "not equal" against an ASCII target.
        assert_eq!(to_lower_ascii(0x1_E9E), 0x1_E9E);
    }
}
