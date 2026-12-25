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
// the generator is gone the agreement is proved from the other side instead — the Go oracle's answers
// are replayed against these constructors, and `tools/oracles/cfgschema` checks the declarations.

//! `document.rs`'s structs in every shape that needs a named constructor.

use eyves_core::cfg_model::*;

use std::collections::BTreeMap;

/// `EyvescloudConfig` as `cfg_model.csv`'s `empty` row describes it (`config.go:2471`).
pub fn empty_eyvescloud_config() -> EyvescloudConfig {
    EyvescloudConfig {
        admin_backup_codes: Some(Vec::new()),
        containers: Some(Vec::new()),
        sub_users: Some(Vec::new()),
        admins: Some(Vec::new()),
        api_keys: Some(Vec::new()),
        audit_logs: Some(Vec::new()),
        tasks: Some(Vec::new()),
        login_logs: Some(Vec::new()),
        enabled_images: Some(Vec::new()),
        custom_kvm_images: Some(Vec::new()),
        custom_lxc_images: Some(Vec::new()),
        snapshots: Some(Vec::new()),
        public_ipv4_pool: Some(Vec::new()),
        public_ipv6_prefixes: Some(Vec::new()),
        webssh_allowed_origins: Some(Vec::new()),
        kms_keys: Some(Vec::new()),
        ssl_certificates: Some(BTreeMap::new()),
        storage_pools: Some(Vec::new()),
        ssh_keys: Some(Vec::new()),
        policy_rules: Some(Vec::new()),
        policy_history: Some(Vec::new()),
        nodes: Some(Vec::new()),
        regions: Some(Vec::new()),
        node_groups: Some(Vec::new()),
        clusters: Some(Vec::new()),
        cells: Some(Vec::new()),
        ip_groups: Some(Vec::new()),
        ip_segments: Some(Vec::new()),
        ip_pool_groups: Some(Vec::new()),
        vpcs: Some(Vec::new()),
        placement_groups: Some(Vec::new()),
        flavors: Some(Vec::new()),
        alert_rules: Some(Vec::new()),
        alert_events: Some(Vec::new()),
        load_balancers: Some(Vec::new()),
        migration_records: Some(Vec::new()),
        iso_files: Some(Vec::new()),
        sec_groups: Some(Vec::new()),
        sec_group_rules: Some(Vec::new()),
        backups: Some(Vec::new()),
        instance_backups: Some(Vec::new()),
        backup_plans: Some(Vec::new()),
        tenants: Some(Vec::new()),
        resource_packages: Some(Vec::new()),
        ovn_external_host: Some(Box::new(OVNExternalHostSpec::default())),
        ovn_dirty_vpcs: Some(Vec::new()),
        feature_flags: Some(BTreeMap::new()),
        recipes: Some(Vec::new()),
        webhooks: Some(Vec::new()),
        scheduled_actions: Some(Vec::new()),
        ..Default::default()
    }
}

