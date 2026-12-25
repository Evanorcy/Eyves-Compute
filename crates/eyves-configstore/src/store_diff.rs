// SPDX-License-Identifier: Apache-2.0
//
// Ports the incremental half of EyvesCloud v3.6.37+db49fdb `backend/internal/config/store_meta.go` —
// `seedMetaFingerprints` (:339-365) and `diffMeta` (:369-396) (Apache-2.0). See NOTICE.

//! `store_meta.go:339-396`: which `app_meta` rows a save may skip, and exactly what it then sends.
//!
//! [`crate::meta_entries`] answers *what the table should hold*; [`crate::store_meta`] answers *what one key
//! means*. This module is the arithmetic between them: compare a per-key fingerprint against the row already
//! in the database, and issue a statement only where they disagree. It is the reason a panel with 30,000
//! nodes does not re-encrypt and re-write 124 rows on every heartbeat-driven save — the header comment at
//! store_meta.go:11-17 prices that fixed cost at ~1.2-1.5 ms per save, which at ~500 saves/s is about 0.6 of
//! a core spent rewriting bytes that had not changed.
//!
//! **The failure this design has is silence.** An unchanged key must produce *no statement at all*, so a port
//! that hashes something other than what Go hashes still returns 200, still persists the config, and still
//! looks correct: it just rewrites all 124 rows every time. The only way to see it is to count statements for
//! a save that changed nothing, which is what the `diff` rows of `meta_diff.csv` are. Measured against real
//! Go, a quiet save is **exactly one statement** — the `updated_at` upsert, with a 19-character value.
//!
//! # The four shapes the corpus pins
//!
//! | persisted table | statements Go issues |
//! |---|---|
//! | empty (new database, or keys this release added) | 124 upserts, no deletes |
//! | the last successful save of this same config | **1** upsert: `updated_at` |
//! | the same rows, but written before the credential seal existed | 14 upserts: the 13 sealed keys + `updated_at` |
//! | one extra row this release no longer produces | 1 upsert + 1 delete |
//!
//! Plus the two arms a unit test cannot reach by accident: a database holding a key whose name contains
//! U+1F, a tab, a newline, a backslash and a non-ASCII byte, and a driver that refuses the n-th statement.
//!
//! # Ordering: one real, one not
//!
//! Go's first loop ranges over `entries`, so the **upsert order is declaration order** — an observable fact,
//! and the reason [`crate::meta_entries::meta_entries`] keeps the list in Go's order rather than sorted: a
//! save that dies halfway leaves a prefix, and which prefix depends on that order. The second loop ranges over
//! `persistedRows.meta`, a Go map, so the **delete order is not a fact at all** — two runs of the oracle
//! permuted the same four deletes and nothing else, which is why the corpus sorts them and why this port must
//! not read that as a requirement. The one cross-loop ordering that *is* real: every upsert precedes every
//! delete.
//!
//! # The seam
//!
//! `diffMeta` takes a `*sql.Tx`; this takes a closure. Not to be tidy: the build host has no PostgreSQL
//! (RT-1), and a function that reaches for a connection pool cannot be replayed against the 124-key fixture at
//! all. [`MetaStmt`] is therefore the whole contract this module owns — which statement, on which key, with
//! which value — and the caller (RS-19) is responsible for preparing, executing, and deciding what a failure
//! does to the surrounding transaction. Two consequences worth stating plainly:
//!
//! - **Nothing is issued after a failure.** Go returns at store_meta.go:384 and :393 without touching the
//!   delete loop. So a rejected upsert leaves `next` holding the fingerprints of only the keys visited so far
//!   *including the one that failed* (Go writes `next.meta[e.key] = fp` at :374, before `build` runs), and the
//!   rows that should have been deleted stay in the database until the next successful save. The corpus says
//!   exactly that: refuse the 6th statement of a save that had 124 upserts and 4 deletes pending, and the
//!   captured log is 6 statements long with 6 entries in `next` and no delete among them.
//! - **`next` is not committed either**, in the sense that the caller must not swap it into `persistedRows`
//!   unless the transaction committed. store_db.go:1124 does the assignment only on success; a port that
//!   published `next` after a rolled-back transaction would mark unwritten rows as written and lose them
//!   forever. That is the caller's job, so it is stated here rather than enforced.
//!
//! # `updated_at`, and why nothing here can pin it
//!
//! Its source is `time.Now().Format("2006-01-02 15:04:05")` read once per [`crate::meta_entries::meta_entries`]
//! call (store_meta.go:154 — the only clock read in that file). Every input map in `meta_diff.csv` therefore
//! drops the key, which makes two things true by construction: Go always upserts it, and the fixture never
//! records a hash it could not reproduce. The layout is pinned by `meta_entries.csv`'s ten `tsfmt` rows
//! against [`eyves_core::clock::format_second_text_us`], and the second that goes into it is an argument —
//! which zone offset the panel will use is **RT-48**, still open.
//!
//! # The one arm no `metaEntries` key reaches
//!
//! [`MetaEntry::fingerprint`] is `Option`, and `None` means [`crate::store_meta::MetaSource::Json`]: a decoded
//! `interface{}` document, whose Go fingerprint is `fmt.Sprintf("%v", …)` — the arm **RT-45** refuses to port.
//! No key in the 124-entry list reaches it (`meta_entries.csv`'s `fp` column answers 124 times and never
//! says "no answer"). Where this module has to choose anyway, it chooses the *expensive* side of the
//! uncertainty: an entry it cannot hash is seeded as [`META_FORCE_REWRITE`] and is never treated as unchanged,
//! so a future `jsonKey`-shaped key degrades into "rewritten every save" rather than into "silently never
//! written". The trade is deliberate; a fingerprint the port cannot compute is not a fingerprint.
//!
//! | Go | here | note |
//! |---|---|---|
//! | `seedMetaFingerprints(cfg, dbMeta)` | [`seed_meta_fingerprints`] | `cfg` becomes the entry list: Go rebuilds it inside the function, and this crate has no global to read |
//! | `diffMeta(tx, next)` | [`diff_meta`] | the `*sql.Tx` becomes [`MetaStmt`]; `AppConfig` and `persistedRows` become arguments |
//! | the two raw string literals (:382, :391) | [`META_UPSERT_SQL`], [`META_DELETE_SQL`] | byte-exact, newline and three tabs included |
//! | `saveMeta`'s caller (`store_db.go`) | not here | that is RS-05b-4's `eyves-db` work; this module stops at "what must be sent" |

