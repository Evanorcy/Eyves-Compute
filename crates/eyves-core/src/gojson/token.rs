// SPDX-License-Identifier: Apache-2.0
//
// The grammar half of the `encoding/json` port: the one scanner state machine that decides whether a
// document is well-formed, and which bytes belong to which token. Ported from Go 1.26.11
// `encoding/json` `scanner.go:120-470` plus the opcode loop of `decode.go:271-405`. See NOTICE.

//! The **grammar**, kept apart from both of its consumers.
//!
//! Go splits the same way: `scanner.go` decides what is legal and where each token ends, and
//! `decode.go` decides what to *store*. This module is `scanner.go` — [`walk`] is the whole state machine,
//! and a [`Sink`] receives one call per completed token. It exists because RS-04b-2b added a second
//! consumer: the tree decoder in [`super::scan`] cannot serve a struct decode (a `Value` is built from
//! nothing, while Go stores into whatever the caller's field already holds — see the module documentation
//! of [`super`]), so a struct decoder needs the same document walked a second way. Two state machines over
//! one grammar would be RD-20's two answers to one question, so the grammar is extracted once and both
//! paths drive it.
//!
//! What stays here, and only here:
//!
//! * the whitespace set (`' '`, `\t`, `\r`, `\n` — not 0x0b/0x0c, which the scanner rejects);
//! * the number grammar (`stateNeg` … `stateE0`), as a **span**, never as a parsed value;
//! * the string grammar and `unquote_bytes`, including the `\'` arm that the scanner rejects but the
//!   unquote table accepts;
//! * the `true` / `false` / `null` literal states, which report the *offending next byte* against the
//!   expectation for that position;
//! * the 10000-container nesting cap, counted when a container is opened;
//! * [`quote_char`], how a syntax error names the byte that upset it.
//!
//! What deliberately does **not** live here: anything about target types. Whether a repeated object key
//! collapses, whether `1e400` becomes an error or a number, and what a `null` does to a field are the
//! sink's business — Go keeps them in `decode.go` for the same reason.

use super::Error;
use crate::gostrings::{REPLACEMENT, decode_rune};

/// A completed token, handed to [`Sink::literal`].
///
/// A number travels as its **raw document bytes** — what `decode.go` calls `item`
/// (`d.data[start:d.readIndex()]`) — because that is what `literalStore` parses and spells into its type
/// errors: `cannot unmarshal number 1.5 into Go struct field Container.cpu of type int`. A float64 cannot
/// carry that: it loses `1e2` versus `100`, and it rounds `9223372036854775808` to something that no
/// longer overflows. See [`super::Number`].
///
/// The other literals need no span. Go names them by kind only — `Value: "string"`, `Value: "bool"`,
/// `Value: "null"` — and a string's *unquoted* bytes are what both `SetString` and the `[]byte` base64 arm
/// consume, so the quoted form would be a second answer to a question nobody asks here.
pub(crate) enum Lit<'a> {
    /// A quoted string, already through Go's `unquote_bytes`.
    Str(Vec<u8>),
    /// A number literal, unparsed.
    Num(&'a [u8]),
    /// `true` or `false`.
    Bool(bool),
    /// `null`.
    Null,
}

