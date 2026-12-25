// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/config`:
//   secrets_at_rest.go:35-44   DecryptSecretAtRest (the read-side arm the JSON boundary calls)
//   secrets_at_rest.go:83      marshalEncryptingFields
//   secrets_at_rest.go:105     unmarshalDecryptingFields
//   secrets_at_rest.go:123     transformJSONStringFields
//   secrets_at_rest.go:144     jsonFieldsEncryptedSane
//   secrets_at_rest.go:152     jsonFieldsEncryptedOK
//   secrets_at_rest.go:214     transformTaskConfigSecret
//   nodetoken_crypto.go:36     nodeTokenEncPrefix (through crate::node_token)
//
// Differential fixture: crates/eyves-configstore/tests/secrets_at_rest.csv (92 rows), recorded and
// replayed by refbackend/internal/config/rustoracle_secrets_test.go. See NOTICE.

//! The at-rest codec boundary for credentials that live **inside a stored JSON document**.
//!
//! Container SSH passwords, sub-user login passwords, webhook signing secrets and SMTP passwords must be
//! re-displayable, so they cannot be hashed; audit H-5 moved them from plaintext columns to
//! `enc:v1:`-prefixed AES-256-GCM blobs. Some of them are not columns at all but fields *within* one
//! `app_meta` value — `Webhooks[].secret`, `SMTPSettings.password`, `NotificationConfig.smtp_password`,
//! `SavedTask.Config`'s `ssh_password` — and those need the crypto applied *inside* the document, at the
//! storage boundary only: memory keeps plaintext, business code stays untouched, and pre-encryption
//! plaintext (no prefix) passes through on read and gets re-sealed on the next save.
//!
//! The design constraint that shapes every function here is [`crate::store_meta`]'s fingerprint rule: the
//! fingerprint is taken over the **plaintext** source, because a ciphertext carries a fresh nonce and a
//! fingerprint of it would say "changed" on every save and rewrite all ~80 keys forever. That means
//! [`marshal_encrypting_fields`] runs *after* fingerprinting, at build time, and
//! [`json_fields_encrypted_sane`] exists as the one guard that still forces a rewrite — a row written
//! before the rollout holds plaintext and would otherwise sit there indefinitely.
//!
//! ## The seam
//!
//! Upstream writes these functions against `func(string) string` (`EncryptSecretAtRest`,
//! `DecryptSecretAtRest`), and here the closure is `Fn(&[u8]) -> Vec<u8>` instead: a Go `string` is a
//! byte slice, a JSON document decoded by [`eyves_core::gojson`] holds string values as bytes, and the
//! difference is only observable for bytes that are not UTF-8 — where Go encrypts the value and a
//! `&str`-based port could not. [`decrypt_secret_at_rest`] is the one arm that is *not* a parameter, and
//! it is the real AES-256-GCM open through [`crate::node_token`], so the read rows of the fixture exercise
//! actual decryption rather than a stand-in.
//!
//! ## What the fixture pins that a reader would guess wrong
//!
//! 1. **`fields` is looped outside the document**, so a name listed twice *is* visited twice — the only
//!    thing that saves it is `EncryptNodeToken`'s own rule that an already-prefixed value is returned
//!    untouched. `{"secret":"a"}` with `["secret","secret"]` therefore stores one blob, not two, and a
//!    caller-supplied codec without that arm would nest them. Nothing here dedupes the list.
//! 2. **An empty value is never sealed.** `s != ""` is the guard, so an unset webhook secret stays `""`
//!    instead of becoming a valid blob of nothing.
//! 3. **A named field holding a container is skipped, never replaced**: the pass rewrites non-empty
//!    **string** values only, so `{"secret":{"secret":"a"}}` seals the *inner* one. That is also why the
//!    two loops inside one object commute — the row is not evidence that a rename pass runs before the
//!    descent, since a port that really does run them in that order passes the fixture just the same.
//! 4. **The result is `json.Marshal` of a decoded map**, which means sorted keys, HTML escaping on, and
//!    float re-formatting: a non-secret field with a `<` changes bytes on every save even though no
//!    secret moved. A port that spliced the new value into the original text would diverge here, and the
//!    sorted-key rows are what catch it.
//! 5. **No fields means no re-encoding.** [`unmarshal_decrypting_fields`] hands back the stored bytes
//!    verbatim — canonicalising them there would silently reorder a document the caller then compares.
//! 6. **`sane` says "sane" for data it cannot read.** A parse failure returns `true`: corrupt JSON is the
//!    load path's problem, and a guard that answered `false` would rewrite the same broken row forever.
//!    And because only the *prefix* is tested, `enc:v1:not base64!` is sane too — the guard asks "was
//!    this ever encrypted", not "can this be opened".
//! 7. **`transform_task_config_secret` is not the recursive one.** It reads `ssh_password` at the top
//!    level only, and returns the **original text** for anything it cannot fully decode — including
//!    `{"ssh_password":"p"} x` (trailing garbage) and `{"ssh_password":"p","n":1e400}` (a type error),
//!    so a task payload is never rewritten by a partial success.
//!
//! ## Depth
//!
//! Both tree walks are iterative with an explicit worklist, not recursive. A stored document may be
//! 10 000 levels deep and still be *legal* — that is [`eyves_core::gojson::MAX_NESTING_DEPTH`], which the
//! parser enforces rather than guards — and a recursive Rust walk would put 10 000 frames on a tokio
//! worker's 2 MiB stack before the write ever happened. Go can afford recursion because its runtime grows
//! the goroutine stack; this port cannot.
//!
//! ## What is not here yet
//!
//! `EncryptSecretAtRest`/`EncryptSecretAtRestChecked` (:21/:26) arrived with their first caller — the
//! three meta constructors — in RS-05b-3. The two slice helpers (:47/:59) are still missing: they are
//! one-line loops over the wrappers above with nothing to pin beyond the `len(values) == 0` arm, which
//! returns the **input slice** (so a nil input stays nil), and they belong to the call site that first
//! needs it. `EncryptSecretsForExport` and `DecryptSecretsAfterImport`
//! (:186/:240) are not pure-layer work at all: they walk `secretFieldRegistry`, so they belong to the
//! registry port.

