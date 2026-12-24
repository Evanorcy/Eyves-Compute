// SPDX-License-Identifier: Apache-2.0
//
// The decoding half of the `encoding/json` port: the scanner state machine and the two entry points
// that turn a document into a [`Value`] tree. Split out of `gojson.rs` by RS-04b-2b (RD-18: a file
// over 1,200 lines is a directory), behaviour unchanged (RD-22(ii): visibility and names only).
//
// Provenance: Go 1.26.11 `encoding/json` `scanner.go:120-470`, `decode.go:604-1310`. See NOTICE.

//! Everything here is the **reader**: [`super::unmarshal_map`], [`super::unmarshal_any`] and
//! [`super::parse_for_struct`] are the three entry points, and the [`Parser`] below is the single state
//! machine behind all of them. The writer lives in [`super::write`]; the two never call each other, which
//! is why splitting them costs nothing.

use super::{Error, Number, Object, Value, MAX_NESTING_DEPTH};
use crate::gostrings::{REPLACEMENT, decode_rune};

/// `json.Unmarshal(data, &existingMap)`, which is what `MapClaims.UnmarshalJSON` does — it hands in
/// the receiver, so entries a previous call put there survive.
///
/// On [`Error::Syntax`] `dst` is left exactly as found. On [`Error::Type`] it holds the partial
/// decode. A top-level `null` *succeeds* and adds nothing, which is how `MapClaims` ends up empty
/// with no error for `null`, and why such a token then fails as "every required claim is missing"
/// rather than as "malformed".
pub fn unmarshal_map(data: &[u8], dst: &mut Object) -> Result<(), Error> {
    let mut parser = Parser::new(data);
    let mut value = parser.parse()?;
    let saved = parser.saved.take();

    // `mem::take` and not a move-out: `Value` implements `Drop`, so Rust will not let a field be
    // moved out of one.
    let shape = match &value {
        Value::Object(_) | Value::Null => None,
        other => Some(kind_name(other)),
    };
    if let Value::Object(object) = &mut value {
        for (key, child) in std::mem::take(object).0 {
            dst.insert(key, child);
        }
    }
    if let Some(kind) = shape {
        // Go's decoder reports the first saved error if there is one; the shape error otherwise.
        return Err(Error::Type(saved.unwrap_or_else(|| {
            format!("cannot unmarshal {kind} into Go value of type map[string]interface {{}}")
        })));
    }
    match saved {
        Some(message) => Err(Error::Type(message)),
        None => Ok(()),
    }
}

/// `json.Unmarshal(data, &struct)` — for the one caller that needs a struct: `sts.parseTrustPolicy`
/// decodes into the `trustPolicy` type, not into a map.
///
/// A struct target changes nothing about *scanning*: the same state machine decides whether the
/// document is accepted, and the same `*SyntaxError` message reaches the caller verbatim (`sts.go`
/// wraps it into `parse trust policy failed: %w`, so the text is on the wire). What does move is the
/// *storing*: `eyves_auth::sts` walks the returned [`Value`] tree itself, so any type error this
/// scanner-shaped path would have recorded is dropped here — Go's `d.savedError` for a struct is
/// field-path-qualified and produced while decoding continues, and reporting it at parse time would
/// both reorder and mis-word it.
///
/// Duplicate keys are *not* collapsed the way [`Object::insert`] would: a struct decoder is handed
/// every occurrence in document order, and what happens then depends on the field. `object()` writes
/// each occurrence into the same field slot, so for a string the last one wins; `array()` reuses the
/// slice it is given — it decodes into the elements already there from index 0 and truncates only at
/// the end — so `[A,B]` followed by `[C]` yields *C merged over A*, not C alone. That merge is
/// `eyves_auth::sts`'s job, and it can only do it because both occurrences are still here.
///
/// A number too large for a `float64` stays a number too: `literalStore`'s number arm only calls
/// `convertNumber` for an interface target, so `1e400` into `Effect string` is the plain type error
/// "cannot unmarshal number …", not the range error the map path records and stores as `nil`.
pub fn parse_for_struct(data: &[u8]) -> Result<Value, String> {
    let mut parser = Parser::new(data);
    parser.struct_target = true;
    parser.parse().map_err(|error| match error {
        // `parse` only ever returns syntax errors; the other two arms keep the mapping total instead
        // of resting a `unreachable!()` on a reading of this file.
        Error::Syntax(message) | Error::Type(message) | Error::Unsupported(message) => message,
    })
}

