// SPDX-License-Identifier: Apache-2.0
//
// Differential contract test for eyves-auth (RS-06).
//
// Upstream provenance: EyvesCloud v3.6.37+db49fdb `backend/internal/config/origins.go`,
// `backend/internal/api/session_cookie.go` (Apache-2.0). See NOTICE.

//! RS-06 — the origin / CSRF / session-cookie surface (plus the JWT and claims layers of RS-06b and
//! the rbac / apiratelimit primitives of RS-06c), replayed against upstream.
//!
//! EyvesCloud ships **no tests at all** for `origins.go`:
//!
//! ```text
//! $ grep -rln "NormalizeAllowedOrigin\|IsOriginAllowed" --include=*_test.go internal/
//! (no output)
//! ```
//!
//! That file nonetheless decides CORS (`server.go:77,88`), the WebSocket handshake
//! (`websocket.go:19`) and the cookie CSRF guard (`session_cookie.go:182,189`). There is no
//! upstream test table to copy, and hand-written expectations would only encode *my* reading of
//! Go. `session_cookie.go` is covered a little — `internal/api/security_fixes_test.go:110-212`
//! asserts the HttpOnly/SameSite/Secure/MaxAge attributes and five CSRF verdicts, and
//! `ratelimit_hardening_test.go` locks that the v2 tree calls the guard — so those assertions are
//! replayed as-is in [`upstream_security_fixes_cases_still_hold`]. Everything else below is a
//! replay against the Go oracle, and every expectation was *computed*, not written.
//!
//! The fixtures under this directory are the output of the **real upstream functions**, replayed
//! over a hand-selected input set:
//!
//! * `/tmp/eyves-impl/refbackend` is a copy of `backend/` with one added test file per package
//!   (`internal/config/rustoracle_test.go`, `internal/api/rustoracle_test.go`,
//!   `internal/api/rustjwt_test.go` for the JWT layer, `internal/api/rustrbac_test.go` for the
//!   permission engine, `internal/apiratelimit/rustoracle_test.go` for the limiter,
//!   `internal/sts/rustoracle_test.go` for the ARN / trust-policy / session-token primitives,
//!   `internal/kms/rustoracle_test.go` for the envelope format and its base64 layer and
//!   `internal/license/rustoracle_test.go` for the licence envelope, the machine fingerprint and the
//!   expiry rules).
//!   Those harnesses
//!   call the unexported originals directly and run under
//!   `GOTOOLCHAIN=go1.26.11` — the toolchain `backend/go.mod:3` names. Re-run them to check the
//!   corpus (`go test -run TestReal ./internal/config/ ./internal/api/`) or to rewrite it
//!   (add `EYVES_RS_GENERATE=1`); inputs come from the committed files, so regeneration cannot
//!   lose coverage.
//! * `/tmp/eyves-impl/tools/auth_ref/main.go` holds a verbatim transcription and is used only
//!   where the real code has no injection point: the `revokeSession`/`sessionRevoked` state
//!   machine, whose clock and shared store are package globals reading `time.Now()`.
//!
//! This replaced an earlier corpus generated solely by the transcription, which had been compiled
//! with the go1.22.5 in `/usr/local/go` while `go.mod` names 1.26.11. That was wrong in a
//! security-relevant way: 1.25/1.26 `net/url` tightened host parsing, so 5 rows of
//! `origin_norm.csv` and 16 rows of `origin_allow.csv` changed verdict — and they changed in the
//! dangerous direction. The 1.22.5 oracle parsed `https://a.com::80` and `https://a.com:80:90`
//! successfully (`Host = "a.com::80"`), so `isSameRequestOrigin` said *same origin* against
//! `Host: a.com` and `IsOriginAllowed` returned true with an empty allowlist. 1.26.11 rejects both
//! at `url.Parse`, so the answer is now false. A port pinned to the stale corpus would have been
//! more permissive than the Go panel it replaces.
//!
//! | fixture | rows | what Go produced |
//! |---|---|---|
//! | `origin_norm.csv` | 156 | `url.Parse` fields, `Hostname`/`Port`, `NormalizeAllowedOrigin`, `normalizeOriginHostPort` |
//! | `origin_allow.csv` | 3744 | `isSameRequestOrigin` + `IsOriginAllowed`, 156 origins × 24 request hosts, each row carrying a 10-bit allowlist mask |
//! | `allowlists.csv` | 14 | the allowlist fixture itself (so both sides read the same data) |
//! | `host_norm.csv` | 60 | `normalizeHostOnly`, `isLoopbackHost` |
//! | `list_norm.csv` | 16 | `NormalizeAllowedOrigins` |
//! | `cookie_corpus.csv` | 30 | `http.SetCookie` output bytes for login/logout |
//! | `csrf_corpus.csv` | 520 | `cookieAuthRequest` + `cookieCSRFGuard`, 52 requests × 10 allowlists |
//! | `revkey_corpus.csv` | 9 | `sessionRevocationKey` |
//! | `revocation_corpus.csv` | 29 | the revocation state machine (from the transcription — see above) |
//! | `jwt_parse.csv` | 160 | `jwt.Parse` per token: `valid`, the `errors.Is` sentinel set, and the decoded claim map |
//! | `policy_tokens.csv` | 96 | 32 hand-built signed tokens × 3 revocation modes (the matrix's input) |
//! | `claims_matrix.csv` | 1600 | `validatedSessionClaims`, 32 tokens × 17 scenarios × 2 `allowEnrollment` × revocation mode |
//! | `scenarios.csv` | 17 | one `Snapshot` per row: JWT secret bytes + `AdminTokenVersion` |
//! | `scenario_subs.csv` | 10 | the `SubUsers` rows of those snapshots, in order |
//! | `scenario_admins.csv` | 5 | the `Admins` rows of those snapshots, in order |
//! | `rbac_roles.csv` | 43 | `BuiltinRoles`, `AllPermissions` in order, `AdminConsoleRole` for six ids |
//! | `rbac_perm.csv` | 988 | `Role.HasPermission`, 19 granted sets × 52 permission points |
//! | `rbac_lookup.csv` | 94 | `AdminConsoleRole` + `MigrateLegacyRole` over 47 role strings |
//! | `rbac_authorize.csv` | 45 | `Engine` scripts: setup trace (incl. error text), allow, Source, Reason |
//! | `ratelimit_corpus.csv` | 30 | `apiratelimit` scripts on a virtual clock: verdict trace + bucket count |
//! | `sts_arn.csv` | 45 | `parseRoleArn`: the returned account/role pair, or the verbatim 400 text |
//! | `sts_identity.csv` | 14 | `GetCallerIdentity`: account, projected ARN, principal id |
//! | `sts_token.csv` | 22 | `generateSessionToken`: the masked JSON body and that body re-based64'd |
//! | `sts_trust.csv` | 1408 | 88 documents × (`ValidateTrustPolicy` once + `evaluateTrustPolicy` × 15 principals) |
//! | `b64_decode.csv` | 67 | `base64.StdEncoding.DecodeString`: output bytes as hex, or the `CorruptInputError` offset |
//! | `kms_material.csv` | 27 | `kms.decodeMaterial`: the base64 layer and the 32-byte rule, separately |
//! | `kms_parse.csv` | 39 | `kms.parseCiphertext`: version, sealed body as hex, verbatim error |
//! | `kms_seal.csv` | 58 | `kms.Encrypt` re-sealed under its own nonce: nonce, ciphertext, and `DecryptWith`'s verdict on it |
//! | `kms_open.csv` | 47 | `kms.DecryptWith` over key/version/AAD/tamper combinations, including a body that is exactly one nonce |
//! | `kms_panic.csv` | 9 | every nonce length around `gcm.NonceSize()`, i.e. the panic text Go raises |
//! | `lic_envelope.csv` | 30 | `license.parseEnvelope`: payload and signature as hex, or the verbatim error |
//! | `lic_pubkey.csv` | 17 | `license.pubKey`: the decoded length and whether the result is non-nil |
//! | `lic_machine.csv` | 14 | `license.MachineID`: the tokenkey-or-datadir branch and the 32-hex digest |
//! | `lic_validate.csv` | 160 | `license.validateFile`: valid, licensee, expiry sec/nsec/date, bound fingerprint, error |
//! | `lic_sig.csv` | 11 | `ed25519.Verify` directly: the verdict on malleated, flipped and malformed signatures |
//!
//! Everything below is a replay: no expectation in this file was written by hand except in the
//! explicitly-labelled security tests near the bottom of each section, and except the fixed counts
//! and registry membership asserted by `registered_algorithm_names_are_the_dependency_s`,
//! `fixture_corpus_sizes_are_the_ones_the_docs_quote` and the `assert_eq!(accepted, 52)` guard.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::path::Path;

use csv::ReaderBuilder;

use eyves_auth::csrf::RequestFacts;
use eyves_auth::revocation::{
    Clock, Revocations, SharedRevocations, session_revocation_key,
};
use eyves_auth::gourl;
use eyves_auth::gojson::{Object, Value};
use eyves_auth::gojwt::{self, Sentinel};
use eyves_auth::session::{self, AdminAccount, Env, Snapshot, SubUser};
use eyves_auth::origin::{
    is_loopback_host, is_origin_allowed, is_same_request_origin, normalize_allowed_origin,
    normalize_allowed_origins, normalize_host_only, normalize_origin_host_port,
};

fn records(name: &str) -> Vec<Vec<String>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(name);
    let file = std::fs::File::open(&path)
        .unwrap_or_else(|e| panic!("missing fixture {}: {e}", path.display()));
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(file);
    let headers = rdr
        .headers()
        .unwrap_or_else(|e| panic!("{} headers: {e}", path.display()))
        .clone();
    let mut col: BTreeMap<String, usize> = BTreeMap::new();
    for (i, h) in headers.iter().enumerate() {
        col.insert(h.to_string(), i);
    }
    let mut out = Vec::new();
    for (i, result) in rdr.records().enumerate() {
        let rec = result.unwrap_or_else(|e| panic!("{name} row {i}: {e}"));
        let mut row: Vec<String> = vec![String::new(); col.len()];
        for (name, at) in &col {
            row[*at] = rec
                .get(*at)
                .unwrap_or_else(|| panic!("{name} row {i} missing column {name}"))
                .to_string();
        }
        out.push(row);
    }
    out
}

/// `allowlists.csv` → index → entries, in order. The fixture is long-form (one row per entry,
/// plus a `position = -1` sentinel row for the empty allowlist) so that "no entries" and "one
/// empty entry" cannot be confused by CSV quoting.
fn allowlists() -> Vec<Vec<String>> {
    let mut declared: BTreeMap<usize, usize> = BTreeMap::new();
    let mut got: BTreeMap<usize, BTreeMap<usize, String>> = BTreeMap::new();
    for row in records("allowlists.csv") {
        let index: usize = row[0].parse().expect("allowlist index");
        let count: usize = row[1].parse().expect("allowlist count");
        let position: i64 = row[2].parse().expect("allowlist position");
        let prev = declared.insert(index, count);
        assert_eq!(prev.unwrap_or(count), count, "allowlist {index} count drift");
        if position >= 0 {
            let at = position as usize;
            assert!(at < count, "allowlist {index} position {at} >= count {count}");
            let old = got.entry(index).or_default().insert(at, row[3].clone());
            assert!(old.is_none(), "allowlist {index} position {at} repeated");
        }
    }
    let len = declared.keys().next_back().map_or(0, |k| k + 1);
    (0..len)
        .map(|i| {
            let by_pos = got.remove(&i).unwrap_or_default();
            let count = *declared.get(&i).unwrap_or_else(|| panic!("allowlist {i} missing"));
            assert_eq!(by_pos.len(), count, "allowlist {i} length drift");
            by_pos.into_values().collect()
        })
        .collect()
}

