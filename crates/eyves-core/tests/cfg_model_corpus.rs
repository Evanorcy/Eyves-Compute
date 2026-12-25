// SPDX-License-Identifier: Apache-2.0
//
// RS-04b-2a: replays the `app_meta` document corpus through `eyves_core::cfg_model`.
//
// Provenance: fixtures recorded from EyvesCloud v3.6.37+db49fdb's `encoding/json` at Go 1.26.11 by
// `refbackend/internal/config/rustoracle_model_test.go`. See NOTICE.

//! 76 structs x 5 shapes = 380 rows, each one a whole JSON document that came out of `encoding/json`'s
//! **struct** encoder:
//!
//! ```sh
//! cd /tmp/eyves-impl/refbackend && GOTOOLCHAIN=go1.26.11 GOFLAGS=-mod=mod \
//!   EYVES_RS_TESTS=/tmp/eyves-rs/crates EYVESCLOUD_PG_TEST_DSN='postgres://x@127.0.0.1:1/none' \
//!   go test -count=1 -run 'TestRealConfigModelJSON' ./internal/config/
//! ```
//!
//! This is the only corpus in the workspace whose result column holds a document rather than a word, and the
//! reason is RD-30: `cfg_model` deliberately does not go through serde, because `json.Marshal` of a struct
//! writes keys in **field declaration order** with **exact integers**, and `serde_json` does neither.
//! Comparing parsed trees would hide both differences; comparing bytes cannot.
//!
//! # What these rows are able to catch
//!
//! * key order (`full` pins the whole 126-key document, and a sorted writer differs at byte 1)
//! * `omitempty` on 482 of the 943 fields (`omit` sets exactly those and nothing else)
//! * `omitempty` *not* applying to a struct field (`zero`, e.g. `Container.disk_options`)
//! * nil versus empty container (`zero` writes `null`, `empty` writes `[]` / `{}`)
//! * the HTML escaper on keys as well as on values (`full`, every string ends in `<>&` and friends)
//! * map keys sorted by raw bytes *before* escaping (`full`, keys `a` / `Z` / `<b>`)
//! * `-0` and `1e+21` spellings, and that `-0` still counts as empty (`full`)
//!
//! Not covered, and recorded as a gap: a `float64` field can hold a NaN, which this encoder refuses exactly as
//! Go does, but no fixture can build one — `Default` and every baked literal here are finite.
//! `json_marshal.csv` pins the refusal on the raw path, and `read_json` (RS-04b-2b) is where a NaN could
//! arrive at all.

//! # A third fixture in the same file
//!
//! `cfg_fingerprint.csv` (RS-05b-3) is a *second standard* over the very same 76 structs:
//! `store_fingerprint.go`'s FNV-1a change detector, which groups fields by `reflect.Kind` instead of writing
//! them in declaration order. Same builders, one row per field per shape, and the answer is a hash rather
//! than a document — so a row that fails names a subtree, not a byte offset.
//!
//! ```sh
//! cd /tmp/eyves-impl/refbackend && GOTOOLCHAIN=go1.26.11 GOFLAGS=-mod=mod \
//!   EYVES_RS_TESTS=/tmp/eyves-rs/crates EYVESCLOUD_PG_TEST_DSN='postgres://x@127.0.0.1:1/none' \
//!   go test -count=1 -run 'TestRealConfigModelFingerprint' ./internal/config/
//! ```

mod cfg_fixture;
mod support;

use support::{records, unescape_cell};

