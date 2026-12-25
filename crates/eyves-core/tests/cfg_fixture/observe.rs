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

//! `observe.rs`'s structs in every shape that needs a named constructor.

use eyves_core::cfg_model::*;


/// `AlertCondition` as `cfg_model.csv`'s `empty` row describes it (`alerts.go:36`).
pub fn empty_alert_condition() -> AlertCondition {
    AlertCondition::default()
}

/// `AlertCondition` as `cfg_model.csv`'s `full` row describes it (`alerts.go:36`).
pub fn full_alert_condition() -> AlertCondition {
    AlertCondition {
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        operator: "operator\x7f\x01<>&\"\\\té\n".to_string(),
        threshold: -0.0,
        ..Default::default()
    }
}

/// `AlertCondition` as `cfg_model.csv`'s `omit` row describes it (`alerts.go:36`).
pub fn omit_alert_condition() -> AlertCondition {
    AlertCondition::default()
}

/// `AlertCondition` as `cfg_model.csv`'s `lit` row describes it (`alerts.go:36`).
pub fn lit_alert_condition() -> AlertCondition {
    AlertCondition {
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        operator: "operator\x7f\x01<>&\"\\\té\n".to_string(),
        threshold: -0.0,
        ..Default::default()
    }
}

/// `AlertConditionReading` as `cfg_model.csv`'s `empty` row describes it (`alerts.go:45`).
pub fn empty_alert_condition_reading() -> AlertConditionReading {
    AlertConditionReading::default()
}

/// `AlertConditionReading` as `cfg_model.csv`'s `full` row describes it (`alerts.go:45`).
pub fn full_alert_condition_reading() -> AlertConditionReading {
    AlertConditionReading {
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        operator: "operator\x7f\x01<>&\"\\\té\n".to_string(),
        threshold: -0.0,
        value: 1e21,
        known: true,
        holds: false,
        ..Default::default()
    }
}

/// `AlertConditionReading` as `cfg_model.csv`'s `omit` row describes it (`alerts.go:45`).
pub fn omit_alert_condition_reading() -> AlertConditionReading {
    AlertConditionReading::default()
}

/// `AlertConditionReading` as `cfg_model.csv`'s `lit` row describes it (`alerts.go:45`).
pub fn lit_alert_condition_reading() -> AlertConditionReading {
    AlertConditionReading {
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        operator: "operator\x7f\x01<>&\"\\\té\n".to_string(),
        threshold: -0.0,
        value: 1e21,
        known: true,
        holds: false,
        ..Default::default()
    }
}

/// `AlertRule` as `cfg_model.csv`'s `empty` row describes it (`alerts.go:55`).
pub fn empty_alert_rule() -> AlertRule {
    AlertRule {
        node_ids: Some(Vec::new()),
        conditions: Some(Vec::new()),
        ..Default::default()
    }
}

