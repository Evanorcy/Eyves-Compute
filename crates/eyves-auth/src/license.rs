// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/license/license.go` (the pure part of 20-212:
// `pubKey`, `MachineID`, `parseEnvelope`, `validateFile` and the `State`/`payload` types) plus the
// behaviour it reaches through Go 1.26.11 `crypto/ed25519`, `crypto/sha256`, `encoding/base64`,
// `encoding/json`, `strings`, `time` (`format_rfc3339.go:82-148` and the general `parse` in
// `format.go:1043-1440`) and `unicode`. Apache-2.0. See NOTICE.

//! Offline licence validation: the minisign-shaped `license.dat` envelope, the machine fingerprint it
//! binds to, and the expiry rules that decide whether "Powered by" may be hidden.
//!
//! `internal/license` is the panel's only *sales* gate: a customer buys white-label, the licensing
//! operator signs a four-line file with the release private key, and the brand endpoint reads
//! [`State::valid`] to decide whether `powered_hidden` is allowed to be true. Everything here is pure
//! — the package's I/O is `os.ReadFile`/`os.WriteFile` in `LoadFrom`/`SaveTo`, which belong to the
//! handler card — so the whole trust decision replays against upstream, and it does:
//! `lic_envelope.csv`, `lic_pubkey.csv`, `lic_machine.csv`, `lic_validate.csv`, `lic_sig.csv`.
//!
//! # Four findings a "clean" reimplementation gets wrong
//!
//! - **The 2-byte algorithm prefix is stored but never authenticated.** `parseEnvelope` strips it
//!   (`license.go:106-108`) *before* `ed25519.Verify` (`license.go:138`), so the signature covers the
//!   JSON body alone and a licence may claim any algorithm number: `algo-bytes-not-authenticated`
//!   (0x42 0x42) and `sig-algo-bytes-not-authenticated` (0x2a 0x2a) both validate. A port that verified
//!   over the stored bytes — the natural reading of the file-format comment at `license.go:13-18` —
//!   rejects every licence ever issued. The signature line's prefix is stripped only at *exactly* 66
//!   bytes, so 65 and 67 both fail as `签名长度无效`.
//! - **`time.Parse(RFC3339, …)` is two parsers.** `format.go:1022-1029` tries `parseRFC3339` and, on
//!   failure, re-parses with the general layout engine, and the two disagree. The fast path bounds the
//!   offset hour to 0..23 and the minute to 0..59, while `parse` uses `hr > 24` / `mm > 60` ("some
//!   people do write offsets of 24 hours or 60 minutes"); `stdHour` calls `getnum(fixed=false)`, so a
//!   **one-digit hour** parses while a one-digit minute, second, day or month does not; and a **comma**
//!   is a legal decimal separator, because `stdSecond` handles a fraction the layout never mentions.
//!   So `+24:00`, `+08:60`, `T0:00:00Z` and `00:00:00,5Z` are all accepted licences, and a
//!   single-parser Rust port rejects all four. Lowercase `z`/`t`, `+0800`, `+8:00`, no offset, a bare
//!   date, `+25:00`, `+08:61` and any trailing text are refused by both.
//! - **The expiry date in the operator-facing message is printed in the licence's own zone.**
//!   `validateFile` keeps the parsed `time.Time` and formats it with `"2006-01-02"`, so
//!   `2024-01-01T00:30:00+08:00` reads `到期 2024-01-01` although that instant is still 2023-12-31 in
//!   UTC. Normalising before formatting prints the wrong day for the first eight hours of every
//!   east-of-Greenwich expiry; `tz-east` and `tz-west` are the two rows that can tell.
//! - **`strings.TrimSpace` is not `str::trim`.** Go's cutset is `unicode.IsSpace`, which contains
//!   U+0085 (NEL) — a rune with no `White_Space` property, so `char::is_whitespace` and therefore
//!   `trim()` leave it in place. `machine-escaped-nospace` pads the fingerprint with `\u0085` and
//!   validates upstream; the port reuses [`crate::session::trim_space`], which already carries Go's set.
//!
//! # The error vocabulary is output, not internals
//!
//! `validateFile` writes every one of these into `State.Error` and the settings page shows it to an
//! admin, so the `json: ` prefix on *type* errors (absent on *syntax* errors), the field path spelled
//! with the **JSON key as written** (`{"LICENSEE":1}` reports `payload.LICENSEE`, not
//! `payload.licensee`), the package-qualified `Go value of type license.payload` for a top-level shape
//! mismatch, `unexpected end of JSON input` for a truncated body, and `签名长度无效：65` with its
//! full-width colon are all part of the contract. [`crate::gojson`] supplies the scanner; the
//! struct-target storing — "first type error wins in document order, a later syntax error still beats
//! it" — is `decode_payload`.

