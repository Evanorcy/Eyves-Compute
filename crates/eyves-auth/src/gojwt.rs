// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/api/auth.go:303-311` plus the subset of
// `github.com/golang-jwt/jwt/v5@v5.2.2` that call reaches — `parser.go` (`Parse`, `ParseUnverified`,
// `splitToken`, `DecodeSegment`), `validator.go`, `map_claims.go`, `types.go` (`newNumericDate…`),
// `hmac.go`, `none.go`, `errors.go`, `errors_go1_20.go` — and from Go's `encoding/base64` decoder.
// Apache-2.0. See NOTICE.

//! golang-jwt v5.2.2, as the panel actually calls it.
//!
//! This is *not* a JWT library. It is the behaviour of `jwt.Parse(tokenString, keyFunc,
//! WithIssuer, WithAudience, WithExpirationRequired, WithStrictDecoding)` reproduced closely enough
//! that a captured corpus of Go verdicts replays byte-for-byte — see `jwt_parse.csv` and
//! `tests/auth_contract.rs`. That distinction is why several things below look odd:
//!
//! - **The error is a set of sentinels, not a chain.** `auth.go:311` throws the error away, so the
//!   only thing that was ever observable is which of `jwt.ErrToken*` `errors.Is` can reach.
//!   `joinedError` has `Unwrap() []error` under the `go1.20` build tag, so a failed validation
//!   reaches *all* of its sub-errors at once — which is why [`JwtError`] is a set and the fixture
//!   column is a sorted list like `Expired|InvalidAudience|InvalidClaims|InvalidIssuer|NotValidYet`
//!   rather than a single kind.
//! - **`none` is in the registry.** `SigningMethodNone` registers itself, and the panel passes no
//!   `WithValidMethods`, so `alg:none` reaches the keyFunc, which rejects it for not being
//!   `*SigningMethodHMAC`. The result is `Unverifiable`, never `SignatureInvalid` — and a port that
//!   "helpfully" hard-blocks `none` earlier produces the same verdict for the wrong reason. The
//!   registry is kept as data ([`algorithm`]) so it can be compared against
//!   `jwt.GetAlgorithms()` instead of being guessed.
//! - **Strict base64url rejects a *wrong-but-in-alphabet* signature.** `RawURLEncoding.Strict()`
//!   fails when the leftover bits of the last character are non-zero, so a signature with one bit
//!   flipped in the final character is `Malformed`, not `SignatureInvalid` (`jwt_parse.csv` row
//!   `sig-flipped`). Anything that "just base64-decodes" gets that backwards.
//! - **`int64(f)` is not Rust's `as i64`.** On amd64 a float outside int64 range (or NaN) converts
//!   to `-9223372036854775808`; Rust *saturates* to `i64::MAX`. Reproduced in
//!   [`float_to_int64`], because it is the difference between `exp:1e300` meaning "expired" (Go) and
//!   "valid until the heat death of the universe" (a naive port).
//! - **`exp`/`nbf` are truncated toward minus infinity.** `newNumericDateFromSeconds` ends in
//!   `time.Truncate(time.Second)`, and Go's `Truncate` floors, so `exp:-0.5` is the second *before*
//!   the epoch, not the epoch itself. `numeric_date_us` does the same with an `i128` nanosecond
//!   total, which also keeps `i64::MIN` seconds from wrapping.
//!
//! Not implemented, because the panel never reaches it: RSA/ECDSA/EdDSA verification (the keyFunc
//! rejects a non-HMAC method before `Verify` is called, so those algorithms exist only as registry
//! entries here), `VerificationKeySet`, `validMethods`, `useJSONNumber`, non-strict or padded
//! decoding, and every parser option except the four `auth.go` passes.

use crate::gojson::{self, Object, Value};
use std::collections::BTreeSet;
use std::fmt;

