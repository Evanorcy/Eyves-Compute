// SPDX-License-Identifier: Apache-2.0
//
// The tree-building half of the `encoding/json` port: what `json.Unmarshal` stores when the target is
// an `interface{}` or a `map[string]interface{}`. The grammar it drives lives in `token.rs` and is shared
// with the struct decoder. Ported from Go 1.26.11 `encoding/json` `decode.go:173-838, 1035-1310`. See NOTICE.

//! Everything here is the **tree**: [`super::unmarshal_map`], [`super::unmarshal_any`] and
//! [`super::parse_for_struct`] are the three entry points, and [`TreeSink`] below is the only thing that
//! turns `token` events into a [`super::Value`]. The grammar is not here — it is in `token`, shared with
//! the struct path, because one standard may not have two state machines (RD-20). The writer lives in
//! [`super::write`]; reader and writer never call each other, which is why splitting them costs nothing.
//!
//! What this file owns is the part of Go that depends on the *target being an `interface{}`*:
//!
//! * `convertNumber` — `strconv.ParseFloat` for an `any`, so `1e400` is a recorded type error and the
//!   slot is left `nil`, while a struct field would see the same token as a plain number to parse later;
//! * `SetMapIndex` — last duplicate key wins for a map, but `parse_for_struct` keeps every occurrence in
//!   document order, which is what lets `eyves_auth::sts` merge two values for one key the way Go's
//!   `object()` does;
//! * `d.savedError` — the first type error, recorded while decoding continues.
//!
//! None of that belongs in the grammar, and the struct decoder in `crate::godecode` reads the same
//! events and makes the opposite choices: a number too big for `int64` is an error there rather than a
//! `nil`, `null` zeroes a pointer field but is *ignored* for a scalar, and a repeated key merges into the
//! field the document names instead of overwriting an entry.

use super::{Error, Number, Object, Value};
use super::token::{walk, Lit, Sink};