#[test]
fn cfg_model_corpus_matches_go() {
    let mut bad = 0;
    for (i, row) in records("cfg_model.csv").iter().enumerate() {
        let (name, op) = (row[0].as_str(), row[1].as_str());
        let want = unescape_cell(&row[2]);
        let Some(got) = cfg_fixture::build(name, op) else {
            panic!("row {i}: no fixture builder for {name}/{op} — cfg_model.csv and cfg_fixture were \
                    generated from different inventories");
        };
        if got != want {
            bad += 1;
            if bad <= 5 {
                let at = got.iter().zip(&want).take_while(|(a, b)| a == b).count();
                eprintln!(
                    "{name}/{op}: diverged at byte {at} (rust {}, go {} bytes)\n  rust: {}\n  go:   {}",
                    got.len(),
                    want.len(),
                    snippet(&got, at),
                    snippet(&want, at)
                );
            }
        }
    }
    assert_eq!(bad, 0, "cfg_model.csv: {bad} rows the port does not reproduce");
}

#[test]
fn cfg_model_corpus_covers_every_generated_struct() {
    // `storeRun` already refuses a row count that does not match the Go input list. This refuses a row set
    // that does not match the *generated model*, because a struct that quietly left the closure would shrink
    // the corpus while every row that survived still passed.
    let seen: std::collections::BTreeSet<String> =
        records("cfg_model.csv").iter().map(|r| r[0].clone()).collect();
    let missing: Vec<&str> =
        cfg_fixture::STRUCTS.iter().copied().filter(|s| !seen.contains(*s)).collect();
    assert_eq!(missing, Vec::<&str>::new(), "cfg_model.csv has no rows for these generated structs");
    let extra: Vec<&str> =
        seen.iter().map(String::as_str).filter(|s| !cfg_fixture::STRUCTS.contains(s)).collect();
    assert_eq!(extra, Vec::<&str>::new(), "cfg_model.csv names structs the model does not generate");
}


#[test]
fn cfg_model_read_corpus_matches_go() {
    // One row is one `json.Unmarshal([]byte(doc), &v)` into a target that started as cfg_model.csv's
    // `<seed>` shape, and the two answers are the whole re-marshalled target and the error text.
    let mut bad = 0;
    for (i, row) in records("cfg_model_read.csv").iter().enumerate() {
        let (name, seed) = (row[0].as_str(), row[1].as_str());
        let doc = unescape_cell(&row[2]);
        let (want, want_err) = (unescape_cell(&row[3]), unescape_cell(&row[4]));
        let Some((got, got_err)) = cfg_fixture::read(name, seed, &doc) else {
            panic!("row {i}: no seed builder for {name}/{seed} — cfg_model_read.csv and cfg_fixture were \
                    generated from different inventories");
        };
        // The error column is empty for the rows where Go returned nil, so `None` and "" are the same answer.
        let got_err = got_err.map_or_else(Vec::new, |e| e.into_bytes());
        if got != want || got_err != want_err {
            bad += 1;
            if bad <= 5 {
                let at = got.iter().zip(&want).take_while(|(a, b)| a == b).count();
                eprintln!(
                    "{name}/{seed} {}:\n  doc  {}\n  rust {} | err {}\n  go   {} | err {}",
                    if got == want { "(document agrees)" } else { "(document differs)" },
                    clip(&String::from_utf8_lossy(&doc)),
                    snippet(&got, at),
                    clip(&String::from_utf8_lossy(&got_err)),
                    snippet(&want, at),
                    clip(&String::from_utf8_lossy(&want_err)),
                );
            }
        }
    }
    assert_eq!(bad, 0, "cfg_model_read.csv: {bad} rows the port does not reproduce");
}

#[test]
fn cfg_model_read_corpus_covers_every_generated_struct() {
    let seen: std::collections::BTreeSet<String> =
        records("cfg_model_read.csv").iter().map(|r| r[0].clone()).collect();
    let rows = seen.len();
    let missing: Vec<&str> = cfg_fixture::STRUCTS.iter().copied().filter(|s| !seen.contains(*s)).collect();
    assert_eq!(missing, Vec::<&str>::new(), "cfg_model_read.csv has no rows for these generated structs");
    assert_eq!(rows, cfg_fixture::STRUCTS.len(), "cfg_model_read.csv does not cover every generated struct");
}

