// SPDX-License-Identifier: Apache-2.0
//
// Ported from Go 1.26.11 `encoding/json` — `decode.go:173-1046` (`decodeState.unmarshal`, `value`,
// `indirect`, `array`, `object`, `literalStore`, `saveError`, `addErrorContext`) and `fold.go:16-39`
// (`foldName`), restricted to the one target shape the panel decodes into: a struct reachable from
// `config.EyvescloudConfig`. Apache-2.0. See NOTICE.

//! `encoding/json`'s **struct** decode path: `json.Unmarshal(data, &EyvescloudConfig{…})`, the read half of
//! [`crate::goenc`].
//!
//! The tree decoder in [`crate::gojson`] cannot answer this question — a [`crate::gojson::Value`] is built
//! from nothing, while Go stores *into whatever the caller's field already holds*, and the panel's own load
//! path depends on the difference (`internal/config/iam.go:167-171` hands `json.Unmarshal` a field that is
//! already populated and then ignores the error). `crate::gojson`'s module documentation records the four
//! measured reasons; this module is what they add up to.
//!
//! So Go's two passes are reproduced as two passes: [`Decode::new`] runs the grammar over the whole document
//! and refuses before storing anything, and the setters below walk the token stream Go would have
//! validated, storing as they go. Buffering the tokens between the passes is faithful *by construction*
//! rather than a shortcut, because the first pass is `checkValid` and a clean first pass means the second
//! one cannot fail. One grammar, one `unquote_bytes`, one number span — [`crate::gojson`] explains why the
//! grammar lives where it does (RD-20).
//!
//! # What this file owns that a naive port gets wrong
//!
//! Every item below is a measured behaviour, not a remembered one (`/tmp/probe/run36i.out`, and
//! `crates/eyves-core/tests/cfg_model_read.csv` at 76-struct scale):
//!
//! * **A type error does not stop the decode.** `d.savedError` keeps the *first* one only and decoding
//!   continues, so a later field is still stored: `{"name":1,"deep":{"ss":[3]}}` reports the `name` error
//!   and still allocates `deep` with `ss: [""]`.
//! * **The message is qualified by where it happened.** `Struct` is the *innermost* Go struct type's
//!   `.Name()` while `Field` is the **whole JSON-name path from the root**, so `Outer{"child":Leaf{…}}` with
//!   a bad `ptrb` reads `json: cannot unmarshal number into Go struct field Leaf.child.ptrb of type bool`.
//!   A folded document key contributes the *tag* name, not its spelling: `{"NAME":1}` says `Outer.name`.
//! * **Which errors carry the literal text.** A string, bool or array/object against an incompatible target
//!   is spelled without its value (`Value: "string"`), while a number that failed to *parse* carries it
//!   verbatim: `cannot unmarshal number 1e2 into Go struct field Leaf.i of type int`, and `1E+2` stays
//!   `1E+2`. `int` from `1.0` is an error — there is no float fallback.
//! * **`null` is not one rule.** It zeroes a pointer, a map and a slice, and is *silently ignored* for a
//!   string, an int, a bool, a float64 and a nested struct — with no error in either direction.
//! * **A pointer allocates before it looks at the value.** `{"ptri":1}` yields a **non-nil** pointer to a
//!   zero `Inner` *and* an error, and the error names the **pointee** (`of type main.Inner`), never
//!   `*main.Inner`; only `null` can put it back, and it does so without allocating.
//! * **Slices merge, maps do not.** `{"ss":["a","b","c"],"ss":["z"]}` is `["z"]` (element 0 overwritten, the
//!   rest truncated away), and `{"is":[{a:1,b:"x"},{…}], "is":[{a:9}]}` is `[{a:9,b:"x"}]` — `b` survived from
//!   the element that was already there. A map instead re-decodes **each key from a fresh zero value**:
//!   `{"old":{"a":5,b:"s"}}` then `{"old":{"a":6}}` is `{"old":{"a":6,"b":""}}`, `b` gone, while entries the
//!   document never mentions stay.
//! * **An entry is inserted even when its value failed.** `{"ms":{"k":1}}` gives `{"k":""}` plus an error,
//!   because `SetMapIndex` runs after the value step whatever that step recorded.
//! * **Matching is exact first, then case-folded**, over the *field* list — and an unmatched key is skipped
//!   entirely rather than rejected.
//!
//! # Known divergence, measured
//!
//! Go grows a slice with `v.Grow(1)` / `v.SetLen(i + 1)` (`decode.go:545-560`), which extends the slice
//! **without zeroing** the newly exposed tail. A target whose spare capacity still holds something therefore
//! hands the decoder a value it never wrote: measured, `["a","b","c"]` decoded, truncated to one element,
//! then decoded as `[1,2]` yields `["a","b"]` — the second element is the leftover `"b"`, because both
//! elements errored and nothing was stored into them. `Vec::truncate` drops, so this port appends a fresh
//! zero instead and would answer `["a",""]`. Nothing in the panel's own path can reach it: the seeds come
//! from composite literals and `Default`, whose slices have `cap == len`, so a slot beyond the length is only
//! ever reached through capacity that was *already* written in the same `Unmarshal` — and no stored document
//! repeats a key with a longer array after a shorter one. Recorded in NOTICE; `cfg_model_read.csv` has no
//! row for it, deliberately.
//!
//! Also out, exactly as upstream's closure needs it and no further: `json.Number`, `DisallowUnknownFields`,
//! `,string` tags, `Unmarshaler` / `encoding.TextUnmarshaler` (no closure type implements either), embedded
//! field promotion, and fixed Go arrays. [`crate::gojson`] explains the same exclusions for the write side.

