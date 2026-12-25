// SPDX-License-Identifier: Apache-2.0
//
// Ports the accumulator half of EyvesCloud v3.6.37+db49fdb `backend/internal/config/store_batch.go`
// (Apache-2.0). See NOTICE.

//! `store_batch.go`: merging heartbeat writes into one transaction.
//!
//! This is the mechanism behind the "100w containers" requirement, and it is deliberately *only* the
//! bookkeeping: which row identities are waiting, how many there are, and when a burst must be flushed
//! early. Resolving an identity into a row value (`deferredIDs.resolve`) needs `Node`/`Container` and the
//! global index, so it is RS-04b-2 (RD-23); the ticker, the goroutine and the actual `saveConfigToDB` call
//! are RS-19.
//!
//! **What is being deferred is a name, not a value.** Go's comment at store_batch.go:19-21 gives the
//! reason, and it is the reason the port keeps it: the row is re-read from memory *inside the write lock*
//! at commit time. If the batch held a snapshot of the struct, a heartbeat that arrived while a save was in
//! flight would be written back as the older value and the newer one lost. Declaring only the id means a
//! row can be changed any number of times inside one window and exactly one write — the latest state —
//! reaches the database.
//!
//! **Deletion is out of scope on purpose** (store_batch.go:29-31): removing a row needs the *old* value to
//! clean up dependent rows, and by the time a deferred batch commits that value may be gone. So deletes
//! keep going through the synchronous path, and `resolve` skips identities that no longer exist rather than
//! inventing a tombstone. A port that "optimized" this by batching deletes would corrupt dependent-row
//! cleanup silently.
//!
//! # What is ported and what is not
//!
//! | Go | here | note |
//! |---|---|---|
//! | `DirtyIDs` | [`DirtyIds`] | unchanged: two id lists |
//! | `deferredIDs` | [`DeferredIds`] | `map[k]struct{}` → `BTreeSet`, so iteration is stable (Go's is random; only the set matters) |
//! | `deferredSaver.add` | [`DeferredSaver::add`] | returns the 背压 decision instead of pushing to a channel |
//! | `deferredSaver.signal` | *caller* | Go's `select { case wake <- struct{}{}: default: }` is exactly `tokio::sync::Notify::notify_one` (one stored permit) — RS-09 wires it |
//! | `deferredSaver.take` / `mergeBack` | [`DeferredSaver::take`] / [`DeferredSaver::merge_back`] | unchanged, including "a newer declaration wins" |
//! | `StartDeferredSaver` idempotence | [`DeferredSaver::begin`] | the `started` flag only; no task is spawned here |
//! | `FlushDeferredSaves`, `resolve` | RS-04b-2 / RS-19 | needs domain rows and a live database |
//!
//! There is no `Mutex` in this file, which is a difference worth stating: Go needs `deferredSaves.mu`
//! because one global map is reachable from every request goroutine, and the *order* of locks
//! (`AppConfigMu` → `deferredSaves.mu`) is a documented invariant. Here the type is owned, so sharing it
//! across threads requires the owner to put it behind a lock, and that lock is what RS-19's writer will
//! hold. Making the guard explicit at the owner rather than implicit inside the value keeps this crate free
//! of any runtime dependency and keeps the state machine testable single-threaded.

use std::collections::BTreeSet;

/// `deferredFlushInterval` (store_batch.go:32): the merge window.
///
/// Carried as a plain constant in milliseconds because this crate must not depend on a timer: the owner
/// (RS-19) converts it to `tokio::time::interval`. 250ms is upstream's own trade — one fsync per 250ms of
/// heartbeats instead of one per node per 10s, at the cost of losing at most one window on a crash.
pub const DEFERRED_FLUSH_INTERVAL_MS: u64 = 250;

/// `deferredMaxRows` (store_batch.go:35): rows at which a burst is flushed immediately.
pub const DEFERRED_MAX_ROWS: usize = 4000;

