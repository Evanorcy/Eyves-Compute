// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/config`'s JSON *writes*: every `app_meta` key whose
// value is a struct or a list of structs reaches the database through `json.Marshal` (store_meta.go:99
// `jsonKey`, :131 `jsonSecretKey`, secrets_at_rest.go:83 `marshalEncryptingFields`).
//
// Differential fixture: crates/eyves-core/tests/cfg_model.csv, recorded by
// refbackend/internal/config/rustoracle_model_test.go. See NOTICE.

//! `encoding/json`'s **concrete-type** encode path (encode.go), as distinct from [`crate::gojson`]'s
//! `any` path.
//!
//! Two Go code paths write JSON, and they do not agree with each other:
//!
//! | | Go entry | key order | numbers |
//! |---|---|---|---|
//! | a decoded document | `json.Marshal(map[string]any{…})` | sorted by raw key bytes | `float64`, so `1e21` and `-0` |
//! | a struct value | `json.Marshal(Container{…})` | **field declaration order** | `AppendInt`/`AppendUint`, exact |
//!
//! [`gojson::marshal`] is the first row. This module is the second, and the two differences are both
//! load-bearing:
//!
//! * **Declaration order.** `encode.go`'s `structEncoder` walks `typeFields`, which is built from the
//!   field list; only `mapEncoder` sorts. A port that reused the sorted writer would emit valid JSON whose
//!   bytes differ from what Go stored — and because `seedMetaFingerprints` (store_meta.go:339) compares
//!   *source* fingerprints while `diffMeta` (:369) compares the *stored* text for `normalizedTextKey`
//!   rows, that shows up as a rewrite of the whole table on every save, silently.
//! * **Exact integers.** `int64`/`uint64` fields are written with `strconv.AppendInt`, not through a
//!   `float64`. Round-tripping `9007199254740993` through a [`gojson::Value`] number would print
//!   `9007199254740992`, and `admin_totp_last_counter` plus the `*_us` columns are exactly the fields that
//!   are allowed to exceed 2^53.
//!
//! What this module deliberately does **not** reimplement: string escaping. [`append_json_string`] is the
//! one escaper in the workspace (RD-20), so struct keys, map keys and string values all go through it with
//! `escape_html = true`, which is what `encoding/json` does by default — `<`, `>`, `&` come out as
//! `\u003c`, `\u003e`, `\u0026`.
//!
//! [`gojson::marshal`]: crate::gojson::marshal
//! [`append_json_string`]: crate::gojson::append_json_string

use crate::gojson::{self, Error, append_json_string};
use std::collections::BTreeMap;

/// The one `encode.go` primitive this module does own: `appendInt(e.scratch[:0], v.Int(), 10)` from
/// `integerEncoder`, and the same for `AppendUint`. Rust's `i64`/`u64` `Display` is base-10 with a leading
/// minus and no padding, which is byte-identical, including `i64::MIN`.
pub fn int(out: &mut Vec<u8>, v: i64) {
    out.extend_from_slice(v.to_string().as_bytes());
}

/// `uintEncoder` (encode.go:561).
pub fn uint(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(v.to_string().as_bytes());
}

/// `boolEncoder`: `b = "true"` / `b = "false"`.
pub fn bool_(out: &mut Vec<u8>, v: bool) {
    out.extend_from_slice(if v { b"true" } else { b"false" });
}

/// `null` — what Go writes for a nil slice, a nil map, a nil pointer and an unset `any`.
pub fn null(out: &mut Vec<u8>) {
    out.extend_from_slice(b"null");
}

/// `stringEncoder`, HTML-escaping on (the `json.Marshal` default; only an `Encoder` built with
/// `SetEscapeHTML(false)` turns it off, and upstream never builds one for this path).
pub fn string(out: &mut Vec<u8>, v: &[u8]) {
    append_json_string(out, v, true);
}

/// `floatEncoder` (encode.go:571): `strconv.AppendFloat(…, 'g', -1, 64)`, which is what
/// [`gojson`]'s number writer already reproduces — including the refusal that this path can actually hit,
/// since a `float64` struct field can hold a NaN while a decoded document cannot.
pub fn float(out: &mut Vec<u8>, v: f64) -> Result<(), Error> {
    gojson::append_json_number(out, v)
}

/// A struct field's `"name":` — with the comma that separates it from the previous one.
///
/// `first` is not a style choice: `omitempty` deletes fields, so the writer cannot know where it is in
/// the object from a counter.
pub fn key(out: &mut Vec<u8>, first: &mut bool, name: &str) {
    if !*first {
        out.push(b',');
    }
    *first = false;
    append_json_string(out, name.as_bytes(), true);
    out.push(b':');
}

