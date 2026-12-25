// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/config`:
//   store_db.go:3158-3233  boolInt, normalizeFirewallDefaultAction, boolPtrInt, btoa, atob, atobDefault,
//                          atoi, atof
//   store_meta.go:33-146   metaForceRewrite, metaEntry, textKey, normalizedTextKey, boolKey, intKey,
//                          floatKey, jsonKey, secretKey, jsonSecretKey, secretStoredSane
//   nodetoken_crypto.go:36 nodeTokenEncPrefix, re-exported below from node_token.rs (RS-05b-1)
//   nodetoken_crypto.go:141 EncryptNodeToken, which secretKey's build calls (RS-05b-3)
//   secrets_at_rest.go:21/83/144 EncryptSecretAtRest, marshalEncryptingFields, jsonFieldsEncryptedSane,
//                          which jsonSecretKey calls (RS-05b-3)
//
// Differential fixture: crates/eyves-configstore/tests/store_meta.csv (566 rows), recorded and replayed
// by refbackend/internal/config/rustoracle_meta_test.go. See NOTICE.

//! The `app_meta` scalar codec and the plain key descriptors — the base the incremental save sits on.
//!
//! `saveMeta` used to be `DELETE FROM app_meta` plus a re-insert of all 124 keys, which at 30k node
//! heartbeats (~500 saves/s) cost about 0.6 core in fixed work alone, and re-encrypted every node token
//! even when nothing had changed. The fix — upstream's, kept as designed here — gives every key a
//! *plaintext source*: if the source fingerprint has not moved, the row is not serialised, not encrypted
//! and not written.
//!
//! That design has exactly two invariants, and this module is organised around them:
//!
//! 1. **`build` must be a pure function of `src`.** [`MetaEntry`] therefore keeps them as two closures
//!    over the same getter, and the fixture pins each one's type and value separately: a port that
//!    fingerprinted the *stored* string would look identical on every `build` row and would then see a
//!    fresh AES-GCM nonce on every save, i.e. rewrite all 124 keys forever.
//! 2. **A key whose stored row is no longer in an acceptable form must be rewritten once.** Otherwise the
//!    skip above lets a pre-encryption plaintext secret sit on disk indefinitely. That is what
//!    [`MetaEntry::stored_sane`] is for, and why [`normalized_text_key`] carries one too: on a migrated
//!    install the source fingerprint matches while the database still holds the pre-migration text, so
//!    equality with the current value — not the fingerprint — is the only honest test (seen in the field
//!    on 2026-10-22: panel showed the new defaults, the database still had the dead GitHub URLs).
//!
//! ## What is not here yet
//!
//! `jsonKey`, `secretKey` and `jsonSecretKey` arrived with RS-05b-3, together with the `Json` arm of
//! [`MetaSource`]. What has not is the *list*: `metaEntries` (store_meta.go:150) builds 124 of these
//! descriptors off `*EyvescloudConfig`, and `seedMetaFingerprints`/`diffMeta` (:339/:369) consume it. Those
//! need the domain type first (RS-04b-2), which is why the three constructors here are tested against
//! `key_constructors.csv` rather than against a config, and why `Json` holds an
//! [`eyves_core::gojson::Value`] instead of the Go structs `metaEntries` passes in — a struct's `%T` and its
//! marshalled bytes are both decided by its field tags, and that is RS-04b-2's contract, not this one.

use crate::node_token::{NodeTokenKeys, encrypt_node_token};
use crate::secrets_at_rest::encrypt_secret_at_rest;
use eyves_core::fingerprint::{FpHasher, MARK_FALSE, MARK_TRUE};
use eyves_core::goenc;
use eyves_core::gojson::{self, Value};
use eyves_core::gostr;
use eyves_core::gostrings::{equal_fold, to_upper_is, trim_space};
use std::collections::BTreeMap;
use std::sync::Arc;

/// `nodeTokenEncPrefix` (nodetoken_crypto.go:36). Every encrypted meta value starts with it, which is the
/// only way [`secret_stored_sane`] can tell ciphertext from a historical plaintext row.
///
/// The value itself moved to [`crate::node_token`] with RS-05b-1, where it is the thing that is *written*
/// rather than merely tested for; this re-export keeps one literal in the crate (RD-20) and keeps
/// `store_meta`'s callers unchanged.
pub use crate::node_token::NODE_TOKEN_ENC_PREFIX;

/// `metaForceRewrite` (store_meta.go:33): a sentinel that can never equal a real fingerprint, because every
/// fingerprint is a lowercase hex string. Seeded for keys whose stored row must be rewritten once.
pub const META_FORCE_REWRITE: &str = "!";

/// `boolInt`. Go's `int` is 64-bit on every platform upstream ships, and the value goes to a Postgres
/// `integer` column, so `i64` is the honest Rust type.
pub fn bool_int(value: bool) -> i64 {
    i64::from(value)
}

/// `boolPtrInt`: the `*bool` shape, where `nil` means *write NULL* rather than *write 0*. Upstream needs it
/// for optional switches whose absence is not the same answer as false.
pub fn bool_ptr_int(value: Option<bool>) -> Option<i64> {
    value.map(bool_int)
}

/// `btoa`: the stored spelling of a boolean. Not `true`/`false` — [`atob`] accepts both spellings, but only
/// `1` is ever written, so a port that wrote `true` would still read back correctly while changing every
/// row's bytes (and therefore its fingerprint) on each save.
pub fn btoa(value: bool) -> String {
    if value { "1".to_string() } else { "0".to_string() }
}

/// `atob`: `value == "1" || strings.EqualFold(value, "true")`.
///
/// `EqualFold` is Go's caseless comparison, so `TRUE`, `True` and `tRuE` are all true. It is *not* a
/// Unicode-aware match on the word: the fixture's `truſ` row (ſ folds to `s`, not to `e`) is false, and so
/// are `ſtrue`, `ſ`, the Kelvin sign and `ı`. Recording those rows is the point — an implementation that
/// case-folded through a wider table, or one that merely lowercased, would answer this differently, and
/// `atob` decides whether a stored switch is on.
pub fn atob(value: &str) -> bool {
    value == "1" || equal_fold(value.as_bytes(), b"true")
}