/// The twelve sentinels `errors.Is` can reach through `jwt`, named as `rsClasses` in the Go harness
/// names them so the fixture column is a direct comparison. Declared in the order `sort.Strings`
/// produces, which is what the corpus stores.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sentinel {
    /// `ErrTokenExpired`
    Expired,
    /// `ErrHashUnavailable`
    HashUnavailable,
    /// `ErrTokenInvalidAudience`
    InvalidAudience,
    /// `ErrTokenInvalidClaims`
    InvalidClaims,
    /// `ErrTokenInvalidId`
    InvalidId,
    /// `ErrTokenInvalidIssuer`
    InvalidIssuer,
    /// `ErrInvalidKey`
    InvalidKey,
    /// `ErrInvalidKeyType`
    InvalidKeyType,
    /// `ErrTokenInvalidSubject`
    InvalidSubject,
    /// `ErrInvalidType`
    InvalidType,
    /// `ErrTokenMalformed`
    Malformed,
    /// `ErrTokenNotValidYet`
    NotValidYet,
    /// `ErrTokenRequiredClaimMissing`
    RequiredClaimMissing,
    /// `ErrTokenSignatureInvalid`
    SignatureInvalid,
    /// `ErrTokenUnverifiable`
    Unverifiable,
    /// `ErrTokenUsedBeforeIssued`
    UsedBeforeIssued,
}

impl Sentinel {
    pub fn name(self) -> &'static str {
        match self {
            Sentinel::Expired => "Expired",
            Sentinel::HashUnavailable => "HashUnavailable",
            Sentinel::InvalidAudience => "InvalidAudience",
            Sentinel::InvalidClaims => "InvalidClaims",
            Sentinel::InvalidId => "InvalidId",
            Sentinel::InvalidIssuer => "InvalidIssuer",
            Sentinel::InvalidKey => "InvalidKey",
            Sentinel::InvalidKeyType => "InvalidKeyType",
            Sentinel::InvalidSubject => "InvalidSubject",
            Sentinel::InvalidType => "InvalidType",
            Sentinel::Malformed => "Malformed",
            Sentinel::NotValidYet => "NotValidYet",
            Sentinel::RequiredClaimMissing => "RequiredClaimMissing",
            Sentinel::SignatureInvalid => "SignatureInvalid",
            Sentinel::Unverifiable => "Unverifiable",
            Sentinel::UsedBeforeIssued => "UsedBeforeIssued",
        }
    }
}

/// What `errors.Is(err, jwt.ErrToken*)` would answer, as a set, plus a human-readable trail.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JwtError {
    sentinels: BTreeSet<Sentinel>,
    message: String,
}

impl JwtError {
    fn one(sentinel: Sentinel, message: impl Into<String>) -> Self {
        Self {
            sentinels: [sentinel].into_iter().collect(),
            message: message.into(),
        }
    }

    /// An error that reaches *no* `jwt.ErrToken*` sentinel — `errors.New` in Go. It still carries a
    /// message, because `newError` interpolates it, but it must contribute nothing to the fixture's
    /// `classes` column. The two in this port are `jwt.ErrSignatureInvalid` (returned by the panel's
    /// keyFunc) and the `ErrTokenSignatureInvalid`-adjacent `false` from `hmac.Equal`.
    fn plain(message: impl Into<String>) -> Self {
        Self {
            sentinels: BTreeSet::new(),
            message: message.into(),
        }
    }

    /// `newError(message, err, more…)` — `fmt.Errorf("%w: %s: %w")`, so both the wrapped sentinel and
    /// everything the inner error reached stay visible to `errors.Is`.
    fn wrapped(&self, sentinel: Sentinel, message: &str) -> Self {
        let mut sentinels = self.sentinels.clone();
        sentinels.insert(sentinel);
        let prefix = if message.is_empty() {
            self.message.clone()
        } else {
            format!("{message}: {}", self.message)
        };
        Self { sentinels, message: prefix }
    }

    /// The sorted sentinel names, exactly as the fixture's `classes` column stores them. An empty
    /// string means no error.
    pub fn classes(&self) -> String {
        self.sentinels
            .iter()
            .map(|s| s.name())
            .collect::<Vec<_>>()
            .join("|")
    }

