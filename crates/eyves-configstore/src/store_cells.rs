// SPDX-License-Identifier: Apache-2.0
//
// Ports the type-light half of EyvesCloud v3.6.37+db49fdb `backend/internal/config/store_cells.go`
// (Apache-2.0). See NOTICE.

//! `store_cells.go`: which physical database owns a row, and how that answer is encoded.
//!
//! Upstream splits the config store across one control database plus N "cell" databases (RD-23 splits
//! this file further): [`parse_cell_dsns`] reads the cell list out of `$EYVESCLOUD_CELL_DSNS`,
//! [`cell_store_id_in`] decides where a node lives, [`row_key`] / [`row_key_store`] encode that answer
//! *inside* the row fingerprint, and [`container_store_id_in`] makes a container inherit its node's
//! answer. The transaction plumbing (`applyNodeUpserts`, `applyContainerUpserts`, `applyNodeMoves`,
//! `migrateCellNodes`, …) is deliberately **not** here: it needs `Node`/`Container` and `sql.Tx`, i.e.
//! RS-05 plus a live Postgres, and stubbing either would mean inventing a shape the real code does not
//! have.
//!
//! **The load-bearing trick is the encoding of [`row_key`].** A row's identity in the fingerprint table
//! is `storeID + "\x00" + fingerprint`, so moving a node to another cell *changes the key even when the
//! node's contents are untouched*. That single fact is what makes the incremental writer emit
//! "insert into the new cell, delete from the old cell" — a fingerprint over the contents alone would
//! report "unchanged", and the node would then exist in two databases with both believing it owned the
//! row. Any refactor that "cleans this up" into a struct of two fields loses the moves, and the loss is
//! silent: reads keep working, the stale copy keeps being refreshed, and the divergence is only visible
//! as two panels disagreeing about one node.
//!
//! `row_key_store`'s `ok == false` arm is the compatibility door for that history: rows seeded before
//! this encoding (or by tests) hold a bare fingerprint with no separator, and those must **not** be read
//! as "the store changed" — treating the whole key as a store id, or treating it as not-encodeable but
//! still emitting a delete, would drop rows on the first save after an upgrade.
//!
//! # Facts the corpus pins
//!
//! * [`parse_cell_dsns`] splits on `,` first and on the **first** `=` second, so
//!   `cell-1=host=a,cell-2=host=b` yields `{"cell-1":"host=a","cell-2":"host=b"}` while
//!   `cell-1=a=b` yields `{"cell-1":"a=b"}` — the dsn keeps its own `=` signs.
//! * An entry without `=` is skipped, and so is one whose id or dsn is blank *after* trimming —
//!   `cell-1=` and `=dsn` and `  ,  ` contribute nothing. A map never gains an empty key.
//! * Duplicate ids are last-write-wins, which is why an operator cannot pin a cell to two databases by
//!   listing it twice.
//! * [`cell_store_id_in`] falls back to `cell-0` **only when the field is blank after trimming**; a
//!   non-blank cell that is not configured returns `""` (= the control database), and the fallback is
//!   *not* re-checked for configuration — `cell-0` is trusted to exist because `openCellStores` refuses
//!   to start if a configured store is unreachable.
//! * [`container_store_id_in`] consults the fingerprint table *first* and stops there: a node present in
//!   `next_nodes` with an unconfigured or bare key yields `""` without ever scanning the node list, so a
//!   mid-save cell move cannot leak the old node record into the container's answer.
//!
//! Trimming: Go's `strings.TrimSpace` walks the `White_Space` property, and Rust's `str::trim` walks the
//! same set (`0x09`–`0x0D`, `0x20`, `0x85`, `0xA0`, `0x1680`, `0x2000`–`0x200A`, `0x2028`, `0x2029`,
//! `0x202F`, `0x205F`, `0x3000`), so on a `&str` — which is valid UTF-8 by construction — the two agree
//! byte for byte and `.trim()` is used rather than a third private copy of the rune loop (see RD-19).
//! The boundary moves one place, not the semantics: this takes `&str`, so a caller reading the variable
//! with [`std::env::var`] loses an invalid-UTF-8 value *before* it gets here, whereas Go's
//! `os.Getenv` would hand those bytes to `parseCellDSNs` and keep them as a rune error. RS-09 decides
//! what the process actually feeds this function and must not silently widen that difference.

