// SPDX-License-Identifier: Apache-2.0
//
// Shared reader for the corpora in this crate's `tests/*.csv`.
//
// Provenance: the fixtures themselves were recorded from EyvesCloud v3.6.37+db49fdb's Go 1.26.11 standard library
// and `backend/internal/config` by `refbackend/internal/rs04oracle` and
// `refbackend/internal/config/rustoracle_model_test.go`. See NOTICE.

//! Every corpus in this crate is a CSV whose cells were written by the Go harness's `rsEsc` / `storeEsc`, so
//! every corpus is read by these two functions. They used to live inside `stdlib_corpus.rs`; the RS-04b-2
//! document corpus is the second reader, and a fixture convention with two decoders is a fixture convention
//! that can be decoded two ways (RD-20).
//!
//! A test binary pulls this in with `mod support;` and a module tree with `mod cfg_fixture;`. Nothing here
//! is compiled unless some `tests/*.rs` declares it, which is why the fixture builders are a sibling
//! directory rather than `src/`: they exist to reproduce a Go value, not to be a public API.

use csv::ReaderBuilder;
use std::path::Path;

/// One corpus file as records of raw cells, still in the harness's escaped form.
pub fn records(name: &str) -> Vec<Vec<String>> {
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
pub fn unescape_cell(cell: &str) -> Vec<u8> {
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