use std::collections::BTreeMap;

use crate::{gostr, gostrings};

/// How `decodeState.object` finds the field a document member belongs to: `fields.byExactName[key]` and
/// only then `fields.byFoldedName[foldName(key)]`, both over the field list in declaration order.
///
/// `foldName` is defined so that `foldName(x) == foldName(y)` is identical to `bytes.EqualFold(x, y)`
/// (fold.go:13-15), which is the equivalence [`gostrings::equal_fold`] implements; the ASCII-only
/// precondition of that function is met because every `KEYS` entry comes from a struct tag and RS-04b-2a
/// recorded that all 943 of them are ASCII.
fn lookup<'t>(keys: &'t [&'static str], name: &[u8]) -> Option<usize> {
    keys.iter()
        .position(|k| k.as_bytes() == name)
        .or_else(|| keys.iter().position(|k| gostrings::equal_fold(name, k.as_bytes())))
}

/// What `literalStore` switches on — `item[0]` — plus the two container arms that belong to
/// `array`/`object` instead, since Go picks between those three functions on the *opcode*, before it ever
/// looks at a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Head {
    Str,
    Num,
    Bool,
    Null,
    Array,
    Object,
    /// Nothing a decoder can store into: the stream is exhausted, or the cursor is on a token that only
    /// appears where a container is being read. `crate::gojson::token::walk` accepts exactly one top-level
    /// value followed by end of input, so a setter can only get here through a bug in this module's own
    /// cursor bookkeeping. Every setter treats it as `null` does — store nothing, record nothing — because a
    /// decoder that panics on its own bookkeeping turns one stored document into a panel that cannot start,
    /// and because a no-op is the one behaviour every *other* arm would have to argue for.
    End,
}

/// One buffered token. The stream is what the second pass reads, so the shapes the grammar already
/// distinguished are the only ones kept.
enum Tok<'a> {
    OpenObject,
    OpenArray,
    /// An object key, Go's `unquoteBytes` result. Kept as bytes because that is what `byExactName` is
    /// indexed by: a key the document spells as `é` and one it spells as `\u00e9` are the same bytes here.
    Key(Vec<u8>),
    Str(Vec<u8>),
    /// The literal's **own bytes**, which is what `int`, `uint` and `float64` are parsed from and what
    /// `cannot unmarshal number 1e2 …` spells. A `f64` would lose both.
    Num(&'a [u8]),
    Bool(bool),
    Null,
    CloseObject,
    CloseArray,
    /// What a consumed owned token is replaced with, so a string never has to be copied twice: once out of
    /// the document and once into the field.
    Used,
}