/// `EyvescloudConfig` as `cfg_model.csv`'s `full` row describes it (`config.go:2471`).
pub fn full_eyvescloud_config() -> EyvescloudConfig {
    EyvescloudConfig {
        admin_user: "admin_user\x7f\x01<>&\"\\\té\n".to_string(),
        admin_pass_hash: "admin_pass_hash\x7f\x01<>&\"\\\té\n".to_string(),
        admin_token_version: 9,
        admin_totp_secret: "admin_totp_secret\x7f\x01<>&\"\\\té\n".to_string(),
        admin_totp_enabled: true,
        admin_totp_last_counter: 13,
        admin_backup_codes: Some(vec!["admin_backup_codes\x7f\x01<>&\"\\\té\n".to_string(), "admin_backup_codes2\x7f\x01<>&\"\\\té\n".to_string(), "admin_backup_codes3\x7f\x01<>&\"\\\té\n".to_string()]),
        admin_path: "admin_path\x7f\x01<>&\"\\\té\n".to_string(),
        panel_domain: "panel_domain\x7f\x01<>&\"\\\té\n".to_string(),
        turnstile_site_key: "turnstile_site_key\x7f\x01<>&\"\\\té\n".to_string(),
        turnstile_secret_key: "turnstile_secret_key\x7f\x01<>&\"\\\té\n".to_string(),
        turnstile_admin_login: false,
        turnstile_user_login: true,
        jwt_secret: "jwt_secret\x7f\x01<>&\"\\\té\n".to_string(),
        port: 21,
        data_dir: "data_dir\x7f\x01<>&\"\\\té\n".to_string(),
        containers: Some(vec![super::container::full_container(), super::container::full_container(), super::container::full_container()]),
        autostart_default_migrated: false,
        tenant_ip_quota_migrated: true,
        next_container_id: -20,
        next_vnc_port: 27,
        next_ssh_port: 28,
        nat_port_start: 29,
        nat_port_end: -24,
        lxc_nat_subnet: "lxc_nat_subnet\x7f\x01<>&\"\\\té\n".to_string(),
        kvm_nat_subnet: "kvm_nat_subnet\x7f\x01<>&\"\\\té\n".to_string(),
        setup_complete: false,
        sub_users: Some(vec![super::auth::full_sub_user(), super::auth::full_sub_user(), super::auth::full_sub_user()]),
        admins: Some(vec![super::auth::full_admin_account(), super::auth::full_admin_account(), super::auth::full_admin_account()]),
        api_keys: Some(vec![super::auth::full_api_key_config(), super::auth::full_api_key_config(), super::auth::full_api_key_config()]),
        audit_logs: Some(vec![super::audit::full_audit_log(), super::audit::full_audit_log(), super::audit::full_audit_log()]),
        tasks: Some(vec![super::audit::full_saved_task(), super::audit::full_saved_task(), super::audit::full_saved_task()]),
        login_logs: Some(vec![super::audit::full_saved_login_log(), super::audit::full_saved_login_log(), super::audit::full_saved_login_log()]),
        enabled_images: Some(vec!["enabled_images\x7f\x01<>&\"\\\té\n".to_string(), "enabled_images2\x7f\x01<>&\"\\\té\n".to_string(), "enabled_images3\x7f\x01<>&\"\\\té\n".to_string()]),
        custom_kvm_images: Some(vec![super::compute::full_custom_kvm_image(), super::compute::full_custom_kvm_image(), super::compute::full_custom_kvm_image()]),
        custom_lxc_images: Some(vec![super::compute::full_custom_lxc_image(), super::compute::full_custom_lxc_image(), super::compute::full_custom_lxc_image()]),
        snapshots: Some(vec![super::container::full_snapshot(), super::container::full_snapshot(), super::container::full_snapshot()]),
        public_ipv4_pool: Some(vec![super::container::full_public_i_pv4_assignment(), super::container::full_public_i_pv4_assignment(), super::container::full_public_i_pv4_assignment()]),
        public_ipv6_prefixes: Some(vec![super::container::full_public_i_pv6_prefix(), super::container::full_public_i_pv6_prefix(), super::container::full_public_i_pv6_prefix()]),
        webssh_allowed_origins: Some(vec!["webssh_allowed_origins\x7f\x01<>&\"\\\té\n".to_string(), "webssh_allowed_origins2\x7f\x01<>&\"\\\té\n".to_string(), "webssh_allowed_origins3\x7f\x01<>&\"\\\té\n".to_string()]),
        panel_access_policy: super::auth::full_panel_access_policy(),
        security_auto_shutdown: false,
        arp_protection_enabled: true,
        kms_keys: Some(vec![super::backup::full_kms_key(), super::backup::full_kms_key(), super::backup::full_kms_key()]),
        imds_disabled: false,
        imds_require_token: true,
        backup_encryption_enabled: true,
        backup_encryption_key: "backup_encryption_key\x7f\x01<>&\"\\\té\n".to_string(),
        backup_retention_days: 55,
        host_auto_start_mode: "host_auto_start_mode\x7f\x01<>&\"\\\té\n".to_string(),
        ip_anti_spoof_enabled: false,
        abuse_detection_enabled: true,
        abuse_auto_open_cases: true,
        abuse_auto_dispose: false,
        notifications: super::observe::full_notification_config(),
        task_concurrency: -56,
        task_queue_max_pending: 63,
        language: "language\x7f\x01<>&\"\\\té\n".to_string(),
        ssl: super::network::full_ssl_config(),
        ssl_certificates: Some(BTreeMap::from([("a".to_string(), super::network::full_ssl_config()), ("Z".to_string(), super::network::full_ssl_config()), ("<b>".to_string(), super::network::full_ssl_config())])),
        storage_pools: Some(vec![super::compute::full_storage_pool(), super::compute::full_storage_pool(), super::compute::full_storage_pool()]),
        ssh_keys: Some(vec![super::auth::full_ssh_key(), super::auth::full_ssh_key(), super::auth::full_ssh_key()]),
        policy_rules: Some(vec![super::audit::full_policy_rule(), super::audit::full_policy_rule(), super::audit::full_policy_rule()]),
        policy_history: Some(vec![super::audit::full_policy_trigger_record(), super::audit::full_policy_trigger_record(), super::audit::full_policy_trigger_record()]),
        nodes: Some(vec![super::compute::full_node(), super::compute::full_node(), super::compute::full_node()]),
        agent_pairing_key: "agent_pairing_key\x7f\x01<>&\"\\\té\n".to_string(),
        agent_pairing_key_expiry: "agent_pairing_key_expiry\x7f\x01<>&\"\\\té\n".to_string(),
        update_source: super::document::full_update_source(),
        regions: Some(vec![super::compute::full_region(), super::compute::full_region(), super::compute::full_region()]),
        node_groups: Some(vec![super::compute::full_node_group(), super::compute::full_node_group(), super::compute::full_node_group()]),
        clusters: Some(vec![super::compute::full_cluster(), super::compute::full_cluster(), super::compute::full_cluster()]),
        cells: Some(vec![super::compute::full_cell(), super::compute::full_cell(), super::compute::full_cell()]),
        ip_groups: Some(vec![super::network::full_ip_group(), super::network::full_ip_group(), super::network::full_ip_group()]),
        ip_segments: Some(vec![super::network::full_ip_segment(), super::network::full_ip_segment(), super::network::full_ip_segment()]),
        ip_pool_groups: Some(vec![super::network::full_ip_pool_group(), super::network::full_ip_pool_group(), super::network::full_ip_pool_group()]),
        vpcs: Some(vec![super::network::full_vpc(), super::network::full_vpc(), super::network::full_vpc()]),
        placement_groups: Some(vec![super::compute::full_placement_group(), super::compute::full_placement_group(), super::compute::full_placement_group()]),
        flavors: Some(vec![super::compute::full_flavor(), super::compute::full_flavor(), super::compute::full_flavor()]),
        alert_rules: Some(vec![super::observe::full_alert_rule(), super::observe::full_alert_rule(), super::observe::full_alert_rule()]),
        alert_events: Some(vec![super::observe::full_alert_event(), super::observe::full_alert_event(), super::observe::full_alert_event()]),
        load_balancers: Some(vec![super::observe::full_load_balancer(), super::observe::full_load_balancer(), super::observe::full_load_balancer()]),
        migration_policy: super::observe::full_migration_policy(),
        migration_records: Some(vec![super::observe::full_migration_record(), super::observe::full_migration_record(), super::observe::full_migration_record()]),
        iso_files: Some(vec![super::compute::full_iso_file(), super::compute::full_iso_file(), super::compute::full_iso_file()]),
        sec_groups: Some(vec![super::network::full_sec_group(), super::network::full_sec_group(), super::network::full_sec_group()]),
        sec_group_rules: Some(vec![super::network::full_sec_group_rule(), super::network::full_sec_group_rule(), super::network::full_sec_group_rule()]),
        security_group_enforced: false,
        metric_retention_days: -88,
        audit_retention_days: 95,
        recycle_retention_days: 96,
        recycle_retention_hours: 97,
        backup_settings: super::backup::full_backup_settings(),
        instance_backup_settings: super::backup::full_instance_backup_settings(),
        remote_backup_settings: super::backup::full_remote_backup_settings(),
        backups: Some(vec![super::backup::full_backup_record(), super::backup::full_backup_record(), super::backup::full_backup_record()]),
        instance_backups: Some(vec![super::backup::full_instance_backup(), super::backup::full_instance_backup(), super::backup::full_instance_backup()]),
        backup_plans: Some(vec![super::backup::full_backup_plan(), super::backup::full_backup_plan(), super::backup::full_backup_plan()]),
        api_rate_limit: super::document::full_api_rate_limit_config(),
        smtp_settings: super::observe::full_smtp_settings(),
        ddns_settings: super::observe::full_ddns_settings(),
        rdns_settings: super::observe::full_rdns_settings(),
        tenants: Some(vec![super::auth::full_tenant(), super::auth::full_tenant(), super::auth::full_tenant()]),
        resource_packages: Some(vec![super::auth::full_resource_package(), super::auth::full_resource_package(), super::auth::full_resource_package()]),
        memory_overcommit_ratio: 1e21,
        memory_overcommit_enabled: false,
        ksm_tuning: super::document::full_ksm_tuning_config(),
        ovn_external: super::network::full_ovn_external_config(),
        ovn_external_host: Some(Box::new(super::network::full_ovn_external_host_spec())),
        ovn_dirty_vpcs: Some(vec!["ovn_dirty_vpcs\x7f\x01<>&\"\\\té\n".to_string(), "ovn_dirty_vpcs2\x7f\x01<>&\"\\\té\n".to_string(), "ovn_dirty_vpcs3\x7f\x01<>&\"\\\té\n".to_string()]),
        nat_subnet_oversubscription: true,
        disk_overcommit_ratio: -0.0,
        default_disk_read_mbps: -112,
        default_disk_write_mbps: 119,
        default_cpu_percent: 120,
        kvm_default_cpu_mode: "kvm_default_cpu_mode\x7f\x01<>&\"\\\té\n".to_string(),
        feature_flags: Some(BTreeMap::from([("a".to_string(), true), ("Z".to_string(), false), ("<b>".to_string(), true)])),
        recipes: Some(vec![super::audit::full_recipe(), super::audit::full_recipe(), super::audit::full_recipe()]),
        webhooks: Some(vec![super::document::full_webhook_subscription(), super::document::full_webhook_subscription(), super::document::full_webhook_subscription()]),
        scheduled_actions: Some(vec![super::document::full_scheduled_action(), super::document::full_scheduled_action(), super::document::full_scheduled_action()]),
        login_footer_text: "login_footer_text\x7f\x01<>&\"\\\té\n".to_string(),
        login_footer_hidden: true,
        brand_name: "brand_name\x7f\x01<>&\"\\\té\n".to_string(),
        brand_logo: "brand_logo\x7f\x01<>&\"\\\té\n".to_string(),
        brand_favicon: "brand_favicon\x7f\x01<>&\"\\\té\n".to_string(),
        brand_login_title: "brand_login_title\x7f\x01<>&\"\\\té\n".to_string(),
        brand_powered_hidden: false,
        ..Default::default()
    }
}

