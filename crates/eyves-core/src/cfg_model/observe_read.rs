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

//! `observe.rs`'s structs on the read side. Split off because `container.rs` is already
//! 1,137 lines and nine more arms per field would put it past the review limit (RD-6).

use crate::cfg_model::{AlertCondition, AlertConditionReading, AlertEvent, AlertRule, DDNSSettings, LBBackend, LBHealthCheck, LoadBalancer, MigrationPolicy, MigrationRecord, NotificationConfig, RDNSSettings, SMTPSettings};
use crate::godecode::{Decode, Read};

/// `AlertCondition` as `encoding/json` *decodes* it (`alerts.go:36`).
///
/// `KEYS` is 3 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for AlertCondition {
    const NAME: &'static str = "AlertCondition";
    const TYPE: &'static str = "config.AlertCondition";
    const KEYS: &'static [&'static str] = &[
        "metric",
        "operator",
        "threshold",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Metric` — `json:"metric"` (`alerts.go:37`): `string`
            0 => d.string(&mut self.metric, "string"),
            // `Operator` — `json:"operator"` (`alerts.go:38`): `string`
            1 => d.string(&mut self.operator, "string"),
            // `Threshold` — `json:"threshold"` (`alerts.go:39`): `float64`
            2 => d.float(&mut self.threshold, "float64"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `AlertConditionReading` as `encoding/json` *decodes* it (`alerts.go:45`).
///
/// `KEYS` is 6 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for AlertConditionReading {
    const NAME: &'static str = "AlertConditionReading";
    const TYPE: &'static str = "config.AlertConditionReading";
    const KEYS: &'static [&'static str] = &[
        "metric",
        "operator",
        "threshold",
        "value",
        "known",
        "holds",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Metric` — `json:"metric"` (`alerts.go:46`): `string`
            0 => d.string(&mut self.metric, "string"),
            // `Operator` — `json:"operator"` (`alerts.go:47`): `string`
            1 => d.string(&mut self.operator, "string"),
            // `Threshold` — `json:"threshold"` (`alerts.go:48`): `float64`
            2 => d.float(&mut self.threshold, "float64"),
            // `Value` — `json:"value"` (`alerts.go:49`): `float64`
            3 => d.float(&mut self.value, "float64"),
            // `Known` — `json:"known"` (`alerts.go:50`): `bool`
            4 => d.bool_(&mut self.known, "bool"),
            // `Holds` — `json:"holds"` (`alerts.go:51`): `bool`
            5 => d.bool_(&mut self.holds, "bool"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `AlertRule` as `encoding/json` *decodes* it (`alerts.go:55`).
///
/// `KEYS` is 16 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for AlertRule {
    const NAME: &'static str = "AlertRule";
    const TYPE: &'static str = "config.AlertRule";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "scope",
        "metric",
        "operator",
        "threshold",
        "for_seconds",
        "severity",
        "node_ids",
        "enabled",
        "notify",
        "created_at",
        "updated_at",
        "conditions",
        "condition_logic",
        "repeat_interval_minutes",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`alerts.go:56`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`alerts.go:57`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Scope` — `json:"scope"` (`alerts.go:58`): `string`
            2 => d.string(&mut self.scope, "string"),
            // `Metric` — `json:"metric"` (`alerts.go:59`): `string`
            3 => d.string(&mut self.metric, "string"),
            // `Operator` — `json:"operator"` (`alerts.go:60`): `string`
            4 => d.string(&mut self.operator, "string"),
            // `Threshold` — `json:"threshold"` (`alerts.go:61`): `float64`
            5 => d.float(&mut self.threshold, "float64"),
            // `ForSeconds` — `json:"for_seconds"` (`alerts.go:62`): `int`
            6 => d.int(&mut self.for_seconds, "int"),
            // `Severity` — `json:"severity"` (`alerts.go:63`): `string`
            7 => d.string(&mut self.severity, "string"),
            // `NodeIDs` — `json:"node_ids"` (`alerts.go:64`): `[]string`
            8 => d.strings(&mut self.node_ids, "[]string"),
            // `Enabled` — `json:"enabled"` (`alerts.go:65`): `bool`
            9 => d.bool_(&mut self.enabled, "bool"),
            // `Notify` — `json:"notify"` (`alerts.go:66`): `bool`
            10 => d.bool_(&mut self.notify, "bool"),
            // `CreatedAt` — `json:"created_at"` (`alerts.go:67`): `string`
            11 => d.string(&mut self.created_at, "string"),
            // `UpdatedAt` — `json:"updated_at"` (`alerts.go:68`): `string`
            12 => d.string(&mut self.updated_at, "string"),
            // `Conditions` — `json:"conditions"` (`alerts.go:71`): `[]AlertCondition`
            13 => d.struct_vec(&mut self.conditions, "[]config.AlertCondition"),
            // `ConditionLogic` — `json:"condition_logic"` (`alerts.go:74`): `string`
            14 => d.string(&mut self.condition_logic, "string"),
            // `RepeatIntervalMin` — `json:"repeat_interval_minutes"` (`alerts.go:77`): `int`
            15 => d.int(&mut self.repeat_interval_minutes, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `AlertEvent` as `encoding/json` *decodes* it (`alerts.go:82`).
///
/// `KEYS` is 18 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for AlertEvent {
    const NAME: &'static str = "AlertEvent";
    const TYPE: &'static str = "config.AlertEvent";
    const KEYS: &'static [&'static str] = &[
        "id",
        "rule_id",
        "rule_name",
        "scope",
        "target_id",
        "target_name",
        "node_id",
        "metric",
        "value",
        "threshold",
        "severity",
        "status",
        "message",
        "started_at",
        "resolved_at",
        "conditions",
        "notify_count",
        "last_notified_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`alerts.go:83`): `string`
            0 => d.string(&mut self.id, "string"),
            // `RuleID` — `json:"rule_id"` (`alerts.go:84`): `string`
            1 => d.string(&mut self.rule_id, "string"),
            // `RuleName` — `json:"rule_name"` (`alerts.go:85`): `string`
            2 => d.string(&mut self.rule_name, "string"),
            // `Scope` — `json:"scope"` (`alerts.go:86`): `string`
            3 => d.string(&mut self.scope, "string"),
            // `TargetID` — `json:"target_id"` (`alerts.go:87`): `string`
            4 => d.string(&mut self.target_id, "string"),
            // `TargetName` — `json:"target_name"` (`alerts.go:88`): `string`
            5 => d.string(&mut self.target_name, "string"),
            // `NodeID` — `json:"node_id"` (`alerts.go:89`): `string`
            6 => d.string(&mut self.node_id, "string"),
            // `Metric` — `json:"metric"` (`alerts.go:90`): `string`
            7 => d.string(&mut self.metric, "string"),
            // `Value` — `json:"value"` (`alerts.go:91`): `float64`
            8 => d.float(&mut self.value, "float64"),
            // `Threshold` — `json:"threshold"` (`alerts.go:92`): `float64`
            9 => d.float(&mut self.threshold, "float64"),
            // `Severity` — `json:"severity"` (`alerts.go:93`): `string`
            10 => d.string(&mut self.severity, "string"),
            // `Status` — `json:"status"` (`alerts.go:94`): `string`
            11 => d.string(&mut self.status, "string"),
            // `Message` — `json:"message"` (`alerts.go:95`): `string`
            12 => d.string(&mut self.message, "string"),
            // `StartedAt` — `json:"started_at"` (`alerts.go:96`): `string`
            13 => d.string(&mut self.started_at, "string"),
            // `ResolvedAt` — `json:"resolved_at"` (`alerts.go:97`): `string`
            14 => d.string(&mut self.resolved_at, "string"),
            // `Conditions` — `json:"conditions"` (`alerts.go:100`): `[]AlertConditionReading`
            15 => d.struct_vec(&mut self.conditions, "[]config.AlertConditionReading"),
            // `NotifyCount` — `json:"notify_count"` (`alerts.go:102`): `int`
            16 => d.int(&mut self.notify_count, "int"),
            // `LastNotifiedAt` — `json:"last_notified_at"` (`alerts.go:105`): `string`
            17 => d.string(&mut self.last_notified_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `LoadBalancer` as `encoding/json` *decodes* it (`loadbalancer.go:33`).
///
/// `KEYS` is 13 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for LoadBalancer {
    const NAME: &'static str = "LoadBalancer";
    const TYPE: &'static str = "config.LoadBalancer";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "node_id",
        "bind_address",
        "listen_port",
        "protocol",
        "stickiness",
        "cookie_name",
        "backends",
        "health_check",
        "enabled",
        "created_at",
        "updated_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`loadbalancer.go:34`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`loadbalancer.go:35`): `string`
            1 => d.string(&mut self.name, "string"),
            // `NodeID` — `json:"node_id"` (`loadbalancer.go:36`): `string`
            2 => d.string(&mut self.node_id, "string"),
            // `BindAddress` — `json:"bind_address"` (`loadbalancer.go:37`): `string`
            3 => d.string(&mut self.bind_address, "string"),
            // `ListenPort` — `json:"listen_port"` (`loadbalancer.go:38`): `int`
            4 => d.int(&mut self.listen_port, "int"),
            // `Protocol` — `json:"protocol"` (`loadbalancer.go:39`): `string`
            5 => d.string(&mut self.protocol, "string"),
            // `Stickiness` — `json:"stickiness"` (`loadbalancer.go:41`): `string`
            6 => d.string(&mut self.stickiness, "string"),
            // `CookieName` — `json:"cookie_name"` (`loadbalancer.go:43`): `string`
            7 => d.string(&mut self.cookie_name, "string"),
            // `Backends` — `json:"backends"` (`loadbalancer.go:44`): `[]LBBackend`
            8 => d.struct_vec(&mut self.backends, "[]config.LBBackend"),
            // `HealthCheck` — `json:"health_check"` (`loadbalancer.go:45`): `LBHealthCheck`
            9 => d.struct_(&mut self.health_check),
            // `Enabled` — `json:"enabled"` (`loadbalancer.go:46`): `bool`
            10 => d.bool_(&mut self.enabled, "bool"),
            // `CreatedAt` — `json:"created_at"` (`loadbalancer.go:47`): `string`
            11 => d.string(&mut self.created_at, "string"),
            // `UpdatedAt` — `json:"updated_at"` (`loadbalancer.go:48`): `string`
            12 => d.string(&mut self.updated_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `LBBackend` as `encoding/json` *decodes* it (`loadbalancer.go:11`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for LBBackend {
    const NAME: &'static str = "LBBackend";
    const TYPE: &'static str = "config.LBBackend";
    const KEYS: &'static [&'static str] = &[
        "container_id",
        "address",
        "network",
        "port",
        "weight",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ContainerID` — `json:"container_id"` (`loadbalancer.go:13`): `int`
            0 => d.int(&mut self.container_id, "int"),
            // `Address` — `json:"address"` (`loadbalancer.go:14`): `string`
            1 => d.string(&mut self.address, "string"),
            // `Network` — `json:"network"` (`loadbalancer.go:16`): `string`
            2 => d.string(&mut self.network, "string"),
            // `Port` — `json:"port"` (`loadbalancer.go:17`): `int`
            3 => d.int(&mut self.port, "int"),
            // `Weight` — `json:"weight"` (`loadbalancer.go:18`): `int`
            4 => d.int(&mut self.weight, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `LBHealthCheck` as `encoding/json` *decodes* it (`loadbalancer.go:21`).
///
/// `KEYS` is 7 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for LBHealthCheck {
    const NAME: &'static str = "LBHealthCheck";
    const TYPE: &'static str = "config.LBHealthCheck";
    const KEYS: &'static [&'static str] = &[
        "protocol",
        "expect_status",
        "path",
        "interval_sec",
        "timeout_sec",
        "rise",
        "fall",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Protocol` — `json:"protocol"` (`loadbalancer.go:23`): `string`
            0 => d.string(&mut self.protocol, "string"),
            // `ExpectStatus` — `json:"expect_status"` (`loadbalancer.go:25`): `int`
            1 => d.int(&mut self.expect_status, "int"),
            // `Path` — `json:"path"` (`loadbalancer.go:26`): `string`
            2 => d.string(&mut self.path, "string"),
            // `IntervalSec` — `json:"interval_sec"` (`loadbalancer.go:27`): `int`
            3 => d.int(&mut self.interval_sec, "int"),
            // `TimeoutSec` — `json:"timeout_sec"` (`loadbalancer.go:28`): `int`
            4 => d.int(&mut self.timeout_sec, "int"),
            // `Rise` — `json:"rise"` (`loadbalancer.go:29`): `int`
            5 => d.int(&mut self.rise, "int"),
            // `Fall` — `json:"fall"` (`loadbalancer.go:30`): `int`
            6 => d.int(&mut self.fall, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `NotificationConfig` as `encoding/json` *decodes* it (`config.go:2071`).
///
/// `KEYS` is 11 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for NotificationConfig {
    const NAME: &'static str = "NotificationConfig";
    const TYPE: &'static str = "config.NotificationConfig";
    const KEYS: &'static [&'static str] = &[
        "security_alerts_enabled",
        "min_severity",
        "webhook_url",
        "webhook_secret",
        "smtp_enabled",
        "smtp_server",
        "smtp_port",
        "smtp_user",
        "smtp_password",
        "smtp_from",
        "smtp_to",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `SecurityAlertsEnabled` — `json:"security_alerts_enabled"` (`config.go:2072`): `bool`
            0 => d.bool_(&mut self.security_alerts_enabled, "bool"),
            // `MinSeverity` — `json:"min_severity"` (`config.go:2073`): `string`
            1 => d.string(&mut self.min_severity, "string"),
            // `WebhookURL` — `json:"webhook_url"` (`config.go:2074`): `string`
            2 => d.string(&mut self.webhook_url, "string"),
            // `WebhookSecret` — `json:"webhook_secret"` (`config.go:2077`): `string`
            3 => d.string(&mut self.webhook_secret, "string"),
            // `SMTPEnabled` — `json:"smtp_enabled"` (`config.go:2078`): `bool`
            4 => d.bool_(&mut self.smtp_enabled, "bool"),
            // `SMTPServer` — `json:"smtp_server"` (`config.go:2079`): `string`
            5 => d.string(&mut self.smtp_server, "string"),
            // `SMTPPort` — `json:"smtp_port"` (`config.go:2080`): `int`
            6 => d.int(&mut self.smtp_port, "int"),
            // `SMTPUser` — `json:"smtp_user"` (`config.go:2081`): `string`
            7 => d.string(&mut self.smtp_user, "string"),
            // `SMTPPassword` — `json:"smtp_password"` (`config.go:2082`): `string`
            8 => d.string(&mut self.smtp_password, "string"),
            // `SMTPFrom` — `json:"smtp_from"` (`config.go:2083`): `string`
            9 => d.string(&mut self.smtp_from, "string"),
            // `SMTPTo` — `json:"smtp_to"` (`config.go:2084`): `string`
            10 => d.string(&mut self.smtp_to, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `SMTPSettings` as `encoding/json` *decodes* it (`config.go:1965`).
///
/// `KEYS` is 7 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for SMTPSettings {
    const NAME: &'static str = "SMTPSettings";
    const TYPE: &'static str = "config.SMTPSettings";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "host",
        "port",
        "username",
        "password",
        "from",
        "tls_mode",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`config.go:1966`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `Host` — `json:"host"` (`config.go:1967`): `string`
            1 => d.string(&mut self.host, "string"),
            // `Port` — `json:"port"` (`config.go:1968`): `int`
            2 => d.int(&mut self.port, "int"),
            // `Username` — `json:"username"` (`config.go:1969`): `string`
            3 => d.string(&mut self.username, "string"),
            // `Password` — `json:"password"` (`config.go:1970`): `string`
            4 => d.string(&mut self.password, "string"),
            // `From` — `json:"from"` (`config.go:1971`): `string`
            5 => d.string(&mut self.from, "string"),
            // `TLSMode` — `json:"tls_mode"` (`config.go:1973`): `string`
            6 => d.string(&mut self.tls_mode, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `DDNSSettings` as `encoding/json` *decodes* it (`config.go:1979`).
///
/// `KEYS` is 6 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for DDNSSettings {
    const NAME: &'static str = "DDNSSettings";
    const TYPE: &'static str = "config.DDNSSettings";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "provider",
        "zone",
        "api_token",
        "record_template",
        "auth_header",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`config.go:1980`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `Provider` — `json:"provider"` (`config.go:1982`): `string`
            1 => d.string(&mut self.provider, "string"),
            // `Zone` — `json:"zone"` (`config.go:1985`): `string`
            2 => d.string(&mut self.zone, "string"),
            // `APIToken` — `json:"api_token"` (`config.go:1987`): `string`
            3 => d.string(&mut self.api_token, "string"),
            // `RecordTemplate` — `json:"record_template"` (`config.go:1990`): `string`
            4 => d.string(&mut self.record_template, "string"),
            // `AuthHeader` — `json:"auth_header"` (`config.go:1992`): `string`
            5 => d.string(&mut self.auth_header, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `RDNSSettings` as `encoding/json` *decodes* it (`config.go:2008`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for RDNSSettings {
    const NAME: &'static str = "RDNSSettings";
    const TYPE: &'static str = "config.RDNSSettings";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "api_base",
        "api_token",
        "zones",
        "ttl",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`config.go:2009`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `APIBase` — `json:"api_base"` (`config.go:2011`): `string`
            1 => d.string(&mut self.api_base, "string"),
            // `APIToken` — `json:"api_token"` (`config.go:2013`): `string`
            2 => d.string(&mut self.api_token, "string"),
            // `Zones` — `json:"zones"` (`config.go:2016`): `[]string`
            3 => d.strings(&mut self.zones, "[]string"),
            // `TTL` — `json:"ttl"` (`config.go:2018`): `int`
            4 => d.int(&mut self.ttl, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `MigrationPolicy` as `encoding/json` *decodes* it (`migration_policy.go:16`).
///
/// `KEYS` is 9 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for MigrationPolicy {
    const NAME: &'static str = "MigrationPolicy";
    const TYPE: &'static str = "config.MigrationPolicy";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "execute",
        "acknowledged",
        "failover_seconds",
        "takeover_running",
        "rebalance_load_per_cpu",
        "migrate_back_seconds",
        "cooldown_seconds",
        "max_per_hour",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`migration_policy.go:17`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `Execute` — `json:"execute"` (`migration_policy.go:19`): `bool`
            1 => d.bool_(&mut self.execute, "bool"),
            // `Acknowledged` — `json:"acknowledged"` (`migration_policy.go:21`): `bool`
            2 => d.bool_(&mut self.acknowledged, "bool"),
            // `FailoverSeconds` — `json:"failover_seconds"` (`migration_policy.go:24`): `int`
            3 => d.int(&mut self.failover_seconds, "int"),
            // `TakeoverRunning` — `json:"takeover_running"` (`migration_policy.go:30`): `bool`
            4 => d.bool_(&mut self.takeover_running, "bool"),
            // `RebalanceLoadPerCPU` — `json:"rebalance_load_per_cpu"` (`migration_policy.go:33`): `float64`
            5 => d.float(&mut self.rebalance_load_per_cpu, "float64"),
            // `MigrateBackSeconds` — `json:"migrate_back_seconds"` (`migration_policy.go:36`): `int`
            6 => d.int(&mut self.migrate_back_seconds, "int"),
            // `CooldownSeconds` — `json:"cooldown_seconds"` (`migration_policy.go:38`): `int`
            7 => d.int(&mut self.cooldown_seconds, "int"),
            // `MaxPerHour` — `json:"max_per_hour"` (`migration_policy.go:40`): `int`
            8 => d.int(&mut self.max_per_hour, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `MigrationRecord` as `encoding/json` *decodes* it (`migration_policy.go:129`).
///
/// `KEYS` is 19 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for MigrationRecord {
    const NAME: &'static str = "MigrationRecord";
    const TYPE: &'static str = "config.MigrationRecord";
    const KEYS: &'static [&'static str] = &[
        "id",
        "kind",
        "status",
        "container_id",
        "container_name",
        "from_node_id",
        "from_node_name",
        "to_node_id",
        "to_node_name",
        "origin_node_id",
        "origin_node_name",
        "reason",
        "note",
        "auto",
        "created_at",
        "updated_at",
        "executed_at",
        "agent_task_id",
        "error",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`migration_policy.go:130`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Kind` — `json:"kind"` (`migration_policy.go:131`): `string`
            1 => d.string(&mut self.kind, "string"),
            // `Status` — `json:"status"` (`migration_policy.go:132`): `string`
            2 => d.string(&mut self.status, "string"),
            // `ContainerID` — `json:"container_id"` (`migration_policy.go:133`): `int`
            3 => d.int(&mut self.container_id, "int"),
            // `ContainerName` — `json:"container_name"` (`migration_policy.go:134`): `string`
            4 => d.string(&mut self.container_name, "string"),
            // `FromNodeID` — `json:"from_node_id"` (`migration_policy.go:135`): `string`
            5 => d.string(&mut self.from_node_id, "string"),
            // `FromNodeName` — `json:"from_node_name"` (`migration_policy.go:136`): `string`
            6 => d.string(&mut self.from_node_name, "string"),
            // `ToNodeID` — `json:"to_node_id"` (`migration_policy.go:137`): `string`
            7 => d.string(&mut self.to_node_id, "string"),
            // `ToNodeName` — `json:"to_node_name"` (`migration_policy.go:138`): `string`
            8 => d.string(&mut self.to_node_name, "string"),
            // `OriginNodeID` — `json:"origin_node_id"` (`migration_policy.go:140`): `string`
            9 => d.string(&mut self.origin_node_id, "string"),
            // `OriginNodeName` — `json:"origin_node_name"` (`migration_policy.go:141`): `string`
            10 => d.string(&mut self.origin_node_name, "string"),
            // `Reason` — `json:"reason"` (`migration_policy.go:142`): `string`
            11 => d.string(&mut self.reason, "string"),
            // `Note` — `json:"note"` (`migration_policy.go:145`): `string`
            12 => d.string(&mut self.note, "string"),
            // `Auto` — `json:"auto"` (`migration_policy.go:147`): `bool`
            13 => d.bool_(&mut self.auto, "bool"),
            // `CreatedAt` — `json:"created_at"` (`migration_policy.go:148`): `string`
            14 => d.string(&mut self.created_at, "string"),
            // `UpdatedAt` — `json:"updated_at"` (`migration_policy.go:149`): `string`
            15 => d.string(&mut self.updated_at, "string"),
            // `ExecutedAt` — `json:"executed_at"` (`migration_policy.go:150`): `string`
            16 => d.string(&mut self.executed_at, "string"),
            // `AgentTaskID` — `json:"agent_task_id"` (`migration_policy.go:151`): `string`
            17 => d.string(&mut self.agent_task_id, "string"),
            // `Error` — `json:"error"` (`migration_policy.go:152`): `string`
            18 => d.string(&mut self.error, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}
