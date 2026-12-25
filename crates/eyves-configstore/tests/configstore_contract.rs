// SPDX-License-Identifier: Apache-2.0
//
// RS-04 / RS-05 contract: replays `internal/config`'s own answers, recorded by
// refbackend/internal/rs04oracle (RS-04a, exported entry points) and
// refbackend/internal/config/rustoracle_store_test.go + rustoracle_meta_test.go (RS-04b-1, RS-05a,
// unexported ones reached from inside the package) + rustoracle_token_test.go (RS-05b-1) +
// rustoracle_secrets_test.go (RS-05b-2) + rustoracle_keys_test.go (RS-05b-3) +
// rustoracle_metadiff_test.go (RS-05b-3-sd).
//
// Provenance: fixtures recorded from EyvesCloud v3.6.37+db49fdb (Apache-2.0) running Go 1.26.11. See NOTICE.

//! RS-04 + RS-05: the config edge, replayed row for row against what real Go said.
//!
//! | corpus | rows | Go entry point |
//! |---|---:|---|
//! | `panel_normalize.csv` | 119 | `NormalizePanelAccessPolicy` |
//! | `panel_access.csv` | 1,080 | `EvaluatePanelAccess` + `ResolveForwardedIPWithPolicy` |
//! | `ssl_paths.csv` | 144 | `ResolveSSLConfigPaths` over 8 modes × 10 path pairs × 8 targets |
//! | `ssl_path.csv` | 17 | `ResolveSSLPath` |
//! | `ssl_stat.csv` | 13 | `ReadableFileStat` |
//! | `ssl_target.csv` | 33 | `NormalizeSSLCertificateTarget` |
//! | `cell_dsns.csv` | 43 | `parseCellDSNs` (store_cells.go:52-67) |
//! | `row_key.csv` | 22 | `nodeRowKey` + `rowKeyStore` (store_cells.go:170-184) |
//! | `cell_routing.csv` | 78 | `nodeStoreIDIn` (store_cells.go:156-168) |
//! | `container_routing.csv` | 504 | `containerStoreIDIn` (store_cells.go:401-425) |
//! | `deferred_ids.csv` | 120 | `deferredIDs` / `deferredSaver.add/take/mergeBack` (store_batch.go:44-163) |
//! | `store_meta.csv` | 566 | the `app_meta` scalar codec + `textKey`/`normalizedTextKey`/`boolKey`/`intKey`/`floatKey` |
//! | `node_token.csv` | 1,019 | `parseHexAES256Key` / `nodeTokenKeys` / `loadOrCreateNodeTokenKeyFile` / `EncryptNodeToken` / `DecryptNodeToken` (nodetoken_crypto.go) |
//! | `secrets_at_rest.csv` | 92 | `marshalEncryptingFields` / `unmarshalDecryptingFields` / `transformJSONStringFields` / `jsonFieldsEncryptedSane` / `jsonFieldsEncryptedOK` / `transformTaskConfigSecret` (secrets_at_rest.go) |
//! | `key_constructors.csv` | 81 | `jsonKey` / `secretKey` / `jsonSecretKey` + `secretStoredSane` / `jsonFieldsEncryptedSane` through them (store_meta.go:99-146) |
//! | `normalize.csv` | 164 | `NormalizeLanguage` / `NormalizeUpdateSource` / `DefaultUpdateSourceComponents` / `isRetiredDefaultUpdateSource` (config.go:2398-2443, :3714) |
//! | `secret_registry.csv` | 60 | `secretFieldRegistry` / `SecretFieldPaths` / `AtRestJSONSecretFields` / `AtRestSecretMetaKeys` / `duplicateJSONFieldPairs` (secret_registry.go) |
//! | `meta_entries.csv` | 631 | `metaEntries` (store_meta.go:150-332), all 124 keys, plus the `2006-01-02 15:04:05` layout |
//! | `meta_diff.csv` | 19 | `seedMetaFingerprints` + `diffMeta` (store_meta.go:339-396) against a recording `database/sql` driver |
//!
//! Every row is compared cell by cell, and the row counts are asserted, so a corpus that silently
//! shrinks (or an entry point that stops being reached) fails here rather than lowering the pass rate.
//!
//! The fixture tree is the oracle's own (`/tmp/eyves-rs-fixture-data`, `/tmp/eyves-rs-fixture-cwd`),
//! created idempotently below, because `ssl_stat.csv` records byte sizes and symlink-errno sentences
//! that only exist if the tree does.

use csv::ReaderBuilder;
use eyves_configstore::panel_access::{self, ForwardedClientHeaders};
use eyves_configstore::ssl_paths::{self as ssl, SslPathEnv};
use eyves_configstore::{
    meta_entries, node_token, normalize, secret_registry, secrets_at_rest, store_batch, store_cells,
    store_diff, store_meta,
};
use eyves_core::{cfg_model::PanelAccessPolicy, gofilepath, gohex, gojson, gostr};
use eyves_core::gostrings::trim_space;
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const FIXTURE_CWD: &str = "/tmp/eyves-rs-fixture-cwd";
const FIXTURE_DATA_DIR: &str = "/tmp/eyves-rs-fixture-data";

fn records(name: &str) -> Vec<Vec<String>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(name);
    let file =
        std::fs::File::open(&path).unwrap_or_else(|e| panic!("missing fixture {}: {e}", path.display()));
    let mut rdr = ReaderBuilder::new().has_headers(true).from_reader(file);
    let headers =
        rdr.headers().unwrap_or_else(|e| panic!("{} headers: {e}", path.display())).clone();
    let mut out = Vec::new();
    for (i, result) in rdr.records().enumerate() {
        let rec = result.unwrap_or_else(|e| panic!("{name} row {i}: {e}"));
        assert_eq!(
            rec.len(),
            headers.len(),
            "{name} row {i}: {} columns, header has {}",
            rec.len(),
            headers.len()
        );
        out.push(
            (0..headers.len())
                .map(|c| rec.get(c).unwrap_or_else(|| panic!("{name} row {i} column {c}")).to_string())
                .collect(),
        );
    }
    out
}

/// Inverse of the harness's `rsEsc` / `storeEsc`, for cells that hold bytes a `String` cannot.
///
/// Deliberately as forgiving as `rsUnesc` is: an unknown escape is passed through as the two literal
/// bytes rather than treated as corruption, because `ssl_target.csv` stores the input `a\b` that way and
/// Go hands that back verbatim.
///
/// The index arithmetic mirrors Go's `for i := 0; i < len(s); i++` **including the post statement**, which
/// is what makes `case 'x': …; i += 2` land on the byte after the two digits. An earlier version of this
/// function reproduced Go's body but not Go's loop, so every escape was re-read as one literal character
/// (`\n` became LF + `n`); RS-04a's corpus happens to contain no escaped cell, which is why it went
/// unnoticed until RS-04b-1 started storing NUL separators.
fn unescape_cell(cell: &str) -> Vec<u8> {
    let b = cell.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' || i + 1 >= b.len() {
            out.push(b[i]);
            i += 1;
            continue;
        }
        // Go's `i++` right after the backslash.
        i += 1;
        match b[i] {
            b'\\' => out.push(b'\\'),
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'x' => {
                // Go's `case 'x':` matches whatever follows the backslash, so the backslash and the `x`
                // are both swallowed even when the parse fails or the digits are missing — `\x7` decodes
                // to `7` and `\xZZ` to `ZZ`. Only a successful `Sscanf("%02x")` also consumes the digits.
                if i + 2 < b.len() {
                    let text = &cell[i + 1..i + 3];
                    if let Ok(v) = u8::from_str_radix(text, 16) {
                        out.push(v);
                        // past `x` and both digits; `continue` skips the post statement below.
                        i += 3;
                        continue;
                    }
                }
            }
            other => {
                out.push(b'\\');
                out.push(other);
            }
        }
        // Go's loop post statement.
        i += 1;
    }
    out
}

/// A single text cell, unescaped.
fn cell(row: &[String], column: usize) -> String {
    String::from_utf8(unescape_cell(&row[column]))
        .unwrap_or_else(|e| panic!("column {column} is not UTF-8 ({e}): {:?}", row[column]))
}

/// The harness's `rsEsc`, for turning a port answer into the form the fixture stores.
///
/// Byte-oriented on purpose: `c as char` on a UTF-8 continuation byte would silently turn `密` into
/// `å¯†`, and every non-ASCII cell would then diverge from itself.
///
/// `raw` (the invalid-UTF-8 branch) is unreachable from a Rust `&str`, which is exactly the case the
/// Go comment warns about: a `String` cannot hold the bytes that would need it.
fn esc(s: &str) -> String {
    let mut out: Vec<u8> = Vec::with_capacity(s.len());
    for &c in s.as_bytes() {
        match c {
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            0x7f => out.extend_from_slice(b"\\x7F"),
            _ if c < 0x20 => out.extend_from_slice(format!("\\x{c:02X}").as_bytes()),
            _ => out.push(c),
        }
    }
    String::from_utf8(out)
        .unwrap_or_else(|e| panic!("escaping {:?} produced invalid UTF-8 ({e})", s))
}

/// A list column: the harness joins elements with `0x1F` after escaping each one (`eachEsc`).
fn esc_list(values: &[String]) -> String {
    values.iter().map(|v| esc(v)).collect::<Vec<_>>().join("\u{1f}")
}

/// A list **input** column, read the way the oracle reads it: `splitUnits` / `splitComma` are applied to
/// the stored cell verbatim, without `rsUnesc`, so splitting is all this does.
///
/// `normalizeCases` and `accessCases` never emit a backslash into a list column, so escaping the elements
/// here would be a difference without a test behind it — and a wrong one if such a case were ever added.
fn cell_list(row: &[String], column: usize) -> Vec<String> {
    let raw = &row[column];
    if raw.is_empty() {
        return Vec::new();
    }
    raw.split('\u{1f}').map(str::to_string).collect()
}

/// The comma-joined list form `panel_access.csv` uses for its policy columns (`splitComma`).
fn comma_list(raw: &str) -> Vec<String> {
    if raw.is_empty() {
        return Vec::new();
    }
    raw.split(',').map(str::to_string).collect()
}

/// A policy list column, in the shape the port's `PanelAccessPolicy` stores it.
///
/// An empty column is Go's **nil** slice — `normalizeCases`/`accessCases` write `nil` for "no entries" —
/// and the `Option` exists only because `encoding/json` keeps `null` and `[]` apart. Both mean "no entries"
/// to the access decision, which is why the port collapses them at every read (RD-20's one answer).
fn opt_list(values: Vec<String>) -> Option<Vec<String>> {
    (!values.is_empty()).then_some(values)
}

/// The read side of the same rule.
fn list_of(field: &Option<Vec<String>>) -> &[String] {
    field.as_deref().unwrap_or_default()
}

fn num(b: bool) -> String {
    if b { "1".to_string() } else { "0".to_string() }
}

fn report(name: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{name}: {} cell(s) diverged from real Go\n{}",
        failures.len(),
        failures.iter().take(25).cloned().collect::<Vec<_>>().join("\n")
    );
}

fn want(
    failures: &mut Vec<String>,
    row: usize,
    column: &str,
    got: String,
    expected: String,
    input: &str,
) {
    if got != expected {
        failures.push(format!("row {row} {input}: {column} = {got:?}, Go said {expected:?}"));
    }
}

/// Byte-wise twin of [`want`], for an answer the harness built by concatenating unvalidated bytes —
/// `tokenOut` in the Go harness, which never checks that the plaintext it decrypted is UTF-8.
fn want_bytes(
    failures: &mut Vec<String>,
    row: usize,
    column: &str,
    got: Vec<u8>,
    expected: Vec<u8>,
    input: &str,
) {
    if got != expected {
        failures.push(format!("row {row} {input}: {column} = {got:?}, Go said {expected:?}"));
    }
}

/// `sslTree` in the Go harness, rebuilt here so both sides stat the same bytes.
///
/// Idempotent by design: the Go oracle and this test run against the same absolute paths, in any order.
///
/// Built **once per process**. Three corpus tests call this from three threads and the fixture is a single
/// shared absolute path, so a second builder truncates `secret.pem` and rewrites it while the first is
/// already stat-ing it, and `loop-a.pem` exists as a *dangling* symlink for the window before `loop-b.pem`
/// is created — `stat` there answers `no such file or directory` where the corpus recorded
/// `too many levels of symbolic links`. `get_or_init` closes both windows: one thread builds, the others
/// wait for it. This is not theoretical — an injection sweep's baseline went red on `ssl_stat.csv` that way.
fn fixture_tree() {
    static BUILT: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    BUILT.get_or_init(build_fixture_tree);
}