/// `DirtyIDs` (store_batch.go:44-47): the declaration that some rows changed, by primary key only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirtyIds {
    /// Node ids (`nodes.id` is text).
    pub nodes: Vec<String>,
    /// Container ids (`containers.id` is `BIGINT`).
    pub containers: Vec<i64>,
}

impl DirtyIds {
    /// `DirtyIDs.empty` (store_batch.go:49): nothing declared, nothing to merge.
    pub fn empty(&self) -> bool {
        self.nodes.is_empty() && self.containers.is_empty()
    }
}

/// `deferredIDs` (store_batch.go:52-81): the accumulating identities, deduplicated by primary key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeferredIds {
    nodes: BTreeSet<String>,
    conts: BTreeSet<i64>,
}

impl DeferredIds {
    /// `newDeferredIDs` (store_batch.go:57-59).
    pub fn new() -> Self {
        Self::default()
    }

    /// `deferredIDs.rows` (store_batch.go:61): the size of the pending transaction, counted as rows across
    /// both tables — which is what `deferredMaxRows` is compared against, not the number of declarations.
    pub fn rows(&self) -> usize {
        self.nodes.len() + self.conts.len()
    }

    /// `deferredIDs.addNodes` (store_batch.go:63-70): blank ids are dropped, not stored.
    ///
    /// The guard matters because a node whose `CellID`/`ID` was never filled in would otherwise occupy a
    /// slot in every window forever and count towards the flush threshold.
    pub fn add_nodes(&mut self, ids: &[String]) {
        for id in ids {
            if !id.is_empty() {
                self.nodes.insert(id.clone());
            }
        }
    }

    /// `deferredIDs.addContainers` (store_batch.go:71-81): unlike nodes, every id is accepted — `0` is a
    /// legitimate container id in Go's `int` domain, so there is nothing to filter.
    pub fn add_containers(&mut self, ids: &[i64]) {
        self.conts.extend(ids.iter().copied());
    }

    /// The pending node ids, in sorted order (Go's map order is random and unread by callers).
    pub fn nodes(&self) -> impl Iterator<Item = &str> {
        self.nodes.iter().map(String::as_str)
    }

    /// The pending container ids.
    pub fn containers(&self) -> impl Iterator<Item = i64> + '_ {
        self.conts.iter().copied()
    }
}

/// `deferredSaver` (store_batch.go:103-163): the window's worth of declarations.
#[derive(Debug)]
pub struct DeferredSaver {
    pending: DeferredIds,
    started: bool,
    max_rows: usize,
}

impl DeferredSaver {
    /// A saver with upstream's [`DEFERRED_MAX_ROWS`].
    ///
    /// There is intentionally no `Default`: a zero-valued `max_rows` would make `rows() >= max_rows` true
    /// for *every* declaration, i.e. a burst limit of "flush constantly", and that is the kind of silent
    /// misconfiguration a compile-time choice should refuse rather than allow.
    pub fn new() -> Self {
        Self {
            pending: DeferredIds::new(),
            started: false,
            max_rows: DEFERRED_MAX_ROWS,
        }
    }

    /// The same, with an explicit burst limit — a seam for the unit tests, not for production tuning.
    pub fn with_max_rows(mut self, max_rows: usize) -> Self {
        self.max_rows = max_rows;
        self
    }

    /// Rows currently waiting.
    pub fn rows(&self) -> usize {
        self.pending.rows()
    }

    /// The identities waiting, without consuming them.
    ///
    /// The Go equivalent reads `sv.pending` directly because the harness lives in the same package; a
    /// Rust caller cannot, and the flush path (RS-19) needs to log or snapshot a batch before taking it.
    pub fn pending(&self) -> &DeferredIds {
        &self.pending
    }