#[test]
fn cfg_fingerprint_corpus_matches_go() {
    // One row is one `fingerprint(projection)` of the value `modelBuild(struct, op)` builds: path `-` is the
    // whole struct and any other value one field of it. The `-` rows pin the encoding end to end; the
    // projection rows are what turn a failure into a location, because FNV-1a cannot be subtracted.
    let mut bad = 0;
    for (i, row) in records("cfg_fingerprint.csv").iter().enumerate() {
        let (name, op, path) = (row[0].as_str(), row[1].as_str(), row[2].as_str());
        let want = String::from_utf8_lossy(&unescape_cell(&row[3])).into_owned();
        let Some(got) = cfg_fixture::fingerprint(name, op, path) else {
            panic!("row {i}: no fingerprint projection for {name}/{op}/{path} — cfg_fingerprint.csv and \
                    cfg_fixture were generated from different inventories");
        };
        if got != want {
            bad += 1;
            if bad <= 8 {
                eprintln!("{name}/{op}/{path}: rust {got} go {want}");
            }
        }
    }
    assert_eq!(bad, 0, "cfg_fingerprint.csv: {bad} rows the port does not reproduce");
}

#[test]
fn cfg_fingerprint_corpus_covers_every_field() {
    // RT-32⑤: coverage is arithmetic rather than a sentence. Every `(struct, op)` the document corpus holds
    // must have exactly one `-` row here plus one row per field of that struct. The field count comes from the
    // same inventory as the projection arms, so what this compares is the fixture against upstream's own
    // `reflect` walk — including the `json:"-"` fields `cfg_model.csv` never shows.
    let ops: std::collections::BTreeSet<String> =
        records("cfg_model.csv").iter().map(|r| r[1].clone()).collect();
    let mut counts: std::collections::BTreeMap<(String, String), usize> = Default::default();
    let mut roots: std::collections::BTreeSet<(String, String)> = Default::default();
    let mut names: std::collections::BTreeSet<String> = Default::default();
    for row in records("cfg_fingerprint.csv") {
        let key = (row[0].clone(), row[1].clone());
        names.insert(row[0].clone());
        *counts.entry(key.clone()).or_insert(0) += 1;
        if row[2] == "-" {
            roots.insert(key);
        }
    }
    let missing: Vec<&str> = cfg_fixture::STRUCTS.iter().copied().filter(|s| !names.contains(*s)).collect();
    assert_eq!(missing, Vec::<&str>::new(), "cfg_fingerprint.csv has no rows for these generated structs");
    let mut gaps = Vec::new();
    for (name, fields) in cfg_fixture::FIELD_COUNTS {
        for op in &ops {
            let key = (name.to_string(), op.clone());
            if !roots.contains(&key) {
                gaps.push(format!("{name}/{op}: no `-` row"));
            }
            match counts.get(&key) {
                Some(got) if *got == fields + 1 => {}
                Some(got) => gaps.push(format!("{name}/{op}: {got} rows for {fields} fields")),
                None => gaps.push(format!("{name}/{op}: no rows")),
            }
        }
    }
    assert_eq!(gaps, Vec::<String>::new(), "cfg_fingerprint.csv does not hash every field of every shape");
}

/// One line, so a failure prints a row rather than a 162 KB document.
fn clip(s: &str) -> String {
    let mut out: String = s.chars().take(200).collect();
    if s.chars().count() > out.chars().count() {
        out.push('…');
    }
    out.replace('\n', "")
}

/// Forty bytes either side of the first difference. A `full` row runs to tens of kilobytes, so "the strings
/// differ" is not an actionable failure and printing the whole document is not a readable one.
fn snippet(v: &[u8], at: usize) -> String {
    let from = at.saturating_sub(20);
    let to = (at + 20).min(v.len());
    format!("<{}>{}<{}>", from, String::from_utf8_lossy(&v[from..to]), to)
}