use std::collections::{BTreeMap, BTreeSet};

/// `DefaultCellID` (config.go:5354): the cell a node belongs to when it names none.
pub const DEFAULT_CELL_ID: &str = "cell-0";

/// `cellDSNsEnv` (store_cells.go:39): the environment variable holding the cell list.
pub const CELL_DSNS_ENV: &str = "EYVESCLOUD_CELL_DSNS";

/// The separator inside an encoded row key. Go writes `storeID + "\x00" + fingerprint` and notes that a
/// hex fingerprint can never contain it; `row_key` keeps that promise by construction rather than
/// trusting it, because a caller that passed a fingerprint containing `\x00` would silently change which
/// rows are considered equal.
const ROW_KEY_SEP: char = '\u{0}';

/// `parseCellDSNs` (store_cells.go:52-67): `"cell-1=dsn,cell-2=dsn"` → id → dsn.
///
/// Returns an empty map for a blank input, exactly as Go's `strings.Split("", ",")` yields one empty
/// field that the `part == ""` guard then drops — i.e. "no cells configured" and "unset" are the same
/// answer, and neither is an error. `openCellStores` treats an empty map as "everything goes to the
/// control database", which is the historical single-database behaviour.
///
/// A [`BTreeMap`] rather than a `HashMap`: Go's map iteration order is random and this result is only
/// ever used for membership plus a per-id lookup, so sorting costs nothing and makes the *opening* order
/// of the cell pools — and therefore any log or error sequence — reproducible.
pub fn parse_cell_dsns(raw: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for part in raw.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        // `strings.Cut`: the separator is consumed, and the rest keeps any further separators.
        let Some((id, dsn)) = part.split_once('=') else {
            continue;
        };
        let (id, dsn) = (id.trim(), dsn.trim());
        if id.is_empty() || dsn.is_empty() {
            continue;
        }
        out.insert(id.to_string(), dsn.to_string());
    }
    out
}

/// `nodeRowKey` / `containerRowKey` (store_cells.go:170-172, 392-394).
///
/// Go computes the fingerprint internally (`fingerprint(n)`, `containerFingerprint(c)`); here the
/// fingerprint arrives as an argument, because the encoder is RS-05/RT-25 territory and this function's
/// only job is the encoding of *store + fingerprint* into one key. Keeping it separate is what lets the
/// corpus pin the key format without a domain type.
///
/// A real fingerprint is hexadecimal and can therefore never contain the separator; the `debug_assert!`
/// only backs that up under `cargo test`, because shipped code must not panic (`no_unwrap_in_shipped_code`
/// is the same rule one step stricter) and a release-build violation degrades into a key whose store
/// prefix is longer than it should be — a wrong diff decision, not a crash.
pub fn row_key(store_id: &str, fingerprint: &str) -> String {
    debug_assert!(
        !fingerprint.contains(ROW_KEY_SEP),
        "a fingerprint must not contain NUL: the encoded key would not be decodable"
    );
    let mut key = String::with_capacity(store_id.len() + 1 + fingerprint.len());
    key.push_str(store_id);
    key.push(ROW_KEY_SEP);
    key.push_str(fingerprint);
    key
}

/// `rowKeyStore` (store_cells.go:176-184): the owning store inside an encoded key.
///
/// `None` is Go's `ok == false`: the key is a bare legacy fingerprint, so the caller must not conclude
/// that the row changed database. Go searches for the **first** NUL (`strings.IndexByte`), so a
/// pathological key `"a\x00b\x00c"` reports store `a` — the tail is fingerprint text and is never parsed.
pub fn row_key_store(key: &str) -> Option<&str> {
    match key.find(ROW_KEY_SEP) {
        None => None,
        Some(i) => Some(&key[..i]),
    }
}

/// `nodeStoreIDIn` (store_cells.go:156-168): which configured store holds this node.
///
/// `stores` is the set of *opened* cell stores — in Go the keys of `map[string]*cellStore`. An empty
/// string answer means "the control database", and it is also the answer for a non-blank cell that was
/// never configured: a typo in `$EYVESCLOUD_CELL_DSNS` therefore sends rows to the control database
/// rather than failing the save, which is why `openCellStores` refuses to start on a store it cannot
/// open at all (see the comment at store_cells.go:69-74: 宁可停服务让人来看).
pub fn cell_store_id_in(cell: &str, stores: &BTreeSet<String>) -> String {
    let mut cell = cell.trim();
    if cell.is_empty() {
        cell = DEFAULT_CELL_ID;
    }
    if stores.get(cell).is_some() {
        return cell.to_string();
    }
    String::new()
}

