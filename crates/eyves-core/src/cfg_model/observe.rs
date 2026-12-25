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

//! Alerts, load balancers, notification channels and live migration records.

use crate::goenc;
use crate::gojson;

/// `AlertCondition` as upstream declares it at `alerts.go:36`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AlertCondition {
    /// `Metric` — `json:"metric"` (`alerts.go:37`).
    pub metric: String,
    /// `Operator` — `json:"operator"` (`alerts.go:38`).
    pub operator: String,
    /// `Threshold` — `json:"threshold"` (`alerts.go:39`).
    pub threshold: f64,
}

impl AlertCondition {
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

/// `AlertConditionReading` as upstream declares it at `alerts.go:45`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AlertConditionReading {
    /// `Metric` — `json:"metric"` (`alerts.go:46`).
    pub metric: String,
    /// `Operator` — `json:"operator"` (`alerts.go:47`).
    pub operator: String,
    /// `Threshold` — `json:"threshold"` (`alerts.go:48`).
    pub threshold: f64,
    /// `Value` — `json:"value"` (`alerts.go:49`).
    pub value: f64,
    /// `Known` — `json:"known"` (`alerts.go:50`).
    pub known: bool,
    /// `Holds` — `json:"holds"` (`alerts.go:51`).
    pub holds: bool,
}

impl AlertConditionReading {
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
        goenc::key(out, &mut first, "value");
        goenc::float(out, self.value)?;
        goenc::key(out, &mut first, "known");
        goenc::bool_(out, self.known);
        goenc::key(out, &mut first, "holds");
        goenc::bool_(out, self.holds);
        out.push(b'}');
        Ok(())
    }
}

/// `AlertRule` as upstream declares it at `alerts.go:55`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AlertRule {
    /// `ID` — `json:"id"` (`alerts.go:56`).
    pub id: String,
    /// `Name` — `json:"name"` (`alerts.go:57`).
    pub name: String,
    /// `Scope` — `json:"scope"` (`alerts.go:58`).
    pub scope: String,
    /// `Metric` — `json:"metric"` (`alerts.go:59`).
    pub metric: String,
    /// `Operator` — `json:"operator"` (`alerts.go:60`).
    pub operator: String,
    /// `Threshold` — `json:"threshold"` (`alerts.go:61`).
    pub threshold: f64,
    /// `ForSeconds` — `json:"for_seconds"` (`alerts.go:62`).
    pub for_seconds: i64,
    /// `Severity` — `json:"severity"` (`alerts.go:63`).
    pub severity: String,
    /// `NodeIDs` — `json:"node_ids",omitempty` (`alerts.go:64`).
    pub node_ids: Option<Vec<String>>,
    /// `Enabled` — `json:"enabled"` (`alerts.go:65`).
    pub enabled: bool,
    /// `Notify` — `json:"notify"` (`alerts.go:66`).
    pub notify: bool,
    /// `CreatedAt` — `json:"created_at",omitempty` (`alerts.go:67`).
    pub created_at: String,
    /// `UpdatedAt` — `json:"updated_at",omitempty` (`alerts.go:68`).
    pub updated_at: String,
    /// `Conditions` — `json:"conditions",omitempty` (`alerts.go:71`).
    pub conditions: Option<Vec<AlertCondition>>,
    /// `ConditionLogic` — `json:"condition_logic",omitempty` (`alerts.go:74`).
    pub condition_logic: String,
    /// `RepeatIntervalMin` — `json:"repeat_interval_minutes",omitempty` (`alerts.go:77`).
    pub repeat_interval_minutes: i64,
}