use crate::node_token::{
    NODE_TOKEN_ENC_PREFIX, NodeTokenKeys, decrypt_node_token, encrypt_node_token_bytes,
};
use eyves_core::gojson::{self, Object, Value};
use eyves_core::gostrings::trim_space;

/// `EncryptSecretAtRestChecked` (`secrets_at_rest.go:26`): the at-rest write boundary, keeping the error.
///
/// The `plain == ""` arm is redundant with [`crate::node_token::encrypt_node_token_bytes`]'s own empty
/// return, and it is still here because upstream wrote it: `secrets_at_rest.go:27` short-circuits before
/// the key is ever sourced, which on a keyless install is the difference between "the empty field saved
/// fine" and "the whole save failed". Only the *empty* value gets that guarantee — a non-empty secret on a
/// keyless install fails, and the failure belongs to the caller that asked for it.
pub fn encrypt_secret_at_rest_checked<F>(plain: &[u8], keys: F) -> Result<Vec<u8>, String>
where
    F: FnOnce() -> Result<NodeTokenKeys, String>,
{
    if plain.is_empty() {
        return Ok(Vec::new());
    }
    encrypt_node_token_bytes(plain, keys)
}

/// `EncryptSecretAtRest` (`secrets_at_rest.go:21`): the same, with the error arm folded to the empty
/// value. That is a *write*, not a refusal: a panel whose `EYVESCLOUD_NODE_TOKEN_KEY` is broken saves an
/// empty secret field rather than failing the save, which is why this half takes the closure rather than a
/// `Result` and why the callers of `jsonSecretKey` never see an error from the field walker itself.
pub fn encrypt_secret_at_rest<F>(plain: &[u8], keys: F) -> Vec<u8>
where
    F: FnOnce() -> Result<NodeTokenKeys, String>,
{
    encrypt_secret_at_rest_checked(plain, keys).unwrap_or_default()
}