use std::fmt;

use ring::signature::{ED25519, UnparsedPublicKey};
use sha2::{Digest, Sha256};

use crate::gob64;
use crate::gojson::{self, Value, kind_name};
use crate::session::trim_space;
use crate::sts::fold_matches;

/// `license.FileName` (`license.go:64`): the fixed name inside the data directory.
pub const FILE_NAME: &str = "license.dat";

/// `ed25519.PublicKeySize`, the length `pubKey` insists on (`license.go:90`).
pub const PUBLIC_KEY_SIZE: usize = 32;

/// `ed25519.SignatureSize`, the length `parseEnvelope` insists on (`license.go:112-116`).
pub const SIGNATURE_SIZE: usize = 64;

/// minisign's leading algorithm number, dropped from the payload whenever there are more than two
/// bytes and from the signature only at exactly 64 + 2 (`license.go:106`, `:112`).
const ALGO_PREFIX: usize = 2;

/// A licence failure carrying exactly the text Go's `err.Error()` produces.
///
/// `parseEnvelope` returns `fmt.Errorf` values and `validateFile` funnels them into `State.Error`
/// unchanged, so both paths share one string and one type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LicenseError {
    message: String,
}

impl LicenseError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for LicenseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LicenseError {}

/// `license.parseEnvelope` (`license.go:96-120`).
///
/// Yields the payload with its algorithm prefix removed — the exact bytes the signature covers — plus
/// the 64-byte signature. Fewer than four lines after the outer `TrimSpace` is
/// `license 文件格式无效（应为 4 行信封）`. Lines 0 and 2 (the two `untrusted comment:` lines) are
/// never read, so minisign's key ID is not compared and a licence signed by key B parses under key A —
/// `comment-lines-arbitrary` and `signed-by-anchor-read-with-rogue` pin both halves.
///
/// Each of lines 1 and 3 is `TrimSpace`d before decoding, which is what makes indentation legal
/// (`padded-lines`) and an interior space illegal (`interior-space`). A newline *inside* the base64 is
/// skipped by `StdEncoding` but not by the line split, so a wrapped payload line turns into a
/// five-line document whose line 3 is the tail of the payload (`payload-split-line`).
pub fn parse_envelope(content: &[u8]) -> Result<(Vec<u8>, Vec<u8>), LicenseError> {
    let lines: Vec<&[u8]> = trim_space(content).split(|&c| c == b'\n').collect();
    if lines.len() < 4 {
        return Err(LicenseError::new("license 文件格式无效（应为 4 行信封）"));
    }
    let mut payload =
        gob64::std_decode(trim_space(lines[1])).map_err(|e| {
            LicenseError::new(format!("payload base64 解码失败: {e}"))
        })?;
    // `len(rawPayload) > 2`, not `>=`: a two-byte payload keeps its prefix, so `AAA=` verifies against
    // the literal bytes `00 00` rather than against nothing (`payload-two-bytes`).
    if payload.len() > ALGO_PREFIX {
        payload = payload[ALGO_PREFIX..].to_vec();
    }
    let mut sig = gob64::std_decode(trim_space(lines[3]))
        .map_err(|e| LicenseError::new(format!("签名 base64 解码失败: {e}")))?;
    // `==`, not `>=`: only a 66-byte line is a minisign signature line, so 65 and 67 fall through to
    // the length check and are reported by their *stored* length.
    if sig.len() == SIGNATURE_SIZE + ALGO_PREFIX {
        sig = sig[ALGO_PREFIX..].to_vec();
    }
    if sig.len() != SIGNATURE_SIZE {
        return Err(LicenseError::new(format!("签名长度无效：{}", sig.len())));
    }
    Ok((payload, sig))
}

