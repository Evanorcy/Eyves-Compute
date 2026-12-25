// SPDX-License-Identifier: Apache-2.0
//
// Ports Go 1.26.11 `net/textproto`'s header-key grammar (`CanonicalMIMEHeaderKey`, `TrimString`),
// which is what `net/http.Header` stores its keys under. See NOTICE for provenance and licensing.

//! `net/textproto`, the two helpers `http.Header` is built on.
//!
//! `Header.Add`, `Set`, `Del` and `Get` all run their key through `CanonicalMIMEHeaderKey`, and
//! `net/http`'s precondition scanning runs its values through `TrimString`. Both look trivial and both
//! have a clause that is not:
//!
//! * **a key that is not a valid header field is stored verbatim, not rejected.** `canonicalMIMEHeaderKey`
//!   returns the input unchanged when any byte fails `validHeaderFieldByte`, and a *space* is a special
//!   third case (accepted by `ReadMIMEHeader`, deliberately not canonicalised — go.dev/issue/34540). So
//!   `Add("Content Type", v)` really does create a key called `"Content Type"`, which the later
//!   `Header()["Content-Type"]` read misses. That miss is a `serveContent` branch, not a typo: `Set` with
//!   the space and `Get` without it is row `h,Content Type\x1fContent-Type\x1f...` of the corpus, and its
//!   answer is *absent*.
//! * **the fold is title-case, not upper-case.** Only the byte after a `-` is forced up, and every other
//!   upper-case byte is forced *down*, which is why Go spells the etag header `Etag` and not `ETag`, and
//!   why `x--y` becomes `X--Y` rather than `X--y`.
//!
//! # What pins this module
//!
//! `tests/gotextproto.csv`, 498 rows recorded from the real `net/textproto` and `net/http.Header` by
//! `tools/oracles/textproto/oracle_test.go` and replayed by `tests/stdlib_corpus.rs`:
//!
//! * 340 `c` rows — every ASCII byte alone and every ASCII byte between two letters, plus the curated
//!   names. The byte sweep is what makes the mask a pinned set rather than a transcribed one, and rows like
//!   `ETag -> Etag`, `Sec-CH-UA -> Sec-Ch-Ua` and `x--y -> X--Y` are what a "just upper-case the key"
//!   shortcut gets wrong.
//! * 52 `t` rows — the cutset, and the bytes that look like whitespace and are not (`\x0b`, `\x0c`, U+00A0).
//! * 106 rows over 27 `h`, 27 `g`, 12 `k`, 10 `d`, 9 `a`, 9 `f` and 12 `p` — the reason this is not a pure
//!   function test.
//!   A `http.Header` set with `Content Type` and read with `Content-Type` answers **absent**; two `Set` calls
//!   that fold alike collapse to one entry; `Set` replaces where `Add` appends; and a key whose value is the
//!   empty string is still *present*. Those are the clauses `serveContent`'s precondition ladder and its
//!   "did the caller already choose a Content-Type" test live on.
//!
//! Twenty-three defects were injected into this module and twenty-three are killed: the title-case fold four
//! ways (upper-only, first-letter-only, `_` treated as the word separator, `-` not closing a word), the
//! valid-byte test two ways, the token mask three ways (`~` out, digits out, `(` in), `TrimString` three ways,
//! and `Header`'s five methods eleven ways. Twenty-two die on a corpus cell.
//! The survivor is [`Header::has`] read as *non-empty* rather than *present*, and that one is a provable
//! equivalence rather than a hole in the fixture: `add`, `set` and `del` cannot leave a zero-length value
//! list behind, so no map this crate can build distinguishes the two predicates. Go can, because a caller
//! there may write `Header["Content-Type"] = nil` directly, and `serveContent` really does branch on it
//! (`fs.go:285` is a raw map lookup, not a `Get`). Nothing here can express that input, so the corpus has no
//! row for it and the unit test is the tripwire for the day the module grows a constructor that can.
//!
//! The unit tests below restate a handful of the same cells; the corpus is the evidence, and they are the
//! readable version. RD-20 is the reason this is a module of its own rather than a private helper of
//! `eyves-http`'s `content`: the panel will read and write headers in more than one place, and two
//! implementations of one key grammar is how a port ends up with a header that is visible to one caller and
//! invisible to another.


