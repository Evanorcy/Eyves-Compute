// SPDX-License-Identifier: Apache-2.0
//
// Behaviour ported from Go 1.26.11 `encoding/json` — `scanner.go:120-470` (the state machine
// `checkValid` runs) and `decode.go:604-1310` (`object`, `literalStore`, `unquoteBytes`) —
// restricted to what `json.Unmarshal(data, &map[string]any)` does. Apache-2.0. See NOTICE.

//! The slice of `encoding/json` the panel decodes with, Go's quirks intact.
//!
//! RS-05b-0 (RD-26) moved this module from `eyves-auth` to `eyves-core`, the same route
//! [`crate::gourl`], [`crate::gonetip`] and [`crate::gostrings`] took: it is a standard-library port,
//! not an authentication rule,
//! and `eyves-configstore` — which may depend on nothing but `eyves-core` — needs the very same
//! value model to reproduce `json.Marshal(map[string]any)` at the `app_meta` write boundary.
//! `eyves_auth::gojson` still resolves, as the re-export it became.
//!
//! `golang-jwt` decodes both the header and the claims segment with
//! `json.Unmarshal(segment, &map[string]interface{}{})`, so this module is what stands between a
//! Rust port and a decoder that agrees with Go on *every* document a client can send. Reaching for
//! `serde_json` here would be a silent rewrite of the trust boundary: the two disagree about inputs
//! that Go still *accepts*, and an accepted claims segment is a session.
//!
//! The divergences that matter, each reproduced here and pinned by `jwt_parse.csv`:
//!
//! - **A Go string is a byte slice.** [`Value::Str`] holds `Vec<u8>`, not `String`, because
//!   `unquoteBytes` returns the literal's bytes verbatim on its fast path — so raw invalid UTF-8
//!   inside a claims segment survives decoding rather than rejecting the token.
//! - **Escaped surrogates become U+FFFD.** `\ud800` cannot be encoded in UTF-8, and Go replaces it
//!   instead of failing. RFC 8259 says "shall be rejected"; Go does not, and the panel is what is
//!   being ported.
//! - **`\'` is not an escape.** `stateInStringEsc` lists `b f n r t \ / " u` only, so a token
//!   containing `\'` is malformed — even though `unquoteBytes` would have produced a `'`. The scanner
//!   is the gate; the unquote table stays wider than it *because that is how upstream is written*,
//!   not because the extra arm is reachable from a JWT.
//! - **Two error classes, not one.** A syntax error is found before anything is decoded, so the
//!   target map keeps what it already had. A *type* error (`d.savedError`) is recorded and decoding
//!   **continues**: `{"exp":1e400}` yields a map holding `exp: nil` *and* an error. [`Error::Syntax`]
//!   and [`Error::Type`] carry that difference, and `dst` is mutated accordingly — collapsing them
//!   would change the claims handed to the policy layer.
//! - **Numbers are always `float64`.** The panel never passes `WithJSONNumber`, so `convertNumber`
//!   is `strconv.ParseFloat`: overflow (`1e400`) is `ErrRange` → type error → `nil`, while underflow
//!   (`1e-400`) is `0.0` with *no* error. Rust reports `Ok(inf)` for the former, so the finiteness
//!   check in `parse_number` is load-bearing: `+Inf` as an `exp` would be a permanent session.
//! - **Depth is capped at 10000 open containers** ([`MAX_NESTING_DEPTH`], `scanner.go:145`), counted
//!   on open, so 10001 levels is a syntax error. The decoder is iterative with an explicit stack
//!   precisely so that a *legal* 10000-deep document cannot overflow the Rust stack the way the
//!   recursive descent Go can afford to be.
//!
//! Two of the items this header used to list as "not ported" are ported now: marshalling and HTML
//! escaping. RS-05b-2 moved them in because `eyves-configstore` has to reproduce
//! `json.Marshal(map[string]any)` byte-for-byte at the `app_meta` write boundary, and by then
//! `eyves-auth` and `eyves-http` had each grown their own string writer — one question may not have
//! two answers (RD-20), so [`append_json_string`] is the copy both of them call.
//!
//! Still out, on purpose: struct tags and reflection (the panel's shapes are modelled as a [`Value`]
//! tree), `json.Number`, `MarshalIndent`, `DisallowUnknownFields`, and the `errorContext` field paths
//! inside error *messages* — [`parse_for_struct`] hands the storing step to its caller precisely
//! because those paths (`trustPolicy.Statement.Effect` rather than
//! `Go value of type map[string]interface {}`) are what the caller must reproduce.
//! For the map path no message text is part of any contract, since `auth.go:311` discards the error;
//! for the struct path `sts.go` wraps it into a 400 body, so `sts_trust.csv` compares it.