/// A `map[string]V` key: same shape as [`key`], but the bytes come from the data, so they get the full
/// escaper. Order is the map's own iteration order, which for [`BTreeMap`] is `String`'s byte order — and
/// that *is* Go's `sort.Strings` on the raw key, which `mapEncoder` applies before writing anything
/// (`cfg_model.csv`'s map-valued fields, and the `\u003c`-keyed row in `json_marshal.csv`).
pub fn map_key(out: &mut Vec<u8>, first: &mut bool, name: &[u8]) {
    if !*first {
        out.push(b',');
    }
    *first = false;
    append_json_string(out, name, true);
    out.push(b':');
}

/// `arrayEncoder`. A nil slice is written by the caller as [`null`]: this function receives the elements.
pub fn array<T, E>(
    out: &mut Vec<u8>,
    items: &[T],
    write: fn(&T, &mut Vec<u8>) -> Result<(), E>,
) -> Result<(), E> {
    out.push(b'[');
    let mut first = true;
    for item in items {
        if !first {
            out.push(b',');
        }
        first = false;
        write(item, out)?;
    }
    out.push(b']');
    Ok(())
}

/// `mapEncoder` for the only map key kind upstream uses, `string`.
pub fn object<V, E>(
    out: &mut Vec<u8>,
    entries: &BTreeMap<String, V>,
    write: fn(&V, &mut Vec<u8>) -> Result<(), E>,
) -> Result<(), E> {
    out.push(b'{');
    let mut first = true;
    for (name, value) in entries {
        map_key(out, &mut first, name.as_bytes());
        write(value, out)?;
    }
    out.push(b'}');
    Ok(())
}

// The element writers, in the `fn(&T, &mut Vec<u8>)` shape [`array`] and [`object`] take.

/// `[]string` / `map[string]string` values.
pub fn item_string(v: &String, out: &mut Vec<u8>) -> Result<(), Error> {
    string(out, v.as_bytes());
    Ok(())
}

/// `[]int64` / `[]int`.
pub fn item_int(v: &i64, out: &mut Vec<u8>) -> Result<(), Error> {
    int(out, *v);
    Ok(())
}

/// `[]uint64`.
pub fn item_uint(v: &u64, out: &mut Vec<u8>) -> Result<(), Error> {
    uint(out, *v);
    Ok(())
}

/// `[]bool`, and `map[string]bool` (which is what `FeatureFlags` is).
pub fn item_bool(v: &bool, out: &mut Vec<u8>) -> Result<(), Error> {
    bool_(out, *v);
    Ok(())
}

/// `[]float64` — the one element writer that can fail.
pub fn item_float(v: &f64, out: &mut Vec<u8>) -> Result<(), Error> {
    float(out, *v)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three things this module claims that [`gojson::marshal`] does not: declaration order, exact
    /// integers, and the same escaper for keys and values.
    #[test]
    fn key_writer_repeats_the_comma_rule_omitempty_needs() {
        let mut out = Vec::new();
        let mut first = true;
        key(&mut out, &mut first, "b");
        out.extend_from_slice(b"1");
        key(&mut out, &mut first, "a");
        out.extend_from_slice(b"2");
        // `key` writes the separator and the quoted name only; opening and closing the object is the
        // caller's job, which is why a struct writer can skip a field without tracking brace depth.
        assert_eq!(out, b"\"b\":1,\"a\":2");
    }

    #[test]
    fn integers_do_not_go_through_a_float64() {
        let mut out = Vec::new();
        int(&mut out, -9_223_372_036_854_775_808);
        out.push(b',');
        uint(&mut out, 9_007_199_254_740_993);
        assert_eq!(out, b"-9223372036854775808,9007199254740993");
    }

    #[test]
    fn map_keys_are_html_escaped_and_byte_sorted() {
        let mut m = BTreeMap::new();
        m.insert("<b>".to_string(), true);
        m.insert("A".to_string(), true);
        m.insert("a&".to_string(), false);
        let mut out = Vec::new();
        let _ = object(&mut out, &m, item_bool);
        // BTreeMap gives the same order Go's sort.Strings does, and the escaper runs after the sort.
        assert_eq!(out, b"{\"\\u003cb\\u003e\":true,\"A\":true,\"a\\u0026\":false}");
    }
}
