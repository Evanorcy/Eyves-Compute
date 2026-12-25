// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The projection half of crates/eyves-core/tests/cfg_fingerprint.csv: build the value
// `modelBuild(name, op)` builds on the Go side and hand one field of it — or the whole
// struct, path `-` — to `eyves_core::fingerprint`.
//
// A projection row is not a smaller version of the root row. FNV-1a cannot be subtracted,
// so when a root hash differs the root row says only *that*; the per-field rows say *where*
// by being unchanged in every subtree the port feeds correctly. Every field is projectable,
// including the `json:"-"` ones, because `buildFPPlan` filters nothing by tag
// (`store_fingerprint.go:63-70`).

use eyves_core::cfg_model::*;
use eyves_core::fingerprint::fingerprint;

use super::audit::*;

/// `AuditLog` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_audit_log(value: &AuditLog, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Time" => fingerprint(&value.time),
        "Action" => fingerprint(&value.action),
        "Target" => fingerprint(&value.target),
        "Detail" => fingerprint(&value.detail),
        "User" => fingerprint(&value.user),
        "IP" => fingerprint(&value.ip),
        "UserAgent" => fingerprint(&value.user_agent),
        "Success" => fingerprint(&value.success),
        "Error" => fingerprint(&value.error),
        "PrevHash" => fingerprint(&value.prev_hash),
        "Hash" => fingerprint(&value.hash),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `SavedTask` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_saved_task(value: &SavedTask, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Type" => fingerprint(&value.type_),
        "ContainerID" => fingerprint(&value.container_id),
        "ContainerName" => fingerprint(&value.container_name),
        "Status" => fingerprint(&value.status),
        "Error" => fingerprint(&value.error),
        "CreatedAt" => fingerprint(&value.created_at),
        "TemplateID" => fingerprint(&value.template_id),
        "Config" => fingerprint(&value.config),
        "User" => fingerprint(&value.user),
        "IP" => fingerprint(&value.ip),
        "UserAgent" => fingerprint(&value.user_agent),
        "NodeID" => fingerprint(&value.node_id),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `SavedLoginLog` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_saved_login_log(value: &SavedLoginLog, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Time" => fingerprint(&value.time),
        "Username" => fingerprint(&value.username),
        "IP" => fingerprint(&value.ip),
        "UserAgent" => fingerprint(&value.user_agent),
        "Success" => fingerprint(&value.success),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `PolicyCondition` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_policy_condition(value: &PolicyCondition, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Metric" => fingerprint(&value.metric),
        "Operator" => fingerprint(&value.operator),
        "Threshold" => fingerprint(&value.threshold),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `PolicyRule` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_policy_rule(value: &PolicyRule, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Enabled" => fingerprint(&value.enabled),
        "Metric" => fingerprint(&value.metric),
        "Operator" => fingerprint(&value.operator),
        "Threshold" => fingerprint(&value.threshold),
        "Conditions" => fingerprint(&value.conditions),
        "NodeIDs" => fingerprint(&value.node_ids),
        "Action" => fingerprint(&value.action),
        "AdjustVCPU" => fingerprint(&value.adjust_vcpu),
        "AdjustRAMMB" => fingerprint(&value.adjust_ram_mb),
        "AdjustBWMbps" => fingerprint(&value.adjust_bw_mbps),
        "DurationMin" => fingerprint(&value.duration_minutes),
        "ThrottleCPUPercent" => fingerprint(&value.throttle_cpu_percent),
        "ThrottleBWMbps" => fingerprint(&value.throttle_bw_mbps),
        "ThrottleHoldMin" => fingerprint(&value.throttle_hold_minutes),
        "CooldownMin" => fingerprint(&value.cooldown_minutes),
        "TargetScope" => fingerprint(&value.target_scope),
        "CreatedAt" => fingerprint(&value.created_at),
        "LastTriggered" => fingerprint(&value.last_triggered),
        "TriggeredCount" => fingerprint(&value.triggered_count),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `PolicyTriggerRecord` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_policy_trigger_record(value: &PolicyTriggerRecord, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Time" => fingerprint(&value.time),
        "RuleID" => fingerprint(&value.rule_id),
        "RuleName" => fingerprint(&value.rule_name),
        "Container" => fingerprint(&value.container),
        "Metric" => fingerprint(&value.metric),
        "Value" => fingerprint(&value.value),
        "Action" => fingerprint(&value.action),
        "Detail" => fingerprint(&value.detail),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `Recipe` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_recipe(value: &Recipe, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Description" => fingerprint(&value.description),
        "Script" => fingerprint(&value.script),
        "OwnerID" => fingerprint(&value.owner_id),
        "OwnerType" => fingerprint(&value.owner_type),
        "Scope" => fingerprint(&value.scope),
        "CreatedAt" => fingerprint(&value.created_at),
        "UpdatedAt" => fingerprint(&value.updated_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `(struct, op, path)` for this group's structs — the three input columns of
/// `cfg_fingerprint.csv`. `None` means this tree has no builder for that pair, which is a
/// generator bug rather than a Go divergence.
pub fn project(name: &str, op: &str, path: &str) -> Option<String> {
    match name {
        "AuditLog" => match op {
            "zero" => fp_project_audit_log(&AuditLog::default(), path),
            "empty" => fp_project_audit_log(&empty_audit_log(), path),
            "full" => fp_project_audit_log(&full_audit_log(), path),
            "omit" => fp_project_audit_log(&omit_audit_log(), path),
            "lit" => fp_project_audit_log(&lit_audit_log(), path),
            _ => None,
        },
        "SavedTask" => match op {
            "zero" => fp_project_saved_task(&SavedTask::default(), path),
            "empty" => fp_project_saved_task(&empty_saved_task(), path),
            "full" => fp_project_saved_task(&full_saved_task(), path),
            "omit" => fp_project_saved_task(&omit_saved_task(), path),
            "lit" => fp_project_saved_task(&lit_saved_task(), path),
            _ => None,
        },
        "SavedLoginLog" => match op {
            "zero" => fp_project_saved_login_log(&SavedLoginLog::default(), path),
            "empty" => fp_project_saved_login_log(&empty_saved_login_log(), path),
            "full" => fp_project_saved_login_log(&full_saved_login_log(), path),
            "omit" => fp_project_saved_login_log(&omit_saved_login_log(), path),
            "lit" => fp_project_saved_login_log(&lit_saved_login_log(), path),
            _ => None,
        },
        "PolicyCondition" => match op {
            "zero" => fp_project_policy_condition(&PolicyCondition::default(), path),
            "empty" => fp_project_policy_condition(&empty_policy_condition(), path),
            "full" => fp_project_policy_condition(&full_policy_condition(), path),
            "omit" => fp_project_policy_condition(&omit_policy_condition(), path),
            "lit" => fp_project_policy_condition(&lit_policy_condition(), path),
            _ => None,
        },
        "PolicyRule" => match op {
            "zero" => fp_project_policy_rule(&PolicyRule::default(), path),
            "empty" => fp_project_policy_rule(&empty_policy_rule(), path),
            "full" => fp_project_policy_rule(&full_policy_rule(), path),
            "omit" => fp_project_policy_rule(&omit_policy_rule(), path),
            "lit" => fp_project_policy_rule(&lit_policy_rule(), path),
            _ => None,
        },
        "PolicyTriggerRecord" => match op {
            "zero" => fp_project_policy_trigger_record(&PolicyTriggerRecord::default(), path),
            "empty" => fp_project_policy_trigger_record(&empty_policy_trigger_record(), path),
            "full" => fp_project_policy_trigger_record(&full_policy_trigger_record(), path),
            "omit" => fp_project_policy_trigger_record(&omit_policy_trigger_record(), path),
            "lit" => fp_project_policy_trigger_record(&lit_policy_trigger_record(), path),
            _ => None,
        },
        "Recipe" => match op {
            "zero" => fp_project_recipe(&Recipe::default(), path),
            "empty" => fp_project_recipe(&empty_recipe(), path),
            "full" => fp_project_recipe(&full_recipe(), path),
            "omit" => fp_project_recipe(&omit_recipe(), path),
            "lit" => fp_project_recipe(&lit_recipe(), path),
            _ => None,
        },
        _ => None,
    }
}