use crate::gostrings::{REPLACEMENT, decode_rune};
use std::fmt;

/// `scanner.go:145` `maxNestingDepth`, counted when a container is *opened*: exactly 10000 nested
/// containers are still legal.
pub const MAX_NESTING_DEPTH: usize = 10000;

/// A decoded JSON value, typed the way `encoding/json` types one for an `interface{}` target.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// `null`. Also the value Go leaves behind when a number fails to convert.
    Null,
    /// `true` / `false`.
    Bool(bool),
    /// Any number — Go stores a `float64` and nothing else.
    Number(f64),
    /// A string's *bytes*: valid UTF-8, invalid UTF-8, or U+FFFD-coerced, exactly as unquoted.
    Str(Vec<u8>),
    /// An array.
    Array(Vec<Value>),
    /// An object.
    Object(Object),
}

impl Value {
    /// The bytes of a string value; `None` for every other type, matching `v.(string)`.
    pub fn as_str(&self) -> Option<&[u8]> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    /// The number; `None` for every other type, matching `v.(float64)`.
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }
}

/// A JSON object decoded into `map[string]interface{}`: last duplicate key wins, as Go's
/// `SetMapIndex` does. Insertion order is kept because Go's map has none and nothing downstream may
/// depend on one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Object(Vec<(Vec<u8>, Value)>);

impl Object {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, (Vec<u8>, Value)> {
        self.0.iter()
    }

    /// Mutable iteration, for the callers that rewrite values where they stand.
    ///
    /// [`Object::insert`] cannot serve them: a stored JSON document whose secret fields must be
    /// re-encrypted is the *same* tree with a few leaves replaced, and re-inserting a key would let a
    /// caller's own field-name spelling decide whether an entry moves to the end of the order — a
    /// difference [`marshal`] hides but `parse_for_struct` callers do not.
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, (Vec<u8>, Value)> {
        self.0.iter_mut()
    }

    /// Lookup by raw key bytes. Linear on purpose: claim objects hold a handful of keys, and a
    /// `Vec` is what lets a key keep its exact bytes (`"é"` written as `\u00e9` and as a raw UTF-8
    /// `é` are the same key; a `String` key would have to normalise something it must not).
    pub fn get(&self, key: &[u8]) -> Option<&Value> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn insert(&mut self, key: Vec<u8>, value: Value) {
        match self.0.iter_mut().find(|(k, _)| *k == key) {
            Some(slot) => slot.1 = value,
            None => self.0.push((key, value)),
        }
    }

    /// Appends without looking for an existing key, so a document that repeats a key keeps both
    /// entries in document order. Only [`parse_for_struct`] builds one this way: a struct decoder
    /// visits every occurrence, while a map can only ever hold the last.
    fn push(&mut self, key: Vec<u8>, value: Value) {
        self.0.push((key, value));
    }
}