impl AlertRule {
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
        goenc::key(out, &mut first, "scope");
        goenc::string(out, self.scope.as_bytes());
        goenc::key(out, &mut first, "metric");
        goenc::string(out, self.metric.as_bytes());
        goenc::key(out, &mut first, "operator");
        goenc::string(out, self.operator.as_bytes());
        goenc::key(out, &mut first, "threshold");
        goenc::float(out, self.threshold)?;
        goenc::key(out, &mut first, "for_seconds");
        goenc::int(out, self.for_seconds);
        goenc::key(out, &mut first, "severity");
        goenc::string(out, self.severity.as_bytes());
        if let Some(v) = self.node_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "node_ids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "notify");
        goenc::bool_(out, self.notify);
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        if !self.updated_at.is_empty() {
            goenc::key(out, &mut first, "updated_at");
            goenc::string(out, self.updated_at.as_bytes());
        }
        if let Some(v) = self.conditions.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "conditions");
            goenc::array(out, v.as_slice(), AlertCondition::write_json)?;
        }
        if !self.condition_logic.is_empty() {
            goenc::key(out, &mut first, "condition_logic");
            goenc::string(out, self.condition_logic.as_bytes());
        }
        if self.repeat_interval_minutes != 0 {
            goenc::key(out, &mut first, "repeat_interval_minutes");
            goenc::int(out, self.repeat_interval_minutes);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `AlertEvent` as upstream declares it at `alerts.go:82`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AlertEvent {
    /// `ID` — `json:"id"` (`alerts.go:83`).
    pub id: String,
    /// `RuleID` — `json:"rule_id"` (`alerts.go:84`).
    pub rule_id: String,
    /// `RuleName` — `json:"rule_name"` (`alerts.go:85`).
    pub rule_name: String,
    /// `Scope` — `json:"scope"` (`alerts.go:86`).
    pub scope: String,
    /// `TargetID` — `json:"target_id"` (`alerts.go:87`).
    pub target_id: String,
    /// `TargetName` — `json:"target_name"` (`alerts.go:88`).
    pub target_name: String,
    /// `NodeID` — `json:"node_id",omitempty` (`alerts.go:89`).
    pub node_id: String,
    /// `Metric` — `json:"metric"` (`alerts.go:90`).
    pub metric: String,
    /// `Value` — `json:"value"` (`alerts.go:91`).
    pub value: f64,
    /// `Threshold` — `json:"threshold"` (`alerts.go:92`).
    pub threshold: f64,
    /// `Severity` — `json:"severity"` (`alerts.go:93`).
    pub severity: String,
    /// `Status` — `json:"status"` (`alerts.go:94`).
    pub status: String,
    /// `Message` — `json:"message"` (`alerts.go:95`).
    pub message: String,
    /// `StartedAt` — `json:"started_at"` (`alerts.go:96`).
    pub started_at: String,
    /// `ResolvedAt` — `json:"resolved_at",omitempty` (`alerts.go:97`).
    pub resolved_at: String,
    /// `Conditions` — `json:"conditions",omitempty` (`alerts.go:100`).
    pub conditions: Option<Vec<AlertConditionReading>>,
    /// `NotifyCount` — `json:"notify_count",omitempty` (`alerts.go:102`).
    pub notify_count: i64,
    /// `LastNotifiedAt` — `json:"last_notified_at",omitempty` (`alerts.go:105`).
    pub last_notified_at: String,
}

impl AlertEvent {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "rule_id");
        goenc::string(out, self.rule_id.as_bytes());
        goenc::key(out, &mut first, "rule_name");
        goenc::string(out, self.rule_name.as_bytes());
        goenc::key(out, &mut first, "scope");
        goenc::string(out, self.scope.as_bytes());
        goenc::key(out, &mut first, "target_id");
        goenc::string(out, self.target_id.as_bytes());
        goenc::key(out, &mut first, "target_name");
        goenc::string(out, self.target_name.as_bytes());
        if !self.node_id.is_empty() {
            goenc::key(out, &mut first, "node_id");
            goenc::string(out, self.node_id.as_bytes());
        }
        goenc::key(out, &mut first, "metric");
        goenc::string(out, self.metric.as_bytes());
        goenc::key(out, &mut first, "value");
        goenc::float(out, self.value)?;
        goenc::key(out, &mut first, "threshold");
        goenc::float(out, self.threshold)?;
        goenc::key(out, &mut first, "severity");
        goenc::string(out, self.severity.as_bytes());
        goenc::key(out, &mut first, "status");
        goenc::string(out, self.status.as_bytes());
        goenc::key(out, &mut first, "message");
        goenc::string(out, self.message.as_bytes());
        goenc::key(out, &mut first, "started_at");
        goenc::string(out, self.started_at.as_bytes());
        if !self.resolved_at.is_empty() {
            goenc::key(out, &mut first, "resolved_at");
            goenc::string(out, self.resolved_at.as_bytes());
        }
        if let Some(v) = self.conditions.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "conditions");
            goenc::array(out, v.as_slice(), AlertConditionReading::write_json)?;
        }
        if self.notify_count != 0 {
            goenc::key(out, &mut first, "notify_count");
            goenc::int(out, self.notify_count);
        }
        if !self.last_notified_at.is_empty() {
            goenc::key(out, &mut first, "last_notified_at");
            goenc::string(out, self.last_notified_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `LoadBalancer` as upstream declares it at `loadbalancer.go:33`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoadBalancer {
    /// `ID` — `json:"id"` (`loadbalancer.go:34`).
    pub id: String,
    /// `Name` — `json:"name"` (`loadbalancer.go:35`).
    pub name: String,
    /// `NodeID` — `json:"node_id"` (`loadbalancer.go:36`).
    pub node_id: String,
    /// `BindAddress` — `json:"bind_address",omitempty` (`loadbalancer.go:37`).
    pub bind_address: String,
    /// `ListenPort` — `json:"listen_port"` (`loadbalancer.go:38`).
    pub listen_port: i64,
    /// `Protocol` — `json:"protocol"` (`loadbalancer.go:39`).
    pub protocol: String,
    /// `Stickiness` — `json:"stickiness",omitempty` (`loadbalancer.go:41`).
    pub stickiness: String,
    /// `CookieName` — `json:"cookie_name",omitempty` (`loadbalancer.go:43`).
    pub cookie_name: String,
    /// `Backends` — `json:"backends"` (`loadbalancer.go:44`).
    pub backends: Option<Vec<LBBackend>>,
    /// `HealthCheck` — `json:"health_check",omitempty` (`loadbalancer.go:45`).
    pub health_check: LBHealthCheck,
    /// `Enabled` — `json:"enabled"` (`loadbalancer.go:46`).
    pub enabled: bool,
    /// `CreatedAt` — `json:"created_at",omitempty` (`loadbalancer.go:47`).
    pub created_at: String,
    /// `UpdatedAt` — `json:"updated_at",omitempty` (`loadbalancer.go:48`).
    pub updated_at: String,
}

impl LoadBalancer {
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
        goenc::key(out, &mut first, "node_id");
        goenc::string(out, self.node_id.as_bytes());
        if !self.bind_address.is_empty() {
            goenc::key(out, &mut first, "bind_address");
            goenc::string(out, self.bind_address.as_bytes());
        }
        goenc::key(out, &mut first, "listen_port");
        goenc::int(out, self.listen_port);
        goenc::key(out, &mut first, "protocol");
        goenc::string(out, self.protocol.as_bytes());
        if !self.stickiness.is_empty() {
            goenc::key(out, &mut first, "stickiness");
            goenc::string(out, self.stickiness.as_bytes());
        }
        if !self.cookie_name.is_empty() {
            goenc::key(out, &mut first, "cookie_name");
            goenc::string(out, self.cookie_name.as_bytes());
        }
        goenc::key(out, &mut first, "backends");
        match &self.backends {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), LBBackend::write_json)?,
        }
        // `json:"health_check,omitempty"` is a no-op here — `isEmptyValue` has no struct arm,
        // so the key is written and every non-omitempty key inside it is written too.
        goenc::key(out, &mut first, "health_check");
        self.health_check.write_json(out)?;
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        if !self.updated_at.is_empty() {
            goenc::key(out, &mut first, "updated_at");
            goenc::string(out, self.updated_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `LBBackend` as upstream declares it at `loadbalancer.go:11`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LBBackend {
    /// `ContainerID` — `json:"container_id",omitempty` (`loadbalancer.go:13`).
    pub container_id: i64,
    /// `Address` — `json:"address",omitempty` (`loadbalancer.go:14`).
    pub address: String,
    /// `Network` — `json:"network",omitempty` (`loadbalancer.go:16`).
    pub network: String,
    /// `Port` — `json:"port"` (`loadbalancer.go:17`).
    pub port: i64,
    /// `Weight` — `json:"weight",omitempty` (`loadbalancer.go:18`).
    pub weight: i64,
}

impl LBBackend {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        if self.container_id != 0 {
            goenc::key(out, &mut first, "container_id");
            goenc::int(out, self.container_id);
        }
        if !self.address.is_empty() {
            goenc::key(out, &mut first, "address");
            goenc::string(out, self.address.as_bytes());
        }
        if !self.network.is_empty() {
            goenc::key(out, &mut first, "network");
            goenc::string(out, self.network.as_bytes());
        }
        goenc::key(out, &mut first, "port");
        goenc::int(out, self.port);
        if self.weight != 0 {
            goenc::key(out, &mut first, "weight");
            goenc::int(out, self.weight);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `LBHealthCheck` as upstream declares it at `loadbalancer.go:21`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LBHealthCheck {
    /// `Protocol` — `json:"protocol",omitempty` (`loadbalancer.go:23`).
    pub protocol: String,
    /// `ExpectStatus` — `json:"expect_status",omitempty` (`loadbalancer.go:25`).
    pub expect_status: i64,
    /// `Path` — `json:"path",omitempty` (`loadbalancer.go:26`).
    pub path: String,
    /// `IntervalSec` — `json:"interval_sec",omitempty` (`loadbalancer.go:27`).
    pub interval_sec: i64,
    /// `TimeoutSec` — `json:"timeout_sec",omitempty` (`loadbalancer.go:28`).
    pub timeout_sec: i64,
    /// `Rise` — `json:"rise",omitempty` (`loadbalancer.go:29`).
    pub rise: i64,
    /// `Fall` — `json:"fall",omitempty` (`loadbalancer.go:30`).
    pub fall: i64,
}

impl LBHealthCheck {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        if !self.protocol.is_empty() {
            goenc::key(out, &mut first, "protocol");
            goenc::string(out, self.protocol.as_bytes());
        }
        if self.expect_status != 0 {
            goenc::key(out, &mut first, "expect_status");
            goenc::int(out, self.expect_status);
        }
        if !self.path.is_empty() {
            goenc::key(out, &mut first, "path");
            goenc::string(out, self.path.as_bytes());
        }
        if self.interval_sec != 0 {
            goenc::key(out, &mut first, "interval_sec");
            goenc::int(out, self.interval_sec);
        }
        if self.timeout_sec != 0 {
            goenc::key(out, &mut first, "timeout_sec");
            goenc::int(out, self.timeout_sec);
        }
        if self.rise != 0 {
            goenc::key(out, &mut first, "rise");
            goenc::int(out, self.rise);
        }
        if self.fall != 0 {
            goenc::key(out, &mut first, "fall");
            goenc::int(out, self.fall);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `NotificationConfig` as upstream declares it at `config.go:2071`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NotificationConfig {
    /// `SecurityAlertsEnabled` — `json:"security_alerts_enabled"` (`config.go:2072`).
    pub security_alerts_enabled: bool,
    /// `MinSeverity` — `json:"min_severity"` (`config.go:2073`).
    pub min_severity: String,
    /// `WebhookURL` — `json:"webhook_url",omitempty` (`config.go:2074`).
    pub webhook_url: String,
    /// `WebhookSecret` — `json:"webhook_secret",omitempty` (`config.go:2077`).
    pub webhook_secret: String,
    /// `SMTPEnabled` — `json:"smtp_enabled"` (`config.go:2078`).
    pub smtp_enabled: bool,
    /// `SMTPServer` — `json:"smtp_server",omitempty` (`config.go:2079`).
    pub smtp_server: String,
    /// `SMTPPort` — `json:"smtp_port"` (`config.go:2080`).
    pub smtp_port: i64,
    /// `SMTPUser` — `json:"smtp_user",omitempty` (`config.go:2081`).
    pub smtp_user: String,
    /// `SMTPPassword` — `json:"smtp_password",omitempty` (`config.go:2082`).
    pub smtp_password: String,
    /// `SMTPFrom` — `json:"smtp_from",omitempty` (`config.go:2083`).
    pub smtp_from: String,
    /// `SMTPTo` — `json:"smtp_to",omitempty` (`config.go:2084`).
    pub smtp_to: String,
}

impl NotificationConfig {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "security_alerts_enabled");
        goenc::bool_(out, self.security_alerts_enabled);
        goenc::key(out, &mut first, "min_severity");
        goenc::string(out, self.min_severity.as_bytes());
        if !self.webhook_url.is_empty() {
            goenc::key(out, &mut first, "webhook_url");
            goenc::string(out, self.webhook_url.as_bytes());
        }
        if !self.webhook_secret.is_empty() {
            goenc::key(out, &mut first, "webhook_secret");
            goenc::string(out, self.webhook_secret.as_bytes());
        }
        goenc::key(out, &mut first, "smtp_enabled");
        goenc::bool_(out, self.smtp_enabled);
        if !self.smtp_server.is_empty() {
            goenc::key(out, &mut first, "smtp_server");
            goenc::string(out, self.smtp_server.as_bytes());
        }
        goenc::key(out, &mut first, "smtp_port");
        goenc::int(out, self.smtp_port);
        if !self.smtp_user.is_empty() {
            goenc::key(out, &mut first, "smtp_user");
            goenc::string(out, self.smtp_user.as_bytes());
        }
        if !self.smtp_password.is_empty() {
            goenc::key(out, &mut first, "smtp_password");
            goenc::string(out, self.smtp_password.as_bytes());
        }
        if !self.smtp_from.is_empty() {
            goenc::key(out, &mut first, "smtp_from");
            goenc::string(out, self.smtp_from.as_bytes());
        }
        if !self.smtp_to.is_empty() {
            goenc::key(out, &mut first, "smtp_to");
            goenc::string(out, self.smtp_to.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `SMTPSettings` as upstream declares it at `config.go:1965`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SMTPSettings {
    /// `Enabled` — `json:"enabled"` (`config.go:1966`).
    pub enabled: bool,
    /// `Host` — `json:"host"` (`config.go:1967`).
    pub host: String,
    /// `Port` — `json:"port"` (`config.go:1968`).
    pub port: i64,
    /// `Username` — `json:"username",omitempty` (`config.go:1969`).
    pub username: String,
    /// `Password` — `json:"password",omitempty` (`config.go:1970`).
    pub password: String,
    /// `From` — `json:"from"` (`config.go:1971`).
    pub from: String,
    /// `TLSMode` — `json:"tls_mode",omitempty` (`config.go:1973`).
    pub tls_mode: String,
}

impl SMTPSettings {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "host");
        goenc::string(out, self.host.as_bytes());
        goenc::key(out, &mut first, "port");
        goenc::int(out, self.port);
        if !self.username.is_empty() {
            goenc::key(out, &mut first, "username");
            goenc::string(out, self.username.as_bytes());
        }
        if !self.password.is_empty() {
            goenc::key(out, &mut first, "password");
            goenc::string(out, self.password.as_bytes());
        }
        goenc::key(out, &mut first, "from");
        goenc::string(out, self.from.as_bytes());
        if !self.tls_mode.is_empty() {
            goenc::key(out, &mut first, "tls_mode");
            goenc::string(out, self.tls_mode.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `DDNSSettings` as upstream declares it at `config.go:1979`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DDNSSettings {
    /// `Enabled` — `json:"enabled"` (`config.go:1980`).
    pub enabled: bool,
    /// `Provider` — `json:"provider",omitempty` (`config.go:1982`).
    pub provider: String,
    /// `Zone` — `json:"zone",omitempty` (`config.go:1985`).
    pub zone: String,
    /// `APIToken` — `json:"api_token",omitempty` (`config.go:1987`).
    pub api_token: String,
    /// `RecordTemplate` — `json:"record_template",omitempty` (`config.go:1990`).
    pub record_template: String,
    /// `AuthHeader` — `json:"auth_header",omitempty` (`config.go:1992`).
    pub auth_header: String,
}

impl DDNSSettings {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        if !self.provider.is_empty() {
            goenc::key(out, &mut first, "provider");
            goenc::string(out, self.provider.as_bytes());
        }
        if !self.zone.is_empty() {
            goenc::key(out, &mut first, "zone");
            goenc::string(out, self.zone.as_bytes());
        }
        if !self.api_token.is_empty() {
            goenc::key(out, &mut first, "api_token");
            goenc::string(out, self.api_token.as_bytes());
        }
        if !self.record_template.is_empty() {
            goenc::key(out, &mut first, "record_template");
            goenc::string(out, self.record_template.as_bytes());
        }
        if !self.auth_header.is_empty() {
            goenc::key(out, &mut first, "auth_header");
            goenc::string(out, self.auth_header.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `RDNSSettings` as upstream declares it at `config.go:2008`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RDNSSettings {
    /// `Enabled` — `json:"enabled"` (`config.go:2009`).
    pub enabled: bool,
    /// `APIBase` — `json:"api_base",omitempty` (`config.go:2011`).
    pub api_base: String,
    /// `APIToken` — `json:"api_token",omitempty` (`config.go:2013`).
    pub api_token: String,
    /// `Zones` — `json:"zones",omitempty` (`config.go:2016`).
    pub zones: Option<Vec<String>>,
    /// `TTL` — `json:"ttl",omitempty` (`config.go:2018`).
    pub ttl: i64,
}

impl RDNSSettings {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        if !self.api_base.is_empty() {
            goenc::key(out, &mut first, "api_base");
            goenc::string(out, self.api_base.as_bytes());
        }
        if !self.api_token.is_empty() {
            goenc::key(out, &mut first, "api_token");
            goenc::string(out, self.api_token.as_bytes());
        }
        if let Some(v) = self.zones.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "zones");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if self.ttl != 0 {
            goenc::key(out, &mut first, "ttl");
            goenc::int(out, self.ttl);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `MigrationPolicy` as upstream declares it at `migration_policy.go:16`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MigrationPolicy {
    /// `Enabled` — `json:"enabled"` (`migration_policy.go:17`).
    pub enabled: bool,
    /// `Execute` — `json:"execute"` (`migration_policy.go:19`).
    pub execute: bool,
    /// `Acknowledged` — `json:"acknowledged"` (`migration_policy.go:21`).
    pub acknowledged: bool,
    /// `FailoverSeconds` — `json:"failover_seconds"` (`migration_policy.go:24`).
    pub failover_seconds: i64,
    /// `TakeoverRunning` — `json:"takeover_running"` (`migration_policy.go:30`).
    pub takeover_running: bool,
    /// `RebalanceLoadPerCPU` — `json:"rebalance_load_per_cpu"` (`migration_policy.go:33`).
    pub rebalance_load_per_cpu: f64,
    /// `MigrateBackSeconds` — `json:"migrate_back_seconds"` (`migration_policy.go:36`).
    pub migrate_back_seconds: i64,
    /// `CooldownSeconds` — `json:"cooldown_seconds"` (`migration_policy.go:38`).
    pub cooldown_seconds: i64,
    /// `MaxPerHour` — `json:"max_per_hour"` (`migration_policy.go:40`).
    pub max_per_hour: i64,
}

impl MigrationPolicy {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "execute");
        goenc::bool_(out, self.execute);
        goenc::key(out, &mut first, "acknowledged");
        goenc::bool_(out, self.acknowledged);
        goenc::key(out, &mut first, "failover_seconds");
        goenc::int(out, self.failover_seconds);
        goenc::key(out, &mut first, "takeover_running");
        goenc::bool_(out, self.takeover_running);
        goenc::key(out, &mut first, "rebalance_load_per_cpu");
        goenc::float(out, self.rebalance_load_per_cpu)?;
        goenc::key(out, &mut first, "migrate_back_seconds");
        goenc::int(out, self.migrate_back_seconds);
        goenc::key(out, &mut first, "cooldown_seconds");
        goenc::int(out, self.cooldown_seconds);
        goenc::key(out, &mut first, "max_per_hour");
        goenc::int(out, self.max_per_hour);
        out.push(b'}');
        Ok(())
    }
}

/// `MigrationRecord` as upstream declares it at `migration_policy.go:129`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MigrationRecord {
    /// `ID` — `json:"id"` (`migration_policy.go:130`).
    pub id: String,
    /// `Kind` — `json:"kind"` (`migration_policy.go:131`).
    pub kind: String,
    /// `Status` — `json:"status"` (`migration_policy.go:132`).
    pub status: String,
    /// `ContainerID` — `json:"container_id"` (`migration_policy.go:133`).
    pub container_id: i64,
    /// `ContainerName` — `json:"container_name"` (`migration_policy.go:134`).
    pub container_name: String,
    /// `FromNodeID` — `json:"from_node_id",omitempty` (`migration_policy.go:135`).
    pub from_node_id: String,
    /// `FromNodeName` — `json:"from_node_name",omitempty` (`migration_policy.go:136`).
    pub from_node_name: String,
    /// `ToNodeID` — `json:"to_node_id",omitempty` (`migration_policy.go:137`).
    pub to_node_id: String,
    /// `ToNodeName` — `json:"to_node_name",omitempty` (`migration_policy.go:138`).
    pub to_node_name: String,
    /// `OriginNodeID` — `json:"origin_node_id",omitempty` (`migration_policy.go:140`).
    pub origin_node_id: String,
    /// `OriginNodeName` — `json:"origin_node_name",omitempty` (`migration_policy.go:141`).
    pub origin_node_name: String,
    /// `Reason` — `json:"reason",omitempty` (`migration_policy.go:142`).
    pub reason: String,
    /// `Note` — `json:"note",omitempty` (`migration_policy.go:145`).
    pub note: String,
    /// `Auto` — `json:"auto",omitempty` (`migration_policy.go:147`).
    pub auto: bool,
    /// `CreatedAt` — `json:"created_at"` (`migration_policy.go:148`).
    pub created_at: String,
    /// `UpdatedAt` — `json:"updated_at"` (`migration_policy.go:149`).
    pub updated_at: String,
    /// `ExecutedAt` — `json:"executed_at",omitempty` (`migration_policy.go:150`).
    pub executed_at: String,
    /// `AgentTaskID` — `json:"agent_task_id",omitempty` (`migration_policy.go:151`).
    pub agent_task_id: String,
    /// `Error` — `json:"error",omitempty` (`migration_policy.go:152`).
    pub error: String,
}

impl MigrationRecord {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "kind");
        goenc::string(out, self.kind.as_bytes());
        goenc::key(out, &mut first, "status");
        goenc::string(out, self.status.as_bytes());
        goenc::key(out, &mut first, "container_id");
        goenc::int(out, self.container_id);
        goenc::key(out, &mut first, "container_name");
        goenc::string(out, self.container_name.as_bytes());
        if !self.from_node_id.is_empty() {
            goenc::key(out, &mut first, "from_node_id");
            goenc::string(out, self.from_node_id.as_bytes());
        }
        if !self.from_node_name.is_empty() {
            goenc::key(out, &mut first, "from_node_name");
            goenc::string(out, self.from_node_name.as_bytes());
        }
        if !self.to_node_id.is_empty() {
            goenc::key(out, &mut first, "to_node_id");
            goenc::string(out, self.to_node_id.as_bytes());
        }
        if !self.to_node_name.is_empty() {
            goenc::key(out, &mut first, "to_node_name");
            goenc::string(out, self.to_node_name.as_bytes());
        }
        if !self.origin_node_id.is_empty() {
            goenc::key(out, &mut first, "origin_node_id");
            goenc::string(out, self.origin_node_id.as_bytes());
        }
        if !self.origin_node_name.is_empty() {
            goenc::key(out, &mut first, "origin_node_name");
            goenc::string(out, self.origin_node_name.as_bytes());
        }
        if !self.reason.is_empty() {
            goenc::key(out, &mut first, "reason");
            goenc::string(out, self.reason.as_bytes());
        }
        if !self.note.is_empty() {
            goenc::key(out, &mut first, "note");
            goenc::string(out, self.note.as_bytes());
        }
        if self.auto {
            goenc::key(out, &mut first, "auto");
            goenc::bool_(out, self.auto);
        }
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        goenc::key(out, &mut first, "updated_at");
        goenc::string(out, self.updated_at.as_bytes());
        if !self.executed_at.is_empty() {
            goenc::key(out, &mut first, "executed_at");
            goenc::string(out, self.executed_at.as_bytes());
        }
        if !self.agent_task_id.is_empty() {
            goenc::key(out, &mut first, "agent_task_id");
            goenc::string(out, self.agent_task_id.as_bytes());
        }
        if !self.error.is_empty() {
            goenc::key(out, &mut first, "error");
            goenc::string(out, self.error.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}