/// `license.pubKey` (`license.go:83-93`): the ldflags-injected base64 public key.
///
/// `None` is the *development build*. Blank, undecodable base64 and any length other than 32 bytes all
/// collapse to a nil `ed25519.PublicKey`, and `validate` then refuses every licence with
/// `构建未内嵌授权公钥（开发构建），授权功能不可用` rather than failing to start — the panel keeps
/// running in its free form. A 32-byte all-zero key is `Some`: not nil, so the wording becomes
/// `license 签名无效` instead (`pubkey-all-zero`).
pub fn public_key(pub_key_b64: &[u8]) -> Option<Vec<u8>> {
    let raw = trim_space(pub_key_b64);
    if raw.is_empty() {
        return None;
    }
    let decoded = gob64::std_decode(raw).ok()?;
    if decoded.len() != PUBLIC_KEY_SIZE {
        return None;
    }
    Some(decoded)
}

/// `license.MachineID` (`license.go:70-80`): sha256 of the data directory's `config.db.tokenkey`,
/// first 16 bytes as 32 lower-case hex digits.
///
/// `raw_tokenkey` is what reading `<dataDir>/.eyvescloud/config.db.tokenkey` returned; `None` is *any*
/// read error, which upstream deliberately treats as "old or broken install" and falls back to hashing
/// the data-directory **string**. That fallback is the whole sales policy: copying the directory with
/// its tokenkey carries the licence along, while renaming or moving an install without one does not.
/// The two branches really are different functions — `present-empty` (a 0-byte tokenkey) and
/// `absent-empty-string` both hash `e3b0c44298fc1c14…`, because sha256 of nothing is sha256 of nothing.
pub fn machine_id(raw_tokenkey: Option<&[u8]>, data_dir: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw_tokenkey.unwrap_or(data_dir));
    let sum = hasher.finalize();
    let mut out = String::with_capacity(32);
    for &byte in &sum[..16] {
        out.push(hex_digit(byte >> 4));
        out.push(hex_digit(byte & 0x0f));
    }
    out
}

/// `fmt.Sprintf("%x", …)` on a single byte.
fn hex_digit(nibble: u8) -> char {
    // Safety: `nibble` is masked to 0..=15, so `from_digit` cannot return `None`.
    char::from_digit(u32::from(nibble), 16).unwrap_or('0')
}

/// A parsed `expires_at`: the instant, the nanosecond, and the **offset of the zone the licence was
/// written in**, which is what `Format("2006-01-02")` reads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stamp {
    /// `Time.Unix()`.
    pub unix_sec: i64,
    /// `Time.Nanosecond()`: the fraction of the second (0..1e9), never a sign-adjusted remainder.
    pub nano: i32,
    /// Seconds east of UTC of the zone `parse` recorded, whether `UTC` or a fabricated `FixedZone`.
    pub offset_sec: i32,
}

impl Stamp {
    /// `Time.Format("2006-01-02")` — the calendar day *in the licence's own zone*.
    pub fn date(&self) -> String {
        let days = floor_div(self.unix_sec + i64::from(self.offset_sec), 86400);
        let (year, month, day) = civil_from_days(days);
        format!("{year:04}-{month:02}-{day:02}")
    }
}