/// Collects the token stream the second pass replays. Deliberately *not* the tree: nothing here decides what
/// a value means, only what the document said.
impl<'a> crate::gojson::token::Sink<'a> for &mut Vec<Tok<'a>> {
    fn open_object(&mut self) {
        self.push(Tok::OpenObject);
    }

    fn open_array(&mut self) {
        self.push(Tok::OpenArray);
    }

    fn key(&mut self, name: Vec<u8>) {
        self.push(Tok::Key(name));
    }

    fn literal(&mut self, lit: crate::gojson::token::Lit<'a>) {
        self.push(match lit {
            crate::gojson::token::Lit::Str(text) => Tok::Str(text),
            crate::gojson::token::Lit::Num(text) => Tok::Num(text),
            crate::gojson::token::Lit::Bool(value) => Tok::Bool(value),
            crate::gojson::token::Lit::Null => Tok::Null,
        });
    }

    fn close_object(&mut self) {
        self.push(Tok::CloseObject);
    }

    fn close_array(&mut self) {
        self.push(Tok::CloseArray);
    }
}

/// One generated struct, from the *reader's* side.
///
/// `cfg_model`'s structs are generated, and so is each `impl` of this trait: 76 types x ~12 fields cannot be
/// hand-checked, and the three things that have to be right per field — the JSON name, the Go type text, and
/// which store arm applies — are already machine-readable in the inventory (RD-30). Only [`Read::read_field`]
/// is per-struct; the matching, the error context and every store rule stay in this one file (RD-20).
pub trait Read: Default {
    /// `reflect.Type.Name()`: the *bare* Go type name, which is what `addErrorContext` writes into
    /// `UnmarshalTypeError.Struct`. Renaming `secgroup.Group` to [`crate::cfg_model::SecGroup`] must not
    /// change it — the message is a user-visible string (RD-22② allows a rename, not a re-spelling).
    const NAME: &'static str;

    /// `reflect.Type.String()`: the package-qualified name, which is what `UnmarshalTypeError.Type` prints
    /// and what the root-level message form uses.
    const TYPE: &'static str;

    /// The JSON name of every writable field, in declaration order — `typeFields`' list, which is
    /// `fields.list` sorted by index. A field tagged `json:"-"` is absent, exactly as Go drops it before
    /// building `byExactName`, so such a field can never be matched.
    const KEYS: &'static [&'static str];

    /// Stores the value at the cursor into the `i`th **writable** field, i.e. `KEYS[i]`.
    ///
    /// The arm is chosen by the field's Go type, and the type texts passed to each setter are what an error
    /// message will print: after `indirect`, a pointer field reports its pointee and a slice element reports
    /// its element type.
    fn read_field(&mut self, d: &mut Decode<'_>, i: usize);
}

/// The second pass: Go's `decodeState` for a struct target.
///
/// One `Decode` is one `Unmarshal` call, and its state is deliberately small — Go has no more than this
/// once `checkValid` has passed: the tokens, the cursor, and the three fields that produce the message.
pub struct Decode<'a> {
    toks: Vec<Tok<'a>>,
    at: usize,
    /// `d.savedError`. Only the first is kept, and it is stored already qualified because
    /// `addErrorContext` runs at save time, not at report time.
    saved: Option<String>,
    /// `d.errorContext.Struct`, as the `.Name()` `addErrorContext` will use.
    ctx_struct: Option<&'static str>,
    /// `d.errorContext.FieldStack`: the JSON names from the root down to the value being stored.
    path: Vec<&'static str>,
}