/// `DecryptSecretAtRest` (`secrets_at_rest.go:35`): empty in, empty out; a stored plaintext passes
/// through verbatim; an undecryptable blob becomes **empty** — the credential is unusable and must be
/// re-set, never read back as ciphertext.
///
/// The one bridge the `&[u8]` seam needs is the `from_utf8` line: a blob is `enc:v1:` + base64 text, so
/// anything past the prefix that is not valid UTF-8 cannot be base64 either, and Go's
/// `DecryptNodeToken` would fail its `base64.StdEncoding.DecodeString` and land in the same empty answer.
pub fn decrypt_secret_at_rest<F>(stored: &[u8], keys: F) -> Vec<u8>
where
    F: FnOnce() -> Result<NodeTokenKeys, String>,
{
    if stored.is_empty() {
        return Vec::new();
    }
    if !stored.starts_with(NODE_TOKEN_ENC_PREFIX.as_bytes()) {
        return stored.to_vec();
    }
    match std::str::from_utf8(stored) {
        Ok(text) => decrypt_node_token(text, keys).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

/// `transformJSONStringFields` (`secrets_at_rest.go:123`): replace every **non-empty string** value whose
/// key is named in `fields`, at any depth, mutating the tree in place.
///
/// Iterative for the depth reason in the module documentation. The traversal order is not observable —
/// Go ranges a `map[string]any`, which has none, and the substitutions are independent — and neither is
/// the order of the two loops *inside* one object, because only a non-empty string is rewritten, so the
/// named pass commutes with the descent. What the fixture does pin is that `fields` is taken verbatim: a
/// name listed twice rewrites twice, and the second rewrite is absorbed only by the codec's own
/// already-a-blob arm.
pub fn transform_json_string_fields<F>(root: &mut Value, fields: &[&str], f: &F)
where
    F: Fn(&[u8]) -> Vec<u8>,
{
    let mut stack: Vec<&mut Value> = Vec::new();
    stack.push(root);
    while let Some(value) = stack.pop() {
        match value {
            Value::Object(object) => {
                for name in fields {
                    let name = name.as_bytes();
                    for (key, child) in object.iter_mut() {
                        if key != name {
                            continue;
                        }
                        // `Value::Str` rather than `as_str`: only a string is a credential here, and a
                        // field of another type is left alone rather than replaced by one.
                        if let Value::Str(text) = child {
                            if !text.is_empty() {
                                *child = Value::Str(f(text));
                            }
                        }
                    }
                }
                for (_, child) in object.iter_mut() {
                    stack.push(child);
                }
            }
            Value::Array(items) => {
                for item in items.iter_mut() {
                    stack.push(item);
                }
            }
            _ => {}
        }
    }
}

/// `marshalEncryptingFields` (`secrets_at_rest.go:83`) — the build boundary.
///
/// Upstream's second step (`json.Unmarshal(b, &doc)`) cannot fail once `json.Marshal` produced `b`, and
/// the error is still returned rather than dropped, because the same is *not* true of a value tree a
/// caller assembled by hand: [`gojson::Error::Unsupported`] is reachable from [`marshal_encrypting_fields`]
/// through the first call alone, and inventing a "cannot happen" arm here would hide it.
pub fn marshal_encrypting_fields<F>(v: &Value, fields: &[&str], enc: &F) -> Result<Vec<u8>, gojson::Error>
where
    F: Fn(&[u8]) -> Vec<u8>,
{
    let b = gojson::marshal(v)?;
    if fields.is_empty() {
        return Ok(b);
    }
    let (mut doc, err) = gojson::unmarshal_any(&b);
    if let Some(err) = err {
        return Err(err);
    }
    transform_json_string_fields(&mut doc, fields, enc);
    gojson::marshal(&doc)
}

/// `unmarshalDecryptingFields` (`secrets_at_rest.go:105`) — the load boundary, up to its last line.
///
/// Go ends in `json.Unmarshal(b, dst)` with a struct pointer; there is no struct here, so the answer is
/// the re-encoded document and the caller feeds it to its own decoder. With no fields to rewrite it is
/// the **stored bytes**, verbatim: Go skips straight to the decode and never re-encodes, so a port that
/// canonicalised would reorder keys the caller may compare.
pub fn unmarshal_decrypting_fields<F>(raw: &[u8], fields: &[&str], dec: &F) -> Result<Vec<u8>, gojson::Error>
where
    F: Fn(&[u8]) -> Vec<u8>,
{
    if fields.is_empty() {
        return Ok(raw.to_vec());
    }
    let (mut doc, err) = gojson::unmarshal_any(raw);
    if let Some(err) = err {
        return Err(err);
    }
    transform_json_string_fields(&mut doc, fields, dec);
    gojson::marshal(&doc)
}

/// `jsonFieldsEncryptedSane` (`secrets_at_rest.go:144`). A document that will not parse counts as sane —
/// see item 6 of the module documentation.
pub fn json_fields_encrypted_sane(raw: &[u8], fields: &[&str]) -> bool {
    let (doc, err) = gojson::unmarshal_any(raw);
    if err.is_some() {
        return true;
    }
    json_fields_encrypted_ok(&doc, fields)
}

/// `jsonFieldsEncryptedOK` (`secrets_at_rest.go:152`): false as soon as one named field holds a
/// non-empty plaintext, i.e. a value that does not start with `enc:v1:`.
///
/// Iterative, and short-circuiting in both directions: Go returns `false` out of the middle of a deep
/// document and never finishes walking it.
pub fn json_fields_encrypted_ok(v: &Value, fields: &[&str]) -> bool {
    let mut stack: Vec<&Value> = Vec::new();
    stack.push(v);
    while let Some(value) = stack.pop() {
        match value {
            Value::Object(object) => {
                for name in fields {
                    if let Some(Value::Str(text)) = object.get(name.as_bytes()) {
                        if !text.is_empty() && !text.starts_with(NODE_TOKEN_ENC_PREFIX.as_bytes()) {
                            return false;
                        }
                    }
                }
                for (_, child) in object.iter() {
                    stack.push(child);
                }
            }
            Value::Array(items) => {
                for item in items {
                    stack.push(item);
                }
            }
            _ => {}
        }
    }
    true
}

/// `transformTaskConfigSecret` (`secrets_at_rest.go:214`): replace `SavedTask.Config`'s top-level
/// `ssh_password`, or leave the payload exactly as stored — bytes for bytes, including a payload that is
/// not valid UTF-8, because Go's `string` is and the untouched arms must come back unchanged.
///
/// The name is upstream's and the field name is hardcoded — unlike [`transform_json_string_fields`], this
/// one does not recurse, so a nested `ssh_password` survives untouched. Anything that is not a
/// successfully decoded object returns the input unchanged, including a document with trailing text.
pub fn transform_task_config_secret<F>(config_json: &[u8], f: &F) -> Vec<u8>
where
    F: Fn(&[u8]) -> Vec<u8>,
{
    // Upstream's early-out, and it is one rather than a rule: every input it catches is a document the
    // decode below rejects, and that arm hands back the same bytes. Removing it is unobservable, which is
    // why no injection entry covers it and the fixture has no row for it.
    if trim_space(config_json).is_empty() {
        return config_json.to_vec();
    }
    let mut object = Object::new();
    // A map target, because that is what Go decodes into: a top-level array or string is a type error
    // here even though [`eyves_core::gojson::unmarshal_any`] would have accepted it.
    if gojson::unmarshal_map(config_json, &mut object).is_err() {
        return config_json.to_vec();
    }
    let plain = match object.get(b"ssh_password".as_slice()) {
        Some(Value::Str(text)) if !text.is_empty() => text.clone(),
        _ => return config_json.to_vec(),
    };
    object.insert(b"ssh_password".to_vec(), Value::Str(f(&plain)));
    // `json.Marshal` of the map can only fail on a value a decoded document cannot hold, and Go returns
    // the payload unchanged for that arm too.
    gojson::marshal(&Value::Object(object)).unwrap_or_else(|_| config_json.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use eyves_core::gob64;

    /// The fixture's stand-in for `EncryptSecretAtRest`: same prefix, same alphabet, no CSPRNG nonce — and
    /// like the real one it refuses to seal a value that is already a blob.
    fn seal(plain: &[u8]) -> Vec<u8> {
        if plain.starts_with(NODE_TOKEN_ENC_PREFIX.as_bytes()) {
            return plain.to_vec();
        }
        let mut out = NODE_TOKEN_ENC_PREFIX.as_bytes().to_vec();
        out.extend_from_slice(gob64::std_encode(plain).as_bytes());
        out
    }

    fn value(raw: &str) -> Value {
        let (doc, err) = gojson::unmarshal_any(raw.as_bytes());
        assert!(err.is_none(), "fixture document does not decode: {raw}");
        doc
    }

    #[test]
    fn a_named_field_is_replaced_at_every_depth_but_only_when_it_is_a_non_empty_string() {
        let mut doc = value(r#"{"secret":"a","url":{"secret":"b","n":[{"secret":""},{"secret":3},{"secret":null}]}}"#);
        transform_json_string_fields(&mut doc, &["secret"], &seal);
        assert_eq!(
            doc,
            value(r#"{"secret":"enc:v1:YQ==","url":{"secret":"enc:v1:Yg==","n":[{"secret":""},{"secret":3},{"secret":null}]}}"#)
        );
    }

    #[test]
    fn a_repeated_field_name_is_applied_twice_because_the_loops_run_over_fields_first() {
        let mut doc = value(r#"{"secret":"a"}"#);
        transform_json_string_fields(&mut doc, &["secret", "secret"], &seal);
        // The second visit sees `enc:v1:YQ==`, which is non-empty, so it *is* applied — and the codec's
        // short-circuit arm (fixture row 11, `EncryptNodeToken`'s own rule) is what returns it unchanged.
        assert_eq!(doc, value(r#"{"secret":"enc:v1:YQ=="}"#));
        // A codec without that arm nests the blobs, which is why the guard belongs to the codec and not
        // to this walk.
        let mut raw = value(r#"{"secret":"a"}"#);
        transform_json_string_fields(&mut raw, &["secret", "secret"], &|s: &[u8]| {
            let mut out = NODE_TOKEN_ENC_PREFIX.as_bytes().to_vec();
            out.extend_from_slice(gob64::std_encode(s).as_bytes());
            out
        });
        assert_eq!(raw, value(r#"{"secret":"enc:v1:ZW5jOnYxOllRPT0="}"#));
    }

    #[test]
    fn an_empty_field_name_is_a_key_and_not_the_empty_field_list() {
        let mut doc = value(r#"{"":"e","secret":"s"}"#);
        transform_json_string_fields(&mut doc, &["", "secret"], &seal);
        assert_eq!(doc, value(r#"{"":"enc:v1:ZQ==","secret":"enc:v1:cw=="}"#));
    }

    #[test]
    fn marshalling_a_named_field_canonicalises_the_whole_document() {
        // Sorted keys, HTML escaping, and a non-secret field rewritten even though it was not touched.
        let doc = value(r#"{"b":"<x>","a":{"z":1,"secret":"&"},"secret":"s"}"#);
        let out = marshal_encrypting_fields(&doc, &["secret"], &seal).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert_eq!(out, r#"{"a":{"secret":"enc:v1:Jg==","z":1},"b":"\u003cx\u003e","secret":"enc:v1:cw=="}"#);
    }

    #[test]
    fn no_fields_means_the_stored_bytes_come_back_untouched() {
        let raw = br#"{"b":1,"a":2}"#;
        let out = unmarshal_decrypting_fields(raw, &[], &seal).unwrap();
        assert_eq!(out, raw);
        let doc = value(r#"{"b":1,"a":2}"#);
        let with_fields = unmarshal_decrypting_fields(raw, &["secret"], &seal).unwrap();
        assert_eq!(with_fields, gojson::marshal(&doc).unwrap());
    }

    #[test]
    fn a_document_that_will_not_parse_is_sane_and_a_single_plaintext_leaf_is_not() {
        assert!(json_fields_encrypted_sane(br#"{"secret":"#, &["secret"]));
        assert!(json_fields_encrypted_sane(b"", &["secret"]));
        assert!(json_fields_encrypted_sane(br#"{"secret":"enc:v1:not base64!"}"#, &["secret"]));
        assert!(!json_fields_encrypted_sane(br#"{"secret":"ENC:V1:x"}"#, &["secret"]));
        assert!(!json_fields_encrypted_sane(br#"{"a":{"b":[{"secret":"plain"}]}}"#, &["secret"]));
        assert!(json_fields_encrypted_sane(br#"{"a":{"b":[{"secret":"plain"}]}}"#, &[]));
    }

    #[test]
    fn the_task_payload_is_replaced_only_for_a_top_level_non_empty_string() {
        let unchanged = [
            "",
            "   ",
            r#"{"cpu":2}"#,
            r#"{"ssh_password":""}"#,
            r#"{"ssh_password":123}"#,
            "[1,2]",
            r#""x""#,
            "null",
            r#"{"a":"#,
            r#"{"ssh_password":"p"} x"#,
            r#"{"ssh_password":"p","n":1e400}"#,
        ];
        for raw in unchanged {
            assert_eq!(transform_task_config_secret(raw.as_bytes(), &seal), raw.as_bytes(), "input {raw:?}");
        }
        // Keys are re-sorted and the other values re-escaped, because Go re-marshals the decoded map.
        assert_eq!(
            transform_task_config_secret(br#"{"note":"<b>&","ssh_password":"p","z":-0}"#, &seal),
            br#"{"note":"\u003cb\u003e\u0026","ssh_password":"enc:v1:cA==","z":-0}"#
        );
        assert_eq!(
            transform_task_config_secret(br#"{"ssh_password":"a","ssh_password":"b"}"#, &seal),
            br#"{"ssh_password":"enc:v1:Yg=="}"#
        );
    }

    #[test]
    fn decryption_without_the_key_yields_an_empty_secret_never_the_cipher_text() {
        // A blob that opens to nothing is unusable, and the panel must show it as unset.
        let keys = || {
            Ok(NodeTokenKeys { primary: b"0123456789abcdef0123456789abcdef".to_vec(), previous: Vec::new() })
        };
        assert_eq!(decrypt_secret_at_rest(b"plain", keys), b"plain");
        assert_eq!(decrypt_secret_at_rest(b"", keys), Vec::<u8>::new());
        assert_eq!(decrypt_secret_at_rest(b"enc:v1:!!!", keys), Vec::<u8>::new());
        // Not valid UTF-8 past the prefix, so it cannot be base64 either: Go's decode fails the same way.
        assert_eq!(decrypt_secret_at_rest(b"enc:v1:\xff\xff", keys), Vec::<u8>::new());
    }

    #[test]
    fn a_deep_document_walks_without_touching_the_stack() {
        // MAX_NESTING_DEPTH is legal input, so the walk must not recurse one frame per level.
        let depth = gojson::MAX_NESTING_DEPTH;
        let raw = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
        let (mut doc, err) = gojson::unmarshal_any(raw.as_bytes());
        assert!(err.is_none(), "the parser refused a legal {depth}-deep document: {err:?}");
        transform_json_string_fields(&mut doc, &["secret"], &seal);
        assert!(json_fields_encrypted_ok(&doc, &["secret"]));
    }
}
