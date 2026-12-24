// SPDX-License-Identifier: Apache-2.0
//
// The encoding half of the `encoding/json` port: `json.Marshal` for a decoded document, and the string
// writer every hand-rolled envelope in this workspace calls (RD-20). Split out of `gojson.rs` by
// RS-04b-2b (RD-18), behaviour unchanged (RD-22(ii)).
//
// Provenance: Go 1.26.11 `encoding/json` `encode.go:571-1064`, `tables.go`. See NOTICE.

//! Everything here **writes**: [`super::marshal`] for a [`super::Value`] tree, [`super::append_json_string`]
//! for a string inside any document, [`super::json_string`] for Go's `string(Map[k])v` conversion, and
//! [`super::append_json_number`] for the number spelling `goenc` shares. Reading a document is
//! [`super::scan`].

use super::{Error, Value};
use crate::gostrings::{REPLACEMENT, decode_rune};

// ---------------------------------------------------------------------------
// Encoding — what `json.Marshal` writes
// ---------------------------------------------------------------------------

/// `encodeState.appendString(dst, src, escapeHTML)`, i.e. `json.Marshal`'s string writer
/// (encode.go:999-1064).
///
/// This is the **one** copy of that function in the workspace (RD-20). Two other crates had written
/// their own: `eyves-auth`'s STS session-token builder and `eyves-http`'s error-envelope writer, both
/// of which now call here. The signature takes `&[u8]` rather than `&str` because a Go `string` is a
/// byte slice and the panel's callers hold bytes that never passed through UTF-8 validation — a
/// percent-decoded query parameter or a claim segment — and Go's behaviour for those bytes is the
/// contract, not a corner case:
///
/// * `escapeHTML = true` (the `json.Marshal` default) is the only mode the panel uses; the
///   `false` arm is kept because it is the same loop and dropping it would hide why `<`, `>`, `&`
///   appear in the table below.
/// * 0x08 and 0x0c are `\b` and `\f`; every other byte below 0x20 becomes `\u00xx` in **lower-case**
///   hex, from `encode.go`'s own `hex` constant — not [`crate::gohex`], which is `encoding/hex`
///   (RD-27's exemption list).
/// * 0x7f is **copied verbatim**: both `safeSet` and `htmlSafeSet` (tables.go) mark DEL safe.
/// * U+2028 / U+2029 are escaped even with `escapeHTML` off, because they terminate a JSONP script.
/// * an undecodable byte emits the six characters `\ufffd` and consumes **one** byte — the
///   `size == 1` test at encode.go:1040. Note this differs from the *decoder*, which rewrites the same
///   bytes into real U+FFFD characters (the decoder's own `unquote_bytes` helper); a document that
///   round-trips through `unmarshal_any` therefore never reaches this arm, which is why the corpus
///   marshals nine strings through the `rawstring` op instead of only round-tripping documents.
pub fn append_json_string(out: &mut Vec<u8>, src: &[u8], escape_html: bool) {
    /// `encode.go`'s `hex` constant, used for the `\u00xx` digits only.
    const HEX: &[u8; 16] = b"0123456789abcdef";

    out.push(b'"');
    let mut start = 0usize;
    let mut i = 0usize;
    while i < src.len() {
        let b = src[i];
        if b < 0x80 {
            if json_byte_safe(b, escape_html) {
                i += 1;
                continue;
            }
            out.extend_from_slice(&src[start..i]);
            match b {
                b'\\' | b'"' => out.extend_from_slice(&[b'\\', b]),
                0x08 => out.extend_from_slice(b"\\b"),
                0x0c => out.extend_from_slice(b"\\f"),
                b'\n' => out.extend_from_slice(b"\\n"),
                b'\r' => out.extend_from_slice(b"\\r"),
                b'\t' => out.extend_from_slice(b"\\t"),
                // Every remaining control byte; nothing else, because DEL is marked safe above.
                _ => out.extend_from_slice(&[b'\\', b'u', b'0', b'0', HEX[(b >> 4) as usize], HEX[(b & 0x0f) as usize]]),
            }
            i += 1;
            start = i;
            continue;
        }
        let (rune, size) = decode_rune(&src[i..]);
        if rune == REPLACEMENT && size == 1 {
            out.extend_from_slice(&src[start..i]);
            out.extend_from_slice(b"\\ufffd");
            i += size;
            start = i;
            continue;
        }
        if rune == 0x2028 || rune == 0x2029 {
            out.extend_from_slice(&src[start..i]);
            out.extend_from_slice(b"\\u202");
            out.push(HEX[(rune & 0x0f) as usize]);
            i += size;
            start = i;
            continue;
        }
        i += size;
    }
    out.extend_from_slice(&src[start..]);
    out.push(b'"');
}

/// `encoding/json`'s `htmlSafeSet` / `safeSet` decision for the only ASCII bytes the loop consults:
/// `false` for the controls 0x00-0x1f, for `"` and `\`, and — when `escape_html` — for `<`, `>`, `&`.
/// 0x7f is safe in both tables.
fn json_byte_safe(b: u8, escape_html: bool) -> bool {
    if b >= 0x20 && !matches!(b, b'"' | b'\\') {
        return !escape_html || !matches!(b, b'<' | b'>' | b'&');
    }
    false
}

/// [`append_json_string`] as a `String`, for callers that build a text body. The result is always
/// well-formed UTF-8 — every byte that is not ASCII is copied as a complete decoded rune, and the
/// undecodable ones became `\ufffd` text — so the lossy conversion is a formality, not a fallback.
pub fn json_string(src: &[u8]) -> String {
    let mut out = Vec::with_capacity(src.len() + 2);
    append_json_string(&mut out, src, true);
    String::from_utf8_lossy(&out).into_owned()
}