/// `atobDefault`: fall back to `def` when the key is absent **or blank**, blank being Go's
/// `strings.TrimSpace(s) == ""`.
///
/// This is what lets a switch default to *on*: a database written before the key existed keeps the feature
/// enabled after an upgrade. The blank set is Go's `White_Space`, so a stored `" "` or `"\u{a0}"` counts as
/// unset while `"\u{200b}"` (zero-width space, not blank) is read as a value and parses as false.
pub fn atob_default(meta: &BTreeMap<String, String>, key: &str, def: bool) -> bool {
    match meta.get(key) {
        Some(raw) if !trim_space(raw.as_bytes()).is_empty() => atob(raw),
        _ => def,
    }
}

/// `atoi`: `strconv.Atoi` with the error dropped, **and the value kept**. That is not sloppiness on
/// upstream's part — Go returns the clamped `MaxInt64`/`MinInt64` on a range error — which is why
/// [`gostr`] ports the (value, error) *pair* rather than a `Result`: a `Result`-and-default-zero port reads a
/// 30-digit stored quota back as `0`, and `0` is the arm that disables a quota.
pub fn atoi(value: &str) -> i64 {
    gostr::atoi(value).0
}

/// `atof`, same argument as [`atoi`]. `atof("-0")` is `-0.0`, which is why the fixture carries the sign.
pub fn atof(value: &str) -> f64 {
    gostr::parse_float(value).0
}

/// `normalizeFirewallDefaultAction`: `ACCEPT` survives, everything else becomes `DROP`.
///
/// The composition is Go's — `strings.ToUpper(strings.TrimSpace(action)) == "ACCEPT"` — and both halves
/// carry weight. Trimming is Unicode-aware, so `"　accept　"` (ideographic spaces) is `ACCEPT` while
/// `"accept​"` (zero-width space) is `DROP`. `ToUpper` maps rune to rune with no case *conversion*, so `ß`
/// never becomes `SS` and the full-width `Ａ` never becomes `A`; both are `DROP`. Getting this wrong fails
/// **open**: a firewall default the operator meant as `accept ` (trailing space, say) or as some other
/// word must not be read as accept unless it says so in plain ASCII.
pub fn normalize_firewall_default_action(action: &str) -> String {
    if to_upper_is(trim_space(action.as_bytes()), b"ACCEPT") {
        "ACCEPT".to_string()
    } else {
        "DROP".to_string()
    }
}

/// `secretStoredSane`: an empty row or an `enc:v1:` row is already in a storable shape. Anything else —
/// including `enc:v2:`, a version upstream does not produce, and `xenc:v1:`, which merely contains the
/// prefix — counts as historical plaintext and gets the key rewritten once so the transparent
/// re-encryption actually happens.
pub fn secret_stored_sane(raw: &str) -> bool {
    raw.is_empty() || raw.starts_with(NODE_TOKEN_ENC_PREFIX)
}

/// The `any` a [`MetaEntry`] fingerprints: `metaEntry.src`'s return type, limited to the shapes the
/// constructors in this module can produce.
///
/// [`Self::go_type`] is the `%T` spelling real Go reports, and the fixture compares on it — that is what
/// makes "src is the source, not the stored string" testable at all, since for a bool key both the source
/// and the stored value are one character long.
#[derive(Clone)]
pub enum MetaSource {
    /// `string`, from [`text_key`], [`normalized_text_key`] and [`secret_key`].
    Text(String),
    /// `bool`, from [`bool_key`].
    Flag(bool),
    /// `int`, from [`int_key`].
    Count(i64),
    /// `float64`, from [`float_key`].
    Ratio(f64),
    /// `interface{}` holding a decoded JSON document, from [`json_key`] and [`json_secret_key`].
    ///
    /// Go's `src` is `func() any`, so this is the arm the struct-and-list keys use. Its `%T` is *not* one
    /// string: an object prints `map[string]interface {}`, an array prints `[]interface {}` — with the
    /// space before the brace — and a decoded `null` prints `<nil>`, because what `json.Unmarshal` leaves
    /// behind is a nil interface rather than a null value. Those spellings are `src_type` rows, and the
    /// reason the arm is a [`Value`] rather than a `String`: the fingerprint is taken over the *source*.
    Json(Value),
    /// A config field whose Go type the port knows: the arm [`typed_json_key`] and
    /// [`typed_json_secret_key`] produce, which is what `metaEntries` actually hands `fingerprint` for its
    /// 56 struct / slice / map / pointer keys — every non-scalar field, plus the one `jsonKey` that
    /// Go writes over an `int`.
    ///
    /// It is a *feed function*, not a value, and that is the whole point. Go's `src func() any` returns an
    /// interface over the live field — no copy, and `fpPlanFor(reflect.TypeOf(v))` sees the concrete type
    /// (`[]config.VPC`, not `interface{}`), which is why the plan is the struct's, group-ordered by kind.
    /// A Rust arm that owned the value would have to clone a 30k-element node list on every save to say the
    /// same thing, in the one function upstream added `diffMeta` specifically to avoid. Holding `Arc<dyn
    /// Fp>` would have the same cost; a feed over an `Arc` document costs one pointer dereference.
    ///
    /// `go_type` is Go's `%T`. It is not decoration: the plan `fpFeed` runs is chosen from it upstream, so
    /// recording it makes "the entry points at the right field *of the right shape*" a compared cell rather
    /// than a comment — two wrong fields can share a hash, and no two of these names do.
    Typed {
        feed: Arc<dyn Fn(&mut FpHasher) + Send + Sync>,
        go_type: &'static str,
    },
}

/// Go prints an `any` by its dynamic type and value; this prints which arm the port is holding, and for a
/// typed source only its type word — the document itself can be a hundred thousand elements long, and a
/// debug line that serialised it would be a trap for whoever is reading a failing test.
impl std::fmt::Debug for MetaSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MetaSource::Text(s) => f.debug_tuple("Text").field(s).finish(),
            MetaSource::Flag(b) => f.debug_tuple("Flag").field(b).finish(),
            MetaSource::Count(i) => f.debug_tuple("Count").field(i).finish(),
            MetaSource::Ratio(v) => f.debug_tuple("Ratio").field(v).finish(),
            MetaSource::Json(v) => f.debug_tuple("Json").field(v).finish(),
            MetaSource::Typed { go_type, .. } => f.debug_tuple("Typed").field(go_type).finish(),
        }
    }
}