    /// `deferredSaver.add` (store_batch.go:114-127).
    ///
    /// Returns whether the caller must wake the flusher now — Go computes `full` inside the lock and sends
    /// on `wake` *after* releasing it, which is why the answer comes back as a `bool` rather than as a
    /// callback here. Two consequences are preserved:
    ///
    /// * an empty declaration returns `false` without touching the accumulator (a heartbeat that changed
    ///   nothing must not extend or fill a window);
    /// * once the accumulator is at or above the limit, *every* later add returns `true` again — Go does
    ///   the same, and it is harmless only because the channel holds one token. The RS-09 wiring must keep
    ///   that property (`notify_one` stores a single permit; a bounded mpsc with `try_send` also does).
    pub fn add(&mut self, ids: &DirtyIds) -> bool {
        if ids.empty() {
            return false;
        }
        self.pending.add_nodes(&ids.nodes);
        self.pending.add_containers(&ids.containers);
        self.pending.rows() >= self.max_rows
    }

    /// `deferredSaver.take` (store_batch.go:136-146): swap the window out for an empty one.
    ///
    /// The swap is what makes a failed commit safe to merge back: the batch is now owned by the committer,
    /// and any heartbeat arriving during the commit lands in the *new* window instead of being lost.
    pub fn take(&mut self) -> DeferredIds {
        std::mem::replace(&mut self.pending, DeferredIds::new())
    }

    /// `deferredSaver.mergeBack` (store_batch.go:147-163): put a failed batch back without dropping a change.
    ///
    /// Only identities that are *not already* pending are re-added: Go spells this `if _, ok := pending[id];
    /// !ok`, and `BTreeSet::extend` has the same "incumbent wins" rule. Go's comment explains why the
    /// priority is a non-issue either way: values are re-read at commit time, so one declaration per row is
    /// enough whoever arrived first — the set, not the order, is the contract.
    pub fn merge_back(&mut self, cur: DeferredIds) {
        self.pending.nodes.extend(cur.nodes);
        self.pending.conts.extend(cur.conts);
    }

    /// The `started` half of `StartDeferredSaver` (store_batch.go:189-211): returns `true` for the call that
    /// must actually launch the background window, `false` for every later one.
    ///
    /// Go guards the flag with the same mutex as `pending`; here it is one field of the owned type, so the
    /// caller's lock covers both, and spawning a second ticker would mean two flushers racing to `take` the
    /// same window (correct but wasteful) — which is exactly what the flag exists to prevent.
    pub fn begin(&mut self) -> bool {
        if self.started {
            return false;
        }
        self.started = true;
        true
    }