/// A `Value` can be 10000 levels deep and still be *legal*: that is `maxNestingDepth`, and the corpus
/// pins it (`cl-nesting-exp-10000`, `cl-nesting-obj-10000` both decode). Rust's derived destructor
/// would then recurse one frame per level on the way out, and a tokio worker thread has a 2 MiB stack
/// — so a single unauthenticated `Authorization: Bearer` header, decoded *before* the signature is
/// even checked, could abort the whole panel. Go cannot be killed that way because its runtime grows
/// the goroutine stack.
///
/// Draining children into a heap worklist first means the drop glue Rust runs afterwards always sees
/// an empty container, so the recursion depth is one. Leaves pay nothing: the worklist is only
/// allocated once a container with children is actually being dropped.
impl Drop for Value {
    fn drop(&mut self) {
        let mut pending: Vec<Value> = Vec::new();
        drain_children(self, &mut pending);
        if pending.is_empty() {
            return;
        }
        while let Some(mut value) = pending.pop() {
            drain_children(&mut value, &mut pending);
        }
    }
}

/// Moves this value's children onto `out`, leaving an empty container behind.
fn drain_children(value: &mut Value, out: &mut Vec<Value>) {
    match value {
        Value::Array(items) => out.extend(items.drain(..)),
        Value::Object(object) => {
            out.extend(std::mem::take(&mut object.0).into_iter().map(|(_, child)| child));
        }
        _ => {}
    }
}

/// Why a document was not accepted, or why it could not be written. The first two variants differ in
/// *side effects*, which is the point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The scanner rejected the input. Nothing was decoded; the target map is untouched.
    Syntax(String),
    /// Well-formed but unfit for the target (`UnmarshalTypeError`). Go records the first such error
    /// and keeps decoding, so entries before *and after* the failure are stored.
    Type(String),
    /// `json.Marshal` refusing a value no JSON document can hold: a NaN or an infinity
    /// (`*UnsupportedValueError`). Reachable only through [`marshal`], never through a decoded tree —
    /// [`unmarshal_any`] turns `1e400` into [`Error::Type`] holding `null`.
    Unsupported(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Go's `*SyntaxError.Error()` returns its message verbatim — the `json: ` prefix belongs
            // to `*UnmarshalTypeError`, which spells it out inside its own Error method. sts.go wraps
            // either kind into a 400 body (`parse trust policy failed: %w`), so the difference is
            // observable on the wire.
            Error::Syntax(m) => f.write_str(m),
            // `*UnsupportedValueError` is the other Go error type that prints its own prefix
            // (encode.go:258), and the text after it is `strconv.FormatFloat(f, 'g', -1, 64)`.
            Error::Unsupported(m) => write!(f, "json: unsupported value: {m}"),
            Error::Type(m) => write!(f, "json: {m}"),
        }
    }
}

impl std::error::Error for Error {}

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
        match parse_number(&text) {
            Ok(f) => Ok(Value::Number(f)),
            // A struct field never sees `convertNumber`, so the overflow is not an error *here* — the
            // caller's decoder is the one that reports it, as a type error against its own field.
            // `+Inf` only has to keep the kind right: `sts::Decoder` reads numbers through
            // `kind_name` and nothing else.
            Err(_) if self.struct_target => Ok(Value::Number(f64::INFINITY)),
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
/// and the object's insertion order — which [`Object`] otherwise keeps — is *not* part of the output.
/// Sorting happens on the unescaped key, which a port that sorted the encoded text would get wrong for
/// any key holding a character below `\u0022` (`json_marshal.csv`'s `{"\u0001":1,"!":2}`).
///
/// Like the decoder, this walks containers with an explicit stack rather than recursion. The input is
/// typically a document that *just passed* the 10000-level nesting limit ([`MAX_NESTING_DEPTH`]), and a
/// recursive writer would abort the process on exactly the input the parser was hardened to survive.
///
/// The only error is [`Error::Unsupported`], which no decoded tree can trigger — see
/// [`unmarshal_any`] — but a caller-built `Value` can, and Go returns `*UnsupportedValueError` there.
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
                Value::Number(n) => append_json_number(&mut out, *n)?,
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