    pub fn reaches(&self, sentinel: Sentinel) -> bool {
        self.sentinels.contains(&sentinel)
    }

    pub fn is_empty(&self) -> bool {
        self.sentinels.is_empty()
    }
}

impl fmt::Display for JwtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.sentinels.is_empty() {
            return write!(f, "no error");
        }
        write!(f, "{}: {}", self.classes(), self.message)
    }
}

impl std::error::Error for JwtError {}

/// `jwt.SigningMethod`, reduced to its name and what the panel can actually verify with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    /// `*jwt.SigningMethodHMAC` — the only type the panel's keyFunc accepts.
    Hmac { bits: u16 },
    /// `*jwt.SigningMethodRSA`, `SigningMethodRSAPSS`, `SigningMethodECDSA`, `SigningMethodEdDSA`.
    /// Present so `GetSigningMethod` membership matches `jwt.GetAlgorithms()`; verifying with one
    /// is unreachable because the keyFunc rejects it first.
    Unsupported,
    /// `*jwt.signingMethodNone`.
    None,
}

/// `jwt.GetSigningMethod(name)`: the registry as of v5.2.2. A name missing from here is
/// `ErrTokenUnverifiable`, so this list is a security-relevant constant, not a style choice.
///
/// It takes bytes rather than `&str` because a header claim is `[]byte` in this port and Go's type
/// assertion compares the string's bytes: `{"alg":"HS256\u00a0"}` (non-breaking space) is *not*
/// `HS256`, and a lossy `String` conversion would hide that.
pub fn algorithm(name: impl AsRef<[u8]>) -> Option<Algorithm> {
    Some(match name.as_ref() {
        b"HS256" => Algorithm::Hmac { bits: 256 },
        b"HS384" => Algorithm::Hmac { bits: 384 },
        b"HS512" => Algorithm::Hmac { bits: 512 },
        b"RS256" | b"RS384" | b"RS512" | b"PS256" | b"PS384" | b"PS512" | b"ES256" | b"ES384"
        | b"ES512" | b"EdDSA" => Algorithm::Unsupported,
        b"none" => Algorithm::None,
        _ => return None,
    })
}

/// The decoded token. `claims` is `None` only where Go's `token.Claims` field was still nil, i.e.
/// the failure happened before `ParseUnverified` reached `token.Claims = claims`; the difference
/// between `<nil>` and an empty map is recorded in the corpus.
#[derive(Clone, Debug)]
pub struct Token {
    pub header: Object,
    pub claims: Option<Object>,
    pub method: Option<Algorithm>,
    pub signature: Vec<u8>,
    pub valid: bool,
}

impl Token {
    /// `token.Claims.(jwt.MapClaims)` on a token whose claims were never assigned yields nil.
    pub fn claims(&self) -> Option<&Object> {
        self.claims.as_ref()
    }
}

/// `jwt.Parse`'s two return values: `(*Token, error)`, where a nil token and a nil error are both
/// possible outcomes of different failures.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub token: Option<Token>,
    pub error: Option<JwtError>,
}

impl Outcome {
    /// `tok != nil && tok.Valid`, the condition `isValidToken` cannot use because it also needs the
    /// claims.
    pub fn is_valid(&self) -> bool {
        self.token.as_ref().is_some_and(|t| t.valid)
    }
}

/// Options the panel pins: `WithIssuer`, `WithAudience`, `WithExpirationRequired`, and nothing else.
///
/// `leeway_us` exists because `NewValidator` defaults it to zero and `Validator.leeway` is added to
/// `exp` and subtracted from `nbf`/`iat`; leaving it at zero is what `WithLeeway` would otherwise
/// change. `expected_*` of `None` means the option was not passed (upstream: an empty string, which
/// disables that check).
#[derive(Clone, Debug)]
pub struct Validation<'a> {
    pub expected_iss: Option<&'a [u8]>,
    pub expected_aud: Option<&'a [u8]>,
    pub require_exp: bool,
    pub leeway_us: i64,
}