fn build_fixture_tree() {
    let dirs = [
        format!("{FIXTURE_DATA_DIR}/ssl"),
        "/tmp/eyves-rs-fixture-etc/letsencrypt/live/api.example.test".to_string(),
        "/tmp/eyves-rs-fixture-etc/letsencrypt/archive/api.example.test".to_string(),
        FIXTURE_CWD.to_string(),
    ];
    for dir in dirs {
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {dir}: {e}"));
    }
    for file in [
        format!("{FIXTURE_DATA_DIR}/ssl/uploaded-fullchain.pem"),
        format!("{FIXTURE_DATA_DIR}/ssl/secret.pem"),
        format!("{FIXTURE_CWD}/outside.pem"),
    ] {
        std::fs::write(&file, b"fixture\n").unwrap_or_else(|e| panic!("write {file}: {e}"));
    }
    std::fs::write(format!("{FIXTURE_DATA_DIR}/ssl/empty.pem"), b"")
        .unwrap_or_else(|e| panic!("write empty: {e}"));
    // The loop the corpus records as `too many levels of symbolic links`. `os.Symlink` + `!os.IsExist`
    // is Go's idiom for "create once, tolerate a rerun", so the same check is made here.
    let a = format!("{FIXTURE_DATA_DIR}/ssl/loop-a.pem");
    let b = format!("{FIXTURE_DATA_DIR}/ssl/loop-b.pem");
    for (from, to) in [(&a, &b), (&b, &a)] {
        if Path::new(from).symlink_metadata().is_ok() {
            continue;
        }
        if let Err(e) = std::os::unix::fs::symlink(to, from) {
            if e.kind() != std::io::ErrorKind::AlreadyExists {
                panic!("symlink {from} -> {to}: {e}");
            }
        }
    }
}

fn env() -> SslPathEnv {
    SslPathEnv { data_dir: FIXTURE_DATA_DIR.to_string(), cwd: FIXTURE_CWD.to_string() }
}

