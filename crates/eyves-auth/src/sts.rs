// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/sts/sts.go` lines 139-163, 179-238, 266-287 and
// 336-351, plus the parts of Go 1.26.11 `encoding/json` that a *struct* target depends on and that
// `gojson` deliberately leaves out: case-folded field names, repeated-key assignment, `errorContext`
// paths and the `Unmarshal`-then-loop order of `parseTrustPolicy`. Apache-2.0. See NOTICE.

//! The AWS-STS-shaped identity logic of `internal/sts`, with the database left behind.
//!
//! Three questions are answerable without a row, a secret or a clock, and all three of their
//! answers reach a client:
//!
//! - [`parse_role_arn`] and [`get_caller_identity`] — ARN grammar and identity projection.
//! - [`validate_trust_policy`] and [`evaluate_trust_policy`] — whether a role may be assumed at all.
//! - [`session_token_json`] / [`generate_session_token`] — the exact bytes that become the
//!   `SessionToken` string, which upstream stores in `sts_sessions` and echoes back to the caller.
//!
//! The rest of the package is deliberately absent. `AssumeRole` needs `config.ListIAMRoles`,
//! `config.CreateSTSSession` and `config.EncryptNodeToken`; `ValidateTemporaryCredentials` needs the
//! same plus `crypto/rand`, and `generateTemporaryCredentials` / `generateSessionID` need a CSPRNG.
//! Those belong to the handler card, not here. The one pure-arithmetic piece of it that a Rust
//! caller could silently "improve" is the duration clamp, recorded under
//! *The clamp `AssumeRole` will need* at the end of this doc block.
//!
//! # The clamp `AssumeRole` will need
//!
//! `AssumeRole` (`sts.go:73-86`) does four things to `DurationSeconds`, in this order: `0` becomes
//! 3600, then `< 900` becomes 900, then it is capped at `role.MaxSessionDuration`, then at 43200.
//! Because the role cap is applied *before* the 12-hour ceiling, a role whose `MaxSessionDuration`
//! is 0 — which is what every row predating that column holds — clamps every request to 0 seconds,
//! and `time.Now().Add(0)` hands back an already-expired credential. That is upstream behaviour and
//! the handler port must reproduce it, not "fix" it: silently issuing 12-hour credentials for those
//! rows is a privilege change, and refusing them is a compatibility break. It is left unimplemented
//! here because the value comes from a database row, and this crate does not read rows.
//!
//! # Why the error text is part of the port
//!
//! `api/sts.go:HandleSTSAssumeRole` and `api/iam.go:158` write `err.Error()` straight into a 400
//! body. So "what Go says" is wire-visible protocol, not a log line: `trust statement requires
//! Effect, sts:AssumeRole and nonempty Principal.AWS` and
//! `principal %s is not allowed to assume this role` are asserted verbatim by `sts_trust.csv`, and
//! the wrapped `parse trust policy failed: %w` carries `encoding/json`'s own
//! `json: cannot unmarshal … into Go struct field …` sentence — including the *anonymous struct's*
//! spelling, whose `reflect.Type.Name()` is the empty string, which is why the corpus contains paths
//! that begin with a dot (`.Statement.Effect`).

use std::fmt;

use crate::gojson::{self, Value, kind_name};
use crate::session::trim_space;

/// `reflect.TypeOf(trustPolicy.Statement).String()` — the `Type:` of a mismatch at `Statement`.
const STATEMENT_SLICE_TYPE: &str = concat!(
    "[]struct { Effect string \"json:\\\"Effect\\\"\"; ",
    "Principal struct { AWS string \"json:\\\"AWS\\\"\" } \"json:\\\"Principal\\\"\"; ",
    "Action string \"json:\\\"Action\\\"\"; ",
    "Condition json.RawMessage \"json:\\\"Condition\\\"\" }",
);

/// The element type: the same text without the leading `[]`, as `array()` reports it when a
/// statement element is not an object.
const STATEMENT_TYPE: &str = concat!(
    "struct { Effect string \"json:\\\"Effect\\\"\"; ",
    "Principal struct { AWS string \"json:\\\"AWS\\\"\" } \"json:\\\"Principal\\\"\"; ",
    "Action string \"json:\\\"Action\\\"\"; ",
    "Condition json.RawMessage \"json:\\\"Condition\\\"\" }",
);