impl<'a> Validation<'a> {
    /// `jwt.NewParser()`'s validator: nothing required, nothing expected, no leeway.
    pub fn bare() -> Self {
        Self {
            expected_iss: None,
            expected_aud: None,
            require_exp: false,
            leeway_us: 0,
        }
    }
}

const MICROS_PER_SEC: i128 = 1_000_000;
const NANOS_PER_SEC: i128 = 1_000_000_000;

/// `jwt.Parse(tokenString, keyFunc, opts…)`.
///
/// `key_func` mirrors `auth.go:304-307`: reject anything that is not an HMAC method, otherwise hand
/// back the secret. It is a closure parameter rather than a bool so the ordering — method lookup
/// before signature decode before key lookup — stays visible, because that ordering *is* the
/// sentinel set the corpus compares.
pub fn parse_with_key(
    token_string: &str, now_us: i64, validation: &Validation<'_>,
    key_func: impl FnOnce(&Algorithm) -> Result<Vec<u8>, JwtError>,
) -> Outcome {
    let mut token = Token {
        header: Object::new(),
        claims: None,
        method: None,
        signature: Vec::new(),
        valid: false,
    };

    // ParseUnverified.
    let Some([header_seg, claims_seg, signature_seg]) = split_token(token_string) else {
        return Outcome {
            token: None,
            error: Some(JwtError::one(
                Sentinel::Malformed,
                "token contains an invalid number of segments",
            )),
        };
    };
    let header_bytes = match decode_segment(header_seg) {
        Ok(b) => b,
        Err(e) => {
            return Outcome {
                token: Some(token),
                error: Some(e.wrapped(Sentinel::Malformed, "could not base64 decode header")),
            };
        }
    };
    if let Err(err) = gojson::unmarshal_map(&header_bytes, &mut token.header) {
        // `encoding/json` errors wrap no jwt sentinel, so the set stays exactly `Malformed`.
        return Outcome {
            token: Some(token),
            error: Some(JwtError::one(
                Sentinel::Malformed,
                format!("could not JSON decode header: {err}"),
            )),
        };
    }

    // `token.Claims = claims`: from here on the map exists, even when decoding into it fails, so the
    // corpus can tell a half-filled claim set apart from a token that never got this far (`<nil>`).
    let mut claims = Object::new();
    let claims_bytes = match decode_segment(claims_seg) {
        Ok(b) => b,
        Err(e) => {
            token.claims = Some(claims);
            return Outcome {
                token: Some(token),
                error: Some(e.wrapped(Sentinel::Malformed, "could not base64 decode claim")),
            };
        }
    };
    if let Err(err) = gojson::unmarshal_map(&claims_bytes, &mut claims) {
        token.claims = Some(claims);
        return Outcome {
            token: Some(token),
            error: Some(JwtError::one(
                Sentinel::Malformed,
                format!("could not JSON decode claim: {err}"),
            )),
        };
    }
    token.claims = Some(claims);

    // Signing method: `token.Header["alg"].(string)` then the registry.
    let alg_name = token.header.get(b"alg").and_then(Value::as_str).map(<[u8]>::to_vec);
    let Some(name) = alg_name.as_deref() else {
        return Outcome {
            token: Some(token),
            error: Some(JwtError::one(
                Sentinel::Unverifiable,
                "signing method (alg) is unspecified",
            )),
        };
    };
    let Some(method) = algorithm(name) else {
        return Outcome {
            token: Some(token),
            error: Some(JwtError::one(
                Sentinel::Unverifiable,
                "signing method (alg) is unavailable",
            )),
        };
    };
    token.method = Some(method);

    // ParseWithClaims: `p.validMethods` is nil upstream, so that gate is skipped.
    let signature = match decode_segment(signature_seg) {
        Ok(b) => b,
        Err(e) => {
            return Outcome {
                token: Some(token),
                error: Some(e.wrapped(Sentinel::Malformed, "could not base64 decode signature")),
            };
        }
    };
    token.signature = signature;

    let key = match key_func(&method) {
        Ok(key) => key,
        Err(err) => {
            return Outcome {
                token: Some(token),
                error: Some(err.wrapped(Sentinel::Unverifiable, "error while executing keyfunc")),
            };
        }
    };

    // `text := strings.Join(parts[0:2], ".")` — the *raw* segments, newlines included, not the
    // re-encoded bytes. Verifying over the decoded payload would accept a different token than the
    // one that was sent.
    let signing_input = format!("{header_seg}.{claims_seg}");
    if let Err(err) = verify_hmac(&method, signing_input.as_bytes(), &token.signature, &key) {
        return Outcome {
            token: Some(token),
            error: Some(err.wrapped(Sentinel::SignatureInvalid, "")),
        };
    }

    // `claims` was moved into `token`, and `Validate` only reads it.
    let none = Object::new();
    if let Some(err) = validate(token.claims.as_ref().unwrap_or(&none), now_us, validation) {
        return Outcome {
            token: Some(token),
            error: Some(err.wrapped(Sentinel::InvalidClaims, "")),
        };
    }

    token.valid = true;
    Outcome {
        token: Some(token),
        error: None,
    }
}