/// `decode.go`'s `d.value()` type names, which `eyves_auth::sts` and `eyves_auth::license` spell
/// into their own struct-decode errors. It is `pub` because RS-05b-0 moved the module: those two are
/// consumers in another crate now, and a `pub(crate)` item would have made the move a rewrite of the
/// error text they produce.
pub fn kind_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::Str(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// What the scanner expects at the current position.
enum State {
    /// A value may start here (top level, array element, object value).
    Value,
    /// Just after `[`: a value or the matching `]`.
    ArrayFirst,
    /// Just after `{` or `{"k":v,`: a quoted key or the matching `}`.
    ObjectKey,
    /// Just after a completed value inside a container: `,`, the closer, or nothing else.
    Separator,
    /// The top-level value is finished; only whitespace may follow.
    EndTop,
}

/// An open container, plus — for objects — the key whose value is about to be read.
enum Open {
    Array(Vec<Value>),
    Object(Object, Vec<u8>),
}

struct Parser<'a> {
    data: &'a [u8],
    pos: usize,
    /// Go's `d.savedError`: the first type error, recorded while decoding continues.
    saved: Option<String>,
    /// `true` when the caller decodes into a struct rather than an `interface{}`/map, which changes
    /// two things here: duplicate object keys are all kept in document order, and an out-of-range
    /// number stays a number rather than collapsing to the `nil` a failed `convertNumber` leaves
    /// behind. Both only matter to `eyves_auth::sts`. See [`parse_for_struct`].
    struct_target: bool,
}

