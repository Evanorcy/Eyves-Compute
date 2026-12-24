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
//! | `strconv.csv` | 248 | `strconv.Atoi`/`ParseInt`/`ParseFloat`/`Itoa`/`FormatFloat` in both `'f'` and `'e'` |
//! | `json_marshal.csv` | 146 | `json.Unmarshal(data,&any)` then `json.Marshal(doc)`, the encoder's raw-byte string arm, and its non-finite refusal |
//! | `gostrings.csv` | 711 | `strings.TrimSpace`/`EqualFold`, `strings.ToUpper(s) == UPPER`, `utf8.DecodeRune` |
//!
//! These are the only RS-04/RS-05 files that belong in `eyves-core`: they test the *standard library*
//! port, which is where `eyves-core` keeps it. The panel-specific behaviour — the access policy and
//! the SSL path resolver — lives in `eyves-configstore` and is replayed there.

use csv::ReaderBuilder;
use eyves_core::gofilepath;
use eyves_core::gojson;
use eyves_core::gonetip;
use eyves_core::gostr;
use eyves_core::gostrings;
use std::path::Path;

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
        out.push(
            (0..headers.len())
                .map(|c| rec.get(c).unwrap_or_else(|| panic!("{name} row {i} column {c}")).to_string())
                .collect(),
        );
    }
    out
}

/// Inverse of the Go harness's `rsEsc`. A cell can hold bytes no `String` can (`\xNN` for every high
/// byte of a non-UTF-8 path), which is why the reader hands back bytes.
fn unescape_cell(cell: &str) -> Vec<u8> {
    let b = cell.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' {
            out.push(b[i]);
            i += 1;
            continue;
        }
        assert!(i + 1 < b.len(), "cell {cell:?} ends with a lone backslash");
        match b[i + 1] {
            b'\\' => {
                out.push(b'\\');
                i += 2;
            }
            b'n' => {
                out.push(b'\n');
                i += 2;
            }
            b'r' => {
                out.push(b'\r');
                i += 2;
            }
            b't' => {
                out.push(b'\t');
                i += 2;
            }
            b'x' => {
                assert!(i + 4 <= b.len(), "cell {cell:?} has a truncated \\x escape");
                let text = std::str::from_utf8(&b[i + 2..i + 4])
                    .unwrap_or_else(|e| panic!("cell {cell:?} \\x escape: {e}"));
                out.push(
                    u8::from_str_radix(text, 16)
                        .unwrap_or_else(|e| panic!("cell {cell:?} \\x{text}: {e}")),
                );
                i += 4;
            }
            other => panic!("cell {cell:?}: unknown escape \\{}", other as char),
        }
    }
    out
}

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
    assert_eq!(rows.len(), 248, "the recorded corpus moved; regenerate rather than adjust this count");
}

/// `gostrings.csv`: the three `strings`/`unicode` calls `internal/config` writes its meta keys with.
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
    assert_eq!(rows.len(), 711, "the recorded corpus moved; regenerate rather than adjust this count");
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
                object.insert(b"x".to_vec(), gojson::Value::Number(number));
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