impl MetaSource {
    /// `fingerprint(e.src())` — the hex `seedMetaFingerprints` (store_meta.go:357) and `diffMeta` (:373)
    /// compare against the row already in the database.
    ///
    /// **`None` is [`MetaSource::Json`], and only that arm.** Upstream's plan for a decoded document recurses
    /// into `interface{}`-typed children, which `fpFeed` hashes as `fmt.Sprintf("%v", …)`
    /// (`store_fingerprint.go:230-232`) — the arm RT-45 records as not ported, because a `%v` of a nested
    /// `map[string]interface{}` has no field names in it and a port that "implemented" it would be guessing
    /// at bytes. No key `metaEntries` produces reaches it: every one of the 124 sources is a scalar or a
    /// typed field. The `Option` is the hole drawn on the map rather than filled in.
    pub fn fingerprint(&self) -> Option<String> {
        let mut h = FpHasher::new();
        match self {
            MetaSource::Text(s) => h.write_string(s.as_bytes()),
            MetaSource::Flag(b) => h.write_marker(if *b { MARK_TRUE } else { MARK_FALSE }),
            // `uint64(v.Int())`: the same two's-complement widening [`eyves_core::fingerprint::Fp`] uses.
            MetaSource::Count(i) => h.write_uint64(*i as u64),
            MetaSource::Ratio(v) => h.write_uint64(v.to_bits()),
            MetaSource::Typed { feed, .. } => feed(&mut h),
            MetaSource::Json(_) => return None,
        }
        Some(h.hex())
    }

    /// `fmt.Sprintf("%T", src)` — the type name Go's fingerprint plan is built from.
    pub fn go_type(&self) -> &'static str {
        match self {
            MetaSource::Text(_) => "string",
            MetaSource::Flag(_) => "bool",
            MetaSource::Count(_) => "int",
            MetaSource::Ratio(_) => "float64",
            MetaSource::Json(value) => match value {
                // `json.Unmarshal` into `any` yields exactly these six shapes and nothing else.
                Value::Null => "<nil>",
                Value::Bool(_) => "bool",
                Value::Number(_) => "float64",
                Value::Str(_) => "string",
                Value::Array(_) => "[]interface {}",
                Value::Object(_) => "map[string]interface {}",
            },
            // Recorded, not derived: the `src_type` rows cannot reach this arm (they build decoded
            // documents), and `meta_entries.csv`'s `src` rows are what hold it honest.
            MetaSource::Typed { go_type, .. } => go_type,
        }
    }
}

/// One `app_meta` key: what to fingerprint, what to write, and whether the row already in the database is
/// still acceptable.
///
/// The closures are the design, not a Rust-ism. `metaEntries(cfg)` builds 124 of these off config getters,
/// and the incremental save depends on `build` running *late* — only for keys whose source moved — while
/// `src` runs for every key on every save. `stored_sane` is `None` for the keys where the fingerprint alone
/// is a correct answer, which in Go is the `e.storedSane != nil` check at store_meta.go:352.
///
/// `plain` is `json.Marshal(e.src())` — the **unsealed** spelling of the source, which is exactly what a
/// historical row looks like when the seal was added after the row was written. It is therefore present for
/// an entry if and only if `stored_sane` is: handing a guard a question it cannot answer is how a plaintext
/// credential survives a "migration", and `meta_entries.csv`'s `saneplain` column is that invariant as a byte.
pub struct MetaEntry {
    key: String,
    src: Box<dyn Fn() -> MetaSource + Send + Sync>,
    build: Box<dyn Fn() -> Result<String, String> + Send + Sync>,
    stored_sane: Option<Box<dyn Fn(&str) -> bool + Send + Sync>>,
    plain: Option<Box<dyn Fn() -> Result<Vec<u8>, gojson::Error> + Send + Sync>>,
}

impl MetaEntry {
    /// `metaEntry.key`.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// `metaEntry.src()` — the plaintext the fingerprint is taken over.
    pub fn source(&self) -> MetaSource {
        (self.src)()
    }

    /// `metaEntry.build()` — the string that goes into `app_meta.value`. The `Err` text is Go's wrapped
    /// sentence, which is why the JSON and secret constructors are deferred rather than stubbed: their
    /// failure text is part of the contract.
    pub fn build(&self) -> Result<String, String> {
        (self.build)()
    }

    /// `metaEntry.storedSane`; `None` where Go holds a `nil` func. A caller must treat `None` as sane,
    /// because upstream's guard is `if e.storedSane != nil && !e.storedSane(raw)` (store_meta.go:352).
    pub fn stored_sane(&self) -> Option<&(dyn Fn(&str) -> bool + Send + Sync)> {
        self.stored_sane.as_deref()
    }

    /// `json.Marshal(e.src())` — the **unsealed** document this release would have written, which is the
    /// input [`Self::stored_sane`] exists to judge. `meta_entries.csv`'s `saneplain` column is the guard
    /// asked about its own plaintext, the only cell that sees the `secret_fields` list at all.
    ///
    /// `None` exactly where `stored_sane` is `None`: a key whose fingerprint alone settles the question has
    /// no guard to feed, so marshalling its source would be work nobody asked for. The pairing is asserted
    /// over all 124 entries by the replay, because a guarded entry that forgot this field is a migration
    /// that silently never runs.
    pub fn plain_source_json(&self) -> Option<Result<Vec<u8>, gojson::Error>> {
        self.plain.as_ref().map(|f| f())
    }

    /// `fingerprint(e.src())` — the comparison `seedMetaFingerprints` (store_meta.go:357) and `diffMeta`
    /// (:373) make. See [`MetaSource::fingerprint`] for the one arm with no answer and why no `metaEntries`
    /// key reaches it.
    pub fn fingerprint(&self) -> Option<String> {
        self.source().fingerprint()
    }
}

/// `textKey`: plaintext in, plaintext out, no opinion about the stored form.
pub fn text_key<K: Into<String>, G: Fn() -> String + Send + Sync + 'static>(key: K, get: G) -> MetaEntry {
    let get = Arc::new(get);
    let for_build = Arc::clone(&get);
    MetaEntry {
        key: key.into(),
        src: Box::new(move || MetaSource::Text(get())),
        build: Box::new(move || Ok(for_build())),
        stored_sane: None,
        plain: None,
    }
}

