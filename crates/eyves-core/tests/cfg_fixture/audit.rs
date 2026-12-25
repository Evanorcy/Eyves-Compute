// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// Fixture builders behind crates/eyves-core/tests/cfg_model.csv. The same shapes the Go
// oracle builds in refbackend/internal/config/rustoracle_model_build_*.go, from the same
// baked literals. One table used to emit both halves, which is what made the pair trustworthy; since
// the generator is gone the agreement is proved from the other side instead — the Go oracle's
// answers are replayed against these constructors, and `tools/oracles/cfgschema` checks the
// declarations.

//! `audit.rs`'s structs in every shape that needs a named constructor.

use eyves_core::cfg_model::*;


/// `AuditLog` as `cfg_model.csv`'s `empty` row describes it (`config.go:114`).
pub fn empty_audit_log() -> AuditLog {
    AuditLog {
        success: Some(Box::new(false)),
        ..Default::default()
    }
}

/// `AuditLog` as `cfg_model.csv`'s `full` row describes it (`config.go:114`).
pub fn full_audit_log() -> AuditLog {
    AuditLog {
        time: "time\x7f\x01<>&\"\\\té\n".to_string(),
        action: "action\x7f\x01<>&\"\\\té\n".to_string(),
        target: "target\x7f\x01<>&\"\\\té\n".to_string(),
        detail: "detail\x7f\x01<>&\"\\\té\n".to_string(),
        user: "user\x7f\x01<>&\"\\\té\n".to_string(),
        ip: "ip\x7f\x01<>&\"\\\té\n".to_string(),
        user_agent: "user_agent\x7f\x01<>&\"\\\té\n".to_string(),
        success: Some(Box::new(true)),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        prev_hash: "prev_hash\x7f\x01<>&\"\\\té\n".to_string(),
        hash: "hash\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `AuditLog` as `cfg_model.csv`'s `omit` row describes it (`config.go:114`).
pub fn omit_audit_log() -> AuditLog {
    AuditLog {
        ip: "ip\x7f\x01<>&\"\\\té\n".to_string(),
        user_agent: "user_agent\x7f\x01<>&\"\\\té\n".to_string(),
        success: Some(Box::new(true)),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        prev_hash: "prev_hash\x7f\x01<>&\"\\\té\n".to_string(),
        hash: "hash\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `AuditLog` as `cfg_model.csv`'s `lit` row describes it (`config.go:114`).
pub fn lit_audit_log() -> AuditLog {
    AuditLog {
        time: "time\x7f\x01<>&\"\\\té\n".to_string(),
        action: "action\x7f\x01<>&\"\\\té\n".to_string(),
        target: "target\x7f\x01<>&\"\\\té\n".to_string(),
        detail: "detail\x7f\x01<>&\"\\\té\n".to_string(),
        user: "user\x7f\x01<>&\"\\\té\n".to_string(),
        ip: "ip\x7f\x01<>&\"\\\té\n".to_string(),
        user_agent: "user_agent\x7f\x01<>&\"\\\té\n".to_string(),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        prev_hash: "prev_hash\x7f\x01<>&\"\\\té\n".to_string(),
        hash: "hash\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SavedTask` as `cfg_model.csv`'s `empty` row describes it (`config.go:85`).
pub fn empty_saved_task() -> SavedTask {
    SavedTask::default()
}

/// `SavedTask` as `cfg_model.csv`'s `full` row describes it (`config.go:85`).
pub fn full_saved_task() -> SavedTask {
    SavedTask {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        type_: "type\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: 9,
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        template_id: "template_id\x7f\x01<>&\"\\\té\n".to_string(),
        config: "config\x7f\x01<>&\"\\\té\n".to_string(),
        user: "user\x7f\x01<>&\"\\\té\n".to_string(),
        ip: "ip\x7f\x01<>&\"\\\té\n".to_string(),
        user_agent: "user_agent\x7f\x01<>&\"\\\té\n".to_string(),
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SavedTask` as `cfg_model.csv`'s `omit` row describes it (`config.go:85`).
pub fn omit_saved_task() -> SavedTask {
    SavedTask {
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        template_id: "template_id\x7f\x01<>&\"\\\té\n".to_string(),
        config: "config\x7f\x01<>&\"\\\té\n".to_string(),
        user: "user\x7f\x01<>&\"\\\té\n".to_string(),
        ip: "ip\x7f\x01<>&\"\\\té\n".to_string(),
        user_agent: "user_agent\x7f\x01<>&\"\\\té\n".to_string(),
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SavedTask` as `cfg_model.csv`'s `lit` row describes it (`config.go:85`).
pub fn lit_saved_task() -> SavedTask {
    SavedTask {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        type_: "type\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: 9,
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        template_id: "template_id\x7f\x01<>&\"\\\té\n".to_string(),
        config: "config\x7f\x01<>&\"\\\té\n".to_string(),
        user: "user\x7f\x01<>&\"\\\té\n".to_string(),
        ip: "ip\x7f\x01<>&\"\\\té\n".to_string(),
        user_agent: "user_agent\x7f\x01<>&\"\\\té\n".to_string(),
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SavedLoginLog` as `cfg_model.csv`'s `empty` row describes it (`config.go:105`).
pub fn empty_saved_login_log() -> SavedLoginLog {
    SavedLoginLog::default()
}

/// `SavedLoginLog` as `cfg_model.csv`'s `full` row describes it (`config.go:105`).
pub fn full_saved_login_log() -> SavedLoginLog {
    SavedLoginLog {
        time: "time\x7f\x01<>&\"\\\té\n".to_string(),
        username: "username\x7f\x01<>&\"\\\té\n".to_string(),
        ip: "ip\x7f\x01<>&\"\\\té\n".to_string(),
        user_agent: "user_agent\x7f\x01<>&\"\\\té\n".to_string(),
        success: true,
        ..Default::default()
    }
}

/// `SavedLoginLog` as `cfg_model.csv`'s `omit` row describes it (`config.go:105`).
pub fn omit_saved_login_log() -> SavedLoginLog {
    SavedLoginLog::default()
}

/// `SavedLoginLog` as `cfg_model.csv`'s `lit` row describes it (`config.go:105`).
pub fn lit_saved_login_log() -> SavedLoginLog {
    SavedLoginLog {
        time: "time\x7f\x01<>&\"\\\té\n".to_string(),
        username: "username\x7f\x01<>&\"\\\té\n".to_string(),
        ip: "ip\x7f\x01<>&\"\\\té\n".to_string(),
        user_agent: "user_agent\x7f\x01<>&\"\\\té\n".to_string(),
        success: true,
        ..Default::default()
    }
}

/// `PolicyCondition` as `cfg_model.csv`'s `empty` row describes it (`policy.go:13`).
pub fn empty_policy_condition() -> PolicyCondition {
    PolicyCondition::default()
}

/// `PolicyCondition` as `cfg_model.csv`'s `full` row describes it (`policy.go:13`).
pub fn full_policy_condition() -> PolicyCondition {
    PolicyCondition {
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        operator: "operator\x7f\x01<>&\"\\\té\n".to_string(),
        threshold: -0.0,
        ..Default::default()
    }
}

/// `PolicyCondition` as `cfg_model.csv`'s `omit` row describes it (`policy.go:13`).
pub fn omit_policy_condition() -> PolicyCondition {
    PolicyCondition::default()
}

/// `PolicyCondition` as `cfg_model.csv`'s `lit` row describes it (`policy.go:13`).
pub fn lit_policy_condition() -> PolicyCondition {
    PolicyCondition {
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        operator: "operator\x7f\x01<>&\"\\\té\n".to_string(),
        threshold: -0.0,
        ..Default::default()
    }
}

/// `PolicyRule` as `cfg_model.csv`'s `empty` row describes it (`policy.go:22`).
pub fn empty_policy_rule() -> PolicyRule {
    PolicyRule {
        conditions: Some(Vec::new()),
        node_ids: Some(Vec::new()),
        ..Default::default()
    }
}

/// `PolicyRule` as `cfg_model.csv`'s `full` row describes it (`policy.go:22`).
pub fn full_policy_rule() -> PolicyRule {
    PolicyRule {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: false,
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        operator: "operator\x7f\x01<>&\"\\\té\n".to_string(),
        threshold: -1.25,
        conditions: Some(vec![super::audit::full_policy_condition(), super::audit::full_policy_condition(), super::audit::full_policy_condition()]),
        node_ids: Some(vec!["node_ids\x7f\x01<>&\"\\\té\n".to_string(), "node_ids2\x7f\x01<>&\"\\\té\n".to_string(), "node_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        action: "action\x7f\x01<>&\"\\\té\n".to_string(),
        adjust_vcpu: -1.25,
        adjust_ram_mb: 17,
        adjust_bw_mbps: -12,
        duration_minutes: 19,
        throttle_cpu_percent: 20,
        throttle_bw_mbps: 21,
        throttle_hold_minutes: -16,
        cooldown_minutes: 23,
        target_scope: "target_scope\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_triggered: "last_triggered\x7f\x01<>&\"\\\té\n".to_string(),
        triggered_count: 27,
        ..Default::default()
    }
}

/// `PolicyRule` as `cfg_model.csv`'s `omit` row describes it (`policy.go:22`).
pub fn omit_policy_rule() -> PolicyRule {
    PolicyRule {
        conditions: Some(vec![super::audit::full_policy_condition(), super::audit::full_policy_condition(), super::audit::full_policy_condition()]),
        node_ids: Some(vec!["node_ids\x7f\x01<>&\"\\\té\n".to_string(), "node_ids2\x7f\x01<>&\"\\\té\n".to_string(), "node_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        adjust_vcpu: -1.25,
        adjust_ram_mb: 17,
        adjust_bw_mbps: -12,
        duration_minutes: 19,
        throttle_cpu_percent: 20,
        throttle_bw_mbps: 21,
        throttle_hold_minutes: -16,
        cooldown_minutes: 23,
        last_triggered: "last_triggered\x7f\x01<>&\"\\\té\n".to_string(),
        triggered_count: 27,
        ..Default::default()
    }
}

/// `PolicyRule` as `cfg_model.csv`'s `lit` row describes it (`policy.go:22`).
pub fn lit_policy_rule() -> PolicyRule {
    PolicyRule {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: false,
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        operator: "operator\x7f\x01<>&\"\\\té\n".to_string(),
        threshold: -1.25,
        action: "action\x7f\x01<>&\"\\\té\n".to_string(),
        adjust_vcpu: -1.25,
        adjust_ram_mb: 17,
        adjust_bw_mbps: -12,
        duration_minutes: 19,
        throttle_cpu_percent: 20,
        throttle_bw_mbps: 21,
        throttle_hold_minutes: -16,
        cooldown_minutes: 23,
        target_scope: "target_scope\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_triggered: "last_triggered\x7f\x01<>&\"\\\té\n".to_string(),
        triggered_count: 27,
        ..Default::default()
    }
}

/// `PolicyTriggerRecord` as `cfg_model.csv`'s `empty` row describes it (`policy.go:57`).
pub fn empty_policy_trigger_record() -> PolicyTriggerRecord {
    PolicyTriggerRecord::default()
}

/// `PolicyTriggerRecord` as `cfg_model.csv`'s `full` row describes it (`policy.go:57`).
pub fn full_policy_trigger_record() -> PolicyTriggerRecord {
    PolicyTriggerRecord {
        time: "time\x7f\x01<>&\"\\\té\n".to_string(),
        rule_id: "rule_id\x7f\x01<>&\"\\\té\n".to_string(),
        rule_name: "rule_name\x7f\x01<>&\"\\\té\n".to_string(),
        container: "container\x7f\x01<>&\"\\\té\n".to_string(),
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        value: -1.25,
        action: "action\x7f\x01<>&\"\\\té\n".to_string(),
        detail: "detail\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PolicyTriggerRecord` as `cfg_model.csv`'s `omit` row describes it (`policy.go:57`).
pub fn omit_policy_trigger_record() -> PolicyTriggerRecord {
    PolicyTriggerRecord::default()
}

/// `PolicyTriggerRecord` as `cfg_model.csv`'s `lit` row describes it (`policy.go:57`).
pub fn lit_policy_trigger_record() -> PolicyTriggerRecord {
    PolicyTriggerRecord {
        time: "time\x7f\x01<>&\"\\\té\n".to_string(),
        rule_id: "rule_id\x7f\x01<>&\"\\\té\n".to_string(),
        rule_name: "rule_name\x7f\x01<>&\"\\\té\n".to_string(),
        container: "container\x7f\x01<>&\"\\\té\n".to_string(),
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        value: -1.25,
        action: "action\x7f\x01<>&\"\\\té\n".to_string(),
        detail: "detail\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Recipe` as `cfg_model.csv`'s `empty` row describes it (`config.go:344`).
pub fn empty_recipe() -> Recipe {
    Recipe::default()
}

/// `Recipe` as `cfg_model.csv`'s `full` row describes it (`config.go:344`).
pub fn full_recipe() -> Recipe {
    Recipe {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        script: "script\x7f\x01<>&\"\\\té\n".to_string(),
        owner_id: "owner_id\x7f\x01<>&\"\\\té\n".to_string(),
        owner_type: "owner_type\x7f\x01<>&\"\\\té\n".to_string(),
        scope: "scope\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Recipe` as `cfg_model.csv`'s `omit` row describes it (`config.go:344`).
pub fn omit_recipe() -> Recipe {
    Recipe::default()
}

/// `Recipe` as `cfg_model.csv`'s `lit` row describes it (`config.go:344`).
pub fn lit_recipe() -> Recipe {
    Recipe {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        script: "script\x7f\x01<>&\"\\\té\n".to_string(),
        owner_id: "owner_id\x7f\x01<>&\"\\\té\n".to_string(),
        owner_type: "owner_type\x7f\x01<>&\"\\\té\n".to_string(),
        scope: "scope\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}