    /// Whether the background window was already launched.
    pub fn started(&self) -> bool {
        self.started
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| (*s).to_string()).collect()
    }

    /// Deduplication is the whole point of the window: 30k nodes × 10s must become one transaction, and
    /// repeated declarations of the same row must not grow it.
    #[test]
    fn declarations_deduplicate_by_primary_key() {
        let mut acc = DeferredIds::new();
        acc.add_nodes(&nodes(&["n1", "n1", "n2"]));
        acc.add_containers(&[7, 7, 7, 8]);
        assert_eq!(acc.rows(), 4, "n1,n2 + 7,8");
        assert_eq!(acc.nodes().collect::<Vec<_>>(), vec!["n1", "n2"]);
        assert_eq!(acc.containers().collect::<Vec<_>>(), vec![7, 8]);
    }

    /// The blank-id guard is asymmetric on purpose: containers accept 0, nodes reject "".
    #[test]
    fn a_blank_node_id_is_not_a_row_but_container_zero_is() {
        let mut acc = DeferredIds::new();
        acc.add_nodes(&nodes(&["", "n1"]));
        assert_eq!(acc.rows(), 1, "空 node id 不得进窗口");
        acc.add_containers(&[0]);
        assert_eq!(acc.rows(), 2, "0 是合法的容器主键");
    }

    /// `add` must not perturb the accumulator for an empty declaration — and must not ask for a flush.
    #[test]
    fn an_empty_declaration_is_a_no_op() {
        let mut saver = DeferredSaver::new().with_max_rows(1);
        assert!(!saver.add(&DirtyIds::default()), "无事不得触发背压");
        assert_eq!(saver.rows(), 0);
        // a declaration that only carries blank node ids is *not* empty to `DirtyIDs.empty` — it reaches the
        // accumulator, where `addNodes` drops it, so the window stays at zero rows.
        let only_blank = DirtyIds {
            nodes: vec![String::new()],
            containers: Vec::new(),
        };
        assert!(!only_blank.empty(), "DirtyIDs.empty 只看列表长度，不看内容");
        assert!(
            !saver.add(&only_blank),
            "背压按合并后的行数判定：空 id 被丢弃后窗口仍是 0 行"
        );
        assert_eq!(saver.rows(), 0);
    }

    /// The burst limit is `>=`, checked on the merged size — so a single add can cross it, and once crossed
    /// it stays crossed until the window is taken.
    #[test]
    fn the_burst_limit_signals_from_the_moment_it_is_reached() {
        let mut saver = DeferredSaver::new().with_max_rows(3);
        assert!(!saver.add(&DirtyIds {
            nodes: nodes(&["a", "b"]),
            containers: Vec::new(),
        }));
        assert!(saver.add(&DirtyIds {
            nodes: nodes(&["c"]),
            containers: Vec::new(),
        }));
        // a duplicate declaration still re-signals, exactly like Go: the wake channel holds one token, so a
        // repeated signal is free — but a port that "improved" this to edge-triggered would never flush a
        // burst that arrives while the flusher is busy.
        assert!(saver.add(&DirtyIds {
            nodes: nodes(&["c"]),
            containers: Vec::new(),
        }));
        let batch = saver.take();
        assert_eq!(batch.rows(), 3);
        assert_eq!(saver.rows(), 0, "take 必须换出空窗口");
        assert!(!saver.add(&DirtyIds {
            nodes: nodes(&["c"]),
            containers: Vec::new(),
        }));
    }

    /// `take` + `merge_back` is the failure path: a rolled-back commit must not lose the batch, and must not
    /// resurrect a row that a *newer* declaration already dropped.
    #[test]
    fn a_failed_batch_goes_back_without_dropping_a_newer_declaration() {
        let mut saver = DeferredSaver::new();
        saver.add(&DirtyIds {
            nodes: nodes(&["old"]),
            containers: vec![1],
        });
        let batch = saver.take();
        // while the commit was in flight, a newer heartbeat declared other rows
        saver.add(&DirtyIds {
            nodes: nodes(&["new"]),
            containers: vec![2],
        });
        saver.merge_back(batch);
        assert_eq!(
            saver
                .pending
                .nodes
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            vec!["new", "old"],
            "并回取并集，且集合自带字典序"
        );
        assert_eq!(saver.pending.containers().collect::<Vec<_>>(), vec![1, 2]);
        assert_eq!(saver.rows(), 4, "并回不是覆盖，而是取并集");

        // merging the same batch twice changes nothing (the set is the contract, not the count)
        let again = saver.take();
        saver.merge_back(again.clone());
        saver.merge_back(again);
        assert_eq!(saver.rows(), 4);
    }

    /// Two flushers would race on `take`; the `started` flag is what keeps `StartDeferredSaver` idempotent.
    #[test]
    fn only_the_first_begin_launches_the_window() {
        let mut saver = DeferredSaver::new();
        assert!(!saver.started());
        assert!(saver.begin(), "第一次调用必须真的启动后台窗口");
        assert!(saver.started());
        assert!(!saver.begin(), "重复调用不得产生第二个 goroutine");
    }

    /// The shipped defaults are upstream's numbers, and they are load-bearing for the fsync budget.
    #[test]
    fn upstream_constants_survive() {
        assert_eq!(DEFERRED_FLUSH_INTERVAL_MS, 250);
        assert_eq!(DEFERRED_MAX_ROWS, 4000);
        let saver = DeferredSaver::new();
        assert_eq!(saver.max_rows, DEFERRED_MAX_ROWS);
        assert_eq!(saver.rows(), 0);
        assert!(!saver.started());
    }
}
