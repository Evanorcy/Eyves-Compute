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

use super::observe::*;

/// `AlertCondition` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_alert_condition(value: &AlertCondition, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Metric" => fingerprint(&value.metric),
        "Operator" => fingerprint(&value.operator),
        "Threshold" => fingerprint(&value.threshold),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `AlertConditionReading` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_alert_condition_reading(value: &AlertConditionReading, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Metric" => fingerprint(&value.metric),
        "Operator" => fingerprint(&value.operator),
        "Threshold" => fingerprint(&value.threshold),
        "Value" => fingerprint(&value.value),
        "Known" => fingerprint(&value.known),
        "Holds" => fingerprint(&value.holds),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `AlertRule` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_alert_rule(value: &AlertRule, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Scope" => fingerprint(&value.scope),
        "Metric" => fingerprint(&value.metric),
        "Operator" => fingerprint(&value.operator),
        "Threshold" => fingerprint(&value.threshold),
        "ForSeconds" => fingerprint(&value.for_seconds),
        "Severity" => fingerprint(&value.severity),
        "NodeIDs" => fingerprint(&value.node_ids),
        "Enabled" => fingerprint(&value.enabled),
        "Notify" => fingerprint(&value.notify),
        "CreatedAt" => fingerprint(&value.created_at),
        "UpdatedAt" => fingerprint(&value.updated_at),
        "Conditions" => fingerprint(&value.conditions),
        "ConditionLogic" => fingerprint(&value.condition_logic),
        "RepeatIntervalMin" => fingerprint(&value.repeat_interval_minutes),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `AlertEvent` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_alert_event(value: &AlertEvent, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "RuleID" => fingerprint(&value.rule_id),
        "RuleName" => fingerprint(&value.rule_name),
        "Scope" => fingerprint(&value.scope),
        "TargetID" => fingerprint(&value.target_id),
        "TargetName" => fingerprint(&value.target_name),
        "NodeID" => fingerprint(&value.node_id),
        "Metric" => fingerprint(&value.metric),
        "Value" => fingerprint(&value.value),
        "Threshold" => fingerprint(&value.threshold),
        "Severity" => fingerprint(&value.severity),
        "Status" => fingerprint(&value.status),
        "Message" => fingerprint(&value.message),
        "StartedAt" => fingerprint(&value.started_at),
        "ResolvedAt" => fingerprint(&value.resolved_at),
        "Conditions" => fingerprint(&value.conditions),
        "NotifyCount" => fingerprint(&value.notify_count),
        "LastNotifiedAt" => fingerprint(&value.last_notified_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `LoadBalancer` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_load_balancer(value: &LoadBalancer, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "NodeID" => fingerprint(&value.node_id),
        "BindAddress" => fingerprint(&value.bind_address),
        "ListenPort" => fingerprint(&value.listen_port),
        "Protocol" => fingerprint(&value.protocol),
        "Stickiness" => fingerprint(&value.stickiness),
        "CookieName" => fingerprint(&value.cookie_name),
        "Backends" => fingerprint(&value.backends),
        "HealthCheck" => fingerprint(&value.health_check),
        "Enabled" => fingerprint(&value.enabled),
        "CreatedAt" => fingerprint(&value.created_at),
        "UpdatedAt" => fingerprint(&value.updated_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `LBBackend` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_lb_backend(value: &LBBackend, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ContainerID" => fingerprint(&value.container_id),
        "Address" => fingerprint(&value.address),
        "Network" => fingerprint(&value.network),
        "Port" => fingerprint(&value.port),
        "Weight" => fingerprint(&value.weight),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `LBHealthCheck` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_lb_health_check(value: &LBHealthCheck, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Protocol" => fingerprint(&value.protocol),
        "ExpectStatus" => fingerprint(&value.expect_status),
        "Path" => fingerprint(&value.path),
        "IntervalSec" => fingerprint(&value.interval_sec),
        "TimeoutSec" => fingerprint(&value.timeout_sec),
        "Rise" => fingerprint(&value.rise),
        "Fall" => fingerprint(&value.fall),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `NotificationConfig` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_notification_config(value: &NotificationConfig, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "SecurityAlertsEnabled" => fingerprint(&value.security_alerts_enabled),
        "MinSeverity" => fingerprint(&value.min_severity),
        "WebhookURL" => fingerprint(&value.webhook_url),
        "WebhookSecret" => fingerprint(&value.webhook_secret),
        "SMTPEnabled" => fingerprint(&value.smtp_enabled),
        "SMTPServer" => fingerprint(&value.smtp_server),
        "SMTPPort" => fingerprint(&value.smtp_port),
        "SMTPUser" => fingerprint(&value.smtp_user),
        "SMTPPassword" => fingerprint(&value.smtp_password),
        "SMTPFrom" => fingerprint(&value.smtp_from),
        "SMTPTo" => fingerprint(&value.smtp_to),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `SMTPSettings` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_smtp_settings(value: &SMTPSettings, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "Host" => fingerprint(&value.host),
        "Port" => fingerprint(&value.port),
        "Username" => fingerprint(&value.username),
        "Password" => fingerprint(&value.password),
        "From" => fingerprint(&value.from),
        "TLSMode" => fingerprint(&value.tls_mode),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `DDNSSettings` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_ddns_settings(value: &DDNSSettings, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "Provider" => fingerprint(&value.provider),
        "Zone" => fingerprint(&value.zone),
        "APIToken" => fingerprint(&value.api_token),
        "RecordTemplate" => fingerprint(&value.record_template),
        "AuthHeader" => fingerprint(&value.auth_header),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `RDNSSettings` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_rdns_settings(value: &RDNSSettings, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "APIBase" => fingerprint(&value.api_base),
        "APIToken" => fingerprint(&value.api_token),
        "Zones" => fingerprint(&value.zones),
        "TTL" => fingerprint(&value.ttl),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `MigrationPolicy` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_migration_policy(value: &MigrationPolicy, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "Execute" => fingerprint(&value.execute),
        "Acknowledged" => fingerprint(&value.acknowledged),
        "FailoverSeconds" => fingerprint(&value.failover_seconds),
        "TakeoverRunning" => fingerprint(&value.takeover_running),
        "RebalanceLoadPerCPU" => fingerprint(&value.rebalance_load_per_cpu),
        "MigrateBackSeconds" => fingerprint(&value.migrate_back_seconds),
        "CooldownSeconds" => fingerprint(&value.cooldown_seconds),
        "MaxPerHour" => fingerprint(&value.max_per_hour),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `MigrationRecord` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_migration_record(value: &MigrationRecord, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Kind" => fingerprint(&value.kind),
        "Status" => fingerprint(&value.status),
        "ContainerID" => fingerprint(&value.container_id),
        "ContainerName" => fingerprint(&value.container_name),
        "FromNodeID" => fingerprint(&value.from_node_id),
        "FromNodeName" => fingerprint(&value.from_node_name),
        "ToNodeID" => fingerprint(&value.to_node_id),
        "ToNodeName" => fingerprint(&value.to_node_name),
        "OriginNodeID" => fingerprint(&value.origin_node_id),
        "OriginNodeName" => fingerprint(&value.origin_node_name),
        "Reason" => fingerprint(&value.reason),
        "Note" => fingerprint(&value.note),
        "Auto" => fingerprint(&value.auto),
        "CreatedAt" => fingerprint(&value.created_at),
        "UpdatedAt" => fingerprint(&value.updated_at),
        "ExecutedAt" => fingerprint(&value.executed_at),
        "AgentTaskID" => fingerprint(&value.agent_task_id),
        "Error" => fingerprint(&value.error),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `(struct, op, path)` for this group's structs — the three input columns of
/// `cfg_fingerprint.csv`. `None` means this tree has no builder for that pair, which is a
/// generator bug rather than a Go divergence.
pub fn project(name: &str, op: &str, path: &str) -> Option<String> {
    match name {
        "AlertCondition" => match op {
            "zero" => fp_project_alert_condition(&AlertCondition::default(), path),
            "empty" => fp_project_alert_condition(&empty_alert_condition(), path),
            "full" => fp_project_alert_condition(&full_alert_condition(), path),
            "omit" => fp_project_alert_condition(&omit_alert_condition(), path),
            "lit" => fp_project_alert_condition(&lit_alert_condition(), path),
            _ => None,
        },
        "AlertConditionReading" => match op {
            "zero" => fp_project_alert_condition_reading(&AlertConditionReading::default(), path),
            "empty" => fp_project_alert_condition_reading(&empty_alert_condition_reading(), path),
            "full" => fp_project_alert_condition_reading(&full_alert_condition_reading(), path),
            "omit" => fp_project_alert_condition_reading(&omit_alert_condition_reading(), path),
            "lit" => fp_project_alert_condition_reading(&lit_alert_condition_reading(), path),
            _ => None,
        },
        "AlertRule" => match op {
            "zero" => fp_project_alert_rule(&AlertRule::default(), path),
            "empty" => fp_project_alert_rule(&empty_alert_rule(), path),
            "full" => fp_project_alert_rule(&full_alert_rule(), path),
            "omit" => fp_project_alert_rule(&omit_alert_rule(), path),
            "lit" => fp_project_alert_rule(&lit_alert_rule(), path),
            _ => None,
        },
        "AlertEvent" => match op {
            "zero" => fp_project_alert_event(&AlertEvent::default(), path),
            "empty" => fp_project_alert_event(&empty_alert_event(), path),
            "full" => fp_project_alert_event(&full_alert_event(), path),
            "omit" => fp_project_alert_event(&omit_alert_event(), path),
            "lit" => fp_project_alert_event(&lit_alert_event(), path),
            _ => None,
        },
        "LoadBalancer" => match op {
            "zero" => fp_project_load_balancer(&LoadBalancer::default(), path),
            "empty" => fp_project_load_balancer(&empty_load_balancer(), path),
            "full" => fp_project_load_balancer(&full_load_balancer(), path),
            "omit" => fp_project_load_balancer(&omit_load_balancer(), path),
            "lit" => fp_project_load_balancer(&lit_load_balancer(), path),
            _ => None,
        },
        "LBBackend" => match op {
            "zero" => fp_project_lb_backend(&LBBackend::default(), path),
            "empty" => fp_project_lb_backend(&empty_lb_backend(), path),
            "full" => fp_project_lb_backend(&full_lb_backend(), path),
            "omit" => fp_project_lb_backend(&omit_lb_backend(), path),
            "lit" => fp_project_lb_backend(&lit_lb_backend(), path),
            _ => None,
        },
        "LBHealthCheck" => match op {
            "zero" => fp_project_lb_health_check(&LBHealthCheck::default(), path),
            "empty" => fp_project_lb_health_check(&empty_lb_health_check(), path),
            "full" => fp_project_lb_health_check(&full_lb_health_check(), path),
            "omit" => fp_project_lb_health_check(&omit_lb_health_check(), path),
            "lit" => fp_project_lb_health_check(&lit_lb_health_check(), path),
            _ => None,
        },
        "NotificationConfig" => match op {
            "zero" => fp_project_notification_config(&NotificationConfig::default(), path),
            "empty" => fp_project_notification_config(&empty_notification_config(), path),
            "full" => fp_project_notification_config(&full_notification_config(), path),
            "omit" => fp_project_notification_config(&omit_notification_config(), path),
            "lit" => fp_project_notification_config(&lit_notification_config(), path),
            _ => None,
        },
        "SMTPSettings" => match op {
            "zero" => fp_project_smtp_settings(&SMTPSettings::default(), path),
            "empty" => fp_project_smtp_settings(&empty_smtp_settings(), path),
            "full" => fp_project_smtp_settings(&full_smtp_settings(), path),
            "omit" => fp_project_smtp_settings(&omit_smtp_settings(), path),
            "lit" => fp_project_smtp_settings(&lit_smtp_settings(), path),
            _ => None,
        },
        "DDNSSettings" => match op {
            "zero" => fp_project_ddns_settings(&DDNSSettings::default(), path),
            "empty" => fp_project_ddns_settings(&empty_ddns_settings(), path),
            "full" => fp_project_ddns_settings(&full_ddns_settings(), path),
            "omit" => fp_project_ddns_settings(&omit_ddns_settings(), path),
            "lit" => fp_project_ddns_settings(&lit_ddns_settings(), path),
            _ => None,
        },
        "RDNSSettings" => match op {
            "zero" => fp_project_rdns_settings(&RDNSSettings::default(), path),
            "empty" => fp_project_rdns_settings(&empty_rdns_settings(), path),
            "full" => fp_project_rdns_settings(&full_rdns_settings(), path),
            "omit" => fp_project_rdns_settings(&omit_rdns_settings(), path),
            "lit" => fp_project_rdns_settings(&lit_rdns_settings(), path),
            _ => None,
        },
        "MigrationPolicy" => match op {
            "zero" => fp_project_migration_policy(&MigrationPolicy::default(), path),
            "empty" => fp_project_migration_policy(&empty_migration_policy(), path),
            "full" => fp_project_migration_policy(&full_migration_policy(), path),
            "omit" => fp_project_migration_policy(&omit_migration_policy(), path),
            "lit" => fp_project_migration_policy(&lit_migration_policy(), path),
            _ => None,
        },
        "MigrationRecord" => match op {
            "zero" => fp_project_migration_record(&MigrationRecord::default(), path),
            "empty" => fp_project_migration_record(&empty_migration_record(), path),
            "full" => fp_project_migration_record(&full_migration_record(), path),
            "omit" => fp_project_migration_record(&omit_migration_record(), path),
            "lit" => fp_project_migration_record(&lit_migration_record(), path),
            _ => None,
        },
        _ => None,
    }
}