/// `EyvescloudConfig` as `cfg_model.csv`'s `omit` row describes it (`config.go:2471`).
pub fn omit_eyvescloud_config() -> EyvescloudConfig {
    EyvescloudConfig {
        admin_totp_secret: "admin_totp_secret\x7f\x01<>&\"\\\té\n".to_string(),
        admin_totp_last_counter: 13,
        admin_backup_codes: Some(vec!["admin_backup_codes\x7f\x01<>&\"\\\té\n".to_string(), "admin_backup_codes2\x7f\x01<>&\"\\\té\n".to_string(), "admin_backup_codes3\x7f\x01<>&\"\\\té\n".to_string()]),
        admin_path: "admin_path\x7f\x01<>&\"\\\té\n".to_string(),
        panel_domain: "panel_domain\x7f\x01<>&\"\\\té\n".to_string(),
        turnstile_site_key: "turnstile_site_key\x7f\x01<>&\"\\\té\n".to_string(),
        turnstile_secret_key: "turnstile_secret_key\x7f\x01<>&\"\\\té\n".to_string(),
        turnstile_admin_login: false,
        turnstile_user_login: true,
        autostart_default_migrated: false,
        tenant_ip_quota_migrated: true,
        admins: Some(vec![super::auth::full_admin_account(), super::auth::full_admin_account(), super::auth::full_admin_account()]),
        kms_keys: Some(vec![super::backup::full_kms_key(), super::backup::full_kms_key(), super::backup::full_kms_key()]),
        imds_disabled: false,
        imds_require_token: true,
        backup_encryption_enabled: true,
        backup_encryption_key: "backup_encryption_key\x7f\x01<>&\"\\\té\n".to_string(),
        backup_retention_days: 55,
        host_auto_start_mode: "host_auto_start_mode\x7f\x01<>&\"\\\té\n".to_string(),
        nodes: Some(vec![super::compute::full_node(), super::compute::full_node(), super::compute::full_node()]),
        agent_pairing_key: "agent_pairing_key\x7f\x01<>&\"\\\té\n".to_string(),
        agent_pairing_key_expiry: "agent_pairing_key_expiry\x7f\x01<>&\"\\\té\n".to_string(),
        regions: Some(vec![super::compute::full_region(), super::compute::full_region(), super::compute::full_region()]),
        node_groups: Some(vec![super::compute::full_node_group(), super::compute::full_node_group(), super::compute::full_node_group()]),
        clusters: Some(vec![super::compute::full_cluster(), super::compute::full_cluster(), super::compute::full_cluster()]),
        cells: Some(vec![super::compute::full_cell(), super::compute::full_cell(), super::compute::full_cell()]),
        ip_groups: Some(vec![super::network::full_ip_group(), super::network::full_ip_group(), super::network::full_ip_group()]),
        ip_segments: Some(vec![super::network::full_ip_segment(), super::network::full_ip_segment(), super::network::full_ip_segment()]),
        ip_pool_groups: Some(vec![super::network::full_ip_pool_group(), super::network::full_ip_pool_group(), super::network::full_ip_pool_group()]),
        vpcs: Some(vec![super::network::full_vpc(), super::network::full_vpc(), super::network::full_vpc()]),
        placement_groups: Some(vec![super::compute::full_placement_group(), super::compute::full_placement_group(), super::compute::full_placement_group()]),
        flavors: Some(vec![super::compute::full_flavor(), super::compute::full_flavor(), super::compute::full_flavor()]),
        alert_rules: Some(vec![super::observe::full_alert_rule(), super::observe::full_alert_rule(), super::observe::full_alert_rule()]),
        alert_events: Some(vec![super::observe::full_alert_event(), super::observe::full_alert_event(), super::observe::full_alert_event()]),
        load_balancers: Some(vec![super::observe::full_load_balancer(), super::observe::full_load_balancer(), super::observe::full_load_balancer()]),
        migration_records: Some(vec![super::observe::full_migration_record(), super::observe::full_migration_record(), super::observe::full_migration_record()]),
        iso_files: Some(vec![super::compute::full_iso_file(), super::compute::full_iso_file(), super::compute::full_iso_file()]),
        sec_groups: Some(vec![super::network::full_sec_group(), super::network::full_sec_group(), super::network::full_sec_group()]),
        sec_group_rules: Some(vec![super::network::full_sec_group_rule(), super::network::full_sec_group_rule(), super::network::full_sec_group_rule()]),
        security_group_enforced: false,
        recycle_retention_hours: 97,
        backups: Some(vec![super::backup::full_backup_record(), super::backup::full_backup_record(), super::backup::full_backup_record()]),
        instance_backups: Some(vec![super::backup::full_instance_backup(), super::backup::full_instance_backup(), super::backup::full_instance_backup()]),
        backup_plans: Some(vec![super::backup::full_backup_plan(), super::backup::full_backup_plan(), super::backup::full_backup_plan()]),
        tenants: Some(vec![super::auth::full_tenant(), super::auth::full_tenant(), super::auth::full_tenant()]),
        resource_packages: Some(vec![super::auth::full_resource_package(), super::auth::full_resource_package(), super::auth::full_resource_package()]),
        ovn_external: super::network::full_ovn_external_config(),
        ovn_external_host: Some(Box::new(super::network::full_ovn_external_host_spec())),
        ovn_dirty_vpcs: Some(vec!["ovn_dirty_vpcs\x7f\x01<>&\"\\\té\n".to_string(), "ovn_dirty_vpcs2\x7f\x01<>&\"\\\té\n".to_string(), "ovn_dirty_vpcs3\x7f\x01<>&\"\\\té\n".to_string()]),
        kvm_default_cpu_mode: "kvm_default_cpu_mode\x7f\x01<>&\"\\\té\n".to_string(),
        feature_flags: Some(BTreeMap::from([("a".to_string(), true), ("Z".to_string(), false), ("<b>".to_string(), true)])),
        recipes: Some(vec![super::audit::full_recipe(), super::audit::full_recipe(), super::audit::full_recipe()]),
        webhooks: Some(vec![super::document::full_webhook_subscription(), super::document::full_webhook_subscription(), super::document::full_webhook_subscription()]),
        scheduled_actions: Some(vec![super::document::full_scheduled_action(), super::document::full_scheduled_action(), super::document::full_scheduled_action()]),
        login_footer_text: "login_footer_text\x7f\x01<>&\"\\\té\n".to_string(),
        login_footer_hidden: true,
        brand_name: "brand_name\x7f\x01<>&\"\\\té\n".to_string(),
        brand_logo: "brand_logo\x7f\x01<>&\"\\\té\n".to_string(),
        brand_favicon: "brand_favicon\x7f\x01<>&\"\\\té\n".to_string(),
        brand_login_title: "brand_login_title\x7f\x01<>&\"\\\té\n".to_string(),
        brand_powered_hidden: false,
        ..Default::default()
    }
}