/// `license.State` (`license.go:40-47`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct State {
    /// `State.Valid`: the only field `IsWhiteLabelLicensed` reads.
    pub valid: bool,
    /// `State.Licensee`, as raw bytes — a Go string need not be valid UTF-8, and the JSON decoder does
    /// not make it one (`j-nul-in-string`, `j-surrogate-escape`).
    pub licensee: Vec<u8>,
    /// `State.Expires`, or `None` while it is still Go's zero `time.Time`. The distinction matters: a
    /// licence with no `expires_at` and one that is already past both have `valid == false`-adjacent
    /// zero values, and only the former has never had an expiry assigned.
    pub expires: Option<Stamp>,
    /// `State.MachineID`: the *trimmed* bound fingerprint, empty when the licence binds to nothing.
    pub machine_id: Vec<u8>,
    /// `State.Loaded`: false only for the `State{}` literal `SaveTo` returns on a write error.
    pub loaded: bool,
    /// `State.Error`: why a present licence is unusable, for the admin to read.
    pub error: String,
}

impl State {
    /// `State{Loaded: true}` — what every refusal in `validateFile` starts from.
    fn loaded() -> Self {
        Self {
            loaded: true,
            ..Self::default()
        }
    }
}

/// `license.validateFile` (`license.go:123-166`).
///
/// The two things it reads from the environment are arguments here: `pub_key_b64` is the embedded
/// `pubKeyB64`, and `machine_id` is `MachineID(dataDir)` — upstream calls it lazily, only when the
/// licence binds a fingerprint, which no caller can observe. `now_sec`/`now_nsec` are `time.Now()`.
pub fn validate(
    content: &[u8],
    pub_key_b64: &[u8],
    machine_id: &[u8],
    now_sec: i64,
    now_nsec: i32,
) -> State {
    let mut st = State::loaded();
    let Some(pub_key) = public_key(pub_key_b64) else {
        st.error = "构建未内嵌授权公钥（开发构建），授权功能不可用".to_string();
        return st;
    };
    let (body, sig) = match parse_envelope(content) {
        Ok(pair) => pair,
        Err(e) => {
            st.error = e.to_string();
            return st;
        }
    };
    if !verify_signature(&pub_key, &body, &sig) {
        st.error = "license 签名无效（不是授权方签发的文件）".to_string();
        return st;
    }
    let payload = match decode_payload(&body) {
        Ok(payload) => payload,
        Err(message) => {
            st.error = format!("license 内容解析失败: {message}");
            return st;
        }
    };

    // An empty `expires_at` means "no expiry", not "the zero time": `State.Expires` is left alone, and
    // `valid-blank-expiry` and `valid-no-expiry` are both licensed forever.
    if !payload.expires_at.is_empty() {
        let Some(exp) = parse_rfc3339(&payload.expires_at) else {
            st.error = "license 到期时间格式无效".to_string();
            return st;
        };
        // `now.After(exp)`: strictly after, so a licence expiring at this very second is still valid
        // (`boundary-equal`) and one nanosecond later is not (`boundary-plus-1ns`).
        if now_sec > exp.unix_sec || (now_sec == exp.unix_sec && now_nsec > exp.nano) {
            st.error = format!("license 已过期（到期 {}），已回落免费形态", exp.date());
            return st;
        }
        st.expires = Some(exp);
    }

    // `if mid := strings.TrimSpace(p.MachineID); mid != ""` — the trimmed value is both compared and
    // stored, so a padded licence records the clean fingerprint (`valid-padded-machine-space`).
    let mid = trim_space(&payload.machine_id);
    if !mid.is_empty() {
        if mid != machine_id {
            st.error = "license 绑定的机器指纹与本机不符（该授权文件发给了另一台机器）".to_string();
            return st;
        }
        st.machine_id = mid.to_vec();
    }
    st.valid = true;
    st.licensee = payload.licensee;
    st
}

/// `ed25519.Verify` (`license.go:138`) over `ring` (RD-15).
///
/// The two agree on the inputs RFC 8032 leaves open: a signature with `s >= L`, a scalar doubled past the
/// group order, a public key that is not a canonical curve point and the all-zero key are all refused, so
/// of the eleven `lic_sig.csv` rows Go rejects nine and `ring` rejects the same nine.
pub fn verify_signature(pub_key: &[u8], body: &[u8], sig: &[u8]) -> bool {
    UnparsedPublicKey::new(&ED25519, pub_key)
        .verify(body, sig)
        .is_ok()
}