/// `reflect.TypeOf(Statement[0].Principal).String()`.
const PRINCIPAL_TYPE: &str = "struct { AWS string \"json:\\\"AWS\\\"\" }";

/// `reflect.TypeOf(trustPolicy{}).Name()`, which `addErrorContext` puts in front of a top-level path.
const TRUST_POLICY: &str = "trustPolicy";

/// The Go field names, as they appear in an `UnmarshalTypeError.Field`. `array()` and
/// `literalStore()` never add an array index, so every path here is a fixed prefix of one of these.
const PATH_STATEMENT: [&str; 1] = ["Statement"];
const PATH_EFFECT: [&str; 2] = ["Statement", "Effect"];
const PATH_ACTION: [&str; 2] = ["Statement", "Action"];
const PATH_PRINCIPAL: [&str; 2] = ["Statement", "Principal"];
const PATH_PRINCIPAL_AWS: [&str; 3] = ["Statement", "Principal", "AWS"];

const ALLOW: &[u8] = b"Allow";
const DENY: &[u8] = b"Deny";
const ACTION_ASSUME_ROLE: &[u8] = b"sts:AssumeRole";
const WILDCARD: &[u8] = b"*";

/// A failure whose text is the protocol.
///
/// Go builds these with `fmt.Errorf` and no `%w` past the JSON layer, so there is no error *tree*
/// to preserve — one string is the faithful representation, and it is the only thing the handler
/// needs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StsError {
    message: String,
}

impl StsError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// The exact `err.Error()` text upstream produces, which `api/sts.go` puts in the response body.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for StsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for StsError {}

/// `parseRoleArn` (`sts.go:142-163`).
///
/// Returns `(accountID, roleName)`. Note what the port has to keep rather than tidy: `strings.Split`
/// counts segments *before* anything is validated, so a six-segment string reports `got 6` and never
/// reaches the service check; and every failure path is `return "", "", err` even after `accountID`
/// has been assigned, so a caller cannot salvage the account from a bad resource part. No
/// `TrimSpace` is applied anywhere — `eyves:iam:: acct:role/x` names the account `" acct"`.
pub fn parse_role_arn(arn: &str) -> Result<(String, String), StsError> {
    let parts = split_colon(arn.as_bytes());
    if parts.len() != 5 {
        return Err(StsError::new(format!(
            "invalid ARN format: expected 5 segments, got {}",
            parts.len()
        )));
    }
    if parts[0] != b"eyves" || parts[1] != b"iam" {
        let (head, tail) = (String::from_utf8_lossy(parts[0]), String::from_utf8_lossy(parts[1]));
        return Err(StsError::new(format!("invalid ARN service: {head}:{tail}")));
    }
    let account_id = parts[3];
    if account_id.is_empty() {
        return Err(StsError::new("invalid ARN: account id is empty"));
    }
    let role_part = parts[4];
    if !role_part.starts_with(b"role/") {
        return Err(StsError::new(format!(
            "invalid ARN resource: {}",
            String::from_utf8_lossy(role_part)
        )));
    }
    let role_name = &role_part[b"role/".len()..];
    if role_name.is_empty() {
        return Err(StsError::new("invalid ARN: role name is empty"));
    }
    Ok((lossy(account_id), lossy(role_name)))
}

/// The three strings `GetCallerIdentity` (`sts.go:336-351`) returns.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallerIdentity {
    /// `parts[3]`, but only when the stored ARN has exactly five segments — otherwise the empty
    /// string, with no error to say why.
    pub account: String,
    /// `role_arn + "/" + session_name`, verbatim: a session name containing `/` or a newline is
    /// pasted straight in, and this is what `sts:AssumedRole` subjects are matched on later.
    pub arn: String,
    /// `session_id + ":" + session_name`.
    pub principal_id: String,
}

/// `GetCallerIdentity` (`sts.go:336-351`), with the session reduced to the three fields it reads.
pub fn get_caller_identity(role_arn: &str, session_name: &str, id: &str) -> CallerIdentity {
    let parts = split_colon(role_arn.as_bytes());
    let account = if parts.len() == 5 {
        lossy(parts[3])
    } else {
        String::new()
    };
    CallerIdentity {
        account,
        arn: format!("{role_arn}/{session_name}"),
        principal_id: format!("{id}:{session_name}"),
    }
}