/// The panel's keyFunc, as a value: `auth.go:304-307`.
///
/// The rejection error must carry **no** sentinel: `jwt.ErrSignatureInvalid` is a bare
/// `errors.New("signature is invalid")` from `hmac.go`, unrelated to `jwt.ErrTokenSignatureInvalid`,
/// so `alg:none` and `alg:RS256` reach only `Unverifiable` (from `newError("key is invalid",
/// ErrTokenUnverifiable, …)`). A port that returned a sentinel-bearing error here would report
/// `InvalidKey|Unverifiable` and turn the `alg-none` row red for a reason no test elsewhere covers.
pub fn hmac_keyfunc(secret: &[u8]) -> impl Fn(&Algorithm) -> Result<Vec<u8>, JwtError> + '_ {
    move |method| match method {
        Algorithm::Hmac { .. } => Ok(secret.to_vec()),
        _ => Err(JwtError::plain("signature is invalid")),
    }
}

/// `splitToken`: exactly two delimiters, three parts, and no fourth.
fn split_token(token: &str) -> Option<[&str; 3]> {
    let (header, remain) = token.split_once('.')?;
    let (claims, remain) = remain.split_once('.')?;
    // A third delimiter means more than three segments: rejected outright rather than silently
    // dropping the tail, which is the CVE-driven hardening in v5.2.x ("a" must return false).
    if remain.contains('.') {
        return None;
    }
    Some([header, claims, remain])
}