/// `normalizedTextKey`: stores plaintext exactly like [`text_key`], plus the requirement that the database
/// already holds *this* string.
///
/// The getter is shared through an [`Arc`] rather than cloned because the three closures must observe the
/// same value: Go has one func value in three fields, and Rust needs one allocation to say so. If they
/// could differ, `build` and `stored_sane` would be answering about different configs — which is precisely
/// the purity rule in the module docs.
pub fn normalized_text_key<K: Into<String>, G: Fn() -> String + Send + Sync + 'static>(
    key: K,
    get: G,
) -> MetaEntry {
    let get = Arc::new(get);
    let for_src = Arc::clone(&get);
    let for_build = Arc::clone(&get);
    let for_sane = Arc::clone(&get);
    MetaEntry {
        key: key.into(),
        src: Box::new(move || MetaSource::Text(for_src())),
        build: Box::new(move || Ok(for_build())),
        stored_sane: Some(Box::new(move |raw: &str| raw == for_sane())),
        plain: Some(plain_string(Arc::clone(&get))),
    }
}

/// `boolKey`: source is the bool, storage is [`btoa`].
pub fn bool_key<K: Into<String>, G: Fn() -> bool + Send + Sync + 'static>(key: K, get: G) -> MetaEntry {
    let get = Arc::new(get);
    let for_build = Arc::clone(&get);
    MetaEntry {
        key: key.into(),
        src: Box::new(move || MetaSource::Flag(get())),
        build: Box::new(move || Ok(btoa(for_build()))),
        stored_sane: None,
        plain: None,
    }
}

/// `intKey`: source is the int, storage is `strconv.Itoa`.
pub fn int_key<K: Into<String>, G: Fn() -> i64 + Send + Sync + 'static>(key: K, get: G) -> MetaEntry {
    let get = Arc::new(get);
    let for_build = Arc::clone(&get);
    MetaEntry {
        key: key.into(),
        src: Box::new(move || MetaSource::Count(get())),
        build: Box::new(move || Ok(gostr::itoa(for_build()))),
        stored_sane: None,
        plain: None,
    }
}

/// `floatKey`: source is the float, storage is `strconv.FormatFloat(f, 'f', -1, 64)`.
///
/// `'f'` with precision `-1` is the shortest decimal that round-trips, **with no exponent**: `1e100` is
/// written as a hundred-and-one-digit string and `5e-324` as 326 digits. Rust's `Display` agrees on all of
/// those, but a port that used `{e}` or a fixed precision would produce bytes Go never writes — and since
/// these strings are what a restore reads back through [`atof`], that is a storage-format change, not a
/// cosmetic one.
pub fn float_key<K: Into<String>, G: Fn() -> f64 + Send + Sync + 'static>(key: K, get: G) -> MetaEntry {
    let get = Arc::new(get);
    let for_build = Arc::clone(&get);
    MetaEntry {
        key: key.into(),
        src: Box::new(move || MetaSource::Ratio(get())),
        build: Box::new(move || Ok(gostr::format_float_f(for_build()))),
        stored_sane: None,
        plain: None,
    }
}

/// `jsonKey` (store_meta.go:99): the plaintext source is the fact, the stored string is
/// `json.Marshal` of it — keys sorted, HTML-escaped, and refused for a value JSON cannot hold.
///
/// Upstream's comment says it in four words: 以明文源为唯一事实. `src` and `build` read the *same* getter,
/// so a config that marshals to the same document is not rewritten even though the marshal ran again;
/// the fingerprint is taken over the source tree, never over the stored text.
///
/// There is no `stored_sane` here. A JSON key's stored row either matches its fingerprint or it does not:
/// `json.Marshal` has no per-call randomness, so unlike [`secret_key`] this key cannot go stale while its
/// source stands still. `guard`/`json` in `key_constructors.csv` is that sentence as a byte.
///
/// The error arm is Go's wrapped sentence — `序列化 app_meta[k] 失败: json: unsupported value: NaN` — and it
/// is part of the contract because the panel shows it to an operator who just saved a config containing a
/// `float64` NaN. [`eyves_core::gojson::marshal`] produces the inner half; the prefix carries the key name.
pub fn json_key<K, G>(key: K, get: G) -> MetaEntry
where
    K: Into<String>,
    G: Fn() -> Value + Send + Sync + 'static,
{
    let get = Arc::new(get);
    let for_build = Arc::clone(&get);
    let key = key.into();
    // `fmt.Errorf("序列化 app_meta[%s] 失败: %w", key, err)` — the prefix is fixed per entry, so it is
    // formatted once here rather than on every refusal.
    let prefix = format!("序列化 app_meta[{key}] 失败: ");
    MetaEntry {
        key,
        src: Box::new(move || MetaSource::Json(get())),
        build: Box::new(move || marshal_text(&for_build()).map_err(|e| format!("{prefix}{e}"))),
        stored_sane: None,
        plain: None,
    }
}

/// `secretKey` (store_meta.go:114): `src` is the **plaintext**, storage is an AES-256-GCM blob.
///
/// This is the entry that proves the fingerprint design is load-bearing: `build` calls
/// [`encrypt_node_token`], which draws a fresh nonce from the CSPRNG, so fingerprinting the stored string
/// would make every key look modified on every save and rewrite all 124 rows — the exact cost the
/// incremental save exists to remove. `key_constructors.csv` pins the two faces of that: the same cell
/// sealed with two different nonces gives two different blobs, and both are sane.
///
/// The key provider is a parameter rather than an environment read because the crate has no process state
/// to consult (RS-05b-1); upstream's `EncryptNodeToken` resolves it internally.
pub fn secret_key<K, G, F>(key: K, get: G, keys: F) -> MetaEntry
where
    K: Into<String>,
    G: Fn() -> String + Send + Sync + 'static,
    F: Fn() -> Result<NodeTokenKeys, String> + Send + Sync + 'static,
{
    let get = Arc::new(get);
    let for_src = Arc::clone(&get);
    let for_build = Arc::clone(&get);
    let for_keys = Arc::new(keys);
    MetaEntry {
        key: key.into(),
        src: Box::new(move || MetaSource::Text(for_src())),
        build: Box::new(move || encrypt_node_token(&for_build(), &*for_keys)),
        stored_sane: Some(Box::new(|raw: &str| secret_stored_sane(raw))),
        plain: Some(plain_string(Arc::clone(&get))),
    }
}

