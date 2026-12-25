// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The `app_meta` document model, ported from EyvesCloud v3.6.37+db49fdb `backend/internal/config`.
//
// Each struct here is what one `app_meta` key holds once decoded, and `write_json` is the way
// back: `store_meta.go:99 jsonKey` marshals exactly these values before a save, so a
// different byte order or a `null` where Go wrote `[]` is a different stored row — which
// `seedMetaFingerprints` (store_meta.go:339) then reads as a rewrite of everything.
//
// Differential fixture: crates/eyves-core/tests/cfg_model.csv, recorded by
// refbackend/internal/config/rustoracle_model_test.go. See NOTICE.

//! What happened, and what the policy engine decided about it.

use crate::goenc;
use crate::gojson;

/// `AuditLog` as upstream declares it at `config.go:114`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuditLog {
    /// `Time` — `json:"time"` (`config.go:115`).
    pub time: String,
    /// `Action` — `json:"action"` (`config.go:116`).
    pub action: String,
    /// `Target` — `json:"target"` (`config.go:117`).
    pub target: String,
    /// `Detail` — `json:"detail"` (`config.go:118`).
    pub detail: String,
    /// `User` — `json:"user"` (`config.go:119`).
    pub user: String,
    /// `IP` — `json:"ip",omitempty` (`config.go:120`).
    pub ip: String,
    /// `UserAgent` — `json:"user_agent",omitempty` (`config.go:121`).
    pub user_agent: String,
    /// `Success` — `json:"success",omitempty` (`config.go:122`).
    pub success: Option<Box<bool>>,
    /// `Error` — `json:"error",omitempty` (`config.go:123`).
    pub error: String,
    /// `PrevHash` — `json:"prev_hash",omitempty` (`config.go:126`).
    pub prev_hash: String,
    /// `Hash` — `json:"hash",omitempty` (`config.go:127`).
    pub hash: String,
}