/// `Validator.Validate`, returning every sentinel `joinErrors` would have exposed.
fn validate(claims: &Object, now_us: i64, v: &Validation<'_>) -> Option<JwtError> {
    let leeway_us = i128::from(v.leeway_us);
    let mut joined = JwtError::default();
    let mut push = |sentinel: Sentinel, message: &str| {
        joined.sentinels.insert(sentinel);
        if !joined.message.is_empty() {
            joined.message.push_str(", ");
        }
        joined.message.push_str(message);
    };

    // verifyExpiresAt — always run; `require_exp` only decides whether a missing claim is fatal.
    match numeric_date(claims, b"exp") {
        Err(sentinel) => push(sentinel, "exp is invalid"),
        Ok(None) => {
            if v.require_exp {
                push(Sentinel::RequiredClaimMissing, "exp claim is required");
            }
        }
        Ok(Some(exp_us)) => {
            if !(i128::from(now_us) < exp_us + leeway_us) {
                push(Sentinel::Expired, "token is expired by too much");
            }
        }
    }

    // verifyNotBefore — never required upstream.
    match numeric_date(claims, b"nbf") {
        Err(sentinel) => push(sentinel, "nbf is invalid"),
        Ok(Some(nbf_us)) => {
            if !(i128::from(now_us) >= nbf_us - leeway_us) {
                push(Sentinel::NotValidYet, "token is not valid yet");
            }
        }
        Ok(None) => {}
    }

    // verifyIat is false for the panel, so `iat` is decoded but never compared.

    if let Some(expected) = v.expected_aud {
        match claim_strings(claims, b"aud") {
            Err(sentinel) => push(sentinel, "aud is invalid"),
            Ok(list) => {
                if list.is_empty() {
                    push(Sentinel::RequiredClaimMissing, "aud claim is required");
                } else {
                    let joined_strings: Vec<u8> = list.iter().flatten().copied().collect();
                    if joined_strings.is_empty() {
                        push(Sentinel::RequiredClaimMissing, "aud claim is required");
                    } else if !list.iter().any(|a| constant_time_eq(a, expected)) {
                        push(Sentinel::InvalidAudience, "token has invalid audience");
                    }
                }
            }
        }
    }

    if let Some(expected) = v.expected_iss {
        match parse_string(claims, b"iss") {
            Err(sentinel) => push(sentinel, "iss is invalid"),
            Ok(value) => {
                if value.is_empty() {
                    push(Sentinel::RequiredClaimMissing, "iss claim is required");
                } else if value != expected {
                    push(Sentinel::InvalidIssuer, "token has invalid issuer");
                }
            }
        }
    }

    // expectedSub is "" upstream → the check is disabled. `ClaimsValidator.Validate` does not apply
    // to MapClaims.
    if joined.sentinels.is_empty() {
        None
    } else {
        Some(joined)
    }
}

/// `MapClaims.parseNumericDate`: absent, or present as a `float64` of exactly zero, is `(nil, nil)`;
/// any other type is `ErrInvalidType`.
///
/// The `json.Number` arm of the original is unreachable here — `useJSONNumber` is off, so
/// `encoding/json` only ever puts `float64` in the map — which is why a *string* like
/// `"exp":"4000000000"` is `InvalidType` and not a date. A port that "helpfully" parses numeric
/// strings would mark `exp-string` and `nbf-string` valid.
fn numeric_date(claims: &Object, key: &[u8]) -> Result<Option<i128>, Sentinel> {
    match claims.get(key) {
        None => Ok(None),
        Some(Value::Number(f)) if f.value == 0.0 => Ok(None),
        Some(Value::Number(f)) => Ok(Some(numeric_date_us(f.value))),
        Some(_) => Err(Sentinel::InvalidType),
    }
}

/// `parseString`: absent is `""`; a non-string is `ErrInvalidType`. `null` is *not* absent, which is
/// why `{"iss":null}` is `InvalidType` while a missing `iss` is `RequiredClaimMissing`.
fn parse_string<'a>(claims: &'a Object, key: &[u8]) -> Result<&'a [u8], Sentinel> {
    match claims.get(key) {
        None => Ok(b""),
        Some(Value::Str(s)) => Ok(s),
        Some(_) => Err(Sentinel::InvalidType),
    }
}

/// `parseClaimsString`: a bare string becomes a one-element list, an array becomes the list if every
/// element is a string, and anything else (including `null` and a missing key) becomes the empty
/// list with no error.
fn claim_strings(claims: &Object, key: &[u8]) -> Result<Vec<Vec<u8>>, Sentinel> {
    match claims.get(key) {
        Some(Value::Str(s)) => Ok(vec![s.clone()]),
        Some(Value::Array(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::Str(s) => out.push(s.clone()),
                    _ => return Err(Sentinel::InvalidType),
                }
            }
            Ok(out)
        }
        _ => Ok(Vec::new()),
    }
}

/// `newNumericDateFromSeconds(f)` followed by `.Truncate(time.Second)`, as microseconds since the
/// Unix epoch. The `i128` nanosecond total is what lets `exp:1e300` — which becomes `i64::MIN`
/// seconds, i.e. year -292 billion — be represented at all instead of wrapping into the future.
fn numeric_date_us(f: f64) -> i128 {
    let (round, frac) = modf(f);
    let total_ns = i128::from(float_to_int64(round)) * NANOS_PER_SEC
        + i128::from(float_to_int64(frac * 1e9f64));
    // `time.Unix` normalises a negative nanosecond, and `Truncate` floors toward minus infinity:
    // `div_euclid` does both at once.
    total_ns.div_euclid(NANOS_PER_SEC) * MICROS_PER_SEC
}