/// `jsonSecretKey` (store_meta.go:131): the source is the whole plaintext document, the stored string is
/// that document with `secret_fields` replaced by blobs.
///
/// Two details are the reason this constructor is not `json_key` plus a post-pass:
///
/// 1. **The field list is captured at construction.** `metaEntries` builds these descriptors from a
///    registry, and `stored_sane` runs on rows written *last* release with the field list of *this*
///    release. A list that grew (a new `smtp_password` added to an existing webhook document) therefore
///    rewrites the key once, which is the intended migration.
/// 2. **`build` does not wrap its error.** Upstream returns `marshalEncryptingFields`' error bare, with no
///    `序列化 app_meta[…]` sentence — unlike [`json_key`]. The asymmetry is visible in
///    `store_meta.go:136` versus `:106` and it is operator-visible text, so it is kept.
///
/// The `enc` the walk uses is [`encrypt_secret_at_rest`], i.e. the error-swallowing wrapper: a keyless
/// install writes an **empty** field rather than failing the save, and that is the row a restore later
/// reads back as an empty credential. See `secrets_at_rest.rs` item 1 for the direction rules.
pub fn json_secret_key<K, G, F>(key: K, get: G, secret_fields: Vec<String>, keys: F) -> MetaEntry
where
    K: Into<String>,
    G: Fn() -> Value + Send + Sync + 'static,
    F: Fn() -> Result<NodeTokenKeys, String> + Send + Sync + 'static,
{
    let get = Arc::new(get);
    let fields = Arc::new(secret_fields);
    let for_src = Arc::clone(&get);
    let for_build = Arc::clone(&get);
    let for_plain = Arc::clone(&get);
    let build_fields = Arc::clone(&fields);
    let sane_fields = Arc::clone(&fields);
    let for_keys = Arc::new(keys);
    MetaEntry {
        key: key.into(),
        src: Box::new(move || MetaSource::Json(for_src())),
        build: Box::new(move || {
            let names: Vec<&str> = build_fields.iter().map(String::as_str).collect();
            let seal = |plain: &[u8]| -> Vec<u8> { encrypt_secret_at_rest(plain, &*for_keys) };
            crate::secrets_at_rest::marshal_encrypting_fields(&for_build(), &names, &seal)
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .map_err(|e| e.to_string())
        }),
        stored_sane: Some(Box::new(move |raw: &str| {
            let names: Vec<&str> = sane_fields.iter().map(String::as_str).collect();
            crate::secrets_at_rest::json_fields_encrypted_sane(raw.as_bytes(), &names)
        })),
        plain: Some(Box::new(move || gojson::marshal(&for_plain()))),
    }
}

/// `jsonKey` over a **typed** config field (`store_meta.go:99` as `metaEntries` calls it), which is the form
/// the real table uses for 48 of its 124 keys — every struct, slice, map and pointer field that holds no
/// credential, and the two odd cases in that group (`backup_retention_days`, an `int` behind a `jsonKey`, and
/// the three `[]string` keys whose nil and empty forms marshal differently).
///
/// Two functions where Go writes one getter, and that is forced rather than chosen: `src` must reach
/// `fpFeed`'s *kind-grouped* plan while `build` must reach `json.Marshal`'s *declaration* order, so the
/// value has to be walked twice by two different standards. A generic `T: Fp + GoMarshal` bound would say
/// both with one parameter and would need a new trait in `cfg_model` for the second half; the pair of `fn`
/// pointers here needs neither, costs nothing per call, and keeps the pairing visible at the call site —
/// `meta_entries.rs` writes the two closures on adjacent lines for exactly that reason. Upstream's own
/// precondition #1 (store_meta.go:26: build 必须是 src 的纯函数) is the constraint this shape encodes, and
/// it is pinned by `fp` plus `build` agreeing about which field they name.
///
/// `marshal` is Go's `json.Marshal(get())` *of the field alone*, nil included: a Go `[]config.VPC` that is
/// nil marshals to `null`, an empty one to `[]`, and both fingerprint the same (`Fp for
/// Option<Vec<T>>` writes length 0 for either). That asymmetry is upstream's and the `build` rows record it.
///
/// As in [`json_key`], there is no `stored_sane`: the stored text is a pure function of the source, so a
/// matching fingerprint means a matching row.
pub fn typed_json_key<C, K, F, M>(
    key: K,
    cfg: &Arc<C>,
    feed: F,
    marshal: M,
    go_type: &'static str,
) -> MetaEntry
where
    C: Send + Sync + 'static,
    K: Into<String>,
    F: Fn(&C, &mut FpHasher) + Send + Sync + 'static,
    M: Fn(&C, &mut Vec<u8>) -> Result<(), gojson::Error> + Send + Sync + 'static,
{
    let key = key.into();
    let src_cfg = Arc::clone(cfg);
    let build_cfg = Arc::clone(cfg);
    let feed = Arc::new(feed);
    // `fmt.Errorf("序列化 app_meta[%s] 失败: %w", key, err)` — same prefix, same single formatting.
    let prefix = format!("序列化 app_meta[{key}] 失败: ");
    MetaEntry {
        key,
        src: Box::new(move || {
            let c = Arc::clone(&src_cfg);
            let feed = Arc::clone(&feed);
            MetaSource::Typed {
                feed: Arc::new(move |h: &mut FpHasher| feed(&c, h)),
                go_type,
            }
        }),
        build: Box::new(move || {
            let mut out = Vec::new();
            (marshal)(&build_cfg, &mut out)
                .map(|()| String::from_utf8_lossy(&out).into_owned())
                .map_err(|e| format!("{prefix}{e}"))
        }),
        stored_sane: None,
        plain: None,
    }
}

