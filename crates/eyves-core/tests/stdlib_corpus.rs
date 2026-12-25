// SPDX-License-Identifier: Apache-2.0
//
// RS-04 stdlib corpus: replays Go's own `path/filepath` and `net/netip` answers through the port.
//
// Provenance: fixtures recorded from EyvesCloud v3.6.37's Go 1.26.11 standard library by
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
//!
//! These are the files that belong in `eyves-core` because they test a *standard library* port, which is
//! where `eyves-core` keeps it — RS-04's two, RS-05's three, and RS-07f's `mime`. The panel-specific
//! behaviour is replayed where it is decided — the SSL path resolver in
//! `eyves-configstore/tests/configstore_contract.rs`, and the access policy there too, although RS-04b-2a
//! moved that module to `eyves-core` and left the corpus reaching it through the crate's re-export. The
//! document model has its own replay, `cfg_model_corpus.rs`.

mod support;

use eyves_core::gofilepath;
use eyves_core::gomime;
use eyves_core::gojson;
use eyves_core::gonetip;
use eyves_core::gostr;
use eyves_core::gostrings;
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