use std::collections::BTreeMap;

use crate::store_meta::{MetaEntry, META_FORCE_REWRITE};

/// The upsert, exactly as store_meta.go:382-383 writes it inside a raw string literal: one newline and three
/// tabs of source indentation, no trailing semicolon. Pinned byte-for-byte by `meta_diff.csv`'s `sql` row,
/// 103 bytes — a re-flowed `ON CONFLICT` clause is still valid SQL, which is precisely why it needs a byte.
pub const META_UPSERT_SQL: &str = "INSERT INTO app_meta(key, value) VALUES (?, ?)\n\t\t\tON CONFLICT(key) DO UPDATE SET value = excluded.value";

/// The delete, store_meta.go:391. One bound argument, and the `?` is the placeholder the caller's driver has
/// to keep: upstream speaks `?` on SQLite *and* PostgreSQL through its own translation layer, which is
/// RS-05b-4's problem, not this constant's.
pub const META_DELETE_SQL: &str = "DELETE FROM app_meta WHERE key = ?";

/// One statement [`diff_meta`] decides must reach the database.
///
/// `value` is carried rather than returned by reference because it is produced by [`MetaEntry::build`], which
/// for the sealed keys runs AES-256-GCM on the spot: the string does not exist until this decision has been
/// made, and building it for a key that turns out to be unchanged is the cost the whole module exists to
/// avoid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetaStmt {
    /// `INSERT INTO app_meta … ON CONFLICT(key) DO UPDATE …` — a key this release produces whose source
    /// fingerprint differs from the persisted one, or whose stored row failed its [`MetaEntry::stored_sane`]
    /// check at load time and so is holding the sentinel rather than a hash.
    Upsert { key: String, value: String },
    /// `DELETE FROM app_meta WHERE key = ?` — a key the database holds that [`crate::meta_entries`] no longer
    /// produces. Go's comment at store_meta.go:337-338 ties this to the old "delete the whole table and
    /// re-insert" behaviour: it is what keeps a dropped feature's row from lingering forever.
    Delete { key: String },
}