/// `NormalizePanelAccessPolicy`, including the two error branches.
#[test]
fn panel_normalize_rows_match_go() {
    let rows = records("panel_normalize.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let policy = PanelAccessPolicy {
            enabled: row[0] == "1",
            allowed_sources: opt_list(cell_list(&row, 1)),
            trusted_proxies: opt_list(cell_list(&row, 2)),
            blocked_sources: opt_list(cell_list(&row, 3)),
        };
        let input = format!(
            "enabled={} allowed={} blocked={}",
            row[0],
            esc_list(list_of(&policy.allowed_sources)),
            esc_list(list_of(&policy.blocked_sources))
        );
        let mut failures_row = Vec::new();
        match panel_access::normalize_panel_access_policy(&policy) {
            Ok(got) => {
                want(&mut failures_row, i, "out_enabled", num(got.enabled), row[4].clone(), &input);
                want(
                    &mut failures_row,
                    i,
                    "out_allowed",
                    esc_list(list_of(&got.allowed_sources)),
                    row[5].clone(),
                    &input,
                );
                want(
                    &mut failures_row,
                    i,
                    "out_trusted",
                    esc_list(list_of(&got.trusted_proxies)),
                    row[6].clone(),
                    &input,
                );
                want(
                    &mut failures_row,
                    i,
                    "out_blocked",
                    esc_list(list_of(&got.blocked_sources)),
                    row[7].clone(),
                    &input,
                );
                want(&mut failures_row, i, "err", String::new(), row[8].clone(), &input);
            }
            Err(e) => {
                // Go hands back the *zero* policy alongside the error, and the row is rebuilt from that
                // value: `out_enabled` is therefore `boolNum(false)` = "0", not empty, while the three
                // list columns are `strings.Join(nil, …)` = "". Asserting "" for all four would fail on a
                // port that got the error text exactly right.
                want(&mut failures_row, i, "zero-policy", "0".to_string(), row[4].clone(), &input);
                for column in 5..8 {
                    want(&mut failures_row, i, "zero-policy", String::new(), row[column].clone(), &input);
                }
                want(&mut failures_row, i, "err", esc(&e), row[8].clone(), &input);
            }
        }
        failures.append(&mut failures_row);
    }
    report("panel_normalize.csv", &failures);
    assert_eq!(rows.len(), 119, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `EvaluatePanelAccess` and `ResolveForwardedIPWithPolicy`, judged on 10 policies × 12 peers × 9 header sets.
#[test]
fn panel_access_rows_match_go() {
    let rows = records("panel_access.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let policy = PanelAccessPolicy {
            enabled: row[0] == "1",
            allowed_sources: opt_list(comma_list(&row[1])),
            trusted_proxies: opt_list(comma_list(&row[2])),
            blocked_sources: opt_list(comma_list(&row[3])),
        };
        let remote = cell(row, 4);
        let headers = ForwardedClientHeaders {
            forwarded_for: cell(row, 5),
            real_ip: row[6].clone(),
            cf_connecting_ip: row[7].clone(),
        };
        let input = format!("policy={} remote={remote:?} xff={:?}", row[1..4].join("|"), headers.forwarded_for);
        let got = panel_access::evaluate_panel_access(&policy, &remote, &headers);
        want(&mut failures, i, "out_allowed", num(got.allowed), row[8].clone(), &input);
        want(&mut failures, i, "out_blocked", num(got.blocked), row[9].clone(), &input);
        want(&mut failures, i, "direct", esc(&got.direct_source), row[10].clone(), &input);
        want(&mut failures, i, "current", esc(&got.current_source), row[11].clone(), &input);
        want(&mut failures, i, "used_forwarded", num(got.used_forwarded), row[12].clone(), &input);
        // The request-shaped entry point, recorded separately by the oracle.
        let (fwd_ip, fwd_found) = match panel_access::resolve_forwarded_ip_for_request(&remote, &policy, &headers) {
            Some(ip) => (esc(&ip), true),
            None => (String::new(), false),
        };
        want(&mut failures, i, "fwd_ip", fwd_ip, row[13].clone(), &input);
        want(&mut failures, i, "fwd_found", num(fwd_found), row[14].clone(), &input);
    }
    report("panel_access.csv", &failures);
    assert_eq!(rows.len(), 1080, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `ResolveSSLConfigPaths`: the mode switch, with both path-shaped and target-shaped inputs.
#[test]
fn ssl_paths_rows_match_go() {
    fixture_tree();
    let rows = records("ssl_paths.csv");
    let mut failures = Vec::new();
    let e = env();
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row[0], "config", "row {i}: the only recorded op is the config resolver");
        let (mode, cert, key, target) = (cell(row, 1), cell(row, 2), cell(row, 3), cell(row, 4));
        let input = format!("mode={mode:?} cert={cert:?} key={key:?} target={target:?}");
        let (got_cert, got_key, got_err) = match ssl::resolve_ssl_config_paths(&e, &mode, &cert, &key, &target) {
            Ok((c, k)) => (esc(&c), esc(&k), String::new()),
            Err(err) => (String::new(), String::new(), esc(&err)),
        };
        want(&mut failures, i, "out_cert", got_cert, row[5].clone(), &input);
        want(&mut failures, i, "out_key", got_key, row[6].clone(), &input);
        want(&mut failures, i, "err", got_err, row[7].clone(), &input);
    }
    report("ssl_paths.csv", &failures);
    assert_eq!(rows.len(), 144, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `ResolveSSLPath`, the allowlist itself.
#[test]
fn ssl_path_rows_match_go() {
    fixture_tree();
    let rows = records("ssl_path.csv");
    let mut failures = Vec::new();
    let e = env();
    for (i, row) in rows.iter().enumerate() {
        let input = cell(row, 0);
        let (got_out, got_err) = match ssl::resolve_ssl_path(&e, &input) {
            Ok(p) => (esc(&p), String::new()),
            Err(err) => (String::new(), esc(&err)),
        };
        want(&mut failures, i, "out", got_out, row[1].clone(), &input);
        want(&mut failures, i, "err", got_err, row[2].clone(), &input);
    }
    report("ssl_path.csv", &failures);
    assert_eq!(rows.len(), 17, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `ReadableFileStat`: the errno sentences and the three `FileInfo` fields.
#[test]
fn ssl_stat_rows_match_go() {
    fixture_tree();
    let rows = records("ssl_stat.csv");
    let mut failures = Vec::new();
    let e = env();
    for (i, row) in rows.iter().enumerate() {
        let input = cell(row, 0);
        match ssl::readable_file_stat(&e, &input) {
            Ok(st) => {
                want(&mut failures, i, "ok", num(true), row[1].clone(), &input);
                want(&mut failures, i, "name", esc(&st.name), row[2].clone(), &input);
                want(&mut failures, i, "basename", path_base(&input), row[3].clone(), &input);
                want(
                    &mut failures,
                    i,
                    "size_dir",
                    format!("{}|dir={}", st.size, num(st.is_dir)),
                    row[4].clone(),
                    &input,
                );
                want(&mut failures, i, "err", String::new(), row[5].clone(), &input);
            }
            Err(err) => {
                for column in 1..5 {
                    want(&mut failures, i, "zero-info", String::new(), row[column].clone(), &input);
                }
                want(&mut failures, i, "err", esc(&err), row[5].clone(), &input);
            }
        }
    }
    report("ssl_stat.csv", &failures);
    assert_eq!(rows.len(), 13, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `path.Base`, which is what the oracle recorded in the `basename` column — it does **not** clean, so
/// it is not `filepath.Base`, and it turns an all-slash path into `/` rather than into an empty string.
fn path_base(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let bytes = path.as_bytes();
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1] == b'/' {
        end -= 1;
    }
    if end == 0 {
        return "/".to_string();
    }
    let head = &path[..end];
    esc(match head.rfind('/') {
        Some(i) => &head[i + 1..],
        None => head,
    })
}

/// `NormalizeSSLCertificateTarget`: bracket trimming, path characters, `net.ParseIP`, then DNS.
#[test]
fn ssl_target_rows_match_go() {
    let rows = records("ssl_target.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let input = cell(row, 0);
        let (got_out, got_err) = match ssl::normalize_ssl_certificate_target(&input) {
            Ok(v) => (esc(&v), String::new()),
            Err(err) => (String::new(), esc(&err)),
        };
        want(&mut failures, i, "out", got_out, row[1].clone(), &input);
        want(&mut failures, i, "err", got_err, row[2].clone(), &input);
    }
    report("ssl_target.csv", &failures);
    assert_eq!(rows.len(), 33, "the recorded corpus moved; regenerate rather than adjust this count");
}

// ---------------------------------------------------------------------------
// RS-04b-1: store_cells.go (the type-light kernel) and store_batch.go (the accumulator)
// ---------------------------------------------------------------------------

/// `storeStoreSet` in the Go harness: the `stores` column is a raw `0x1F`-joined list whose elements are
/// then unescaped, so both steps are mirrored here.
fn store_set(raw: &str) -> std::collections::BTreeSet<String> {
    cell_list(&vec![raw.to_string()], 0)
        .into_iter()
        .map(|id| {
            String::from_utf8(unescape_cell(&id))
                .unwrap_or_else(|e| panic!("store id is not UTF-8 ({e}): {id:?}"))
        })
        .collect()
}

/// The `next` column of `container_routing.csv`: `id=<encoded row key>` pairs joined with `0x1F`, exactly
/// as `TestRealStoreContainerRouting` rebuilds `rowFingerprints.nodes`.
fn next_nodes(raw: &str) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    for kv in cell_list(&vec![raw.to_string()], 0) {
        let Some((k, v)) = kv.split_once('=') else { continue };
        let key = String::from_utf8(unescape_cell(k))
            .unwrap_or_else(|e| panic!("node id is not UTF-8 ({e}): {k:?}"));
        let val = String::from_utf8(unescape_cell(v))
            .unwrap_or_else(|e| panic!("row key is not UTF-8 ({e}): {v:?}"));
        out.insert(key, val);
    }
    out
}

/// `parseCellDSNs`: comma-split, then a `Cut` at the first `=`, TrimSpace on both halves.
#[test]
fn cell_dsns_rows_match_go() {
    let rows = records("cell_dsns.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let input = cell(row, 0);
        let got = store_cells::parse_cell_dsns(&input);
        // the harness sorts the raw keys and escapes each `id=dsn` pair, so a BTreeMap walk is the same order.
        let pairs: Vec<String> =
            got.iter().map(|(k, v)| format!("{}={}", esc(k), esc(v))).collect();
        want(&mut failures, i, "out", pairs.join("\u{1f}"), row[1].clone(), &input);
        // The key set is its own column because the joined form above is ambiguous: re-joining `id=dsn`
        // cannot show *where* the entry was cut, which is the difference between `Cut` and `CutLast`.
        let ids: Vec<String> = got.keys().map(|k| esc(k)).collect();
        want(&mut failures, i, "ids", ids.join("\u{1f}"), row[2].clone(), &input);
    }
    report("cell_dsns.csv", &failures);
    assert_eq!(rows.len(), 43, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `nodeRowKey` / `rowKeyStore`, checked against keys holding *real* fingerprints.
#[test]
fn row_key_rows_match_go() {
    let rows = records("row_key.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let store = cell(row, 0);
        let key = cell(row, 2);
        let input = format!("store={store} key={}", row[2].clone());

        match store_cells::row_key_store(&key) {
            Some(sid) => {
                want(&mut failures, i, "dec_store", esc(sid), row[3].clone(), &input);
                want(&mut failures, i, "dec_ok", "true".to_string(), row[4].clone(), &input);
            }
            None => {
                want(&mut failures, i, "dec_store", String::new(), row[3].clone(), &input);
                want(&mut failures, i, "dec_ok", "false".to_string(), row[4].clone(), &input);
            }
        }

        if store == "@decode" {
            // The row exists to feed the decoder shapes Go's encoder never produces; there is no
            // `storeID + NUL + fingerprint` claim to check.
            continue;
        }
        // The fingerprint arrives from real Go (the encoder itself is RT-25). Taking the tail of the
        // recorded key and re-joining with the *stored* store id checks the separator, the order and the
        // absence of any extra byte, which is what `applyNodeMoves` keys off.
        let fp = key.split_once('\u{0}').map(|(_, tail)| tail.to_string()).unwrap_or_default();
        assert!(
            !fp.is_empty() && fp.chars().all(|c| c.is_ascii_hexdigit()),
            "row {i}: expected a hex fingerprint after the separator, got {:?}",
            row[2]
        );
        assert!(!fp.contains('\u{0}'), "row {i}: a fingerprint containing NUL would break the encoding");
        want(&mut failures, i, "key", esc(&store_cells::row_key(&store, &fp)), row[2].clone(), &input);
    }
    report("row_key.csv", &failures);
    assert_eq!(rows.len(), 22, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `nodeStoreIDIn`: blank means `cell-0`, and only a *configured* cell is an answer.
#[test]
fn cell_routing_rows_match_go() {
    let rows = records("cell_routing.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let cell = cell(row, 0);
        let stores = store_set(&row[1]);
        let got = store_cells::cell_store_id_in(&cell, &stores);
        want(&mut failures, i, "out", esc(&got), row[2].clone(), &format!("cell={cell} stores={}", row[1]));
    }
    report("cell_routing.csv", &failures);
    assert_eq!(rows.len(), 78, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `containerStoreIDIn`, including the fingerprint-table short circuit and the load-time nil.
#[test]
fn container_routing_rows_match_go() {
    let rows = records("container_routing.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let node = cell(row, 0);
        let next = next_nodes(&row[1]);
        let stores = store_set(&row[2]);
        // `@nil` (AppConfig == nil) and `@empty` (no such node in the list) are the same answer for this
        // port, because the injected argument is "the CellID of the node the scan found", and neither has
        // one. A plain column — including the empty string — is a node that *was* found with that CellID.
        let node_cell = match row[3].as_str() {
            "@nil" | "@empty" => None,
            other => Some(other),
        };
        let got = store_cells::container_store_id_in(&node, &next, &stores, node_cell);
        want(
            &mut failures,
            i,
            "out",
            esc(&got),
            row[4].clone(),
            &format!("node={node} next={} stores={} mode={}", row[1], row[2], row[3]),
        );
    }
    report("container_routing.csv", &failures);
    assert_eq!(rows.len(), 504, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// The heartbeat accumulator, replayed as the scripted op sequence the Go harness ran.
///
/// `signals` is observed in Go by draining the one-slot wake channel around every `add`, so it counts
/// calls to `signal()`; the port's `add() -> bool` must produce the same count.
#[test]
fn deferred_ids_rows_match_go() {
    let rows = records("deferred_ids.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        // `@default` means the Go harness left `deferredMaxRows` alone, so the crate constant is what is
        // being tested here rather than the comparison around it.
        let limit = match row[1].as_str() {
            "@default" => store_batch::DEFERRED_MAX_ROWS,
            other => other
                .parse::<usize>()
                .unwrap_or_else(|e| panic!("row {i}: bad deferredMaxRows {other:?} ({e})")),
        };
        let mut saver = store_batch::DeferredSaver::new().with_max_rows(limit);
        let mut held = store_batch::DeferredIds::new();
        let (mut signals, mut empties) = (0usize, 0usize);
        for op in row[0].split(';') {
            let ids = if op == "E" {
                store_batch::DirtyIds::default()
            } else if let Some(list) = op.strip_prefix("N:") {
                store_batch::DirtyIds { nodes: comma_list(list), containers: Vec::new() }
            } else if let Some(list) = op.strip_prefix("C:") {
                store_batch::DirtyIds {
                    nodes: Vec::new(),
                    containers: comma_list(list)
                        .into_iter()
                        .filter_map(|s| s.parse::<i64>().ok())
                        .collect(),
                }
            } else if op == "T" {
                held = saver.take();
                continue;
            } else if op == "M" {
                saver.merge_back(held.clone());
                continue;
            } else {
                panic!("row {i}: unknown op {op:?}");
            };
            if ids.empty() {
                empties += 1;
            }
            if saver.add(&ids) {
                signals += 1;
            }
        }
        let input = format!("ops={} limit={limit}", row[0]);
        want(&mut failures, i, "rows", saver.rows().to_string(), row[2].clone(), &input);
        want(&mut failures, i, "nodes", esc_set(saver.pending().nodes()), row[3].clone(), &input);
        want(&mut failures, i, "conts", join_ints(saver.pending().containers()), row[4].clone(), &input);
        want(&mut failures, i, "signals", signals.to_string(), row[5].clone(), &input);
        want(&mut failures, i, "empties", empties.to_string(), row[6].clone(), &input);
        want(&mut failures, i, "held_rows", held.rows().to_string(), row[7].clone(), &input);
        want(&mut failures, i, "held_nodes", esc_set(held.nodes()), row[8].clone(), &input);
        want(&mut failures, i, "held_conts", join_ints(held.containers()), row[9].clone(), &input);
    }
    report("deferred_ids.csv", &failures);
    assert_eq!(rows.len(), 120, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `storeJoinStrKeys`: escape each element, then sort the escaped text — the harness sorts after escaping,
/// so the port has to as well or a control-byte id would land in a different position.
fn esc_set<'a>(ids: impl Iterator<Item = &'a str>) -> String {
    let mut parts: Vec<String> = ids.map(esc).collect();
    parts.sort();
    parts.join("\u{1f}")
}

/// `storeJoinIntKeys`: numeric ascending, decimal.
fn join_ints(ids: impl Iterator<Item = i64>) -> String {
    let mut parts: Vec<i64> = ids.collect();
    parts.sort_unstable();
    parts.iter().map(i64::to_string).collect::<Vec<_>>().join("\u{1f}")
}

/// The `arg` column of the `atob_default` rows, read the way `metaUnmap` reads it.
///
/// Two levels of escaping come off here, not one: `metaMap` builds its serialisation out of `storeEsc`'d
/// fields and the row writer then escapes the whole cell, so the `0x1E` / `0x1D` separators only become raw
/// control bytes after the first pass. Going straight to the raw bytes would split on separators that are
/// still written as `\x1E` text and would quietly produce a one-entry map for every row.
fn store_map(raw: &str) -> BTreeMap<String, String> {
    let joined = utf8(unescape_cell(raw), "map column");
    if joined.is_empty() {
        return BTreeMap::new();
    }
    joined
        .split('\u{1e}')
        .map(|rec| {
            // Go's metaUnmap panics rather than guessing when a record has no key separator.
            let at = rec
                .find('\u{1d}')
                .unwrap_or_else(|| panic!("map record without a key separator: {rec:?}"));
            (
                utf8(unescape_cell(&rec[..at]), "map key"),
                utf8(unescape_cell(&rec[at + 1..]), "map value"),
            )
        })
        .collect()
}

fn utf8(bytes: Vec<u8>, what: &str) -> String {
    String::from_utf8(bytes).unwrap_or_else(|e| panic!("{what} is not valid UTF-8 ({e})"))
}

/// One fixture row, replayed through the port, returning the answer in the harness's `%v` form.
fn replay_meta(op: &str, input: &str, arg: &str, def: &str, row: usize) -> String {
    // `metaBuilt`: Go's build() returns (string, error) and the harness flattens the error to `err:<text>`.
    // The five plain constructors never fail — only the deferred json/secret ones can — so an `Err` here is
    // a port bug and is reported as an answer rather than a panic, which keeps the divergence in `report`.
    let built = |r: Result<String, String>| match r {
        Ok(s) => s,
        Err(e) => format!("err:{e}"),
    };
    match op {
        "bool_int" => store_meta::bool_int(input == "1").to_string(),
        "btoa" => store_meta::btoa(input == "1"),
        "atob" => num(store_meta::atob(input)),
        "atob_default" => num(store_meta::atob_default(&store_map(arg), input, def == "1")),
        "atoi" => store_meta::atoi(input).to_string(),
        "atof" => gostr::format_float_f(store_meta::atof(input)),
        "normalize_firewall" => store_meta::normalize_firewall_default_action(input),
        // `boolPtrInt(nil)` is the NULL arm: `%v` of a nil interface.
        "bool_ptr_int" if input.is_empty() => "nil".to_string(),
        "bool_ptr_int" => match store_meta::bool_ptr_int(Some(input == "1")) {
            Some(v) => v.to_string(),
            None => "nil".to_string(),
        },
        "secret_stored_sane" => num(store_meta::secret_stored_sane(input)),
        "entry_text" => {
            let v = input.to_string();
            built(store_meta::text_key("k", move || v.clone()).build())
        }
        "entry_bool" => {
            let v = input == "1";
            built(store_meta::bool_key("k", move || v).build())
        }
        "entry_int" => {
            let v = store_meta::atoi(input);
            built(store_meta::int_key("k", move || v).build())
        }
        "entry_float" => {
            let v = store_meta::atof(input);
            built(store_meta::float_key("k", move || v).build())
        }
        "entry_normalized" => {
            let v = input.to_string();
            let e = store_meta::normalized_text_key("k", move || v.clone());
            let guard = e
                .stored_sane()
                .unwrap_or_else(|| panic!("row {row}: normalizedTextKey must carry a storedSane guard"));
            format!("{}|{}", built(e.build()), num(guard(arg)))
        }
        "src_type" => match arg {
            "text" => {
                let v = input.to_string();
                store_meta::text_key("k", move || v.clone()).source()
            }
            "normalized" => {
                let v = input.to_string();
                store_meta::normalized_text_key("k", move || v.clone()).source()
            }
            "bool" => {
                let v = input == "1";
                store_meta::bool_key("k", move || v).source()
            }
            "int" => {
                let v = store_meta::atoi(input);
                store_meta::int_key("k", move || v).source()
            }
            "float" => {
                let v = store_meta::atof(input);
                store_meta::float_key("k", move || v).source()
            }
            other => panic!("row {row}: unknown src kind {other:?}"),
        }
        .go_type()
        .to_string(),
        other => panic!("row {row}: unknown op {other:?}"),
    }
}

/// RS-05a: the `app_meta` scalar codec and the five plain key constructors, 566 rows.
///
/// Eight rows feed the codec a lone `0xFF` — a byte Postgres refuses in a `text` column ("invalid byte
/// sequence for encoding UTF8") and therefore a byte no Rust `String` can ever hold. Those rows are the
/// record of what real Go said, not something the port can be asked to reproduce; the count is asserted
/// anyway, because a ninth such row would mean the unreachable surface had grown, and that is a decision
/// rather than a detail.
#[test]
fn store_meta_rows_match_go() {
    let rows = records("store_meta.csv");
    let mut failures = Vec::new();
    let mut unreachable: Vec<usize> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let decoded: Vec<Vec<u8>> = (1..=4).map(|c| unescape_cell(&row[c])).collect();
        if decoded.iter().any(|b| std::str::from_utf8(b).is_err()) {
            unreachable.push(i);
            continue;
        }
        let cells: Vec<String> = decoded.into_iter().map(|b| utf8(b, "cell")).collect();
        let (input, arg, def) = (cells[0].as_str(), cells[1].as_str(), cells[2].as_str());
        let got = replay_meta(&row[0], input, arg, def, i);
        want(
            &mut failures,
            i,
            "out",
            esc(&got),
            row[4].clone(),
            &format!("op={} input={input:?} arg={arg:?} def={def:?}", row[0]),
        );
    }
    report("store_meta.csv", &failures);
    assert_eq!(
        unreachable,
        vec![36, 37, 396, 397, 411, 412, 437, 438],
        "the set of rows a Rust String cannot hold moved; that is a signature decision, not a fixture detail"
    );
    assert_eq!(rows.len(), 566, "the recorded corpus moved; regenerate rather than adjust this count");
}

// ---------------------------------------------------------------------------
// RS-05b-1: nodetoken_crypto.go (the at-rest codec, its key sourcing, its key file)
// ---------------------------------------------------------------------------

/// `tokenDir` in the Go harness. The recorded error cells name this path as `<dir>`, which is how a
/// fixture under `t.TempDir()` becomes replayable: the *rule* being pinned is "the message names the
/// path it tried to read", not the random suffix Go gave it.
const TOKEN_DIR: &str = "/tmp/eyves-rs-node-token";

/// `tokenEnvUnset`: "this variable must not exist at all", which an empty one does not. Both fall
/// through to the key file here, but the fixture keeps them as distinct cells and so does this replay.
const ENV_UNSET: &[u8] = b"\x00unset";

/// `tokenNoFile`: make sure the key file is absent, i.e. take the create branch.
const NO_FILE: &[u8] = b"\x00none";

/// Rebuilds the tree `TestRealTokenCodec` used, from scratch, and returns the key-file path.
///
/// Wiped rather than reused so a row left behind by an interrupted run cannot answer the next one: the
/// create branch is only evidence if the file was genuinely absent when it ran.
fn token_tree() -> String {
    use std::os::unix::fs::DirBuilderExt;
    let _ = std::fs::remove_dir_all(TOKEN_DIR);
    let nested = format!("{TOKEN_DIR}/deep/nest");
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&nested)
        .unwrap_or_else(|e| panic!("mkdir {nested}: {e}"));
    // The same two string rules the corpus pins, applied to the fixture layout: `getDBPath` swaps the
    // extension, the key file appends `.tokenkey`.
    let cfg = format!("{nested}/config.json");
    let key = eyves_configstore::node_token::key_file_path(&cfg, None);
    assert_eq!(key, format!("{nested}/config.db.tokenkey"), "the port's own path rule moved");
    key
}

/// `storeUnesc` on a byte column, decoded as the AES key the harness would have handed to Go.
fn key_cell(row: &[String], column: usize, what: &str, row_no: usize) -> Vec<u8> {
    let text = unescape_cell(&row[column]);
    gohex::decode(&text).unwrap_or_else(|| {
        panic!("row {row_no}: the {what} cell {:?} is not hex text", row[column])
    })
}

/// `tokenFileMatchesKey`: the invariant the create branch must keep — the process uses the key it wrote.
fn file_matches_key(path: &str, key: &[u8]) -> bool {
    match std::fs::read(path) {
        Ok(raw) => trim_space(&raw) == gohex::encode(key).into_bytes(),
        Err(_) => false,
    }
}

/// The harness's `isLowerHex` + `isHex`, mirrored rather than assumed: the create branch is only correct
/// if it writes the *lower-case* spelling, and a port that used `{:X}` would still round-trip.
fn is_lower_hex(s: &str) -> bool {
    s.len() == 64
        && s == s.to_lowercase()
        && s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// `os.WriteFile(path, data, mode)` — creation mode only, which is why the harness removes the file
/// first (an existing file keeps its old mode, and the `world` rows would then test nothing).
fn write_file(path: &str, data: &[u8], mode: u32) {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(mode)
        .open(path)
        .unwrap_or_else(|e| panic!("write {path}: {e}"));
    file.write_all(data).unwrap_or_else(|e| panic!("write {path}: {e}"));
}

/// `tokenEnv(a, b, tokenResolve)` — the sourcing order, judged by what it settled on.
fn token_resolve(row: &[String], key_file: &str) -> Vec<u8> {
    let raw = unescape_cell(&row[1]);
    let prev = unescape_cell(&row[2]);
    let primary: &[u8] = if raw == ENV_UNSET { b"" } else { &raw };
    if trim_space(primary).is_empty() {
        // Go's harness removes the file so this row cannot read the previous row's key.
        let _ = std::fs::remove_file(key_file);
    }
    let keys = match node_token::resolve_keys(primary, &prev, || {
        node_token::load_or_create_key_file(key_file)
    }) {
        Ok(keys) => keys,
        Err(e) => return format!("err:{e}").into_bytes(),
    };
    let hexes: Vec<String> = keys.previous.iter().map(|k| gohex::encode(k)).collect();
    if !trim_space(primary).is_empty() {
        // The env arm keeps the list in the order it was written; sorting it here would hide a port that
        // deduplicated or reordered the rotation list.
        format!("env:{}|{}", gohex::encode(&keys.primary), hexes.join(",")).into_bytes()
    } else {
        format!(
            "file:len={}:matches={}:prev={}|hex={}",
            keys.primary.len(),
            file_matches_key(key_file, &keys.primary),
            hexes.len(),
            hexes.join(",")
        )
        .into_bytes()
    }
}

/// `tokenKeyFile`: the read arm's three outcomes and the create arm's guarantees.
fn token_key_file(row: &[String], key_file: &str) -> Vec<u8> {
    use std::os::unix::fs::DirBuilderExt;
    let body = unescape_cell(&row[1]);
    let dir = gofilepath::dir(key_file);
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)
        .unwrap_or_else(|e| panic!("mkdir {dir}: {e}"));
    // Removed on *every* row, including the ones that then write a body: `os.WriteFile` does not change
    // the mode of an existing file, so a leftover 0600 from the previous row would make the `world` rows
    // claim a permission the fixture never set (RT-29 ② in the manual).
    let _ = std::fs::remove_file(key_file);
    if body != NO_FILE {
        write_file(key_file, &body, if row[2] == "world" { 0o644 } else { 0o600 });
    }
    let key = match node_token::load_or_create_key_file(key_file) {
        // The path inside the sentence is the point of the row, so `<dir>` stands back in for the tree.
        Err(e) => return format!("err:{}", e.replace(TOKEN_DIR, "<dir>")).into_bytes(),
        Ok(key) => key,
    };
    let file = std::fs::metadata(key_file)
        .unwrap_or_else(|e| panic!("row after a successful load has no key file: {e}"));
    let parent = std::fs::metadata(&dir)
        .unwrap_or_else(|e| panic!("row after a successful load has no key directory: {e}"));
    // Go renders `info.Mode().Perm()` with `%04o`; `& 0o777` is the same three octal digits.
    let mode = file.permissions().mode() & 0o777;
    let dirmode = parent.permissions().mode() & 0o777;
    if body == NO_FILE {
        let hex = gohex::encode(&key);
        format!(
            "created:mode={mode:04o}:dirmode={dirmode:04o}:len={}:lowerhex={}:matches={}",
            hex.len(),
            is_lower_hex(&hex),
            file_matches_key(key_file, &key)
        )
        .into_bytes()
    } else {
        // An existing file is read verbatim, so the key itself is part of the contract.
        format!("ok:{}:mode={mode:04o}", gohex::encode(&key)).into_bytes()
    }
}

/// `tokenEnv(a, "", func() { return tokenEncryptShort(in) })`.
fn token_encrypt_short(row: &[String], key_file: &str) -> Vec<u8> {
    let raw = unescape_cell(&row[1]);
    let primary: &[u8] = if raw == ENV_UNSET { b"" } else { &raw };
    let plain = cell(row, 3);
    // A closure that only borrows is `Copy`, so this is the one key source the row uses — the same
    // environment a real process would read on both the encrypt and the decrypt call.
    let keys =
        || node_token::resolve_keys(primary, b"", || node_token::load_or_create_key_file(key_file));
    let got = match node_token::encrypt_node_token(&plain, keys) {
        Ok(got) => got,
        Err(e) => return format!("err:{e}").into_bytes(),
    };
    if plain.is_empty() || plain.starts_with(node_token::NODE_TOKEN_ENC_PREFIX) {
        return format!("ok:{got}").into_bytes();
    }
    // A real encryption carries a fresh nonce, so the cell records invariants rather than bytes.
    let back = node_token::decrypt_node_token(&got, keys);
    let (roundtrip, decerr) = match &back {
        Ok(bytes) => (bytes == plain.as_bytes(), None),
        Err(e) => (false, Some(e.clone())),
    };
    // Go renders `%v` of a nil error as the literal `<nil>`.
    format!(
        "ok:len={}:roundtrip={}:decerr={}",
        got.len(),
        roundtrip,
        decerr.unwrap_or_else(|| "<nil>".to_string())
    )
    .into_bytes()
}

/// RS-05b-1: `nodetoken_crypto.go`, 1,019 rows over seven ops.
///
/// The three non-deterministic columns are replayed the way the fixture made them deterministic (see the
/// header of `refbackend/internal/config/rustoracle_token_test.go`): the nonce is an input column, the
/// random-key branches record only their guarantees, and the key path inside an error sentence is `<dir>`.
/// `tests/` cannot see anything private, which is why `encoding/hex` lives in
/// [`eyves_core::gohex`] (RD-27) instead of being copied a third time here.
#[test]
fn node_token_rows_match_go() {
    let rows = records("node_token.csv");
    let key_file = token_tree();
    let mut failures = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        let out: Vec<u8> = match row[0].as_str() {
            "parse_key" => match node_token::parse_hex_aes256_key(&unescape_cell(&row[1])) {
                Ok(key) => format!("ok:{}", gohex::encode(&key)).into_bytes(),
                Err(e) => format!("err:{e}").into_bytes(),
            },
            "key_path" => {
                format!("ok:{}", node_token::key_file_path(&cell(row, 1), None)).into_bytes()
            }
            "resolve_env" => token_resolve(row, &key_file),
            "key_file" => token_key_file(row, &key_file),
            "encrypt_short" => token_encrypt_short(row, &key_file),
            "seal" => {
                let key = key_cell(row, 1, "key", i);
                let nonce = key_cell(row, 2, "nonce", i);
                let plain = cell(row, 3);
                match node_token::encrypt_node_token_with(&key, &nonce, plain.as_bytes()) {
                    Ok(blob) => format!("ok:{blob}").into_bytes(),
                    Err(e) => format!("err:{e}").into_bytes(),
                }
            }
            "open" => {
                let raw = unescape_cell(&row[1]);
                let prev = unescape_cell(&row[2]);
                let primary: &[u8] = if raw == ENV_UNSET { b"" } else { &raw };
                let stored = cell(row, 3);
                match node_token::decrypt_node_token(&stored, || {
                    node_token::resolve_keys(primary, &prev, || {
                        node_token::load_or_create_key_file(&key_file)
                    })
                }) {
                    // `tokenOut` concatenates without validating, so the comparison is byte-wise.
                    Ok(plain) => {
                        let mut out = b"ok:".to_vec();
                        out.extend(plain);
                        out
                    }
                    Err(e) => format!("err:{e}").into_bytes(),
                }
            }
            other => panic!("row {i}: unknown op {other:?}"),
        };
        *seen.entry(row[0].clone()).or_default() += 1;
        want_bytes(
            &mut failures,
            i,
            "out",
            out,
            unescape_cell(&row[4]),
            &format!("op={} a={} b={} in={}", row[0], row[1], row[2], row[3]),
        );
    }
    report("node_token.csv", &failures);
    // The distribution is asserted alongside the total, so an op that stops being reached cannot hide
    // behind rows from another one.
    assert_eq!(
        seen,
        BTreeMap::from([
            ("parse_key".to_string(), 38),
            ("resolve_env".to_string(), 170),
            ("key_path".to_string(), 14),
            ("key_file".to_string(), 32),
            ("encrypt_short".to_string(), 44),
            ("seal".to_string(), 171),
            ("open".to_string(), 550),
        ]),
        "node_token.csv op distribution changed shape"
    );
    assert_eq!(rows.len(), 1019, "the recorded corpus moved; regenerate rather than adjust this count");
    let _ = std::fs::remove_dir_all(TOKEN_DIR);
}

// ---------------------------------------------------------------------------
// RS-05b-2 — secrets_at_rest.go
// ---------------------------------------------------------------------------

/// The fixture's at-rest key — `tokenKeyA` in `rustoracle_secrets_test.go`, the same 64 hex characters
/// `rustoracle_token_test.go` seals with. Written out rather than lifted from `node_token.csv` so that a
/// change to either corpus shows up here as a failure instead of as a silent re-keying.
const SECRETS_KEY_HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// `secretsSeal` in the Go harness: the write-side stand-in for `EncryptSecretAtRest`, carrying the same
/// "an already-prefixed value is returned untouched" arm `EncryptNodeToken` has — which is what makes the
/// duplicated-field-name rows single-sealed on both sides.
fn secrets_seal(plain: &[u8]) -> Vec<u8> {
    const PREFIX: &[u8] = b"enc:v1:";
    if plain.starts_with(PREFIX) {
        return plain.to_vec();
    }
    let mut out = PREFIX.to_vec();
    out.extend_from_slice(eyves_core::gob64::std_encode(plain).as_bytes());
    out
}

/// RS-05b-2: the JSON-boundary half of `secrets_at_rest.go`, 92 rows over five ops.
///
/// Two of those ops are replayed against the **real** cipher, which is the point of the fixture's shape:
/// encryption is the only direction randomness touches, so `sealed()` cells hold genuine AES-256-GCM blobs
/// (`tokenSeal`, RS-05b-1) and the `unmarshal` / `taskdec` rows go through [`secrets_at_rest::decrypt_secret_at_rest`]
/// with that key. A port that opened the blob wrongly, or that returned the ciphertext because opening
/// failed, fails those rows rather than being praised for a clean-looking `enc:v1:` prefix.
#[test]
fn secrets_at_rest_rows_match_go() {
    let rows = records("secrets_at_rest.csv");
    let key = gohex::decode(SECRETS_KEY_HEX.as_bytes()).expect("the fixture key is hex");
    let keys = || Ok(node_token::NodeTokenKeys { primary: key.clone(), previous: Vec::new() });
    let open = |stored: &[u8]| secrets_at_rest::decrypt_secret_at_rest(stored, keys);
    let mut failures = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        let doc = unescape_cell(&row[1]);
        // Field names are ASCII in every registry entry, so the cell round-trips through UTF-8; the
        // separator is the 0x1F the harness joined on, and an empty cell means "no fields at all".
        let names = String::from_utf8(unescape_cell(&row[2]))
            .unwrap_or_else(|e| panic!("row {i}: field cell is not UTF-8: {e}"));
        let fields: Vec<&str> = if names.is_empty() { Vec::new() } else { names.split('\u{1f}').collect() };
        let input = format!("op={} doc={} fields={}", row[0], row[1], row[2]);
        let result: Result<Vec<u8>, gojson::Error> = match row[0].as_str() {
            "marshal" => {
                let (value, err) = gojson::unmarshal_any(&doc);
                assert!(err.is_none(), "row {i}: the fixture's marshal document does not decode: {err:?}");
                secrets_at_rest::marshal_encrypting_fields(&value, &fields, &secrets_seal)
            }
            "unmarshal" => secrets_at_rest::unmarshal_decrypting_fields(&doc, &fields, &open),
            "sane" => {
                let got = if secrets_at_rest::json_fields_encrypted_sane(&doc, &fields) { b"true".to_vec() } else { b"false".to_vec() };
                want_bytes(&mut failures, i, "out", got, unescape_cell(&row[3]), &input);
                want_bytes(&mut failures, i, "err", Vec::new(), unescape_cell(&row[4]), &input);
                *seen.entry(row[0].clone()).or_default() += 1;
                continue;
            }
            "task" => Ok(secrets_at_rest::transform_task_config_secret(&doc, &secrets_seal)),
            "taskdec" => Ok(secrets_at_rest::transform_task_config_secret(&doc, &open)),
            other => panic!("row {i}: unknown op {other:?}"),
        };
        // Go returns the zero string beside a non-nil error, and the fixture records exactly that pair.
        let (out, err) = match result {
            Ok(bytes) => (bytes, Vec::new()),
            Err(e) => (Vec::new(), e.to_string().into_bytes()),
        };
        want_bytes(&mut failures, i, "out", out, unescape_cell(&row[3]), &input);
        want_bytes(&mut failures, i, "err", err, unescape_cell(&row[4]), &input);
        *seen.entry(row[0].clone()).or_default() += 1;
    }
    report("secrets_at_rest.csv", &failures);
    assert_eq!(
        seen,
        BTreeMap::from([
            ("marshal".to_string(), 26),
            ("unmarshal".to_string(), 20),
            ("sane".to_string(), 21),
            ("task".to_string(), 21),
            ("taskdec".to_string(), 4),
        ]),
        "secrets_at_rest.csv op distribution changed shape"
    );
    assert_eq!(rows.len(), 92, "the recorded corpus moved; regenerate rather than adjust this count");
}

// ---------------------------------------------------------------------------
// RS-05b-3 — store_meta.go's three remaining constructors
// ---------------------------------------------------------------------------

/// `secretsBlob` in the Go harness, hand-rolled: the crate has no regex dependency and this is the only
/// place in the contract suite that needs one. Each run starts at the `enc:v1:` prefix and ends after the
/// last base64 byte, so a fold replaces a whole blob and nothing around it.
fn blob_runs(text: &[u8]) -> Vec<(usize, usize)> {
    const PREFIX: &[u8] = b"enc:v1:";
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(off) = find(text, at, PREFIX) {
        let mut end = off + PREFIX.len();
        while end < text.len()
            && matches!(text[end], b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'+' | b'/' | b'=')
        {
            end += 1;
        }
        out.push((off, end));
        at = end;
    }
    out
}

fn find(haystack: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    haystack[from..].windows(needle.len()).position(|w| w == needle).map(|at| at + from)
}

/// Compares the port's answer against Go's for an `entry_jsonsecret` row, where the two sides cannot be
/// equal as text: the fixture sealed with `secretsSeal` (`enc:v1:` + base64 of the plaintext) and the port
/// sealed with the real AES-256-GCM, because `EncryptSecretAtRest` is the write direction randomness
/// belongs to. So the comparison has two halves, and each one catches mistakes the other cannot see.
///
/// 1. **Structure**: fold every blob run on both sides to `enc:v1:*` and require the documents to match.
///    That is what notices a field the port left plain, one it sealed that should have stayed plain, a key
///    order that drifted, or a blob count that differs.
/// 2. **Content**: opening the port's blob must yield the plaintext whose stand-in seal *is* Go's blob.
///    The one exception is `EncryptNodeToken`'s already-a-blob arm — a field that already held `enc:v1:…`
///    is copied, not sealed twice, and a copied blob need not open with the fixture key. That exception is
///    granted only when the same bytes appear in the row's input document, which is what makes the copy
///    visible rather than assumed: without that condition a port that base64-encodes instead of encrypting
///    would reproduce the fixture's stand-in column exactly and pass every row in this op.
///
/// The first check alone would pass a port that sealed the wrong *value* (same shape, different bytes), and
/// the second alone would not notice a document that stopped being re-encoded. Note the order of the arms:
/// byte-equality is tried first precisely because a fixture blob can be openable (the `enc:v1:ABEi…` cell is
/// a real RS-05b-1 seal of `s`), and re-sealing what it opens would turn a correct pass-through into a
/// mismatch.
fn keys_blobs_match(
    failures: &mut Vec<String>,
    row: usize,
    input: &str,
    got: &[u8],
    expected: &[u8],
    key: &[u8],
    source_doc: &[u8],
) {
    let fold = |text: &[u8]| -> Vec<u8> {
        let mut out = Vec::with_capacity(text.len());
        let mut done = 0;
        for (start, stop) in blob_runs(text) {
            out.extend_from_slice(&text[done..start]);
            out.extend_from_slice(b"enc:v1:*");
            done = stop;
        }
        out.extend_from_slice(&text[done..]);
        out
    };
    let (runs, want_runs) = (blob_runs(got), blob_runs(expected));
    if fold(got) != fold(expected) || runs.len() != want_runs.len() {
        failures.push(format!("row {row} {input}: out = {got:?}, Go said {expected:?}"));
        return;
    }
    let keys = || Ok(node_token::NodeTokenKeys { primary: key.to_vec(), previous: Vec::new() });
    for ((gs, ge), (ws, we)) in runs.iter().zip(want_runs.iter()) {
        let (mine, theirs) = (&got[*gs..*ge], &expected[*ws..*we]);
        let plain = secrets_at_rest::decrypt_secret_at_rest(mine, keys);
        if !plain.is_empty() && secrets_seal(&plain) == theirs {
            continue;
        }
        if mine == theirs && find(source_doc, 0, mine).is_some() {
            continue;
        }
        failures.push(format!(
            "row {row} {input}: blob {mine:?} is neither a seal of what Go sealed {theirs:?} nor a copy of an input blob"
        ));
    }
}

fn u8_flag(on: bool) -> Vec<u8> {
    if on { b"1".to_vec() } else { b"0".to_vec() }
}

/// `keysValue`: the three probe cells are Go floats that `json.Marshal` refuses, everything else is a
/// document decoded by the same [`gojson::unmarshal_any`] the load path uses.
fn keys_value(raw: &[u8], row: usize) -> gojson::Value {
    match raw {
        b"!NaN" => gojson::Value::Number(gojson::Number::of(f64::NAN)),
        b"!+Inf" => gojson::Value::Number(gojson::Number::of(f64::INFINITY)),
        b"!-Inf" => gojson::Value::Number(gojson::Number::of(f64::NEG_INFINITY)),
        _ => {
            let (value, err) = gojson::unmarshal_any(raw);
            assert!(err.is_none(), "row {row}: an input cell must be a decodable document: {err:?}");
            value
        }
    }
}

/// `keysEntry`, for the `guard` op's single question — does this constructor install a `storedSane` at all.
fn keys_entry(kind: &str, key: &[u8]) -> store_meta::MetaEntry {
    let keys = {
        let key = key.to_vec();
        move || Ok(node_token::NodeTokenKeys { primary: key.clone(), previous: Vec::new() })
    };
    match kind {
        "text" => store_meta::text_key("k", || "v".to_string()),
        "normalized" => store_meta::normalized_text_key("k", || "v".to_string()),
        "bool" => store_meta::bool_key("k", || true),
        "int" => store_meta::int_key("k", || 1),
        "float" => store_meta::float_key("k", || 1.0),
        "json" => store_meta::json_key("k", || gojson::Value::Str(b"v".to_vec())),
        "secret" => store_meta::secret_key("k", || "v".to_string(), keys),
        "jsonsecret" => store_meta::json_secret_key(
            "k",
            || gojson::Value::Str(b"v".to_vec()),
            vec!["secret".to_string()],
            keys,
        ),
        other => panic!("unknown constructor kind {other:?}"),
    }
}

/// `keysSource`, for the `src_type` op: what the constructor's `src()` hands back, compared by `%T`.
fn keys_src_entry(kind: &str, raw: Vec<u8>, fields: Vec<String>, key: &[u8]) -> store_meta::MetaEntry {
    let keys = {
        let key = key.to_vec();
        move || Ok(node_token::NodeTokenKeys { primary: key.clone(), previous: Vec::new() })
    };
    match kind {
        "json" => store_meta::json_key("k", move || keys_value(&raw, 0)),
        "jsonsecret" => store_meta::json_secret_key("k", move || keys_value(&raw, 0), fields, keys),
        "secret" => store_meta::secret_key("k", move || String::from_utf8_lossy(&raw).into_owned(), keys),
        other => panic!("unknown src kind {other:?}"),
    }
}

/// RS-05b-3: `jsonKey` / `secretKey` / `jsonSecretKey`, 81 rows over seven ops.
///
/// The shape is RS-05b-1's treatment of randomness: an input column carries what no replay can reproduce
/// (the AES-GCM nonce), and the op whose output *is* random records the pinned marshal instead — with
/// [`keys_opened_blobs`] proving the port's genuine blobs open back to the same plaintexts. `entry_secret`
/// also runs the constructor and recovers the nonce it drew, so a `secret_key` that stopped calling
/// [`node_token::encrypt_node_token`] fails here rather than passing on blob-shaped bytes.
#[test]
fn key_constructors_rows_match_go() {
    let rows = records("key_constructors.csv");
    let key = gohex::decode(SECRETS_KEY_HEX.as_bytes()).expect("the fixture key is hex");
    let mut failures = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        let raw = unescape_cell(&row[1]);
        // Field names are ASCII in every registry entry, so the cell round-trips through UTF-8; the
        // separator is the 0x1F the harness joined on, and an empty cell means "no fields at all".
        let names = String::from_utf8(unescape_cell(&row[2]))
            .unwrap_or_else(|e| panic!("row {i}: the field cell is not UTF-8: {e}"));
        let fields: Vec<String> =
            if names.is_empty() { Vec::new() } else { names.split('\u{1f}').map(str::to_string).collect() };
        let arg = unescape_cell(&row[3]);
        let input = format!("op={} in={} fields={} arg={}", row[0], row[1], row[2], row[3]);
        let got: Vec<u8> = match row[0].as_str() {
            "entry_json" => {
                let value = keys_value(&raw, i);
                let entry = store_meta::json_key("k", move || value.clone());
                match entry.build() {
                    Ok(built) => built.into_bytes(),
                    Err(e) => format!("err:{e}").into_bytes(),
                }
            }
            "entry_secret" => {
                // The pinned column is `keysSecretBuild`: the two arms that never reach the cipher, then
                // the deterministic seal with the row's nonce. `encrypt_node_token_with` *is* what
                // `secret_key`'s build calls (`seal`), so the bytes are the port's own answer.
                let nonce = gohex::decode(&arg)
                    .unwrap_or_else(|| panic!("row {i}: the nonce cell {:?} is not hex", row[3]));
                let sealed = node_token::encrypt_node_token_with(&key, &nonce, &raw);
                let short = raw.is_empty() || raw.starts_with(node_token::NODE_TOKEN_ENC_PREFIX.as_bytes());
                // Then the constructor itself, for every cell a Rust `String` can hold. A Go `string` is a
                // byte sequence and can carry `a\xFFb`; `secret_key`'s getter is `Fn() -> String` because
                // each real caller returns a *decoded* config field, which the JSON decoder has already
                // coerced to valid UTF-8. So the byte-exact column above is the assertion for that one
                // row, and the constructor's build is checked on the other six — including the nonce
                // recovery, which is what says the build really ran the pinned cipher.
                if let Ok(text) = std::str::from_utf8(&raw) {
                    let text = text.to_string();
                    let entry = store_meta::secret_key(
                        "k",
                        move || text.clone(),
                        {
                            let key = key.clone();
                            move || Ok(node_token::NodeTokenKeys { primary: key.clone(), previous: Vec::new() })
                        },
                    );
                    let built =
                        entry.build().unwrap_or_else(|e| panic!("row {i}: secretKey build failed: {e}"));
                    if short {
                        assert_eq!(
                            built.as_bytes(),
                            raw.as_slice(),
                            "row {i}: short-circuit arm rewrote {:?}",
                            row[1]
                        );
                    } else {
                        let drawn = built.strip_prefix(node_token::NODE_TOKEN_ENC_PREFIX).unwrap_or(&built);
                        let blob = eyves_core::gob64::std_decode(drawn.as_bytes())
                            .unwrap_or_else(|e| panic!("row {i}: secretKey produced a non-base64 blob: {e}"));
                        assert_eq!(
                            node_token::encrypt_node_token_with(&key, &blob[..12], &raw)
                                .unwrap_or_else(|e| panic!("row {i}: {e}")),
                            built,
                            "row {i}: secretKey's build is not EncryptNodeToken"
                        );
                        // Two nonces must not give one blob; that is the whole reason the column exists,
                        // and it is the difference between a fresh ciphertext and a rewrite every save.
                        let other: Vec<u8> = if arg.starts_with(b"00") { vec![0xff; 12] } else { vec![0; 12] };
                        assert_ne!(
                            node_token::encrypt_node_token_with(&key, &other, &raw)
                                .unwrap_or_else(|e| panic!("row {i}: {e}")),
                            built,
                            "row {i}: two nonces produced one blob"
                        );
                    }
                }
                if raw.is_empty() {
                    Vec::new()
                } else if short {
                    raw.clone()
                } else {
                    sealed.unwrap_or_else(|e| panic!("row {i}: {e}")).into_bytes()
                }
            }
            "sane_secret" => {
                let entry = store_meta::secret_key("k", || "x".to_string(), {
                    let key = key.clone();
                    move || Ok(node_token::NodeTokenKeys { primary: key.clone(), previous: Vec::new() })
                });
                let sane = entry.stored_sane().unwrap_or_else(|| panic!("row {i}: secretKey installs no guard"));
                // `raw` may hold undecodable bytes (`a\xFFb`), and the guard is a `&str` seam. It asks only
                // "is it empty" and "do these seven ASCII bytes start it", and lossy conversion can neither
                // add nor remove either, so the answer is the one Go's `func(raw string) bool` gives.
                u8_flag(sane(&String::from_utf8_lossy(&raw)))
            }
            "entry_jsonsecret" => {
                let value = keys_value(&raw, i);
                let entry = store_meta::json_secret_key(
                    "k",
                    move || value.clone(),
                    fields.clone(),
                    {
                        let key = key.clone();
                        move || Ok(node_token::NodeTokenKeys { primary: key.clone(), previous: Vec::new() })
                    },
                );
                let built = entry
                    .build()
                    .unwrap_or_else(|e| panic!("row {i}: jsonSecretKey build failed: {e}"));
                let want = unescape_cell(&row[4]);
                keys_blobs_match(&mut failures, i, &input, built.as_bytes(), &want, &key, &raw);
                Vec::new()
            }
            "sane_jsonsecret" => {
                let value = keys_value(&raw, i);
                let entry = store_meta::json_secret_key(
                    "k",
                    move || value.clone(),
                    fields.clone(),
                    {
                        let key = key.clone();
                        move || Ok(node_token::NodeTokenKeys { primary: key.clone(), previous: Vec::new() })
                    },
                );
                let sane = entry
                    .stored_sane()
                    .unwrap_or_else(|| panic!("row {i}: jsonSecretKey installs no guard"));
                u8_string(sane(&String::from_utf8_lossy(&raw)))
            }
            "guard" => {
                let kind = String::from_utf8(raw.clone()).unwrap_or_else(|e| panic!("row {i}: {e}"));
                u8_flag(keys_entry(&kind, &key).stored_sane().is_some())
            }
            "src_type" => {
                let kind = String::from_utf8(arg.clone()).unwrap_or_else(|e| panic!("row {i}: {e}"));
                keys_src_entry(&kind, raw.clone(), fields, &key).source().go_type().as_bytes().to_vec()
            }
            other => panic!("row {i}: unknown op {other:?}"),
        };
        // `entry_jsonsecret` compared its document inside the arm (random blobs); every other op is a
        // byte-for-byte cell comparison.
        if row[0] != "entry_jsonsecret" {
            want_bytes(&mut failures, i, "out", got, unescape_cell(&row[4]), &input);
        }
        *seen.entry(row[0].clone()).or_default() += 1;
    }
    report("key_constructors.csv", &failures);
    assert_eq!(
        seen,
        BTreeMap::from([
            ("entry_json".to_string(), 11),
            ("entry_secret".to_string(), 14),
            ("sane_secret".to_string(), 7),
            ("entry_jsonsecret".to_string(), 12),
            ("sane_jsonsecret".to_string(), 12),
            ("guard".to_string(), 8),
            ("src_type".to_string(), 17),
        ]),
        "key_constructors.csv op distribution changed shape"
    );
    assert_eq!(rows.len(), 81, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `strconv.FormatBool`, for the arm whose Go cell is a bool rather than the harness's `1`/`0` flag.
fn u8_string(on: bool) -> Vec<u8> {
    if on { b"true".to_vec() } else { b"false".to_vec() }
}
// ---------------------------------------------------------------------------
// RS-05b-3-n: config.go's language / update-source normalisers (the metaEntries prerequisite)
// ---------------------------------------------------------------------------

/// The four functions `metaEntries` runs before a value reaches `fingerprint`: `NormalizeLanguage`,
/// `DefaultUpdateSourceComponents`, `isRetiredDefaultUpdateSource`, `NormalizeUpdateSource`.
///
/// `version.Repo` is a Go package-level `var` that the oracle pins per row; the port has no process state,
/// so the same text arrives as [`UpdateSourceDefaults::repo`] — the one deliberate shape difference in this
/// replay, and the reason the `components` op takes an argument the Go one does not.
///
/// The corpus deliberately keeps `to_lower` inside its supported subset: no `version.Repo` row carries a
/// *cased* non-ASCII letter, because materialising Go's `unicode.ToLower` on one needs `CaseRanges`, which
/// RD-25④ forbids widening for. `İ:` and `ı:` are the two non-ASCII build constants that stay exact.
#[test]
fn normalize_rows_match_go() {
    let rows = records("normalize.csv");
    let mut failures = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        let input = format!(
            "op={} a={} b={} c={} d={} e={} f={}",
            row[0], row[1], row[2], row[3], row[4], row[5], row[6]
        );
        let got = match row[0].as_str() {
            "language" => esc(&normalize::normalize_language(&unescape_cell(&row[1]))),
            "components" => {
                let repo = cell(row, 1);
                let (platform, owner, name) = normalize::default_update_source_components(
                    &normalize::UpdateSourceDefaults { repo: &repo },
                );
                esc(&[platform, owner, name].join("\u{1f}"))
            }
            "retired" => num(normalize::is_retired_default_update_source(
                &cell(row, 1),
                &cell(row, 2),
                &cell(row, 3),
            )),
            "usource" => {
                let repo = cell(row, 1);
                let source = eyves_core::cfg_model::UpdateSource {
                    platform: cell(row, 2),
                    owner: cell(row, 3),
                    repo: cell(row, 4),
                    branch: cell(row, 5),
                    token: String::new(),
                    asset_prefix: cell(row, 6),
                };
                let u = normalize::normalize_update_source(
                    &source,
                    &normalize::UpdateSourceDefaults { repo: &repo },
                );
                // Declaration order, with the token the caller never supplied — Go marshals the same six.
                esc(&[u.platform, u.owner, u.repo, u.branch, u.token, u.asset_prefix].join("\u{1f}"))
            }
            other => panic!("row {i}: unknown op {other:?}"),
        };
        want(&mut failures, i, "out", got, row[7].clone(), &input);
        *seen.entry(row[0].clone()).or_default() += 1;
    }
    report("normalize.csv", &failures);
    assert_eq!(
        seen,
        BTreeMap::from([
            ("language".to_string(), 31),
            ("components".to_string(), 16),
            ("retired".to_string(), 9),
            ("usource".to_string(), 108),
        ]),
        "normalize.csv op distribution changed shape"
    );
    assert_eq!(rows.len(), 164, "the recorded corpus moved; regenerate rather than adjust this count");
}

// ---------------------------------------------------------------------------
// RS-05b-3-r: secret_registry.go (the one table app_meta's secret lists come from)
// ---------------------------------------------------------------------------

/// `SecretFieldPaths` / `AtRestSecretMetaKeys` / `AtRestJSONSecretFields` / `SecretFieldPaths`'s pairing
/// with each row's `MetaKey` and `JSONName`, plus the `dups` precondition that keeps the dedup arm
/// unreachable.
///
/// The `entry` rows are the only ones that pin *which* names belong to *which* document: `paths` and
/// `jsonfields` separately stay consistent with a port that shuffled the pairing, and a shuffled pairing is
/// a credential that gets stored as plaintext while the panel still reports it encrypted.
#[test]
fn secret_registry_rows_match_go() {
    let rows = records("secret_registry.csv");
    let mut failures = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        let a = cell(row, 1);
        let input = format!("op={} a={}", row[0], row[1]);
        let got = match row[0].as_str() {
            "paths" => secret_registry::secret_field_paths().join("\u{1f}"),
            "metakeys" => secret_registry::at_rest_secret_meta_keys().join("\u{1f}"),
            "dups" => secret_registry::duplicate_json_field_pairs().to_string(),
            "entry" => match secret_registry::secret_field_for(&a) {
                Some(e) => vec![e.path, e.meta_key, e.json_name].join("\u{1f}"),
                None => "-".to_string(),
            },
            "jsonfields" => {
                let f = secret_registry::at_rest_json_secret_fields(&a);
                format!("{} {}", f.len(), f.join("\u{1f}"))
            }
            other => panic!("row {i}: unknown op {other:?}"),
        };
        want(&mut failures, i, "out", esc(&got), row[2].clone(), &input);
        *seen.entry(row[0].clone()).or_default() += 1;
    }
    report("secret_registry.csv", &failures);
    assert_eq!(
        seen,
        BTreeMap::from([
            ("paths".to_string(), 1),
            ("metakeys".to_string(), 1),
            ("dups".to_string(), 1),
            ("entry".to_string(), 38),
            ("jsonfields".to_string(), 19),
        ]),
        "secret_registry.csv op distribution changed shape"
    );
    assert_eq!(rows.len(), 60, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// The full config `meta_entries.csv` was recorded from.
///
/// `cfg_fixture` is generated by `/tmp/eyves-impl/tools/gen_cfg_model.py`, which emits **both** this builder
/// and the Go one the oracle calls (`refbackend/internal/config/rustoracle_model_build_document_test.go:75`)
/// out of one table, and `crates/eyves-core/tests/cfg_model.csv` already compares the two halves' JSON byte
/// for byte — so this binary replays against the input Go actually had, without the port guessing at 124
/// field values from a comment. Typing a second fixture here would be RD-20's second implementation of one
/// standard, and the standard is "the config the oracle ran".
///
/// `allow(dead_code, unused_imports)` is not a waiver: the generated tree builds every struct in
/// `EyvescloudConfig`'s closure (9,469 lines) because `cfg_model.csv` asks about all of them, and this row set
/// asks about 124 keys — so most of the tree, and the one non-glob re-export in it, are unused *here* while
/// both are used by the binary they were generated for.
#[allow(dead_code, unused_imports)]
#[path = "../../eyves-core/tests/cfg_fixture/mod.rs"]
mod cfg_fixture;

/// `metaTsKey` in the oracle: the one entry whose source Go reads from the clock *inside* `metaEntries`, so
/// no replay can reproduce its text and the corpus records a verdict (`fp` = `ts`, `build` = `same:19`)
/// instead of a byte string.
const META_TS_KEY: &str = "updated_at";

/// The four `guard` inputs, verbatim from the oracle's `metaRow`.
///
/// They are chosen, not sampled: `""` and `"x"` separate an empty row from a garbage row, and the two JSON
/// documents are the ones a `jsonFieldsEncryptedSane` walk can parse at all. That is why the three guard
/// families answer `0␟0␟0␟0` (a normalised text is none of these), `1␟0␟0␟0` (a seal accepts empty and
/// `enc:v1:`) and `1␟1␟1␟1` (nothing parses, so nothing is plaintext), and why `smtp_settings` alone answers
/// `1␟1␟0␟1` — its field is not called `password`.
const META_GUARD_INPUTS: [&str; 4] = ["", "x", r#"{"password":"p"}"#, r#"{"password":"enc:v1:AAAA"}"#];

/// The oracle's `meFlag`.
fn meta_flag(on: bool) -> String {
    if on { "1".to_string() } else { "0".to_string() }
}

/// `tsfmt`'s input: the instant in microseconds and the zone offset Go rendered it in.
///
/// Every fixture instant carries an explicit zone, which is what makes the cell portable across machines —
/// and the offset has to come off the text rather than out of `TZ`, because Go's `Format` prints the time in
/// *its own* zone: `2026-07-01T00:00:00+08:00` renders `2026-07-01 00:00:00`, not `2026-06-30 16:00:00`.
fn meta_instant(text: &str) -> (i64, i64) {
    let us = eyves_core::clock::parse_legacy_ts(text)
        .unwrap_or_else(|e| panic!("meta_entries.csv: {text:?} is not an instant Go can parse: {e}"));
    let b = text.as_bytes();
    if b.last() == Some(&b'Z') {
        return (us, 0);
    }
    // `±HH:MM` is the last six bytes of every RFC3339 instant the oracle emits.
    assert!(b.len() >= 6, "meta_entries.csv: {text:?} has no zone");
    let sign = match b[b.len() - 6] {
        b'+' => 1,
        b'-' => -1,
        other => panic!("meta_entries.csv: {text:?} has no ±HH:MM offset (found {:?})", other as char),
    };
    let hh: i64 = std::str::from_utf8(&b[b.len() - 5..b.len() - 3]).unwrap().parse().unwrap();
    let mm: i64 = std::str::from_utf8(&b[b.len() - 2..]).unwrap().parse().unwrap();
    (us, sign * (hh * 3600 + mm * 60))
}

/// The oracle's `build` verdict for one entry: `det:<text>` where two builds agree, `rand:<7-byte
/// prefix>:<len>` where the seal drew a fresh nonce, `same:<len>` for the clock key, `err:<sentence>` where
/// the build refused.
fn meta_build_cell(entry: &store_meta::MetaEntry) -> String {
    let first = match entry.build() {
        Ok(v) => v,
        Err(e) => return format!("err:{e}"),
    };
    if entry.key() == META_TS_KEY {
        // Upstream's precondition #1 (store_meta.go:26) is that `build` is a pure function of `src`. This is
        // the one key where that cannot be assumed from the code shape, so it is compared rather than trusted.
        return match entry.source() {
            store_meta::MetaSource::Text(s) if s == first => format!("same:{}", first.len()),
            _ => "differs".to_string(),
        };
    }
    match entry.build() {
        Err(e) => format!("err:{e}"),
        Ok(again) if again != first => {
            // Go truncates with `v[:7]`, i.e. by **bytes**; doing the same here keeps a multibyte field name
            // from producing a prefix Go never wrote.
            let cut = first.len().min(7);
            let prefix = String::from_utf8_lossy(&first.as_bytes()[..cut]);
            format!("rand:{prefix}:{}", first.len())
        }
        Ok(_) => format!("det:{first}"),
    }
}

/// Every `app_meta` key Go's `metaEntries` produces, its source type, its fingerprint, its guard, that guard
/// asked about its own plaintext document, and its stored text — 631 cells of real Go against the port's
/// [`meta_entries::meta_entries`].
///
/// This is a transcription check and the cells are the whole point. `src` is what distinguishes a getter that
/// reads the neighbouring field from one that reads the right field of the *right shape* (`tenants` and
/// `resource_packages` share a fingerprint in this very config); `guard` separates the three stored-form
/// families and singles out `smtp_settings`; `saneplain` is the only cell that sees the `secret_fields` list,
/// so a port that passed an empty one fails here instead of storing a plaintext SMTP password; and `build`
/// says the port writes `1` for a bool and an `enc:v1:` blob for a credential rather than the plaintext its
/// own fingerprint was taken over.
#[test]
fn meta_entries_rows_match_go() {
    let rows = records("meta_entries.csv");
    let cfg = std::sync::Arc::new(cfg_fixture::full_eyvescloud_config());
    // Any 32-byte key works: every randomised cell here is a *verdict* about a blob, and a blob's length
    // follows from the plaintext plus the fixed nonce/tag sizes, never from the key bytes.
    let provider = {
        let key = vec![0x5Au8; 32];
        move || Ok(node_token::NodeTokenKeys { primary: key.clone(), previous: Vec::new() })
    };
    let now = "2026-12-24 00:00:00";
    let entries = meta_entries::meta_entries(&cfg, now, provider);

    // The invariant the corpus cannot express by itself: a guard with no plaintext document to be asked about
    // is a migration that never runs, and a plaintext document with no guard is work nobody requested.
    let guarded = entries.iter().filter(|e| e.stored_sane().is_some()).count();
    assert_eq!(
        guarded,
        entries.iter().filter(|e| e.plain_source_json().is_some()).count(),
        "an entry has a storedSane guard without a plaintext source, or the reverse"
    );
    // 6 `secretKey` + 7 `jsonSecretKey` + 5 `normalizedTextKey`. A count rather than a name list, because the
    // *families* are the contract: `guard` and `saneplain` pin which key sits in which.
    assert_eq!(guarded, 18, "18 of the 124 keys carry a stored-form guard");
    assert_eq!(entries.len(), 124, "the table moved; the corpus has one row set per key");

    let mut failures = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        let a = cell(row, 1);
        let input = format!("op={} a={}", row[0], row[1]);
        let got = match row[0].as_str() {
            // `metaRow` hands the finished cell to `storeEsc` as **one string**, so a column that is a list
            // inside a cell — `joinUnit` is a raw 0x1F join — gets its separators escaped too. `esc_list`
            // would escape element by element and leave real 0x1F bytes between them, which is the
            // `eachEsc` convention this corpus does not use.
            "keys" => esc(&entries.iter().map(|e| e.key()).collect::<Vec<_>>().join("\u{1f}")),
            "tsfmt" => {
                let (us, offset) = meta_instant(&a);
                esc(&eyves_core::clock::format_second_text_us(us, offset))
            }
            "src" | "fp" | "guard" | "saneplain" | "build" => {
                let e = entries.iter().find(|e| e.key() == a).unwrap_or_else(|| panic!("row {i}: no such key {a:?}"));
                match row[0].as_str() {
                    "src" => esc(e.source().go_type()),
                    // `ts`: the oracle records a marker rather than a hash it could not reproduce, so the
                    // port must not answer with one here either. `same:19` is what pins the key instead.
                    "fp" if a == META_TS_KEY => "ts".to_string(),
                    "fp" => esc(&e.fingerprint().unwrap_or_default()),
                    "guard" => match e.stored_sane() {
                        None => "-".to_string(),
                        Some(sane) => esc(&META_GUARD_INPUTS.iter().map(|r| meta_flag(sane(r))).collect::<Vec<_>>().join("\u{1f}")),
                    },
                    "saneplain" => match (e.stored_sane(), e.plain_source_json()) {
                        (None, _) => "-".to_string(),
                        // A guarded entry with no plaintext is the invariant failure above; naming it in the
                        // cell keeps a regression pointing at the row that broke.
                        (Some(_), None) => "noplain".to_string(),
                        (Some(_), Some(Err(_))) => "marshalerr".to_string(),
                        // `goenc` writes complete runes and ASCII escapes, so the lossy conversion below is a
                        // no-op rather than a fuzz — unlike Go's `string(bytes)`, which is lossless by design.
                        (Some(sane), Some(Ok(bytes))) => meta_flag(sane(&String::from_utf8_lossy(&bytes))),
                    },
                    _ => esc(&meta_build_cell(e)),
                }
            }
            other => panic!("row {i}: unknown op {other:?}"),
        };
        want(&mut failures, i, "out", got, row[2].clone(), &input);
        *seen.entry(row[0].clone()).or_default() += 1;
    }
    report("meta_entries.csv", &failures);
    assert_eq!(
        seen,
        BTreeMap::from([
            ("keys".to_string(), 1),
            ("tsfmt".to_string(), 10),
            ("src".to_string(), 124),
            ("fp".to_string(), 124),
            ("guard".to_string(), 124),
            ("saneplain".to_string(), 124),
            ("build".to_string(), 124),
        ]),
        "meta_entries.csv op distribution changed shape"
    );
    assert_eq!(rows.len(), 631, "the recorded corpus moved; regenerate rather than adjust this count");
}

// ---------------------------------------------------------------------------
// RS-05b-3-sd: store_meta.go:339-396 (the incremental save)
// ---------------------------------------------------------------------------

/// `metaEncItem`: a decimal **byte** length, a colon, and the item — with no terminator and no separator.
fn md_enc_item(out: &mut Vec<u8>, s: &[u8]) {
    out.extend_from_slice(s.len().to_string().as_bytes());
    out.push(b':');
    out.extend_from_slice(s);
}

/// `metaEncList`: `<count>:` then one [`md_enc_item`] per element.
fn md_enc_list(items: &[&[u8]]) -> Vec<u8> {
    let mut out = items.len().to_string().into_bytes();
    out.push(b':');
    for item in items {
        md_enc_item(&mut out, item);
    }
    out
}

/// `metaEncMap`, whose keys Go sorts with `sort.Strings` because a Go map has no order. A `BTreeMap<String>`
/// is already in that order — Rust compares `String` by bytes and Go compares UTF-8 strings by bytes, so
/// "sorted by bytes" is the same relation on both sides.
fn md_enc_map(map: &BTreeMap<String, String>) -> Vec<u8> {
    md_enc_list(&map.iter().flat_map(|(k, v)| [k.as_bytes(), v.as_bytes()]).collect::<Vec<_>>())
}

/// `metaSplitItem`, returning the item and the unread tail. Panics on the same three corruptions Go panics
/// on: a missing prefix, a non-numeric one, and a length that runs past the cell.
fn md_split_item(s: &[u8]) -> (&[u8], &[u8]) {
    let lossy = || String::from_utf8_lossy(s).into_owned();
    let i = match s.iter().position(|&b| b == b':') {
        None | Some(0) => panic!("meta_diff.csv: item length prefix is missing or empty: {:?}", lossy()),
        Some(i) => i,
    };
    let n = std::str::from_utf8(&s[..i])
        .ok()
        .and_then(|t| t.parse::<usize>().ok())
        .unwrap_or_else(|| panic!("meta_diff.csv: item length prefix is not a number: {:?}", lossy()));
    if s.len() - i - 1 < n {
        panic!("meta_diff.csv: truncated item: {:?}", lossy());
    }
    (&s[i + 1..i + 1 + n], &s[i + 1 + n..])
}

/// `metaSplitList`: the count is a bare decimal up to the first colon, *not* a length-prefixed item.
fn md_split_list(s: &[u8]) -> Vec<&[u8]> {
    let lossy = || String::from_utf8_lossy(s).into_owned();
    let i = match s.iter().position(|&b| b == b':') {
        None | Some(0) => panic!("meta_diff.csv: list count is missing or empty: {:?}", lossy()),
        Some(i) => i,
    };
    let n = std::str::from_utf8(&s[..i])
        .ok()
        .and_then(|t| t.parse::<usize>().ok())
        .unwrap_or_else(|| panic!("meta_diff.csv: list count is not a number: {:?}", lossy()));
    let mut rest = &s[i + 1..];
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let (item, tail) = md_split_item(rest);
        out.push(item);
        rest = tail;
    }
    if !rest.is_empty() {
        panic!(
            "meta_diff.csv: {} trailing bytes after {} items: {:?}",
            rest.len(),
            n,
            String::from_utf8_lossy(rest)
        );
    }
    out
}

/// `metaDecMap`: a flat list read as key, value, key, value…
fn md_dec_map(s: &[u8]) -> BTreeMap<String, String> {
    let items = md_split_list(s);
    if items.len() % 2 != 0 {
        panic!("meta_diff.csv: map list has {} items, want an even count", items.len());
    }
    (0..items.len() / 2)
        .map(|k| {
            (
                utf8(items[2 * k].to_vec(), "map key"),
                utf8(items[2 * k + 1].to_vec(), "map value"),
            )
        })
        .collect()
}

/// One recorded statement, as `metaLogCells` wrote it: `u<len>:<key><len>:<value length>` or `d<len>:<key>`.
#[derive(Debug)]
enum MdStmt {
    Upsert { key: String, value_len: usize },
    Delete { key: String },
}

impl MdStmt {
    fn key(&self) -> &str {
        match self {
            MdStmt::Upsert { key, .. } | MdStmt::Delete { key } => key,
        }
    }

    /// The recorded value length. A delete has none, and a delete reaching this is already the failure —
    /// said plainly rather than compared against a zero the fixture never wrote.
    fn value_len(&self) -> usize {
        match self {
            MdStmt::Upsert { value_len, .. } => *value_len,
            MdStmt::Delete { key } => panic!("meta_diff.csv: {key:?} was deleted, so it has no stored value"),
        }
    }
}

/// `metaLogCells`' inverse. The count cell is kept rather than dropped so the row can be checked against the
/// statements actually listed — Go writes `n=` from `len(ups)+len(dels)`, so a disagreement means the port
/// logged a statement it did not count.
fn md_parse_log(cell: &[u8]) -> (usize, Vec<MdStmt>) {
    let text = |b: &[u8]| utf8(b.to_vec(), "log field");
    let items = md_split_list(cell);
    let count = items
        .first()
        .copied()
        .and_then(|b| std::str::from_utf8(b).ok())
        .and_then(|t| t.strip_prefix("n="))
        .and_then(|t| t.parse::<usize>().ok())
        .unwrap_or_else(|| {
            panic!("meta_diff.csv: log does not open with n=<count>, it opens with {:?}", items.first().copied().map(text))
        });
    let stmts = items[1..]
        .iter()
        .map(|item| {
            let tag = match item.first() {
                Some(b'u') | Some(b'd') => item[0],
                other => panic!("meta_diff.csv: statement item is not a u/d record: {:?} in {:?}", other, text(item)),
            };
            let (key, rest) = md_split_item(&item[1..]);
            let key = text(key);
            if tag != b'u' {
                assert!(rest.is_empty(), "meta_diff.csv: trailing bytes after delete {key:?}");
                return MdStmt::Delete { key };
            }
            let (raw, rest) = md_split_item(rest);
            // The value is recorded by length only — for the sealed keys its bytes are a fresh AES-GCM
            // nonce, which is `meta_entries.csv`'s business. Parsing the number is what proves the cell is
            // well-formed rather than a key that lost its second item.
            let value_len = std::str::from_utf8(raw)
                .ok()
                .and_then(|t| t.parse::<usize>().ok())
                .unwrap_or_else(|| panic!("meta_diff.csv: upsert {key:?} has a non-numeric value length {:?}", text(raw)));
            assert!(rest.is_empty(), "meta_diff.csv: trailing bytes after upsert {key:?}");
            MdStmt::Upsert { key, value_len }
        })
        .collect();
    (count, stmts)
}

/// `metaDiffCells`' driver half: run the port's `diffMeta` with a recording, possibly refusing, executor.
///
/// `fail_at` is the 0-based statement index the recorder turns down, `None` for a save nobody interrupts —
/// Go passes `-1` there. The refusal is recorded *before* it is answered, exactly as `metaExec` appends to
/// `metaLog` and then compares `len(metaLog)-1` against the index, so a failed statement appears in the log.
fn md_run_diff(
    entries: &[store_meta::MetaEntry],
    persisted: &BTreeMap<String, String>,
    fail_at: Option<usize>,
) -> (String, Vec<store_diff::MetaStmt>, BTreeMap<String, String>) {
    let mut log = Vec::new();
    let mut next = BTreeMap::new();
    let mut n = 0usize;
    let outcome = store_diff::diff_meta(entries, persisted, &mut next, &mut |stmt| {
        let at = n;
        n += 1;
        log.push(stmt.clone());
        if fail_at == Some(at) {
            return Err(format!("recorder refuses statement {}", at + 1));
        }
        Ok(())
    });
    (
        match outcome {
            Ok(()) => "ok".to_string(),
            Err(e) => format!("err:{e}"),
        },
        log,
        next,
    )
}

/// `metaLogCells`: the recorded statements as one cell.
///
/// The two phases are kept apart on purpose. Upserts stay in issue order because Go's first loop ranges over
/// `entries`, so that order is an upstream fact; deletes are sorted because Go's second loop ranges over a
/// map, so theirs is not — the corpus sorted for the same reason and the port must not read it as a
/// requirement. Grouping still pins the one ordering that *is* real: every upsert precedes every delete.
fn md_log_cell(log: &[store_diff::MetaStmt]) -> Vec<u8> {
    let mut ups: Vec<Vec<u8>> = Vec::new();
    let mut dels: Vec<&str> = Vec::new();
    for stmt in log {
        let mut item = Vec::new();
        match stmt {
            store_diff::MetaStmt::Upsert { key, value } => {
                item.push(b'u');
                md_enc_item(&mut item, key.as_bytes());
                md_enc_item(&mut item, value.len().to_string().as_bytes());
                ups.push(item);
            }
            store_diff::MetaStmt::Delete { key } => dels.push(key),
        }
    }
    dels.sort();
    let mut items: Vec<Vec<u8>> = vec![format!("n={}", log.len()).into_bytes()];
    items.extend(ups);
    for key in dels {
        let mut item = vec![b'd'];
        md_enc_item(&mut item, key.as_bytes());
        items.push(item);
    }
    md_enc_list(&items.iter().map(Vec::as_slice).collect::<Vec<_>>())
}

/// RS-05b-3-sd: what a save actually sends, 19 rows of real Go's own statements against
/// [`store_diff::seed_meta_fingerprints`] and [`store_diff::diff_meta`].
///
/// The cells are the point, but the shape checks underneath them are what make the row set worth its weight:
/// a port that hashes the wrong thing produces a *longer* log rather than a wrong byte anywhere, and a port
/// that forgets the force-rewrite sentinel produces a shorter one. So each `diff` row is also read back and
/// asked: does the count cell match the statements listed, does any upsert follow a delete, does `next`
/// carry a fingerprint per entry, and — on the abort path — is the refused statement's key still recorded,
/// which is the difference between a row that gets rewritten on the next save and one that is lost.
#[test]
fn meta_diff_rows_match_go() {
    let rows = records("meta_diff.csv");
    let cfg = std::sync::Arc::new(cfg_fixture::full_eyvescloud_config());
    // The same throwaway key as `meta_entries_rows_match_go`: nothing here compares blob bytes, only their
    // lengths and the fingerprint decisions made over the plaintext.
    let provider = {
        let key = vec![0x5Au8; 32];
        move || Ok(node_token::NodeTokenKeys { primary: key.clone(), previous: Vec::new() })
    };
    let entries = meta_entries::meta_entries(&cfg, "2026-12-24 00:00:00", provider);
    assert_eq!(entries.len(), 124, "the table moved; every diff row was recorded against 124 entries");

    let mut failures = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut quiet_saves = 0usize;
    for (i, row) in rows.iter().enumerate() {
        let input = format!("op={} a={}", row[0], row[1]);
        let raw = unescape_cell(&row[1]);
        let got: Vec<u8> = match row[0].as_str() {
            // The two raw string literals. Nothing about the port is involved except the constants, which is
            // the point: `storeRun` compares them against Go's own text.
            "sql" => {
                assert!(raw.is_empty(), "row {i}: the sql row takes no input");
                md_enc_list(&[store_diff::META_UPSERT_SQL.as_bytes(), store_diff::META_DELETE_SQL.as_bytes()])
            }
            "seed" => {
                let db = md_dec_map(&raw);
                // Double-entry (RT-28): the decoded map re-encodes to the same bytes, so a codec that dropped
                // or duplicated an item cannot corrupt the input and the output in step.
                want(&mut failures, i, "a", esc(&utf8(md_enc_map(&db), "re-encoded input")), row[1].clone(), &input);
                let mut out = store_diff::seed_meta_fingerprints(&entries, &db);
                if let Some(held) = out.get_mut(META_TS_KEY) {
                    // The oracle panics here rather than recording a state it cannot explain: `updated_at`
                    // has no `storedSane`, so the sentinel can only reach it through a bug.
                    assert_ne!(held.as_str(), store_meta::META_FORCE_REWRITE, "row {i}: {META_TS_KEY} has no storedSane, it can never be force-rewritten");
                    *held = "ts".to_string();
                }
                md_enc_map(&out)
            }
            "diff" | "difterr" => {
                let (persisted, fail_at) = if row[0] == "diff" {
                    let persisted = md_dec_map(&raw);
                    want(&mut failures, i, "a", esc(&utf8(md_enc_map(&persisted), "re-encoded input")), row[1].clone(), &input);
                    (persisted, None)
                } else {
                    // `metaSplitList` on the cell, not `metaDecMap`: this input is a *pair* of map and index.
                    let parts = md_split_list(&raw);
                    assert_eq!(parts.len(), 2, "row {i}: difterr wants <map><index>, got {} items", parts.len());
                    let n = std::str::from_utf8(parts[1])
                        .ok()
                        .and_then(|t| t.parse::<usize>().ok())
                        .unwrap_or_else(|| panic!("row {i}: bad fail index {:?}", String::from_utf8_lossy(parts[1])));
                    (md_dec_map(parts[0]), Some(n))
                };
                let (verdict, log, mut next) = md_run_diff(&entries, &persisted, fail_at);
                let verdict = match &verdict {
                    v if v == "ok" => "ok".to_string(),
                    // The only error this fixture arranges is the recorder's. Anything else — a `build()`
                    // that refuses — is reported in the cell and compared, not swallowed.
                    e => {
                        assert!(e[4..].contains("recorder refuses statement"), "row {i}: diff_meta failed for a reason the recorder did not arrange: {e}");
                        "err".to_string()
                    }
                };
                let log_cell = md_log_cell(&log);
                let (count, stmts) = md_parse_log(&log_cell);
                assert_eq!(count, stmts.len(), "row {i}: the log counts {count} statements but lists {}", stmts.len());
                let first_delete = stmts.iter().position(|s| matches!(s, MdStmt::Delete { .. }));
                if let Some(at) = first_delete {
                    assert!(
                        stmts[at..].iter().all(|s| matches!(s, MdStmt::Delete { .. })),
                        "row {i}: an upsert followed a delete, so the two loops are interleaved"
                    );
                }
                if verdict == "ok" {
                    assert_eq!(next.len(), entries.len(), "row {i}: a completed save must record a fingerprint per entry");
                    assert!(next.contains_key(META_TS_KEY), "row {i}: the clock key must be part of the next fingerprint table");
                    if count == 1 {
                        quiet_saves += 1;
                        // This card's reason to exist, stated as a fact about the port rather than as a cell:
                        // the only single-statement save here changes nothing, and the one thing it changes is
                        // the clock — a 19-character `2006-01-02 15:04:05`, the layout `meta_entries.csv` pins.
                        assert_eq!(stmts[0].key(), META_TS_KEY, "row {i}: the only single-statement save in the corpus must be the quiet one");
                        assert_eq!(stmts[0].value_len(), 19, "row {i}: the timestamp this save wrote is not a second-resolution one");
                    }
                } else {
                    // Go writes `next.meta[e.key] = fp` before `build` runs, so the key whose statement was
                    // refused is already carried. A port that recorded only what it wrote leaves the row
                    // looking up to date while the database still holds the old text.
                    match stmts.last() {
                        Some(last) => assert!(next.contains_key(last.key()), "row {i}: the refused statement's key is missing from next"),
                        None => panic!("row {i}: an error verdict with no recorded statement"),
                    }
                }
                // The sentinel is what `seed` writes for a row to rewrite; `diff` never carries one forward.
                assert!(
                    !next.values().any(|v| v == store_meta::META_FORCE_REWRITE),
                    "row {i}: next holds a force-rewrite marker, so a fingerprint was copied from persisted"
                );
                if let Some(held) = next.get_mut(META_TS_KEY) {
                    *held = "ts".to_string();
                }
                let next_cell = md_enc_map(&next);
                md_enc_list(&[verdict.as_bytes(), log_cell.as_slice(), next_cell.as_slice()])
            }
            other => panic!("row {i}: unknown op {other:?}"),
        };
        want(&mut failures, i, "out", esc(&utf8(got, "port answer")), row[2].clone(), &input);
        *seen.entry(row[0].clone()).or_default() += 1;
    }
    report("meta_diff.csv", &failures);
    assert_eq!(
        seen,
        BTreeMap::from([
            ("sql".to_string(), 1),
            ("seed".to_string(), 8),
            ("diff".to_string(), 8),
            ("difterr".to_string(), 2),
        ]),
        "meta_diff.csv op distribution changed shape"
    );
    // Exactly one of the eight saved states is quiet. Zero means the port churns every row (the cost this
    // design exists to remove); more than one means a fixture key went stale.
    assert_eq!(quiet_saves, 1, "one of the eight diff rows is a save that changed nothing");
    assert_eq!(rows.len(), 19, "the recorded corpus moved; regenerate rather than adjust this count");
}