/// `containerStoreIDIn` (store_cells.go:401-425): a container inherits its node's store.
///
/// `next_nodes` is the node fingerprint table *as of this save* — in Go `next.nodes`, keyed by node id
/// and valued with an encoded row key. `node_cell` is the injectable form of the two things this function
/// cannot see from here: `AppConfig == nil` during load (`None`) and the `CellID` of the node found by
/// scanning `AppConfig.Nodes` for `node_id` (`Some(cell)`, with `cell` possibly blank). Passing them in
/// keeps this module free of global state (crate rule) and makes the load-time path testable, which the
/// Go comment explicitly calls out as a requirement: 装载期不得触碰全局.
///
/// Order matters and is the whole function:
///
/// 1. no node id → control database;
/// 2. node present in the fingerprint table → decode its key; a store that decodes non-empty **and** is
///    still configured wins, everything else in this branch yields the control database — the node list
///    is *not* consulted;
/// 3. node absent from the table (a node and its containers created in one save) → resolve from the node
///    record if there is one, else the control database.
pub fn container_store_id_in(
    node_id: &str,
    next_nodes: &BTreeMap<String, String>,
    stores: &BTreeSet<String>,
    node_cell: Option<&str>,
) -> String {
    if node_id.is_empty() {
        return String::new();
    }
    if let Some(key) = next_nodes.get(node_id) {
        if let Some(sid) = row_key_store(key) {
            if !sid.is_empty() && stores.get(sid).is_some() {
                return sid.to_string();
            }
        }
        return String::new();
    }
    match node_cell {
        Some(cell) => cell_store_id_in(cell, stores),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stores(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|s| (*s).to_string()).collect()
    }

    /// The two guards that decide whether a row moves database: a blank cell is `cell-0`, and an
    /// unconfigured cell is the control database rather than an error.
    #[test]
    fn an_unconfigured_cell_sends_the_row_to_the_control_database() {
        let open = stores(&["cell-0", "cell-1"]);
        assert_eq!(cell_store_id_in("cell-1", &open), "cell-1");
        // blank-after-trim is the *default*, not "unknown": a stray space is not a typo.
        assert_eq!(cell_store_id_in("   ", &open), DEFAULT_CELL_ID);
        assert_eq!(cell_store_id_in("", &open), DEFAULT_CELL_ID);
        // a cell that is spelled but not opened is not a store, and `cell-0` is not re-tried.
        assert_eq!(cell_store_id_in("cell-9", &open), "");
        // with no cells configured at all, even the default cell answers "" — the single-database case.
        assert_eq!(cell_store_id_in("", &stores(&[])), "");
    }

    /// The key is an *encoding*, so it has to survive being decoded by the same function — and the empty
    /// store id has to stay distinguishable from "not encoded at all".
    #[test]
    fn the_row_key_encoding_round_trips_and_keeps_the_control_store_distinct() {
        let control = row_key("", "ab12");
        assert_eq!(row_key_store(&control), Some(""));
        let cell1 = row_key("cell-1", "ab12");
        assert_eq!(row_key_store(&cell1), Some("cell-1"));
        // The same node in two stores is two keys: this is what makes a move visible to the diff.
        assert_ne!(control, cell1);
        assert_ne!(row_key("cell-1", "ab12"), row_key("cell-1", "ab13"));
        // A bare legacy fingerprint is not an encoding.
        assert_eq!(row_key_store("ab12"), None);
        assert_eq!(row_key_store(""), None);
        // First NUL wins, the tail is never parsed.
        assert_eq!(row_key_store("a\u{0}b\u{0}c"), Some("a"));
    }

    /// `parseCellDSNs` is a `Cut` inside a `Split`, and both halves of that matter for real DSNs.
    #[test]
    fn the_cell_list_splits_at_commas_then_at_the_first_equals() {
        // `,` is the entry separator, so a dsn may not contain one: `port=5432` is read as its *own*
        // entry (id `port`), not as part of `cell-1`. Silly-looking, but it is what Go does, and the
        // alternative — quoting — would silently accept configurations upstream rejects.
        let got = parse_cell_dsns("cell-1=host=a,port=5432,cell-2=host=b");
        let mut exact = BTreeMap::new();
        exact.insert("cell-1".to_string(), "host=a".to_string());
        exact.insert("port".to_string(), "5432".to_string());
        exact.insert("cell-2".to_string(), "host=b".to_string());
        assert_eq!(got, exact, "逗号是条目分隔符，dsn 里不能有逗号");

        // a dsn keeps its own `=` because `strings.Cut` splits at the first one only.
        assert_eq!(
            parse_cell_dsns("cell-1=postgres://u:p@h/d?x=y=1")
                .get("cell-1")
                .map(String::as_str),
            Some("postgres://u:p@h/d?x=y=1")
        );
        // blanks and missing separators contribute nothing, and never an empty key.
        assert!(parse_cell_dsns("").is_empty());
        assert!(parse_cell_dsns("  ,  ,,  ").is_empty());
        assert!(parse_cell_dsns("no-separator").is_empty());
        assert!(parse_cell_dsns("cell-1=").is_empty());
        assert!(parse_cell_dsns("=dsn").is_empty());
        assert!(parse_cell_dsns(" =  ").is_empty());
        // last mention of an id wins.
        let dup = parse_cell_dsns("cell-1=a, cell-1 = b ");
        assert_eq!(dup.get("cell-1").map(String::as_str), Some("b"));
        // trimming happens on both sides of the separator, and Unicode space counts.
        let nb = parse_cell_dsns("\u{a0}cell-1\u{a0}=\u{85}dsn\u{85}");
        assert_eq!(nb.get("cell-1").map(String::as_str), Some("dsn"));
    }

    /// The fingerprint-table branch must not fall through: that is how a mid-save move stays consistent.
    #[test]
    fn a_node_present_in_the_fingerprint_table_decides_the_answer_alone() {
        let open = stores(&["cell-1"]);
        let mut next = BTreeMap::new();
        next.insert("n1".to_string(), row_key("cell-1", "fp1"));
        next.insert("n2".to_string(), row_key("", "fp2"));
        next.insert("n3".to_string(), "bare-legacy-fp".to_string());
        next.insert("n4".to_string(), row_key("cell-9", "fp4"));

        assert_eq!(container_store_id_in("n1", &next, &open, Some("cell-1")), "cell-1");
        assert_eq!(container_store_id_in("n2", &next, &open, Some("cell-1")), "");
        assert_eq!(container_store_id_in("n3", &next, &open, Some("cell-1")), "");
        // configured-ness beats the node record: cell-9 is not an opened store, so control database.
        assert_eq!(container_store_id_in("n4", &next, &open, Some("cell-9")), "");
        // no node id at all → control database, without consulting anything.
        assert_eq!(container_store_id_in("", &next, &open, Some("cell-1")), "");
        // only an *absent* node reaches the scan fallback, and `None` is the load-time nil.
        assert_eq!(container_store_id_in("n5", &next, &open, Some("cell-1")), "cell-1");
        // `cell-0` is the fallback *name*, but it is still subject to being configured: `open` above has
        // only `cell-1`, so a blank cell resolves to cell-0 and then finds no store → control database.
        assert_eq!(container_store_id_in("n5", &next, &open, Some("")), "");
        assert_eq!(container_store_id_in("n5", &next, &open, None), "");
    }

    /// Two containers of one node must land in one database, because every cross-row query assumes it.
    #[test]
    fn containers_of_the_same_node_share_a_store_and_differ_when_the_node_moves() {
        let open = stores(&["cell-1", "cell-2"]);
        let mut before = BTreeMap::new();
        before.insert("n1".to_string(), row_key("cell-1", "fp"));
        let mut after = BTreeMap::new();
        after.insert("n1".to_string(), row_key("cell-2", "fp"));
        // the fingerprint is identical: only the encoded store moved.
        assert_eq!(container_store_id_in("n1", &before, &open, None), "cell-1");
        assert_eq!(container_store_id_in("n1", &after, &open, None), "cell-2");
        assert_eq!(row_key_store(&before["n1"]), Some("cell-1"));
        assert_eq!(row_key_store(&after["n1"]), Some("cell-2"));
    }
}