impl AuditLog {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "time");
        goenc::string(out, self.time.as_bytes());
        goenc::key(out, &mut first, "action");
        goenc::string(out, self.action.as_bytes());
        goenc::key(out, &mut first, "target");
        goenc::string(out, self.target.as_bytes());
        goenc::key(out, &mut first, "detail");
        goenc::string(out, self.detail.as_bytes());
        goenc::key(out, &mut first, "user");
        goenc::string(out, self.user.as_bytes());
        if !self.ip.is_empty() {
            goenc::key(out, &mut first, "ip");
            goenc::string(out, self.ip.as_bytes());
        }
        if !self.user_agent.is_empty() {
            goenc::key(out, &mut first, "user_agent");
            goenc::string(out, self.user_agent.as_bytes());
        }
        if let Some(v) = self.success.as_ref() {
            goenc::key(out, &mut first, "success");
            goenc::bool_(out, **v);
        }
        if !self.error.is_empty() {
            goenc::key(out, &mut first, "error");
            goenc::string(out, self.error.as_bytes());
        }
        if !self.prev_hash.is_empty() {
            goenc::key(out, &mut first, "prev_hash");
            goenc::string(out, self.prev_hash.as_bytes());
        }
        if !self.hash.is_empty() {
            goenc::key(out, &mut first, "hash");
            goenc::string(out, self.hash.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `SavedTask` as upstream declares it at `config.go:85`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SavedTask {
    /// `ID` — `json:"id"` (`config.go:86`).
    pub id: String,
    /// `Type` — `json:"type"` (`config.go:87`).
    pub type_: String,
    /// `ContainerID` — `json:"container_id"` (`config.go:88`).
    pub container_id: i64,
    /// `ContainerName` — `json:"container_name"` (`config.go:89`).
    pub container_name: String,
    /// `Status` — `json:"status"` (`config.go:90`).
    pub status: String,
    /// `Error` — `json:"error",omitempty` (`config.go:91`).
    pub error: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:92`).
    pub created_at: String,
    /// `TemplateID` — `json:"template_id",omitempty` (`config.go:93`).
    pub template_id: String,
    /// `Config` — `json:"config",omitempty` (`config.go:94`).
    pub config: String,
    /// `User` — `json:"user",omitempty` (`config.go:95`).
    pub user: String,
    /// `IP` — `json:"ip",omitempty` (`config.go:96`).
    pub ip: String,
    /// `UserAgent` — `json:"user_agent",omitempty` (`config.go:97`).
    pub user_agent: String,
    /// `NodeID` — `json:"node_id",omitempty` (`config.go:101`).
    pub node_id: String,
}

impl SavedTask {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "type");
        goenc::string(out, self.type_.as_bytes());
        goenc::key(out, &mut first, "container_id");
        goenc::int(out, self.container_id);
        goenc::key(out, &mut first, "container_name");
        goenc::string(out, self.container_name.as_bytes());
        goenc::key(out, &mut first, "status");
        goenc::string(out, self.status.as_bytes());
        if !self.error.is_empty() {
            goenc::key(out, &mut first, "error");
            goenc::string(out, self.error.as_bytes());
        }
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        if !self.template_id.is_empty() {
            goenc::key(out, &mut first, "template_id");
            goenc::string(out, self.template_id.as_bytes());
        }
        if !self.config.is_empty() {
            goenc::key(out, &mut first, "config");
            goenc::string(out, self.config.as_bytes());
        }
        if !self.user.is_empty() {
            goenc::key(out, &mut first, "user");
            goenc::string(out, self.user.as_bytes());
        }
        if !self.ip.is_empty() {
            goenc::key(out, &mut first, "ip");
            goenc::string(out, self.ip.as_bytes());
        }
        if !self.user_agent.is_empty() {
            goenc::key(out, &mut first, "user_agent");
            goenc::string(out, self.user_agent.as_bytes());
        }
        if !self.node_id.is_empty() {
            goenc::key(out, &mut first, "node_id");
            goenc::string(out, self.node_id.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `SavedLoginLog` as upstream declares it at `config.go:105`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SavedLoginLog {
    /// `Time` — `json:"time"` (`config.go:106`).
    pub time: String,
    /// `Username` — `json:"username"` (`config.go:107`).
    pub username: String,
    /// `IP` — `json:"ip"` (`config.go:108`).
    pub ip: String,
    /// `UserAgent` — `json:"user_agent"` (`config.go:109`).
    pub user_agent: String,
    /// `Success` — `json:"success"` (`config.go:110`).
    pub success: bool,
}

impl SavedLoginLog {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "time");
        goenc::string(out, self.time.as_bytes());
        goenc::key(out, &mut first, "username");
        goenc::string(out, self.username.as_bytes());
        goenc::key(out, &mut first, "ip");
        goenc::string(out, self.ip.as_bytes());
        goenc::key(out, &mut first, "user_agent");
        goenc::string(out, self.user_agent.as_bytes());
        goenc::key(out, &mut first, "success");
        goenc::bool_(out, self.success);
        out.push(b'}');
        Ok(())
    }
}

/// `PolicyCondition` as upstream declares it at `policy.go:13`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PolicyCondition {
    /// `Metric` — `json:"metric"` (`policy.go:14`).
    pub metric: String,
    /// `Operator` — `json:"operator"` (`policy.go:15`).
    pub operator: String,
    /// `Threshold` — `json:"threshold"` (`policy.go:16`).
    pub threshold: f64,
}

impl PolicyCondition {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "metric");
        goenc::string(out, self.metric.as_bytes());
        goenc::key(out, &mut first, "operator");
        goenc::string(out, self.operator.as_bytes());
        goenc::key(out, &mut first, "threshold");
        goenc::float(out, self.threshold)?;
        out.push(b'}');
        Ok(())
    }
}

/// `PolicyRule` as upstream declares it at `policy.go:22`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PolicyRule {
    /// `ID` — `json:"id"` (`policy.go:23`).
    pub id: String,
    /// `Name` — `json:"name"` (`policy.go:24`).
    pub name: String,
    /// `Enabled` — `json:"enabled"` (`policy.go:25`).
    pub enabled: bool,
    /// `Metric` — `json:"metric"` (`policy.go:26`).
    pub metric: String,
    /// `Operator` — `json:"operator"` (`policy.go:27`).
    pub operator: String,
    /// `Threshold` — `json:"threshold"` (`policy.go:28`).
    pub threshold: f64,
    /// `Conditions` — `json:"conditions",omitempty` (`policy.go:31`).
    pub conditions: Option<Vec<PolicyCondition>>,
    /// `NodeIDs` — `json:"node_ids",omitempty` (`policy.go:34`).
    pub node_ids: Option<Vec<String>>,
    /// `Action` — `json:"action"` (`policy.go:35`).
    pub action: String,
    /// `AdjustVCPU` — `json:"adjust_vcpu",omitempty` (`policy.go:36`).
    pub adjust_vcpu: f64,
    /// `AdjustRAMMB` — `json:"adjust_ram_mb",omitempty` (`policy.go:37`).
    pub adjust_ram_mb: i64,
    /// `AdjustBWMbps` — `json:"adjust_bw_mbps",omitempty` (`policy.go:38`).
    pub adjust_bw_mbps: i64,
    /// `DurationMin` — `json:"duration_minutes",omitempty` (`policy.go:41`).
    pub duration_minutes: i64,
    /// `ThrottleCPUPercent` — `json:"throttle_cpu_percent",omitempty` (`policy.go:44`).
    pub throttle_cpu_percent: i64,
    /// `ThrottleBWMbps` — `json:"throttle_bw_mbps",omitempty` (`policy.go:45`).
    pub throttle_bw_mbps: i64,
    /// `ThrottleHoldMin` — `json:"throttle_hold_minutes",omitempty` (`policy.go:48`).
    pub throttle_hold_minutes: i64,
    /// `CooldownMin` — `json:"cooldown_minutes",omitempty` (`policy.go:49`).
    pub cooldown_minutes: i64,
    /// `TargetScope` — `json:"target_scope"` (`policy.go:50`).
    pub target_scope: String,
    /// `CreatedAt` — `json:"created_at"` (`policy.go:51`).
    pub created_at: String,
    /// `LastTriggered` — `json:"last_triggered",omitempty` (`policy.go:52`).
    pub last_triggered: String,
    /// `TriggeredCount` — `json:"triggered_count",omitempty` (`policy.go:53`).
    pub triggered_count: i64,
}

impl PolicyRule {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "name");
        goenc::string(out, self.name.as_bytes());
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "metric");
        goenc::string(out, self.metric.as_bytes());
        goenc::key(out, &mut first, "operator");
        goenc::string(out, self.operator.as_bytes());
        goenc::key(out, &mut first, "threshold");
        goenc::float(out, self.threshold)?;
        if let Some(v) = self.conditions.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "conditions");
            goenc::array(out, v.as_slice(), PolicyCondition::write_json)?;
        }
        if let Some(v) = self.node_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "node_ids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        goenc::key(out, &mut first, "action");
        goenc::string(out, self.action.as_bytes());
        if self.adjust_vcpu != 0.0 {
            goenc::key(out, &mut first, "adjust_vcpu");
            goenc::float(out, self.adjust_vcpu)?;
        }
        if self.adjust_ram_mb != 0 {
            goenc::key(out, &mut first, "adjust_ram_mb");
            goenc::int(out, self.adjust_ram_mb);
        }
        if self.adjust_bw_mbps != 0 {
            goenc::key(out, &mut first, "adjust_bw_mbps");
            goenc::int(out, self.adjust_bw_mbps);
        }
        if self.duration_minutes != 0 {
            goenc::key(out, &mut first, "duration_minutes");
            goenc::int(out, self.duration_minutes);
        }
        if self.throttle_cpu_percent != 0 {
            goenc::key(out, &mut first, "throttle_cpu_percent");
            goenc::int(out, self.throttle_cpu_percent);
        }
        if self.throttle_bw_mbps != 0 {
            goenc::key(out, &mut first, "throttle_bw_mbps");
            goenc::int(out, self.throttle_bw_mbps);
        }
        if self.throttle_hold_minutes != 0 {
            goenc::key(out, &mut first, "throttle_hold_minutes");
            goenc::int(out, self.throttle_hold_minutes);
        }
        if self.cooldown_minutes != 0 {
            goenc::key(out, &mut first, "cooldown_minutes");
            goenc::int(out, self.cooldown_minutes);
        }
        goenc::key(out, &mut first, "target_scope");
        goenc::string(out, self.target_scope.as_bytes());
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        if !self.last_triggered.is_empty() {
            goenc::key(out, &mut first, "last_triggered");
            goenc::string(out, self.last_triggered.as_bytes());
        }
        if self.triggered_count != 0 {
            goenc::key(out, &mut first, "triggered_count");
            goenc::int(out, self.triggered_count);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `PolicyTriggerRecord` as upstream declares it at `policy.go:57`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PolicyTriggerRecord {
    /// `Time` — `json:"time"` (`policy.go:58`).
    pub time: String,
    /// `RuleID` — `json:"rule_id"` (`policy.go:59`).
    pub rule_id: String,
    /// `RuleName` — `json:"rule_name"` (`policy.go:60`).
    pub rule_name: String,
    /// `Container` — `json:"container"` (`policy.go:61`).
    pub container: String,
    /// `Metric` — `json:"metric"` (`policy.go:62`).
    pub metric: String,
    /// `Value` — `json:"value"` (`policy.go:63`).
    pub value: f64,
    /// `Action` — `json:"action"` (`policy.go:64`).
    pub action: String,
    /// `Detail` — `json:"detail"` (`policy.go:65`).
    pub detail: String,
}

impl PolicyTriggerRecord {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "time");
        goenc::string(out, self.time.as_bytes());
        goenc::key(out, &mut first, "rule_id");
        goenc::string(out, self.rule_id.as_bytes());
        goenc::key(out, &mut first, "rule_name");
        goenc::string(out, self.rule_name.as_bytes());
        goenc::key(out, &mut first, "container");
        goenc::string(out, self.container.as_bytes());
        goenc::key(out, &mut first, "metric");
        goenc::string(out, self.metric.as_bytes());
        goenc::key(out, &mut first, "value");
        goenc::float(out, self.value)?;
        goenc::key(out, &mut first, "action");
        goenc::string(out, self.action.as_bytes());
        goenc::key(out, &mut first, "detail");
        goenc::string(out, self.detail.as_bytes());
        out.push(b'}');
        Ok(())
    }
}

/// `Recipe` as upstream declares it at `config.go:344`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recipe {
    /// `ID` — `json:"id"` (`config.go:345`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:346`).
    pub name: String,
    /// `Description` — `json:"description"` (`config.go:347`).
    pub description: String,
    /// `Script` — `json:"script"` (`config.go:348`).
    pub script: String,
    /// `OwnerID` — `json:"owner_id"` (`config.go:349`).
    pub owner_id: String,
    /// `OwnerType` — `json:"owner_type"` (`config.go:350`).
    pub owner_type: String,
    /// `Scope` — `json:"scope"` (`config.go:351`).
    pub scope: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:352`).
    pub created_at: String,
    /// `UpdatedAt` — `json:"updated_at"` (`config.go:353`).
    pub updated_at: String,
}

impl Recipe {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "name");
        goenc::string(out, self.name.as_bytes());
        goenc::key(out, &mut first, "description");
        goenc::string(out, self.description.as_bytes());
        goenc::key(out, &mut first, "script");
        goenc::string(out, self.script.as_bytes());
        goenc::key(out, &mut first, "owner_id");
        goenc::string(out, self.owner_id.as_bytes());
        goenc::key(out, &mut first, "owner_type");
        goenc::string(out, self.owner_type.as_bytes());
        goenc::key(out, &mut first, "scope");
        goenc::string(out, self.scope.as_bytes());
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        goenc::key(out, &mut first, "updated_at");
        goenc::string(out, self.updated_at.as_bytes());
        out.push(b'}');
        Ok(())
    }
}