/// `EyvescloudConfig` as `cfg_model.csv`'s `lit` row describes it (`config.go:2471`).
pub fn lit_eyvescloud_config() -> EyvescloudConfig {
    EyvescloudConfig {
        admin_user: "admin_user\x7f\x01<>&\"\\\té\n".to_string(),
        admin_pass_hash: "admin_pass_hash\x7f\x01<>&\"\\\té\n".to_string(),
        admin_token_version: 9,
        admin_totp_secret: "admin_totp_secret\x7f\x01<>&\"\\\té\n".to_string(),
        admin_totp_enabled: true,
        admin_totp_last_counter: 13,
        admin_path: "admin_path\x7f\x01<>&\"\\\té\n".to_string(),
        panel_domain: "panel_domain\x7f\x01<>&\"\\\té\n".to_string(),
        turnstile_site_key: "turnstile_site_key\x7f\x01<>&\"\\\té\n".to_string(),
        turnstile_secret_key: "turnstile_secret_key\x7f\x01<>&\"\\\té\n".to_string(),
        turnstile_admin_login: false,
        turnstile_user_login: true,
        jwt_secret: "jwt_secret\x7f\x01<>&\"\\\té\n".to_string(),
        port: 21,
        data_dir: "data_dir\x7f\x01<>&\"\\\té\n".to_string(),
        autostart_default_migrated: false,
        tenant_ip_quota_migrated: true,
        next_container_id: -20,
        next_vnc_port: 27,
        next_ssh_port: 28,
        nat_port_start: 29,
        nat_port_end: -24,
        lxc_nat_subnet: "lxc_nat_subnet\x7f\x01<>&\"\\\té\n".to_string(),
        kvm_nat_subnet: "kvm_nat_subnet\x7f\x01<>&\"\\\té\n".to_string(),
        setup_complete: false,
        panel_access_policy: super::auth::lit_panel_access_policy(),
        security_auto_shutdown: false,
        arp_protection_enabled: true,
        imds_disabled: false,
        imds_require_token: true,
        backup_encryption_enabled: true,
        backup_encryption_key: "backup_encryption_key\x7f\x01<>&\"\\\té\n".to_string(),
        backup_retention_days: 55,
        host_auto_start_mode: "host_auto_start_mode\x7f\x01<>&\"\\\té\n".to_string(),
        ip_anti_spoof_enabled: false,
        abuse_detection_enabled: true,
        abuse_auto_open_cases: true,
        abuse_auto_dispose: false,
        notifications: super::observe::lit_notification_config(),
        task_concurrency: -56,
        task_queue_max_pending: 63,
        language: "language\x7f\x01<>&\"\\\té\n".to_string(),
        ssl: super::network::lit_ssl_config(),
        agent_pairing_key: "agent_pairing_key\x7f\x01<>&\"\\\té\n".to_string(),
        agent_pairing_key_expiry: "agent_pairing_key_expiry\x7f\x01<>&\"\\\té\n".to_string(),
        update_source: super::document::lit_update_source(),
        migration_policy: super::observe::lit_migration_policy(),
        security_group_enforced: false,
        metric_retention_days: -88,
        audit_retention_days: 95,
        recycle_retention_days: 96,
        recycle_retention_hours: 97,
        backup_settings: super::backup::lit_backup_settings(),
        instance_backup_settings: super::backup::lit_instance_backup_settings(),
        remote_backup_settings: super::backup::lit_remote_backup_settings(),
        api_rate_limit: super::document::lit_api_rate_limit_config(),
        smtp_settings: super::observe::lit_smtp_settings(),
        ddns_settings: super::observe::lit_ddns_settings(),
        rdns_settings: super::observe::lit_rdns_settings(),
        memory_overcommit_ratio: 1e21,
        memory_overcommit_enabled: false,
        ksm_tuning: super::document::lit_ksm_tuning_config(),
        ovn_external: super::network::lit_ovn_external_config(),
        nat_subnet_oversubscription: true,
        disk_overcommit_ratio: -0.0,
        default_disk_read_mbps: -112,
        default_disk_write_mbps: 119,
        default_cpu_percent: 120,
        kvm_default_cpu_mode: "kvm_default_cpu_mode\x7f\x01<>&\"\\\té\n".to_string(),
        login_footer_text: "login_footer_text\x7f\x01<>&\"\\\té\n".to_string(),
        login_footer_hidden: true,
        brand_name: "brand_name\x7f\x01<>&\"\\\té\n".to_string(),
        brand_logo: "brand_logo\x7f\x01<>&\"\\\té\n".to_string(),
        brand_favicon: "brand_favicon\x7f\x01<>&\"\\\té\n".to_string(),
        brand_login_title: "brand_login_title\x7f\x01<>&\"\\\té\n".to_string(),
        brand_powered_hidden: false,
        ..Default::default()
    }
}