impl<'a> Parser<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            saved: None,
            struct_target: false,
        }
    }

    /// Decodes one top-level value, then requires end of input. Any first type error is left in
    /// `self.saved`, mirroring `decodeState.savedError`, which the caller reads on success *and* on
    /// the shape-mismatch path.
    fn parse(&mut self) -> Result<Value, Error> {
        let mut stack: Vec<Open> = Vec::new();
        let mut root: Option<Value> = None;
        let mut state = State::Value;

        loop {
            match state {
                State::Value => {
                    self.skip_space();
                    let Some(c) = self.peek() else {
                        return Err(unexpected_end());
                    };
                    match c {
                        b'{' => {
                            self.pos += 1;
                            if stack.len() + 1 > MAX_NESTING_DEPTH {
                                return Err(self.syntax(c, "exceeded max depth"));
                            }
                            stack.push(Open::Object(Object::new(), Vec::new()));
                            state = State::ObjectKey;
                        }
                        b'[' => {
                            self.pos += 1;
                            if stack.len() + 1 > MAX_NESTING_DEPTH {
                                return Err(self.syntax(c, "exceeded max depth"));
                            }
                            stack.push(Open::Array(Vec::new()));
                            state = State::ArrayFirst;
                        }
                        b'"' => {
                            let text = self.quoted()?;
                            self.deliver(&mut stack, &mut root, Value::Str(text));
                            state = State::Separator;
                        }
                        b't' => {
                            self.literal(b"true")?;
                            self.deliver(&mut stack, &mut root, Value::Bool(true));
                            state = State::Separator;
                        }
                        b'f' => {
                            self.literal(b"false")?;
                            self.deliver(&mut stack, &mut root, Value::Bool(false));
                            state = State::Separator;
                        }
                        b'n' => {
                            self.literal(b"null")?;
                            self.deliver(&mut stack, &mut root, Value::Null);
                            state = State::Separator;
                        }
                        b'-' | b'0'..=b'9' => {
                            let number = self.number()?;
                            self.deliver(&mut stack, &mut root, number);
                            state = State::Separator;
                        }
                        _ => return Err(self.syntax(c, "looking for beginning of value")),
                    }
                }

                State::ArrayFirst => {
                    self.skip_space();
                    match self.peek() {
                        None => return Err(unexpected_end()),
                        Some(b']') => {
                            self.pos += 1;
                            if let Some(Open::Array(items)) = stack.pop() {
                                self.deliver(&mut stack, &mut root, Value::Array(items));
                            }
                            state = State::Separator;
                        }
                        Some(_) => state = State::Value,
                    }
                }

                State::ObjectKey => {
                    self.skip_space();
                    match self.peek() {
                        None => return Err(unexpected_end()),
                        // `}` closes only an object that has not seen a key yet. Go has two scanner
                        // states here — `stateBeginObject` (fresh `{`) and `stateBeginObjectKey`
                        // (after a comma) — and the latter reports `}` as
                        // "invalid character '}' looking for beginning of object key string". A
                        // member list is non-empty exactly once a key/value pair completed, so this
                        // guard reproduces both states with one.
                        Some(b'}')
                            if matches!(stack.last(), Some(Open::Object(m, _)) if m.is_empty()) =>
                        {
                            self.pos += 1;
                            if let Some(Open::Object(members, _)) = stack.pop() {
                                self.deliver(&mut stack, &mut root, Value::Object(members));
                            }
                            state = State::Separator;
                        }
                        Some(b'"') => {
                            let key = self.quoted()?;
                            self.skip_space();
                            match self.peek() {
                                None => return Err(unexpected_end()),
                                Some(b':') => {
                                    self.pos += 1;
                                    // The key belongs to the frame that is still open.
                                    if let Some(Open::Object(_, pending)) = stack.last_mut() {
                                        *pending = key;
                                    }
                                    state = State::Value;
                                }
                                Some(c) => return Err(self.syntax(c, "after object key")),
                            }
                        }
                        Some(c) => {
                            return Err(self.syntax(c, "looking for beginning of object key string"));
                        }
                    }
                }

                State::Separator => {
                    self.skip_space();
                    let Some(c) = self.peek() else {
                        return Err(unexpected_end());
                    };
                    match stack.last() {
                        // A value at the top level has already moved us to `EndTop`.
                        None => return Err(self.syntax(c, "after top-level value")),
                        Some(Open::Array(_)) => match c {
                            b',' => {
                                self.pos += 1;
                                state = State::Value;
                            }
                            b']' => {
                                self.pos += 1;
                                if let Some(Open::Array(items)) = stack.pop() {
                                    self.deliver(&mut stack, &mut root, Value::Array(items));
                                }
                                state = State::Separator;
                            }
                            _ => return Err(self.syntax(c, "after array element")),
                        },
                        Some(Open::Object(..)) => match c {
                            b',' => {
                                self.pos += 1;
                                state = State::ObjectKey;
                            }
                            b'}' => {
                                self.pos += 1;
                                if let Some(Open::Object(members, _)) = stack.pop() {
                                    self.deliver(&mut stack, &mut root, Value::Object(members));
                                }
                                state = State::Separator;
                            }
                            _ => return Err(self.syntax(c, "after object key:value pair")),
                        },
                    }
                }

                State::EndTop => {
                    self.skip_space();
                    return match self.peek() {
                        None => Ok(root.unwrap_or(Value::Null)),
                        Some(c) => Err(self.syntax(c, "after top-level value")),
                    };
                }
            }

            // `stateEndValue` with an empty parse stack is `stateEndTop`.
            if stack.is_empty() && matches!(state, State::Separator) {
                state = State::EndTop;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    fn skip_space(&mut self) {
        // Go's `isSpace`, exactly: these four and no others. `u8::is_ascii_whitespace` would also
        // swallow 0x0b and 0x0c, which the scanner rejects as control characters.
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.pos += 1;
        }
    }

    fn syntax(&self, c: u8, context: &str) -> Error {
        // `quote_char` already carries the single quotes, as Go's `quoteChar` does.
        let quoted = quote_char(c);
        Error::Syntax(format!("invalid character {quoted} {context}"))
    }

    /// Stores a completed value in the innermost open container, or as the top-level value.
    fn deliver(&mut self, stack: &mut Vec<Open>, root: &mut Option<Value>, value: Value) {
        match stack.last_mut() {
            Some(Open::Array(items)) => items.push(value),
            // A struct target is fed every occurrence (`object()` has no notion of "the key is
            // already there"); a map target only ever keeps the last one.
            Some(Open::Object(members, key)) if self.struct_target => {
                members.push(std::mem::take(key), value);
            }
            Some(Open::Object(members, key)) => members.insert(std::mem::take(key), value),
            // Only reachable from `State::Value` with an empty stack, i.e. the top-level value;
            // a second one is caught by `State::EndTop` before `deliver` is ever called again.
            None => *root = Some(value),
        }
    }

    /// Consumes a `true` / `false` / `null` literal, one scanner state at a time.
    ///
    /// Go's machine has a separate state per position — `stateT`, `stateTr`, `stateTru`, and each one
    /// names the byte it wanted — so a truncated or misspelled word reports the **offending next
    /// character** together with that expectation: `nan` is `invalid character 'a' in literal null
    /// (expecting 'u')`, not a bare "in literal". At end of input the offending character is the literal
    /// space `scanner.eof()` (scanner.go:161-168) feeds into the state machine, which is why `tru`
    /// reports `' '` rather than "unexpected end of JSON input".
    fn literal(&mut self, want: &[u8]) -> Result<(), Error> {
        let word = std::str::from_utf8(want).unwrap_or("");
        for expected in want {
            let got = match self.peek() {
                Some(c) => c,
                None => b' ',
            };
            if got != *expected {
                let context = format!("in literal {word} (expecting '{}')", *expected as char);
                return Err(self.syntax(got, &context));
            }
            self.pos += 1;
        }
        Ok(())
    }

    /// `stateNeg` … `stateE0`, then `strconv.ParseFloat` over the scanned text.
    fn number(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        let negative = self.peek() == Some(b'-');
        if negative {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(c) if matches!(c, b'1'..=b'9') => self.digits(),
            Some(c) if negative => return Err(self.syntax(c, "in numeric literal")),
            Some(c) => return Err(self.syntax(c, "looking for beginning of value")),
            // A lone `-` is `stateNeg` meeting `eof()`'s space: an invalid character, not a truncated
            // document. Only a *whitespace-tolerant* state turns end of input into "unexpected end".
            None if negative => return Err(self.syntax(b' ', "in numeric literal")),
            None => return Err(unexpected_end()),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !self.at_digit() {
                let c = self.peek().unwrap_or(b' ');
                return Err(self.syntax(c, "after decimal point in numeric literal"));
            }
            self.digits();
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !self.at_digit() {
                // `stateE` forwards straight to `stateESign`, so `1e` and `1e+` share one message.
                let c = self.peek().unwrap_or(b' ');
                return Err(self.syntax(c, "in exponent of numeric literal"));
            }
            self.digits();
        }

        let text = String::from_utf8_lossy(&self.data[start..self.pos]);
        // Copied out as `&'a [u8]` so the literal survives the `&mut self` reads below.
        let raw: &'a [u8] = self.data;
        let literal = &raw[start..self.pos];
        match parse_number(&text) {
            Ok(f) => Ok(Value::Number(Number::scanned(f, literal))),
            // A struct field never sees `convertNumber`, so the overflow is not an error *here* — the
            // caller's decoder is the one that reports it, as a type error against its own field.
            // `+Inf` only has to keep the kind right: `sts::Decoder` reads numbers through
            // `kind_name` and nothing else, while a struct decoder reads `text` and never `value`.
            Err(_) if self.struct_target => Ok(Value::Number(Number::scanned(f64::INFINITY, literal))),
            Err(message) => {
                // `d.saveError(err)` and no `v.Set`: the interface{} stays nil, decoding resumes.
                self.saved.get_or_insert(message);
                Ok(Value::Null)
            }
        }
    }

    fn at_digit(&self) -> bool {
        matches!(self.peek(), Some(b'0'..=b'9'))
    }

    fn digits(&mut self) {
        while self.at_digit() {
            self.pos += 1;
        }
    }

    /// Scans a string literal from its opening quote to its closing one, then unquotes it.
    fn quoted(&mut self) -> Result<Vec<u8>, Error> {
        let start = self.pos;
        self.pos += 1;
        loop {
            let Some(c) = self.peek() else {
                return Err(unexpected_end());
            };
            self.pos += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let Some(e) = self.peek() else {
                        return Err(unexpected_end());
                    };
                    self.pos += 1;
                    if e == b'u' {
                        for _ in 0..4 {
                            let Some(h) = self.peek() else {
                                return Err(unexpected_end());
                            };
                            self.pos += 1;
                            if !h.is_ascii_hexdigit() {
                                return Err(self.syntax(h, "in \\u hexadecimal character escape"));
                            }
                        }
                    } else if !matches!(
                        e,
                        b'b' | b'f' | b'n' | b'r' | b't' | b'\\' | b'/' | b'"'
                    ) {
                        return Err(self.syntax(e, "in string escape code"));
                    }
                }
                _ if c < 0x20 => return Err(self.syntax(c, "in string literal")),
                _ => {}
            }
        }
        Ok(unquote_bytes(&self.data[start..self.pos]))
    }
}