/// `jsonSecretKey` over a **typed** config field (`store_meta.go:131` as `metaEntries` calls it): source is
/// the plaintext structure, storage is that structure's JSON with `secret_fields` replaced by blobs.
///
/// The build path is Go's three-step one and not a shortcut — marshal, unmarshal into a document, transform,
/// marshal again (`secrets_at_rest.go:83-100`). The second marshal is why a `jsonSecretKey` row has its
/// object keys **sorted** while a `jsonKey` row of the same value keeps declaration order: the document
/// re-enters `json.Marshal` as a `map[string]interface{}`. `secrets_at_rest.csv` pinned that as Go behaviour;
/// this is where the typed table meets it.
///
/// `secret_fields` comes from `AtRestJSONSecretFields(key)` — see [`crate::secret_registry`]. Passing an
/// empty list here is not a no-op: `marshalEncryptingFields` returns after the first marshal, so the field
/// stays plaintext while `fp` still counts it as a secret. `saneplain` in `meta_entries.csv` is the row that
/// refuses that mistake.
pub fn typed_json_secret_key<C, K, F, M, G>(
    key: K,
    cfg: &Arc<C>,
    feed: F,
    marshal: M,
    go_type: &'static str,
    secret_fields: Vec<String>,
    keys: G,
) -> MetaEntry
where
    C: Send + Sync + 'static,
    K: Into<String>,
    F: Fn(&C, &mut FpHasher) + Send + Sync + 'static,
    M: Fn(&C, &mut Vec<u8>) -> Result<(), gojson::Error> + Send + Sync + 'static,
    G: Fn() -> Result<NodeTokenKeys, String> + Send + Sync + 'static,
{
    let key = key.into();
    let src_cfg = Arc::clone(cfg);
    let build_cfg = Arc::clone(cfg);
    let plain_cfg = Arc::clone(cfg);
    let feed = Arc::new(feed);
    let marshal = Arc::new(marshal);
    let plain_marshal = Arc::clone(&marshal);
    let fields = Arc::new(secret_fields);
    let build_fields = Arc::clone(&fields);
    let sane_fields = Arc::clone(&fields);
    let for_keys = Arc::new(keys);
    MetaEntry {
        key,
        src: Box::new(move || {
            let c = Arc::clone(&src_cfg);
            let feed = Arc::clone(&feed);
            MetaSource::Typed {
                feed: Arc::new(move |h: &mut FpHasher| feed(&c, h)),
                // Upstream's `src` here is `get()` too, so the `%T` is the field's own type: the secret walk
                // is a *storage* concern and never reaches the fingerprint plan.
                go_type,
            }
        }),
        build: Box::new(move || {
            let names: Vec<&str> = build_fields.iter().map(String::as_str).collect();
            let mut out = Vec::new();
            // The first marshal is Go's `json.Marshal(v)`; its error is returned bare, because unlike
            // [`json_key`] `jsonSecretKey` adds no `序列化 app_meta[…]` prefix (store_meta.go:136 vs :106).
            (marshal)(&build_cfg, &mut out).map_err(|e| e.to_string())?;
            let (doc, err) = gojson::unmarshal_any(&out);
            if let Some(e) = err {
                return Err(e.to_string());
            }
            let seal = |plain: &[u8]| -> Vec<u8> { encrypt_secret_at_rest(plain, &*for_keys) };
            crate::secrets_at_rest::marshal_encrypting_fields(&doc, &names, &seal)
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .map_err(|e| e.to_string())
        }),
        stored_sane: Some(Box::new(move |raw: &str| {
            let names: Vec<&str> = sane_fields.iter().map(String::as_str).collect();
            crate::secrets_at_rest::json_fields_encrypted_sane(raw.as_bytes(), &names)
        })),
        plain: Some(Box::new(move || {
            let mut out = Vec::new();
            (plain_marshal)(&plain_cfg, &mut out).map(|()| out)
        })),
    }
}

/// The one hand-written `metaEntry` in upstream's table (`store_meta.go:222-227`), whose `src` and `build`
/// read **different halves of the same value**: the fingerprint covers the whole structure while the stored
/// string seals only one field of it.
///
/// That shape cannot be built from [`typed_json_secret_key`], which marshals the source and rewrites fields
/// inside the document, nor from [`secret_key`], whose source is the scalar it seals. `update_source_token`
/// needs both at once: hashing only the token would let a platform or branch change go unwritten, and the
/// panel would keep fetching from a source it no longer believes it uses — the opposite of the reason the
/// other four `update_source_*` keys exist. `build` therefore re-reads the source and seals one field, exactly
/// as Go's literal does, and `rand:enc:v1::…` in `meta_entries.csv`'s `build` column is the proof that it
/// still draws a fresh nonce rather than storing the document.
///
/// `secret` is the field Go passes to `EncryptNodeToken`; [`secret_key`]'s empty-string short circuit lives
/// in [`encrypt_node_token`] itself, so a blank token stays blank here too (a non-empty `app_meta` row for an
/// unused token would be a lie about a credential being present).
pub fn typed_secret_struct_key<C, K, F, M, S, G>(
    key: K,
    cfg: &Arc<C>,
    feed: F,
    marshal: M,
    go_type: &'static str,
    secret: S,
    keys: G,
) -> MetaEntry
where
    C: Send + Sync + 'static,
    K: Into<String>,
    F: Fn(&C, &mut FpHasher) + Send + Sync + 'static,
    M: Fn(&C, &mut Vec<u8>) -> Result<(), gojson::Error> + Send + Sync + 'static,
    S: Fn(&C) -> String + Send + Sync + 'static,
    G: Fn() -> Result<NodeTokenKeys, String> + Send + Sync + 'static,
{
    let src_cfg = Arc::clone(cfg);
    let plain_cfg = Arc::clone(cfg);
    let secret_cfg = Arc::clone(cfg);
    let feed = Arc::new(feed);
    let marshal = Arc::new(marshal);
    let plain_marshal = Arc::clone(&marshal);
    let for_keys = Arc::new(keys);
    MetaEntry {
        key: key.into(),
        src: Box::new(move || {
            let c = Arc::clone(&src_cfg);
            let feed = Arc::clone(&feed);
            MetaSource::Typed { feed: Arc::new(move |h: &mut FpHasher| feed(&c, h)), go_type }
        }),
        build: Box::new(move || encrypt_node_token(&secret(&secret_cfg), &*for_keys)),
        stored_sane: Some(Box::new(|raw: &str| secret_stored_sane(raw))),
        plain: Some(Box::new(move || {
            let mut out = Vec::new();
            (plain_marshal)(&plain_cfg, &mut out).map(|()| out)
        })),
    }
}

