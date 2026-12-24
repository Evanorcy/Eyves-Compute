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
//! Also out, and RS-04b-2b measured why it has to stay out: **a [`Value`] tree cannot carry a struct
//! decode**. `decode.go:102-112` runs `checkValid` over the whole document before storing anything — its
//! own comment says "Avoids filling out half a data structure before discovering a JSON syntax error" —
//! so a syntax error is *not* the reason; measured, `[t` into a `[]bool` of three `true` leaves all three
//! behind and returns `invalid character ' ' in literal true (expecting 'r')`, exactly as [`unmarshal_map`]
//! already documents. The reason is that Go stores **into whatever is already there**, which a tree
//! built from nothing cannot reproduce:
//!
//! * `array()` decodes into `v.Index(i)` of the slice it was handed (`v.Grow(1)` / `v.SetLen(i+1)`,
//!   decode.go:545-560) and truncates at the end. Measured against Go 1.26.11: `[{"A":9}]` into a
//!   `[]S{{1,"keep"},{3,"x"}}` yields `[{"A":9,"B":"keep"}]` — field `B` survived from the element that was
//!   already there, and the second element was dropped by truncation rather than by the document.
//! * `object()` writes each member into the field it finds, so a repeated or partial object merges:
//!   `{}` into `S{1,"keep"}` changes nothing at all.
//! * `indirect()` allocates a nil pointer field and `MakeMap` a nil map field *before* the members are
//!   read, which is observable for `{}` / `null`: measured, `{"Ptr":{}}` gives a non-nil pointer to a zero
//!   struct, `{"M":{}}` a non-nil empty map, and `{"Ptr":null}` back to nil — while `null` into `int`,
//!   `string` or `bool` is **ignored** and the previous value survives.
//! * `d.savedError` keeps only the *first* type error and qualifies it with `errorContext`: `Struct` is the
//!   innermost struct type name while `Field` is the whole JSON-name path from the root, so
//!   `{"Ptr":{"A":"y"}}` on an `Outer` reads `cannot unmarshal string into Go struct field S.Ptr.A of type int`.
//!   A tree cannot rebuild either half: it has no field path, and it never sees the target type.
//!
//! Those four are what the panel's own load path leans on — `internal/config/iam.go:167-171` hands
//! `json.Unmarshal` a field that already holds a value and then ignores the error, so the merge behaviour
//! is the observed behaviour, not a corner case.
//!
//! `godecode` therefore decodes the way Go does: `checkValid` first (the same grammar, `token`), then a
//! second pass that stores into the caller's value, token by token, with the literal span in hand.
//! Buffering the token stream between the two passes is faithful *by construction* rather than a shortcut,
//! because Go itself refuses to store anything unless the first pass is clean. What the tree contributes is
//! the grammar, which RS-04b-2b lifted out of the tree decoder into `token`: one state machine, one
//! `unquote_bytes`, one number grammar, and a `token::Sink` event stream each decoder interprets for its own
//! target. [`Number`] carries the same literal bytes `literalStore` parses ints from and quotes into its
//! error (decode.go:856-1034), which is the one thing a `float64` could not tell RS-04b-2b apart.
//!
//! Still out on purpose: `json.Number`, `MarshalIndent`, `DisallowUnknownFields`, `,string` tags (no
//! field in the `EyvescloudConfig` closure carries one — `domain-types.json` records 790 bare tags and
//! 542 `omitempty`, nothing else), and embedded-field promotion (`f.index` walking, decode.go:711-733),
//! which no closure struct uses: had one, RS-04b-2a's 304 recorded documents could not have matched
//! `json.Marshal` byte for byte.