impl MetaStmt {
    /// The SQL text to prepare. Not `&str` on purpose: there are exactly two, both constants.
    pub fn sql(&self) -> &'static str {
        match self {
            MetaStmt::Upsert { .. } => META_UPSERT_SQL,
            MetaStmt::Delete { .. } => META_DELETE_SQL,
        }
    }

    /// The first bound argument: the `app_meta` key.
    pub fn key(&self) -> &str {
        match self {
            MetaStmt::Upsert { key, .. } | MetaStmt::Delete { key } => key,
        }
    }

    /// The second bound argument, and `None` for a delete — Go binds two values at :382 and one at :391.
    pub fn value(&self) -> Option<&str> {
        match self {
            MetaStmt::Upsert { value, .. } => Some(value),
            MetaStmt::Delete { .. } => None,
        }
    }
}

/// The fingerprint Go would compare against, or the sentinel where Go has a hash and this port does not.
///
/// See the module note on [`crate::store_meta::MetaSource::Json`]: unreachable for the current 124 keys, and
/// on the reachable-by-accident path it must not read as "unchanged".
fn hash_or_force(entry: &MetaEntry) -> String {
    match entry.fingerprint() {
        Some(hex) => hex,
        None => META_FORCE_REWRITE.to_string(),
    }
}

/// `seedMetaFingerprints` (store_meta.go:339-365).
///
/// Called once after loading, with the rows the database actually returned. It answers "which of these keys
/// does the panel already agree with", and its two asymmetric loops are the whole behaviour:
///
/// - **Only keys physically present are seeded** (:348-351, `if !inDB { continue }`). A key this release
///   added, or one an older panel never wrote, gets no entry — so [`diff_meta`] sees it as changed and writes
///   it. Seeding it from the in-memory value instead would hide a new setting from the database forever.
/// - **A stored row that fails [`MetaEntry::stored_sane`] is seeded as [`META_FORCE_REWRITE`], not as its
///   fingerprint** (:352-356). That is the transparent re-encryption path: the fingerprint of a
///   not-yet-encrypted credential matches the fingerprint of the same credential, so without the sentinel the
///   row would be judged up to date and the plaintext would stay on disk indefinitely. The guard is checked
///   *before* the hash, so a row that both matches and fails sanity still gets rewritten.
/// - **A database key that no entry produces is also seeded as the sentinel** (:359-363), which is the only
///   way [`diff_meta`] ever learns to delete it — `diff_meta` iterates entries, so an unknown key can only be
///   remembered through this map. `nodes` is the live example: it left `app_meta` for its own table upstream,
///   and the row still has to go.
///
/// The result is keyed by `app_meta` key. Go returns a `map[string]string`; a `BTreeMap` is used here so the
/// value is comparable in a test without either side inventing an iteration order.
pub fn seed_meta_fingerprints(
    entries: &[MetaEntry],
    db_meta: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut known: BTreeMap<&str, ()> = BTreeMap::new();
    for entry in entries {
        known.insert(entry.key(), ());
    }
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for entry in entries {
        let raw = match db_meta.get(entry.key()) {
            Some(raw) => raw,
            // Not in the database: no seed, so the next save writes it.
            None => continue,
        };
        if let Some(sane) = entry.stored_sane() {
            if !sane(raw) {
                // Historical plaintext under a key that is now sealed — rewrite once, transparently.
                out.insert(entry.key().to_string(), META_FORCE_REWRITE.to_string());
                continue;
            }
        }
        out.insert(entry.key().to_string(), hash_or_force(entry));
    }
    for key in db_meta.keys() {
        if !known.contains_key(key.as_str()) {
            out.insert(key.clone(), META_FORCE_REWRITE.to_string());
        }
    }
    out
}