/// `ValidateTrustPolicy` (`sts.go:209-212`): parse and structural check only, no principal.
///
/// Reached from the role create/update handlers, so this is the text an operator sees when a trust
/// policy will not load.
pub fn validate_trust_policy(document: &str) -> Result<(), StsError> {
    parse_trust_policy(document).map(|_| ())
}

/// `evaluateTrustPolicy` (`sts.go:214-238`).
///
/// Statements are walked in document order. A matching `Deny` aborts immediately — including when a
/// later `Allow` would also match — while a matching `Allow` only sets a flag, so
/// `[{Deny,*},{Allow,acct:root}]` and `[{Allow,acct:root},{Deny,*}]` both deny.
///
/// `Principal.AWS` is matched three ways: the literal `"*"`, exact byte equality, or an *account
/// grant*. The third is narrow and easy to get wrong: it needs the value to split into *exactly*
/// four colon-separated segments with `parts[0] == "eyves"`, `parts[1] == "iam"` and
/// `parts[3] != ""` (`sts.go:224`), and the test is then `HasPrefix(caller, value + ":")` — the
/// value itself plus a colon, with `parts[2]` never inspected. So `eyves:iam::acct` grants every
/// principal under that account (including `eyves:iam::acct:root ` with a trailing space), while the
/// five-segment `eyves:iam::acct:root` grants only that exact string, `eyves:iam:cn-north:acct`
/// grants `eyves:iam:cn-north:acct:root` as if a region were an account slot, and `eyves:iam::`,
/// `aws:iam::acct` and `eyves:sts::acct` grant nothing. `sts_trust.csv` pins all of it.
pub fn evaluate_trust_policy(document: &str, principal_arn: &str) -> Result<(), StsError> {
    let policy = parse_trust_policy(document)?;
    let arn = principal_arn.as_bytes();
    let mut allowed = false;
    for statement in &policy {
        let principal = statement.principal_aws.as_slice();
        let account = split_colon(principal);
        let mut matches = principal == WILDCARD || principal == arn;
        if account.len() == 4
            && account[0] == b"eyves"
            && account[1] == b"iam"
            && !account[3].is_empty()
        {
            matches |= has_colon_prefix(arn, principal);
        }
        if matches {
            if statement.effect == DENY {
                return Err(StsError::new("principal explicitly denied"));
            }
            allowed = true;
        }
    }
    if allowed {
        return Ok(());
    }
    Err(StsError::new(format!(
        "principal {principal_arn} is not allowed to assume this role"
    )))
}

/// `parseTrustPolicy` (`sts.go:190-207`).
///
/// The order is load-bearing and is *not* the order a Rust reader would write:
///
/// 1. `TrimSpace(document)` must start with `{`, or the error is `trust policy must be a JSON
///    object` — before the document is parsed, so `[{"Statement":…}]` never reaches the decoder.
/// 2. `json.Unmarshal` into the `trustPolicy` struct. A syntax error (including the 10000-container
///    depth cap) and a type error both become `parse trust policy failed: %w`.
/// 3. Only then the per-statement loop, which checks `Condition` before the Effect/Action/Principal
///    triple, per statement, so a document whose *second* statement carries a condition is rejected
///    even though its first statement already failed the triple — and vice versa.
fn parse_trust_policy(document: &str) -> Result<Vec<Statement>, StsError> {
    if !trim_space(document.as_bytes()).starts_with(b"{") {
        return Err(StsError::new("trust policy must be a JSON object"));
    }

    let root = match gojson::parse_for_struct(document.as_bytes()) {
        Ok(value) => value,
        Err(error) => {
            return Err(StsError::new(format!("parse trust policy failed: {error}")));
        }
    };

    let mut decoder = Decoder::default();
    let statements = decoder.trust_policy(&root);
    if let Some(message) = decoder.first_error {
        // `UnmarshalTypeError.Error()` is the only Go error type here that carries its own `json: `
        // prefix; `*SyntaxError` never reaches this arm because `parse_for_struct` returns those.
        return Err(StsError::new(format!(
            "parse trust policy failed: json: {message}"
        )));
    }

    for statement in &statements {
        if statement.condition {
            return Err(StsError::new("trust policy conditions are not supported"));
        }
        if !(statement.effect == ALLOW || statement.effect == DENY)
            || statement.action != ACTION_ASSUME_ROLE
            || trim_space(&statement.principal_aws).is_empty()
        {
            return Err(StsError::new(
                "trust statement requires Effect, sts:AssumeRole and nonempty Principal.AWS",
            ));
        }
    }
    Ok(statements)
}

