// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The same structs on the fingerprint side: `store_fingerprint.go`'s FNV-1a feed, which is what
// decides whether `diffMeta` (`store_meta.go:369`) rewrites a row at all. Group order by
// `reflect.Kind` — *not* the declaration order `write_json` in `<group>.rs` uses, which is why
// the two halves are separate files answering separate fixtures.
//
// Differential fixture: crates/eyves-core/tests/cfg_fingerprint.csv, recorded by
// refbackend/internal/config/rustoracle_fingerprint_test.go. See NOTICE.

//! `audit.rs`'s structs on the fingerprint side. Split off because `container.rs` is
//! already past a thousand lines, and an `impl Fp` per struct does not fit beside it (RD-6).

use crate::cfg_model::{AuditLog, PolicyCondition, PolicyRule, PolicyTriggerRecord, Recipe, SavedLoginLog, SavedTask};
use crate::fingerprint::{Fp, FpHasher};

/// `AuditLog` on the fingerprint side (`config.go:114`): the 11 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 10, subFields 1.
impl Fp for AuditLog {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 10 field(s), declaration order
        self.time.fp_feed(h);
        self.action.fp_feed(h);
        self.target.fp_feed(h);
        self.detail.fp_feed(h);
        self.user.fp_feed(h);
        self.ip.fp_feed(h);
        self.user_agent.fp_feed(h);
        self.error.fp_feed(h);
        self.prev_hash.fp_feed(h);
        self.hash.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.success.fp_feed(h);
    }
}

/// `SavedTask` on the fingerprint side (`config.go:85`): the 13 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 12, intIdx 1.
impl Fp for SavedTask {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 12 field(s), declaration order
        self.id.fp_feed(h);
        self.type_.fp_feed(h);
        self.container_name.fp_feed(h);
        self.status.fp_feed(h);
        self.error.fp_feed(h);
        self.created_at.fp_feed(h);
        self.template_id.fp_feed(h);
        self.config.fp_feed(h);
        self.user.fp_feed(h);
        self.ip.fp_feed(h);
        self.user_agent.fp_feed(h);
        self.node_id.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.container_id.fp_feed(h);
    }
}

/// `SavedLoginLog` on the fingerprint side (`config.go:105`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, boolIdx 1.
impl Fp for SavedLoginLog {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.time.fp_feed(h);
        self.username.fp_feed(h);
        self.ip.fp_feed(h);
        self.user_agent.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.success.fp_feed(h);
    }
}

/// `PolicyCondition` on the fingerprint side (`policy.go:13`): the 3 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 2, floatIdx 1.
impl Fp for PolicyCondition {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 2 field(s), declaration order
        self.metric.fp_feed(h);
        self.operator.fp_feed(h);
        // floatIdx: 1 field(s), declaration order
        self.threshold.fp_feed(h);
    }
}

/// `PolicyRule` on the fingerprint side (`policy.go:22`): the 21 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 8, intIdx 8, floatIdx 2, boolIdx 1, subFields 2.
impl Fp for PolicyRule {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 8 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.metric.fp_feed(h);
        self.operator.fp_feed(h);
        self.action.fp_feed(h);
        self.target_scope.fp_feed(h);
        self.created_at.fp_feed(h);
        self.last_triggered.fp_feed(h);
        // intIdx: 8 field(s), declaration order
        self.adjust_ram_mb.fp_feed(h);
        self.adjust_bw_mbps.fp_feed(h);
        self.duration_minutes.fp_feed(h);
        self.throttle_cpu_percent.fp_feed(h);
        self.throttle_bw_mbps.fp_feed(h);
        self.throttle_hold_minutes.fp_feed(h);
        self.cooldown_minutes.fp_feed(h);
        self.triggered_count.fp_feed(h);
        // floatIdx: 2 field(s), declaration order
        self.threshold.fp_feed(h);
        self.adjust_vcpu.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
        // subFields: 2 field(s), declaration order
        self.conditions.fp_feed(h);
        self.node_ids.fp_feed(h);
    }
}

/// `PolicyTriggerRecord` on the fingerprint side (`policy.go:57`): the 8 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 7, floatIdx 1.
impl Fp for PolicyTriggerRecord {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 7 field(s), declaration order
        self.time.fp_feed(h);
        self.rule_id.fp_feed(h);
        self.rule_name.fp_feed(h);
        self.container.fp_feed(h);
        self.metric.fp_feed(h);
        self.action.fp_feed(h);
        self.detail.fp_feed(h);
        // floatIdx: 1 field(s), declaration order
        self.value.fp_feed(h);
    }
}

/// `Recipe` on the fingerprint side (`config.go:344`): the 9 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 9.
impl Fp for Recipe {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 9 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.description.fp_feed(h);
        self.script.fp_feed(h);
        self.owner_id.fp_feed(h);
        self.owner_type.fp_feed(h);
        self.scope.fp_feed(h);
        self.created_at.fp_feed(h);
        self.updated_at.fp_feed(h);
    }
}