/// The decoded `license.payload` (`license.go:56-61`), limited to the three fields `validateFile`
/// reads. `features` is parsed for its errors and then dropped, as upstream drops it.
struct Payload {
    licensee: Vec<u8>,
    machine_id: Vec<u8>,
    expires_at: Vec<u8>,
}

/// `json.Unmarshal(body, &payload)`.
///
/// [`crate::gojson::parse_for_struct`] does the scanning first, which is why a *syntax* error beats an
/// earlier field type error — `{"licensee":1,` reports `unexpected end of JSON input`, since Go
/// validates the whole document before storing any of it. The walk afterwards is `object()` for a
/// struct target:
///
/// - unknown fields are decoded into an `interface{}` and discarded, so they can never produce an
///   error however wrong their shape is (`j-unknown-field-wrong-shape` errors on `expires_at`);
/// - field names match through Go's `foldName`, so `LICENSEE`, `Licensee` and `licenſee` (U+017F) hit;
/// - every occurrence of a duplicate key is visited in document order and the last one wins
///   (`j-duplicate-licensee`, and the asymmetric pair `j-duplicate-expires*`);
/// - `null` into a string or slice field is ignored rather than an error;
/// - the *first* type error is reported, in document order, even though storing continues.
fn decode_payload(body: &[u8]) -> Result<Payload, String> {
    let value = gojson::parse_for_struct(body)?;
    let mut out = Payload {
        licensee: Vec::new(),
        machine_id: Vec::new(),
        expires_at: Vec::new(),
    };
    // `d.savedError`, first write wins.
    let mut saved: Option<String> = None;
    // A top-level `null` is a no-op with no error at all, which is how `j-null` ends up a *valid*
    // licence with an empty licensee and no expiry.
    if let Value::Object(object) = &value {
        for (key, field) in object.iter() {
            if fold_matches(key, b"licensee") {
                store_string(&mut out.licensee, field, key, &mut saved);
            } else if fold_matches(key, b"machine_id") {
                store_string(&mut out.machine_id, field, key, &mut saved);
            } else if fold_matches(key, b"expires_at") {
                store_string(&mut out.expires_at, field, key, &mut saved);
            } else if fold_matches(key, b"features") {
                store_features(field, key, &mut saved);
            }
        }
    }
    if let Some(message) = saved {
        return Err(message);
    }
    if !matches!(value, Value::Object(_) | Value::Null) {
        // The shape error is only reached when nothing else failed, mirroring
        // `d.saveError`-then-`d.savedError` precedence.
        return Err(format!(
            "json: cannot unmarshal {} into Go value of type license.payload",
            kind_name(&value)
        ));
    }
    Ok(out)
}

/// `literalStore` into a `string` field.
fn store_string(slot: &mut Vec<u8>, value: &Value, key: &[u8], saved: &mut Option<String>) {
    match value {
        Value::Str(text) => *slot = text.clone(),
        // "otherwise, ignore null for primitives/string": the previous value survives.
        Value::Null => {}
        other => save_type_error(saved, other, key, "string"),
    }
}

/// `d.array()` into a `[]string` field: the *element* is what the error types, and no index is named —
/// `{"features":[1]}` reads `payload.features of type string`, and so does `[["a"]]`.
fn store_features(value: &Value, key: &[u8], saved: &mut Option<String>) {
    match value {
        // `d.array()` on a null literal is a no-op, and a null `features` is not an error.
        Value::Null => {}
        Value::Array(items) => {
            for item in items {
                if !matches!(item, Value::Str(_)) {
                    save_type_error(saved, item, key, "string");
                }
            }
        }
        other => save_type_error(saved, other, key, "[]string"),
    }
}

