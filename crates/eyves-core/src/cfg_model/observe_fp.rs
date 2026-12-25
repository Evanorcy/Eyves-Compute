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

//! `observe.rs`'s structs on the fingerprint side. Split off because `container.rs` is
//! already past a thousand lines, and an `impl Fp` per struct does not fit beside it (RD-6).

use crate::cfg_model::{AlertCondition, AlertConditionReading, AlertEvent, AlertRule, DDNSSettings, LBBackend, LBHealthCheck, LoadBalancer, MigrationPolicy, MigrationRecord, NotificationConfig, RDNSSettings, SMTPSettings};
use crate::fingerprint::{Fp, FpHasher};

/// `AlertCondition` on the fingerprint side (`alerts.go:36`): the 3 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 2, floatIdx 1.
impl Fp for AlertCondition {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 2 field(s), declaration order
        self.metric.fp_feed(h);
        self.operator.fp_feed(h);
        // floatIdx: 1 field(s), declaration order
        self.threshold.fp_feed(h);
    }
}

/// `AlertConditionReading` on the fingerprint side (`alerts.go:45`): the 6 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 2, floatIdx 2, boolIdx 2.
impl Fp for AlertConditionReading {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 2 field(s), declaration order
        self.metric.fp_feed(h);
        self.operator.fp_feed(h);
        // floatIdx: 2 field(s), declaration order
        self.threshold.fp_feed(h);
        self.value.fp_feed(h);
        // boolIdx: 2 field(s), declaration order
        self.known.fp_feed(h);
        self.holds.fp_feed(h);
    }
}

/// `AlertRule` on the fingerprint side (`alerts.go:55`): the 16 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 9, intIdx 2, floatIdx 1, boolIdx 2, subFields 2.
impl Fp for AlertRule {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 9 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.scope.fp_feed(h);
        self.metric.fp_feed(h);
        self.operator.fp_feed(h);
        self.severity.fp_feed(h);
        self.created_at.fp_feed(h);
        self.updated_at.fp_feed(h);
        self.condition_logic.fp_feed(h);
        // intIdx: 2 field(s), declaration order
        self.for_seconds.fp_feed(h);
        self.repeat_interval_minutes.fp_feed(h);
        // floatIdx: 1 field(s), declaration order
        self.threshold.fp_feed(h);
        // boolIdx: 2 field(s), declaration order
        self.enabled.fp_feed(h);
        self.notify.fp_feed(h);
        // subFields: 2 field(s), declaration order
        self.node_ids.fp_feed(h);
        self.conditions.fp_feed(h);
    }
}

/// `AlertEvent` on the fingerprint side (`alerts.go:82`): the 18 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 14, intIdx 1, floatIdx 2, subFields 1.
impl Fp for AlertEvent {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 14 field(s), declaration order
        self.id.fp_feed(h);
        self.rule_id.fp_feed(h);
        self.rule_name.fp_feed(h);
        self.scope.fp_feed(h);
        self.target_id.fp_feed(h);
        self.target_name.fp_feed(h);
        self.node_id.fp_feed(h);
        self.metric.fp_feed(h);
        self.severity.fp_feed(h);
        self.status.fp_feed(h);
        self.message.fp_feed(h);
        self.started_at.fp_feed(h);
        self.resolved_at.fp_feed(h);
        self.last_notified_at.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.notify_count.fp_feed(h);
        // floatIdx: 2 field(s), declaration order
        self.value.fp_feed(h);
        self.threshold.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.conditions.fp_feed(h);
    }
}

/// `LoadBalancer` on the fingerprint side (`loadbalancer.go:33`): the 13 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 9, intIdx 1, boolIdx 1, subFields 2.
impl Fp for LoadBalancer {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 9 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.node_id.fp_feed(h);
        self.bind_address.fp_feed(h);
        self.protocol.fp_feed(h);
        self.stickiness.fp_feed(h);
        self.cookie_name.fp_feed(h);
        self.created_at.fp_feed(h);
        self.updated_at.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.listen_port.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
        // subFields: 2 field(s), declaration order
        self.backends.fp_feed(h);
        self.health_check.fp_feed(h);
    }
}

/// `LBBackend` on the fingerprint side (`loadbalancer.go:11`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 2, intIdx 3.
impl Fp for LBBackend {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 2 field(s), declaration order
        self.address.fp_feed(h);
        self.network.fp_feed(h);
        // intIdx: 3 field(s), declaration order
        self.container_id.fp_feed(h);
        self.port.fp_feed(h);
        self.weight.fp_feed(h);
    }
}

