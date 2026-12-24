// SPDX-License-Identifier: Apache-2.0
//
// Ported from Go 1.26.11 `encoding/base64` — `base64.go:288-360` (`decodeQuantum`) and
// `:236-286` (`Decode`) — for the `StdEncoding` option set only
// (`base64.go:128`: `NewEncoding(StdPadding, false, stdEnc, stdDec)`). Apache-2.0. See NOTICE.

//! `base64.StdEncoding.DecodeString`, quirks included, because two `internal/` packages feed
//! attacker-controlled bytes straight into it and one of them turns its error into an admin message.
//!
//! RS-05b-1 (RD-26) moved this module out of `eyves-auth` for the same reason `encoding/json`
//! moved: `config.DecryptNodeToken` decodes an at-rest blob with this very `StdEncoding`, and a
//! third copy of the offset rules would be a third answer about where Go says `input byte N`.
//! `eyves_auth::gob64` still resolves, as the re-export it became.
//!
//! The panel already carries two other base64 implementations, and all three differ *on purpose*:
//!
//! - `eyves_auth::gojwt::decode_segment` is `RawURLEncoding.Strict()` — no padding, `-_` alphabet, and
//!   non-zero leftover bits **are** an error. That is what `golang-jwt` uses for a token segment.
//! - [`std_encode`] here is the *encoder*, pinned byte for byte by `sts_token.csv` and used by
//!   `eyves_auth::sts::generate_session_token` and `internal/kms`.
//! - [`std_decode`] here is the *decoder*, which is what `internal/kms` (`kms.go:127`, `:139`) and
//!   `internal/license` (`license.go:106`, `:115`) call.
//!
//! # What a "normal" base64 decoder would get wrong
//!
//! - **`StdEncoding` is not strict** (`NewEncoding(StdPadding, false, …)`). The bits of the last
//!   character that no output byte can hold are *ignored*, so `"AE=="` decodes to the same single
//!   byte as `"AA=="`. A strict decoder rejects it — and a rejected key material is a KMS error
//!   where upstream stores a working key.
//! - **CR and LF are skipped anywhere in the input**, not just at the end (`decodeQuantum` does
//!   `j--; continue`). A stored key material with an embedded newline decodes fine here.
//! - **The error is an offset**, and the offset depends on *which* padding position failed:
//!   `si-1` for a bad character, `si-j` for a short tail, `len(src)` for a missing second `=`, and
//!   `si` for garbage after the padding. Those digits reach logs and, via
//!   `密钥材料 base64 解码失败: %w` / `密文 base64 解码失败: %w`, a client body.
//! - **Trailing garbage after `=` is an error but still reports the bytes decoded so far**
//!   (`return si, dlen-1, err`); `DecodeString` throws the count away because the error is non-nil,
//!   so only the message matters.
//! - A one-character tail (`"A"`, `"QQQ"`) is an error at the *start* of that tail, not at its end.

use std::fmt;

/// `base64.CorruptInputError` — Go's `Error()` is exactly this sentence with the byte offset.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorruptInputError(pub usize);

impl fmt::Display for CorruptInputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "illegal base64 data at input byte {}", self.0)
    }
}

impl std::error::Error for CorruptInputError {}

/// `base64.StdEncoding.DecodeString(s)`, returning Go's `CorruptInputError` offset on failure.
///
/// The output length is `DecodedLen` minus the padding, exactly as `Decode` computes it; newlines
/// inside the input consume input bytes but produce nothing.
pub fn std_decode(src: &[u8]) -> Result<Vec<u8>, CorruptInputError> {
    // `make([]byte, DecodedLen(len(src)))` is `len(src)/4*3` for a padded encoding.
    let mut out: Vec<u8> = Vec::with_capacity(src.len() / 4 * 3);
    let mut si = 0usize;
    while si < src.len() {
        let (next, produced, err) = decode_quantum(src, si);
        out.extend_from_slice(&produced);
        if let Some(offset) = err {
            // `DecodeString` discards `n` whenever `err != nil`, so the partial output is dropped.
            return Err(CorruptInputError(offset));
        }
        si = next;
    }
    Ok(out)
}