/// `d.saveError(d.addErrorContext(&UnmarshalTypeError{…}))`.
///
/// `payload` is a *named* type, so unlike the anonymous structs in `sts` the path has no
/// leading dot (see the `payload.<key>` paths in `lic_validate.csv`), and the package qualifier
/// appears only in the `Go value of type` form.
fn save_type_error(saved: &mut Option<String>, value: &Value, key: &[u8], go_type: &str) {
    if saved.is_some() {
        return;
    }
    let path = String::from_utf8_lossy(key);
    *saved = Some(format!(
        "json: cannot unmarshal {} into Go struct field payload.{path} of type {go_type}",
        kind_name(value)
    ));
}

/// Go's `time.Parse(time.RFC3339, s)`: the fast path, then the general `parse` fallback. See the
/// module docs for the four ways the two differ.
fn parse_rfc3339(s: &[u8]) -> Option<Stamp> {
    parse_rfc3339_fast(s).or_else(|| parse_rfc3339_general(s))
}

/// `format_rfc3339.go:82-148` `parseRFC3339(s, Local)`, including the shared `ok` flag that makes any
/// out-of-range field fail the whole string.
fn parse_rfc3339_fast(s: &[u8]) -> Option<Stamp> {
    /// `parseUint(s, min, max)`: all digits and inside the bounds, else `(min, false)`.
    fn parse_uint(s: &[u8], min: i64, max: i64) -> (i64, bool) {
        let mut x: i64 = 0;
        for &c in s {
            if !c.is_ascii_digit() {
                return (min, false);
            }
            x = x * 10 + i64::from(c - b'0');
        }
        if x < min || max < x {
            return (min, false);
        }
        (x, true)
    }

    if s.len() < 20 {
        return None;
    }
    let (year, mut ok) = parse_uint(&s[0..4], 0, 9999);
    let (month, more) = parse_uint(&s[5..7], 1, 12);
    ok &= more;
    // `daysIn(Month(month), year)` with the values a failing call left behind, which is month 1: a
    // rejected month cannot make a legal day look illegal.
    let (day, more) = parse_uint(&s[8..10], 1, days_in(month, year));
    ok &= more;
    let (hour, more) = parse_uint(&s[11..13], 0, 23);
    ok &= more;
    let (min, more) = parse_uint(&s[14..16], 0, 59);
    ok &= more;
    let (sec, more) = parse_uint(&s[17..19], 0, 59);
    ok &= more;
    let separators =
        s[4] == b'-' && s[7] == b'-' && s[10] == b'T' && s[13] == b':' && s[16] == b':';
    if !ok || !separators {
        return None;
    }
    let mut rest = &s[19..];

    let mut nano = 0i32;
    if rest.len() >= 2 && rest[0] == b'.' && rest[1].is_ascii_digit() {
        let mut n = 2usize;
        while n < rest.len() && rest[n].is_ascii_digit() {
            n += 1;
        }
        nano = parse_nanoseconds(&rest[..n], n);
        rest = &rest[n..];
    }

    let mut unix = days_from_civil(year, month, day) * 86400 + hour * 3600 + min * 60 + sec;
    let mut offset_sec = 0i32;
    // Only the one-byte string `Z` means UTC. Anything else — including a lowercase `z`, which is why
    // `lowercase-z` ends up rejected rather than treated as an offset — must be exactly `-07:00`.
    if rest.len() != 1 || rest[0] != b'Z' {
        // Go writes `len(s) != len("-07:00")`; the zone is six bytes, not seven, and getting this wrong
        // makes the whole branch dead — every offset then falls through to the general parser, which
        // agrees on the corpora but not on `+08:00Z`, where the fast path would read the trailing
        // literal as part of the minute (`offset-then-z`).
        if rest.len() != b"-07:00".len() {
            return None;
        }
        let (hr, more) = parse_uint(&rest[1..3], 0, 23);
        ok &= more;
        let (mm, more) = parse_uint(&rest[4..6], 0, 59);
        ok &= more;
        let shape = (rest[0] == b'-' || rest[0] == b'+') && rest[3] == b':';
        if !ok || !shape {
            return None;
        }
        offset_sec = ((hr * 60) + mm) as i32 * 60;
        if rest[0] == b'-' {
            offset_sec = -offset_sec;
        }
        // `t.addSec(-int64(zoneOffset))`: the instant moves, the wall fields stay — and `Format` prints
        // the wall fields.
        unix -= i64::from(offset_sec);
    }
    Some(Stamp {
        unix_sec: unix,
        nano,
        offset_sec,
    })
}