fn unexpected_end() -> Error {
    Error::Syntax("unexpected end of JSON input".into())
}

/// `encoding/json`'s `quoteChar` (`scanner.go:600-612`): how a syntax error *names* the offending byte.
///
/// Two details make this more than a `{:?}`. Go converts the byte with `string(c)`, an integer-to-string
/// conversion, so 0xEF becomes **rune U+00EF** — the message carries the two UTF-8 bytes `ï`, which is
/// why a BOM is reported as `invalid character 'ï'` rather than as `'Ã'`. And a byte `strconv` does not
/// consider printable comes back *escaped*, in three different widths: the seven named forms (`\t`,
/// `\n`, …), `\xNN` below U+0020 and for DEL, and `\u00NN` for the C1 range, NBSP and the soft hyphen,
/// which are not `unicode.IsPrint` but are not below `' '` either.
///
/// Interpolating the raw byte instead — the obvious one-liner — puts a literal NUL or TAB inside an
/// error string that `license.validateFile` hands to the settings page, where it renders as nothing at
/// all and the admin sees `invalid character ''`.
fn quote_char(c: u8) -> String {
    // Go special-cases the two characters whose `strconv` outer quotes would be wrong, and a backslash is
    // escaped by `appendEscapedRune` *before* it asks whether the rune is printable, so it needs a case
    // here too even though `quoteChar` itself does not have one.
    let body = match c {
        b'\'' => r"\'".to_string(),
        b'"' => r#"""#.to_string(),
        b'\\' => r"\\".to_string(),
        _ => quote_rune(char::from(c)),
    };
    format!("'{body}'")
}

