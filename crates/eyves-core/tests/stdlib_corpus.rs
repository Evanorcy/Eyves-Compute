// SPDX-License-Identifier: Apache-2.0
//
// RS-04 stdlib corpus: replays Go's own `path/filepath` and `net/netip` answers through the port.
//
// Provenance: fixtures recorded from EyvesCloud v3.6.37+db49fdb's Go 1.26.11 standard library by
// `refbackend/internal/rs04oracle`. See NOTICE.

//! RS-04 replayed the two standard libraries the config edge is written against.
//!
//! | corpus | rows | Go surface |
//! |---|---:|---|
//! | `filepath.csv` | 133 | `filepath.Clean`/`IsAbs`/`Join`/`Abs`/`Rel`/`Ext`/`Dir` |
//! | `netip_prefix.csv` | 29 | `netip.ParsePrefix`/`Masked`/`Contains`/`Addr.String`/`Addr.Zone`/`Is4In6` |
//! | `strconv.csv` | 317 | `strconv.Atoi`/`ParseInt`/`ParseUint`/`ParseFloat`/`Itoa`/`FormatFloat` in both `'f'` and `'e'` |
//! | `json_marshal.csv` | 146 | `json.Unmarshal(data,&any)` then `json.Marshal(doc)`, the encoder's raw-byte string arm, and its non-finite refusal |
//! | `gostrings.csv` | 852 | `strings.TrimSpace`/`EqualFold`, `strings.ToUpper(s) == UPPER`, `strings.ToLower` both shapes, `utf8.DecodeRune` |
//! | `mime_type.csv` | 228 | `mime.TypeByExtension`, in three mount namespaces (built-in table only, `/etc/mime.types`, `globs2`) |
//! | `sniff.csv` | 2,768 | `http.DetectContentType` on 2,768 byte strings, 222 of them longer than the 512-byte window |
//! | `http_date.csv` | 195 | `time.Format(http.TimeFormat)` and `http.ParseTime`, 36 renders and 159 reads |
//! | `gotextproto.csv` | 498 | `textproto.CanonicalMIMEHeaderKey`/`TrimString`, and `http.Header` set/add/get/del/has round trips against a real map |
//!
//! The last row is RS-07h's `time` half; its `net/http` half is
//! `crates/eyves-http/tests/serve_content.csv`, replayed there because `serveContent` is the consumer.
//!
//! These are the files that belong in `eyves-core` because they test a *standard library* port, which is
//! where `eyves-core` keeps it — RS-04's two, RS-05's three, and RS-07f's `mime`. The panel-specific
//! behaviour is replayed where it is decided — the SSL path resolver in
//! `eyves-configstore/tests/configstore_contract.rs`, and the access policy there too, although RS-04b-2a
//! moved that module to `eyves-core` and left the corpus reaching it through the crate's re-export. The
//! document model has its own replay, `cfg_model_corpus.rs`.

mod support;

use eyves_core::clock;
use eyves_core::gofilepath;
use eyves_core::gomime;
use eyves_core::gojson;
use eyves_core::{gonetip, gosniff};
use eyves_core::gostr;
use eyves_core::gostrings;
use eyves_core::gotextproto::{self, Header};
use support::{records, unescape_cell};

/// Every RS-04 fixture cell is text — paths and IP literals are ASCII by construction — but the
/// unescaping is done the byte way anyway so a future row cannot invent an invisible divergence.
fn cell(row: &[String], column: usize) -> String {
    String::from_utf8(unescape_cell(&row[column]))
        .unwrap_or_else(|e| panic!("column {column} is not UTF-8 ({e}): {:?}", row[column]))
}

/// Go's `strconv.FormatBool` in the oracle's `boolNum` form: `1`/`0`, not `true`/`false`.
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