/// `diffMeta` (store_meta.go:369-396).
///
/// Fills `next` with the fingerprints of every entry this save produced — which is *all* of them, written or
/// not, because `next` is what the next save compares against — and hands each required write to `exec`.
///
/// Per entry, in declaration order:
/// 1. hash the source and record it in `next` **before** anything else can fail (:373-374). This is why a
///    save that aborts leaves `next` holding the failed key's new fingerprint: the row in the database is
///    still the old one, and the next save will therefore re-write it. That is the safe direction — a
///    retrying writer, not a skipped one.
/// 2. if `persisted` already holds that hash, skip: no serialisation, no encryption, no statement (:375-377).
/// 3. otherwise build the stored text and upsert it. A `build` error returns immediately, so a config whose
///    JSON cannot be marshalled writes nothing further — including nothing for the keys after it.
///
/// Then, once and only once all upserts are done, one delete per `persisted` key missing from `next`.
///
/// `persisted` must be what [`seed_meta_fingerprints`] produced at load time plus every successful save since
/// (Go keeps that in `persistedRows.meta`, swapped at store_db.go:1124). Passing an empty map is a legal,
/// meaningful answer: it is a fresh database, and the result is one upsert per entry.
///
/// # What the caller owns
///
/// `exec` runs inside the transaction. This module guarantees the order and content of the statements and
/// nothing about their effects: it does not begin, commit, or roll back, and it returns the first error text
/// it was given without rewording it, so the operator sees the driver's sentence rather than a ported
/// paraphrase.
pub fn diff_meta(
    entries: &[MetaEntry],
    persisted: &BTreeMap<String, String>,
    next: &mut BTreeMap<String, String>,
    exec: &mut dyn FnMut(&MetaStmt) -> Result<(), String>,
) -> Result<(), String> {
    for entry in entries {
        let fp = entry.fingerprint();
        // Go sets next.meta[key] first, then compares: an unchanged key is recorded, and so is a key whose
        // write is about to fail.
        next.insert(
            entry.key().to_string(),
            match &fp {
                Some(hex) => hex.clone(),
                None => META_FORCE_REWRITE.to_string(),
            },
        );
        // The sentinel can never equal a hash, and an absent key equals nothing at all, so both fall through
        // to a write — which is what makes `!` from the seed step mean "rewrite this row once".
        let unchanged = match &fp {
            Some(hex) => match persisted.get(entry.key()) {
                Some(held) => held == hex,
                None => false,
            },
            // No hash means no comparison, and no comparison must not mean "skip".
            None => false,
        };
        if unchanged {
            continue;
        }
        let value = entry.build()?;
        exec(&MetaStmt::Upsert { key: entry.key().to_string(), value })?;
    }
    // Sorted by key because this port stores a BTreeMap and Go iterates a map; `meta_diff.csv` sorts for the
    // same reason, and neither side may claim the order is a requirement.
    for key in persisted.keys() {
        if next.contains_key(key) {
            continue;
        }
        exec(&MetaStmt::Delete { key: key.clone() })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store_meta::{bool_key, json_key, normalized_text_key, text_key};
    use eyves_core::gojson::Value;

    fn table() -> Vec<MetaEntry> {
        vec![
            text_key("brand_name", || "EyvesCloud".to_string()),
            bool_key("abuse_auto_dispose", || false),
            normalized_text_key("language", || "zh-CN".to_string()),
            text_key("port", || "8443".to_string()),
        ]
    }

    /// Collects what `diff_meta` decided, and can refuse the n-th statement the way the Go recorder does.
    fn run(
        entries: &[MetaEntry],
        persisted: &BTreeMap<String, String>,
        fail_at: Option<usize>,
    ) -> (Result<(), String>, Vec<MetaStmt>, BTreeMap<String, String>) {
        let mut log: Vec<MetaStmt> = Vec::new();
        let mut next = BTreeMap::new();
        let mut n = 0usize;
        let outcome = diff_meta(entries, persisted, &mut next, &mut |stmt| {
            let at = n;
            n += 1;
            log.push(stmt.clone());
            if fail_at == Some(at) {
                return Err(format!("recorder refuses statement {}", at + 1));
            }
            Ok(())
        });
        (outcome, log, next)
    }

    fn seeded(entries: &[MetaEntry], db: &[(&str, &str)]) -> BTreeMap<String, String> {
        let mut raw = BTreeMap::new();
        for (k, v) in db {
            raw.insert(k.to_string(), v.to_string());
        }
        seed_meta_fingerprints(entries, &raw)
    }

    #[test]
    fn sql_texts_keep_upstreams_raw_string_bytes() {
        // The newline plus three tabs is source indentation that survived into a wire string; the length is
        // what `meta_diff.csv`'s `sql` row records.
        assert_eq!(META_UPSERT_SQL.len(), 103, "the corpus records this number as the `sql` cell's first item");
        assert!(META_UPSERT_SQL.ends_with("excluded.value"));
        // The seam between the two lines, spelled out: 46 bytes of INSERT, one newline, three tabs of source
        // indentation, then the conflict clause. A formatter that re-indents the raw string changes this.
        assert!(META_UPSERT_SQL.contains("(?, ?)\n\t\t\tON CONFLICT(key) DO UPDATE SET value = excluded.value"));
        assert_eq!(META_DELETE_SQL, "DELETE FROM app_meta WHERE key = ?");
        assert_eq!(META_DELETE_SQL.len(), 34, "the corpus records this as the `sql` cell's second item");
        let up = MetaStmt::Upsert { key: "k".into(), value: "v".into() };
        assert_eq!(up.sql(), META_UPSERT_SQL);
        assert_eq!(up.value(), Some("v"));
        let del = MetaStmt::Delete { key: "k".into() };
        assert_eq!(del.sql(), META_DELETE_SQL);
        assert_eq!(del.key(), "k");
        assert_eq!(del.value(), None);
    }

    #[test]
    fn seed_ignores_keys_the_database_does_not_hold() {
        let entries = table();
        let out = seeded(&entries, &[("port", "8443")]);
        assert_eq!(out.len(), 1, "a key absent from the database must not be seeded at all");
        assert_eq!(out["port"], entries[3].fingerprint().unwrap());
    }

    #[test]
    fn an_unhassable_source_seeds_the_sentinel_too() {
        // The seed half of the same rule [`diff_meta`] follows: a source this port cannot hash must never be
        // allowed to read as "the database already agrees". The arm is unreachable for the 124 keys — it is
        // RT-45's `%v` fingerprint — and it is pinned anyway, because the expensive side of that uncertainty
        // is the whole point of choosing it.
        let entries = vec![json_key("doc", || Value::Str(b"x".to_vec()))];
        let mut raw = BTreeMap::new();
        // Even a row that is byte-identical to what the entry would write does not count as a match.
        raw.insert("doc".to_string(), "\"x\"".to_string());
        assert_eq!(seed_meta_fingerprints(&entries, &raw)["doc"], META_FORCE_REWRITE);
    }

    #[test]
    fn seed_marks_unknown_keys_with_the_sentinel() {
        let entries = table();
        // `nodes` left app_meta for its own table upstream; the empty key is the shape a real row can have.
        let out = seeded(&entries, &[("nodes", "[{}]"), ("", "x"), ("port", "8443")]);
        assert_eq!(out["nodes"], META_FORCE_REWRITE);
        assert_eq!(out[""], META_FORCE_REWRITE);
        assert_ne!(out["port"], META_FORCE_REWRITE);
    }

    #[test]
    fn seed_forces_a_rewrite_when_the_stored_text_is_not_the_value_to_write() {
        let entries = table();
        // A normalised-text key whose row holds a pre-migration value: same key, sane-looking, wrong text.
        let stale = seeded(&entries, &[("language", "github")]);
        assert_eq!(stale["language"], META_FORCE_REWRITE, "the retired default update source must be rewritten");
        let fresh = seeded(&entries, &[("language", "zh-CN")]);
        assert_ne!(fresh["language"], META_FORCE_REWRITE);
    }

    #[test]
    fn a_quiet_save_issues_nothing() {
        let entries = table();
        let persisted = seeded(&entries, &[("brand_name", "EyvesCloud"), ("abuse_auto_dispose", "0"), ("language", "zh-CN"), ("port", "8443")]);
        let (outcome, log, next) = run(&entries, &persisted, None);
        assert_eq!(outcome, Ok(()));
        assert!(log.is_empty(), "an unchanged source must not reach the driver at all: {log:?}");
        assert_eq!(next.len(), entries.len());
    }

    #[test]
    fn diff_upserts_in_declaration_order_and_deletes_afterwards() {
        let entries = table();
        let mut persisted = seeded(&entries, &[("brand_name", "EyvesCloud"), ("port", "8443")]);
        persisted.insert("ghost_key".to_string(), META_FORCE_REWRITE.to_string());
        let (outcome, log, next) = run(&entries, &persisted, None);
        assert_eq!(outcome, Ok(()));
        let keys: Vec<&str> = log.iter().map(|s| s.key()).collect();
        // Two changed entries in list order, then the one unknown key.
        assert_eq!(keys, vec!["abuse_auto_dispose", "language", "ghost_key"]);
        assert!(matches!(log[0], MetaStmt::Upsert { .. }));
        assert!(matches!(log[1], MetaStmt::Upsert { .. }));
        assert!(matches!(log[2], MetaStmt::Delete { .. }));
        assert_eq!(next.len(), entries.len());
        assert!(!next.contains_key("ghost_key"), "a deleted row must not be carried into the next fingerprint table");
    }

    #[test]
    fn an_empty_persisted_table_writes_every_entry() {
        let entries = table();
        let (outcome, log, next) = run(&entries, &BTreeMap::new(), None);
        assert_eq!(outcome, Ok(()));
        assert_eq!(log.len(), entries.len());
        assert!(log.iter().all(|s| matches!(s, MetaStmt::Upsert { .. })));
        assert_eq!(next.len(), entries.len());
    }

    #[test]
    fn a_failure_stops_the_save_and_suppresses_the_deletes() {
        let entries = table();
        let mut persisted = BTreeMap::new();
        persisted.insert("ghost_key".to_string(), META_FORCE_REWRITE.to_string());
        persisted.insert("another".to_string(), META_FORCE_REWRITE.to_string());
        let (outcome, log, next) = run(&entries, &persisted, Some(1));
        assert_eq!(outcome, Err("recorder refuses statement 2".to_string()));
        // Only the two upserts, the second of which failed; the pending deletes were never reached.
        assert_eq!(log.len(), 2, "nothing may be issued after a refusal: {log:?}");
        assert!(log.iter().all(|s| matches!(s, MetaStmt::Upsert { .. })));
        // `next` covers both visited entries, the failed one included — Go assigns before building.
        assert_eq!(next.len(), 2);
        assert!(next.contains_key("brand_name"));
        assert!(next.contains_key("abuse_auto_dispose"));
        assert!(!next.contains_key("ghost_key"));
    }

    #[test]
    fn an_unhassable_source_is_rewritten_rather_than_skipped() {
        // `json_key` is the reachable way to get an unhassable source: its fingerprint is RT-45's arm.
        let entries = vec![
            text_key("before", || "1".to_string()),
            json_key("doc", || Value::Str(b"x".to_vec())),
        ];
        assert_eq!(entries[1].fingerprint(), None);
        let (outcome, log, next) = run(&entries, &BTreeMap::new(), None);
        assert_eq!(outcome, Ok(()));
        // The unhassable key is written rather than skipped — the expensive side of the uncertainty.
        assert_eq!(log.len(), 2);
        assert_eq!(log[1].key(), "doc");
        assert_eq!(log[1].value(), Some("\"x\""));
        assert_eq!(next["doc"], META_FORCE_REWRITE, "so the next save rewrites it too, rather than trusting a hash nobody computed");
    }

    #[test]
    fn the_sentinel_never_counts_as_unchanged() {
        let entries = table();
        let mut persisted = seeded(&entries, &[("brand_name", "EyvesCloud"), ("abuse_auto_dispose", "0"), ("language", "zh-CN"), ("port", "8443")]);
        // One row forced at load time: its persisted value is `!`, not a hash.
        persisted.insert("port".to_string(), META_FORCE_REWRITE.to_string());
        let (_, log, _) = run(&entries, &persisted, None);
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].key(), "port");
        assert_eq!(log[0].value(), Some("8443"));
    }
}
