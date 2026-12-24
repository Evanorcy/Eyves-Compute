// SPDX-License-Identifier: Apache-2.0
//
// Ports Go 1.26.11 `encoding/hex` (`hex.go:17` `hextable`, `:18-33` `reverseHexTable`,
// `:45-53` `Encode`, `:87-110` `Decode`, `:126-130` `EncodeToString`, `:138-143` `DecodeString`)
// for the subset the panel uses. Apache-2.0. See NOTICE.

//! `encoding/hex`, the two directions an operator-supplied AES key travels in.
//!
//! RS-05b-1 (RD-27) made this the crate's one hex port. It started life as three private functions
//! inside `eyves-configstore`'s node-token codec, where it is load-bearing in both directions: an
//! operator pastes a key into `EYVESCLOUD_NODE_TOKEN_KEY`, [`decode`] turns it into 32 bytes, and the
//! key *file* path writes a freshly generated key back out with [`encode`] — so a port that produced
//! upper-case text there would still decrypt its own rows while every `grep`-based operator runbook and
//! every later read of that file would be comparing a different spelling.
//!
//! # Why this is a port and not a dependency
//!
//! Hex is trivial to type out, which is exactly why a panel crate must not have four private copies of
//! the alphabet table (RD-20). This module is the canonical one; the remaining hand-written tables are
//! recorded in the manual as they get folded in.
//!
//! # Facts worth reading twice
//!
//! * **Case-insensitive on the way in, lower case on the way out** (`reverseHexTable` folds `A-F` onto
//!   `a-f`, `hextable` only spells the lower half). `0123ABCD…` and `0123abcd…` are the same key.
//! * **Two errors, one answer here.** Go has `ErrLength` for an odd count (`hex.go:67`) and
//!   `InvalidByteError` for a non-hex byte (`:70-74`). Every call site in `internal/config` discards
//!   the distinction and answers with one fixed sentence, so [`decode`] returns `Option`, and the
//!   byte-for-byte error text stays unreproduced rather than being invented.
//! * **Go validates the dangling character before complaining about the length** (`hex.go:100-106`), and
//!   returns the bytes decoded *before* the error. Both are unobservable through `DecodeString`, whose
//!   callers in this project test `err != nil` and drop the slice, so this port rejects an odd count
//!   immediately — same accept/reject set, no partial output to reason about.
//! * **Byte-oriented, not string-oriented.** The argument is `&[u8]`: an environment value is bytes, and
//!   `0xFF` (which `reverseHexTable` maps to `0xff`, i.e. not a nibble) cannot appear in a Rust `str`.

/// Go's `hextable` (`hex.go:17`) — the only spelling `Encode` produces.
const HEXTABLE: &[u8; 16] = b"0123456789abcdef";

/// `hex.EncodeToString` (`hex.go:126`): two lower-case characters per byte.
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        // Both pushed characters are ASCII, so `as char` is the right conversion and not a code point.
        out.push(HEXTABLE[usize::from(byte >> 4)] as char);
        out.push(HEXTABLE[usize::from(byte & 0x0f)] as char);
    }
    out
}

/// `hex.DecodeString` (`hex.go:138`), reduced to what its callers can observe.
///
/// `None` covers both of Go's errors — see the module documentation for why one `Option` is the honest
/// shape here. No UTF-8 assumption is made: a byte outside `0-9a-fA-F` is simply not a hex character.
pub fn decode(src: &[u8]) -> Option<Vec<u8>> {
    if src.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(src.len() / 2);
    for pair in src.chunks_exact(2) {
        out.push(nibble(pair[0])? << 4 | nibble(pair[1])?);
    }
    Some(out)
}

/// The `reverseHexTable` lookup (`hex.go:18-33`): `0-9`, `a-f`, `A-F`, and nothing else.
fn nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_is_lower_case_and_two_characters_per_byte() {
        assert_eq!(encode(&[]), "");
        assert_eq!(encode(&[0x00, 0x0f, 0xff]), "000fff");
        assert_eq!(encode(b"A"), "41");
    }

    #[test]
    fn decode_folds_upper_case_onto_lower() {
        assert_eq!(decode(b"000FFF"), Some(vec![0x00, 0x0f, 0xff]));
        assert_eq!(decode(b"41"), Some(vec![b'A']));
        assert_eq!(decode(b"41"), decode(b"41"), "same input, same key");
    }

    #[test]
    fn decode_rejects_what_go_rejects() {
        assert_eq!(decode(b""), Some(Vec::new()), "an empty string is zero bytes, not an error");
        assert_eq!(decode(b"0"), None, "an odd count is ErrLength");
        assert_eq!(decode(b"0z0"), None, "Go reports the invalid byte; either way the key is refused");
        assert_eq!(decode(b"g0"), None, "a non-hex character is InvalidByteError");
        assert_eq!(decode(b"3 1f"), None, "an embedded space is a hex error — `hex` trims nothing");
        assert_eq!(decode(&[0xff]), None, "a non-ASCII byte is not hex text");
        assert_eq!(decode(&[b'0', 0xff]), None);
    }

    #[test]
    fn every_byte_round_trips() {
        // Derived rather than copied: the alphabet table is exercised across its whole domain.
        for byte in 0u8..=255 {
            assert_eq!(decode(encode(&[byte]).as_bytes()), Some(vec![byte]));
        }
    }
}