/// `format.go:1043-1440` `parse(RFC3339, value, UTC, Local)`, specialised to this one layout: the
/// literals `-`, `-`, `T`, `:`, `:` and then `stdLongYear`, `stdZeroMonth`, `stdZeroDay`, `stdHour`,
/// `stdZeroMinute`, `stdZeroSecond`, `stdISO8601ColonTZ` in order, with `parse`'s own bounds.
///
/// The day-of-month check (`daysIn`) happens *after* the zone is consumed, which is why `2023-02-29`
/// and `2100-02-29` are refused while `2024-02-29` is not, and why a bogus day still has to have a
/// syntactically valid offset in front of it.
fn parse_rfc3339_general(s: &[u8]) -> Option<Stamp> {
    let mut value = s;
    let mut bad = false;

    // `stdLongYear`: exactly four digits, so a five-digit year fails on the literal `-` that follows.
    let year = if value.len() >= 4 && value[..4].iter().all(u8::is_ascii_digit) {
        let y = two_digits(&value[..2]) * 100 + two_digits(&value[2..4]);
        value = &value[4..];
        y
    } else {
        bad = true;
        0
    };

    take_literal(&mut value, b'-', &mut bad);
    let month = getnum(&mut value, true, 1, 12, &mut bad);
    take_literal(&mut value, b'-', &mut bad);
    // `stdZeroDay` bounds to 1..=31 here; `daysIn` is the second, later check.
    let day = getnum(&mut value, true, 1, 31, &mut bad);
    take_literal(&mut value, b'T', &mut bad);
    // `stdHour` is the only non-fixed chunk: `T0:00:00Z` parses, `T00:0:00Z` does not.
    let hour = getnum(&mut value, false, 0, 23, &mut bad);
    take_literal(&mut value, b':', &mut bad);
    let minute = getnum(&mut value, true, 0, 59, &mut bad);
    take_literal(&mut value, b':', &mut bad);
    let second = getnum(&mut value, true, 0, 59, &mut bad);

    // The fraction `stdSecond` looks for even though this layout never asks for one. It only runs when
    // the second was accepted, which is what upstream's `break` on `rangeErrString` gives.
    let mut nano = 0i32;
    if !bad
        && value.len() >= 2
        && (value[0] == b',' || value[0] == b'.')
        && value[1].is_ascii_digit()
    {
        let mut n = 2usize;
        while n < value.len() && value[n].is_ascii_digit() {
            n += 1;
        }
        nano = parse_nanoseconds(&value[..n], n);
        value = &value[n..];
    }
    if bad {
        return None;
    }

    // `stdISO8601ColonTZ`. Uppercase `Z` only, so a lowercase `z` falls into the offset arm and is too
    // short there — which is why `lowercase-z` is refused by both parsers.
    let mut offset_sec: i64 = 0;
    if value.first() == Some(&b'Z') {
        value = &value[1..];
    } else {
        if value.len() < 6 || value[3] != b':' {
            return None;
        }
        let sign = value[0];
        let oh = two_digits(&value[1..3]);
        let om = two_digits(&value[4..6]);
        value = &value[6..];
        // `>` not `>=`: `parse` is documented as tolerating offsets of 24 hours or 60 minutes, which is
        // the one thing the fallback really is looser about.
        if oh > 24 || om > 60 {
            return None;
        }
        offset_sec = oh * 3600 + om * 60;
        match sign {
            b'+' => {}
            // `-00:00` negates to the same zero offset, so it behaves exactly like `Z` (`tz-minus-zero`).
            b'-' => offset_sec = -offset_sec,
            _ => return None,
        }
    }
    if !value.is_empty() {
        // `": extra text " + quote(value)`.
        return None;
    }
    if day > days_in(month, year) {
        // `": day out of range"`, and only now — after the zone was accepted.
        return None;
    }

    Some(Stamp {
        // `Date(...)` then `addSec(-zoneOffset)`: the instant moves, the wall fields stay, and `Format`
        // prints the wall fields.
        unix_sec: days_from_civil(year, month, day) * 86400 + hour * 3600 + minute * 60 + second
            - offset_sec,
        nano,
        offset_sec: offset_sec as i32,
    })
}