/// `string(json.Marshal(v))`, with Go's escaping rather than Rust's.
///
/// The `String` is not a convenience: `MetaEntry::build` answers with the text that goes into
/// `app_meta.value`, and every caller of these constructors compares or stores that text. The conversion is
/// safe for the reason [`eyves_core::gojson::json_string`] documents — the encoder writes only complete
/// runes and ASCII escapes, so its output is well-formed UTF-8 whatever the `Value::Str` bytes were.
fn marshal_text(value: &Value) -> Result<String, gojson::Error> {
    gojson::marshal(value).map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

/// [`MetaEntry::plain`] for a `string` source: `json.Marshal("value")`, i.e. the quoted text a
/// `textKey`-shaped credential looks like when an old panel wrote it into a JSON document.
///
/// This is not the same as [`marshal_text`], which takes a decoded [`Value`]: Go marshals a `string` through
/// the same `encoding/json` string encoder that writes string *elements*, so both spellings must come from
/// [`goenc::string`] or the port would be quoting a credential two ways (RD-20).
fn plain_string<G>(get: Arc<G>) -> Box<dyn Fn() -> Result<Vec<u8>, gojson::Error> + Send + Sync>
where
    G: Fn() -> String + Send + Sync + 'static,
{
    Box::new(move || {
        let mut out = Vec::new();
        goenc::string(&mut out, get().as_bytes());
        Ok(out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn scalar_codec_matches_go_spellings() {
        assert_eq!(bool_int(true), 1);
        assert_eq!(bool_int(false), 0);
        assert_eq!(bool_ptr_int(None), None);
        assert_eq!(bool_ptr_int(Some(false)), Some(0));
        assert_eq!(bool_ptr_int(Some(true)), Some(1));
        assert_eq!(btoa(true), "1");
        assert_eq!(btoa(false), "0");
        // Every ASCII case pattern of "true" is on, and nothing else is.
        for on in ["true", "TRUE", "True", "tRuE", "truE"] {
            assert!(atob(on), "{on}");
        }
        for off in ["", " ", "0", "2", "-1", "+1", "yes", "y", "on", "1 ", " 1", "trueX", "0b1"] {
            assert!(!atob(off), "{off}");
        }
        // The fold arms, pinned by the fixture: ſ is in the orbit of `s`, and "true" has no `s`.
        assert!(!atob("tru\u{17f}"));
        assert!(!atob("\u{17f}true"));
        assert!(!atob("\u{17f}"));
        assert!(!atob("\u{212a}"));
        assert!(!atob("\u{131}"));
    }

    #[test]
    fn atoi_and_atof_keep_gos_clamped_values() {
        assert_eq!(atoi("9223372036854775807"), i64::MAX);
        assert_eq!(atoi("9223372036854775808"), i64::MAX);
        assert_eq!(atoi("-9223372036854775809"), i64::MIN);
        assert_eq!(atoi("-99999999999999999999"), i64::MIN);
        assert_eq!(atoi("007"), 7);
        assert_eq!(atoi("junk"), 0);
        // Atoi rejects underscores (base 10) while ParseFloat accepts them; the fixture pins both.
        assert_eq!(atoi("1_0"), 0);
        assert_eq!(atof("1_0"), 10.0);
        assert!(atof("-0").is_sign_negative());
        assert_eq!(atof("1e400"), f64::INFINITY);
        assert_eq!(atof("1e-400"), 0.0);
        assert_eq!(atof("1.5.5"), 0.0);
    }

    #[test]
    fn atob_default_covers_absent_and_blank() {
        let m = meta(&[("k", "1"), ("blank", " "), ("nbsp", "\u{a0}"), ("nel", "\u{85}")]);
        assert!(atob_default(&m, "k", false));
        // Absent and blank both fall back, and the fallback is the answer rather than false.
        assert!(atob_default(&m, "missing", true));
        assert!(!atob_default(&m, "missing", false));
        // A blank value is *unset*, so the answer is the default rather than false — that is the whole point
        // of this helper, and the reason a switch can default to on across an upgrade.
        for blank in ["blank", "nbsp", "nel"] {
            assert!(atob_default(&m, blank, true), "{blank}");
            assert!(!atob_default(&m, blank, false), "{blank}");
        }
        // U+200B is not blank in Go, so the value is read — and reads as false.
        let zwsp = meta(&[("k", "\u{200b}")]);
        assert!(!atob_default(&zwsp, "k", true));
        // A blank *key* is an ordinary key; Go's map lookup is byte-exact.
        let odd = meta(&[("\u{a0}", "1")]);
        assert!(atob_default(&odd, "\u{a0}", false));
        assert!(!atob_default(&odd, " ", false));
    }

    #[test]
    fn firewall_default_action_fails_closed() {
        assert_eq!(normalize_firewall_default_action("accept"), "ACCEPT");
        assert_eq!(normalize_firewall_default_action("  AcCePt \t"), "ACCEPT");
        assert_eq!(normalize_firewall_default_action("\u{3000}accept\u{3000}"), "ACCEPT");
        assert_eq!(normalize_firewall_default_action("ACCEPT\u{85}"), "ACCEPT");
        assert_eq!(normalize_firewall_default_action("accept\u{200b}"), "DROP");
        assert_eq!(normalize_firewall_default_action("acceptx"), "DROP");
        assert_eq!(normalize_firewall_default_action("\u{ff21}ccept"), "DROP");
        assert_eq!(normalize_firewall_default_action("\u{17f}"), "DROP");
        assert_eq!(normalize_firewall_default_action("ß"), "DROP");
        assert_eq!(normalize_firewall_default_action(""), "DROP");
    }

    #[test]
    fn secret_stored_sane_is_a_prefix_test() {
        assert!(secret_stored_sane(""));
        assert!(secret_stored_sane("enc:v1:abc"));
        assert!(secret_stored_sane("enc:v1:"));
        assert!(!secret_stored_sane(" "));
        assert!(!secret_stored_sane("plaintext"));
        assert!(!secret_stored_sane("enc:v2:x"));
        assert!(!secret_stored_sane("ENC:V1:x"));
        assert!(!secret_stored_sane("xenc:v1:"));
        assert_eq!(NODE_TOKEN_ENC_PREFIX, "enc:v1:");
    }

    /// The invariant the incremental save rests on: `build` output and `source` value are different things
    /// for every non-text key.
    #[test]
    fn entry_source_is_the_plaintext_not_the_stored_string() {
        let b = bool_key("flag", || true);
        assert_eq!(b.build().unwrap(), "1");
        assert!(matches!(b.source(), MetaSource::Flag(true)));
        assert_eq!(b.source().go_type(), "bool");

        let n = int_key("count", || -12);
        assert_eq!(n.build().unwrap(), "-12");
        assert_eq!(n.source().go_type(), "int");

        let f = float_key("ratio", || 2.5);
        assert_eq!(f.build().unwrap(), "2.5");
        assert_eq!(f.source().go_type(), "float64");

        let t = text_key("text", || "1".to_string());
        assert_eq!(t.build().unwrap(), "1");
        assert_eq!(t.source().go_type(), "string");
        // A plain text key has no stored-form opinion at all.
        assert!(t.stored_sane().is_none());
        assert_eq!(t.key(), "text");
    }

    /// The three RS-05b-3 constructors, on the two questions the incremental save actually asks: is the
    /// fingerprint taken over the plaintext, and does the guard notice a row that predates encryption.
    ///
    /// This is the seam the fixture cannot be: `key_constructors.csv` pins bytes, and every blob here is
    /// sealed with a fresh CSPRNG nonce, so what these assertions can say is *shape* — that the source did
    /// not move when the storage did, and that the guard accepts what `build` just produced.
    #[test]
    fn json_and_secret_entries_fingerprint_the_plaintext() {
        let doc = gojson::unmarshal_any(br#"{"b":1,"a":2}"#).0;
        let plain = doc.clone();
        let entry = json_key("app_webhooks", move || plain.clone());
        // Sorted keys and HTML escaping, from the encoder half — not Rust's `{:?}` and not a re-order.
        assert_eq!(entry.build().unwrap(), r#"{"a":2,"b":1}"#);
        assert_eq!(entry.source().go_type(), "map[string]interface {}");
        // No guard: a deterministic build cannot go stale under a stable source.
        assert!(entry.stored_sane().is_none());

        // The refusal is Go's wrapped sentence, key name included, because an operator reads it.
        let nan = json_key("k", || gojson::Value::Number(gojson::Number::of(f64::NAN)));
        assert_eq!(
            nan.build().unwrap_err(),
            "序列化 app_meta[k] 失败: json: unsupported value: NaN"
        );

        // A `fn` item rather than a closure: `Copy`, so the same key source can go to four entries.
        fn keys() -> Result<NodeTokenKeys, String> {
            Ok(NodeTokenKeys { primary: vec![7u8; 32], previous: Vec::new() })
        }
        let entry = secret_key("node_token", || "hunter2".to_string(), keys);
        assert_eq!(entry.source().go_type(), "string");
        assert!(matches!(entry.source(), MetaSource::Text(ref text) if text == "hunter2"), "src is the plaintext");
        let blob = entry.build().unwrap();
        assert!(blob.starts_with(NODE_TOKEN_ENC_PREFIX) && blob != "hunter2");
        // The row this key just wrote is acceptable; the pre-rollout row is not, and that is what makes the
        // transparent re-encryption happen once instead of never.
        let sane = entry.stored_sane().unwrap();
        assert!(sane(&blob));
        assert!(sane(""));
        assert!(!sane("hunter2"));
        assert!(!sane("enc:v2:whatever"), "the prefix is a version, not a substring");
        // Two builds of one plaintext are two blobs — the reason the fingerprint is the source.
        assert_ne!(blob, entry.build().unwrap());

        let fields = vec!["password".to_string()];
        let source = gojson::unmarshal_any(br#"{"password":"p","url":"u"}"#).0;
        let for_src = source.clone();
        let entry = json_secret_key("smtp", move || for_src.clone(), fields.clone(), keys);
        assert_eq!(entry.source().go_type(), "map[string]interface {}");
        // The fingerprint source still holds the plaintext password, while `build` below replaces it.
        // Asserted on the tree, not on a Debug substring: `Object`'s keys are byte vectors.
        let src = entry.source();
        match &src {
            MetaSource::Json(gojson::Value::Object(object)) => {
                assert_eq!(object.get(b"password".as_slice()), Some(&gojson::Value::Str(b"p".to_vec())));
            }
            other => panic!("jsonSecretKey's src must be the plaintext document, got {other:?}"),
        }
        let built = entry.build().unwrap();
        assert!(built.contains("enc:v1:") && !built.contains(r#""password":"p""#), "{built}");
        assert!(built.contains("u"), "{built}");
        let sane = entry.stored_sane().unwrap();
        assert!(sane(&built));
        assert!(!sane(r#"{"password":"p","url":"u"}"#));
        // A document with nothing named is stored as plain JSON, and the error arm is *not* wrapped —
        // store_meta.go:136 returns marshalEncryptingFields's error bare.
        let none = json_secret_key("smtp", move || source.clone(), Vec::new(), keys);
        assert_eq!(none.build().unwrap(), r#"{"password":"p","url":"u"}"#);
        assert_eq!(
            json_secret_key("smtp", || gojson::Value::Number(gojson::Number::of(f64::NAN)), fields, keys)
                .build()
                .unwrap_err(),
            "json: unsupported value: NaN"
        );
    }

    #[test]
    fn normalized_entry_requires_the_stored_string_to_equal_the_new_one() {
        let e = normalized_text_key("update_repo", || "codeberg.org/a/b".to_string());
        assert_eq!(e.build().unwrap(), "codeberg.org/a/b");
        assert_eq!(e.source().go_type(), "string");
        let sane = e.stored_sane().expect("normalizedTextKey always carries a guard");
        assert!(sane("codeberg.org/a/b"));
        // The exact shape of the 2026-10-22 field bug: the database holds the pre-migration value, so the
        // fingerprint says "unchanged" and this guard says "rewrite".
        assert!(!sane("github.com/a/b"));
        assert!(!sane(""));
    }
}