//! # Layout (RD-18)
//!
//! `gojson.rs` passed 1,200 lines when RS-04b-2b gave scanned numbers their literal text, so it became a
//! directory. Nothing moved except visibility:
//!
//! | file | holds |
//! |---|---|
//! | `mod` (here) | the value model ([`Value`], [`Number`], [`Object`]), the error classes ([`Error`]), and the module documentation |
//! | `token` | the grammar: the scanner state machine, the literal spans, `unquote_bytes`, `quote_char` |
//! | `scan` | the tree over that grammar: [`unmarshal_map`], [`unmarshal_any`], [`parse_for_struct`], `convertNumber` |
//! | [`write`] | [`marshal`], [`append_json_string`], [`json_string`] , `append_json_number` |
//!
//! `token`, `scan` and `write` are internal modules — `token` is `pub(crate)`, the other two private — and
//! every item keeps being reached as `gojson::<item>`, so the three call sites in other crates
//! (`eyves_auth::gojson`, `eyves_configstore`, `eyves_http`) did not change and no dependency edge moved
//! (RA-1, RA-2). `token` is `pub(crate)` rather than `pub` because its only consumer outside this directory
//! is a decoder: [`crate::godecode`] walks the same token stream this crate's `unmarshal_*` walks, and the
//! grammar is not a public surface — it is the reason the two decoders cannot drift apart (RD-20).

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
    /// Any number — Go stores a `float64` and nothing else, *for an `interface{}` target*. A struct
    /// target keeps the scanned bytes too, because `literalStore` parses `int` fields with
    /// `strconv.ParseInt` on the literal and spells that literal into its error. See [`Number`].
    Number(Number),
    /// A string's *bytes*: valid UTF-8, invalid UTF-8, or U+FFFD-coerced, exactly as unquoted.
    Str(Vec<u8>),
    /// An array.
    Array(Vec<Value>),
    /// An object.
    Object(Object),
}

/// A scanned number: the `float64` Go's decoder would hand an `interface{}`, plus the **literal bytes**
/// `decode.go`'s `item` (`d.data[start:d.readIndex()]`, decode.go:393-397) that a struct field is parsed
/// from and quoted in its error from.
///
/// The two are not interchangeable, which is what RS-04b-2b turned up:
///
/// * `{"n":1e2}` into an `int` field is an error — the `ParseInt` arm fails and this Go (1.26.11) has no
///   float fallback, so the value a `float64` would have carried (`100`) is exactly the wrong answer.
/// * `{"n":9223372036854775808}` overflows `int64`; a `float64` cannot tell that from
///   `9223372036854775807` once it has rounded.
/// * the error text is `cannot unmarshal number 1.5 into Go struct field …`, so dropping the spelling
///   drops the message.
///
/// Equality stays on the float, because that is what Go compares for two `interface{}` values holding a
/// `float64`: `1e2` and `100` are the same number, and `NaN` equals nothing, itself included.
#[derive(Clone, Debug)]
pub struct Number {
    /// What `json.Unmarshal` into `any` would have stored.
    pub value: f64,
    /// The literal as it appeared in the document, without leading or trailing space.
    pub text: Box<[u8]>,
}

impl Number {
    /// A number that came out of a document. `text` is `d.data[start:end]` from the scanner.
    pub fn scanned(value: f64, text: &[u8]) -> Self {
        Self { value, text: text.to_vec().into_boxed_slice() }
    }

    /// A number nobody scanned — what `json.Marshal(map[string]any{"x": math.NaN()})` holds, which is how
    /// the corpora build the three values no JSON document can carry. The spelling is the one
    /// `append_json_number` would write, so an error message built from one matches Go's
    /// `strconv.FormatFloat(f, 'g', -1, 64)`.
    pub fn of(value: f64) -> Self {
        let mut text = Vec::new();
        match append_json_number(&mut text, value) {
            Ok(()) => Self { value, text: text.into_boxed_slice() },
            // NaN / ±Inf: `*UnsupportedValueError` prints `FormatFloat(f,'g',-1,64)`, which spells them
            // `NaN`, `+Inf`, `-Inf` — the same words this function refuses on.
            Err(Error::Unsupported(word)) => Self { value, text: word.into_bytes().into_boxed_slice() },
            Err(_) => Self { value, text: Box::new([]) },
        }
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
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
            Value::Number(n) => Some(n.value),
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
mod scan;
pub(crate) mod token;
mod write;

pub use scan::{kind_name, parse_for_struct, unmarshal_any, unmarshal_map};
pub use write::{append_json_string, json_string, marshal};
pub(crate) use write::append_json_number;