/// `math.Modf`: the integral part with the sign of `f`, and the fractional remainder. `f - f.trunc()`
/// is exact for finite `f` because `trunc` and `f` agree above the mantissa.
fn modf(f: f64) -> (f64, f64) {
    (f.trunc(), f - f.trunc())
}

/// Go's `int64(f)` on amd64: NaN and any value outside `[-2^63, 2^63)` convert to
/// `-9223372036854775808`. Rust's `as` saturates to `i64::MAX`, which would turn an out-of-range
/// `exp` into a token that never expires.
pub fn float_to_int64(f: f64) -> i64 {
    const LIMIT: f64 = 9_223_372_036_854_775_808.0; // 2^63, exactly representable
    if f.is_nan() || f >= LIMIT || f < -LIMIT {
        return i64::MIN;
    }
    f as i64
}

/// `base64.RawURLEncoding.Strict().DecodeString`, i.e. `Parser.DecodeSegment` with
/// `WithStrictDecoding` and padding disallowed.
///
/// Three details carry weight: CR and LF are *ignored* inside a segment (so a token whose signature
/// ends in `\r\n` still verifies, which is how a CRLF-smuggled header can look like a live session),
/// `=` is not in the raw alphabet and is a hard error, and non-zero leftover bits in the final
/// character are an error. The error's payload is the byte offset, like `CorruptInputError`.
pub fn decode_segment(seg: &str) -> Result<Vec<u8>, JwtError> {
    let src = seg.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(src.len() / 4 * 3 + 3);
    let mut si = 0usize;
    loop {
        let mut dbuf = [0u8; 4];
        let mut dlen = 4usize;
        let mut j = 0usize;
        loop {
            if si == src.len() {
                match j {
                    // `return si, 0, nil`: the trailing whitespace/newline case, done.
                    0 => return Ok(out),
                    // One dangling character cannot encode anything.
                    1 => return Err(corrupt(si - 1)),
                    _ => {
                        dlen = j;
                        break;
                    }
                }
            }
            if j == 4 {
                break;
            }
            let c = src[si];
            si += 1;
            if let Some(v) = decode_char(c) {
                dbuf[j] = v;
                j += 1;
            } else if c == b'\n' || c == b'\r' {
                // The decoder filters newlines; `j` does not advance.
                continue;
            } else {
                return Err(corrupt(si - 1));
            }
        }
        let val = u32::from(dbuf[0]) << 18
            | u32::from(dbuf[1]) << 12
            | u32::from(dbuf[2]) << 6
            | u32::from(dbuf[3]);
        let b0 = ((val >> 16) & 0xFF) as u8;
        let b1 = ((val >> 8) & 0xFF) as u8;
        let b2 = (val & 0xFF) as u8;
        match dlen {
            4 => {
                out.push(b0);
                out.push(b1);
                out.push(b2);
            }
            3 => {
                out.push(b0);
                out.push(b1);
                // 2 leftover bits sit in `b2`; strict decoding requires them to be zero.
                if b2 != 0 {
                    return Err(corrupt(si - 1));
                }
            }
            _ => {
                out.push(b0);
                // 4 leftover bits, split across `b1`.
                if b1 != 0 || b2 != 0 {
                    return Err(corrupt(si - 2));
                }
            }
        }
    }
}

fn corrupt(offset: usize) -> JwtError {
    JwtError::one(
        Sentinel::Malformed,
        &format!("illegal base64 data at input byte {offset}"),
    )
}

fn decode_char(c: u8) -> Option<u8> {
    let v = match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'-' => 62,
        b'_' => 63,
        _ => return None,
    };
    Some(v)
}