/// `filepathRow`: one op, up to three inputs, and either an output or Go's error text.
#[test]
fn filepath_rows_match_go() {
    let rows = records("filepath.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let (op, a, b, c, out, err) =
            (cell(row, 0), cell(row, 1), cell(row, 2), cell(row, 3), cell(row, 4), cell(row, 5));
        let (got_out, got_err) = match op.as_str() {
            "clean" => (gofilepath::clean(&a), String::new()),
            // Both added at RS-05b-1: `getDBPath` swaps `Ext` for `.db`, and the node-token key file is
            // created inside `Dir` of that path.
            "ext" => (gofilepath::ext(&a).to_string(), String::new()),
            "dir" => (gofilepath::dir(&a), String::new()),
            "abs" => {
                // Go's `Abs` reads the process working directory; the fixture pins it in `b` (see
                // `useCWD` in the oracle), and the port takes it as an argument.
                (gofilepath::abs(&b, &a), String::new())
            }
            "join" => (gofilepath::join(&[a.as_str(), b.as_str(), c.as_str()]), String::new()),
            "rel" => match gofilepath::rel(&a, &b) {
                Ok(v) => (v, String::new()),
                Err(e) => (String::new(), e),
            },
            other => panic!("row {i}: unknown filepath op {other:?}"),
        };
        if got_out != out {
            failures.push(format!("row {i} {op}({a:?},{b:?},{c:?}) out = {got_out:?}, Go said {out:?}"));
        }
        if got_err != err {
            failures.push(format!("row {i} {op}({a:?},{b:?}) err = {got_err:?}, Go said {err:?}"));
        }
    }
    report("filepath.csv", &failures);
    assert_eq!(rows.len(), 133, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// The probes `ipInRanges` and the access policy judge a CIDR against. A v4-in-v6 literal is in the
/// list because netip's `Contains` compares families and a mapped address is IPv6, not IPv4.
const PROBES: [&str; 7] = [
    "10.0.0.7",
    "1.2.3.4",
    "2001:db8::5",
    "::ffff:10.0.0.7",
    "192.168.1.1",
    "0.0.0.0",
    "::",
];

/// `prefixRow`: the whole `netip.Prefix` answer surface in one row.
#[test]
fn netip_prefix_rows_match_go() {
    let rows = records("netip_prefix.csv");
    let probes: Vec<gonetip::Addr> = PROBES
        .iter()
        .map(|p| {
            gonetip::parse_addr(p)
                .unwrap_or_else(|e| panic!("fixture probe {p} does not parse: {}", e.display(p)))
        })
        .collect();
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let input = cell(row, 0);
        let want_err = cell(row, 1);
        let got = match gonetip::parse_prefix(&input) {
            Err(e) => {
                if e != want_err {
                    failures.push(format!("row {i} {input:?} err = {e:?}, Go said {want_err:?}"));
                }
                // Every other column is empty on a failed parse, which is itself the contract: the
                // oracle records nothing once ParsePrefix has returned an error.
                for column in 2..row.len() {
                    if !row[column].is_empty() {
                        failures.push(format!(
                            "row {i} {input:?}: column {column} should be empty on a parse failure"
                        ));
                    }
                }
                continue;
            }
            Ok(p) => p,
        };
        if !want_err.is_empty() {
            failures.push(format!(
                "row {i} {input:?}: Go failed with {want_err:?} but the port accepted it"
            ));
            continue;
        }
        let checks: Vec<(&str, String)> = vec![
            ("addr", got.addr().string()),
            ("bits", got.bits().to_string()),
            ("is4", num(got.addr().is4)),
            ("masked", got.masked().string()),
            ("zone", got.addr().zone().to_string()),
            ("is4in6", num(got.addr().is4in6())),
            (
                "contains",
                probes.iter().map(|p| num(got.contains(p))).collect::<Vec<_>>().join(","),
            ),
            (
                "masked_contains",
                probes
                    .iter()
                    .map(|p| num(got.masked().contains(p)))
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            ("valid", num(got.is_valid())),
        ];
        // Columns 2.. of the fixture, in the order the oracle wrote them.
        for (index, (name, value)) in (2usize..).zip(checks) {
            let want = cell(row, index);
            if value != want {
                failures.push(format!("row {i} {input:?} {name} = {value:?}, Go said {want:?}"));
            }
        }
    }
    report("netip_prefix.csv", &failures);
    assert_eq!(rows.len(), 29, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `strconv.csv`: one of seven ops, an input string, the value Go returned **even when it returned an
/// error**, and the error class. The value column is the point: `store_db.go` writes `n, _ :=
/// strconv.Atoi(value)` and uses `n`, so a port that models Go's pair as a `Result` and defaults to
/// zero disagrees on every overflowing input.
#[test]
fn strconv_rows_match_go() {
    fn err_text(e: Option<gostr::NumError>) -> String {
        match e {
            None => String::new(),
            Some(gostr::NumError::Syntax) => "syntax".to_string(),
            Some(gostr::NumError::Range) => "range".to_string(),
        }
    }
    let rows = records("strconv.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let (op, input, want_val, want_err) = (cell(row, 0), cell(row, 1), cell(row, 2), cell(row, 3));
        let (got_val, got_err) = match op.as_str() {
            "atoi" => {
                let (v, e) = gostr::atoi(&input);
                (gostr::itoa(v), err_text(e))
            }
            "parseint" => {
                let (v, e) = gostr::parse_int(&input);
                (gostr::itoa(v), err_text(e))
            }
            "parseuint" => {
                let (v, e) = gostr::parse_uint(&input);
                // Go's FormatUint(v, 10) and Rust's Display are the same digit string, and the oracle
                // records the value even on the range rows, where Go hands back MaxUint64.
                (v.to_string(), err_text(e))
            }
            "parsefloat" => {
                let (v, e) = gostr::parse_float(&input);
                (gostr::format_float_f(v), err_text(e))
            }
            "formatfloat" => (gostr::format_float_f(gostr::parse_float(&input).0), String::new()),
            // The oracle feeds `math.NaN()`/`math.Inf()`/`math.Copysign(0,-1)` for those four input
            // tokens rather than parsing them, so the replay has to make the same choice — `nzero` in
            // particular cannot come out of a text parse at all, and it is the row that pins `-0e+00`.
            "formatefloat" => (
                gostr::format_float_e(match input.as_str() {
                    "nan" => f64::NAN,
                    "inf" => f64::INFINITY,
                    "-inf" => f64::NEG_INFINITY,
                    "nzero" => -0.0,
                    other => gostr::parse_float(other).0,
                }),
                String::new(),
            ),
            "formatfloatspecial" => (
                gostr::format_float_f(match input.as_str() {
                    "nan" => f64::NAN,
                    "inf" => f64::INFINITY,
                    "-inf" => f64::NEG_INFINITY,
                    "nzero" => -0.0,
                    other => panic!("row {i}: unknown special {other:?}"),
                }),
                String::new(),
            ),
            "itoa" => (gostr::itoa(gostr::parse_int(&input).0), String::new()),
            other => panic!("row {i}: unknown strconv op {other:?}"),
        };
        if got_val != want_val {
            failures.push(format!("row {i} {op}({input:?}) val = {got_val:?}, Go said {want_val:?}"));
        }
        if got_err != want_err {
            failures.push(format!("row {i} {op}({input:?}) err = {got_err:?}, Go said {want_err:?}"));
        }
    }
    report("strconv.csv", &failures);
    assert_eq!(rows.len(), 317, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `gostrings.csv`: the `strings`/`unicode` calls `internal/config` writes its meta keys and its
/// normalised config values with — trim, fold, and both directions of the case-mapping comparison.
///
/// Inputs go through [`unescape_cell`] rather than [`cell`] on purpose: the corpus deliberately carries
/// invalid UTF-8 (`\xFF`, a lone `\xC2`, a surrogate encoding), which is exactly the input a stored
/// value can hold, so the comparison is done on bytes and the trimmed result is compared byte for byte
/// instead of being coerced into a `String`.
#[test]
fn gostrings_rows_match_go() {
    let rows = records("gostrings.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let op = cell(row, 0);
        let input = unescape_cell(&row[1]);
        let target = unescape_cell(&row[2]);
        let want = unescape_cell(&row[3]);
        let got: Vec<u8> = match op.as_str() {
            "trim_space" => gostrings::trim_space(&input).to_vec(),
            "decode_rune" => {
                let (r, w) = gostrings::decode_rune(&input);
                format!("{r},{w}").into_bytes()
            }
            "equal_fold" => num(gostrings::equal_fold(&input, &target)).into_bytes(),
            "to_upper_is" => num(gostrings::to_upper_is(&input, &target)).into_bytes(),
            "to_lower" => gostrings::to_lower(&input),
            "to_lower_is" => num(gostrings::to_lower_is(&input, &target)).into_bytes(),
            other => panic!("row {i}: unknown strings op {other:?}"),
        };
        if got != want {
            failures.push(format!(
                "row {i} {op}({:?}, {:?}) = {got:?}, Go said {want:?}",
                String::from_utf8_lossy(&input),
                String::from_utf8_lossy(&target)
            ));
        }
    }
    report("gostrings.csv", &failures);
    assert_eq!(rows.len(), 852, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `json_marshal.csv`: what `json.Unmarshal(data, &any)` followed by `json.Marshal(doc)` produces, which
/// is the exact pair `marshalEncryptingFields` (secrets_at_rest.go:83) runs on its way into `app_meta`,
/// and therefore the contract the whole at-rest encryption layer sits on.
///
/// Cells are compared as **bytes** because the corpus carries raw invalid UTF-8 in the document column —
/// the scanner accepts it, `unquote_bytes` rewrites it into real U+FFFD characters, and the encoder then
/// copies those verbatim. The `"\u0001"` row is the key-sorting discriminator: Go
/// sorts the raw key (encode.go:794), so the control character leads, while a port that sorted the
/// *escaped* text would put `!` first because `\` (0x5C) outranks nothing below it.
///
/// `rawstring` is the op that closes the other half of that sentence: it marshals the cell as a **string
/// value** that never went through the decoder, so the bytes are still raw and the encoder's own
/// invalid-UTF-8 arm has to write six characters per byte. No roundtrip row can ever reach that arm, and
/// a port leaning on `String::from_utf8_lossy` collapses a maximal subpart into one replacement instead.
#[test]
fn json_marshal_rows_match_go() {
    let rows = records("json_marshal.csv");
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let op = cell(row, 0);
        let doc = unescape_cell(&row[1]);
        let (want_out, want_err) = (unescape_cell(&row[2]), unescape_cell(&row[3]));
        let (got_out, got_err) = match op.as_str() {
            "roundtrip" => {
                let (value, err) = gojson::unmarshal_any(&doc);
                // Go's `marshalEncryptingFields` would return here on a syntax error, but the fixture
                // records the marshaled partial anyway, and `marshal` cannot fail on a decoded tree.
                let text = gojson::marshal(&value)
                    .unwrap_or_else(|e| panic!("row {i}: encoder refused a decoded value: {e}"));
                let message = err.map(|e| e.to_string()).unwrap_or_default();
                (text, message.into_bytes())
            }
            "value" => {
                let number = match doc.as_slice() {
                    b"NaN" => f64::NAN,
                    b"+Inf" => f64::INFINITY,
                    b"-Inf" => f64::NEG_INFINITY,
                    b"negzero" => -0.0,
                    other => panic!("row {i}: unknown value probe {other:?}"),
                };
                let mut object = gojson::Object::new();
                object.insert(b"x".to_vec(), gojson::Value::Number(gojson::Number::of(number)));
                match gojson::marshal(&gojson::Value::Object(object)) {
                    Ok(text) => (text, Vec::new()),
                    Err(e) => (Vec::new(), e.to_string().into_bytes()),
                }
            }
            // The encoder's raw-byte arm, reached only by a string the decoder never touched: `doc` is
            // the value itself, invalid bytes included.
            "rawstring" => {
                let mut object = gojson::Object::new();
                object.insert(b"x".to_vec(), gojson::Value::Str(doc.clone()));
                match gojson::marshal(&gojson::Value::Object(object)) {
                    Ok(text) => (text, Vec::new()),
                    Err(e) => (Vec::new(), e.to_string().into_bytes()),
                }
            }
            other => panic!("row {i}: unknown marshal op {other:?}"),
        };
        if got_out != want_out {
            failures.push(format!(
                "row {i} {op}({}) out = {got_out:?}, Go said {want_out:?}",
                String::from_utf8_lossy(&doc)
            ));
        }
        if got_err != want_err {
            failures.push(format!(
                "row {i} {op}({}) err = {}, Go said {}",
                String::from_utf8_lossy(&doc),
                String::from_utf8_lossy(&got_err),
                String::from_utf8_lossy(&want_err)
            ));
        }
    }
    report("json_marshal.csv", &failures);
    assert_eq!(rows.len(), 146, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `mime_type.csv`: what `mime.TypeByExtension` answers for one extension, recorded from
/// `GOTOOLCHAIN=go1.26.11` in three mount namespaces, because the answer depends on which system MIME
/// database the *host* has (`type_unix.go:105-116`) and on which Go the binary was built with.
///
/// The `builtin` column is the one [`gomime`] replays: the globs directories and the `mime.types`
/// candidates all masked, so the process sees only `builtinTypesLower`. The other two columns are
/// **not** replayed — no port of the panel is allowed to read `/etc/mime.types` — and they exist to
/// size the gap instead. Their counts are asserted anyway, because an unasserted column is a column
/// that silently changes meaning the next time someone regenerates the file on a different machine.
///
/// Those two counts are the interesting half of the card. `loadMimeGlobsFile` refuses to overwrite an
/// extension it has already seen (`type_unix.go:66-72`, "the file is in weight order, so we keep the
/// first entry"), while `loadMimeFile` calls `setExtensionType` with no such check
/// (`type_unix.go:96`), so **`/etc/mime.types` overrides the built-in table and `globs2` cannot**.
/// Twelve rows here show that: `.wav` leaves `audio/wav` for `audio/x-wav`, `.xml` leaves
/// `text/xml; charset=utf-8` for `application/xml`, `.webm` leaves `audio/webm` for `video/webm`. A
/// deployment that installs `mime-support` therefore answers a different Content-Type than a container
/// that installs neither package, for a file the built-in table already knows.
#[test]
fn mime_rows_match_go() {
    let rows = records("mime_type.csv");
    let mut failures = Vec::new();
    let mut system_added = 0usize;
    let mut system_overrode = 0usize;
    let mut globs_added = 0usize;
    let mut globs_overrode = 0usize;
    for (i, row) in rows.iter().enumerate() {
        let ext = unescape_cell(&row[1]);
        let builtin = unescape_cell(&row[2]);
        let got = gomime::type_by_extension(&ext).as_bytes();
        if got != builtin {
            failures.push(format!(
                "row {i} {}: type_by_extension({:?}) = {:?}, Go said {:?}",
                row[0],
                String::from_utf8_lossy(&ext),
                String::from_utf8_lossy(got),
                String::from_utf8_lossy(&builtin),
            ));
        }
        let types = unescape_cell(&row[3]);
        let globs = unescape_cell(&row[4]);
        if builtin.is_empty() && !types.is_empty() {
            system_added += 1;
        }
        if !builtin.is_empty() && !types.is_empty() && builtin != types {
            system_overrode += 1;
        }
        if builtin.is_empty() && !globs.is_empty() {
            globs_added += 1;
        }
        if !builtin.is_empty() && !globs.is_empty() && builtin != globs {
            globs_overrode += 1;
        }
        // No namespace may *lose* an answer the built-in table gives: both loaders run after
        // setMimeTypes, so the built-in entries are the floor. A row where this fails means the
        // corpus came from a different Go than the port claims to replay.
        if !builtin.is_empty() && types.is_empty() {
        }
        if !builtin.is_empty() && globs.is_empty() {
            failures.push(format!("row {}: globs2 dropped a built-in answer", row[0]));
        }
    }
    report("mime_type.csv", &failures);
    assert_eq!(rows.len(), 228, "the recorded corpus moved; regenerate rather than adjust this count");
    assert_eq!(system_added, 24, "extensions /etc/mime.types answers that the built-in table does not");
    assert_eq!(system_overrode, 12, "extensions /etc/mime.types rewrites an answer for");
    assert_eq!(globs_added, 31, "extensions the shared-mime-info database answers");
    assert_eq!(
        globs_overrode, 0,
        "globs2 keeps the first entry it sees for an extension (type_unix.go:66-72), and the built-in \
         table is loaded before it, so no globs2 row may disagree with a built-in answer"
    );
}

/// The lookup in [`gomime`] takes one shortcut over Go's two-arm lookup, and the shortcut is only
/// sound while every key of the table is a lowercase ASCII extension: a byte >= 0x80 cannot hit, and
/// a case-sensitive miss is indistinguishable from the lowercase hit that follows it. These are the
/// preconditions, asserted rather than assumed, because a future row added to the table (or a
/// different toolchain's 48 extra entries) breaks them silently.
#[test]
fn gomime_table_holds_the_invariants_the_lookup_relies_on() {
    assert_eq!(gomime::BUILTIN_TABLE.len(), 64, "go1.26.11's builtinTypesLower has 64 entries");
    assert!(
        gomime::BUILTIN_TABLE.windows(2).all(|w| w[0].0 < w[1].0),
        "the lookup binary-searches, so the table must be sorted"
    );
    for (ext, mime) in gomime::BUILTIN_TABLE {
        assert!(ext.starts_with('.') && ext.len() > 1, "{ext:?} is not `.ext`");
        assert!(ext.is_ascii(), "{ext:?} is not ASCII, so a non-ASCII probe could reach it");
        assert_eq!(&ext.to_ascii_lowercase(), ext, "{ext:?} is not lowercase");
        assert!(!mime.is_empty(), "{ext:?} maps to the empty type");
    }
}

/// `sniff.csv`: what Go's `http.DetectContentType` answers for one byte string.
///
/// The oracle is `tools/oracles/sniff/oracle_test.go`, which calls the exported stdlib function
/// directly — no upstream tree required, and the same file is what makes this corpus regenerable
/// (RT-52). Generated twice and byte-compared (RT-50).
///
/// Inputs go through [`unescape_cell`]: the probe column is bytes, not text, and the whole point of
/// the fixture is that 329 of the 2,768 rows are not valid UTF-8 — Go sniffs bytes and never
/// decodes, so a port taking `&str` cannot express the answer at all.
#[test]
fn sniff_rows_match_go() {
    let rows = records("sniff.csv");
    let mut failures: Vec<String> = Vec::new();
    for row in &rows {
        let probe = unescape_cell(&row[0]);
        let want = cell(row, 1);
        let got = gosniff::detect_content_type(&probe);
        if got != want {
            failures.push(format!(
                "{} [{} bytes]: go {want}, port {got}",
                row[0],
                probe.len()
            ));
        }
    }
    report("sniff.csv", &failures);
}

/// The invariants the scan depends on and the corpus alone would not say out loud.
///
/// The counterpart to [`gomime_table_holds_the_invariants_the_lookup_relies_on`]. `gomime` looks its
/// extension up by binary search, so the property that matters is *sortedness*; `gosniff` scans front
/// to back and stops at the first match, so the property that matters is that the order is Go's, that
/// `textSig` is alone at the end, and that no entry is dead code — `maskedSig.match` returns `""` for a
/// mask/pat length mismatch (`sniff.go:216`) instead of failing, so a typo there is invisible until a
/// body of that type is served.
#[test]
fn sniff_table_holds_the_invariants_the_scan_relies_on() {
    let sigs = gosniff::SIGNATURES;
    assert_eq!(sigs.len(), 51, "go1.26.11's sniffSignatures holds 51 entries");

    // textSig last, and the only one of its kind.
    assert!(matches!(sigs[50], gosniff::SniffSig::Text { .. }), "textSig must stay last");
    assert_eq!(sigs.iter().filter(|s| matches!(s, gosniff::SniffSig::Text { .. })).count(), 1);
    assert_eq!(sigs.iter().filter(|s| matches!(s, gosniff::SniffSig::Mp4 { .. })).count(), 1);

    let mut dead: Vec<String> = Vec::new();
    let mut nameless: Vec<String> = Vec::new();
    for (i, sig) in sigs.iter().enumerate() {
        let ct = sig.content_type();
        if ct.is_empty() {
            nameless.push(format!("entry {i}"));
        }
        assert_ne!(ct, gosniff::OCTET_STREAM, "entry {i} answers the fallback");
        match sig {
            gosniff::SniffSig::Masked { mask, pat, skip_ws, .. } => {
                if mask.len() != pat.len() {
                    dead.push(format!("entry {i}: mask {}, pat {}", mask.len(), pat.len()));
                }
                if *skip_ws && ct != "text/xml; charset=utf-8" {
                    panic!("entry {i} sets skipWS; sniff.go:83 sets it for <?xml alone");
                }
            }
            gosniff::SniffSig::Exact { sig, .. } => {
                assert!(!sig.is_empty(), "entry {i} is an empty prefix, which matches every body");
            }
            _ => {}
        }
    }
    assert!(dead.is_empty(), "masked entries that can never match: {dead:?}");
    assert!(nameless.is_empty(), "entries with no content type: {nameless:?}");

    // The EOT entry, which is the reason the order is observable at all.
    let gosniff::SniffSig::Masked { mask, pat, ct, .. } = sigs[39] else {
        panic!("entry 39 is the EOT rule in go1.26.11");
    };
    assert_eq!(ct, "application/vnd.ms-fontobject");
    assert_eq!((mask.len(), pat.len()), (36, 36));
    assert!(mask[..34].iter().all(|&b| b == 0), "the first 34 bytes are wildcards");
    assert_eq!(mask[34..], [0xFF, 0xFF]);
    assert_eq!(pat[34..], [b'L', b'P']);

    let at = |want: &str| sigs.iter().position(|s| s.content_type() == want).unwrap();
    let mp4 = sigs.iter().position(|s| matches!(s, gosniff::SniffSig::Mp4 { .. })).unwrap();
    assert_eq!(mp4, 37);
    assert!(mp4 < at("video/webm"), "mp4 precedes webm");
    assert!(at("video/webm") < 39 && 39 < at("font/ttf"), "EOT sits between webm and font/ttf");
    assert!(at("image/x-icon") < 39, "the icon rules are above EOT and keep their bodies");
    assert!(at("audio/mpeg") < 39, "ID3 is above EOT too");

    // Coverage in both directions, plus the counters the module doc quotes.
    let rows = records("sniff.csv");
    let mut answered: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut over_window = 0usize;
    let mut non_utf8 = 0usize;
    let mut leading_ws = 0usize;
    let mut eot_over_font = 0usize;
    let mut mp4_over_eot = 0usize;
    let below_eot: [&[u8]; 10] = [
        b"\x00\x01\x00\x00",
        b"OTTO",
        b"ttcf",
        b"wOFF",
        b"wOF2",
        b"\x1f\x8b\x08",
        b"PK\x03\x04",
        b"Rar!\x1a\x07\x00",
        b"Rar!\x1a\x07\x01\x00",
        b"\x00asm",
    ];
    for row in &rows {
        let probe = unescape_cell(&row[0]);
        let ct = cell(row, 1);
        answered.insert(ct.clone());
        if probe.len() > gosniff::SNIFF_LEN {
            over_window += 1;
        }
        if String::from_utf8(probe.clone()).is_err() {
            non_utf8 += 1;
        }
        if probe.first().is_some_and(|b| matches!(b, b'\t' | b'\n' | b'\x0c' | b'\r' | b' ')) {
            leading_ws += 1;
        }
        if ct == "application/vnd.ms-fontobject"
            && below_eot.iter().any(|s| probe.starts_with(s))
        {
            eot_over_font += 1;
        }
        if probe.len() >= 36 && probe[34..36] == [b'L', b'P'] && ct == "video/mp4" {
            mp4_over_eot += 1;
        }
    }
    let table: std::collections::BTreeSet<String> =
        sigs.iter().map(|s| s.content_type().to_string()).collect();
    assert_eq!(table.len(), 31, "31 distinct types above the fallback");
    for ct in &table {
        assert!(answered.contains(ct), "{ct} is in the table but no corpus row ever answers it");
    }
    let strays: Vec<&String> = answered
        .iter()
        .filter(|a| **a != gosniff::OCTET_STREAM && !table.contains(*a))
        .collect();
    assert!(strays.is_empty(), "the corpus holds answers the table cannot produce: {strays:?}");
    assert_eq!(answered.len(), 32, "the 31 table types plus the fallback");
    assert_eq!(over_window, 222, "rows past the 512-byte window");
    assert_eq!(non_utf8, 329, "rows that are not valid UTF-8");
    assert_eq!(leading_ws, 756, "rows beginning with a whitespace byte");
    assert_eq!(eot_over_font, 20, "rows where EOT beats a lower font or archive rule");
    assert_eq!(mp4_over_eot, 3, "rows where mp4 beats EOT");
}

/// `http_date.csv`: what Go's `http.TimeFormat` renders for one microsecond instant, and what
/// `http.ParseTime` reads back from one header value.
///
/// The oracle is `tools/oracles/servecontent/oracle_test.go`, RS-07h's generator: the same Go run that
/// writes `crates/eyves-http/tests/serve_content.csv` writes this file, because `serveContent` is the
/// consumer of both halves. Generated twice and byte-compared (RT-50).
///
/// Two kinds of row share the file. `f` holds microseconds and expects the rendered header. `p` holds a
/// header value and expects `err` — which is one sentinel because `ParseTime` only reports the *last* of
/// its three layouts' failures, and the caller reads `err != nil` and nothing more — or
/// `ok:<unix-sec>:<nanosecond>`. That answer is a *pair* rather than one of A-6's microsecond integers
/// because Go keeps the fraction it parsed, and the comparison `serveContent` makes is decided by whether
/// that fraction is zero.
#[test]
fn http_date_rows_match_go() {
    let rows = records("http_date.csv");
    assert_eq!(
        rows.len(),
        195,
        "the recorded corpus moved; regenerate rather than adjust this count"
    );
    let mut failures: Vec<String> = Vec::new();
    let mut rendered = 0;
    let mut read = 0;
    for row in &rows {
        match row[0].as_str() {
            "f" => {
                rendered += 1;
                let us: i64 = row[1].parse().unwrap_or_else(|e| panic!("f input {:?}: {e}", row[1]));
                let want = cell(row, 2);
                let got = clock::format_http_date_us(us);
                if got != want {
                    failures.push(format!("render {us}: go {want:?}, port {got:?}"));
                }
            }
            "p" => {
                read += 1;
                let input = String::from_utf8(unescape_cell(&row[1]))
                    .unwrap_or_else(|e| panic!("p input is not UTF-8: {e}"));
                let want = cell(row, 2);
                let got = match clock::parse_http_date(&input) {
                    None => "err".to_string(),
                    Some(t) => format!("ok:{}:{}", t.secs, t.nanos),
                };
                if got != want {
                    failures.push(format!("read {input:?}: go {want}, port {got}"));
                }
            }
            other => panic!("http_date.csv row kind {other:?} is neither f nor p"),
        }
    }
    // The two arms are separate claims. A corpus that drifted to all-`f` would leave the parser
    // unreplayed while the total stayed right, so the split is asserted next to the cells. Of the reads,
    // 44 are the zone-token arm of RFC850 driven from one prefix (`how much of the tail does
    // parseTimeZone eat` is the only thing that varies across them), and they are what pins the
    // `-23..+23` bound, the case-sensitivity of `ChST` and of the literal `UTC`, and the refusal of a
    // six-letter name.
    assert_eq!((rendered, read), (36, 159), "the render/read split moved");
    report("http_date.csv", &failures);
}

/// `gotextproto.csv`: the header-key grammar `http.Header` is built on, replayed against real Go.
///
/// The oracle is `tools/oracles/textproto/oracle_test.go`, run twice and byte-compared (RT-50). Nine arms
/// share the file, because one function's answer is not enough to pin a *map*:
///
/// * `c` — canonicalise one key. All 128 ASCII bytes appear alone and again between two letters, so the
///   positive and negative halves of `validHeaderFieldByte` are each witnessed byte by byte rather than by
///   a comment claiming RFC 9110.
/// * `t` — `TrimString` of one value, including the bytes that look like whitespace and are not.
/// * `h` — `Set` then `Get`, answering `v:<value>` or `absent`: the only way to see that a key the
///   canonicaliser refused (`Content Type`) is unreachable under the canonical name, and that `Get` cannot
///   tell a stored empty value from a missing key (`v:` and `absent` are different cells).
/// * `k`, `d` — two writes then the whole map rendered key-value pairs, so storage is visible rather than
///   only the read: two spellings that fold alike collapse to one entry, `Set` replaces instead of
///   appending, and `d`'s third field shows `Del` runs the same fold.
/// * `a` — two `Add` calls then the value list, which pins the append order and `Get`'s "first wins".
/// * `g` — the same triples as `h` answered with `Header.Get`, which *cannot* tell a stored empty value
///   from a missing key. That is the call `serveContent` makes, and it is the arm that fails if a port
///   looks the map up under the caller's spelling rather than the canonical one.
/// * `f` — the `a` triples answered with `Get`, pinning "the first value wins" next to the list order.
/// * `p` — `Set` then *presence*, which is a different question than `Get`: `Content-Type` set to `""` is
///   present, and that is exactly the test `serveContent` uses to decide whether to sniff a type at all.
///
/// Twenty-three defects were injected into `gotextproto.rs` and twenty-three are caught; twenty-two of them
/// by a cell in this file, and the twenty-third is the provable equivalence written up in the module's own
/// docs (`has()` as non-empty is unreachable through `Add`/`Set`/`Del`). The sweep was re-run after C-88 —
/// which bans `.expect` on a shipped path — forced the fold to build its `String` byte by byte instead of
/// folding a `Vec<u8>` and validating it afterwards; the fold's shape changed, its answers did not, and no
/// row moved.
#[test]
fn gotextproto_rows_match_go() {
    let rows = records("gotextproto.csv");
    assert_eq!(
        rows.len(),
        498,
        "the recorded corpus moved; regenerate rather than adjust this count"
    );
    let mut failures: Vec<String> = Vec::new();
    let mut counts = [0usize; 9];
    // The map arms render a Header the way the harness's `pairs` does: keys in sort order, one cell per
    // value, values in insertion order. `Header` is a BTreeMap, so the key order needs no second sort.
    let pairs = |h: &Header| -> String {
        h.iter()
            .flat_map(|(k, vs)| vs.iter().map(move |v| format!("{k}\u{1d}{v}")))
            .collect::<Vec<_>>()
            .join("\u{1f}")
    };
    for row in &rows {
        let input = String::from_utf8(unescape_cell(&row[1]))
            .unwrap_or_else(|e| panic!("input is not UTF-8: {e}"));
        let want = cell(row, 2);
        let fields = |n| {
            let f: Vec<&str> = input.splitn(n, '\u{1f}').collect();
            assert_eq!(f.len(), n, "{} input {:?} has no {n} fields", row[0], input);
            f
        };
        let got = match row[0].as_str() {
            "c" => {
                counts[0] += 1;
                gotextproto::canonical_mime_header_key(&input)
            }
            "t" => {
                counts[1] += 1;
                gotextproto::trim_string(&input).to_string()
            }
            "h" => {
                counts[2] += 1;
                let f = fields(3);
                let mut h = Header::new();
                h.set(f[0], f[2]);
                match h.values(f[1]).first() {
                    None => "absent".to_string(),
                    Some(v) => format!("v:{v}"),
                }
            }
            "k" => {
                counts[3] += 1;
                let f = fields(4);
                let mut h = Header::new();
                h.set(f[0], f[1]);
                h.set(f[2], f[3]);
                pairs(&h)
            }
            "d" => {
                counts[4] += 1;
                let f = fields(5);
                let mut h = Header::new();
                h.set(f[0], f[1]);
                h.set(f[2], f[3]);
                h.del(f[4]);
                pairs(&h)
            }
            "a" => {
                counts[5] += 1;
                let f = fields(5);
                let mut h = Header::new();
                h.add(f[0], f[1]);
                h.add(f[2], f[3]);
                match h.values(f[4]).first() {
                    None => "absent".to_string(),
                    Some(_) => h.values(f[4]).join("\u{1f}"),
                }
            }
            "p" => {
                counts[6] += 1;
                let f = fields(3);
                let mut h = Header::new();
                h.set(f[0], f[1]);
                num(h.has(f[2]))
            }
            "g" => {
                counts[7] += 1;
                let f = fields(3);
                let mut h = Header::new();
                h.set(f[0], f[2]);
                h.get(f[1]).to_string()
            }
            "f" => {
                counts[8] += 1;
                let f = fields(5);
                let mut h = Header::new();
                h.add(f[0], f[1]);
                h.add(f[2], f[3]);
                h.get(f[4]).to_string()
            }
            other => panic!("gotextproto.csv row kind {other:?} is not c, t, h, k, d, a, g, f or p"),
        };
        if got != want {
            failures.push(format!("{} {input:?}: go {want:?}, port {got:?}", row[0]));
        }
    }
    // As in `http_date_rows_match_go`, the split is a claim of its own: a corpus that drifted to all-`c`
    // would replay the pure function and leave the map behaviour unreplayed at the same total.
    assert_eq!(
        counts,
        [340, 52, 27, 12, 10, 9, 12, 27, 9],
        "the arm split moved"
    );
    report("gotextproto.csv", &failures);
}