/// `AlertRule` as `cfg_model.csv`'s `full` row describes it (`alerts.go:55`).
pub fn full_alert_rule() -> AlertRule {
    AlertRule {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        scope: "scope\x7f\x01<>&\"\\\té\n".to_string(),
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        operator: "operator\x7f\x01<>&\"\\\té\n".to_string(),
        threshold: -1.25,
        for_seconds: 13,
        severity: "severity\x7f\x01<>&\"\\\té\n".to_string(),
        node_ids: Some(vec!["node_ids\x7f\x01<>&\"\\\té\n".to_string(), "node_ids2\x7f\x01<>&\"\\\té\n".to_string(), "node_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        enabled: true,
        notify: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        conditions: Some(vec![super::observe::full_alert_condition(), super::observe::full_alert_condition(), super::observe::full_alert_condition()]),
        condition_logic: "condition_logic\x7f\x01<>&\"\\\té\n".to_string(),
        repeat_interval_minutes: -16,
        ..Default::default()
    }
}

/// `AlertRule` as `cfg_model.csv`'s `omit` row describes it (`alerts.go:55`).
pub fn omit_alert_rule() -> AlertRule {
    AlertRule {
        node_ids: Some(vec!["node_ids\x7f\x01<>&\"\\\té\n".to_string(), "node_ids2\x7f\x01<>&\"\\\té\n".to_string(), "node_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        conditions: Some(vec![super::observe::full_alert_condition(), super::observe::full_alert_condition(), super::observe::full_alert_condition()]),
        condition_logic: "condition_logic\x7f\x01<>&\"\\\té\n".to_string(),
        repeat_interval_minutes: -16,
        ..Default::default()
    }
}

/// `AlertRule` as `cfg_model.csv`'s `lit` row describes it (`alerts.go:55`).
pub fn lit_alert_rule() -> AlertRule {
    AlertRule {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        scope: "scope\x7f\x01<>&\"\\\té\n".to_string(),
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        operator: "operator\x7f\x01<>&\"\\\té\n".to_string(),
        threshold: -1.25,
        for_seconds: 13,
        severity: "severity\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: true,
        notify: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        condition_logic: "condition_logic\x7f\x01<>&\"\\\té\n".to_string(),
        repeat_interval_minutes: -16,
        ..Default::default()
    }
}

/// `AlertEvent` as `cfg_model.csv`'s `empty` row describes it (`alerts.go:82`).
pub fn empty_alert_event() -> AlertEvent {
    AlertEvent {
        conditions: Some(Vec::new()),
        ..Default::default()
    }
}

/// `AlertEvent` as `cfg_model.csv`'s `full` row describes it (`alerts.go:82`).
pub fn full_alert_event() -> AlertEvent {
    AlertEvent {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        rule_id: "rule_id\x7f\x01<>&\"\\\té\n".to_string(),
        rule_name: "rule_name\x7f\x01<>&\"\\\té\n".to_string(),
        scope: "scope\x7f\x01<>&\"\\\té\n".to_string(),
        target_id: "target_id\x7f\x01<>&\"\\\té\n".to_string(),
        target_name: "target_name\x7f\x01<>&\"\\\té\n".to_string(),
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        value: 1.5,
        threshold: -1.25,
        severity: "severity\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        message: "message\x7f\x01<>&\"\\\té\n".to_string(),
        started_at: "started_at\x7f\x01<>&\"\\\té\n".to_string(),
        resolved_at: "resolved_at\x7f\x01<>&\"\\\té\n".to_string(),
        conditions: Some(vec![super::observe::full_alert_condition_reading(), super::observe::full_alert_condition_reading(), super::observe::full_alert_condition_reading()]),
        notify_count: 23,
        last_notified_at: "last_notified_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `AlertEvent` as `cfg_model.csv`'s `omit` row describes it (`alerts.go:82`).
pub fn omit_alert_event() -> AlertEvent {
    AlertEvent {
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        resolved_at: "resolved_at\x7f\x01<>&\"\\\té\n".to_string(),
        conditions: Some(vec![super::observe::full_alert_condition_reading(), super::observe::full_alert_condition_reading(), super::observe::full_alert_condition_reading()]),
        notify_count: 23,
        last_notified_at: "last_notified_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `AlertEvent` as `cfg_model.csv`'s `lit` row describes it (`alerts.go:82`).
pub fn lit_alert_event() -> AlertEvent {
    AlertEvent {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        rule_id: "rule_id\x7f\x01<>&\"\\\té\n".to_string(),
        rule_name: "rule_name\x7f\x01<>&\"\\\té\n".to_string(),
        scope: "scope\x7f\x01<>&\"\\\té\n".to_string(),
        target_id: "target_id\x7f\x01<>&\"\\\té\n".to_string(),
        target_name: "target_name\x7f\x01<>&\"\\\té\n".to_string(),
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        metric: "metric\x7f\x01<>&\"\\\té\n".to_string(),
        value: 1.5,
        threshold: -1.25,
        severity: "severity\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        message: "message\x7f\x01<>&\"\\\té\n".to_string(),
        started_at: "started_at\x7f\x01<>&\"\\\té\n".to_string(),
        resolved_at: "resolved_at\x7f\x01<>&\"\\\té\n".to_string(),
        notify_count: 23,
        last_notified_at: "last_notified_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `LoadBalancer` as `cfg_model.csv`'s `empty` row describes it (`loadbalancer.go:33`).
pub fn empty_load_balancer() -> LoadBalancer {
    LoadBalancer {
        backends: Some(Vec::new()),
        ..Default::default()
    }
}

/// `LoadBalancer` as `cfg_model.csv`'s `full` row describes it (`loadbalancer.go:33`).
pub fn full_load_balancer() -> LoadBalancer {
    LoadBalancer {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        bind_address: "bind_address\x7f\x01<>&\"\\\té\n".to_string(),
        listen_port: 11,
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        stickiness: "stickiness\x7f\x01<>&\"\\\té\n".to_string(),
        cookie_name: "cookie_name\x7f\x01<>&\"\\\té\n".to_string(),
        backends: Some(vec![super::observe::full_lb_backend(), super::observe::full_lb_backend(), super::observe::full_lb_backend()]),
        health_check: super::observe::full_lb_health_check(),
        enabled: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `LoadBalancer` as `cfg_model.csv`'s `omit` row describes it (`loadbalancer.go:33`).
pub fn omit_load_balancer() -> LoadBalancer {
    LoadBalancer {
        bind_address: "bind_address\x7f\x01<>&\"\\\té\n".to_string(),
        stickiness: "stickiness\x7f\x01<>&\"\\\té\n".to_string(),
        cookie_name: "cookie_name\x7f\x01<>&\"\\\té\n".to_string(),
        health_check: super::observe::full_lb_health_check(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `LoadBalancer` as `cfg_model.csv`'s `lit` row describes it (`loadbalancer.go:33`).
pub fn lit_load_balancer() -> LoadBalancer {
    LoadBalancer {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        bind_address: "bind_address\x7f\x01<>&\"\\\té\n".to_string(),
        listen_port: 11,
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        stickiness: "stickiness\x7f\x01<>&\"\\\té\n".to_string(),
        cookie_name: "cookie_name\x7f\x01<>&\"\\\té\n".to_string(),
        health_check: super::observe::lit_lb_health_check(),
        enabled: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `LBBackend` as `cfg_model.csv`'s `empty` row describes it (`loadbalancer.go:11`).
pub fn empty_lb_backend() -> LBBackend {
    LBBackend::default()
}

/// `LBBackend` as `cfg_model.csv`'s `full` row describes it (`loadbalancer.go:11`).
pub fn full_lb_backend() -> LBBackend {
    LBBackend {
        container_id: 7,
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        network: "network\x7f\x01<>&\"\\\té\n".to_string(),
        port: -4,
        weight: 11,
        ..Default::default()
    }
}

/// `LBBackend` as `cfg_model.csv`'s `omit` row describes it (`loadbalancer.go:11`).
pub fn omit_lb_backend() -> LBBackend {
    LBBackend {
        container_id: 7,
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        network: "network\x7f\x01<>&\"\\\té\n".to_string(),
        weight: 11,
        ..Default::default()
    }
}

/// `LBBackend` as `cfg_model.csv`'s `lit` row describes it (`loadbalancer.go:11`).
pub fn lit_lb_backend() -> LBBackend {
    LBBackend {
        container_id: 7,
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        network: "network\x7f\x01<>&\"\\\té\n".to_string(),
        port: -4,
        weight: 11,
        ..Default::default()
    }
}

/// `LBHealthCheck` as `cfg_model.csv`'s `empty` row describes it (`loadbalancer.go:21`).
pub fn empty_lb_health_check() -> LBHealthCheck {
    LBHealthCheck::default()
}

/// `LBHealthCheck` as `cfg_model.csv`'s `full` row describes it (`loadbalancer.go:21`).
pub fn full_lb_health_check() -> LBHealthCheck {
    LBHealthCheck {
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        expect_status: 8,
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        interval_sec: -4,
        timeout_sec: 11,
        rise: 12,
        fall: 13,
        ..Default::default()
    }
}

/// `LBHealthCheck` as `cfg_model.csv`'s `omit` row describes it (`loadbalancer.go:21`).
pub fn omit_lb_health_check() -> LBHealthCheck {
    LBHealthCheck {
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        expect_status: 8,
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        interval_sec: -4,
        timeout_sec: 11,
        rise: 12,
        fall: 13,
        ..Default::default()
    }
}

/// `LBHealthCheck` as `cfg_model.csv`'s `lit` row describes it (`loadbalancer.go:21`).
pub fn lit_lb_health_check() -> LBHealthCheck {
    LBHealthCheck {
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        expect_status: 8,
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        interval_sec: -4,
        timeout_sec: 11,
        rise: 12,
        fall: 13,
        ..Default::default()
    }
}

/// `NotificationConfig` as `cfg_model.csv`'s `empty` row describes it (`config.go:2071`).
pub fn empty_notification_config() -> NotificationConfig {
    NotificationConfig::default()
}

/// `NotificationConfig` as `cfg_model.csv`'s `full` row describes it (`config.go:2071`).
pub fn full_notification_config() -> NotificationConfig {
    NotificationConfig {
        security_alerts_enabled: true,
        min_severity: "min_severity\x7f\x01<>&\"\\\té\n".to_string(),
        webhook_url: "webhook_url\x7f\x01<>&\"\\\té\n".to_string(),
        webhook_secret: "webhook_secret\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_enabled: true,
        smtp_server: "smtp_server\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_port: 13,
        smtp_user: "smtp_user\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_password: "smtp_password\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_from: "smtp_from\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_to: "smtp_to\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `NotificationConfig` as `cfg_model.csv`'s `omit` row describes it (`config.go:2071`).
pub fn omit_notification_config() -> NotificationConfig {
    NotificationConfig {
        webhook_url: "webhook_url\x7f\x01<>&\"\\\té\n".to_string(),
        webhook_secret: "webhook_secret\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_server: "smtp_server\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_user: "smtp_user\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_password: "smtp_password\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_from: "smtp_from\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_to: "smtp_to\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `NotificationConfig` as `cfg_model.csv`'s `lit` row describes it (`config.go:2071`).
pub fn lit_notification_config() -> NotificationConfig {
    NotificationConfig {
        security_alerts_enabled: true,
        min_severity: "min_severity\x7f\x01<>&\"\\\té\n".to_string(),
        webhook_url: "webhook_url\x7f\x01<>&\"\\\té\n".to_string(),
        webhook_secret: "webhook_secret\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_enabled: true,
        smtp_server: "smtp_server\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_port: 13,
        smtp_user: "smtp_user\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_password: "smtp_password\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_from: "smtp_from\x7f\x01<>&\"\\\té\n".to_string(),
        smtp_to: "smtp_to\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SMTPSettings` as `cfg_model.csv`'s `empty` row describes it (`config.go:1965`).
pub fn empty_smtp_settings() -> SMTPSettings {
    SMTPSettings::default()
}

/// `SMTPSettings` as `cfg_model.csv`'s `full` row describes it (`config.go:1965`).
pub fn full_smtp_settings() -> SMTPSettings {
    SMTPSettings {
        enabled: true,
        host: "host\x7f\x01<>&\"\\\té\n".to_string(),
        port: 9,
        username: "username\x7f\x01<>&\"\\\té\n".to_string(),
        password: "password\x7f\x01<>&\"\\\té\n".to_string(),
        from: "from\x7f\x01<>&\"\\\té\n".to_string(),
        tls_mode: "tls_mode\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SMTPSettings` as `cfg_model.csv`'s `omit` row describes it (`config.go:1965`).
pub fn omit_smtp_settings() -> SMTPSettings {
    SMTPSettings {
        username: "username\x7f\x01<>&\"\\\té\n".to_string(),
        password: "password\x7f\x01<>&\"\\\té\n".to_string(),
        tls_mode: "tls_mode\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SMTPSettings` as `cfg_model.csv`'s `lit` row describes it (`config.go:1965`).
pub fn lit_smtp_settings() -> SMTPSettings {
    SMTPSettings {
        enabled: true,
        host: "host\x7f\x01<>&\"\\\té\n".to_string(),
        port: 9,
        username: "username\x7f\x01<>&\"\\\té\n".to_string(),
        password: "password\x7f\x01<>&\"\\\té\n".to_string(),
        from: "from\x7f\x01<>&\"\\\té\n".to_string(),
        tls_mode: "tls_mode\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `DDNSSettings` as `cfg_model.csv`'s `empty` row describes it (`config.go:1979`).
pub fn empty_ddns_settings() -> DDNSSettings {
    DDNSSettings::default()
}

/// `DDNSSettings` as `cfg_model.csv`'s `full` row describes it (`config.go:1979`).
pub fn full_ddns_settings() -> DDNSSettings {
    DDNSSettings {
        enabled: true,
        provider: "provider\x7f\x01<>&\"\\\té\n".to_string(),
        zone: "zone\x7f\x01<>&\"\\\té\n".to_string(),
        api_token: "api_token\x7f\x01<>&\"\\\té\n".to_string(),
        record_template: "record_template\x7f\x01<>&\"\\\té\n".to_string(),
        auth_header: "auth_header\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `DDNSSettings` as `cfg_model.csv`'s `omit` row describes it (`config.go:1979`).
pub fn omit_ddns_settings() -> DDNSSettings {
    DDNSSettings {
        provider: "provider\x7f\x01<>&\"\\\té\n".to_string(),
        zone: "zone\x7f\x01<>&\"\\\té\n".to_string(),
        api_token: "api_token\x7f\x01<>&\"\\\té\n".to_string(),
        record_template: "record_template\x7f\x01<>&\"\\\té\n".to_string(),
        auth_header: "auth_header\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `DDNSSettings` as `cfg_model.csv`'s `lit` row describes it (`config.go:1979`).
pub fn lit_ddns_settings() -> DDNSSettings {
    DDNSSettings {
        enabled: true,
        provider: "provider\x7f\x01<>&\"\\\té\n".to_string(),
        zone: "zone\x7f\x01<>&\"\\\té\n".to_string(),
        api_token: "api_token\x7f\x01<>&\"\\\té\n".to_string(),
        record_template: "record_template\x7f\x01<>&\"\\\té\n".to_string(),
        auth_header: "auth_header\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `RDNSSettings` as `cfg_model.csv`'s `empty` row describes it (`config.go:2008`).
pub fn empty_rdns_settings() -> RDNSSettings {
    RDNSSettings {
        zones: Some(Vec::new()),
        ..Default::default()
    }
}

/// `RDNSSettings` as `cfg_model.csv`'s `full` row describes it (`config.go:2008`).
pub fn full_rdns_settings() -> RDNSSettings {
    RDNSSettings {
        enabled: true,
        api_base: "api_base\x7f\x01<>&\"\\\té\n".to_string(),
        api_token: "api_token\x7f\x01<>&\"\\\té\n".to_string(),
        zones: Some(vec!["zones\x7f\x01<>&\"\\\té\n".to_string(), "zones2\x7f\x01<>&\"\\\té\n".to_string(), "zones3\x7f\x01<>&\"\\\té\n".to_string()]),
        ttl: 11,
        ..Default::default()
    }
}

/// `RDNSSettings` as `cfg_model.csv`'s `omit` row describes it (`config.go:2008`).
pub fn omit_rdns_settings() -> RDNSSettings {
    RDNSSettings {
        api_base: "api_base\x7f\x01<>&\"\\\té\n".to_string(),
        api_token: "api_token\x7f\x01<>&\"\\\té\n".to_string(),
        zones: Some(vec!["zones\x7f\x01<>&\"\\\té\n".to_string(), "zones2\x7f\x01<>&\"\\\té\n".to_string(), "zones3\x7f\x01<>&\"\\\té\n".to_string()]),
        ttl: 11,
        ..Default::default()
    }
}

/// `RDNSSettings` as `cfg_model.csv`'s `lit` row describes it (`config.go:2008`).
pub fn lit_rdns_settings() -> RDNSSettings {
    RDNSSettings {
        enabled: true,
        api_base: "api_base\x7f\x01<>&\"\\\té\n".to_string(),
        api_token: "api_token\x7f\x01<>&\"\\\té\n".to_string(),
        ttl: 11,
        ..Default::default()
    }
}

/// `MigrationPolicy` as `cfg_model.csv`'s `empty` row describes it (`migration_policy.go:16`).
pub fn empty_migration_policy() -> MigrationPolicy {
    MigrationPolicy::default()
}

/// `MigrationPolicy` as `cfg_model.csv`'s `full` row describes it (`migration_policy.go:16`).
pub fn full_migration_policy() -> MigrationPolicy {
    MigrationPolicy {
        enabled: true,
        execute: true,
        acknowledged: false,
        failover_seconds: -4,
        takeover_running: true,
        rebalance_load_per_cpu: -1.25,
        migrate_back_seconds: 13,
        cooldown_seconds: -8,
        max_per_hour: 15,
        ..Default::default()
    }
}

/// `MigrationPolicy` as `cfg_model.csv`'s `omit` row describes it (`migration_policy.go:16`).
pub fn omit_migration_policy() -> MigrationPolicy {
    MigrationPolicy::default()
}

/// `MigrationPolicy` as `cfg_model.csv`'s `lit` row describes it (`migration_policy.go:16`).
pub fn lit_migration_policy() -> MigrationPolicy {
    MigrationPolicy {
        enabled: true,
        execute: true,
        acknowledged: false,
        failover_seconds: -4,
        takeover_running: true,
        rebalance_load_per_cpu: -1.25,
        migrate_back_seconds: 13,
        cooldown_seconds: -8,
        max_per_hour: 15,
        ..Default::default()
    }
}

/// `MigrationRecord` as `cfg_model.csv`'s `empty` row describes it (`migration_policy.go:129`).
pub fn empty_migration_record() -> MigrationRecord {
    MigrationRecord::default()
}

/// `MigrationRecord` as `cfg_model.csv`'s `full` row describes it (`migration_policy.go:129`).
pub fn full_migration_record() -> MigrationRecord {
    MigrationRecord {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: -4,
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        from_node_id: "from_node_id\x7f\x01<>&\"\\\té\n".to_string(),
        from_node_name: "from_node_name\x7f\x01<>&\"\\\té\n".to_string(),
        to_node_id: "to_node_id\x7f\x01<>&\"\\\té\n".to_string(),
        to_node_name: "to_node_name\x7f\x01<>&\"\\\té\n".to_string(),
        origin_node_id: "origin_node_id\x7f\x01<>&\"\\\té\n".to_string(),
        origin_node_name: "origin_node_name\x7f\x01<>&\"\\\té\n".to_string(),
        reason: "reason\x7f\x01<>&\"\\\té\n".to_string(),
        note: "note\x7f\x01<>&\"\\\té\n".to_string(),
        auto: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        executed_at: "executed_at\x7f\x01<>&\"\\\té\n".to_string(),
        agent_task_id: "agent_task_id\x7f\x01<>&\"\\\té\n".to_string(),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `MigrationRecord` as `cfg_model.csv`'s `omit` row describes it (`migration_policy.go:129`).
pub fn omit_migration_record() -> MigrationRecord {
    MigrationRecord {
        from_node_id: "from_node_id\x7f\x01<>&\"\\\té\n".to_string(),
        from_node_name: "from_node_name\x7f\x01<>&\"\\\té\n".to_string(),
        to_node_id: "to_node_id\x7f\x01<>&\"\\\té\n".to_string(),
        to_node_name: "to_node_name\x7f\x01<>&\"\\\té\n".to_string(),
        origin_node_id: "origin_node_id\x7f\x01<>&\"\\\té\n".to_string(),
        origin_node_name: "origin_node_name\x7f\x01<>&\"\\\té\n".to_string(),
        reason: "reason\x7f\x01<>&\"\\\té\n".to_string(),
        note: "note\x7f\x01<>&\"\\\té\n".to_string(),
        auto: true,
        executed_at: "executed_at\x7f\x01<>&\"\\\té\n".to_string(),
        agent_task_id: "agent_task_id\x7f\x01<>&\"\\\té\n".to_string(),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `MigrationRecord` as `cfg_model.csv`'s `lit` row describes it (`migration_policy.go:129`).
pub fn lit_migration_record() -> MigrationRecord {
    MigrationRecord {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: -4,
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        from_node_id: "from_node_id\x7f\x01<>&\"\\\té\n".to_string(),
        from_node_name: "from_node_name\x7f\x01<>&\"\\\té\n".to_string(),
        to_node_id: "to_node_id\x7f\x01<>&\"\\\té\n".to_string(),
        to_node_name: "to_node_name\x7f\x01<>&\"\\\té\n".to_string(),
        origin_node_id: "origin_node_id\x7f\x01<>&\"\\\té\n".to_string(),
        origin_node_name: "origin_node_name\x7f\x01<>&\"\\\té\n".to_string(),
        reason: "reason\x7f\x01<>&\"\\\té\n".to_string(),
        note: "note\x7f\x01<>&\"\\\té\n".to_string(),
        auto: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        executed_at: "executed_at\x7f\x01<>&\"\\\té\n".to_string(),
        agent_task_id: "agent_task_id\x7f\x01<>&\"\\\té\n".to_string(),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}