/// The body of `strconv.Quote(string(r))` for one rune — `appendEscapedRune` (`strconv/quote.go:64-112`)
/// over the Latin-1 range a scanner byte can denote, where the `\U%08x` arm is unreachable.
fn quote_rune(r: char) -> String {
    if is_print(r) {
        return r.to_string();
    }
    let named = match r {
        '\u{07}' => r"\a",
        '\u{08}' => r"\b",
        '\u{0c}' => r"\f",
        '\n' => r"\n",
        '\r' => r"\r",
        '\t' => r"\t",
        '\u{0b}' => r"\v",
        // Not one of the seven: `r < ' ' || r == 0x7f` takes `\x`, everything else `\u00`.
        _ => {
            let v = u32::from(r);
            return if v < 0x20 || v == 0x7f {
                format!(r"\x{v:02x}")
            } else {
                format!(r"\u{v:04x}")
            };
        }
    };
    named.to_string()
}

/// `strconv.IsPrint`, i.e. `unicode.IsPrint`, for the runes this call site can produce: letters, marks,
/// numbers, punctuation, symbols and U+0020. That excludes the C0 and C1 controls, DEL, the NBSP (Zs)
/// and the soft hyphen (Cf), and includes the rest of Latin-1.
fn is_print(r: char) -> bool {
    !matches!(u32::from(r), 0x00..=0x1f | 0x7f..=0xa0 | 0xad)
}