/// `UpdateSource` as `cfg_model.csv`'s `empty` row describes it (`config.go:2387`).
pub fn empty_update_source() -> UpdateSource {
    UpdateSource::default()
}

/// `UpdateSource` as `cfg_model.csv`'s `full` row describes it (`config.go:2387`).
pub fn full_update_source() -> UpdateSource {
    UpdateSource {
        platform: "platform\x7f\x01<>&\"\\\té\n".to_string(),
        owner: "owner\x7f\x01<>&\"\\\té\n".to_string(),
        repo: "repo\x7f\x01<>&\"\\\té\n".to_string(),
        branch: "branch\x7f\x01<>&\"\\\té\n".to_string(),
        token: "token\x7f\x01<>&\"\\\té\n".to_string(),
        asset_prefix: "asset_prefix\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `UpdateSource` as `cfg_model.csv`'s `omit` row describes it (`config.go:2387`).
pub fn omit_update_source() -> UpdateSource {
    UpdateSource {
        branch: "branch\x7f\x01<>&\"\\\té\n".to_string(),
        token: "token\x7f\x01<>&\"\\\té\n".to_string(),
        asset_prefix: "asset_prefix\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `UpdateSource` as `cfg_model.csv`'s `lit` row describes it (`config.go:2387`).
pub fn lit_update_source() -> UpdateSource {
    UpdateSource {
        platform: "platform\x7f\x01<>&\"\\\té\n".to_string(),
        owner: "owner\x7f\x01<>&\"\\\té\n".to_string(),
        repo: "repo\x7f\x01<>&\"\\\té\n".to_string(),
        branch: "branch\x7f\x01<>&\"\\\té\n".to_string(),
        token: "token\x7f\x01<>&\"\\\té\n".to_string(),
        asset_prefix: "asset_prefix\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `APIRateLimitConfig` as `cfg_model.csv`'s `empty` row describes it (`config.go:1957`).
pub fn empty_api_rate_limit_config() -> APIRateLimitConfig {
    APIRateLimitConfig::default()
}

/// `APIRateLimitConfig` as `cfg_model.csv`'s `full` row describes it (`config.go:1957`).
pub fn full_api_rate_limit_config() -> APIRateLimitConfig {
    APIRateLimitConfig {
        enabled: true,
        per_minute: 8,
        ..Default::default()
    }
}

/// `APIRateLimitConfig` as `cfg_model.csv`'s `omit` row describes it (`config.go:1957`).
pub fn omit_api_rate_limit_config() -> APIRateLimitConfig {
    APIRateLimitConfig::default()
}

/// `APIRateLimitConfig` as `cfg_model.csv`'s `lit` row describes it (`config.go:1957`).
pub fn lit_api_rate_limit_config() -> APIRateLimitConfig {
    APIRateLimitConfig {
        enabled: true,
        per_minute: 8,
        ..Default::default()
    }
}

/// `ScheduledAction` as `cfg_model.csv`'s `empty` row describes it (`config.go:2720`).
pub fn empty_scheduled_action() -> ScheduledAction {
    ScheduledAction::default()
}

/// `ScheduledAction` as `cfg_model.csv`'s `full` row describes it (`config.go:2720`).
pub fn full_scheduled_action() -> ScheduledAction {
    ScheduledAction {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: 8,
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        type_: "type\x7f\x01<>&\"\\\té\n".to_string(),
        repeat: "repeat\x7f\x01<>&\"\\\té\n".to_string(),
        execute_at: "execute_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        created_by: "created_by\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ScheduledAction` as `cfg_model.csv`'s `omit` row describes it (`config.go:2720`).
pub fn omit_scheduled_action() -> ScheduledAction {
    ScheduledAction {
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        repeat: "repeat\x7f\x01<>&\"\\\té\n".to_string(),
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        created_by: "created_by\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ScheduledAction` as `cfg_model.csv`'s `lit` row describes it (`config.go:2720`).
pub fn lit_scheduled_action() -> ScheduledAction {
    ScheduledAction {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: 8,
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        type_: "type\x7f\x01<>&\"\\\té\n".to_string(),
        repeat: "repeat\x7f\x01<>&\"\\\té\n".to_string(),
        execute_at: "execute_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        created_by: "created_by\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `WebhookSubscription` as `cfg_model.csv`'s `empty` row describes it (`config.go:2743`).
pub fn empty_webhook_subscription() -> WebhookSubscription {
    WebhookSubscription {
        event_types: Some(Vec::new()),
        ..Default::default()
    }
}

/// `WebhookSubscription` as `cfg_model.csv`'s `full` row describes it (`config.go:2743`).
pub fn full_webhook_subscription() -> WebhookSubscription {
    WebhookSubscription {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        url: "url\x7f\x01<>&\"\\\té\n".to_string(),
        secret: "secret\x7f\x01<>&\"\\\té\n".to_string(),
        event_types: Some(vec!["event_types\x7f\x01<>&\"\\\té\n".to_string(), "event_types2\x7f\x01<>&\"\\\té\n".to_string(), "event_types3\x7f\x01<>&\"\\\té\n".to_string()]),
        enabled: false,
        consecutive_failures: 13,
        last_delivery_at: "last_delivery_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_delivery_status: "last_delivery_status\x7f\x01<>&\"\\\té\n".to_string(),
        auto_disabled_reason: "auto_disabled_reason\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        owner_subject: "owner_subject\x7f\x01<>&\"\\\té\n".to_string(),
        owner_type: "owner_type\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `WebhookSubscription` as `cfg_model.csv`'s `omit` row describes it (`config.go:2743`).
pub fn omit_webhook_subscription() -> WebhookSubscription {
    WebhookSubscription {
        secret: "secret\x7f\x01<>&\"\\\té\n".to_string(),
        event_types: Some(vec!["event_types\x7f\x01<>&\"\\\té\n".to_string(), "event_types2\x7f\x01<>&\"\\\té\n".to_string(), "event_types3\x7f\x01<>&\"\\\té\n".to_string()]),
        consecutive_failures: 13,
        last_delivery_at: "last_delivery_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_delivery_status: "last_delivery_status\x7f\x01<>&\"\\\té\n".to_string(),
        auto_disabled_reason: "auto_disabled_reason\x7f\x01<>&\"\\\té\n".to_string(),
        owner_subject: "owner_subject\x7f\x01<>&\"\\\té\n".to_string(),
        owner_type: "owner_type\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `WebhookSubscription` as `cfg_model.csv`'s `lit` row describes it (`config.go:2743`).
pub fn lit_webhook_subscription() -> WebhookSubscription {
    WebhookSubscription {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        url: "url\x7f\x01<>&\"\\\té\n".to_string(),
        secret: "secret\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: false,
        consecutive_failures: 13,
        last_delivery_at: "last_delivery_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_delivery_status: "last_delivery_status\x7f\x01<>&\"\\\té\n".to_string(),
        auto_disabled_reason: "auto_disabled_reason\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        owner_subject: "owner_subject\x7f\x01<>&\"\\\té\n".to_string(),
        owner_type: "owner_type\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `KSMTuningConfig` as `cfg_model.csv`'s `empty` row describes it (`config.go:2851`).
pub fn empty_ksm_tuning_config() -> KSMTuningConfig {
    KSMTuningConfig::default()
}

/// `KSMTuningConfig` as `cfg_model.csv`'s `full` row describes it (`config.go:2851`).
pub fn full_ksm_tuning_config() -> KSMTuningConfig {
    KSMTuningConfig {
        enabled: true,
        pages_to_scan: 8,
        sleep_millisecs: 9,
        use_tune_ksm: true,
        ..Default::default()
    }
}

/// `KSMTuningConfig` as `cfg_model.csv`'s `omit` row describes it (`config.go:2851`).
pub fn omit_ksm_tuning_config() -> KSMTuningConfig {
    KSMTuningConfig::default()
}

/// `KSMTuningConfig` as `cfg_model.csv`'s `lit` row describes it (`config.go:2851`).
pub fn lit_ksm_tuning_config() -> KSMTuningConfig {
    KSMTuningConfig {
        enabled: true,
        pages_to_scan: 8,
        sleep_millisecs: 9,
        use_tune_ksm: true,
        ..Default::default()
    }
}