/// `json.Unmarshal(data, &existingMap)`, which is what `MapClaims.UnmarshalJSON` does — it hands in
/// the receiver, so entries a previous call put there survive.
///
/// On [`Error::Syntax`] `dst` is left exactly as found. On [`Error::Type`] it holds the partial
/// decode. A top-level `null` *succeeds* and adds nothing, which is how `MapClaims` ends up empty
/// with no error for `null`, and why such a token then fails as "every required claim is missing"
/// rather than as "malformed".
pub fn unmarshal_map(data: &[u8], dst: &mut Object) -> Result<(), Error> {
    let mut sink = TreeSink::new(false);
    let parsed = walk(data, &mut sink);
    let saved = sink.saved.take();
    let mut value = sink.finish();
    // The grammar rejected the document, so Go stored nothing and the map keeps what it had. This check
    // has to come *before* anything is inserted, which is the difference between the two error classes.
    parsed?;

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
    let mut sink = TreeSink::new(true);
    match walk(data, &mut sink) {
        Ok(()) => Ok(sink.finish()),
        Err(error) => Err(match error {
            // `walk` only ever returns syntax errors; the other two arms keep the mapping total instead
            // of resting a `unreachable!()` on a reading of this file.
            Error::Syntax(message) | Error::Type(message) | Error::Unsupported(message) => message,
        }),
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
    let mut sink = TreeSink::new(false);
    match walk(data, &mut sink) {
        Err(error) => (Value::Null, Some(error)),
        Ok(()) => (sink.finish(), sink.saved.take().map(Error::Type)),
    }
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

/// Builds the [`Value`] tree [`token::walk`] describes — Go's `decodeState` for an `interface{}` target,
/// which is the one case where Go really does allocate a value tree (`objectInterface`, `arrayInterface`,
/// `literalInterface`).
///
/// Iterative on purpose, like the grammar: `super::MAX_NESTING_DEPTH` admits a document 10000 containers
/// deep, the Go runtime grows the goroutine stack to match, and a 2 MiB tokio worker thread does not. The
/// stack here mirrors the grammar's own container stack one-for-one, which is why the sink never needs to
/// be told where it is — [`Sink::literal`] at an empty stack is the top-level value.
struct TreeSink {
    stack: Vec<Pending>,
    root: Option<Value>,
    /// Go's `d.savedError`: the first type error, recorded while decoding continues.
    saved: Option<String>,
    /// `true` when the caller decodes into a struct rather than an `interface{}`/map, which changes
    /// two things here: duplicate object keys are all kept in document order, and an out-of-range
    /// number stays a number rather than collapsing to the `nil` a failed `convertNumber` leaves
    /// behind. Both only matter to `eyves_auth::sts`. See [`parse_for_struct`].
    keep_all: bool,
}

enum Pending {
    Array(Vec<Value>),
    Object(Object, Vec<u8>),
}

impl TreeSink {
    fn new(keep_all: bool) -> Self {
        Self { stack: Vec::new(), root: None, saved: None, keep_all }
    }

    /// The document's value. A grammar error can leave this `None` (`""`, `[`), which callers model as
    /// the `null` Go's `interface{}` variable still holds.
    fn finish(&mut self) -> Value {
        self.root.take().unwrap_or(Value::Null)
    }

    /// Stores a completed value in the innermost open container, or as the top-level value.
    fn deliver(&mut self, value: Value) {
        match self.stack.last_mut() {
            Some(Pending::Array(items)) => items.push(value),
            // A struct target is fed every occurrence (`object()` has no notion of "the key is
            // already there"); a map target only ever keeps the last one.
            Some(Pending::Object(members, key)) if self.keep_all => {
                members.push(std::mem::take(key), value);
            }
            Some(Pending::Object(members, key)) => members.insert(std::mem::take(key), value),
            // Only reachable with an empty stack, i.e. the top-level value; a second one is caught by
            // the grammar before `deliver` is ever called again.
            None => self.root = Some(value),
        }
    }
}

impl<'a> Sink<'a> for &mut TreeSink {
    fn open_object(&mut self) {
        self.stack.push(Pending::Object(Object::new(), Vec::new()));
    }

    fn open_array(&mut self) {
        self.stack.push(Pending::Array(Vec::new()));
    }

    /// The key belongs to the frame that is still open.
    fn key(&mut self, name: Vec<u8>) {
        if let Some(Pending::Object(_, pending)) = self.stack.last_mut() {
            *pending = name;
        }
    }

    fn literal(&mut self, lit: Lit<'a>) {
        match lit {
            Lit::Str(text) => self.deliver(Value::Str(text)),
            Lit::Bool(value) => self.deliver(Value::Bool(value)),
            Lit::Null => self.deliver(Value::Null),
            Lit::Num(text) => self.number(text),
        }
    }

    fn close_object(&mut self) {
        if let Some(Pending::Object(members, _)) = self.stack.pop() {
            self.deliver(Value::Object(members));
        }
    }

    fn close_array(&mut self) {
        if let Some(Pending::Array(items)) = self.stack.pop() {
            self.deliver(Value::Array(items));
        }
    }
}

impl TreeSink {
    /// `interface{}` typing of one number token: `d.literalStore` for an empty interface calls
    /// `convertNumber`, which is `strconv.ParseFloat` unless `UseNumber` was set (it never is here).
    fn number(&mut self, text: &[u8]) {
        let spelled = String::from_utf8_lossy(text);
        match parse_number(&spelled) {
            Ok(f) => self.deliver(Value::Number(Number::scanned(f, text))),
            // A struct field never sees `convertNumber`, so the overflow is not an error *here* — the
            // caller's decoder is the one that reports it, as a type error against its own field.
            // `+Inf` only has to keep the kind right: `sts::Decoder` reads numbers through
            // `kind_name` and nothing else, while a struct decoder reads `text` and never `value`.
            Err(_) if self.keep_all => self.deliver(Value::Number(Number::scanned(f64::INFINITY, text))),
            Err(message) => {
                // `d.saveError(err)` and no `v.Set`: the interface{} stays nil, decoding resumes.
                self.saved.get_or_insert(message);
                self.deliver(Value::Null);
            }
        }
    }
}