/// `LBHealthCheck` on the fingerprint side (`loadbalancer.go:21`): the 7 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 2, intIdx 5.
impl Fp for LBHealthCheck {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 2 field(s), declaration order
        self.protocol.fp_feed(h);
        self.path.fp_feed(h);
        // intIdx: 5 field(s), declaration order
        self.expect_status.fp_feed(h);
        self.interval_sec.fp_feed(h);
        self.timeout_sec.fp_feed(h);
        self.rise.fp_feed(h);
        self.fall.fp_feed(h);
    }
}

/// `NotificationConfig` on the fingerprint side (`config.go:2071`): the 11 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 8, intIdx 1, boolIdx 2.
impl Fp for NotificationConfig {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 8 field(s), declaration order
        self.min_severity.fp_feed(h);
        self.webhook_url.fp_feed(h);
        self.webhook_secret.fp_feed(h);
        self.smtp_server.fp_feed(h);
        self.smtp_user.fp_feed(h);
        self.smtp_password.fp_feed(h);
        self.smtp_from.fp_feed(h);
        self.smtp_to.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.smtp_port.fp_feed(h);
        // boolIdx: 2 field(s), declaration order
        self.security_alerts_enabled.fp_feed(h);
        self.smtp_enabled.fp_feed(h);
    }
}

/// `SMTPSettings` on the fingerprint side (`config.go:1965`): the 7 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 5, intIdx 1, boolIdx 1.
impl Fp for SMTPSettings {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 5 field(s), declaration order
        self.host.fp_feed(h);
        self.username.fp_feed(h);
        self.password.fp_feed(h);
        self.from.fp_feed(h);
        self.tls_mode.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.port.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}

/// `DDNSSettings` on the fingerprint side (`config.go:1979`): the 6 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 5, boolIdx 1.
impl Fp for DDNSSettings {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 5 field(s), declaration order
        self.provider.fp_feed(h);
        self.zone.fp_feed(h);
        self.api_token.fp_feed(h);
        self.record_template.fp_feed(h);
        self.auth_header.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}

/// `RDNSSettings` on the fingerprint side (`config.go:2008`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 2, intIdx 1, boolIdx 1, subFields 1.
impl Fp for RDNSSettings {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 2 field(s), declaration order
        self.api_base.fp_feed(h);
        self.api_token.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.ttl.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.zones.fp_feed(h);
    }
}

/// `MigrationPolicy` on the fingerprint side (`migration_policy.go:16`): the 9 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// intIdx 4, floatIdx 1, boolIdx 4.
impl Fp for MigrationPolicy {
    fn fp_feed(&self, h: &mut FpHasher) {
        // intIdx: 4 field(s), declaration order
        self.failover_seconds.fp_feed(h);
        self.migrate_back_seconds.fp_feed(h);
        self.cooldown_seconds.fp_feed(h);
        self.max_per_hour.fp_feed(h);
        // floatIdx: 1 field(s), declaration order
        self.rebalance_load_per_cpu.fp_feed(h);
        // boolIdx: 4 field(s), declaration order
        self.enabled.fp_feed(h);
        self.execute.fp_feed(h);
        self.acknowledged.fp_feed(h);
        self.takeover_running.fp_feed(h);
    }
}

/// `MigrationRecord` on the fingerprint side (`migration_policy.go:129`): the 19 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 17, intIdx 1, boolIdx 1.
impl Fp for MigrationRecord {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 17 field(s), declaration order
        self.id.fp_feed(h);
        self.kind.fp_feed(h);
        self.status.fp_feed(h);
        self.container_name.fp_feed(h);
        self.from_node_id.fp_feed(h);
        self.from_node_name.fp_feed(h);
        self.to_node_id.fp_feed(h);
        self.to_node_name.fp_feed(h);
        self.origin_node_id.fp_feed(h);
        self.origin_node_name.fp_feed(h);
        self.reason.fp_feed(h);
        self.note.fp_feed(h);
        self.created_at.fp_feed(h);
        self.updated_at.fp_feed(h);
        self.executed_at.fp_feed(h);
        self.agent_task_id.fp_feed(h);
        self.error.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.container_id.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.auto.fp_feed(h);
    }
}