/// One byte of the layout matched as a literal.
fn take_literal(value: &mut &[u8], c: u8, bad: &mut bool) {
    if value.first() == Some(&c) {
        *value = &value[1..];
    } else {
        *bad = true;
    }
}

/// `format.go`'s `getnum(value, fixed)`: two digits when `fixed`, one or two otherwise — the single
/// digit case is what lets `stdHour` swallow `0` in `T0:00:00Z`. Out of range sets `bad` but keeps
/// parsing, exactly as `rangeErrString` does.
fn getnum(value: &mut &[u8], fixed: bool, min: i64, max: i64, bad: &mut bool) -> i64 {
    if !value.first().is_some_and(u8::is_ascii_digit) {
        *bad = true;
        return 0;
    }
    let second = value.get(1).copied().filter(|c| c.is_ascii_digit());
    let n = match second {
        Some(digit) => i64::from(value[0] - b'0') * 10 + i64::from(digit - b'0'),
        None if fixed => {
            *bad = true;
            return 0;
        }
        None => i64::from(value[0] - b'0'),
    };
    *value = &value[if second.is_some() { 2 } else { 1 }..];
    if n < min || max < n {
        *bad = true;
    }
    n
}

/// Four ASCII digits already checked by the caller.
fn two_digits(b: &[u8]) -> i64 {
    i64::from(b[0] - b'0') * 10 + i64::from(b[1] - b'0')
}

/// `format.go`'s `parseNanoseconds(value, nbytes)`: the digits after the separator scaled to
/// nanoseconds, with anything past the tenth character of the literal dropped.
///
/// `.5` is 500000000 and `.123456789012` is 123456789 — truncation, not rounding, and never an error.
fn parse_nanoseconds(value: &[u8], nbytes: usize) -> i32 {
    let end = nbytes.min(10);
    let mut ns: i32 = 0;
    for &c in &value[1..end] {
        if !c.is_ascii_digit() {
            return ns;
        }
        ns = ns * 10 + i32::from(c - b'0');
    }
    for _ in end..10 {
        ns *= 10;
    }
    ns
}

/// `time.daysIn(m, y)`. A caller whose month already failed hands over 1, which is what keeps the
/// fast path's single shared `ok` flag from mis-reporting a legal day as out of range.
fn days_in(month: i64, year: i64) -> i64 {
    const DAYS: [i64; 13] = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let m = if (1..=12).contains(&month) { month } else { 1 };
    if m == 2 && is_leap(year) {
        29
    } else {
        DAYS[m as usize]
    }
}

/// `time.isLeap(y)`: `2024-02-29` is real, `2100-02-29` is not.
fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// `internal/iso.DaysFromCivil`: proleptic Gregorian, exact across the whole 0..=9999 year range a
/// licence can name and below it too.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = m + if m > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// `internal/iso.DateFromCivil`: absolute day count (floor-divided, so negative days count backwards
/// from 1970-01-01) back to a proleptic Gregorian date.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d)
}

/// Dividing by 86400 the way Go's absolute-time conversion does: towards negative infinity.
fn floor_div(a: i64, b: i64) -> i64 {
    let q = a / b;
    if a % b != 0 && (a < 0) != (b < 0) {
        q - 1
    } else {
        q
    }
}