impl<'a> Decode<'a> {
    /// Pass one. A `Syntax` error here means Go stored *nothing*, which is why the caller gets a `Result`
    /// rather than a decoder to run.
    pub fn new(data: &'a [u8]) -> Result<Self, crate::gojson::Error> {
        let mut toks = Vec::new();
        crate::gojson::token::walk(data, &mut toks)?;
        Ok(Self { toks, at: 0, saved: None, ctx_struct: None, path: Vec::new() })
    }

    /// `json.Unmarshal(data, &v)` for a struct `v`.
    ///
    /// `Err(Syntax)` left `out` untouched. `Err(Type)` does **not**: Go decoded the rest of the document
    /// around the bad value, so `out` holds a partial merge and the caller has to decide — which is the
    /// choice `internal/config/iam.go:167-171` makes by ignoring the error, and the reason this returns the
    /// error rather than swallowing it here.
    pub fn unmarshal<T: Read>(data: &[u8], out: &mut T) -> Result<(), crate::gojson::Error> {
        let mut d = Decode::new(data)?;
        d.struct_(out);
        d.take_error().map_or(Ok(()), Err)
    }

    /// The first type error, as Go's `*UnmarshalTypeError` text. Taking it does not stop the decode, which
    /// is the point of `saveError`.
    pub fn take_error(&mut self) -> Option<crate::gojson::Error> {
        self.saved.take().map(crate::gojson::Error::Type)
    }

    // ------------------------------------------------------------------ cursor

    fn head(&self) -> Head {
        match self.toks.get(self.at) {
            Some(Tok::Str(_)) => Head::Str,
            Some(Tok::Num(_)) => Head::Num,
            Some(Tok::Bool(_)) => Head::Bool,
            Some(Tok::Null) => Head::Null,
            Some(Tok::OpenArray) => Head::Array,
            Some(Tok::OpenObject) => Head::Object,
            _ => Head::End,
        }
    }

    fn advance(&mut self) {
        self.at += 1;
    }

    fn take_str(&mut self) -> Vec<u8> {
        if !matches!(self.toks.get(self.at), Some(Tok::Str(_))) {
            return Vec::new();
        }
        let out = std::mem::replace(&mut self.toks[self.at], Tok::Used);
        self.advance();
        match out {
            Tok::Str(bytes) => bytes,
            // `head` said this was a string, and the branch above took the token only after agreeing with
            // it, so this cannot be reached; an empty string keeps the answer harmless if it ever were.
            _ => Vec::new(),
        }
    }