/// `token.Method.Verify` for the HMAC family, and the `ErrTokenUnverifiable` path for
/// `alg:none` — which the panel never reaches because the keyFunc rejects first, but which belongs
/// here so `Verify` alone is still faithful.
fn verify_hmac(
    method: &Algorithm, signing_input: &[u8], signature: &[u8], key: &[u8],
) -> Result<(), JwtError> {
    let digest = match method {
        Algorithm::Hmac { bits: 256 } => hmac_sha256(key, signing_input),
        Algorithm::Hmac { bits: 384 } => hmac_sha384(key, signing_input),
        Algorithm::Hmac { bits: 512 } => hmac_sha512(key, signing_input),
        Algorithm::Hmac { bits } => {
            // `SigningMethodHMAC.Verify` checks `Hash.Available()` first. Unreachable through
            // [`algorithm`], which only ever builds 256/384/512, but the arm has to exist and this
            // is the error Go would produce.
            return Err(JwtError::one(
                Sentinel::HashUnavailable,
                &format!("hash for HS{bits} is unavailable"),
            ));
        }
        Algorithm::None => {
            // `signingMethodNone.Verify` with a `[]byte` key: the magic constant is absent.
            return Err(JwtError::one(
                Sentinel::Unverifiable,
                "'none' signature type is not allowed",
            ));
        }
        Algorithm::Unsupported => {
            return Err(JwtError::one(
                Sentinel::InvalidKeyType,
                "verify expects a key of the algorithm's type",
            ));
        }
    };
    if !constant_time_eq(signature, &digest) {
        // `ErrSignatureInvalid` from hmac.go — a plain error, not `ErrTokenSignatureInvalid`. The
        // caller adds the latter; nothing here may.
        return Err(JwtError::plain("signature is invalid"));
    }
    Ok(())
}

/// `hmac.Equal`: equal length and equal bytes, without leaking position through timing.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut acc = 0u8;
    for (x, y) in a.iter().zip(b) {
        acc |= x ^ y;
    }
    acc == 0
}

/// HMAC-SHA2 over `sha2`, matching Go's `crypto/hmac` byte for byte.
///
/// Written out rather than pulled from a crate for two reasons: the offline registry has no `hmac`
/// crate, and Go's construction is exactly this — pad or hash the key to the block size, then two
/// passes with the 0x36/0x5c pads. `crypto/hmac` is ~60 lines of the same, including the
/// "hash the key if it is longer than the block" rule, which matters here because JWT secrets in the
/// wild are routinely longer than 64 bytes. The hash itself is still `sha2`'s, which is the part
/// worth not hand-writing.
fn hmac<H>(key: &[u8], message: &[u8]) -> Vec<u8>
where
    // `digest` re-exports `crypto_common`, which is where `BlockSizeUser` lives; `sha2::Digest`
    // itself has no block-size accessor, and the pad length must be the *block* size (64 for
    // SHA-256, 128 for SHA-384/512), not the output size.
    H: sha2::Digest + sha2::digest::crypto_common::BlockSizeUser,
{
    let block = H::block_size();
    let mut padded = if key.len() > block {
        <H as sha2::Digest>::new().chain_update(key).finalize().to_vec()
    } else {
        key.to_vec()
    };
    padded.resize(block, 0);
    let inner: Vec<u8> = padded.iter().map(|b| b ^ 0x36).collect();
    let outer: Vec<u8> = padded.iter().map(|b| b ^ 0x5c).collect();
    let inner_hash = <H as sha2::Digest>::new()
        .chain_update(&inner)
        .chain_update(message)
        .finalize()
        .to_vec();
    <H as sha2::Digest>::new()
        .chain_update(&outer)
        .chain_update(&inner_hash)
        .finalize()
        .to_vec()
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> Vec<u8> {
    hmac::<sha2::Sha256>(key, message)
}

fn hmac_sha384(key: &[u8], message: &[u8]) -> Vec<u8> {
    hmac::<sha2::Sha384>(key, message)
}

fn hmac_sha512(key: &[u8], message: &[u8]) -> Vec<u8> {
    hmac::<sha2::Sha512>(key, message)
}