/// `textproto.CanonicalMIMEHeaderKey`: Go's header-key fold.
///
/// Returns `key` unchanged when it contains a byte that is not valid in a header field — including a
/// space, which is the case Go added for wire tolerance and the reason a caller can end up with a
/// header the standard accessors cannot see.
pub fn canonical_mime_header_key(key: &str) -> String {
    // `validHeaderFieldByte` is checked over the whole string first, exactly as Go's exported wrapper
    // does in its "quick check for canonical encoding" loop: one bad byte abandons the fold.
    let bytes = key.as_bytes();
    if !bytes.iter().all(|c| valid_header_field_byte(*c)) {
        return key.to_string();
    }
    // Built a byte at a time rather than by folding a copy of `key`: every byte below passed
    // `valid_header_field_byte`, which excludes 0x80 and above, so each one *is* a `char` and no
    // re-validation of the result is needed (C-88 has no exception for an unwrappable
    // `String::from_utf8`, and it is right not to have one).
    let mut out = String::with_capacity(bytes.len());
    let mut upper = true;
    for c in bytes {
        let folded = if upper {
            c.to_ascii_uppercase()
        } else {
            c.to_ascii_lowercase()
        };
        upper = *c == b'-';
        out.push(folded as char);
    }
    out
}

/// `textproto.validHeaderFieldByte` — RFC 7230's `token` character set. Go evaluates it from a 128-bit
/// mask; the set is written out because the set *is* the contract.
fn valid_header_field_byte(c: u8) -> bool {
    matches!(
        c,
        b'a'..=b'z'
            | b'A'..=b'Z'
            | b'0'..=b'9'
            | b'!' | b'#' | b'$' | b'%' | b'&' | b'\'' | b'*' | b'+' | b'-' | b'.'
            | b'^' | b'_' | b'`' | b'|' | b'~'
    )
}

/// `textproto.TrimString`: the ASCII cutset `" \t\r\n"`, *not* `str::trim`'s Unicode whitespace and not
/// `strings.TrimSpace`'s broader ASCII set. Go's ETag and Range scanners trim with this before every
/// comparison, so a value padded with a form feed is not the same value.
pub fn trim_string(value: &str) -> &str {
    let is_cut = |c: u8| matches!(c, b' ' | b'\t' | b'\r' | b'\n');
    let start = value
        .as_bytes()
        .iter()
        .position(|c| !is_cut(*c))
        .unwrap_or(value.len());
    let end = value
        .as_bytes()
        .iter()
        .rposition(|c| !is_cut(*c))
        .map(|i| i + 1)
        .unwrap_or(start);
    // The cutset is ASCII, so both offsets land on character boundaries.
    &value[start..end]
}

/// `net/http.Header`, which is `textproto.MIMEHeader`, which is `map[string][]string`.
///
/// Every accessor runs its key through [`canonical_mime_header_key`], which is why a key the canonicaliser
/// refused is reachable only under its own spelling. `Add` appends and `Get` answers the *first* value;
/// `Set` replaces the list with one element.
///
/// A `BTreeMap` rather than a `HashMap`: Go's map order is random and `net/http` never relies on it, but the
/// corpus's `headers` column is `encPairs`, which sorts the keys before emitting them — so key order here is
/// the recorded order for free instead of a second sort step.
///
/// **One divergence (RD-25).** A key that is not valid UTF-8 is storable in Go's `Header` — a wire-parsed
/// request can hold one — and not in a Rust `String`. Nothing observable is lost for the surfaces this port
/// replays: such a key can never equal a canonical name, so it behaves exactly like a key that is absent,
/// which is how the port treats it too.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Header {
    map: std::collections::BTreeMap<String, Vec<String>>,
}

impl Header {
    /// `make(http.Header)`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `Header.Set`: one value, replacing whatever the canonical key held.
    pub fn set(&mut self, key: &str, value: &str) {
        self.map.insert(canonical_mime_header_key(key), vec![value.to_string()]);
    }

    /// `Header.Add`: appends to the canonical key's list.
    pub fn add(&mut self, key: &str, value: &str) {
        self.map
            .entry(canonical_mime_header_key(key))
            .or_default()
            .push(value.to_string());
    }

    /// `Header.Del`.
    pub fn del(&mut self, key: &str) {
        self.map.remove(&canonical_mime_header_key(key));
    }

    /// `Header.Get`: the first value, or `""` when the key is missing *or holds no values* — Go tests
    /// `len(v) == 0`, so a key set to an empty list reads as absent.
    pub fn get(&self, key: &str) -> &str {
        self.map
            .get(canonical_mime_header_key(key).as_str())
            .and_then(|v| v.first())
            .map(String::as_str)
            .unwrap_or("")
    }