    fn take_num(&mut self) -> &'a [u8] {
        let text = match self.toks.get(self.at) {
            Some(Tok::Num(text)) => *text,
            _ => b"",
        };
        self.advance();
        text
    }

    fn take_bool(&mut self) -> bool {
        let value = matches!(self.toks.get(self.at), Some(Tok::Bool(true)));
        self.advance();
        value
    }

    /// Go's `d.skip()`: read past one whole value, counting containers so a nested document cannot leak out
    /// of the slot being skipped. Iterative on purpose — the skipped value may be 10,000 containers deep
    /// ([`crate::gojson::MAX_NESTING_DEPTH`]), which the grammar accepted and a recursive skip would not.
    ///
    /// Public because a generated [`Read::read_field`] ends with `_ => d.skip_value()`: the index comes from
    /// [`Read::KEYS`], so the arm is unreachable, but a `match` over `usize` needs one and dropping the
    /// member's value is what every other unreachable-but-reached case would do.
    pub fn skip_value(&mut self) {
        let mut depth = 0usize;
        loop {
            match self.toks.get(self.at) {
                Some(Tok::OpenObject) | Some(Tok::OpenArray) => depth += 1,
                Some(Tok::CloseObject) | Some(Tok::CloseArray) => depth -= 1,
                None => return,
                _ => {}
            }
            self.at += 1;
            if depth == 0 {
                return;
            }
        }
    }

    // ------------------------------------------------------------------ errors

    /// `d.saveError(&UnmarshalTypeError{Value: …, Type: …})` and `d.addErrorContext(err)` together.
    ///
    /// The two message forms are Go's: with context, `cannot unmarshal <value> into Go struct field
    /// <Struct>.<Field> of type <Type>`; without it — which is only the root, since the two halves of the
    /// context are set and cleared together — `into Go value of type <Type>`. The `json: ` prefix belongs to
    /// [`crate::gojson::Error`]'s `Display`, as it belongs to Go's `Error()` method, and `Offset` is
    /// deliberately absent because Go's `Error()` never prints it.
    fn save_error(&mut self, value: &str, ty: &'static str) {
        if self.saved.is_some() {
            return;
        }
        let message = match self.ctx_struct {
            Some(name) => format!(
                "cannot unmarshal {value} into Go struct field {name}.{} of type {ty}",
                self.path.join(".")
            ),
            None => format!("cannot unmarshal {value} into Go value of type {ty}"),
        };
        self.saved = Some(message);
    }

    /// The container arm of Go's `array`/`object` for a target that is neither: record which container it
    /// was, against the target's own type, and read the value away.
    fn reject(&mut self, ty: &'static str) {
        let value = if self.head() == Head::Object { "object" } else { "array" };
        self.save_error(value, ty);
        self.skip_value();
    }

    // ------------------------------------------------------------------ scalars

    /// A `string`-kinded field: `string` itself and the three `secgroup` named strings, which `reflect`
    /// reports by their own names (`secgroup.Action`) because `Type.String()` prints the named type.
    pub fn string(&mut self, out: &mut String, ty: &'static str) {
        match self.head() {
            Head::Str => *out = go_string(&self.take_str()),
            Head::Num => {
                self.advance();
                self.save_error("number", ty);
            }
            Head::Bool => {
                self.advance();
                self.save_error("bool", ty);
            }
            Head::Null => self.advance(),
            Head::Array | Head::Object => self.reject(ty),
            Head::End => {}
        }
    }

    /// An `int`/`int64` field. `strconv.ParseInt(s, 10, 64)` on the literal, and *nothing* else: `1e2`,
    /// `1.0` and `1.5` are all errors carrying their own spelling, and so is `9223372036854775808`.
    pub fn int(&mut self, out: &mut i64, ty: &'static str) {
        match self.head() {
            Head::Num => {
                let text = String::from_utf8_lossy(self.take_num());
                let (value, error) = gostr::parse_int(&text);
                match error {
                    // Go checks `v.OverflowInt(n)` next; on a 64-bit target `ParseInt` already covers it,
                    // so one test answers both and the spelled literal is what differs from a bare "number".
                    Some(_) => self.save_error(&format!("number {text}"), ty),
                    None => *out = value,
                }
            }
            Head::Str => {
                self.advance();
                self.save_error("string", ty);
            }
            Head::Bool => {
                self.advance();
                self.save_error("bool", ty);
            }
            Head::Null => self.advance(),
            Head::Array | Head::Object => self.reject(ty),
            Head::End => {}
        }
    }

    /// A `uint64` field. `strconv.ParseUint(s, 10, 64)` rejects a sign outright, so `-1` **and** `-0` are
    /// errors that spell the literal, while `0` stores.
    pub fn uint(&mut self, out: &mut u64, ty: &'static str) {
        match self.head() {
            Head::Num => {
                let text = String::from_utf8_lossy(self.take_num());
                let (value, error) = gostr::parse_uint(&text);
                match error {
                    Some(_) => self.save_error(&format!("number {text}"), ty),
                    None => *out = value,
                }
            }
            Head::Str => {
                self.advance();
                self.save_error("string", ty);
            }
            Head::Bool => {
                self.advance();
                self.save_error("bool", ty);
            }
            Head::Null => self.advance(),
            Head::Array | Head::Object => self.reject(ty),
            Head::End => {}
        }
    }

    /// A `bool` field. No string coercion: `"true"` is an error (`{"bl":"true"}` does not set it).
    pub fn bool_(&mut self, out: &mut bool, ty: &'static str) {
        match self.head() {
            Head::Bool => *out = self.take_bool(),
            Head::Num => {
                self.advance();
                self.save_error("number", ty);
            }
            Head::Str => {
                self.advance();
                self.save_error("string", ty);
            }
            Head::Null => self.advance(),
            Head::Array | Head::Object => self.reject(ty),
            Head::End => {}
        }
    }

    /// A `float64` field. Unlike [`Decode::int`], `1e2` is a perfectly good float — but `1e400` is
    /// `ErrRange`, spelled into the message, and nothing is stored, while `1e-400` underflows to `0` with no
    /// error at all and *is* stored.
    pub fn float(&mut self, out: &mut f64, ty: &'static str) {
        match self.head() {
            Head::Num => {
                let text = String::from_utf8_lossy(self.take_num());
                let (value, error) = gostr::parse_float(&text);
                match error {
                    Some(_) => self.save_error(&format!("number {text}"), ty),
                    None => *out = value,
                }
            }
            Head::Str => {
                self.advance();
                self.save_error("string", ty);
            }
            Head::Bool => {
                self.advance();
                self.save_error("bool", ty);
            }
            Head::Null => self.advance(),
            Head::Array | Head::Object => self.reject(ty),
            Head::End => {}
        }
    }

    // ------------------------------------------------------------------ containers

    /// A `[]string` field. `ty` is the slice type as `reflect` spells it (`[]string`), used when the whole
    /// value is the wrong shape; a bad *element* reports `string` instead, because by then the target really
    /// is a string.
    pub fn strings(&mut self, out: &mut Option<Vec<String>>, ty: &'static str) {
        match self.head() {
            Head::Null => {
                self.advance();
                *out = None;
            }
            Head::Array => {
                let list = out.get_or_insert_with(Vec::new);
                Self::array_loop(self, list, |d, item| d.string(item, "string"));
            }
            Head::Str => {
                self.advance();
                self.save_error("string", ty);
            }
            Head::Num => {
                self.advance();
                self.save_error("number", ty);
            }
            Head::Bool => {
                self.advance();
                self.save_error("bool", ty);
            }
            Head::Object => self.reject(ty),
            Head::End => {}
        }
    }

    /// A `[]T` field for a closure struct `T`. `ty` is `[]config.Container`-shaped; the element type comes
    /// from [`Read::TYPE`], which is why the two can never disagree.
    pub fn struct_vec<T: Read>(&mut self, out: &mut Option<Vec<T>>, ty: &'static str) {
        match self.head() {
            Head::Null => {
                self.advance();
                *out = None;
            }
            Head::Array => {
                let list = out.get_or_insert_with(Vec::new);
                Self::array_loop(self, list, |d, item| d.struct_(item));
            }
            Head::Str => {
                self.advance();
                self.save_error("string", ty);
            }
            Head::Num => {
                self.advance();
                self.save_error("number", ty);
            }
            Head::Bool => {
                self.advance();
                self.save_error("bool", ty);
            }
            Head::Object => self.reject(ty),
            Head::End => {}
        }
    }

    /// A `map[string]string` field. `ty` is `map[string]string` or — for the one named map in the closure —
    /// `config.FeatureFlags`, because `Type.String()` prints the name the field was declared with.
    pub fn map_string(&mut self, out: &mut Option<BTreeMap<String, String>>, ty: &'static str) {
        match self.head() {
            Head::Null => {
                self.advance();
                *out = None;
            }
            Head::Object => {
                let map = out.get_or_insert_with(BTreeMap::new);
                Self::map_loop(self, map, |d, value| d.string(value, "string"));
            }
            Head::Str => {
                self.advance();
                self.save_error("string", ty);
            }
            Head::Num => {
                self.advance();
                self.save_error("number", ty);
            }
            Head::Bool => {
                self.advance();
                self.save_error("bool", ty);
            }
            Head::Array => self.reject(ty),
            Head::End => {}
        }
    }

    /// A `map[string]bool` field: [`crate::cfg_model::FeatureFlags`] expands to this, so the *values* are
    /// plain bools while the container keeps the alias name in its messages.
    pub fn map_bool(&mut self, out: &mut Option<BTreeMap<String, bool>>, ty: &'static str) {
        match self.head() {
            Head::Null => {
                self.advance();
                *out = None;
            }
            Head::Object => {
                let map = out.get_or_insert_with(BTreeMap::new);
                Self::map_loop(self, map, |d, value| d.bool_(value, "bool"));
            }
            Head::Str => {
                self.advance();
                self.save_error("string", ty);
            }
            Head::Num => {
                self.advance();
                self.save_error("number", ty);
            }
            Head::Bool => {
                self.advance();
                self.save_error("bool", ty);
            }
            Head::Array => self.reject(ty),
            Head::End => {}
        }
    }

    /// A `map[string]T` field for a closure struct `T`.
    pub fn map_struct<T: Read>(&mut self, out: &mut Option<BTreeMap<String, T>>, ty: &'static str) {
        match self.head() {
            Head::Null => {
                self.advance();
                *out = None;
            }
            Head::Object => {
                let map = out.get_or_insert_with(BTreeMap::new);
                Self::map_loop(self, map, |d, value| d.struct_(value));
            }
            Head::Str => {
                self.advance();
                self.save_error("string", ty);
            }
            Head::Num => {
                self.advance();
                self.save_error("number", ty);
            }
            Head::Bool => {
                self.advance();
                self.save_error("bool", ty);
            }
            Head::Array => self.reject(ty),
            Head::End => {}
        }
    }

    /// A `*T` field for a closure struct `T`, and the arm a `*bool` shares: `indirect(v, false)` runs
    /// before `literalStore` chooses anything, so allocating happens even when the value is then refused.
    ///
    /// `null` is the one value that does not allocate — `indirect(v, isNull = true)` stops at the first
    /// *settable* pointer and `SetZero` puts nil back.
    pub fn ptr_struct<T: Read>(&mut self, out: &mut Option<Box<T>>) {
        if self.head() == Head::Null {
            self.advance();
            *out = None;
            return;
        }
        self.struct_(out.get_or_insert_with(Box::default).as_mut());
    }

    /// A `*bool` field. Its messages name `bool`, not `*bool`, for the same `indirect` reason as
    /// [`Decode::ptr_struct`], and `{"ptrb":1}` leaves a non-nil pointer to `false` behind.
    pub fn ptr_bool(&mut self, out: &mut Option<Box<bool>>, ty: &'static str) {
        if self.head() == Head::Null {
            self.advance();
            *out = None;
            return;
        }
        self.bool_(out.get_or_insert_with(Box::default).as_mut(), ty);
    }

    // ------------------------------------------------------------------ the two loops

    /// `decodeState.object` for a struct target: one iteration per member, and the error context restored
    /// after **every** one of them — matched or not, stored or not — which is what keeps a failure inside
    /// `{"child":{…}}` from dragging the next sibling's field path along with it.
    fn object<T: Read>(&mut self, out: &mut T) {
        self.advance();
        let orig_struct = self.ctx_struct;
        let orig_depth = self.path.len();
        loop {
            let index = match self.toks.get(self.at) {
                Some(Tok::CloseObject) => {
                    self.advance();
                    break;
                }
                Some(Tok::Key(name)) => lookup(T::KEYS, name),
                _ => break,
            };
            self.advance();
            match index {
                Some(i) => {
                    self.ctx_struct = Some(T::NAME);
                    self.path.push(T::KEYS[i]);
                    T::read_field(out, self, i);
                }
                // `d.value(reflect.Value{})`: `subv` was never made valid, so the member is read for its
                // tokens and dropped. Not an error — `DisallowUnknownFields` is off and has no caller here.
                None => self.skip_value(),
            }
            self.ctx_struct = orig_struct;
            self.path.truncate(orig_depth);
        }
    }

    /// `decodeState.value` for a struct target, which is the same switch `literalStore`, `array` and
    /// `object` make over Go's opcodes: `{` fills, `[` and a literal are type errors against the struct
    /// type, and `null` is neither an error nor a change.
    ///
    /// Recursion through this function is bounded by the **type**, not by the document: the closure nests
    /// four structs deep, and a document deeper than that is skipped iteratively by [`Decode::skip_value`]
    /// because nothing below a struct's own field list can match.
    pub fn struct_<T: Read>(&mut self, out: &mut T) {
        match self.head() {
            Head::Object => self.object(out),
            Head::Str => {
                self.advance();
                self.save_error("string", T::TYPE);
            }
            Head::Num => {
                self.advance();
                self.save_error("number", T::TYPE);
            }
            Head::Bool => {
                self.advance();
                self.save_error("bool", T::TYPE);
            }
            Head::Null => self.advance(),
            Head::Array => self.reject(T::TYPE),
            Head::End => {}
        }
    }

    /// `decodeState.array` over the caller's `Vec`. `store` fills element `i`, which is either the element
    /// that was already there — merged, not replaced — or a fresh `T::default()`.
    ///
    /// The two Go statements this collapses (`v.Grow(1)` then `v.SetLen(i + 1)`) are what the "known
    /// divergence" note above is about; `truncate` at the end is `v.SetLen(i)`, and Go's
    /// `MakeSlice(v.Type(), 0, 0)` for `i == 0` is what `get_or_insert_with` in each caller already covers —
    /// a nil slice decoded against `[]` comes back *non-nil and empty*, which is the observable part.
    fn array_loop<T: Default, F>(d: &mut Decode<'a>, v: &mut Vec<T>, mut store: F)
    where
        F: FnMut(&mut Decode<'a>, &mut T),
    {
        d.advance();
        let mut i = 0usize;
        loop {
            match d.toks.get(d.at) {
                Some(Tok::CloseArray) => {
                    d.advance();
                    break;
                }
                // Not a value: the enclosing container ended, or the stream did. Both mean the array is
                // over, and `truncate` below is the same `v.SetLen(i)` Go runs at the end of its loop.
                None | Some(Tok::Key(_)) | Some(Tok::CloseObject) | Some(Tok::Used) => break,
                _ => {}
            }
            if i >= v.len() {
                v.push(T::default());
            }
            store(d, &mut v[i]);
            i += 1;
        }
        v.truncate(i);
    }

    /// `decodeState.object` over a `map[string]V`. `store` fills a **fresh zero value** per key —
    /// `mapElem.SetZero()` — and the entry is inserted afterwards whatever `store` recorded, so a failed
    /// value still creates the key.
    fn map_loop<V: Default, F>(d: &mut Decode<'a>, m: &mut BTreeMap<String, V>, mut store: F)
    where
        F: FnMut(&mut Decode<'a>, &mut V),
    {
        d.advance();
        loop {
            let key = match d.toks.get(d.at) {
                Some(Tok::CloseObject) => {
                    d.advance();
                    break;
                }
                Some(Tok::Key(name)) => go_string(name),
                _ => break,
            };
            d.advance();
            let mut value = V::default();
            store(d, &mut value);
            m.insert(key, value);
        }
    }
}

/// Go's `string(s)` for a `SetString`/`SetMapIndex` argument: the unquoted **bytes**, taken verbatim.
///
/// A Rust `String` cannot hold what a Go string can, so this goes through `from_utf8_lossy`, and that is not
/// the divergence it looks like: the only place these bytes are observable is `write_json`, and Go's own
/// `encodeState.string` replaces every ill-formed subsequence with U+FFFD on the way out. Measured, a key
/// spelled `\ud800` and a key holding a raw `0xff` byte both marshal to `"\ufffd"`, and Rust's lossy
/// conversion follows the same maximal-subpart rule Go's `utf8.DecodeRune` uses — so the stored document is
/// the same text either way. What *is* lost: two distinct Go keys that lossy-convert to one Rust key
/// collapse, where Go kept both. Recorded in NOTICE.
fn go_string(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