/// One decoded element of `Statement` — the anonymous struct at `sts.go:180-187`.
///
/// Fields keep the *last assignment*, not the last occurrence, because that is what Go's `object()`
/// does to a struct: it resolves each key to the same field slot and writes it. Absent keys are
/// untouched (`null` into a struct or string is explicitly ignored by `literalStore`), which is why
/// `{"Statement":[{full},{}]}` still has a principal.
#[derive(Clone, Default, Eq, PartialEq)]
struct Statement {
    effect: Vec<u8>,
    action: Vec<u8>,
    principal_aws: Vec<u8>,
    /// `Condition != nil`, i.e. *the key appeared at all*. `json.RawMessage` implements
    /// `Unmarshaler`, so every value — including a literal `null` — is handed to
    /// `RawMessage.UnmarshalJSON`, which stores the bytes rather than failing or clearing.
    condition: bool,
}

/// The decoder's `errorContext` + `savedError` pair, as two plain fields.
#[derive(Default)]
struct Decoder {
    /// Go keeps only the *first* `UnmarshalTypeError` and keeps decoding past it, so the statement
    /// vector may be partially filled even though the caller only sees this message.
    first_error: Option<String>,
}

impl Decoder {
    /// The top-level object. `trustPolicy` has exactly one field, so every other key is skipped by
    /// `object()` with an invalid target value — `d.skip()`, no depth recursion, no error.
    fn trust_policy(&mut self, root: &Value) -> Vec<Statement> {
        let mut statements: Vec<Statement> = Vec::new();
        // `parse_trust_policy` has already rejected anything not starting with `{`, and the scanner
        // cannot return a non-object for one, so the fall-through is unreachable rather than a
        // swallowed case.
        if let Value::Object(members) = root {
            for (key, value) in members.iter() {
                if fold_matches(key, b"Statement") {
                    self.statements(&mut statements, value);
                }
            }
        }
        statements
    }

    /// `array()` decoding into `v reflect.Value` of kind Slice.
    fn statements(&mut self, slot: &mut Vec<Statement>, value: &Value) {
        match value {
            // `literalStore` case 'n': Slice is set to its zero value.
            Value::Null => slot.clear(),
            Value::Array(items) => {
                // Go grows the slice one element at a time and then `d.value(v.Index(i))` *into*
                // whatever is already there, so a repeated `Statement` key merges positionally and
                // finally truncates: `[A,B]` followed by `[C]` yields `[C∪A]`, not `[C]`. An empty
                // array takes `MakeSlice(0,0)`, which is also "no statements".
                for (index, item) in items.iter().enumerate() {
                    if index < slot.len() {
                        self.statement(&mut slot[index], item);
                    } else {
                        let mut fresh = Statement::default();
                        self.statement(&mut fresh, item);
                        slot.push(fresh);
                    }
                }
                slot.truncate(items.len());
            }
            other => self.save(TRUST_POLICY, &PATH_STATEMENT, other, STATEMENT_SLICE_TYPE),
        }
    }

    /// One element of the `Statement` slice, decoded into `slot`.
    fn statement(&mut self, slot: &mut Statement, value: &Value) {
        match value {
            // A struct is not in `literalStore`'s null-zeroing set, so `[null]` leaves the element
            // exactly as `SetLen` made it.
            Value::Null => {}
            Value::Object(members) => {
                for (key, value) in members.iter() {
                    if fold_matches(key, b"Effect") {
                        self.string(&mut slot.effect, value, &PATH_EFFECT);
                    } else if fold_matches(key, b"Action") {
                        self.string(&mut slot.action, value, &PATH_ACTION);
                    } else if fold_matches(key, b"Principal") {
                        self.principal(&mut slot.principal_aws, value);
                    } else if fold_matches(key, b"Condition") {
                        slot.condition = true;
                    }
                }
            }
            // The enclosing `object(trustPolicy)` context is still live: array elements push nothing
            // onto the field stack, so this reads `trustPolicy.Statement of type struct { … }`.
            other => self.save(TRUST_POLICY, &PATH_STATEMENT, other, STATEMENT_TYPE),
        }
    }