/// `floatEncoder.encode` for 64 bits (encode.go:571-603), appended as JSON number text.
///
/// The verb is chosen on the **float**, not on the digit count: `'e'` only once
/// `math.Abs(f) < 1e-6 || math.Abs(f) >= 1e21`, so `999999999999999900000` (the largest float64 below
/// 1e21, whose `{:e}` form is `9.999999999999999e20`) stays in `'f'`, while a naive "21 digits means
/// exponent" rule would change it. `0` and `-0` stay in `'f'` because the cutoff test is guarded by
/// `abs != 0`.
///
/// After the `'e'` write, Go edits the tail by hand: `1e-07` becomes `1e-7` (encode.go:594-600) but
/// `1e-22` does not, because only a *zero-padded* single digit is shortened. That is why the port
/// formats through [`crate::gostr::format_float_e`] instead of building the text itself.
pub(crate) fn append_json_number(out: &mut Vec<u8>, f: f64) -> Result<(), Error> {
    if f.is_nan() {
        return Err(Error::Unsupported("NaN".to_string()));
    }
    if f.is_infinite() {
        return Err(Error::Unsupported(if f > 0.0 { "+Inf" } else { "-Inf" }.to_string()));
    }
    let abs = f.abs();
    if abs != 0.0 && (abs < 1e-6 || abs >= 1e21) {
        let mut text = crate::gostr::format_float_e(f);
        let bytes = text.as_bytes();
        let n = bytes.len();
        if n >= 4 && bytes[n - 4] == b'e' && bytes[n - 3] == b'-' && bytes[n - 2] == b'0' {
            // Go writes `b[n-2] = b[n-1]` and truncates; dropping the padded zero does both.
            text.remove(n - 2);
        }
        out.extend_from_slice(text.as_bytes());
        return Ok(());
    }
    out.extend_from_slice(crate::gostr::format_float_f(f).as_bytes());
    Ok(())
}

/// One open container on [`marshal`]'s explicit stack.
enum Frame<'a> {
    Array { items: &'a [Value], next: usize },
    Object { entries: Vec<(&'a [u8], &'a Value)>, next: usize },
}

/// `json.Marshal(v)` for a document the decoder produced.
///
/// Keys are sorted by raw bytes before anything is written (encode.go:783-795,
/// `slices.SortFunc(sv, strings.Compare(i.ks, j.ks))`), so `{"b":1,"a":2}` comes back as `{"a":2,"b":1}`
/// and the object's insertion order — which [`super::Object`] otherwise keeps — is *not* part of the output.
/// Sorting happens on the unescaped key, which a port that sorted the encoded text would get wrong for
/// any key holding a character below `\u0022` (`json_marshal.csv`'s `{"\u0001":1,"!":2}`).
///
/// Like the decoder, this walks containers with an explicit stack rather than recursion. The input is
/// typically a document that *just passed* the 10000-level nesting limit ([`super::MAX_NESTING_DEPTH`]), and a
/// recursive writer would abort the process on exactly the input the parser was hardened to survive.
///
/// The only error is [`Error::Unsupported`], which no decoded tree can trigger — see
/// [`super::unmarshal_any`] — but a caller-built `Value` can, and Go returns `*UnsupportedValueError` there.
pub fn marshal(value: &Value) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    let mut stack: Vec<Frame<'_>> = Vec::new();
    let mut pending: Option<&Value> = Some(value);

    loop {
        if let Some(current) = pending.take() {
            match current {
                Value::Null => out.extend_from_slice(b"null"),
                Value::Bool(true) => out.extend_from_slice(b"true"),
                Value::Bool(false) => out.extend_from_slice(b"false"),
                Value::Number(n) => append_json_number(&mut out, n.value)?,
                Value::Str(s) => append_json_string(&mut out, s, true),
                Value::Array(items) => {
                    if items.is_empty() {
                        out.extend_from_slice(b"[]");
                    } else {
                        out.push(b'[');
                        stack.push(Frame::Array { items, next: 1 });
                        pending = Some(&items[0]);
                    }
                }
                Value::Object(object) => {
                    let mut entries: Vec<(&[u8], &Value)> =
                        object.iter().map(|(k, v)| (k.as_slice(), v)).collect();
                    if entries.is_empty() {
                        out.extend_from_slice(b"{}");
                        continue;
                    }
                    entries.sort_unstable_by(|a, b| a.0.cmp(b.0));
                    let (first_key, first_value) = entries[0];
                    out.push(b'{');
                    append_json_string(&mut out, first_key, true);
                    out.push(b':');
                    stack.push(Frame::Object { entries, next: 1 });
                    pending = Some(first_value);
                }
            }
            continue;
        }

        match stack.last_mut() {
            None => return Ok(out),
            Some(Frame::Array { items, next }) => {
                if *next < items.len() {
                    let index = *next;
                    *next += 1;
                    out.push(b',');
                    pending = Some(&items[index]);
                } else {
                    out.push(b']');
                    stack.pop();
                }
            }
            Some(Frame::Object { entries, next }) => {
                if *next < entries.len() {
                    let index = *next;
                    *next += 1;
                    let (key, child) = entries[index];
                    out.push(b',');
                    append_json_string(&mut out, key, true);
                    out.push(b':');
                    pending = Some(child);
                } else {
                    out.push(b'}');
                    stack.pop();
                }
            }
        }
    }
}