/// `strconv.ParseFloat(s, 64)` for a token the scanner already accepted.
///
/// Rust parses `1e400` as `+inf`; Go answers `ErrRange`, and that difference is what makes
/// `{"exp":1e400}` a rejected token with a `nil` claim rather than a session that never expires.
/// Underflow (`1e-400`) is `0` with no error in both languages, so it is *not* an error here.
fn parse_number(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(f) if f.is_finite() => Ok(f),
        Ok(_) => Err(format!(
            "cannot unmarshal number {text} into Go value of type float64"
        )),
        Err(e) => Err(format!("invalid number literal {text}: {e}")),
    }
}


/// `utf8.EncodeRune` for a rune produced by [`decode_rune`] or [`getu4`].
fn encode_rune(out: &mut Vec<u8>, r: u32) {
    let c = char::from_u32(r).unwrap_or('\u{FFFD}');
    out.extend_from_slice(c.encode_utf8(&mut [0u8; 4]).as_bytes());
}

/// `json.getu4`: the four hex digits after `\u` at the head of `s`, or -1.
fn getu4(s: &[u8]) -> i32 {
    if s.len() < 6 || s[0] != b'\\' || s[1] != b'u' {
        return -1;
    }
    let mut value: i32 = 0;
    for &c in &s[2..6] {
        let digit = match c {
            b'0'..=b'9' => i32::from(c - b'0'),
            b'a'..=b'f' => i32::from(c - b'a') + 10,
            b'A'..=b'F' => i32::from(c - b'A') + 10,
            _ => return -1,
        };
        value = value * 16 + digit;
    }
    value
}

/// `unicode.IsSurrogate`.
fn is_surrogate(r: u32) -> bool {
    (0xD800..0xE000).contains(&r)
}

/// `utf16.DecodeRune(high, low)`: the combined rune, or U+FFFD when the two halves are not a valid
/// surrogate pair. `unquoteBytes` uses "not U+FFFD" as its test for *consume the second escape*.
fn decode_surrogate_pair(high: u32, low: u32) -> u32 {
    if (0xD800..=0xDBFF).contains(&high) && (0xDC00..=0xDFFF).contains(&low) {
        // `utf16.SurrogateBias` lands this in the range above U+FFFF: the base is 0x10000, *not*
        // U+FFFD. Using REPLACEMENT here yields a well-formed but wrong rune (0x1F5FD for U+1F600),
        // which the corpus catches as a claim value that differs by three code points.
        0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00)
    } else {
        REPLACEMENT
    }
}