    fn principal(&mut self, slot: &mut Vec<u8>, value: &Value) {
        match value {
            Value::Null => {}
            Value::Object(members) => {
                for (key, value) in members.iter() {
                    if fold_matches(key, b"AWS") {
                        self.string(slot, value, &PATH_PRINCIPAL_AWS);
                    }
                }
            }
            // `object()` was entered by the anonymous statement struct, whose `Name()` is "".
            other => self.save("", &PATH_PRINCIPAL, other, PRINCIPAL_TYPE),
        }
    }

    /// `literalStore` into a `string` field.
    fn string(&mut self, slot: &mut Vec<u8>, value: &Value, path: &[&'static str]) {
        match value {
            Value::Str(text) => *slot = text.clone(),
            // "otherwise, ignore null for primitives/string" — the previous value survives.
            Value::Null => {}
            // Every anonymous-struct field error is reported with an empty `Struct`, which is what
            // produces the leading dot in `.Statement.Effect`.
            other => self.save("", path, other, "string"),
        }
    }

    /// `d.saveError(d.addErrorContext(&UnmarshalTypeError{…}))`, first write wins.
    fn save(&mut self, owner: &str, path: &[&str], value: &Value, go_type: &str) {
        if self.first_error.is_some() {
            return;
        }
        self.first_error = Some(format!(
            "cannot unmarshal {} into Go struct field {owner}.{} of type {go_type}",
            kind_name(value),
            path.join(".")
        ));
    }
}

/// Go's `foldName` / `byFoldedName` lookup, restricted to what can actually match an ASCII field
/// name.
///
/// `object()` tries `byExactName[key]` and then `byFoldedName[string(foldName(key))]`. `foldRune`
/// walks `unicode.SimpleFold` to the bottom of each orbit, and an exhaustive sweep of every code
/// point from U+0080 to U+10FFFF against the six field names used above yields exactly two non-ASCII
/// sequences that fold into ASCII: U+017F (LATIN SMALL LETTER LONG S, the bytes C5 BF) folds
/// to `S`, and U+212A (KELVIN SIGN, the bytes E2 84 AA) folds to `K`. Every other multi-byte rune
/// folds to a non-ASCII rune and therefore cannot equal an ASCII byte, which is what makes the
/// early `return false` below complete rather than an approximation. U+0131 (dotless i) is *not*
/// in that set — simple folding excludes it — so `actıon` does not match `Action`. All
/// three cases are pinned by `sts_trust.csv`: the long-s key *is* a `Statement`, the dotless-i keys
/// are not, and a kelvin-prefixed `Statement` is not one either, because no field of `trustPolicy`
/// is spelled with a K — which is the only way the K branch below is observable at all.
pub(crate) fn fold_matches(key: &[u8], name: &[u8]) -> bool {
    let mut at = 0usize;
    let mut i = 0usize;
    while i < key.len() {
        let c = key[i];
        if c < 0x80 {
            let folded = ascii_upper(c);
            if name.get(at).map(|&w| ascii_upper(w)) != Some(folded) {
                return false;
            }
            at += 1;
            i += 1;
            continue;
        }
        if c == 0xC5 && key.get(i + 1) == Some(&0xBF) {
            if name.get(at).map(|&w| ascii_upper(w)) != Some(b'S') {
                return false;
            }
            at += 1;
            i += 2;
            continue;
        }
        if c == 0xE2 && key.get(i + 1) == Some(&0x84) && key.get(i + 2) == Some(&0xAA) {
            if name.get(at).map(|&w| ascii_upper(w)) != Some(b'K') {
                return false;
            }
            at += 1;
            i += 3;
            continue;
        }
        return false;
    }
    at == name.len()
}

/// `foldRune` for the ASCII range: `'a'..='z'` moves down to its uppercase partner and nothing else
/// changes, which is what `appendFoldedName` does before it ever reaches the Unicode branch.
fn ascii_upper(c: u8) -> u8 {
    if c.is_ascii_lowercase() { c - 32 } else { c }
}

/// `strings.Split(s, ":")`, on bytes: `n` separators always yield `n + 1` fields, and the empty
/// string yields one empty field.
fn split_colon(s: &[u8]) -> Vec<&[u8]> {
    let mut parts = Vec::with_capacity(6);
    let mut start = 0usize;
    for (index, &c) in s.iter().enumerate() {
        if c == b':' {
            parts.push(&s[start..index]);
            start = index + 1;
        }
    }
    parts.push(&s[start..]);
    parts
}

/// `strings.HasPrefix(s, p+":")` without building `p+":"`.
fn has_colon_prefix(s: &[u8], p: &[u8]) -> bool {
    s.len() > p.len() && s[..p.len()] == *p && s[p.len()] == b':'
}

/// `string(b)` for a Go error message. UTF-8 input cannot produce anything else; the lossy step only
/// keeps the port honest about what Go would do with invalid bytes.
fn lossy(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// The session-token body: what `json.Marshal(map[string]interface{})` writes before base64.
///
/// Two Go behaviours are baked into the byte layout and neither is a detail:
///
/// - **Keys are in sorted order**, because the value is a `map[string]interface{}`: `expiration`,
///   `issued_at`, `policy`, `principal_arn`, `role_arn`, `session_name`. A Rust `HashMap` or a
///   struct with declaration order would emit different bytes, and a session token is compared by
///   `subtle.ConstantTimeCompare` against the stored one.
/// - **`<`, `>`, `&` become `\u003c`, `\u003e`, `\u0026`**, because `Marshal` escapes HTML, and
///   U+2028/U+2029 become `\u2028`/`\u2029`. `0x7f` is left alone.
///
/// `expiration_unix` and `issued_at_unix` are the two `time.Unix()` values; Go stores them as `int64`
/// through `strconv.AppendInt`, so they are plain decimal with no quotes.
pub fn session_token_json(
    principal_arn: &str,
    role_arn: &str,
    session_name: &str,
    policy: &str,
    expiration_unix: i64,
    issued_at_unix: i64,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(principal_arn.len() + role_arn.len() + session_name.len() + policy.len() + 128);
    out.push(b'{');
    out.extend_from_slice(b"\"expiration\":");
    append_int(&mut out, expiration_unix);
    out.extend_from_slice(b",\"issued_at\":");
    append_int(&mut out, issued_at_unix);
    out.extend_from_slice(b",\"policy\":");
    gojson::append_json_string(&mut out, policy.as_bytes(), true);
    out.extend_from_slice(b",\"principal_arn\":");
    gojson::append_json_string(&mut out, principal_arn.as_bytes(), true);
    out.extend_from_slice(b",\"role_arn\":");
    gojson::append_json_string(&mut out, role_arn.as_bytes(), true);
    out.extend_from_slice(b",\"session_name\":");
    gojson::append_json_string(&mut out, session_name.as_bytes(), true);
    out.push(b'}');
    out
}

/// `generateSessionToken` (`sts.go:266-287`): the body above, base64-std encoded.
///
/// No error is returned because no error is possible — the map holds only `string` and `int64`
/// values, so `json.Marshal` cannot fail, and Go's `return "", err` arm is dead code. `AssumeRole`
/// still wraps it as `generate session token failed: %w`, which the Rust handler should likewise
/// treat as unreachable rather than invent a failure for.
pub fn generate_session_token(
    principal_arn: &str,
    role_arn: &str,
    session_name: &str,
    policy: &str,
    expiration_unix: i64,
    issued_at_unix: i64,
) -> String {
    crate::gob64::std_encode(&session_token_json(
        principal_arn,
        role_arn,
        session_name,
        policy,
        expiration_unix,
        issued_at_unix,
    ))
}

/// `strconv.AppendInt` for the two Unix timestamps.
fn append_int(out: &mut Vec<u8>, value: i64) {
    out.extend_from_slice(eyves_core::gostr::itoa(value).as_bytes());
}