    /// `Header.has`: presence, *even for a key mapped to an empty list*. This is the test `serveContent`
    /// uses to decide whether the caller already supplied a Content-Type, and it is why presence and
    /// non-empty are different questions here.
    pub fn has(&self, key: &str) -> bool {
        self.map.contains_key(canonical_mime_header_key(key).as_str())
    }

    /// `Header.Values`, and the only way to see the get-first rule directly.
    pub fn values(&self, key: &str) -> &[String] {
        self.map
            .get(canonical_mime_header_key(key).as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// The keys the map actually holds, in sort order — the view `encPairs` renders, and the one that shows
    /// two spellings collapsing into one stored key.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.map.keys().map(String::as_str)
    }

    /// Key and value list, in sort order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &[String])> {
        self.map.iter().map(|(k, v)| (k.as_str(), v.as_slice()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_case_not_upper_case() {
        assert_eq!(canonical_mime_header_key("content-type"), "Content-Type");
        assert_eq!(canonical_mime_header_key("CONTENT-TYPE"), "Content-Type");
        assert_eq!(canonical_mime_header_key("If-MODIFIED-SINCE"), "If-Modified-Since");
        // Go spells it this way, and `serveContent` compares against the spelling, not the intent.
        assert_eq!(canonical_mime_header_key("ETag"), "Etag");
        // A `-` keeps the "next letter is word-initial" flag set, so a doubled dash swallows the case of
        // the letter after it and the letter after *that* one is still raised.
        assert_eq!(canonical_mime_header_key("x--y"), "X--Y");
        assert_eq!(canonical_mime_header_key("x-odd"), "X-Odd");
    }

    #[test]
    fn invalid_keys_survive_verbatim() {
        // A space is the documented non-canonicalising case.
        assert_eq!(canonical_mime_header_key("Content Type"), "Content Type");
        assert_eq!(canonical_mime_header_key("content type"), "content type");
        // So is any other byte outside the token set, including a control character and a non-ASCII
        // byte, which `validHeaderFieldByte` rejects by construction (`c >= 128` is never in the mask).
        assert_eq!(canonical_mime_header_key("Content\x01Type"), "Content\x01Type");
        assert_eq!(canonical_mime_header_key("caf\u{e9}"), "caf\u{e9}");
        assert_eq!(canonical_mime_header_key(""), "");
        // A `|` *is* a token byte, so this one does canonicalise.
        assert_eq!(canonical_mime_header_key("a|b"), "A|b");
    }

    #[test]
    fn header_stores_under_the_folded_key_and_reads_first() {
        let mut h = Header::new();
        h.add("content-type", "text/html");
        h.add("CONTENT TYPE", "other");
        h.add("Content Type", "kept");
        h.add("Content-Type", "second");
        // Add appends, Get answers the first.
        assert_eq!(h.get("Content-Type"), "text/html");
        assert_eq!(h.values("content-type").len(), 2);
        // A key the canonicaliser refused is reachable only under its *own* spelling: the two space spellings
        // are two separate entries, and neither answers to the canonical name.
        assert_eq!(h.get("Content Type"), "kept");
        assert_eq!(h.get("CONTENT TYPE"), "other");
        assert_eq!(h.keys().collect::<Vec<_>>(), ["CONTENT TYPE", "Content Type", "Content-Type"]);
        // Presence is not the same as non-empty: `Set` to `""` still counts as "the caller chose a type".
        h.set("Content-Type", "");
        assert!(h.has("Content-Type"));
        assert_eq!(h.get("Content-Type"), "");
        h.del("content-type");
        assert!(!h.has("Content-Type"));
        // A key whose list is empty is absent to `Get` (Go tests `len(v) == 0`) but present to `has`.
        let mut g = Header::new();
        g.map.insert("X-Empty".to_string(), Vec::new());
        assert!(g.has("X-Empty"));
        assert_eq!(g.get("X-Empty"), "");
    }

    #[test]
    fn trim_is_the_ascii_cutset_not_unicode() {
        assert_eq!(trim_string("  \"x\"  "), "\"x\"");
        assert_eq!(trim_string("\t\r\nx "), "x");
        // `str::trim` would also remove these.
        assert_eq!(trim_string("\u{a0}x"), "\u{a0}x");
        assert_eq!(trim_string("x\u{b}"), "x\u{b}");
        // A form feed is whitespace to Go's `strings.TrimSpace` and not to this.
        assert_eq!(trim_string("\u{c}x"), "\u{c}x");
        assert_eq!(trim_string(""), "");
        assert_eq!(trim_string("   "), "");
    }
}
