// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The same structs read back: `godecode::Read`, the decode half of `json.Unmarshal` into a
// struct. One `impl` block per type and one arm per field, which is the only part of RS-04b-2b
// that is per-struct — matching, error context and every store rule live in `godecode.rs`.
//
// Differential fixture: crates/eyves-core/tests/cfg_model_read.csv, recorded by
// refbackend/internal/config/rustoracle_model_read_test.go. See NOTICE.

//! `audit.rs`'s structs on the read side. Split off because `container.rs` is already
//! 1,137 lines and nine more arms per field would put it past the review limit (RD-6).

use crate::cfg_model::{AuditLog, PolicyCondition, PolicyRule, PolicyTriggerRecord, Recipe, SavedLoginLog, SavedTask};
use crate::godecode::{Decode, Read};

/// `AuditLog` as `encoding/json` *decodes* it (`config.go:114`).
///
/// `KEYS` is 11 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for AuditLog {
    const NAME: &'static str = "AuditLog";
    const TYPE: &'static str = "config.AuditLog";
    const KEYS: &'static [&'static str] = &[
        "time",
        "action",
        "target",
        "detail",
        "user",
        "ip",
        "user_agent",
        "success",
        "error",
        "prev_hash",
        "hash",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Time` — `json:"time"` (`config.go:115`): `string`
            0 => d.string(&mut self.time, "string"),
            // `Action` — `json:"action"` (`config.go:116`): `string`
            1 => d.string(&mut self.action, "string"),
            // `Target` — `json:"target"` (`config.go:117`): `string`
            2 => d.string(&mut self.target, "string"),
            // `Detail` — `json:"detail"` (`config.go:118`): `string`
            3 => d.string(&mut self.detail, "string"),
            // `User` — `json:"user"` (`config.go:119`): `string`
            4 => d.string(&mut self.user, "string"),
            // `IP` — `json:"ip"` (`config.go:120`): `string`
            5 => d.string(&mut self.ip, "string"),
            // `UserAgent` — `json:"user_agent"` (`config.go:121`): `string`
            6 => d.string(&mut self.user_agent, "string"),
            // `Success` — `json:"success"` (`config.go:122`): `*bool`
            7 => d.ptr_bool(&mut self.success, "bool"),
            // `Error` — `json:"error"` (`config.go:123`): `string`
            8 => d.string(&mut self.error, "string"),
            // `PrevHash` — `json:"prev_hash"` (`config.go:126`): `string`
            9 => d.string(&mut self.prev_hash, "string"),
            // `Hash` — `json:"hash"` (`config.go:127`): `string`
            10 => d.string(&mut self.hash, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `SavedTask` as `encoding/json` *decodes* it (`config.go:85`).
///
/// `KEYS` is 13 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for SavedTask {
    const NAME: &'static str = "SavedTask";
    const TYPE: &'static str = "config.SavedTask";
    const KEYS: &'static [&'static str] = &[
        "id",
        "type",
        "container_id",
        "container_name",
        "status",
        "error",
        "created_at",
        "template_id",
        "config",
        "user",
        "ip",
        "user_agent",
        "node_id",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:86`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Type` — `json:"type"` (`config.go:87`): `string`
            1 => d.string(&mut self.type_, "string"),
            // `ContainerID` — `json:"container_id"` (`config.go:88`): `int`
            2 => d.int(&mut self.container_id, "int"),
            // `ContainerName` — `json:"container_name"` (`config.go:89`): `string`
            3 => d.string(&mut self.container_name, "string"),
            // `Status` — `json:"status"` (`config.go:90`): `string`
            4 => d.string(&mut self.status, "string"),
            // `Error` — `json:"error"` (`config.go:91`): `string`
            5 => d.string(&mut self.error, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:92`): `string`
            6 => d.string(&mut self.created_at, "string"),
            // `TemplateID` — `json:"template_id"` (`config.go:93`): `string`
            7 => d.string(&mut self.template_id, "string"),
            // `Config` — `json:"config"` (`config.go:94`): `string`
            8 => d.string(&mut self.config, "string"),
            // `User` — `json:"user"` (`config.go:95`): `string`
            9 => d.string(&mut self.user, "string"),
            // `IP` — `json:"ip"` (`config.go:96`): `string`
            10 => d.string(&mut self.ip, "string"),
            // `UserAgent` — `json:"user_agent"` (`config.go:97`): `string`
            11 => d.string(&mut self.user_agent, "string"),
            // `NodeID` — `json:"node_id"` (`config.go:101`): `string`
            12 => d.string(&mut self.node_id, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `SavedLoginLog` as `encoding/json` *decodes* it (`config.go:105`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for SavedLoginLog {
    const NAME: &'static str = "SavedLoginLog";
    const TYPE: &'static str = "config.SavedLoginLog";
    const KEYS: &'static [&'static str] = &[
        "time",
        "username",
        "ip",
        "user_agent",
        "success",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Time` — `json:"time"` (`config.go:106`): `string`
            0 => d.string(&mut self.time, "string"),
            // `Username` — `json:"username"` (`config.go:107`): `string`
            1 => d.string(&mut self.username, "string"),
            // `IP` — `json:"ip"` (`config.go:108`): `string`
            2 => d.string(&mut self.ip, "string"),
            // `UserAgent` — `json:"user_agent"` (`config.go:109`): `string`
            3 => d.string(&mut self.user_agent, "string"),
            // `Success` — `json:"success"` (`config.go:110`): `bool`
            4 => d.bool_(&mut self.success, "bool"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `PolicyCondition` as `encoding/json` *decodes* it (`policy.go:13`).
///
/// `KEYS` is 3 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for PolicyCondition {
    const NAME: &'static str = "PolicyCondition";
    const TYPE: &'static str = "config.PolicyCondition";
    const KEYS: &'static [&'static str] = &[
        "metric",
        "operator",
        "threshold",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Metric` — `json:"metric"` (`policy.go:14`): `string`
            0 => d.string(&mut self.metric, "string"),
            // `Operator` — `json:"operator"` (`policy.go:15`): `string`
            1 => d.string(&mut self.operator, "string"),
            // `Threshold` — `json:"threshold"` (`policy.go:16`): `float64`
            2 => d.float(&mut self.threshold, "float64"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `PolicyRule` as `encoding/json` *decodes* it (`policy.go:22`).
///
/// `KEYS` is 21 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for PolicyRule {
    const NAME: &'static str = "PolicyRule";
    const TYPE: &'static str = "config.PolicyRule";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "enabled",
        "metric",
        "operator",
        "threshold",
        "conditions",
        "node_ids",
        "action",
        "adjust_vcpu",
        "adjust_ram_mb",
        "adjust_bw_mbps",
        "duration_minutes",
        "throttle_cpu_percent",
        "throttle_bw_mbps",
        "throttle_hold_minutes",
        "cooldown_minutes",
        "target_scope",
        "created_at",
        "last_triggered",
        "triggered_count",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`policy.go:23`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`policy.go:24`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Enabled` — `json:"enabled"` (`policy.go:25`): `bool`
            2 => d.bool_(&mut self.enabled, "bool"),
            // `Metric` — `json:"metric"` (`policy.go:26`): `string`
            3 => d.string(&mut self.metric, "string"),
            // `Operator` — `json:"operator"` (`policy.go:27`): `string`
            4 => d.string(&mut self.operator, "string"),
            // `Threshold` — `json:"threshold"` (`policy.go:28`): `float64`
            5 => d.float(&mut self.threshold, "float64"),
            // `Conditions` — `json:"conditions"` (`policy.go:31`): `[]PolicyCondition`
            6 => d.struct_vec(&mut self.conditions, "[]config.PolicyCondition"),
            // `NodeIDs` — `json:"node_ids"` (`policy.go:34`): `[]string`
            7 => d.strings(&mut self.node_ids, "[]string"),
            // `Action` — `json:"action"` (`policy.go:35`): `string`
            8 => d.string(&mut self.action, "string"),
            // `AdjustVCPU` — `json:"adjust_vcpu"` (`policy.go:36`): `float64`
            9 => d.float(&mut self.adjust_vcpu, "float64"),
            // `AdjustRAMMB` — `json:"adjust_ram_mb"` (`policy.go:37`): `int`
            10 => d.int(&mut self.adjust_ram_mb, "int"),
            // `AdjustBWMbps` — `json:"adjust_bw_mbps"` (`policy.go:38`): `int`
            11 => d.int(&mut self.adjust_bw_mbps, "int"),
            // `DurationMin` — `json:"duration_minutes"` (`policy.go:41`): `int`
            12 => d.int(&mut self.duration_minutes, "int"),
            // `ThrottleCPUPercent` — `json:"throttle_cpu_percent"` (`policy.go:44`): `int`
            13 => d.int(&mut self.throttle_cpu_percent, "int"),
            // `ThrottleBWMbps` — `json:"throttle_bw_mbps"` (`policy.go:45`): `int`
            14 => d.int(&mut self.throttle_bw_mbps, "int"),
            // `ThrottleHoldMin` — `json:"throttle_hold_minutes"` (`policy.go:48`): `int`
            15 => d.int(&mut self.throttle_hold_minutes, "int"),
            // `CooldownMin` — `json:"cooldown_minutes"` (`policy.go:49`): `int`
            16 => d.int(&mut self.cooldown_minutes, "int"),
            // `TargetScope` — `json:"target_scope"` (`policy.go:50`): `string`
            17 => d.string(&mut self.target_scope, "string"),
            // `CreatedAt` — `json:"created_at"` (`policy.go:51`): `string`
            18 => d.string(&mut self.created_at, "string"),
            // `LastTriggered` — `json:"last_triggered"` (`policy.go:52`): `string`
            19 => d.string(&mut self.last_triggered, "string"),
            // `TriggeredCount` — `json:"triggered_count"` (`policy.go:53`): `int`
            20 => d.int(&mut self.triggered_count, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `PolicyTriggerRecord` as `encoding/json` *decodes* it (`policy.go:57`).
///
/// `KEYS` is 8 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for PolicyTriggerRecord {
    const NAME: &'static str = "PolicyTriggerRecord";
    const TYPE: &'static str = "config.PolicyTriggerRecord";
    const KEYS: &'static [&'static str] = &[
        "time",
        "rule_id",
        "rule_name",
        "container",
        "metric",
        "value",
        "action",
        "detail",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Time` — `json:"time"` (`policy.go:58`): `string`
            0 => d.string(&mut self.time, "string"),
            // `RuleID` — `json:"rule_id"` (`policy.go:59`): `string`
            1 => d.string(&mut self.rule_id, "string"),
            // `RuleName` — `json:"rule_name"` (`policy.go:60`): `string`
            2 => d.string(&mut self.rule_name, "string"),
            // `Container` — `json:"container"` (`policy.go:61`): `string`
            3 => d.string(&mut self.container, "string"),
            // `Metric` — `json:"metric"` (`policy.go:62`): `string`
            4 => d.string(&mut self.metric, "string"),
            // `Value` — `json:"value"` (`policy.go:63`): `float64`
            5 => d.float(&mut self.value, "float64"),
            // `Action` — `json:"action"` (`policy.go:64`): `string`
            6 => d.string(&mut self.action, "string"),
            // `Detail` — `json:"detail"` (`policy.go:65`): `string`
            7 => d.string(&mut self.detail, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `Recipe` as `encoding/json` *decodes* it (`config.go:344`).
///
/// `KEYS` is 9 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for Recipe {
    const NAME: &'static str = "Recipe";
    const TYPE: &'static str = "config.Recipe";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "description",
        "script",
        "owner_id",
        "owner_type",
        "scope",
        "created_at",
        "updated_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:345`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:346`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Description` — `json:"description"` (`config.go:347`): `string`
            2 => d.string(&mut self.description, "string"),
            // `Script` — `json:"script"` (`config.go:348`): `string`
            3 => d.string(&mut self.script, "string"),
            // `OwnerID` — `json:"owner_id"` (`config.go:349`): `string`
            4 => d.string(&mut self.owner_id, "string"),
            // `OwnerType` — `json:"owner_type"` (`config.go:350`): `string`
            5 => d.string(&mut self.owner_type, "string"),
            // `Scope` — `json:"scope"` (`config.go:351`): `string`
            6 => d.string(&mut self.scope, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:352`): `string`
            7 => d.string(&mut self.created_at, "string"),
            // `UpdatedAt` — `json:"updated_at"` (`config.go:353`): `string`
            8 => d.string(&mut self.updated_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}