/// `url.Parse`, field by field.
#[test]
fn go_url_parser_matches_upstream() {
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for row in records("origin_norm.csv") {
        let (input, parse_err) = (&row[0], &row[1]);
        checked += 1;
        let got = gourl::parse(input);
        let want_ok = parse_err.is_empty();
        match (&got, want_ok) {
            (None, false) => continue,
            (Some(_), false) => {
                failures.push(format!("{input:?}: Go rejected it, Rust accepted it"));
                continue;
            }
            (None, true) => {
                failures.push(format!("{input:?}: Rust rejected it, Go accepted it"));
                continue;
            }
            (Some(u), true) => {
                for (label, want) in [
                    ("scheme", &row[2]),
                    ("host", &row[3]),
                    ("path", &row[4]),
                    ("rawquery", &row[5]),
                    ("fragment", &row[6]),
                ] {
                    let gotv = match label {
                        "scheme" => &u.scheme,
                        "host" => &u.host,
                        "path" => &u.path,
                        "rawquery" => &u.raw_query,
                        "fragment" => &u.fragment,
                        _ => "",
                    };
                    if gotv != want {
                        failures.push(format!("{input:?} {label}: got {gotv:?} want {want:?}"));
                    }
                }
                let hn = u.hostname();
                if hn != row[7] {
                    failures.push(format!("{input:?} Hostname: got {hn:?} want {:?}", row[7]));
                }
                let pt = u.port();
                if pt != row[8] {
                    failures.push(format!("{input:?} Port: got {pt:?} want {:?}", row[8]));
                }
            }
        }
    }
    assert!(checked >= 100, "only {checked} origin inputs");
    assert!(
        failures.is_empty(),
        "url.Parse emulation diverged on {} of {checked}:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `NormalizeAllowedOrigin`, including which error message Go produced.
#[test]
fn normalize_allowed_origin_matches_upstream() {
    let rows = records("origin_norm.csv");
    let mut failures = Vec::new();
    for row in &rows {
        let input = &row[0];
        let got = normalize_allowed_origin(input);
        let want_ok = row[9] == "true";
        match (&got, want_ok) {
            (Ok(v), true) => {
                if v != &row[10] {
                    failures.push(format!("{input:?}: got {v:?} want {:?}", row[10]));
                }
            }
            (Err(e), false) => {
                if e.to_string() != row[11] {
                    failures.push(format!("{input:?}: got err {e} want {:?}", row[11]));
                }
            }
            (Ok(v), false) => failures.push(format!("{input:?}: accepted as {v:?}, Go erred")),
            (Err(e), true) => failures.push(format!("{input:?}: rejected ({e}), Go returned {:?}", row[10])),
        }
    }
    assert!(
        failures.is_empty(),
        "normalize_allowed_origin diverged on {} of {}:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
}

/// The two default-port branches of `normalizeOriginHostPort`.
#[test]
fn normalize_origin_host_port_matches_upstream() {
    let mut failures = Vec::new();
    for row in records("origin_norm.csv") {
        if row[3].is_empty() {
            continue; // Go only probes this when there is an authority
        }
        for (at, scheme) in [(12usize, "https"), (13, "http")] {
            let got = normalize_origin_host_port(&row[3], scheme);
            if got != row[at] {
                failures.push(format!("{} [{scheme}]: got {got:?} want {:?}", row[0], row[at]));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "normalize_origin_host_port diverged:\n{}",
        failures.join("\n")
    );
}

/// `normalizeHostOnly` and `isLoopbackHost`.
#[test]
fn host_normalisation_matches_upstream() {
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for row in records("host_norm.csv") {
        checked += 1;
        let got = normalize_host_only(&row[0]);
        if got != row[1] {
            failures.push(format!("{:?}: got {got:?} want {:?}", row[0], row[1]));
        }
        let loopback = is_loopback_host(&got);
        if loopback != (row[2] == "true") {
            failures.push(format!("{:?} loopback: got {loopback}", row[0]));
        }
    }
    assert!(checked >= 40, "only {checked} host inputs");
    assert!(
        failures.is_empty(),
        "host normalisation diverged:\n{}",
        failures.join("\n")
    );
}

/// `NormalizeAllowedOrigins`: order, dedup, fail-fast.
#[test]
fn list_normalisation_matches_upstream() {
    let mut failures = Vec::new();
    for row in records("list_norm.csv") {
        let input: Vec<String> = row[1]
            .split('\u{1f}')
            .filter(|s| !(row[1].is_empty() && s.is_empty()))
            .map(str::to_string)
            .collect();
        let want: Vec<String> = row[3]
            .split('\u{1f}')
            .filter(|s| !(row[3].is_empty() && s.is_empty()))
            .map(str::to_string)
            .collect();
        let got = normalize_allowed_origins(&input);
        let ok = row[2] == "true";
        match (&got, ok) {
            (Ok(v), true) => {
                if *v != want {
                    failures.push(format!("{input:?}: got {v:?} want {want:?}"));
                }
            }
            (Err(e), false) => {
                if e.to_string() != row[4] {
                    failures.push(format!("{input:?}: got err {e} want {:?}", row[4]));
                }
            }
            (Ok(v), false) => failures.push(format!("{input:?}: accepted {v:?}, Go erred")),
            (Err(e), true) => failures.push(format!("{input:?}: rejected ({e})")),
        }
    }
    assert!(
        failures.is_empty(),
        "normalize_allowed_origins diverged:\n{}",
        failures.join("\n")
    );
}

/// The whole `IsOriginAllowed` matrix: 156 origins × 24 hosts × 10 allowlists.
#[test]
fn is_origin_allowed_matrix_matches_upstream() {
    let allow = allowlists();
    assert_eq!(allow.len(), 10);
    let rows = records("origin_allow.csv");
    assert!(rows.len() >= 2900, "fixture shrank to {}", rows.len());
    let mut failures = Vec::new();
    for row in &rows {
        let (input, host, same, mask) = (&row[0], &row[1], &row[2], &row[3]);
        let trimmed = input.trim();
        if !trimmed.is_empty() {
            let got = is_same_request_origin(trimmed, host);
            if got != (same == "true") {
                failures.push(format!("{input:?} × {host:?} same: got {got} want {same}"));
            }
        }
        for (i, bit) in mask.chars().enumerate() {
            let got = is_origin_allowed(input, host, &allow[i]);
            if got != (bit == '1') {
                failures.push(format!(
                    "{input:?} × {host:?} × allowlist#{i}: got {got} want {bit}"
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "is_origin_allowed diverged on {} of {} rows:\n{}",
        failures.len(),
        rows.len() * 11,
        failures[..failures.len().min(40)].join("\n")
    );
}

/// The exact `Set-Cookie` text, plus the count of headers emitted (0 is meaningful: a blank
/// token means upstream adds no header at all).
#[test]
fn set_cookie_bytes_match_upstream() {
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for row in records("cookie_corpus.csv") {
        let (kind, token, tls, xfp, https, set_cookie, n_headers) =
            (&row[0], &row[1], &row[2], &row[3], &row[4], &row[5], &row[6]);
        let tls = tls == "true";
        let xfp = if xfp.is_empty() { None } else { Some(xfp.as_str()) };
        checked += 1;
        if request_is_https_mismatch(tls, xfp, https) {
            failures.push(format!(
                "requestIsHTTPS(tls={tls}, xfp={xfp:?}): Go said {https}"
            ));
        }
        let got: Vec<String> = match kind.as_str() {
            "set" => session_cookie_vec(token, tls, xfp),
            "clear" => vec![eyves_auth::cookie::clear_session_cookie()],
            other => panic!("unknown cookie kind {other:?}"),
        };
        let want: Vec<&str> = if set_cookie.is_empty() {
            Vec::new()
        } else {
            set_cookie.split('\u{1f}').collect()
        };
        if got.len() != n_headers.parse::<usize>().expect("header count") {
            failures.push(format!("{kind} {token:?}: emitted {} headers", got.len()));
        }
        if got.iter().map(String::as_str).collect::<Vec<_>>() != want {
            failures.push(format!("{kind} token {token:?}:\n  got  {got:?}\n  want {want:?}"));
        }
    }
    assert!(checked >= 25, "only {checked} cookie cases");
    assert!(
        failures.is_empty(),
        "Set-Cookie diverged:\n{}",
        failures.join("\n")
    );
}

/// A clock the test drives, so a whole scripted sequence can be replayed deterministically.
/// `Revocations` owns the value, so the instant lives behind a shared cell.
#[derive(Clone, Default)]
struct ScriptClock(Rc<Cell<i64>>);

impl Clock for ScriptClock {
    fn now_us(&self) -> i64 {
        self.0.get()
    }
}

/// Stand-in for `sharedRedis()`, mirroring the oracle stub: one call counter each, and the same
/// `"redis down"` error text so the `out_err` column compares literally.
struct Store {
    get_mode: String,
    set_mode: String,
    get_calls: Cell<usize>,
    set_calls: Cell<usize>,
    last_ttl: Cell<i64>,
}

impl Store {
    fn new(get_mode: &str, set_mode: &str) -> Self {
        Self {
            get_mode: get_mode.to_string(),
            set_mode: set_mode.to_string(),
            get_calls: Cell::new(0),
            set_calls: Cell::new(0),
            last_ttl: Cell::new(0),
        }
    }
}

impl SharedRevocations for Store {
    fn get(&self, _key: &str) -> Result<bool, String> {
        self.get_calls.set(self.get_calls.get() + 1);
        match self.get_mode.as_str() {
            "error" => Err("redis down".to_string()),
            "missing" => Ok(false),
            _ => Ok(true),
        }
    }

    fn set_ex(&self, _key: &str, ttl_secs: i64) -> Result<(), String> {
        self.set_calls.set(self.set_calls.get() + 1);
        self.last_ttl.set(ttl_secs);
        if self.set_mode == "error" {
            return Err("redis down".to_string());
        }
        Ok(())
    }
}

/// `sessionRevocationKey`, replayed.
#[test]
fn revocation_keys_match_upstream() {
    let rows = records("revkey_corpus.csv");
    assert!(rows.len() >= 8, "fixture shrank to {}", rows.len());
    let mut failures = Vec::new();
    for row in &rows {
        let got = session_revocation_key(&row[0]);
        if got != row[1] {
            failures.push(format!("{:?}: got {got} want {}", row[0], row[1]));
        }
    }
    assert!(
        failures.is_empty(),
        "session_revocation_key diverged on {} of {}:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
}

/// The whole state machine: `revokeSession` / `sessionRevoked` over one shared table, with the
/// sweep throttle, the TTL ceiling and the Redis ordering pinned step by step.
#[test]
fn revocation_state_machine_matches_upstream() {
    let rows = records("revocation_corpus.csv");
    assert!(rows.len() >= 25, "fixture shrank to {}", rows.len());
    let clock = ScriptClock(Rc::new(Cell::new(0)));
    let rev = Revocations::new(clock.clone());
    let mut failures = Vec::new();
    for row in &rows {
        let (seq, op, now_us, raw, has_exp, exp_us, client, get_mode, set_mode) =
            (&row[0], &row[1], &row[2], &row[3], &row[4], &row[5], &row[6], &row[7], &row[8]);
        let (want_key, want_gets, want_sets, want_ttl) =
            (&row[9], &row[10], &row[11], &row[12]);
        let (want_bool, want_err, want_entries, want_sweep) =
            (&row[13], &row[14], &row[15], &row[16]);
        clock.0.set(now_us.parse().expect("now_us"));
        if session_revocation_key(raw) != want_key.as_str() {
            failures.push(format!("#{seq} key mismatch for {raw:?}"));
        }
        let store = Store::new(get_mode, set_mode);
        let shared: Option<&Store> = if client == "true" { Some(&store) } else { None };
        let (mut got_bool, mut got_err) = (String::new(), String::new());
        match op.as_str() {
            "revoked" => got_bool = rev.is_revoked(raw, shared).to_string(),
            "revoke" => {
                let exp = if has_exp == "true" {
                    Some(exp_us.parse::<i64>().expect("exp_us"))
                } else {
                    None
                };
                if let Err(e) = rev.revoke(raw, exp, shared) {
                    got_err = e.to_string();
                }
            }
            other => panic!("unknown op {other:?}"),
        }
        let got_entries: String = rev
            .snapshot()
            .into_iter()
            .map(|(k, v)| format!("{k}@{v}"))
            .collect::<Vec<_>>()
            .join("\u{1f}");
        let got_sweep = match rev.next_sweep_us() {
            Some(v) => v.to_string(),
            None => String::new(),
        };
        for (label, got, want) in [
            ("get_calls", store.get_calls.get().to_string(), want_gets.clone()),
            ("set_calls", store.set_calls.get().to_string(), want_sets.clone()),
            ("ttl", if store.set_calls.get() > 0 { store.last_ttl.get().to_string() } else { String::new() }, want_ttl.clone()),
            ("out_bool", got_bool, want_bool.clone()),
            ("out_err", got_err, want_err.clone()),
            ("entries", got_entries, want_entries.clone()),
            ("sweep_us", got_sweep, want_sweep.clone()),
        ] {
            if got != want {
                failures.push(format!("#{seq} {op} {raw:?} {label}: got {got:?} want {want:?}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "revocation diverged on {} checks across {} steps:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
}

fn request_is_https_mismatch(tls: bool, xfp: Option<&str>, want: &str) -> bool {
    eyves_auth::cookie::request_is_https(tls, xfp) != (want == "true")
}

fn session_cookie_vec(token: &str, tls: bool, xfp: Option<&str>) -> Vec<String> {
    match eyves_auth::cookie::session_cookie(token, tls, xfp) {
        Some(h) => vec![h],
        None => Vec::new(),
    }
}

/// `cookieAuthRequest` + `cookieCSRFGuard` over the full matrix.
#[test]
fn csrf_guard_matrix_matches_upstream() {
    let allow = allowlists();
    let rows = records("csrf_corpus.csv");
    assert!(rows.len() >= 400, "fixture shrank to {}", rows.len());
    let mut failures = Vec::new();
    for row in &rows {
        let (method, authorization, cookie, origin, referer, host, ai, cookie_auth, guard) =
            (&row[0], &row[1], &row[2], &row[3], &row[4], &row[5], &row[6], &row[7], &row[8]);
        let facts = RequestFacts {
            method,
            authorization,
            has_session_cookie: !cookie.is_empty(),
            origin,
            referer,
            host,
        };
        if facts.cookie_auth_request() != (cookie_auth == "true") {
            failures.push(format!(
                "{method} auth={authorization:?} cookie={cookie:?}: cookieAuth got {} want {cookie_auth}",
                facts.cookie_auth_request()
            ));
        }
        let i: usize = ai.parse().expect("allowlist index");
        if facts.csrf_guard(&allow[i]) != (guard == "true") {
            failures.push(format!(
                "{method} auth={authorization:?} cookie={cookie:?} origin={origin:?} referer={referer:?} host={host:?} #{i}: got {} want {guard}",
                facts.csrf_guard(&allow[i])
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "CSRF guard diverged on {} of {} rows:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
}

// ---------------------------------------------------------------------------
// Explicitly hand-written security expectations. These are the ones a reviewer
// should read first: they say what the ported policy *does*, not just that it
// matches Go.
// ---------------------------------------------------------------------------

/// **Preserved upstream hole, documented.** `isSameRequestOrigin` runs before any allowlist
/// check and compares hostnames only, so a non-HTTP scheme, a missing scheme, or a path all
/// still pass as long as the host matches the request `Host`. An operator who sets
/// `webssh_allowed_origins = ["https://panel.example"]` does **not** get "HTTPS only".
#[test]
fn same_host_short_circuits_the_allowlist_and_the_scheme() {
    let empty: Vec<String> = Vec::new();
    for origin in [
        "ws://panel.example",
        "ftp://panel.example",
        "//panel.example",
        "http://panel.example:9999/x",
        "PANEL://panel.example",
    ] {
        assert!(
            is_origin_allowed(origin, "panel.example", &empty),
            "{origin} should have been refused"
        );
        assert!(
            normalize_allowed_origin(origin).is_err(),
            "{origin} is not a valid origin, yet it was allowed above"
        );
    }
    assert!(!is_origin_allowed("ws://other.example", "panel.example", &empty));
}

/// Loopback is one big equivalence class, and the *textual* lookalikes are not in it.
#[test]
fn loopback_hosts_are_interchangeable_but_lookalikes_are_not() {
    let empty: Vec<String> = Vec::new();
    for origin in [
        "http://localhost:3000",
        "http://127.0.0.1",
        "http://[::1]:8443",
        "http://[::ffff:127.0.0.1]:8080",
    ] {
        assert!(
            is_origin_allowed(origin, "localhost", &empty),
            "{origin} vs localhost"
        );
        assert!(
            is_origin_allowed(origin, "127.0.0.1:8080", &empty),
            "{origin} vs 127.0.0.1:8080"
        );
    }
    // Not parseable as an IP ⇒ a hostname ⇒ not loopback.
    for origin in ["http://127.1", "http://0177.0.0.1", "http://0.0.0.0"] {
        assert!(
            !is_origin_allowed(origin, "localhost", &empty),
            "{origin} must not be treated as loopback"
        );
    }
}

/// `Host` is the trust anchor of the short-circuit above, so a *different* host must never be
/// rescued by it — including the userinfo trick, which Go resolves the same way a browser does
/// (`https://panel.example@evil.example` has host `evil.example`).
#[test]
fn cross_site_cookie_post_is_denied() {
    let allow = vec!["https://panel.example".to_string()];
    let post = RequestFacts {
        method: "POST",
        authorization: "",
        has_session_cookie: true,
        origin: "https://evil.example",
        referer: "",
        host: "panel.example",
    };
    assert!(!post.csrf_guard(&allow));

    let userinfo = RequestFacts {
        origin: "https://panel.example@evil.example",
        ..post
    };
    assert!(!userinfo.csrf_guard(&allow));

    let referer_only = RequestFacts {
        origin: "",
        referer: "https://evil.example/x",
        ..post
    };
    assert!(!referer_only.csrf_guard(&allow));

    // A same-site referer whose authority parses to the panel host still passes.
    let same = RequestFacts {
        origin: "",
        referer: "https://panel.example/x",
        ..post
    };
    assert!(same.csrf_guard(&allow));

    // Bearer clients are not cookie-authenticated ⇒ no CSRF semantics, by design.
    let bearer = RequestFacts {
        authorization: "Bearer jwt",
        ..userinfo
    };
    assert!(bearer.csrf_guard(&allow));
}

/// Audit H-6's payload: the attributes are the mitigation, so pin them literally as well as
/// differentially. `HttpOnly` + `SameSite=Lax` + 24 h + `Secure` only when HTTPS.
#[test]
fn session_cookie_carries_the_hardening_attributes() {
    let on = eyves_auth::cookie::session_cookie("jwt.value", true, None).unwrap_or_default();
    let off = eyves_auth::cookie::session_cookie("jwt.value", false, None).unwrap_or_default();
    assert_eq!(
        off,
        "eyvescloud_session=jwt.value; Path=/; Max-Age=86400; HttpOnly; SameSite=Lax"
    );
    assert_eq!(
        on,
        "eyvescloud_session=jwt.value; Path=/; Max-Age=86400; HttpOnly; Secure; SameSite=Lax"
    );
    assert!(on.contains("HttpOnly"), "XSS-readable token: {on}");
    assert!(on.contains("SameSite=Lax"), "CSRF exposure: {on}");
    assert!(
        !off.contains("Secure"),
        "plain-HTTP deployments would drop the cookie: {off}"
    );
    // Logout must be distinguishable only by Max-Age, and must never carry a token.
    let cleared = eyves_auth::cookie::clear_session_cookie();
    assert_eq!(
        cleared,
        "eyvescloud_session=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax"
    );
    assert_eq!(
        eyves_auth::cookie::SESSION_COOKIE_MAX_AGE,
        24 * 60 * 60,
        "cookie lifetime must equal the JWT lifetime"
    );
}

/// A token that is blank after trimming emits **no** header: the response must not look like a
/// login that succeeded.
#[test]
fn blank_token_emits_no_header() {
    for token in ["", "   ", "\t"] {
        assert_eq!(
            eyves_auth::cookie::session_cookie(token, true, Some("https")),
            None,
            "{token:?}"
        );
    }
}

/// Go's value filter *drops* bytes instead of escaping them, so `"a;b"` and `"ab"` produce the
/// identical cookie. Real JWTs never hit this, but a future token format might, and the
/// collision is invisible unless it is stated.
#[test]
fn cookie_value_sanitising_can_collide() {
    for raw in ["a\"b", "a;b", "a\\b", "a\r\nb"] {
        assert_eq!(
            eyves_auth::cookie::session_cookie(raw, false, None).unwrap_or_default(),
            "eyvescloud_session=ab; Path=/; Max-Age=86400; HttpOnly; SameSite=Lax",
            "{raw:?} must render like \"ab\", as Go does"
        );
    }
    // Spaces and commas are quoted, not dropped.
    assert!(
        eyves_auth::cookie::session_cookie("a b", false, None)
            .unwrap_or_default()
            .starts_with("eyvescloud_session=\"a b\";")
    );
    // Non-ASCII is dropped byte-wise, leaving an empty value but still a header.
    assert_eq!(
        eyves_auth::cookie::session_cookie("中文", false, None).unwrap_or_default(),
        "eyvescloud_session=; Path=/; Max-Age=86400; HttpOnly; SameSite=Lax"
    );
}

/// `X-Forwarded-Proto` is only trusted as a boolean, is trimmed and lower-cased, and cannot
/// *un*-set Secure on a TLS connection.
#[test]
fn forwarded_proto_only_confirms_https() {
    assert!(eyves_auth::cookie::request_is_https(false, Some(" HTTPS ")));
    assert!(eyves_auth::cookie::request_is_https(false, Some("https")));
    assert!(!eyves_auth::cookie::request_is_https(false, Some("wss")));
    assert!(!eyves_auth::cookie::request_is_https(false, None));
    assert!(eyves_auth::cookie::request_is_https(true, Some("http")));
}

/// **Preserved upstream hole, pinned.** `sessionRevoked` treats a shared-store *failure* as "not
/// revoked" (`err == nil && found`). On a multi-node install the entry may live only in Redis, so
/// a Redis outage silently un-revokes every logged-out session on this node. The port keeps the
/// verdict so that behaviour stays comparable during the grey rollout; the fix belongs in the
/// Redis adapter and the auth middleware, not here.
#[test]
fn a_shared_store_outage_un_revokes_sessions() {
    let clock = ScriptClock(Rc::new(Cell::new(1_767_225_600_000_000)));
    let exp = clock.0.get() + 3_600_000_000;
    let ok = Store::new("found", "ok");
    let rev = Revocations::new(clock.clone());
    assert!(rev.revoke("jwt", Some(exp), Some(&ok)).is_ok());
    assert!(rev.is_revoked::<Store>("jwt", Some(&Store::new("found", "ok"))));

    // A different node: nothing in the local table, and the shared store is unreachable.
    let fresh = Revocations::new(clock.clone());
    let dead = Store::new("error", "error");
    assert!(!fresh.is_revoked::<Store>("jwt", Some(&dead)));
    assert_eq!(dead.get_calls.get(), 1, "the store was not consulted");
    // No store configured at all is the same verdict, for a different reason.
    assert!(!fresh.is_revoked::<Store>("jwt", None));
}

/// The table is keyed by a digest, so neither the local map nor a Redis dump is a list of live
/// credentials. This is the property `revokeSession`'s comment ("Never store the raw
/// credential") is about, and it must survive a refactor to a different hash.
#[test]
fn revocation_never_holds_the_credential() {
    let clock = ScriptClock(Rc::new(Cell::new(1_767_225_600_000_000)));
    let rev = Revocations::new(clock.clone());
    let raw = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOjF9.supersecret";
    assert!(
        rev.revoke::<Store>(raw, Some(clock.0.get() + 60_000_000), None)
            .is_ok()
    );
    let snap = rev.snapshot();
    assert_eq!(snap.len(), 1);
    assert_eq!(snap[0].0, session_revocation_key(raw));
    assert!(!snap[0].0.contains(raw), "raw token leaked into the key");
    assert!(!snap[0].0.contains("supersecret"));
    assert!(snap[0].0.starts_with("eyves:rev:session:"));
}

/// An already-expired token is a *successful* no-op: no store write, no local entry, and no
/// sweep. `HandleLogout` answers 200 for it, and a later Redis outage cannot resurrect it.
#[test]
fn revoking_a_dead_token_touches_nothing() {
    let clock = ScriptClock(Rc::new(Cell::new(1_767_225_600_000_000)));
    let rev = Revocations::new(clock.clone());
    let store = Store::new("found", "ok");
    let past = clock.0.get() - 1;
    assert!(rev.revoke("jwt", Some(past), Some(&store)).is_ok());
    assert_eq!(store.set_calls.get(), 0);
    assert!(rev.snapshot().is_empty());
    assert_eq!(rev.next_sweep_us(), None);
    // ... while a missing expiry claim is an error, not a success.
    assert!(
        rev.revoke::<Store>("jwt", None, None)
            .unwrap_err()
            .to_string()
            == "session has no valid expiration"
    );
}

/// One second of remaining life must yield `EX 1`, and one microsecond more than a whole second
/// must yield `EX 2` — a TTL rounded *down* would let a revoked session come back to life.
#[test]
fn revocation_ttl_is_rounded_up() {
    let clock = ScriptClock(Rc::new(Cell::new(1_767_225_600_000_000)));
    let rev = Revocations::new(clock.clone());
    for (delta_us, want_ttl) in [(1, 1), (1_000_000, 1), (1_000_001, 2), (60_000_001, 61)] {
        let store = Store::new("missing", "ok");
        assert!(
            rev.revoke("jwt", Some(clock.0.get() + delta_us), Some(&store))
                .is_ok(),
            "{delta_us}us"
        );
        assert_eq!(store.last_ttl.get(), want_ttl, "{delta_us}us -> ttl");
    }
}

/// **Replayed from the only upstream tests that exist for this surface**:
/// `internal/api/security_fixes_test.go:110-212` (`TestSessionCookieAuthAndCSRF`,
/// `TestCookieCSRFGuardUsesConfiguredOrigins`). Same hosts, same origins, same verdicts, so a
/// reviewer can diff this against the Go file line by line. Nothing here was inferred.
#[test]
fn upstream_security_fixes_cases_still_hold() {
    let panel = "panel.example.com";
    let empty: Vec<String> = Vec::new();
    let facts = RequestFacts {
        method: "POST",
        authorization: "",
        has_session_cookie: true,
        origin: "",
        referer: "",
        host: panel,
    };

    // "cross-site cookie-authenticated POST must be rejected"
    assert!(
        !RequestFacts {
            origin: "https://evil.example",
            ..facts
        }
        .csrf_guard(&empty)
    );
    // "same-site cookie-authenticated POST must be allowed"
    assert!(
        RequestFacts {
            origin: "https://panel.example.com",
            ..facts
        }
        .csrf_guard(&empty)
    );
    // "bearer-authenticated request must not be blocked by the cookie CSRF guard"
    assert!(
        RequestFacts {
            authorization: "Bearer header-token",
            origin: "https://evil.example",
            ..facts
        }
        .csrf_guard(&empty)
    );
    // "GET requests must not be blocked by the CSRF guard"
    assert!(
        RequestFacts {
            method: "GET",
            origin: "https://evil.example",
            ..facts
        }
        .csrf_guard(&empty)
    );
    // "allowlisted origin must be accepted" — config.WebSSHAllowedOrigins, no new field (A-1).
    assert!(
        RequestFacts {
            origin: "https://billing.example.com",
            ..facts
        }
        .csrf_guard(&["https://billing.example.com".to_string()])
    );

    // The attributes H-6 was about: HttpOnly + SameSite=Lax + the 24 h Max-Age, Secure only on
    // an HTTPS request.
    let secure = eyves_auth::cookie::session_cookie("jwt-token-value", true, None)
        .unwrap_or_default();
    for want in ["HttpOnly", "SameSite=Lax", "Secure", "Max-Age=86400"] {
        assert!(secure.contains(want), "{want} missing from {secure}");
    }
    let plain = eyves_auth::cookie::session_cookie("t", false, None).unwrap_or_default();
    assert!(!plain.contains("Secure"), "plain HTTP would drop the cookie: {plain}");

    // Upstream checks `cleared.Value == "" && cleared.MaxAge < 0` on the *re-parsed* cookie;
    // Go renders MaxAge:-1 as the literal `Max-Age=0` and parses that back as -1, so the text
    // below is the whole contract.
    let cleared = eyves_auth::cookie::clear_session_cookie();
    assert_eq!(
        cleared,
        "eyvescloud_session=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax"
    );
}

// --------------------------------------------------------------------------- RS-06b: the JWT layer

/// `rustjwt_test.go`'s `rsEscape`, inverted. The Go harness escapes every byte outside printable
/// ASCII *and* the four field separators, the backslash, CR and LF, because a claim value can carry
/// raw invalid UTF-8 (`cl-raw-utf8`) and because Go's `csv.Reader` rewrites CRLF inside a quoted
/// field to a bare LF — so the corpus is only byte-exact if it round-trips through this.
fn rs_unescape(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' {
            out.push(b[i]);
            i += 1;
            continue;
        }
        match *b.get(i + 1).unwrap_or(&0) {
            b'\\' => out.push(b'\\'),
            b'"' => out.push(b'"'),
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b'x' => {
                let hex = String::from_utf8_lossy(b.get(i + 2..i + 4).unwrap_or(&[])).into_owned();
                out.push(u8::from_str_radix(&hex, 16).unwrap_or_else(|e| {
                    panic!("rs_unescape: bad \\x{hex} at {i} in {s:?}: {e}")
                }));
                i += 2;
            }
            other => panic!("rs_unescape: unknown escape \\{} in {s:?}", other as char),
        }
        i += 2;
    }
    out
}

/// `rsEscape` itself, used by the claim dump so a value containing a separator cannot forge a row.
fn rs_escape(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for &c in bytes {
        match c {
            b'\\' => out.push_str(r"\\"),
            b'"' => out.push_str(r#"\""#),
            b'\n' => out.push_str(r"\n"),
            b'\r' => out.push_str(r"\r"),
            0x20..=0x7e => out.push(c as char),
            _ => out.push_str(&format!(r"\x{c:02x}")),
        }
    }
    out
}

/// `rsDump` for a map. Keys are sorted by byte order (`sort.Strings` on Go strings), which is the
/// only way the two sides can agree: Go's map iteration order is deliberately randomised.
///
/// A float64 goes out as the hex of its bits, un-padded (`strconv.FormatUint`), because Go's `%v`
/// and Rust's `Display` disagree about exponent form (`1e+300` vs `1e300`) while both agree about
/// `math.Float64bits`. Delegates to [`RsDump`], which is iterative for a reason — see there.
fn rs_dump_object(o: &Object) -> String {
    RsDump { stack: vec![Job::Object { key: None, object: o }], buckets: Vec::new() }.run()
}

/// One step of the dump. Containers are expanded into `Open` / `Close` pairs so that a value's
/// rendered parts can be collected into the right bucket without the function calling itself. The
/// owning key travels *with* the job rather than in shared state, because a key belongs to the value
/// it names — not to the first leaf that value happens to contain.
enum Job<'a> {
    Value { key: Option<String>, value: &'a Value },
    Object { key: Option<String>, object: &'a Object },
    /// Opens a bucket for the container whose `Close` follows it on the stack.
    Open,
    Close { prefix: &'static str, key: Option<String> },
}

/// `rsDump` as a heap-stack state machine rather than recursion.
///
/// This is not a style choice. `cl-nesting-exp-10000` is a *legal* claim document — upstream's
/// `maxNestingDepth` (`scanner.go:145`) allows exactly 10000 open containers, and the corpus proves
/// the real decoder accepts it. Go can recurse 10000 frames deep because the runtime grows goroutine
/// stacks; a Rust test thread has 2 MiB and a debug-build frame for this dump is far larger than
/// Go's. A recursive `rs_dump` overflowed the stack the moment that row was added. The shipped
/// decoder has the same exposure and is iterative too (gojson's parser keeps its own `Vec` of open
/// containers, and `Value`'s `Drop` drains children through a heap worklist), so the only recursive
/// path left on a 10000-deep value is `Clone` — which is why the library never clones a decoded
/// claim tree.
#[derive(Default)]
struct RsDump<'a> {
    stack: Vec<Job<'a>>,
    /// Rendered parts, one bucket per open container plus the root bucket underneath it.
    buckets: Vec<Vec<String>>,
}

impl<'a> RsDump<'a> {
    fn emit(&mut self, text: String) {
        self.buckets
            .last_mut()
            .expect("the root bucket outlives every job")
            .push(text);
    }

    fn run(&mut self) -> String {
        self.buckets.push(Vec::new());
        while let Some(job) = self.stack.pop() {
            match job {
                Job::Value { key, value } => match value {
                    Value::Null => self.emit(format!("{}nil", key.unwrap_or_default())),
                    Value::Bool(b) => self.emit(format!(
                        "{}bool:{}",
                        key.unwrap_or_default(),
                        if *b { "true" } else { "false" }
                    )),
                    Value::Number(f) => {
                        self.emit(format!("{}f64:{:x}", key.unwrap_or_default(), f.value.to_bits()))
                    }
                    Value::Str(s) => {
                        self.emit(format!("{}str:{}", key.unwrap_or_default(), rs_escape(s)))
                    }
                    Value::Array(items) => {
                        self.stack.push(Job::Close { prefix: "arr:", key });
                        for item in items.iter().rev() {
                            self.stack.push(Job::Value { key: None, value: item });
                        }
                        self.stack.push(Job::Open);
                    }
                    Value::Object(o) => self.stack.push(Job::Object { key, object: o }),
                },
                Job::Object { key, object } => {
                    self.stack.push(Job::Close { prefix: "obj:", key });
                    let mut entries: Vec<&(Vec<u8>, Value)> = object.iter().collect();
                    entries.sort_unstable_by(|a, b| a.0.cmp(&b.0));
                    for (name, value) in entries.iter().rev() {
                        self.stack.push(Job::Value {
                            key: Some(format!("{}\u{1e}", rs_escape(name))),
                            value,
                        });
                    }
                    self.stack.push(Job::Open);
                }
                Job::Open => self.buckets.push(Vec::new()),
                Job::Close { prefix, key } => {
                    let own = self.buckets.pop().expect("Close always follows its Open");
                    self.emit(format!(
                        "{}{}{}",
                        key.unwrap_or_default(),
                        prefix,
                        own.join("\u{1d}")
                    ));
                }
            }
        }
        self.buckets.pop().and_then(|mut b| b.pop()).unwrap_or_default()
    }
}

/// `rsDumpClaims`. `<nil>` and `obj:` are different answers and the corpus keeps them apart: the
/// first means `token.Claims` was never assigned, the second means an empty `MapClaims`.
fn rs_dump_claims(claims: Option<&Object>) -> String {
    match claims {
        None => "<nil>".to_string(),
        Some(o) => rs_dump_object(o),
    }
}

/// The four options `auth.go:308` passes, as a value.
fn panel_validation() -> gojwt::Validation<'static> {
    gojwt::Validation {
        expected_iss: Some(session::JWT_ISSUER),
        expected_aud: Some(session::JWT_AUDIENCE),
        require_exp: true,
        leeway_us: 0,
    }
}

/// The instant the matrix is replayed at. The Go harness needs no clock injection because every
/// corpus `exp` is either 1e9 s (2001) or 4e9 s (2096), so any `time.Now()` between them gives the
/// same verdicts; this is one such instant, pinned so the replay is reproducible.
const MATRIX_NOW_US: i64 = 1_750_000_000_000_000;
/// `rsFuture` / `rsPast`, in microseconds, as `revokeSession` receives them.
const RS_FUTURE_US: i64 = 4_000_000_000_000_000;
const RS_PAST_US: i64 = 1_000_000_000_000_000;

/// The library layer: `jwt.Parse` exactly as `auth.go:303-311` writes it, per token.
///
/// Three columns are compared rather than one verdict, and that is the whole reason this corpus is
/// separate from `claims_matrix.csv`. `valid` alone is satisfied by a port that rejects everything:
/// `classes` says *which* sentinels `errors.Is` can reach, and `claims` says how far the decoder got
/// before it failed — the only evidence that a `Malformed` came from the base64 stage rather than
/// the JSON stage, and that a signature failure did not also corrupt the claim map.
#[test]
fn jwt_parse_corpus_matches_upstream() {
    let rows = records("jwt_parse.csv");
    let mut failures = Vec::new();
    let mut accepted = 0;
    for row in &rows {
        let (name, token, secret, now_us, valid, classes, claims) =
            (&row[0], &row[1], &row[2], &row[3], &row[4], &row[5], &row[6]);
        let raw = String::from_utf8(rs_unescape(token))
            .unwrap_or_else(|e| panic!("{name}: token column is not UTF-8: {e}"));
        let now: i64 = now_us.parse().unwrap_or_else(|e| panic!("{name}: now_us: {e}"));
        let outcome = gojwt::parse_with_key(
            &raw,
            now,
            &panel_validation(),
            gojwt::hmac_keyfunc(secret.as_bytes()),
        );
        let got_valid = outcome.is_valid();
        if got_valid {
            accepted += 1;
        }
        let got_classes = outcome.error.as_ref().map(|e| e.classes()).unwrap_or_default();
        let got_claims = rs_dump_claims(outcome.token.as_ref().and_then(|t| t.claims.as_ref()));
        for (label, got, want) in [
            ("valid", got_valid.to_string(), valid.clone()),
            ("classes", got_classes, classes.clone()),
            ("claims", got_claims, claims.clone()),
        ] {
            if got != want {
                failures.push(format!("{name} {label}: got {got:?} want {want:?}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "gojwt diverged on {} checks across {} tokens:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
    // The same guard the Go harness runs against itself.
    assert_eq!(
        accepted, 52,
        "the replay accepted {accepted} tokens, not the 52 the fixture marks valid"
    );
}

/// `TestRealRegisteredAlgorithms` in mirror: the registry `jwt.GetSigningMethod` reads.
///
/// Recorded from `jwt.GetAlgorithms()` on v5.2.2. Membership — not verification — is what matters,
/// because an unregistered name fails as "signing method (alg) is unavailable" while a registered
/// name the panel cannot use reaches the keyFunc. Both end up `Unverifiable`, from different places;
/// a port that hard-blocks `none` here would still answer `Unverifiable` and hide the difference.
#[test]
fn registered_algorithm_names_are_the_dependency_s() {
    let registered = [
        "ES256", "ES384", "ES512", "EdDSA", "HS256", "HS384", "HS512", "PS256", "PS384", "PS512",
        "RS256", "RS384", "RS512", "none",
    ];
    for name in registered {
        assert!(
            gojwt::algorithm(name).is_some(),
            "{name} is registered by golang-jwt v5.2.2 but this port rejects it"
        );
    }
    assert_eq!(registered.len(), 14, "the dependency registers 14 signing methods");
    // Not registered, so `GetSigningMethod` returns nil. Case and trailing space are significant.
    for name in ["HS999", "", "hs256", "HS256 ", "None", "NONE", "none ", "HS256\n"] {
        assert!(
            gojwt::algorithm(name).is_none(),
            "{name:?} must not resolve to a signing method"
        );
    }
    assert_eq!(
        gojwt::algorithm("HS256"),
        Some(gojwt::Algorithm::Hmac { bits: 256 }),
        "the HMAC family must carry the digest width the signature is checked with"
    );
    assert_eq!(
        gojwt::algorithm("RS256"),
        Some(gojwt::Algorithm::Unsupported),
        "RS256 is registered but the panel's keyFunc refuses it"
    );
    assert_eq!(gojwt::algorithm("none"), Some(gojwt::Algorithm::None));
}

/// The keyFunc's error must reach *no* sentinel of its own.
///
/// `jwt.ErrSignatureInvalid` is a bare `errors.New` in `hmac.go`, unrelated to
/// `jwt.ErrTokenSignatureInvalid`. Wrapping the keyFunc's refusal in any sentinel would report
/// `InvalidKey|Unverifiable` for these tokens, which is a different `errors.Is` answer than the panel
/// gives — invisible to a caller that only reads the bool, and therefore exactly the kind of drift a
/// verdict-only test cannot see.
#[test]
fn an_unusable_algorithm_reaches_only_unverifiable() {
    let rows = records("jwt_parse.csv");
    for name in [
        "alg-none", "alg-none-badsig", "alg-rs256", "alg-es256", "alg-eddsa", "alg-ps256",
        "alg-bogus", "alg-empty", "hdr-alg-null", "hdr-alg-number", "hdr-alg-lower",
        "hdr-alg-space", "hdr-empty-obj",
    ] {
        let row = rows
            .iter()
            .find(|r| r[0] == name)
            .unwrap_or_else(|| panic!("jwt_parse.csv lost the {name} row"));
        let token = String::from_utf8(rs_unescape(&row[1]))
            .unwrap_or_else(|e| panic!("{name}: token is not UTF-8: {e}"));
        let now: i64 = row[3].parse().expect("now_us");
        let outcome = gojwt::parse_with_key(
            &token,
            now,
            &panel_validation(),
            gojwt::hmac_keyfunc(row[2].as_bytes()),
        );
        let err = outcome
            .error
            .as_ref()
            .unwrap_or_else(|| panic!("{name}: expected an error"));
        assert!(!outcome.is_valid(), "{name} was accepted");
        assert!(
            err.reaches(Sentinel::Unverifiable),
            "{name} did not reach Unverifiable: {}",
            err.classes()
        );
        for forbidden in [
            Sentinel::InvalidKey,
            Sentinel::InvalidKeyType,
            Sentinel::SignatureInvalid,
            Sentinel::Malformed,
        ] {
            assert!(
                !err.reaches(forbidden),
                "{name} reached {forbidden:?}, which golang-jwt does not: {}",
                err.classes()
            );
        }
        assert_eq!(err.classes(), row[5], "{name}: classes differ from Go");
    }
}

/// The policy layer: `validatedSessionClaims` over the account × token × revocation matrix.
///
/// Rows are replayed **in file order** against one accumulating revocation table, exactly as the Go
/// harness produced them: revocation is keyed by the raw token and is never cleared between
/// scenarios, so a port that reset the table per scenario would accept a logged-out token. The
/// `revoke` column is re-enacted at the same point in the loop the generator called it — once per
/// token, before both `allow_enrollment` rows.
#[test]
fn claims_matrix_matches_upstream() {
    let rows = records("claims_matrix.csv");
    let pt = records("policy_tokens.csv");
    let mut tokens = Vec::with_capacity(pt.len());
    for (i, row) in pt.iter().enumerate() {
        assert_eq!(row[0], i.to_string(), "policy_tokens.csv index column");
        tokens.push(
            String::from_utf8(rs_unescape(&row[3]))
                .unwrap_or_else(|e| panic!("policy token {}: not UTF-8: {e}", row[1])),
        );
    }

    // scenarios.csv. The secret column is written raw by the harness, so a whitespace-only secret
    // survives as three bytes and reaches the TrimSpace guard rather than the empty-string one.
    let mut snaps: Vec<Snapshot> = Vec::new();
    for row in records("scenarios.csv") {
        let i: usize = row[0].parse().expect("scenario index");
        assert_eq!(i, snaps.len(), "scenarios.csv is not in index order");
        snaps.push(Snapshot {
            jwt_secret: row[1].clone().into_bytes(),
            admin_token_version: row[2].parse().expect("admin_token_version"),
            sub_users: Vec::new(),
            admins: Vec::new(),
        });
    }
    assert_eq!(snaps.len(), 17, "the harness defines 17 scenarios");
    for row in records("scenario_subs.csv") {
        let i: usize = row[0].parse().expect("scenario");
        let pos: usize = row[1].parse().expect("pos");
        assert_eq!(pos, snaps[i].sub_users.len(), "sub rows out of order");
        snaps[i].sub_users.push(SubUser {
            username: rs_unescape(&row[2]),
            token_version: row[3].parse().expect("token_version"),
            totp_required: row[4] == "true",
            totp_enabled: row[5] == "true",
        });
    }
    for row in records("scenario_admins.csv") {
        let i: usize = row[0].parse().expect("scenario");
        let pos: usize = row[1].parse().expect("pos");
        assert_eq!(pos, snaps[i].admins.len(), "admin rows out of order");
        snaps[i].admins.push(AdminAccount {
            id: rs_unescape(&row[2]),
            username: rs_unescape(&row[3]),
            token_version: row[4].parse().expect("token_version"),
            disabled: row[5] == "true",
        });
    }

    let clock = ScriptClock(Rc::new(Cell::new(MATRIX_NOW_US)));
    let rev = Revocations::new(clock.clone());
    let no_store: Option<&dyn SharedRevocations> = None;
    let mut failures = Vec::new();
    let mut accepted = 0;
    for row in &rows {
        let (ti, si, enr, mode, ok, claims) = (&row[0], &row[1], &row[2], &row[3], &row[4], &row[5]);
        let ti: usize = ti.parse().expect("token_index");
        let si: usize = si.parse().expect("scenario");
        let allow_enrollment = enr == "true";
        // The row's mode must agree with the token it points at: `withRK` folds the mode into the
        // claims and therefore into the signature, so a mismatch means the two fixtures disagree.
        assert_eq!(
            pt[ti][2], *mode,
            "policy_tokens.csv and claims_matrix.csv disagree about the revocation mode"
        );
        let token = &tokens[ti];
        if mode != "none" && !allow_enrollment {
            let exp = if mode == "live" { RS_FUTURE_US } else { RS_PAST_US };
            rev.revoke(token, Some(exp), no_store)
                .unwrap_or_else(|e| panic!("revoke({}): {e}", pt[ti][1]));
        }
        let env = Env {
            snap: &snaps[si],
            now_us: MATRIX_NOW_US,
            revocations: &rev,
            shared_sessions: None,
            shared_versions: None,
        };
        let got = session::validated_session_claims(token, allow_enrollment, &env);
        let got_ok = got.is_some();
        if got_ok {
            accepted += 1;
        }
        for (label, got, want) in [
            ("ok", got_ok.to_string(), ok.clone()),
            ("claims", rs_dump_claims(got.as_ref()), claims.clone()),
        ] {
            if got != want {
                failures.push(format!(
                    "{} s{si} enr={allow_enrollment} rev={mode} {label}: got {got:?} want {want:?}",
                    pt[ti][1]
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "validated_session_claims diverged on {} checks across {} rows:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
    assert!(accepted > 0, "nothing was accepted, so the matrix proves nothing");
}

// Explicitly hand-written session-policy expectations. The corpora above already prove the port
// agrees with Go; these say *why* each rule is worth keeping, and cover the branch the Go harness
// cannot reach — `sharedRedis()` is nil there (`redisgate.go:22` reads its address at boot), so every
// `redisConfirmSharedVersion` line is dead in `claims_matrix.csv` and is exercised here instead.

/// `tokenFromRequest` reads the header first and never falls back.
///
/// A client that sends `Authorization: Bearer garbage` alongside a perfectly good session cookie is
/// **refused**, not silently authenticated as the cookie's session. That is upstream's order
/// (`auth.go:275-283`) and it is the safe one: preferring the header means a stale cookie in a shared
/// browser cannot answer on behalf of a request that explicitly named a different credential.
#[test]
fn bearer_header_suppresses_the_session_cookie() {
    let good = fixture_token("good", "none");
    for (auth, cookie, want) in [
        (None, None, String::new()),
        (Some(""), None, String::new()),
        (Some("Bearer "), None, String::new()),
        // No space after the scheme: not a Bearer value at all, so the cookie is consulted.
        (Some("Bearer"), Some("ck"), "ck".into()),
        (Some("bearer x"), Some("ck"), "ck".into()),
        (Some("Basic Zm86"), Some("ck"), "ck".into()),
        (Some("Bearer x"), Some("ck"), "x".into()),
        (Some("Bearer eyves"), Some("ck"), "eyves".into()),
        // The header value is not trimmed: `Bearer  tok ` yields ` tok `, which then fails strict
        // base64. Only the cookie branch trims.
        (Some("Bearer  tok "), Some("ck"), " tok ".into()),
        (None, Some("  tok  "), "tok".into()),
        (None, Some("\t tok\n"), "tok".into()),
        // An empty header value is not a Bearer match either, so the cookie still counts.
        (Some(""), Some("ck"), "ck".into()),
        // A cookie that is present but empty is still "found": `r.Cookie` returns no error, and the
        // empty token is refused downstream rather than falling back to anything.
        (None, Some(""), String::new()),
    ] {
        let got = session::token_from_request(auth, cookie);
        assert_eq!(got, want, "Authorization={auth:?} cookie={cookie:?}");
    }
    // What the header branch is actually meant to carry.
    assert_eq!(
        session::token_from_request(Some(&format!("Bearer {good}")), None),
        good
    );
}

/// **The fail-open guard.** `auth.go:299-302` exists because Go's HMAC accepts an empty key: with a
/// blank secret *anyone* can sign a token that verifies, and the panel would hand out the primary
/// admin session. `strings.TrimSpace` is part of the check, so "the secret failed to decrypt" and
/// "the operator never set one" are the same case.
///
/// The NBSP and line-separator rows are what an ASCII-only trim loses: the port would treat them as
/// usable secrets and then verify signatures against a key the attacker chose.
#[test]
fn a_blank_secret_never_verifies_anything() {
    let good = fixture_token("good", "none");
    let rev = Revocations::new(ScriptClock(Rc::new(Cell::new(MATRIX_NOW_US))));
    for blank in ["", " ", "   ", "\t", "\n", "\u{a0}", "\u{2028}", " \u{a0}\t "] {
        let snap = Snapshot {
            jwt_secret: blank.as_bytes().to_vec(),
            ..Snapshot::default()
        };
        assert!(
            !accepts(&snap, &good, false, &rev),
            "a secret of {blank:?} was treated as usable"
        );
        // The load-bearing half: a token signed *with* that whitespace key. Dropping
        // `strings.TrimSpace` from the guard still rejects `good` above (wrong signature), so without
        // this row the mutation survives the whole suite.
        let claims = br#"{"iss":"eyvescloud","aud":"eyvescloud-panel","exp":4000000000}"#;
        let forged = mint(blank.as_bytes(), claims);
        assert!(
            gojwt::parse_with_key(&forged, MATRIX_NOW_US, &panel_validation(), gojwt::hmac_keyfunc(blank.as_bytes()))
                .is_valid(),
            "{blank:?} no longer verifies at the library layer, so this row proves nothing"
        );
        assert!(
            !accepts(&snap, &forged, false, &rev),
            "a token signed with the blank secret {blank:?} was accepted"
        );
    }
    // So the loop above is not vacuous: the real secret accepts the same token.
    let snap = Snapshot {
        jwt_secret: b"s3cr3t-aaaa".to_vec(),
        ..Snapshot::default()
    };
    assert!(accepts(&snap, &good, false, &rev), "the reference token was refused");
}

/// A credential containing CR or LF is refused *before* `jwt.Parse`.
///
/// Strict base64url decoding ignores `\r` and `\n` inside a segment, so `crlf` and `newline-tail`
/// verify at the library layer — `jwt_parse.csv` records both valid — and only this check stops them.
/// Without it, any route by which a newline reaches a stored token (a folded header, a config value
/// with a stray LF) is a live session that no log line reproduces.
#[test]
fn newlines_in_the_credential_are_rejected_before_parsing() {
    let snap = Snapshot {
        jwt_secret: b"s3cr3t-aaaa".to_vec(),
        ..Snapshot::default()
    };
    let rev = Revocations::new(ScriptClock(Rc::new(Cell::new(MATRIX_NOW_US))));
    let clean = fixture_token("crlf", "none");
    assert!(
        clean.contains(['\r', '\n']),
        "the crlf token lost its tail, so this test proves nothing"
    );
    assert!(
        gojwt::parse_with_key(
            &clean,
            MATRIX_NOW_US,
            &panel_validation(),
            gojwt::hmac_keyfunc(b"s3cr3t-aaaa")
        )
        .is_valid(),
        "crlf no longer verifies at the library layer"
    );
    assert!(
        !accepts(&snap, &clean, false, &rev),
        "a token ending in CRLF was accepted"
    );
    // Embedded, not just trailing: `ContainsAny`, not `HasSuffix`.
    let embedded = format!("{}\n{}", &clean[..10], &clean[10..]);
    assert!(!accepts(&snap, &embedded, false, &rev));
    assert!(!accepts(&snap, "", false, &rev), "the empty credential");
}

/// `sub_user` wins over `admin_id`, and only sub-users get the legacy grace.
///
/// Three rules a "tidy" rewrite tends to merge into one:
///
/// 1. A token carrying both is judged by the `sub_user` branch alone; `admin_id` is never read
///    (`auth.go:322` returns first). So rotating the sub-user invalidates it even though a *valid*
///    admin identity is sitting in the same claims.
/// 2. A **sub-user** stored at version 0 accepts a token with no `token_version` claim at all.
/// 3. An **extra admin** has no such grace: the claim must be present and equal, even at version 0.
///    Nor is a negative stored version enforced — `> 0` is the only gate, in both branches.
#[test]
fn sub_user_wins_and_only_sub_users_get_the_legacy_grace() {
    let rev = Revocations::new(ScriptClock(Rc::new(Cell::new(MATRIX_NOW_US))));
    let snap = |version: i64, users: Vec<SubUser>, admins: Vec<AdminAccount>| Snapshot {
        jwt_secret: b"s3cr3t-aaaa".to_vec(),
        admin_token_version: version,
        sub_users: users,
        admins,
    };
    let both = fixture_token("both-ids", "none"); // sub_user=alice, admin_id=A1, token_version=3
    // 1.
    assert!(
        accepts(&snap(0, vec![alice_at(3)], vec![admin_at("A1", 9)]), &both, false, &rev),
        "a matching sub_user was refused because the admin_id did not match"
    );
    assert!(
        !accepts(&snap(0, vec![alice_at(4)], vec![admin_at("A1", 3)]), &both, false, &rev),
        "rotating alice left a token valid via its admin_id"
    );
    // 2. legacy grace, sub-users only.
    let legacy = fixture_token("sub-user-no-ver", "none");
    assert!(
        accepts(&snap(0, vec![alice_at(0)], vec![]), &legacy, false, &rev),
        "a never-rotated sub-user rejected a legacy token"
    );
    assert!(
        !accepts(&snap(0, vec![alice_at(3)], vec![]), &legacy, false, &rev),
        "a rotated sub-user accepted a token with no version claim"
    );
    // `-1` is the deletion tombstone. It is not `> 0`, so the *local* check passes a v0 token: the
    // tombstone only bites through the shared signal, which is why that read is not inside the
    // `> 0` branch (see `the_shared_version_signal_can_only_tighten_the_local_verdict`).
    assert!(
        accepts(&snap(0, vec![alice_at(-1)], vec![]), &legacy, false, &rev),
        "the -1 tombstone was enforced in-memory, unlike upstream"
    );
    // 3.
    let admin = fixture_token("admin-id", "none"); // admin_id=A1, token_version=1
    let admin_no_ver = fixture_token("admin-id-space", "none"); // admin_id=" A1 ", no claim
    assert!(accepts(&snap(0, vec![], vec![admin_at("A1", 1)]), &admin, false, &rev));
    // `FindAdminAccountByID` trims before matching, so a padded id still resolves. The corpus cannot
    // see this (`admin-id-space` has no version claim, so it dies either way); a minted token can.
    let padded = mint(
        b"s3cr3t-aaaa",
        br#"{"iss":"eyvescloud","aud":"eyvescloud-panel","exp":4000000000,"admin_id":" A1 ","token_version":1}"#,
    );
    assert!(
        accepts(&snap(0, vec![], vec![admin_at("A1", 1)]), &padded, false, &rev),
        "a space-padded admin_id no longer resolves to its account"
    );
    assert!(
        !accepts(&snap(0, vec![], vec![admin_at(" A1 ", 1)]), &admin, false, &rev),
        "an account stored under a padded id matched the untrimmed claim"
    );
    assert!(
        !accepts(&snap(0, vec![], vec![admin_at("A1", 0)]), &admin, false, &rev),
        "an extra admin at version 0 accepted a token claiming version 1"
    );
    assert!(
        !accepts(&snap(0, vec![], vec![admin_at("A1", 0)]), &admin_no_ver, false, &rev),
        "an extra admin at version 0 accepted a claim-less token, unlike a sub-user"
    );
    // The primary-admin branch: version 0 accepts a claim-less token, any positive version does not,
    // and a negative one enforces nothing.
    let bare = fixture_token("good", "none");
    assert!(accepts(&snap(0, vec![], vec![]), &bare, false, &rev));
    assert!(
        !accepts(&snap(3, vec![], vec![]), &bare, false, &rev),
        "rotating the primary admin password left old tokens valid"
    );
    assert!(
        accepts(&snap(-1, vec![], vec![]), &bare, false, &rev),
        "a negative admin version was enforced, unlike upstream"
    );
}

/// TOTP enrollment tokens are a separate credential class, and `allow_enrollment` is the only thing
/// that distinguishes them from an ordinary login for the same account.
///
/// `via == "totp_enrollment"` is accepted only while the account still *needs* to enroll
/// (`TOTPRequired && !TOTPEnabled`) and only on the route that passes `allowEnrollment = true`. Once
/// enrollment finishes the same token is dead, and an `access_code` session never substitutes for a
/// real TOTP login.
///
/// Both fixture accounts carry the same flags on purpose: the enrollment and `access_code` tokens
/// name **bob** while the ordinary `via:"account"` session names **alice**, and an account missing
/// from the snapshot is rejected by the *lookup* rather than by the TOTP gate — which would make the
/// "password session blocked" assertions pass for the wrong reason.
#[test]
fn totp_enrollment_tokens_expire_when_enrollment_finishes() {
    let rev = Revocations::new(ScriptClock(Rc::new(Cell::new(MATRIX_NOW_US))));
    let snap = |required: bool, enabled: bool| Snapshot {
        jwt_secret: b"s3cr3t-aaaa".to_vec(),
        sub_users: vec![
            SubUser {
                username: b"alice".to_vec(),
                token_version: 3,
                totp_required: required,
                totp_enabled: enabled,
            },
            SubUser {
                username: b"bob".to_vec(),
                token_version: 2,
                totp_required: required,
                totp_enabled: enabled,
            },
        ],
        ..Snapshot::default()
    };
    let enroll = fixture_token("enroll", "none");
    let access = fixture_token("access-code", "none");
    let alice = fixture_token("sub-user", "none");

    // Required, not yet enrolled.
    let s = snap(true, false);
    assert!(accepts(&s, &enroll, true, &rev), "enrollment could not proceed");
    assert!(
        !accepts(&s, &enroll, false, &rev),
        "an enrollment token logged in without the enrollment flag"
    );
    assert!(
        !accepts(&s, &access, true, &rev),
        "an access_code session bypassed a required TOTP"
    );
    assert!(
        !accepts(&s, &alice, true, &rev),
        "a TOTP-required account accepted a password session"
    );
    // Required and enrolled: the half-finished credential is now worthless.
    let s = snap(true, true);
    assert!(
        !accepts(&s, &enroll, true, &rev),
        "an enrollment token outlived enrollment"
    );
    assert!(accepts(&s, &alice, false, &rev));
    assert!(
        !accepts(&s, &access, true, &rev),
        "an access_code session bypassed a required TOTP"
    );
    // Not required at all: nothing to enroll into, so the flag cannot grant it.
    let s = snap(false, false);
    assert!(accepts(&s, &alice, false, &rev));
    assert!(
        !accepts(&s, &enroll, true, &rev),
        "an enrollment token was accepted for a TOTP-free account"
    );
}

/// The shared version signal can only *tighten* the local verdict.
///
/// Three fail-open exits — read error, key absent, value not an integer — and one comparison. The
/// tombstone `-1` is not special-cased: it simply never equals a real `token_version`, which is how a
/// deleted account's tokens die on a replica whose snapshot still lists it.
#[test]
fn the_shared_version_signal_can_only_tighten_the_local_verdict() {
    let rev = Revocations::new(ScriptClock(Rc::new(Cell::new(MATRIX_NOW_US))));
    // alice at version 0: the local check lets a claim-less token through, so only the signal can
    // stop it. That is the whole point of reading Redis outside the `stored > 0` branch.
    let snap = Snapshot {
        jwt_secret: b"s3cr3t-aaaa".to_vec(),
        sub_users: vec![alice_at(0)],
        ..Snapshot::default()
    };
    let legacy = fixture_token("sub-user-no-ver", "none");
    let cases: &[(&str, Result<Option<&[u8]>, &'static str>, bool)] = &[
        ("absent key", Ok(None), true),
        ("store down", Err("redis down"), true),
        ("matching version", Ok(Some(b"0")), true),
        ("rotated away", Ok(Some(b"7")), false),
        ("deletion tombstone", Ok(Some(b"-1")), false),
        // `strconv.Atoi` fails, so upstream fails open rather than locking everyone out because a
        // value was written by hand.
        ("trailing space", Ok(Some(b"3 ")), true),
        ("empty value", Ok(Some(b"")), true),
        ("hex", Ok(Some(b"0x0")), true),
        ("plus-signed zero", Ok(Some(b"+0")), true),
        ("out of int64 range", Ok(Some(b"99999999999999999999")), true),
    ];
    for (label, response, want) in cases {
        let store = Versions::new(match response {
            Ok(Some(v)) => Ok(Some(v.to_vec())),
            Ok(None) => Ok(None),
            Err(e) => Err((*e).to_string()),
        });
        let env = Env {
            snap: &snap,
            now_us: MATRIX_NOW_US,
            revocations: &rev,
            shared_sessions: None,
            shared_versions: Some(&store),
        };
        let got = session::validated_session_claims(&legacy, false, &env).is_some();
        assert_eq!(got, *want, "{label}: shared-version confirmation returned {got}");
        assert_eq!(
            store.last_key(),
            b"eyves:rev:sub:alice".to_vec(),
            "{label}: wrong redis key"
        );
    }

    // The extra-admin branch keys by *username*, not id, and compares the account's own version.
    let snap = Snapshot {
        jwt_secret: b"s3cr3t-aaaa".to_vec(),
        admins: vec![admin_at("A1", 1)],
        ..Snapshot::default()
    };
    let store = Versions::new(Ok(Some(b"2".to_vec())));
    let env = Env {
        snap: &snap,
        now_us: MATRIX_NOW_US,
        revocations: &rev,
        shared_sessions: None,
        shared_versions: Some(&store),
    };
    assert!(
        !session::validated_session_claims(&fixture_token("admin-id", "none"), false, &env).is_some(),
        "a rotated shared version did not invalidate the admin token"
    );
    assert_eq!(store.last_key(), b"eyves:rev:adm:carol".to_vec());
    // Renaming the admin orphans the signal: the key is the *username*, so nothing is stored under
    // the new one any more and the fail-open exit revives the token the previous key had killed.
    let store = Versions::new(Ok(None));
    let snap = Snapshot {
        admins: vec![AdminAccount {
            id: b"A1".to_vec(),
            username: b"carol2".to_vec(),
            token_version: 1,
            disabled: false,
        }],
        ..snap.clone()
    };
    let env = Env {
        snap: &snap,
        now_us: MATRIX_NOW_US,
        revocations: &rev,
        shared_sessions: None,
        shared_versions: Some(&store),
    };
    assert!(
        session::validated_session_claims(&fixture_token("admin-id", "none"), false, &env).is_some(),
        "renaming an admin should not, by itself, invalidate a matching token"
    );
    assert_eq!(store.last_key(), b"eyves:rev:adm:carol2".to_vec());

    // The primary-admin branch uses the global key, and only when the stored version is non-zero.
    let snap = Snapshot {
        jwt_secret: b"s3cr3t-aaaa".to_vec(),
        admin_token_version: 3,
        ..Snapshot::default()
    };
    let store = Versions::new(Ok(None));
    let env = Env {
        snap: &snap,
        now_us: MATRIX_NOW_US,
        revocations: &rev,
        shared_sessions: None,
        shared_versions: Some(&store),
    };
    // `sub-user` names alice, who does not exist in this snapshot, so the sub-user branch rejects
    // the token outright — it does not fall through to the admin branch.
    assert!(
        session::validated_session_claims(&fixture_token("sub-user", "none"), false, &env).is_none(),
        "an unknown sub_user fell through to the primary-admin branch"
    );
    assert_eq!(store.calls(), 0, "an unknown sub-user must not consult Redis");
    // A token that never reaches the policy at all — expired, so `jwt.Parse` fails — consults
    // nothing either.
    assert!(
        session::validated_session_claims(&fixture_token("exp-past", "none"), false, &env).is_none(),
        "exp-past fails the library check, so nothing should be consulted"
    );
    assert_eq!(store.calls(), 0);
    // The global key is read only past the `> 0` gate, so version 0 must not consult it at all.
    let bare = fixture_token("good", "none");
    let store = Versions::new(Ok(Some(b"9".to_vec())));
    let quiet = Env {
        snap: &Snapshot {
            jwt_secret: b"s3cr3t-aaaa".to_vec(),
            ..Snapshot::default()
        },
        now_us: MATRIX_NOW_US,
        revocations: &rev,
        shared_sessions: None,
        shared_versions: Some(&store),
    };
    assert!(session::validated_session_claims(&bare, false, &quiet).is_some());
    assert_eq!(store.calls(), 0, "admin_token_version 0 must not consult Redis");
    // `sub-user-empty` carries an empty `sub_user`, so `claim_str` skips that branch, and it carries
    // no `admin_id` either: it is the one fixture token that lands on the *primary admin* branch with
    // a `token_version` claim to compare — which is what the global key needs.
    let ver = fixture_token("sub-user-empty", "none"); // token_version 3, matching admin_token_version
    let snap = Snapshot {
        jwt_secret: b"s3cr3t-aaaa".to_vec(),
        admin_token_version: 3,
        ..Snapshot::default()
    };
    let store = Versions::new(Ok(Some(b"3".to_vec())));
    let env = Env {
        snap: &snap,
        now_us: MATRIX_NOW_US,
        revocations: &rev,
        shared_sessions: None,
        shared_versions: Some(&store),
    };
    assert!(
        session::validated_session_claims(&ver, false, &env).is_some(),
        "the global admin key was not confirmed"
    );
    assert_eq!(store.last_key(), b"eyves:rev:admver".to_vec());
    // A disagreement on the global key kills the same token; the local version alone would pass it.
    let store = Versions::new(Ok(Some(b"4".to_vec())));
    let env = Env {
        snap: &snap,
        now_us: MATRIX_NOW_US,
        revocations: &rev,
        shared_sessions: None,
        shared_versions: Some(&store),
    };
    assert!(
        session::validated_session_claims(&ver, false, &env).is_none(),
        "a rotated global admin version did not invalidate the token"
    );
    assert_eq!(store.last_key(), b"eyves:rev:admver".to_vec());
}

/// A logout is honoured before any account state is consulted, and it is keyed by the raw token.
///
/// `sessionRevoked` runs at `auth.go:313`, ahead of every branch, so a revoked token is refused even
/// under a scenario that would otherwise accept it. Revoking a token whose `exp` has already gone by
/// writes nothing at all — which is why the corpus's `past` mode stays usable.
#[test]
fn a_revoked_token_is_refused_before_the_account_is_consulted() {
    let snap = Snapshot {
        jwt_secret: b"s3cr3t-aaaa".to_vec(),
        sub_users: vec![alice_at(3)],
        ..Snapshot::default()
    };
    let live = fixture_token("sub-user", "live");
    let past = fixture_token("sub-user", "past");
    let none = fixture_token("sub-user", "none");
    let rev = Revocations::new(ScriptClock(Rc::new(Cell::new(MATRIX_NOW_US))));
    let no_store: Option<&dyn SharedRevocations> = None;
    assert!(accepts(&snap, &past, false, &rev), "baseline");
    rev.revoke(&past, Some(RS_PAST_US), no_store)
        .expect("revoking a dead token is not an error");
    assert!(
        rev.snapshot().is_empty(),
        "revoking an expired token wrote {:?}",
        rev.snapshot()
    );
    assert!(
        accepts(&snap, &past, false, &rev),
        "the `past` early-return path no longer leaves the token usable"
    );
    rev.revoke(&live, Some(RS_FUTURE_US), no_store)
        .expect("revoke a live token");
    assert!(!accepts(&snap, &live, false, &rev), "logout did not take effect");
    // No account state can rescue it: the check precedes the lookup.
    assert!(!accepts(&Snapshot::default(), &live, false, &rev));
    // The table is keyed by the token, so a differently-signed copy of the same claims is untouched.
    assert!(accepts(&snap, &none, false, &rev));
}

/// HMAC-SHA256 over `sha2`, i.e. Go's `crypto/hmac` construction, used to **mint** credentials the
/// corpus does not carry. `policy_tokens.csv` is the input to every replay, and it is written by the
/// Go harness — which signs with the reference secret and with one wrong secret. Two fail-open guards
/// need a third kind of key, one no corpus row has: a token signed with the *whitespace* secret the
/// panel is supposed to refuse outright, and a token whose identity claim is padded with spaces.
/// Without those, deleting the guard leaves the suite green, because the attacker's signature still
/// has to match — and matching is not what those guards are for.
///
/// The minter is checked against the corpus mint-first ([`mint_produces_what_the_go_harness_signed`]):
/// re-signing the decoded claims of `jwt_parse.csv` must reproduce the original bytes. If `sha2`'s
/// block padding, the base64url alphabet or the JSON number form were wrong, that assertion fails and
/// nothing below trusts this function.
fn mint(secret: &[u8], claims_json: &[u8]) -> String {
    let header = br#"{"alg":"HS256","typ":"JWT"}"#;
    let signing_input = format!(
        "{}.{}",
        base64_url_nopad(header),
        base64_url_nopad(claims_json)
    );
    let sig = hmac_sha256(secret, signing_input.as_bytes());
    format!("{signing_input}.{}", base64_url_nopad(&sig))
}

/// `base64.RawURLEncoding.EncodeToString`.
fn base64_url_nopad(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(T[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(T[n as usize & 63] as char);
        }
    }
    out
}

/// `crypto/hmac.New(sha256.New, key)`: block size 64, 0x36/0x5c pads, key hashed when too long.
fn hmac_sha256(key: &[u8], message: &[u8]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let mut k = key.to_vec();
    if k.len() > 64 {
        k = Sha256::digest(&k).to_vec();
    }
    k.resize(64, 0);
    let inner: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
    let outer: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
    let mut h = Sha256::new();
    h.update(&inner);
    h.update(message);
    let mid = h.finalize();
    let mut h = Sha256::new();
    h.update(&outer);
    h.update(mid);
    h.finalize().to_vec()
}

/// The minter must be byte-identical to the Go harness's signer, or the tests that use it prove
/// nothing about the panel and everything about a private convention.
#[test]
fn mint_produces_what_the_go_harness_signed() {
    let secret = b"s3cr3t-aaaa";
    let mut checked = 0;
    for row in records("jwt_parse.csv") {
        let name = &row[0];
        // Only the rows the reference secret signed and that actually verified: those are the ones
        // whose exact bytes the corpus pins. `row[2]` is the secret column, `row[4]` the verdict.
        if row[4] != "true" || row[2] != "s3cr3t-aaaa" {
            continue;
        }
        let token = String::from_utf8(rs_unescape(&row[1])).expect("token utf8");
        let parts: Vec<&str> = token.split('.').collect();
        let &[header, claims, signature] = parts.as_slice() else {
            continue;
        };
        // Canonical segments only: `newline-tail` and `crlf` carry a trailing CR/LF that strict
        // base64url ignores, so they verify yet are not what any signer would have emitted.
        let (Ok(header), Ok(claims), Ok(sig_bytes)) = (
            base64_url_decode(header),
            base64_url_decode(claims),
            base64_url_decode(signature),
        ) else {
            continue;
        };
        if base64_url_nopad(&sig_bytes) != signature {
            continue;
        }
        // Skip anything not signed over the stock header — `hs512`, `hdr-alg-dup-none-first` and the
        // rest carry a different first segment, so re-signing them with HS256 is not a comparison.
        if header != br#"{"alg":"HS256","typ":"JWT"}"# {
            continue;
        }
        // Re-signing must reproduce the whole token, signature included.
        if mint(secret, &claims) != token {
            panic!(
                "mint() disagrees with the Go signer on {name}: minted {:?} want {token:?}",
                mint(secret, &claims)
            );
        }
        checked += 1;
    }
    assert!(checked > 10, "only {checked} corpus tokens were usable to check mint(), so the \
                           cross-check is vacuous");
}

/// The decoding half of [`mint`], so the cross-check reads the claims out of the fixture rather than
/// assuming a particular JSON spelling.
fn base64_url_decode(s: &str) -> Result<Vec<u8>, ()> {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut acc: u32 = 0;
    let mut bits = 0;
    let mut out = Vec::new();
    for &c in s.as_bytes() {
        let v = T.iter().position(|&x| x == c).ok_or(())? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xff) as u8);
        }
    }
    if bits != 0 && (acc & ((1 << bits) - 1)) != 0 {
        return Err(());
    }
    Ok(out)
}

/// A policy token from `policy_tokens.csv`, by name and revocation mode.
fn fixture_token(name: &str, mode: &str) -> String {
    let row = records("policy_tokens.csv")
        .into_iter()
        .find(|r| r[1] == name && r[2] == mode)
        .unwrap_or_else(|| panic!("policy_tokens.csv has no {name}/{mode} row"));
    String::from_utf8(rs_unescape(&row[3]))
        .unwrap_or_else(|e| panic!("policy token {name}/{mode}: not UTF-8: {e}"))
}

/// `validated_session_claims` with no shared stores, i.e. the single-node configuration.
fn accepts(
    snap: &Snapshot, token: &str, allow_enrollment: bool, rev: &Revocations<ScriptClock>,
) -> bool {
    let env = Env {
        snap,
        now_us: MATRIX_NOW_US,
        revocations: rev,
        shared_sessions: None,
        shared_versions: None,
    };
    session::validated_session_claims(token, allow_enrollment, &env).is_some()
}

fn alice_at(token_version: i64) -> SubUser {
    SubUser {
        username: b"alice".to_vec(),
        token_version,
        totp_required: false,
        totp_enabled: false,
    }
}

fn admin_at(id: &str, token_version: i64) -> AdminAccount {
    AdminAccount {
        id: id.as_bytes().to_vec(),
        username: b"carol".to_vec(),
        token_version,
        disabled: false,
    }
}

/// Stand-in for `redisclient.Client` on the version-signal path, recording the key it was asked for
/// so a wrong prefix shows up as a failure rather than as a silent fail-open.
struct Versions {
    response: Result<Option<Vec<u8>>, String>,
    calls: Cell<usize>,
    last_key: RefCell<Vec<u8>>,
}

impl Versions {
    fn new(response: Result<Option<Vec<u8>>, String>) -> Self {
        Self {
            response,
            calls: Cell::new(0),
            last_key: RefCell::new(Vec::new()),
        }
    }

    fn last_key(&self) -> Vec<u8> {
        self.last_key.borrow().clone()
    }

    fn calls(&self) -> usize {
        self.calls.get()
    }
}

impl session::SharedVersions for Versions {
    fn get_version(&self, key: &[u8]) -> Result<Option<Vec<u8>>, String> {
        self.calls.set(self.calls.get() + 1);
        *self.last_key.borrow_mut() = key.to_vec();
        self.response.clone()
    }
}

// --------------------------------------------------------------------------- RS-06c: rbac + apiratelimit

/// Decodes an `rsEscape`d fixture field as text. Every rbac/ratelimit fixture field is ASCII after
/// escaping, so the only way this panics is a corrupt corpus — which is exactly what should be loud.
fn rs_text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|e| panic!("rs_unescape produced invalid UTF-8: {e}"))
}

/// `rbac_roles.csv` — `BuiltinRoles`, `AllPermissions` and every `AdminConsoleRole` hit, element by
/// element. The matrix test below would still pass if a transcription dropped one permission from a
/// 26-entry list *and* the same entry from the probe set; this one cannot.
#[test]
fn rbac_role_definitions_match_upstream() {
    let builtin = eyves_auth::rbac::builtin_roles();
    let all = eyves_auth::rbac::all_permissions();
    let mut failures = Vec::new();
    for (i, row) in records("rbac_roles.csv").iter().enumerate() {
        let (kind, key, id, name, perms) = (row[0].as_str(), &row[1], &row[2], &row[3], &row[4]);
        let got: Option<eyves_auth::rbac::Role> = match kind {
            "builtin" => builtin.get(key.parse::<usize>().expect("builtin index")).cloned(),
            "console" => eyves_auth::rbac::admin_console_role(&rs_text(rs_unescape(key))),
            "allperms" => {
                let idx = key.parse::<usize>().expect("allperms index");
                let want = rs_text(rs_unescape(id));
                let got = all.get(idx).map(|p| (*p).to_string()).unwrap_or_default();
                if got != want {
                    failures.push(format!("row {i} allperms[{idx}]: {got:?} != {want:?}"));
                }
                None
            }
            other => panic!("rbac_roles.csv row {i}: unknown kind {other:?}"),
        };
        let Some(got) = got else { continue };
        // Go escaped the joined list, so splitting the decoded field is the inverse operation; no
        // permission in rbac.go contains a '|'.
        let want_perms: Vec<String> = if perms.is_empty() {
            Vec::new()
        } else {
            rs_text(rs_unescape(perms)).split('|').map(str::to_string).collect()
        };
        for (label, g, w) in [
            ("id", got.id.clone(), rs_text(rs_unescape(id))),
            ("name", got.name.clone(), rs_text(rs_unescape(name))),
            ("permissions", got.permissions.join("|"), want_perms.join("|")),
        ] {
            if g != w {
                failures.push(format!("row {i} {kind} {label}: {g:?} != {w:?}"));
            }
        }
    }
    assert_eq!(
        failures.len(),
        0,
        "rbac_roles.csv: {} mismatches\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `rbac_perm.csv` — 19 granted sets x 52 permission points through `Role.HasPermission`.
#[test]
fn rbac_permission_matrix_matches_upstream() {
    let mut failures = Vec::new();
    let mut allowed = 0usize;
    for (i, row) in records("rbac_perm.csv").iter().enumerate() {
        let n = row[1].parse::<usize>().expect("granted_n");
        let permissions: Vec<String> = if n == 0 {
            Vec::new()
        } else {
            row[2].split('|').map(|p| rs_text(rs_unescape(p))).collect()
        };
        assert_eq!(permissions.len(), n, "row {i}: granted_n does not match the granted list");
        let role = eyves_auth::rbac::Role {
            id: rs_text(rs_unescape(&row[0])),
            name: String::new(),
            permissions,
        };
        let perm = rs_text(rs_unescape(&row[3]));
        let got = role.has_permission(&perm);
        if got {
            allowed += 1;
        }
        let want = row[4].parse::<bool>().expect("allow");
        if got != want {
            failures.push(format!("row {i} {:?} x {perm:?}: {got} != {want}", role.permissions));
        }
    }
    assert_eq!(
        failures.len(),
        0,
        "rbac_perm.csv: {} mismatches\n{}",
        failures.len(),
        failures.join("\n")
    );
    // Provenance, not a contract: the builtin admin role alone contributes 52 allowances.
    assert!(allowed > 200, "unexpectedly thin matrix: {allowed} allowances");
}

/// `rbac_lookup.csv` — `AdminConsoleRole` and `MigrateLegacyRole` over the whitespace, case and
/// non-ASCII inputs.
#[test]
fn rbac_role_lookup_matches_upstream() {
    let mut failures = Vec::new();
    for (i, row) in records("rbac_lookup.csv").iter().enumerate() {
        let (func, input, ok, out) = (row[0].as_str(), &row[1], &row[2], &row[3]);
        let input = rs_text(rs_unescape(input));
        let (got_ok, got_out) = match func {
            "console" => match eyves_auth::rbac::admin_console_role(&input) {
                Some(r) => (
                    true,
                    format!("{}|{}|{}", r.id, r.name, r.permissions.join("|")),
                ),
                None => (false, String::new()),
            },
            "legacy" => (true, eyves_auth::rbac::migrate_legacy_role(&input).to_string()),
            other => panic!("rbac_lookup.csv row {i}: unknown fn {other:?}"),
        };
        let want_out = rs_text(rs_unescape(out));
        if got_ok != ok.parse::<bool>().expect("ok") || got_out != want_out {
            failures.push(format!(
                "row {i} {func}({input:?}): got ({got_ok}, {got_out:?}), want ({ok}, {want_out:?})"
            ));
        }
    }
    assert_eq!(
        failures.len(),
        0,
        "rbac_lookup.csv: {} mismatches\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `rbac_authorize.csv` — Engine scripts, compared on the setup trace (including the three Go error
/// messages), the verdict, the `Source` and the verbatim `Reason`.
#[test]
fn rbac_authorize_scripts_match_upstream() {
    let mut failures = Vec::new();
    for row in records("rbac_authorize.csv").iter() {
        let script = rs_text(rs_unescape(&row[0]));
        let ops = rs_text(rs_unescape(&row[1]));
        let want_trace = rs_text(rs_unescape(&row[2]));
        let mut engine = eyves_auth::rbac::Engine::new();
        let mut trace: Vec<String> = Vec::new();
        let mut decision: Option<eyves_auth::rbac::Decision> = None;
        for op in ops.split(';') {
            let f: Vec<&str> = op.split('|').collect();
            match f[0] {
                "R" => {
                    let role = eyves_auth::rbac::Role {
                        id: f[1].to_string(),
                        name: f[2].to_string(),
                        permissions: f[3..].iter().map(|p| (*p).to_string()).collect(),
                    };
                    trace.push(format!(
                        "R={}",
                        match engine.upsert_role(role) {
                            Ok(()) => "ok".to_string(),
                            Err(e) => e.go_message().to_string(),
                        }
                    ));
                }
                "G" => {
                    let grant = eyves_auth::rbac::ResourceGrant {
                        subject: f[1].to_string(),
                        resource_type: f[2].to_string(),
                        resource_id: f.get(3).copied().unwrap_or_default().to_string(),
                        permissions: f[4..].iter().map(|p| (*p).to_string()).collect(),
                    };
                    trace.push(format!(
                        "G={}",
                        match engine.add_grant(grant) {
                            Ok(()) => "ok".to_string(),
                            Err(e) => e.go_message().to_string(),
                        }
                    ));
                }
                "Q" => trace.push(format!("Q={}", engine.get_role(f[1]).is_some())),
                "A" => {
                    decision = Some(engine.authorize(f[1], f[2], f[3], f[4], f[5]));
                }
                other => panic!("script {script}: unknown op {other:?}"),
            }
        }
        let got = decision.unwrap_or_else(|| panic!("script {script}: no Authorize op"));
        for (label, g, w) in [
            ("trace", trace.join(","), want_trace),
            ("allow", got.allow.to_string(), row[3].clone()),
            ("source", got.source.as_str().to_string(), rs_text(rs_unescape(&row[4]))),
            ("reason", got.reason.clone(), rs_text(rs_unescape(&row[5]))),
        ] {
            if g != w {
                failures.push(format!("script {script} {label}: {g:?} != {w:?}"));
            }
        }
    }
    assert_eq!(
        failures.len(),
        0,
        "rbac_authorize.csv: {} mismatches\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `ratelimit_corpus.csv` — the limiter scripts, compared op by op plus the final bucket count.
#[test]
fn ratelimit_scripts_match_upstream() {
    let mut failures = Vec::new();
    for (i, row) in records("ratelimit_corpus.csv").iter().enumerate() {
        let script = row[0].clone();
        let mut limiter = eyves_auth::ratelimit::Limiter::new();
        let mut trace: Vec<String> = Vec::new();
        for op in row[1].split(';') {
            let f: Vec<&str> = op.split('|').collect();
            match f[0] {
                "a" | "k" => {
                    let per = f[2].parse::<i32>().expect("perMinute");
                    let now = f[3].parse::<i64>().expect("t_us");
                    let got = if f[0] == "a" {
                        limiter.allow(f[1], per, now)
                    } else {
                        limiter.allow_key(f[1], per, now)
                    };
                    trace.push(got.to_string());
                }
                "K" => {
                    let n = f[1].parse::<usize>().expect("n");
                    let per = f[2].parse::<i32>().expect("perMinute");
                    let now = f[3].parse::<i64>().expect("t_us");
                    let allowed = (0..n)
                        .filter(|k| limiter.allow_key(&format!("g{k}"), per, now))
                        .count();
                    trace.push(format!("G={allowed}/{n}"));
                }
                "r" => {
                    let now = f[2].parse::<i64>().expect("t_us");
                    trace.push(limiter.retry_after_us(f[1], now).to_string());
                }
                "c" => trace.push(format!("b={}", limiter.bucket_count())),
                other => panic!("script {script} row {i}: unknown op {other:?}"),
            }
        }
        for (label, g, w) in [
            ("trace", trace.join(","), row[2].clone()),
            ("buckets", limiter.bucket_count().to_string(), row[3].clone()),
        ] {
            if g != w {
                failures.push(format!("script {script} {label}: {g:?} != {w:?}"));
            }
        }
    }
    assert_eq!(
        failures.len(),
        0,
        "ratelimit_corpus.csv: {} mismatches\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Hand-written, not a replay: the fail-closed rules that make the admin console safe. The corpus
/// cannot show their *absence* — a port that returned `admin` for an unknown role would still match
/// every row it has, because upstream has no such row.
#[test]
fn rbac_unknown_roles_fail_closed_and_owner_is_not_platform_admin() {
    // 1. Every unrecognised admin role is `None`, which callers must read as deny. "owner" is in
    //    that list on purpose: it is a *platform* role, and treating it as an admin-console role is
    //    the escalation rbac.go:324 exists to prevent. The padded and cased forms are valid because
    //    Go trims (Unicode White_Space, not just ASCII) and simple-folds before matching.
    for bad in ["root", "superadmin", "readonly2", "view", "0", "owner", "administrator", "op", "adm\u{200b}in", "readonly\u{feff}"] {
        assert!(
            eyves_auth::rbac::admin_console_role(bad).is_none(),
            "admin_console_role({bad:?}) must be None"
        );
    }
    for valid in ["ADMIN", " Operator ", "\u{b}READONLY\u{c}", "\u{3000}admin", "read\u{a0}", "viewer"] {
        assert!(
            eyves_auth::rbac::admin_console_role(valid).is_some(),
            "admin_console_role({valid:?}) must resolve to a role"
        );
    }
    // 2. The empty role is admin (upstream compatibility), and that is the ONLY fail-open branch.
    let empty = eyves_auth::rbac::admin_console_role("").expect("empty role is admin upstream");
    assert_eq!(empty.id, "admin");
    assert!(empty.has_permission(eyves_auth::rbac::PERM_ADMIN_ACCESS));

    // 3. `owner` — the tenant role — must never reach the admin plane. This is the exact mistake
    //    rbac.go:324 documents, so it is asserted directly rather than through the matrix.
    let owner = builtin_role("owner");
    assert!(!owner.has_permission(eyves_auth::rbac::PERM_ADMIN_ACCESS));
    assert!(!owner.has_permission(eyves_auth::rbac::PERM_SYSTEM_SETTINGS));
    assert!(!owner.has_permission(eyves_auth::rbac::PERM_AUDIT_SETTINGS));
    assert!(!owner.has_permission(eyves_auth::rbac::PERM_TENANT_MANAGE));
    assert!(!owner.has_permission(eyves_auth::rbac::PERM_IMAGE_MANAGE));
    assert!(owner.has_permission(eyves_auth::rbac::PERM_CONTAINER_CREATE));
    // AdminConsoleRole("owner") is not a console role at all, and MigrateLegacyRole keeps them apart.
    assert!(eyves_auth::rbac::admin_console_role("owner").is_none());
    assert_eq!(eyves_auth::rbac::migrate_legacy_role("owner"), "owner");
    assert_eq!(eyves_auth::rbac::migrate_legacy_role("OWNER"), "owner");
    assert_eq!(eyves_auth::rbac::migrate_legacy_role("unknown"), "readonly");
    assert_eq!(eyves_auth::rbac::migrate_legacy_role(""), "admin");

    // 4. Grants cannot use the prefix form, so a `container:*` grant widens nothing.
    let mut engine = eyves_auth::rbac::Engine::new();
    engine
        .add_grant(eyves_auth::rbac::ResourceGrant {
            subject: "u".into(),
            resource_type: "container".into(),
            resource_id: String::new(),
            permissions: vec!["container:*".into()],
        })
        .expect("valid grant");
    // Both probes are points the `readonly` role does *not* hold, so a hit here can only come from
    // the grant loop.
    for perm in [
        eyves_auth::rbac::PERM_CONTAINER_DELETE,
        eyves_auth::rbac::PERM_CONTAINER_POWER,
        "container:",
    ] {
        let d = engine.authorize("u", "readonly", "container", "c1", perm);
        if perm == "container:" {
            // readonly does not hold `container:` either, so this is a plain deny.
            assert!(!d.allow, "{perm} unexpectedly allowed");
            continue;
        }
        assert!(!d.allow, "grant with {perm:?} as a prefix widened to {d:?}");
    }
    // The same subject with a bare `*` grant does allow — proving the denial above is the matcher,
    // not the loop.
    engine
        .add_grant(eyves_auth::rbac::ResourceGrant {
            subject: "u".into(),
            resource_type: "container".into(),
            resource_id: String::new(),
            permissions: vec!["*".into()],
        })
        .expect("valid grant");
    let d = engine.authorize("u", "readonly", "container", "c1", eyves_auth::rbac::PERM_CONTAINER_DELETE);
    assert!(d.allow && d.source == eyves_auth::rbac::Source::Grant, "{d:?}");
}

fn builtin_role(id: &str) -> eyves_auth::rbac::Role {
    eyves_auth::rbac::builtin_roles()
        .into_iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("no builtin role {id}"))
}

/// Hand-written, not a replay: the two anti-abuse properties of the limiter that a counter-based
/// rewrite would break, plus the audit-relevant fact that a denial never grows the map.
#[test]
fn ratelimit_denied_requests_do_not_extend_the_window_or_create_buckets() {
    let t0 = 1_700_000_000_000_000i64;
    let minute = eyves_auth::ratelimit::WINDOW_SECONDS * 1_000_000;

    // 1. An unknown key with perMinute <= 0 is unlimited and must not create a bucket at all:
    //    otherwise anonymous traffic grows the map (memory DoS) even though it is never limited.
    let mut limiter = eyves_auth::ratelimit::Limiter::new();
    for _ in 0..1000 {
        assert!(limiter.allow_key("attacker", 0, t0));
        assert!(limiter.allow("attacker", -1, t0));
    }
    assert_eq!(limiter.bucket_count(), 0, "unlimited traffic created buckets");

    // 2. Denied requests are not recorded: the wait cannot be pushed out by flooding.
    let mut limiter = eyves_auth::ratelimit::Limiter::new();
    assert!(limiter.allow_key("k", 2, t0));
    assert!(limiter.allow_key("k", 2, t0 + 1));
    for i in 0..500 {
        assert!(!limiter.allow_key("k", 2, t0 + i));
        let wait = limiter.retry_after_us("key:k", t0 + i);
        assert!(wait <= minute, "RetryAfter grew to {wait} from a flood");
    }
    // 3. The window is sliding and the boundary is strict: at t0+minute-1 the entry from t0 is still
    //    inside (cutoff = t0-1), one microsecond later it is exactly *on* the cutoff and Go's
    //    `t.After(cutoff)` drops it, freeing precisely one slot.
    assert!(!limiter.allow_key("k", 2, t0 + minute - 1));
    assert!(limiter.allow_key("k", 2, t0 + minute));
    // 4. RetryAfter waits for the *oldest retained* entry (t0+1 here), not for the newest, so the
    //    remaining wait is one microsecond — a counter-based rewrite could only say "60 s".
    assert_eq!(limiter.retry_after_us("key:k", t0 + minute), 1);
    assert!(!limiter.allow_key("k", 2, t0 + minute));
    assert!(limiter.allow_key("k", 2, t0 + minute + 2));
}

// ---------------------------------------------------------------- RS-06d: internal/sts

/// `rsEscape` from `sts/rustoracle_test.go:95-121`. It is *not* the `rs_escape` above: the sts
/// harness additionally hides the three field separators (`,`, `;`, `|`) as `\x2c`, `\x3b`, `\x7c`,
/// because the ARN grammar and the token JSON are full of them, and a Go `csv.Writer` quotes a field
/// for a comma but not for a semicolon. Both sides of an sts comparison therefore run through this
/// function; feeding a column through `rs_unescape` and comparing raw text would silently accept a
/// Rust value that dropped the separator the corpus was carrying.
fn rs_sts_escape(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for &c in bytes {
        match c {
            b'\\' => out.push_str(r"\\"),
            b'"' => out.push_str(r#"\""#),
            b'\n' => out.push_str(r"\n"),
            b'\r' => out.push_str(r"\r"),
            b',' => out.push_str(r"\x2c"),
            b';' => out.push_str(r"\x3b"),
            b'|' => out.push_str(r"\x7c"),
            0x20..=0x7e => out.push(c as char),
            _ => out.push_str(&format!(r"\x{c:02x}")),
        }
    }
    out
}

/// `rsMaskIssuedAt` from the Go harness, applied to a Rust-produced token body.
fn mask_issued_at(body: &[u8]) -> Vec<u8> {
    const MARKER: &[u8] = b"\"issued_at\":";
    let at = match body.windows(MARKER.len()).position(|w| w == MARKER) {
        Some(at) => at,
        None => return body.to_vec(),
    };
    let mut end = at + MARKER.len();
    while end < body.len() && body[end].is_ascii_digit() {
        end += 1;
    }
    let mut out = body[..at + MARKER.len()].to_vec();
    out.push(b'@');
    out.extend_from_slice(&body[end..]);
    out
}

/// `base64.StdEncoding.DecodeString`, strict about padding. It exists only so the upstream
/// `TestSessionTokenIsBase64` replay can assert the round trip against a second implementation.
fn base64_std_decode(s: &str) -> Option<Vec<u8>> {
    fn value(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some(u32::from(c - b'A')),
            b'a'..=b'z' => Some(u32::from(c - b'a') + 26),
            b'0'..=b'9' => Some(u32::from(c - b'0') + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let src = s.as_bytes();
    if src.is_empty() || src.len() % 4 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(src.len() / 4 * 3);
    for chunk in src.chunks(4) {
        let pad = chunk.iter().filter(|c| **c == b'=').count();
        if pad > 2 {
            return None;
        }
        let mut q = [0u32; 4];
        for (i, &c) in chunk.iter().enumerate() {
            if c == b'=' {
                if i < 2 || chunk[i - 1] != b'=' {
                    return None;
                }
                continue;
            }
            if i >= 4 - pad {
                return None;
            }
            q[i] = value(c)?;
        }
        let n = (q[0] << 18) | (q[1] << 12) | (q[2] << 6) | q[3];
        out.push((n >> 16) as u8);
        if pad < 2 {
            out.push((n >> 8) as u8);
        }
        if pad < 1 {
            out.push(n as u8);
        }
    }
    Some(out)
}

/// `sts_arn.csv`: `parseRoleArn` (`sts.go:142-163`) over 45 ARNs, on both the returned pair and the
/// verbatim error text — which `AssumeRole` wraps as `invalid role arn: %w` (`sts.go:56`) before
/// `api/sts.go:69` puts it in a 400 body.
///
/// Every column of `sts_*.csv` was written through [`rs_sts_escape`], so each expected value is
/// compared against that same function applied to the Rust output, and only the input columns are
/// brought back to raw bytes with [`rs_unescape`]. Nothing here compares raw text to an escaped
/// column: a token body legitimately contains commas and quotes, and an unescaped expectation would
/// make those bytes invisible to the assertion.
#[test]
fn sts_parse_role_arn_matches_upstream() {
    let mut failures = Vec::new();
    for row in records("sts_arn.csv") {
        let arn = rs_text(rs_unescape(&row[0]));
        let want_err = row[3].clone();
        let got = eyves_auth::sts::parse_role_arn(&arn);
        if want_err.is_empty() {
            match got {
                Ok((account, role)) => {
                    for (label, g, w) in [
                        ("account", rs_sts_escape(account.as_bytes()), row[1].clone()),
                        ("role", rs_sts_escape(role.as_bytes()), row[2].clone()),
                    ] {
                        if g != w {
                            failures.push(format!("parseRoleArn({arn:?}) {label}: {g:?} != {w:?}"));
                        }
                    }
                }
                Err(e) => {
                    failures.push(format!("parseRoleArn({arn:?}): Rust said {e}, Go accepted it"))
                }
            }
            continue;
        }
        match got {
            Err(e) => {
                let g = rs_sts_escape(e.message().as_bytes());
                if g != want_err {
                    failures.push(format!("parseRoleArn({arn:?}): {g:?} != {want_err:?}"));
                }
            }
            Ok((account, role)) => {
                failures.push(format!(
                    "parseRoleArn({arn:?}): Rust returned {account:?}/{role:?}, Go said {want_err:?}"
                ))
            }
        }
    }
    assert_eq!(
        failures.len(),
        0,
        "sts_arn.csv: {} mismatches\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `sts_identity.csv`: `GetCallerIdentity` (`sts.go:336-351`). The projected ARN and principal id are
/// what a later policy evaluation matches on, so a formatting slip here is an authorization change.
#[test]
fn sts_caller_identity_matches_upstream() {
    let mut failures = Vec::new();
    for row in records("sts_identity.csv") {
        let role_arn = rs_text(rs_unescape(&row[0]));
        let session_name = rs_text(rs_unescape(&row[1]));
        let id = rs_text(rs_unescape(&row[2]));
        let got = eyves_auth::sts::get_caller_identity(&role_arn, &session_name, &id);
        for (label, g, w) in [
            ("account", rs_sts_escape(got.account.as_bytes()), row[3].clone()),
            ("arn", rs_sts_escape(got.arn.as_bytes()), row[4].clone()),
            ("principal_id", rs_sts_escape(got.principal_id.as_bytes()), row[5].clone()),
        ] {
            if g != w {
                failures.push(format!(
                    "GetCallerIdentity({role_arn:?},{session_name:?},{id:?}) {label}: {g:?} != {w:?}"
                ));
            }
        }
    }
    assert_eq!(
        failures.len(),
        0,
        "sts_identity.csv: {} mismatches\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `sts_trust.csv`: 88 documents x (`ValidateTrustPolicy` once, then `evaluateTrustPolicy` x 15
/// principals). One call per row; the `kind` column says which, because `"*"` is both the validate
/// placeholder and a real principal in `rsPrincipals`.
#[test]
fn sts_trust_policy_matches_upstream() {
    let mut failures = Vec::new();
    let mut validated = 0usize;
    let mut evaluated = 0usize;
    for row in records("sts_trust.csv") {
        let doc = rs_text(rs_unescape(&row[0]));
        let principal = rs_text(rs_unescape(&row[1]));
        let head: String = doc.chars().take(90).collect();
        let (got, want, kind) = match row[4].as_str() {
            "validate" => {
                validated += 1;
                (eyves_auth::sts::validate_trust_policy(&doc), row[2].clone(), "ValidateTrustPolicy")
            }
            "evaluate" => {
                evaluated += 1;
                (
                    eyves_auth::sts::evaluate_trust_policy(&doc, &principal),
                    row[3].clone(),
                    "evaluateTrustPolicy",
                )
            }
            other => panic!("sts_trust.csv: unknown kind {other:?}"),
        };
        let got = got
            .map_err(|e| e.message().to_string())
            .err()
            .unwrap_or_default();
        if rs_sts_escape(got.as_bytes()) != want {
            failures.push(format!("{kind}({head}, {principal:?}): {got:?} != {want:?}"));
        }
    }
    assert_eq!(validated, 88, "sts_trust.csv: validate rows");
    assert_eq!(evaluated, 1320, "sts_trust.csv: evaluate rows");
    assert_eq!(
        failures.len(),
        0,
        "sts_trust.csv: {} mismatches\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `sts_token.csv`: `generateSessionToken` (`sts.go:266-287`) twice over, as the Go harness records
/// it: the `json.Marshal` body with `issued_at` masked, and that masked body re-encoded through
/// `base64.StdEncoding`. The second column is what pins the base64 implementation, including all
/// three padding cases.
#[test]
fn sts_session_token_matches_upstream() {
    let mut failures = Vec::new();
    for row in records("sts_token.csv") {
        let principal = rs_text(rs_unescape(&row[0]));
        let role = rs_text(rs_unescape(&row[1]));
        let name = rs_text(rs_unescape(&row[2]));
        let policy = rs_text(rs_unescape(&row[3]));
        let expiration: i64 = row[4].parse().expect("expiration");
        // Upstream stamps `time.Now()` and the corpus masks it; this is a same-length stand-in.
        let issued_at = 1_798_063_283;
        let body =
            eyves_auth::sts::session_token_json(&principal, &role, &name, &policy, expiration, issued_at);
        let masked = mask_issued_at(&body);
        for (label, g, w) in [
            ("json", rs_sts_escape(&masked), row[5].clone()),
            ("b64", eyves_auth::gob64::std_encode(&masked), row[6].clone()),
        ] {
            if g != w {
                failures.push(format!(
                    "generateSessionToken({principal:?}, {name:?}) {label}: {g:?} != {w:?}"
                ));
            }
        }
    }
    assert_eq!(
        failures.len(),
        0,
        "sts_token.csv: {} mismatches\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Upstream's own `internal/sts/sts_test.go`, replayed rather than left to the corpus: those cases
/// are what the panel's authors consider the contract, and two of them (`Version` being ignored, a
/// `user/` resource refused by `parseRoleArn`) have no fixture row at all.
#[test]
fn sts_upstream_test_cases_replay() {
    // TestParseRoleArn, sts_test.go:18-52.
    let arns: [(&str, Option<(&str, &str)>); 6] = [
        ("eyves:iam::123456789012:role/Admin", Some(("123456789012", "Admin"))),
        ("eyves:iam::acc-1:role/service/MyRole", Some(("acc-1", "service/MyRole"))),
        ("eyves:iam::acc-1", None),
        ("aws:iam::acc-1:role/Admin", None),
        ("eyves:iam::acc-1:user/Alice", None),
        ("", None),
    ];
    for (arn, want) in arns {
        let got = eyves_auth::sts::parse_role_arn(arn);
        match (want, got.as_ref().map(|(a, r)| (a.as_str(), r.as_str()))) {
            (Some(pair), Ok(got)) => assert_eq!(got, pair, "parseRoleArn({arn:?})"),
            (Some(pair), Err(e)) => {
                panic!("parseRoleArn({arn:?}): expected {pair:?}, Go-passing case failed: {e}")
            }
            (None, Ok((a, r))) => panic!("parseRoleArn({arn:?}): expected failure, got {a:?}/{r:?}"),
            (None, Err(_)) => {}
        }
    }

    // TestEvaluateTrustPolicy, sts_test.go:54-148. Upstream asserts only `wantErr`.
    let cases = [
        (r#"{"Version":"2026-12-10","Statement":[{"Effect":"Allow","Principal":{"AWS":"eyves:iam::acc-1:user/Alice"},"Action":"sts:AssumeRole"}]}"#, "eyves:iam::acc-1:user/Alice", false),
        (r#"{"Version":"2026-12-10","Statement":[{"Effect":"Allow","Principal":{"AWS":"*"},"Action":"sts:AssumeRole"}]}"#, "eyves:iam::acc-1:user/Anyone", false),
        (r#"{"Version":"2026-12-10","Statement":[{"Effect":"Allow","Principal":{"AWS":"eyves:iam::acc-1"},"Action":"sts:AssumeRole"}]}"#, "eyves:iam::acc-1:user/Alice", false),
        (r#"{"Version":"2026-12-10","Statement":[{"Effect":"Allow","Principal":{"AWS":"eyves:iam::acc-1:user/Alice"},"Action":"sts:AssumeRole"}]}"#, "eyves:iam::acc-2:user/Mallory", true),
        (r#"{"Version":"2026-12-10","Statement":[{"Effect":"Deny","Principal":{"AWS":"*"},"Action":"sts:AssumeRole"}]}"#, "eyves:iam::acc-1:user/Alice", true),
        (r#"{"Version":"2026-12-10","Statement":[{"Effect":"Allow","Principal":{"AWS":"*"},"Action":"sts:GetCallerIdentity"}]}"#, "eyves:iam::acc-1:user/Alice", true),
        (r#"{"Statement":[{"Effect":"Allow","Action":"sts:AssumeRole"}]}"#, "eyves:iam::acc-1:user/Alice", true),
        (r#"{"Statement":[{"Effect":"Allow","Principal":{"AWS":"eyves:iam::acc-1:user/Alice"},"Action":"sts:AssumeRole"}]}"#, "eyves:iam::acc-1:user/Alice2", true),
        (r#"{"Statement":[{"Effect":"Allow","Principal":{"AWS":"eyves:iam::acc-1"},"Action":"sts:AssumeRole"}]}"#, "eyves:iam::acc-12:user/Alice", true),
        (r#"{"Statement":[{"Effect":"Allow","Principal":{"AWS":"*"},"Action":"sts:AssumeRole"},{"Effect":"Deny","Principal":{"AWS":"eyves:iam::acc-1:user/Alice"},"Action":"sts:AssumeRole"}]}"#, "eyves:iam::acc-1:user/Alice", true),
        ("", "eyves:iam::acc-1:user/Alice", true),
        ("{}", "eyves:iam::acc-1:user/Alice", true),
        ("{not json", "eyves:iam::acc-1:user/Alice", true),
    ];
    for (policy, principal, want_err) in cases {
        let got = eyves_auth::sts::evaluate_trust_policy(policy, principal);
        assert_eq!(
            got.is_err(),
            want_err,
            "evaluateTrustPolicy({principal:?}) on {policy}: Go said err={want_err}"
        );
    }

    // TestGetCallerIdentity, sts_test.go:226-243, and the malformed-ARN twin at 245-256.
    let id = eyves_auth::sts::get_caller_identity("eyves:iam::123456789012:role/Admin", "my-session", "sts-abc");
    assert_eq!(id.account, "123456789012");
    assert_eq!(id.arn, "eyves:iam::123456789012:role/Admin/my-session");
    assert!(id.principal_id.contains("my-session"), "{:?}", id.principal_id);
    let bad = eyves_auth::sts::get_caller_identity("malformed", "s", "sts-abc");
    assert_eq!(bad.account, "", "a malformed ARN must not hand out a segment as the account");

    // TestTrustPolicyRejectsUnsupportedConditions, sts_test.go:258-272.
    let conditioned = r#"{
            "Version": "2026-12-10",
            "Statement": [{
                "Sid": "AllowAlice",
                "Effect": "Allow",
                "Principal": {"AWS": "eyves:iam::acc-1:user/Alice"},
                "Action": "sts:AssumeRole",
                "Condition": {"Bool": {"aws:MultiFactorAuthPresent": "true"}}
            }]
        }"#;
    assert_eq!(
        eyves_auth::sts::evaluate_trust_policy(conditioned, "eyves:iam::acc-1:user/Alice")
            .err()
            .map(|e| e.message().to_string()),
        Some("trust policy conditions are not supported".to_string()),
        "an unsupported trust condition must never be ignored"
    );

    // TestTrustPolicyMultipleStatements, sts_test.go:274-286.
    let multi = r#"{
            "Version": "2026-12-10",
            "Statement": [
                {"Effect": "Allow", "Principal": {"AWS": "eyves:iam::acc-1:user/Bob"}, "Action": "sts:AssumeRole"},
                {"Effect": "Allow", "Principal": {"AWS": "eyves:iam::acc-1:user/Alice"}, "Action": "sts:AssumeRole"}
            ]
        }"#;
    assert!(
        eyves_auth::sts::evaluate_trust_policy(multi, "eyves:iam::acc-1:user/Alice").is_ok(),
        "any matching Allow statement is enough"
    );

    // TestGenerateSessionTokenRoundTrip (190-210) and TestSessionTokenIsBase64 (288-306).
    let token = eyves_auth::sts::generate_session_token("p", "r", "s", "", 1_798_066_883, 1_798_063_283);
    let raw = base64_std_decode(&token).expect("session token must be strict base64");
    let mut claims = eyves_auth::gojson::Object::new();
    eyves_auth::gojson::unmarshal_map(&raw, &mut claims).expect("the token body must be a JSON object");
    for (key, want) in [
        ("principal_arn", "p"),
        ("role_arn", "r"),
        ("session_name", "s"),
        ("policy", ""),
    ] {
        let got = claims
            .get(key.as_bytes())
            .and_then(|v| v.as_str())
            .map(|b| String::from_utf8_lossy(b).into_owned())
            .unwrap_or_default();
        assert_eq!(got, want, "token claim {key}");
    }
    assert_eq!(
        claims
            .get(b"expiration")
            .and_then(|v| v.as_number())
            .map(|n| n as i64),
        Some(1_798_066_883),
        "the expiry must survive as a number"
    );
    assert_eq!(claims.len(), 6, "the token body carries exactly six claims");
}

/// Hand-written, not a replay: the properties that make a trust policy a gate rather than a hint. A
/// rewrite that collected every statement before deciding, or that decoded the document with a
/// generic JSON reader (where a repeated key simply overwrites), would still match most of
/// `sts_trust.csv`; the difference only shows up here, and it is cross-account role assumption.
#[test]
fn sts_trust_policy_denial_cannot_be_out_ordered_or_deferred() {
    let allow = r#"{"Effect":"Allow","Action":"sts:AssumeRole","Principal":{"AWS":"eyves:iam::acct:root"}}"#;
    let deny = r#"{"Effect":"Deny","Action":"sts:AssumeRole","Principal":{"AWS":"*"}}"#;
    let principal = "eyves:iam::acct:root";

    // Whichever order the two statements appear in, the Deny is what comes back.
    for doc in [
        format!(r#"{{"Statement":[{allow},{deny}]}}"#),
        format!(r#"{{"Statement":[{deny},{allow}]}}"#),
    ] {
        assert_eq!(
            eyves_auth::sts::evaluate_trust_policy(&doc, principal)
                .err()
                .map(|e| e.message().to_string()),
            Some("principal explicitly denied".to_string()),
            "an explicit Deny must not be over-ordered: {doc}"
        );
    }

    // A repeated top-level `Statement` key merges positionally and then truncates, so the document's
    // visible second half is not what the evaluator sees. Both directions are asserted: the merge is
    // reachable in the permissive direction, and it must not be usable to drop a Deny either.
    let merged_allow = r#"{"Statement":[{"Effect":"Deny","Action":"sts:AssumeRole","Principal":{"AWS":"eyves:iam::acct:root"}},{"Effect":"Allow","Action":"sts:AssumeRole","Principal":{"AWS":"eyves:iam::acct:root"}}],"Statement":[{"Effect":"Allow"}]}"#;
    assert!(
        eyves_auth::sts::evaluate_trust_policy(merged_allow, principal).is_ok(),
        "Go truncates to one merged statement, which is an Allow"
    );
    let merged_deny = r#"{"Statement":[{"Effect":"Allow","Action":"sts:AssumeRole","Principal":{"AWS":"eyves:iam::acct:root"}},{"Effect":"Deny","Action":"sts:AssumeRole","Principal":{"AWS":"eyves:iam::acct:root"}}],"Statement":[{"Effect":"Deny"}]}"#;
    assert_eq!(
        eyves_auth::sts::evaluate_trust_policy(merged_deny, principal)
            .err()
            .map(|e| e.message().to_string()),
        Some("principal explicitly denied".to_string()),
        "the same merge must not be usable to drop a Deny"
    );

    // Nesting: 9999 levels under the cap parses, 10000 is Go's own syntax sentence, and neither
    // crashes. A `Condition` deep inside a document is only reachable once the container count is
    // legal, which is why the third case is the one that must report depth rather than conditions.
    let deep_ok = format!(r#"{{"U":{}{}}}"#, "[".repeat(9999), "]".repeat(9999));
    assert!(
        eyves_auth::sts::validate_trust_policy(&deep_ok).is_ok(),
        "9999 containers, one under the cap, must still decode"
    );
    let deep_over = format!(r#"{{"U":{}{}}}"#, "[".repeat(10000), "]".repeat(10000));
    assert_eq!(
        eyves_auth::sts::validate_trust_policy(&deep_over)
            .err()
            .map(|e| e.message().to_string()),
        Some("parse trust policy failed: invalid character '[' exceeded max depth".to_string()),
        "the nesting cap must fail closed with Go's own sentence"
    );
    let deep_condition = format!(
        r#"{{"Statement":[{{"Condition":{}{}}}]}}"#,
        "[".repeat(9998),
        "]".repeat(9998)
    );
    assert_eq!(
        eyves_auth::sts::validate_trust_policy(&deep_condition)
            .err()
            .map(|e| e.message().to_string()),
        Some("parse trust policy failed: invalid character '[' exceeded max depth".to_string()),
        "a depth failure outranks the condition check, because the scanner runs first"
    );
}

// ---------------------------------------------------------------- RS-06e: internal/kms, encoding/base64

/// `rsHex` from `kms/rustoracle_test.go`. Every column that is bytes rather than text — a decoded key,
/// a sealed body, an AES plaintext — travels as hex, because a hex decode cannot normalise anything the
/// way an escape round trip can.
fn rs_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The inverse, and a loud failure on a corrupt corpus rather than a silently short byte string.
fn rs_unhex(text: &str) -> Vec<u8> {
    assert_eq!(text.len() % 2, 0, "odd-length hex column {text:?}");
    text.as_bytes()
        .chunks(2)
        .map(|pair| {
            let digit = std::str::from_utf8(pair).expect("hex column is ASCII");
            u8::from_str_radix(digit, 16).unwrap_or_else(|e| panic!("rs_unhex: bad {digit:?} in {text:?}: {e}"))
        })
        .collect()
}

/// The 32-byte key the Go harness seals with (`rsKey32`), used by the tests that need a working key
/// rather than a corpus row.
const RS_KMS_MATERIAL: &str = "ESIzRBEiM0QRIjNEESIzRBEiM0QRIjNEESIzRBEiM0Q=";

/// `b64_decode.csv`: `base64.StdEncoding.DecodeString`, i.e. [`gob64::std_decode`]. This is the only
/// fixture that pins the *decoder* — `sts_token.csv` pins the encoder — and the decoder is what
/// `decodeMaterial`, `parseCiphertext` and `internal/license` run the panel's secrets through.
///
/// The input column is fed as **bytes**, not text: `StdEncoding` accepts a 0x80 byte and reports the
/// offset of it, and `std_decode` takes a `&[u8]`, so unlike the other RS-06e tables this one is not
/// limited to valid UTF-8.
#[test]
fn b64_std_decode_matches_upstream() {
    let mut failures = Vec::new();
    let mut refused = 0usize;
    for row in records("b64_decode.csv") {
        let input = rs_unescape(&row[0]);
        let (want_hex, want_err) = (row[1].clone(), row[2].clone());
        match eyves_auth::gob64::std_decode(&input) {
            Ok(got) => {
                let g = rs_hex(&got);
                if g != want_hex {
                    failures.push(format!("std_decode({:?}): {g:?} != {want_hex:?}", String::from_utf8_lossy(&input)));
                }
                if !want_err.is_empty() {
                    failures.push(format!("std_decode({:?}): Go refused it", String::from_utf8_lossy(&input)));
                }
            }
            Err(e) => {
                refused += 1;
                let g = rs_sts_escape(e.to_string().as_bytes());
                if g != want_err {
                    failures.push(format!("std_decode({:?}): {g:?} != {want_err:?}", String::from_utf8_lossy(&input)));
                }
            }
        }
    }
    // A corpus where nothing failed would quietly stop testing the four error-offset rules at all.
    assert!(refused >= 25, "only {refused} refused inputs, expected the malformed half of the table");
    assert!(
        failures.is_empty(),
        "base64.StdEncoding.DecodeString diverged:\n{}",
        failures.join("\n")
    );
}

/// `kms_material.csv`: `kms.decodeMaterial` (`kms.go:127-137`) over key material as stored in
/// `config`, plus the base64 layer underneath it on the same row — which is how the two error texts
/// stay distinguishable (`密钥材料 base64 解码失败: illegal base64 data at input byte N` versus
/// `密钥材料长度必须是 32 字节（AES-256），实际 N 字节`).
#[test]
fn kms_decode_material_matches_upstream() {
    let mut failures = Vec::new();
    for row in records("kms_material.csv") {
        let material = rs_text(rs_unescape(&row[0]));
        let label = format!("{material:?}");
        // The wrapped layer first, with Go's `strings.TrimSpace` ahead of it as kms.go:127 does.
        let trimmed = eyves_auth::session::trim_space(material.as_bytes());
        match (eyves_auth::gob64::std_decode(trimmed), row[2].clone()) {
            (Ok(got), want_err) => {
                let g = rs_hex(&got);
                if g != row[1] {
                    failures.push(format!("base64 {label}: {g:?} != {:?}", row[1]));
                }
                if !want_err.is_empty() {
                    failures.push(format!("base64 {label}: Go refused it"));
                }
            }
            (Err(e), want_err) => {
                let g = rs_sts_escape(e.to_string().as_bytes());
                if g != want_err {
                    failures.push(format!("base64 {label}: {g:?} != {want_err:?}"));
                }
            }
        }
        match (eyves_auth::kms::decode_material(&material), row[3].clone()) {
            (Ok(key), want_err) => {
                let g = rs_hex(&key);
                if g != row[1] {
                    failures.push(format!("decodeMaterial {label}: {g:?} != {:?}", row[1]));
                }
                if !want_err.is_empty() {
                    failures.push(format!("decodeMaterial {label}: Go refused it"));
                }
            }
            (Err(e), want_err) => {
                let g = rs_sts_escape(e.message().as_bytes());
                if g != want_err {
                    failures.push(format!("decodeMaterial {label}: {g:?} != {want_err:?}"));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "decodeMaterial diverged:\n{}",
        failures.join("\n")
    );
}

/// `kms_parse.csv`: `kms.parseCiphertext` (`kms.go:102-125`) — the format gate that every stored
/// secret passes through before any crypto runs.
#[test]
fn kms_parse_ciphertext_matches_upstream() {
    let mut failures = Vec::new();
    for row in records("kms_parse.csv") {
        let cipher = rs_text(rs_unescape(&row[0]));
        let want_version = row[1].clone();
        match eyves_auth::kms::parse_ciphertext(&cipher) {
            Ok((version, sealed)) => {
                if version.to_string() != want_version {
                    failures.push(format!("parseCiphertext({cipher:?}) version: {version} != {want_version}"));
                }
                let g = rs_hex(&sealed);
                if g != row[2] {
                    failures.push(format!("parseCiphertext({cipher:?}) sealed: {g:?} != {:?}", row[2]));
                }
                if !row[3].is_empty() {
                    failures.push(format!("parseCiphertext({cipher:?}): Go refused it"));
                }
            }
            Err(e) => {
                let g = rs_sts_escape(e.message().as_bytes());
                if g != row[3] {
                    failures.push(format!("parseCiphertext({cipher:?}): {g:?} != {:?}", row[3]));
                }
                if row[2] != rs_hex(&[]) {
                    failures.push(format!("parseCiphertext({cipher:?}): Go refused it but recorded a body"));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "parseCiphertext diverged:\n{}",
        failures.join("\n")
    );
}

/// `kms_seal.csv`: `kms.Encrypt` (`kms.go:37-61`) through [`kms::encrypt_with`], which is the same
/// function with the CSPRNG draw moved out to the caller.
///
/// The fixture is trustworthy because the Go harness recovers the nonce Go itself used from the
/// ciphertext, re-seals with it through a copy of `Encrypt`'s body, and refuses to record a row whose
/// re-sealed text differs from `Encrypt`'s output — so the recorded ciphertext *is* Go's output, byte
/// for byte, for the recorded nonce.
///
/// `open_err` is `DecryptWith`'s verdict on that same output under the same key ID, and it is
/// non-empty for the rows where Go's own format contradicts itself. Checking it here rather than only
/// in `kms_open.csv` pins that `encrypt` and `decrypt_with` disagree with Go in the *same* places.
#[test]
fn kms_encrypt_with_pinned_nonce_matches_upstream() {
    let mut failures = Vec::new();
    let mut sealed_rows = 0usize;
    for row in records("kms_seal.csv") {
        let material = rs_text(rs_unescape(&row[0]));
        let key_id = rs_text(rs_unescape(&row[1]));
        let version: i64 = row[2].parse().expect("kms_seal.csv version");
        let plain = rs_unhex(&row[3]);
        let nonce = rs_unhex(&row[4]);
        let (want_cipher, want_err, want_open_err) =
            (row[5].clone(), row[6].clone(), row[7].clone());
        match eyves_auth::kms::encrypt_with(&material, &key_id, version, &plain, &nonce) {
            Ok(got) => {
                sealed_rows += 1;
                let g = rs_sts_escape(got.as_bytes());
                if g != want_cipher {
                    failures.push(format!("Encrypt({material:?}, {key_id:?}, {version}, {:?}): {g}\n  want {want_cipher}", rs_hex(&plain)));
                }
                if !want_err.is_empty() {
                    failures.push(format!("Encrypt({key_id:?}, {version}): Go refused it"));
                    continue;
                }
                // The same crate must then disagree with itself exactly where Go does.
                let store = material.clone();
                let again = eyves_auth::kms::decrypt_with(|_| Some(store.clone()), &key_id, &got);
                let got_open_err = match again {
                    Ok((plain2, v2)) => {
                        if v2 != version || plain2 != plain {
                            failures.push(format!(
                                "round trip ({key_id:?}, {version}): got {:?}/{v2}",
                                rs_hex(&plain2)
                            ));
                        }
                        String::new()
                    }
                    Err(e) => rs_sts_escape(e.message().as_bytes()),
                };
                if got_open_err != want_open_err {
                    failures.push(format!(
                        "DecryptWith on own output ({key_id:?}, {version}): {got_open_err:?} != {want_open_err:?}"
                    ));
                }
            }
            Err(e) => {
                let g = rs_sts_escape(e.message().as_bytes());
                if g != want_err {
                    failures.push(format!("Encrypt({material:?}, {key_id:?}, {version}): {g:?} != {want_err:?}"));
                }
            }
        }
    }
    assert!(sealed_rows >= 40, "only {sealed_rows} sealing rows");
    assert!(
        failures.is_empty(),
        "Encrypt diverged:\n{}",
        failures.join("\n")
    );
}

/// `kms_open.csv`: `kms.DecryptWith` (`kms.go:64-100`) — the only entry point the panel's HTTP layer
/// calls with attacker-influenced text, since `api/kms.go:329` feeds it a ciphertext from the request.
///
/// The three `mat*` columns are `internal/kms`'s `materialFunc`: empty means the callback reported the
/// version as absent, and a present value is carried behind a leading `!` so that "present but empty"
/// (a 0-byte key, hence the *length* error) is not confused with "deleted".
#[test]
fn kms_decrypt_with_matches_upstream() {
    let mut failures = Vec::new();
    let mut opened = 0usize;
    for row in records("kms_open.csv") {
        let (name, cipher, key_id) = (
            rs_text(rs_unescape(&row[0])),
            rs_text(rs_unescape(&row[1])),
            rs_text(rs_unescape(&row[2])),
        );
        let mut store: Vec<Option<String>> = Vec::new();
        for col in &row[3..6] {
            store.push(if col.is_empty() {
                None
            } else {
                let (marker, rest) = col.split_at(1);
                assert_eq!(marker, "!", "kms_open.csv {name}: material column without the present marker");
                Some(rs_text(rs_unescape(rest)))
            });
        }
        let got = eyves_auth::kms::decrypt_with(
            |version| match version {
                1 => store[0].clone(),
                2 => store[1].clone(),
                7 => store[2].clone(),
                _ => None,
            },
            &key_id,
            &cipher,
        );
        match (got, row[8].clone()) {
            (Ok((plain, version)), want_err) => {
                opened += 1;
                for (label, g, w) in [
                    ("plain", rs_hex(&plain), row[6].clone()),
                    ("version", version.to_string(), row[7].clone()),
                ] {
                    if g != w {
                        failures.push(format!("DecryptWith[{name}] {label}: {g:?} != {w:?}"));
                    }
                }
                if !want_err.is_empty() {
                    failures.push(format!("DecryptWith[{name}]: Go refused it"));
                }
            }
            (Err(e), want_err) => {
                let g = rs_sts_escape(e.message().as_bytes());
                if g != want_err {
                    failures.push(format!("DecryptWith[{name}]: {g:?} != {want_err:?}"));
                }
            }
        }
    }
    assert!(opened >= 10, "only {opened} rows actually opened a ciphertext");
    assert!(
        failures.is_empty(),
        "DecryptWith diverged:\n{}",
        failures.join("\n")
    );
}

/// `kms_panic.csv`: Go *panics* on a nonce that is not `gcm.NonceSize()` bytes
/// (`crypto/internal/fips140/aes/gcm/gcm.go:70`), which a panel crate cannot do and must not answer
/// with a made-up blob. The harness captured the panic text; this asserts the port returns exactly that
/// text as an error, and that only the 12-byte nonce is accepted.
#[test]
fn kms_nonce_length_refuses_with_gos_own_sentence() {
    let mut failures = Vec::new();
    let mut accepted = 0usize;
    for row in records("kms_panic.csv") {
        let nonce = rs_unhex(&row[0]);
        let want = row[1].clone();
        match eyves_auth::kms::encrypt_with(RS_KMS_MATERIAL, "key-1", 1, b"probe", &nonce) {
            Ok(_) => {
                accepted += 1;
                if !want.is_empty() {
                    failures.push(format!("nonce {} bytes: Go panicked with {want:?}, Rust sealed", nonce.len()));
                }
            }
            Err(e) => {
                let g = rs_sts_escape(e.message().as_bytes());
                if g != want {
                    failures.push(format!("nonce {} bytes: {g:?} != {want:?}", nonce.len()));
                }
            }
        }
    }
    assert_eq!(accepted, 1, "exactly the 12-byte nonce may seal");
    assert!(
        failures.is_empty(),
        "the nonce-length refusal diverged:\n{}",
        failures.join("\n")
    );
}

/// **Replayed from upstream's own `internal/kms/kms_test.go`**, same inputs, same verdicts: the
/// round-trip table (including the 10 000-byte body and the binary one), nonce uniqueness, the three
/// authentication failures, the rotation case, and the malformed-ciphertext list. Nothing inferred.
#[test]
fn kms_upstream_test_cases_replay() {
    // TestEncryptDecryptRoundTrip, kms_test.go:8-54.
    let material = eyves_auth::kms::new_material().expect("new_material");
    for plain in [
        "",
        "hello",
        "这是需要加密的敏感数据",
        &"a".repeat(10000),
        "\u{0}\u{1}\u{2}\u{ff}\u{fe}",
        r#"{"password":"s3cr3t","token":"abc123"}"#,
    ] {
        // Go's "\x00\x01\x02\xff\xfe" is bytes, and kms takes a Go string, so the same five bytes are
        // what this input means; the port keeps them whole through Vec<u8>.
        let bytes = if plain.starts_with('\u{0}') {
            vec![0x00, 0x01, 0x02, 0xff, 0xfe]
        } else {
            plain.as_bytes().to_vec()
        };
        let cipher = eyves_auth::kms::encrypt(&material, "key-test", 1, &bytes).expect("encrypt");
        assert!(cipher.starts_with("enc:v1:"), "prefix: {cipher}");
        let (got, version) = eyves_auth::kms::decrypt_with(
            |v| (v == 1).then(|| material.clone()),
            "key-test",
            &cipher,
        )
        .expect("decrypt_with");
        assert_eq!(version, 1);
        assert_eq!(got, bytes, "plaintext did not survive its own ciphertext");
    }

    // TestEncryptProducesUniqueCiphertext, kms_test.go:56-84: the CSPRNG nonce is what stops two
    // encryptions of the same secret being comparable, so it must not be a constant or a counter.
    let c1 = eyves_auth::kms::encrypt(RS_KMS_MATERIAL, "key-1", 1, b"same input").expect("encrypt 1");
    let c2 = eyves_auth::kms::encrypt(RS_KMS_MATERIAL, "key-1", 1, b"same input").expect("encrypt 2");
    assert_ne!(c1, c2, "a reused nonce makes the ciphertexts comparable");
    for cipher in [&c1, &c2] {
        let (got, _) = eyves_auth::kms::decrypt_with(|_| Some(RS_KMS_MATERIAL.to_string()), "key-1", cipher)
            .expect("decrypt");
        assert_eq!(got, b"same input".to_vec());
    }

    // TestDecryptWithWrongKeyIDFails / TestDecryptWithWrongMaterialFails /
    // TestDecryptTamperedCiphertextFails, kms_test.go:86-118.
    let cipher = eyves_auth::kms::encrypt(RS_KMS_MATERIAL, "key-a", 1, b"secret").expect("encrypt");
    let right = |_: i64| Some(RS_KMS_MATERIAL.to_string());
    assert!(eyves_auth::kms::decrypt_with(right, "key-b", &cipher).is_err(), "AAD must bind the key ID");
    let other = eyves_auth::kms::new_material().expect("new_material");
    assert!(
        eyves_auth::kms::decrypt_with(|_| Some(other.clone()), "key-a", &cipher).is_err(),
        "the wrong key must not open it"
    );
    let tampered = format!("{}X", &cipher[..cipher.len() - 1]);
    assert!(eyves_auth::kms::decrypt_with(right, "key-a", &tampered).is_err(), "tag must be checked");

    // TestDecryptMultiVersionRotation, kms_test.go:120-149.
    let m2 = eyves_auth::kms::new_material().expect("new_material");
    let old = eyves_auth::kms::encrypt(RS_KMS_MATERIAL, "key-1", 1, b"old data").expect("encrypt old");
    let fresh = eyves_auth::kms::encrypt(&m2, "key-1", 2, b"new data").expect("encrypt new");
    let store = |v: i64| match v {
        1 => Some(RS_KMS_MATERIAL.to_string()),
        2 => Some(m2.clone()),
        _ => None,
    };
    for (cipher, want, want_version) in [(&old, "old data", 1), (&fresh, "new data", 2)] {
        let (got, version) = eyves_auth::kms::decrypt_with(store, "key-1", cipher).expect("rotation");
        assert_eq!((got.as_slice(), version), (want.as_bytes(), want_version));
    }

    // TestDecryptMissingVersionFails, kms_test.go:151-166 — the message, not just the failure.
    let v3 = eyves_auth::kms::encrypt(RS_KMS_MATERIAL, "key-1", 3, b"secret").expect("encrypt v3");
    let err = eyves_auth::kms::decrypt_with(
        |v| (v == 1).then(|| RS_KMS_MATERIAL.to_string()),
        "key-1",
        &v3,
    )
    .expect_err("version 3 was deleted");
    assert_eq!(err.message(), "密钥版本 3 的材料不可用（可能已被删除）");

    // TestParseCiphertextRejectsMalformed, kms_test.go:168-182.
    for bad in [
        "",
        "not-a-ciphertext",
        "enc:v2:1:key-1:AAAA",
        "enc:v1:abc:key-1:AAAA",
        "enc:v1:0:key-1:AAAA",
        "enc:v1:1:key-1:!!!",
    ] {
        assert!(eyves_auth::kms::parse_ciphertext(bad).is_err(), "{bad:?} was accepted");
    }

    // TestEncryptRejectsBadMaterial, kms_test.go:184-192 — and both refusals name the material, not
    // the AES key size, because decodeMaterial runs first (kms.go:38).
    for material in ["not-base64!!!", "AAAAAAAAAAAAAAAAAAAAAA=="] {
        let err = eyves_auth::kms::encrypt(material, "key-1", 1, b"x").expect_err("material accepted");
        assert!(
            err.message().starts_with("密钥材料") || err.message().contains("base64 解码失败"),
            "{material:?} reported {:?}",
            err.message()
        );
    }

    // TestNewMaterialProducesDistinctKeys, kms_test.go:194-206.
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..100 {
        let m = eyves_auth::kms::new_material().expect("new_material");
        assert_eq!(m.len(), 44, "32 bytes of StdEncoding is 44 characters: {m}");
        assert_eq!(eyves_auth::kms::decode_material(&m).expect("decode").len(), 32);
        assert!(seen.insert(m), "generated the same key material twice");
    }
    assert_eq!(seen.len(), 100);
}

/// **Preserved upstream hole, pinned.** `Encrypt` will happily produce a ciphertext that
/// `parseCiphertext` refuses, and the panel stores whatever `Encrypt` returned:
///
/// - a `keyID` containing a colon — `SplitN(…, ":", 5)` leaves the surplus in the base64 field, so the
///   blob is unreadable, and the reported byte is where the *first* colon lands, which is a different
///   offset for every key ID (`…byte 4` for `key:with:colon`, `…byte 1` for `key-1:2:3:4:5`);
/// - a `version` that is not positive — `Encrypt` prints `%d` without checking, while the reader
///   requires `> 0` (`密文中的密钥版本无效：<text>`).
///
/// The expectations below come from `kms_seal.csv`'s `open_err` column, i.e. from Go's own
/// `DecryptWith` on Go's own `Encrypt` output, and the literal texts are spelled out so a reviewer can
/// see what an operator would be told. The port must reproduce both halves — same ciphertext, same
/// refusal — and must not "fix" the format by accepting what Go rejects. A secret written under such a
/// key ID is unrecoverable in Go and stays unrecoverable here; the fix belongs in the handler that lets
/// an operator name a key that way, not in the wire format.
#[test]
fn kms_encrypt_can_emit_a_ciphertext_that_cannot_be_read_back() {
    let mut failures = Vec::new();
    let mut refused = 0usize;
    let mut layout = Vec::new();
    for row in records("kms_seal.csv") {
        let want_open_err = row[7].clone();
        if want_open_err.is_empty() {
            continue;
        }
        refused += 1;
        let material = rs_text(rs_unescape(&row[0]));
        let key_id = rs_text(rs_unescape(&row[1]));
        let version: i64 = row[2].parse().expect("kms_seal.csv version");
        let plain = rs_unhex(&row[3]);
        let nonce = rs_unhex(&row[4]);
        let cipher = rs_text(rs_unescape(&row[5]));
        let err = match eyves_auth::kms::decrypt_with(
            |_| Some(material.clone()),
            &key_id,
            &cipher,
        ) {
            Ok((plain2, v2)) => {
                failures.push(format!(
                    "DecryptWith read back what Go rejected ({key_id:?}, {version}): {:?}/{v2}",
                    rs_hex(&plain2)
                ));
                continue;
            }
            Err(e) => e,
        };
        let got = rs_sts_escape(err.message().as_bytes());
        if got != want_open_err {
            failures.push(format!("unreadable ({key_id:?}, {version}): {got:?} != {want_open_err:?}"));
        }
        // The unreadable blob is laid out *exactly* like a readable one — nonce, ciphertext, tag under
        // a real colon boundary — so "it does not parse" is provably the header's SplitN and not a
        // writer that drifted. The true body starts at the last colon because the base64 alphabet has
        // no colon; the reader's fifth field starts at the fourth one.
        let at = match cipher.rfind(':') {
            Some(at) => at + 1,
            None => {
                failures.push(format!("({key_id:?}, {version}) ciphertext has no colon: {cipher:?}"));
                continue;
            }
        };
        let sealed = match eyves_auth::gob64::std_decode(cipher[at..].as_bytes()) {
            Ok(sealed) => sealed,
            Err(e) => {
                failures.push(format!("({key_id:?}, {version}) body is not base64: {e}"));
                continue;
            }
        };
        if sealed.len() != 12 + plain.len() + 16 || sealed.get(..12) != Some(nonce.as_slice()) {
            failures.push(format!(
                "({key_id:?}, {version}) body is {} bytes starting {:?}, want {} starting {:?}",
                sealed.len(),
                rs_hex(sealed.get(..12).unwrap_or(&[])),
                12 + plain.len() + 16,
                rs_hex(&nonce)
            ));
        }
        layout.push(key_id);
    }
    // Four colon-bearing key IDs and three non-positive versions in the current corpus.
    assert_eq!(
        refused, 7,
        "kms_seal.csv no longer carries the seven unreadable-ciphertext rows this test is about"
    );
    assert_eq!(
        layout.len(),
        refused,
        "every unreadable row must still be a well-formed blob, got {layout:?}"
    );
    assert!(
        failures.is_empty(),
        "the self-describing format diverged where it contradicts itself:\n{}",
        failures.join("\n")
    );
}

/// The AAD is not decoration: `enc:v1|<keyID>|<version>` is what makes a blob unusable under another
/// key or version, and the failure must be the *authentication* message rather than a parse error, so
/// an operator sees "密钥不匹配或密文被篡改" and not "格式无效".
#[test]
fn kms_aad_binds_a_ciphertext_to_its_key_id_and_version() {
    let cipher = eyves_auth::kms::encrypt(RS_KMS_MATERIAL, "key-a", 1, b"bound").expect("encrypt");
    let tag_failure = "解密失败（密钥不匹配或密文被篡改）: cipher: message authentication failed";
    for key_id in ["key-b", "", "key-a ", "key-aa"] {
        let err = eyves_auth::kms::decrypt_with(|_| Some(RS_KMS_MATERIAL.to_string()), key_id, &cipher)
            .expect_err(&format!("{key_id:?} must not open a key-a blob"));
        assert_eq!(err.message(), tag_failure);
    }
    // The version in the AAD is the one parsed *from the ciphertext*, so re-labelling a blob cannot
    // move it onto another key: the store below hands out a different key for version 2.
    let other = eyves_auth::kms::new_material().expect("new_material");
    let err = eyves_auth::kms::decrypt_with(
        |v| match v { 1 => Some(other.clone()), _ => Some(RS_KMS_MATERIAL.to_string()) },
        "key-a",
        &cipher,
    )
    .expect_err("a wrong key for the same version must fail authentication");
    assert_eq!(err.message(), tag_failure);
}

// ---------------------------------------------------------------- RS-06f: internal/license

/// `license.go`'s `if !st.Expires.IsZero()`. `Time.IsZero` compares the instant against the zero
/// second and the nanosecond against zero and never looks at the location, so an explicit
/// `0000-01-01T00:00:00+08:00` expiry is zero as far as the corpus is concerned too. The harness writes
/// the sentinel `\x00zero` for those rows, which is what keeps "no `expires_at` field" — a perpetual
/// licence — from being confusable with a stamp the decoder never assigned.
fn lic_expiry_is_zero(st: &eyves_auth::license::Stamp) -> bool {
    st.unix_sec == -62_167_219_200 && st.nano == 0
}

/// `lic_envelope.csv`: `license.parseEnvelope` (`license.go:96-120`), the four-line gate every licence
/// file passes through before a single byte of it is trusted.
#[test]
fn license_parse_envelope_matches_upstream() {
    let mut failures = Vec::new();
    let mut parsed = 0usize;
    for row in records("lic_envelope.csv") {
        let (name, content) = (row[0].clone(), rs_unescape(&row[1]));
        match eyves_auth::license::parse_envelope(&content) {
            Ok((payload, sig)) => {
                parsed += 1;
                for (label, got, want) in [
                    ("payload", rs_hex(&payload), row[2].clone()),
                    ("signature", rs_hex(&sig), row[3].clone()),
                ] {
                    if got != want {
                        failures.push(format!("parseEnvelope[{name}] {label}: {got:?} != {want:?}"));
                    }
                }
                if !row[4].is_empty() {
                    failures.push(format!(
                        "parseEnvelope[{name}]: Go refused it ({}), Rust returned bytes",
                        row[4]
                    ));
                }
            }
            Err(e) => {
                let got = rs_sts_escape(e.to_string().as_bytes());
                if got != row[4] {
                    failures.push(format!("parseEnvelope[{name}]: {got:?} != {:?}", row[4]));
                }
                if !row[2].is_empty() || !row[3].is_empty() {
                    failures.push(format!(
                        "parseEnvelope[{name}]: Go returned {} bytes but Rust refused it",
                        row[2].len() / 2 + row[3].len() / 2
                    ));
                }
            }
        }
    }
    assert_eq!(parsed, 15, "only {parsed} of the envelope rows parsed");
    assert!(
        failures.is_empty(),
        "parseEnvelope diverged:\n{}",
        failures.join("\n")
    );
}

/// `lic_pubkey.csv`: `license.pubKey` (`license.go:83-93`). `len` is 0 wherever Go's `ed25519.PublicKey`
/// came back nil, because a nil slice has no length to report — the two columns together pin that
/// blank input, undecodable base64 and a wrong length all collapse into the *same* development-build
/// state, and that only a 32-byte decode is treated as a real key.
#[test]
fn license_public_key_matches_upstream() {
    let mut failures = Vec::new();
    let mut accepted = 0usize;
    for row in records("lic_pubkey.csv") {
        let b64 = rs_unescape(&row[0]);
        let got = eyves_auth::license::public_key(&b64);
        let (len, ok) = match &got {
            Some(key) => (key.len(), "1"),
            None => (0, "0"),
        };
        if len.to_string() != row[1] || ok != row[2] {
            failures.push(format!(
                "pubKey({:?}): {len}/{ok} != {}/{}",
                String::from_utf8_lossy(&b64),
                row[1],
                row[2]
            ));
        }
        accepted += usize::from(got.is_some());
    }
    // Five of the seventeen inputs are real 32-byte keys; a port that decoded leniently would say more,
    // and one that rejected padding-free base64 would say fewer.
    assert_eq!(accepted, 5, "pubKey accepted count drifted");
    assert!(
        failures.is_empty(),
        "pubKey diverged:\n{}",
        failures.join("\n")
    );
}

/// `lic_machine.csv`: `license.MachineID` (`license.go:70-80`). The `token` column carries the
/// `config.db.tokenkey` behind the same present/absent marker `kms_open.csv` uses, because "the file is
/// empty" and "the file is not there" hash to the same 32 hex digits while meaning different things —
/// and only the second one falls back to the data-directory string.
#[test]
fn license_machine_id_matches_upstream() {
    let mut failures = Vec::new();
    let mut present = 0usize;
    for row in records("lic_machine.csv") {
        let (name, token) = (row[0].clone(), &row[1]);
        let raw = if token.is_empty() {
            None
        } else {
            present += 1;
            let (marker, rest) = token.split_at(1);
            assert_eq!(
                marker,
                "!",
                "lic_machine.csv {name}: token column without the present marker"
            );
            Some(rs_unhex(rest))
        };
        let dir = rs_unescape(&row[2]);
        let got = eyves_auth::license::machine_id(raw.as_deref(), &dir);
        if got != row[3] {
            failures.push(format!(
                "MachineID({raw:?}, {:?}): {got} != {}",
                String::from_utf8_lossy(&dir),
                row[3]
            ));
        }
    }
    assert_eq!(present, 6, "only {present} rows had a tokenkey file");
    assert!(
        failures.is_empty(),
        "MachineID diverged:\n{}",
        failures.join("\n")
    );
}

/// `lic_sig.csv`: `ed25519.Verify` (`license.go:138`) on its own, over the exact message and key bytes
/// `validateFile` hands it — the payload *with the algorithm prefix already stripped*.
///
/// This table is the reason RD-15 needed checking rather than assuming: Go 1.26 documents that `Verify`
/// always validates the public key, so a non-canonical point (the high bit of the last byte set, which
/// encodes `y >= 2^255-19`) is refused, and `s >= L` is refused as well. `ring` is under no obligation
/// to make the same two choices, and a licence-verification port that quietly accepts an `s + L`
/// malleation would let anyone holding a valid licence file rewrite its signature.
#[test]
fn license_ed25519_verify_matches_upstream() {
    let mut failures = Vec::new();
    let mut accepted = 0usize;
    for row in records("lic_sig.csv") {
        let (name, pub_key, msg, sig) = (
            row[0].clone(),
            rs_unhex(&row[1]),
            rs_unhex(&row[2]),
            rs_unhex(&row[3]),
        );
        let got = eyves_auth::license::verify_signature(&pub_key, &msg, &sig);
        accepted += usize::from(got);
        if lic_flag(got) != row[4] {
            failures.push(format!("ed25519.Verify[{name}]: {got} != {}", row[4]));
        }
    }
    // Only `original` and `empty-message` are good signatures; the other nine are a malleation, a bit
    // flip, a zero key, a non-canonical point or a wrong length.
    assert_eq!(accepted, 2, "ed25519 accept count drifted");
    assert!(
        failures.is_empty(),
        "ed25519.Verify diverged:\n{}",
        failures.join("\n")
    );
}

/// `lic_validate.csv`: `license.validateFile` (`license.go:123-166`) end to end — the only function in
/// the package whose output decides whether the panel is allowed to hide "Powered by".
#[test]
fn license_validate_file_matches_upstream() {
    let mut failures = Vec::new();
    let mut valid = 0usize;
    for row in records("lic_validate.csv") {
        let (name, content, pubkey, mid) = (
            row[0].clone(),
            rs_unescape(&row[1]),
            rs_unescape(&row[2]),
            rs_unescape(&row[3]),
        );
        let now_sec: i64 = row[4].parse().expect("lic_validate.csv now_sec");
        let now_nsec: i32 = row[5].parse().expect("lic_validate.csv now_nsec");
        let st = eyves_auth::license::validate(&content, &pubkey, &mid, now_sec, now_nsec);
        // Every refusal still counts as a loaded licence: only `SaveTo`'s write error clears it.
        assert!(st.loaded, "validateFile[{name}] lost Loaded");
        let (exp_date, exp_sec, exp_nsec) = match &st.expires {
            Some(stamp) if !lic_expiry_is_zero(stamp) => (
                stamp.date(),
                stamp.unix_sec.to_string(),
                i64::from(stamp.nano).to_string(),
            ),
            _ => (String::from("\x00zero"), String::from("0"), String::from("0")),
        };
        for (label, got, want) in [
            ("valid", lic_flag(st.valid), row[6].clone()),
            ("licensee", rs_sts_escape(&st.licensee), row[7].clone()),
            ("exp_sec", exp_sec, row[8].clone()),
            ("exp_nsec", exp_nsec, row[9].clone()),
            ("exp_date", rs_sts_escape(exp_date.as_bytes()), row[10].clone()),
            ("machine_id", rs_sts_escape(&st.machine_id), row[11].clone()),
            ("error", rs_sts_escape(st.error.as_bytes()), row[12].clone()),
        ] {
            if got != want {
                failures.push(format!("validateFile[{name}] {label}:\n  got  {got:?}\n  want {want:?}"));
            }
        }
        valid += usize::from(st.valid);
    }
    assert_eq!(valid, 58, "only {valid} licensed rows in the corpus");
    assert!(
        failures.is_empty(),
        "validateFile diverged:\n{}",
        failures.join("\n")
    );
}

/// `licFlag` from the Go harness: the corpus stores verdicts as `1`/`0`, never `true`/`false`.
fn lic_flag(value: bool) -> String {
    (if value { "1" } else { "0" }).to_string()
}

/// Corpus sizes, quoted verbatim in the table at the top of this file and in `NOTICE`.
///
/// The Go harnesses only ever *add* rows, and a regeneration that silently dropped some would
/// still print "0 mismatches" — over a smaller corpus. Pinning the counts turns that into a red
/// test that says which file moved, so the documentation cannot drift away from the coverage.
#[test]
fn fixture_corpus_sizes_are_the_ones_the_docs_quote() {
    let want = [
        ("origin_norm.csv", 156),
        ("origin_allow.csv", 3744),
        ("allowlists.csv", 14),
        ("host_norm.csv", 60),
        ("list_norm.csv", 16),
        ("cookie_corpus.csv", 30),
        ("csrf_corpus.csv", 520),
        ("revkey_corpus.csv", 9),
        ("revocation_corpus.csv", 29),
        ("jwt_parse.csv", 160),
        ("claims_matrix.csv", 1600),
        ("policy_tokens.csv", 96),
        ("scenarios.csv", 17),
        ("scenario_subs.csv", 10),
        ("scenario_admins.csv", 5),
        ("rbac_roles.csv", 43),
        ("rbac_perm.csv", 988),
        ("rbac_lookup.csv", 94),
        ("rbac_authorize.csv", 45),
        ("ratelimit_corpus.csv", 30),
        ("sts_arn.csv", 45),
        ("sts_identity.csv", 14),
        ("sts_token.csv", 22),
        ("sts_trust.csv", 1408),
        ("b64_decode.csv", 67),
        ("kms_material.csv", 27),
        ("kms_parse.csv", 39),
        ("kms_seal.csv", 58),
        ("kms_open.csv", 47),
        ("kms_panic.csv", 9),
        ("lic_envelope.csv", 30),
        ("lic_pubkey.csv", 17),
        ("lic_machine.csv", 14),
        ("lic_validate.csv", 160),
        ("lic_sig.csv", 11),
    ];
    let mut total = 0usize;
    for (name, rows) in want {
        let got = records(name).len();
        assert_eq!(
            got, rows,
            "{name} now has {got} records, not {rows}: regenerate the corpus deliberately, \
             then update this test, the table above, and NOTICE"
        );
        total += got;
    }
    assert_eq!(total, 9634, "total RS-06 differential records");
}