/// Go's `unquoteBytes`, given the literal *including* both quotes.
///
/// Two behaviours here are the ones a Rust port tends to lose. First, the pre-scan that decides
/// whether any unquoting is needed at all breaks on an **invalid UTF-8 byte** as well as on `\`, `"`
/// and a control character (decode.go:1205-1215), so the "return the original bytes" fast path is only
/// ever taken for a literal that is already well-formed. The consequence is worth stating plainly,
/// because [`marshal`] relies on it: **a string that came out of the decoder is valid UTF-8**. Raw
/// `\xFF\xFE` in a literal becomes the six bytes `\xEF\xBF\xBD\xEF\xBF\xBD` — one U+FFFD per undecodable
/// byte, which is what `jwt_parse.csv` row `cl-raw-utf8` records and what an earlier draft of this
/// comment claimed the other way.
///
/// Second, the escape table is *wider* than the scanner's: decode.go:1236 accepts `\'` even though
/// `stateInStringEsc` rejects it, so the arm exists and is unreachable rather than deleted.
fn unquote_bytes(s: &[u8]) -> Vec<u8> {
    if s.len() < 2 || s[0] != b'"' || s[s.len() - 1] != b'"' {
        return Vec::new();
    }
    let body = &s[1..s.len() - 1];

    // "Check for unusual characters. If there are none, then no unquoting is needed."
    let mut r = 0;
    while r < body.len() {
        let c = body[r];
        if c == b'\\' || c == b'"' || c < b' ' {
            break;
        }
        let (rr, size) = decode_rune(&body[r..]);
        if rr == REPLACEMENT && size == 1 {
            break;
        }
        r += size;
    }
    if r == body.len() {
        return body.to_vec();
    }

    let mut out = Vec::with_capacity(body.len() + 2 * 4);
    out.extend_from_slice(&body[..r]);
    while r < body.len() {
        let c = body[r];
        if c != b'\\' {
            if c == b'"' || c < b' ' {
                break;
            }
            if c < 0x80 {
                out.push(c);
                r += 1;
                continue;
            }
            // Coerce to well-formed UTF-8.
            let (rr, size) = decode_rune(&body[r..]);
            r += size;
            encode_rune(&mut out, rr);
            continue;
        }

        r += 1;
        let Some(&e) = body.get(r) else { break };
        match e {
            b'"' | b'\\' | b'/' | b'\'' => {
                out.push(e);
                r += 1;
            }
            b'b' => {
                out.push(0x08);
                r += 1;
            }
            b'f' => {
                out.push(0x0C);
                r += 1;
            }
            b'n' => {
                out.push(b'\n');
                r += 1;
            }
            b'r' => {
                out.push(b'\r');
                r += 1;
            }
            b't' => {
                out.push(b'\t');
                r += 1;
            }
            b'u' => {
                // Go rewinds to the backslash here so `getu4` can see `\u`; `r - 1` is that byte.
                let rr = getu4(&body[r - 1..]);
                if rr < 0 {
                    break;
                }
                // Past `\uXXXX`: `r` was on the `u`, five more bytes end the escape.
                r += 5;
                let mut rune = rr as u32;
                if is_surrogate(rune) {
                    let rr1 = getu4(&body[r..]);
                    let joined = decode_surrogate_pair(rune, rr1.max(0) as u32);
                    if joined != REPLACEMENT {
                        // A valid pair: the second escape is consumed as well.
                        r += 6;
                        encode_rune(&mut out, joined);
                        continue;
                    }
                    rune = REPLACEMENT;
                }
                encode_rune(&mut out, rune);
            }
            _ => break,
        }
    }
    out
}


/// `json.Unmarshal(data, &doc)` for `var doc any` — the shape `marshalEncryptingFields` and
/// `jsonFieldsEncryptedSane` (secrets_at_rest.go:83, :144) use.
///
/// Unlike [`unmarshal_map`] this cannot produce a *shape* error: an `interface{}` accepts every JSON
/// value, so the only recorded error is a number the target `float64` cannot hold, and even then
/// decoding **continues** — `{"n":1e400,"b":2}` yields `{n: nil, b: 2}` plus one error, which is why the
/// return type is a pair rather than a `Result`. On a **syntax** error Go stores nothing at all, which
/// the caller sees as `null` if it marshals the variable anyway; that is what the pair's [`Value::Null`]
/// models, and every refusing row of `json_marshal.csv` pins it.
pub fn unmarshal_any(data: &[u8]) -> (Value, Option<Error>) {
    let mut parser = Parser::new(data);
    match parser.parse() {
        Err(error) => (Value::Null, Some(error)),
        Ok(value) => (value, parser.saved.take().map(Error::Type)),
    }
}