/// One JSON token, and nothing else. Implementors keep their own stack of what is open; this module only
/// promises the calls arrive in document order and only for a document the grammar accepted.
///
/// The calls are *not* a validation-free stream: [`Sink`] methods cannot fail, because in Go the scanner
/// panics on a bad token and the decoder's own store step never returns a syntax error.
pub(crate) trait Sink<'a> {
    /// A `{` was consumed and its contents follow.
    fn open_object(&mut self);
    /// A `[` was consumed and its contents follow.
    fn open_array(&mut self);
    /// An object key, delivered when its `:` is read — before the value, so a sink can pick a target
    /// field before anything is stored. The bytes are Go's `unquoteBytes` result, which is what
    /// `structFields.byExactName` and `byFoldedName` are looked up with.
    fn key(&mut self, name: Vec<u8>);
    /// A literal value in the position the last [`Sink::key`] pointed at, or at the top level.
    fn literal(&mut self, lit: Lit<'a>);
    /// The `}` matching the last [`Sink::open_object`].
    fn close_object(&mut self);
    /// The `]` matching the last [`Sink::open_array`].
    fn close_array(&mut self);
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

/// An open container, and — for an object — whether one member has completed yet.
///
/// The flag is what distinguishes Go's two states `stateBeginObject` (a fresh `{`, where `}` closes) from
/// `stateBeginObjectKey` (after a comma, where `}` is `invalid character '}' looking for beginning of
/// object key string`). It is counted here rather than read off a sink's contents so that a sink which
/// discards values — an unknown object key, Go's `d.skip()` — still cannot make a `{1,}` look fresh.
enum Open {
    Array,
    Object { seen: bool },
}

/// Walks one top-level value and then requires end of input, driving `sink`.
///
/// The only errors are [`Error::Syntax`]; a token the grammar accepts is always delivered, even when the
/// sink rejects it on type grounds (that is the sink's own [`super::Error::Type`], recorded
/// there and not here). Deliveries made before the error are not withdrawn: for `json.Unmarshal` that is
/// invisible, because Go validates the whole document first (`checkValid`, decode.go:102-112) and stores
/// nothing until it passes — this walk *is* that validation. The tree sink still keeps what it built, which
/// is what [`super::unmarshal_map`] needs to hand back the partial decode behind a *type* error.
pub(crate) fn walk<'a, S: Sink<'a>>(data: &'a [u8], sink: S) -> Result<(), Error> {
    let mut machine = Walk { data, pos: 0, stack: Vec::new(), sink };
    machine.run()
}

struct Walk<'a, S: Sink<'a>> {
    data: &'a [u8],
    pos: usize,
    stack: Vec<Open>,
    sink: S,
}

impl<'a, S: Sink<'a>> Walk<'a, S> {
    fn run(&mut self) -> Result<(), Error> {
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
                            if self.stack.len() + 1 > super::MAX_NESTING_DEPTH {
                                return Err(self.syntax(c, "exceeded max depth"));
                            }
                            self.stack.push(Open::Object { seen: false });
                            self.sink.open_object();
                            state = State::ObjectKey;
                        }
                        b'[' => {
                            self.pos += 1;
                            if self.stack.len() + 1 > super::MAX_NESTING_DEPTH {
                                return Err(self.syntax(c, "exceeded max depth"));
                            }
                            self.stack.push(Open::Array);
                            self.sink.open_array();
                            state = State::ArrayFirst;
                        }
                        b'"' => {
                            let text = self.quoted()?;
                            self.sink.literal(Lit::Str(text));
                            state = State::Separator;
                        }
                        b't' => {
                            self.literal(b"true")?;
                            self.sink.literal(Lit::Bool(true));
                            state = State::Separator;
                        }
                        b'f' => {
                            self.literal(b"false")?;
                            self.sink.literal(Lit::Bool(false));
                            state = State::Separator;
                        }
                        b'n' => {
                            self.literal(b"null")?;
                            self.sink.literal(Lit::Null);
                            state = State::Separator;
                        }
                        b'-' | b'0'..=b'9' => {
                            let text = self.number()?;
                            self.sink.literal(Lit::Num(text));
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
                            if matches!(self.stack.pop(), Some(Open::Array)) {
                                self.sink.close_array();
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
                        // `}` closes only an object that has not seen a member yet. Go has two scanner
                        // states here — `stateBeginObject` (fresh `{`) and `stateBeginObjectKey`
                        // (after a comma) — and the latter reports `}` as
                        // "invalid character '}' looking for beginning of object key string".
                        Some(b'}')
                            if matches!(self.stack.last(), Some(Open::Object { seen: false })) =>
                        {
                            self.pos += 1;
                            if matches!(self.stack.pop(), Some(Open::Object { .. })) {
                                self.sink.close_object();
                            }
                            state = State::Separator;
                        }
                        Some(b'"') => {
                            let name = self.quoted()?;
                            self.skip_space();
                            match self.peek() {
                                None => return Err(unexpected_end()),
                                Some(b':') => {
                                    self.pos += 1;
                                    self.sink.key(name);
                                    if let Some(Open::Object { seen }) = self.stack.last_mut() {
                                        *seen = true;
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
                    match self.stack.last() {
                        // A value at the top level has already moved us to `EndTop`.
                        None => return Err(self.syntax(c, "after top-level value")),
                        Some(Open::Array) => match c {
                            b',' => {
                                self.pos += 1;
                                state = State::Value;
                            }
                            b']' => {
                                self.pos += 1;
                                if matches!(self.stack.pop(), Some(Open::Array)) {
                                    self.sink.close_array();
                                }
                                state = State::Separator;
                            }
                            _ => return Err(self.syntax(c, "after array element")),
                        },
                        Some(Open::Object { .. }) => match c {
                            b',' => {
                                self.pos += 1;
                                state = State::ObjectKey;
                            }
                            b'}' => {
                                self.pos += 1;
                                if matches!(self.stack.pop(), Some(Open::Object { .. })) {
                                    self.sink.close_object();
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
                        None => Ok(()),
                        Some(c) => Err(self.syntax(c, "after top-level value")),
                    };
                }
            }

            // `stateEndValue` with an empty parse stack is `stateEndTop`.
            if self.stack.is_empty() && matches!(state, State::Separator) {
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

    /// `stateNeg` … `stateE0`, returning the accepted span. Parsing it is the sink's job: an
    /// `interface{}` target wants `strconv.ParseFloat` and a `nil` on failure, while a struct field wants
    /// `ParseInt`/`ParseUint`/`ParseFloat` per its own kind and quotes the span when it fails.
    fn number(&mut self) -> Result<&'a [u8], Error> {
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
        // Copied out as `&'a [u8]` so the span survives the `&mut self` reads above.
        let raw: &'a [u8] = self.data;
        Ok(&raw[start..self.pos])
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

/// The body of `strconv.Quote(string(r))` for one rune — `appendEscapedRune` (`strconv/quote.go:64-115`)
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
/// because [`super::marshal`] relies on it: **a string that came out of the decoder is valid UTF-8**. Raw
/// `\xFF\xFE` in a literal becomes the six bytes `\xEF\xBF\xBD\xEF\xBF\xBD` — one U+FFFD per undecodable
/// byte, which is what `jwt_parse.csv` row `cl-raw-utf8` records and what an earlier draft of this
/// comment claimed the other way.
///
/// Second, the escape table is *wider* than the scanner's: decode.go:1236 accepts `\'` even though
/// `stateInStringEsc` rejects it, so the arm exists and is unreachable rather than deleted.
pub(crate) fn unquote_bytes(s: &[u8]) -> Vec<u8> {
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