/// `enc.decodeQuantum(dst, src, si)`: the new read offset, the bytes this quantum produced, and the
/// offset of a `CorruptInputError` if there is one.
fn decode_quantum(src: &[u8], start: usize) -> (usize, Vec<u8>, Option<usize>) {
    let mut si = start;
    let mut dbuf = [0u8; 4];
    let mut dlen = 4usize;
    let mut j = 0usize;

    while j < 4 {
        if si == src.len() {
            return match j {
                // A clean boundary: the next `Decode` iteration sees `si == len(src)` and stops.
                0 => (si, Vec::new(), None),
                // `enc.padChar != NoPadding`, so 1, 2 or 3 leftover characters are all an error —
                // reported at the first of them.
                _ => (si, Vec::new(), Some(si - j)),
            };
        }
        let inp = src[si];
        si += 1;

        if let Some(v) = decode_char(inp) {
            dbuf[j] = v;
            j += 1;
            continue;
        }
        if inp == b'\n' || inp == b'\r' {
            // Go writes `j--; continue` inside its `for j` loop, i.e. the position is not consumed.
            continue;
        }
        if inp != b'=' {
            return (si, Vec::new(), Some(si - 1));
        }

        // Padding reached mid-quantum.
        match j {
            0 | 1 => return (si, Vec::new(), Some(si - 1)),
            2 => {
                // `"=="` is expected and the first `=` is already consumed.
                while si < src.len() && matches!(src[si], b'\n' | b'\r') {
                    si += 1;
                }
                if si == src.len() {
                    return (si, Vec::new(), Some(src.len()));
                }
                if src[si] != b'=' {
                    return (si, Vec::new(), Some(si - 1));
                }
                si += 1;
            }
            _ => {}
        }
        while si < src.len() && matches!(src[si], b'\n' | b'\r') {
            si += 1;
        }
        let err = if si < src.len() { Some(si) } else { None };
        dlen = j;
        return (si, emitted(dbuf, dlen), err);
    }

    (si, emitted(dbuf, dlen), None)
}

/// Go's `val` assembly followed by the `dbuf[2], dbuf[1], dbuf[0] = …` shuffle and the
/// `switch dlen` that writes `dlen-1` bytes. `StdEncoding` is non-strict, so the leftover-bit checks
/// that would return an error here are absent by design.
fn emitted(dbuf: [u8; 4], dlen: usize) -> Vec<u8> {
    let val = u32::from(dbuf[0]) << 18
        | u32::from(dbuf[1]) << 12
        | u32::from(dbuf[2]) << 6
        | u32::from(dbuf[3]);
    [
        ((val >> 16) & 0xFF) as u8,
        ((val >> 8) & 0xFF) as u8,
        (val & 0xFF) as u8,
    ]
    .into_iter()
    .take(dlen - 1)
    .collect()
}

/// `stdDecode`'s 64 valid entries; everything else (including `=`) is the `0xff` sentinel.
fn decode_char(c: u8) -> Option<u8> {
    let v = match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    };
    Some(v)
}

const B64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `base64.StdEncoding.EncodeToString`: RFC 4648 alphabet, padded, no line breaks.
///
/// Public because the token is stored *and* compared as this text: `ValidateTemporaryCredentials`
/// runs `subtle.ConstantTimeCompare` on it, so an encoder that emits `\n` every 76 characters
/// (`base64.NewEncoder` with a line-width, as `encoding/pem` uses) would invalidate every existing
/// session rather than fail loudly.
pub fn std_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    let mut chunks = data.chunks_exact(3);
    for chunk in &mut chunks {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(chunk[1]) << 8) | u32::from(chunk[2]);
        push_b64(&mut out, (n >> 18) & 63);
        push_b64(&mut out, (n >> 12) & 63);
        push_b64(&mut out, (n >> 6) & 63);
        push_b64(&mut out, n & 63);
    }
    match chunks.remainder() {
        [a] => {
            let n = u32::from(*a) << 16;
            push_b64(&mut out, (n >> 18) & 63);
            push_b64(&mut out, (n >> 12) & 63);
            out.push('=');
            out.push('=');
        }
        [a, b] => {
            let n = (u32::from(*a) << 16) | (u32::from(*b) << 8);
            push_b64(&mut out, (n >> 18) & 63);
            push_b64(&mut out, (n >> 12) & 63);
            push_b64(&mut out, (n >> 6) & 63);
            out.push('=');
        }
        _ => {}
    }
    out
}

fn push_b64(out: &mut String, index: u32) {
    out.push(char::from(B64_ALPHABET[index as usize]));
}
