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

//! `document.rs`'s structs on the read side. Split off because `container.rs` is already
//! 1,137 lines and nine more arms per field would put it past the review limit (RD-6).

use crate::cfg_model::{APIRateLimitConfig, EyvescloudConfig, KSMTuningConfig, ScheduledAction, UpdateSource, WebhookSubscription};
use crate::godecode::{Decode, Read};

/// `EyvescloudConfig` as `encoding/json` *decodes* it (`config.go:2471`).
///
/// `KEYS` is 126 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for EyvescloudConfig {
    const NAME: &'static str = "EyvescloudConfig";
    const TYPE: &'static str = "config.EyvescloudConfig";
    const KEYS: &'static [&'static str] = &[
        "admin_user",
        "admin_pass_hash",
        "admin_token_version",
        "admin_totp_secret",
        "admin_totp_enabled",
        "admin_totp_last_counter",
        "admin_backup_codes",
        "admin_path",
        "panel_domain",
        "turnstile_site_key",
        "turnstile_secret_key",
        "turnstile_admin_login",
        "turnstile_user_login",
        "jwt_secret",
        "port",
        "data_dir",
        "containers",
        "autostart_default_migrated",
        "tenant_ip_quota_migrated",
        "next_container_id",
        "next_vnc_port",
        "next_ssh_port",
        "nat_port_start",
        "nat_port_end",
        "lxc_nat_subnet",
        "kvm_nat_subnet",
        "setup_complete",
        "sub_users",
        "admins",
        "api_keys",
        "audit_logs",
        "tasks",
        "login_logs",
        "enabled_images",
        "custom_kvm_images",
        "custom_lxc_images",
        "snapshots",
        "public_ipv4_pool",
        "public_ipv6_prefixes",
        "webssh_allowed_origins",
        "panel_access_policy",
        "security_auto_shutdown",
        "arp_protection_enabled",
        "kms_keys",
        "imds_disabled",
        "imds_require_token",
        "backup_encryption_enabled",
        "backup_encryption_key",
        "backup_retention_days",
        "host_auto_start_mode",
        "ip_anti_spoof_enabled",
        "abuse_detection_enabled",
        "abuse_auto_open_cases",
        "abuse_auto_dispose",
        "notifications",
        "task_concurrency",
        "task_queue_max_pending",
        "language",
        "ssl",
        "ssl_certificates",
        "storage_pools",
        "ssh_keys",
        "policy_rules",
        "policy_history",
        "nodes",
        "agent_pairing_key",
        "agent_pairing_key_expiry",
        "update_source",
        "regions",
        "node_groups",
        "clusters",
        "cells",
        "ip_groups",
        "ip_segments",
        "ip_pool_groups",
        "vpcs",
        "placement_groups",
        "flavors",
        "alert_rules",
        "alert_events",
        "load_balancers",
        "migration_policy",
        "migration_records",
        "iso_files",
        "sec_groups",
        "sec_group_rules",
        "security_group_enforced",
        "metric_retention_days",
        "audit_retention_days",
        "recycle_retention_days",
        "recycle_retention_hours",
        "backup_settings",
        "instance_backup_settings",
        "remote_backup_settings",
        "backups",
        "instance_backups",
        "backup_plans",
        "api_rate_limit",
        "smtp_settings",
        "ddns_settings",
        "rdns_settings",
        "tenants",
        "resource_packages",
        "memory_overcommit_ratio",
        "memory_overcommit_enabled",
        "ksm_tuning",
        "ovn_external",
        "ovn_external_host",
        "ovn_dirty_vpcs",
        "nat_subnet_oversubscription",
        "disk_overcommit_ratio",
        "default_disk_read_mbps",
        "default_disk_write_mbps",
        "default_cpu_percent",
        "kvm_default_cpu_mode",
        "feature_flags",
        "recipes",
        "webhooks",
        "scheduled_actions",
        "login_footer_text",
        "login_footer_hidden",
        "brand_name",
        "brand_logo",
        "brand_favicon",
        "brand_login_title",
        "brand_powered_hidden",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `AdminUser` — `json:"admin_user"` (`config.go:2472`): `string`
            0 => d.string(&mut self.admin_user, "string"),
            // `AdminPassHash` — `json:"admin_pass_hash"` (`config.go:2473`): `string`
            1 => d.string(&mut self.admin_pass_hash, "string"),
            // `AdminTokenVersion` — `json:"admin_token_version"` (`config.go:2474`): `int`
            2 => d.int(&mut self.admin_token_version, "int"),
            // `AdminTOTPSecret` — `json:"admin_totp_secret"` (`config.go:2475`): `string`
            3 => d.string(&mut self.admin_totp_secret, "string"),
            // `AdminTOTPEnabled` — `json:"admin_totp_enabled"` (`config.go:2476`): `bool`
            4 => d.bool_(&mut self.admin_totp_enabled, "bool"),
            // `AdminTOTPLastCounter` — `json:"admin_totp_last_counter"` (`config.go:2479`): `uint64`
            5 => d.uint(&mut self.admin_totp_last_counter, "uint64"),
            // `AdminBackupCodes` — `json:"admin_backup_codes"` (`config.go:2480`): `[]string`
            6 => d.strings(&mut self.admin_backup_codes, "[]string"),
            // `AdminPath` — `json:"admin_path"` (`config.go:2482`): `string`
            7 => d.string(&mut self.admin_path, "string"),
            // `PanelDomain` — `json:"panel_domain"` (`config.go:2486`): `string`
            8 => d.string(&mut self.panel_domain, "string"),
            // `TurnstileSiteKey` — `json:"turnstile_site_key"` (`config.go:2489`): `string`
            9 => d.string(&mut self.turnstile_site_key, "string"),
            // `TurnstileSecretKey` — `json:"turnstile_secret_key"` (`config.go:2490`): `string`
            10 => d.string(&mut self.turnstile_secret_key, "string"),
            // `TurnstileAdminLogin` — `json:"turnstile_admin_login"` (`config.go:2493`): `bool`
            11 => d.bool_(&mut self.turnstile_admin_login, "bool"),
            // `TurnstileUserLogin` — `json:"turnstile_user_login"` (`config.go:2494`): `bool`
            12 => d.bool_(&mut self.turnstile_user_login, "bool"),
            // `JWTSecret` — `json:"jwt_secret"` (`config.go:2495`): `string`
            13 => d.string(&mut self.jwt_secret, "string"),
            // `Port` — `json:"port"` (`config.go:2496`): `int`
            14 => d.int(&mut self.port, "int"),
            // `DataDir` — `json:"data_dir"` (`config.go:2497`): `string`
            15 => d.string(&mut self.data_dir, "string"),
            // `Containers` — `json:"containers"` (`config.go:2498`): `[]Container`
            16 => d.struct_vec(&mut self.containers, "[]config.Container"),
            // `AutoStartDefaultMigrated` — `json:"autostart_default_migrated"` (`config.go:2501`): `bool`
            17 => d.bool_(&mut self.autostart_default_migrated, "bool"),
            // `TenantIPQuotaMigrated` — `json:"tenant_ip_quota_migrated"` (`config.go:2504`): `bool`
            18 => d.bool_(&mut self.tenant_ip_quota_migrated, "bool"),
            // `NextContainerID` — `json:"next_container_id"` (`config.go:2505`): `int`
            19 => d.int(&mut self.next_container_id, "int"),
            // `NextVNCPort` — `json:"next_vnc_port"` (`config.go:2506`): `int`
            20 => d.int(&mut self.next_vnc_port, "int"),
            // `NextSSHPort` — `json:"next_ssh_port"` (`config.go:2507`): `int`
            21 => d.int(&mut self.next_ssh_port, "int"),
            // `NATPortStart` — `json:"nat_port_start"` (`config.go:2508`): `int`
            22 => d.int(&mut self.nat_port_start, "int"),
            // `NATPortEnd` — `json:"nat_port_end"` (`config.go:2509`): `int`
            23 => d.int(&mut self.nat_port_end, "int"),
            // `LXCNATSubnet` — `json:"lxc_nat_subnet"` (`config.go:2510`): `string`
            24 => d.string(&mut self.lxc_nat_subnet, "string"),
            // `KVMNATSubnet` — `json:"kvm_nat_subnet"` (`config.go:2511`): `string`
            25 => d.string(&mut self.kvm_nat_subnet, "string"),
            // `SetupComplete` — `json:"setup_complete"` (`config.go:2512`): `bool`
            26 => d.bool_(&mut self.setup_complete, "bool"),
            // `SubUsers` — `json:"sub_users"` (`config.go:2513`): `[]SubUser`
            27 => d.struct_vec(&mut self.sub_users, "[]config.SubUser"),
            // `Admins` — `json:"admins"` (`config.go:2514`): `[]AdminAccount`
            28 => d.struct_vec(&mut self.admins, "[]config.AdminAccount"),
            // `ApiKeys` — `json:"api_keys"` (`config.go:2515`): `[]ApiKeyConfig`
            29 => d.struct_vec(&mut self.api_keys, "[]config.ApiKeyConfig"),
            // `AuditLogs` — `json:"audit_logs"` (`config.go:2516`): `[]AuditLog`
            30 => d.struct_vec(&mut self.audit_logs, "[]config.AuditLog"),
            // `Tasks` — `json:"tasks"` (`config.go:2517`): `[]SavedTask`
            31 => d.struct_vec(&mut self.tasks, "[]config.SavedTask"),
            // `LoginLogs` — `json:"login_logs"` (`config.go:2518`): `[]SavedLoginLog`
            32 => d.struct_vec(&mut self.login_logs, "[]config.SavedLoginLog"),
            // `EnabledImages` — `json:"enabled_images"` (`config.go:2519`): `[]string`
            33 => d.strings(&mut self.enabled_images, "[]string"),
            // `CustomKVMImages` — `json:"custom_kvm_images"` (`config.go:2520`): `[]CustomKVMImage`
            34 => d.struct_vec(&mut self.custom_kvm_images, "[]config.CustomKVMImage"),
            // `CustomLXCImages` — `json:"custom_lxc_images"` (`config.go:2521`): `[]CustomLXCImage`
            35 => d.struct_vec(&mut self.custom_lxc_images, "[]config.CustomLXCImage"),
            // `Snapshots` — `json:"snapshots"` (`config.go:2522`): `[]Snapshot`
            36 => d.struct_vec(&mut self.snapshots, "[]config.Snapshot"),
            // `PublicIPv4Pool` — `json:"public_ipv4_pool"` (`config.go:2523`): `[]PublicIPv4Assignment`
            37 => d.struct_vec(&mut self.public_ipv4_pool, "[]config.PublicIPv4Assignment"),
            // `PublicIPv6Prefixes` — `json:"public_ipv6_prefixes"` (`config.go:2524`): `[]PublicIPv6Prefix`
            38 => d.struct_vec(&mut self.public_ipv6_prefixes, "[]config.PublicIPv6Prefix"),
            // `WebSSHAllowedOrigins` — `json:"webssh_allowed_origins"` (`config.go:2525`): `[]string`
            39 => d.strings(&mut self.webssh_allowed_origins, "[]string"),
            // `PanelAccessPolicy` — `json:"panel_access_policy"` (`config.go:2526`): `PanelAccessPolicy`
            40 => d.struct_(&mut self.panel_access_policy),
            // `SecurityAutoShutdown` — `json:"security_auto_shutdown"` (`config.go:2527`): `bool`
            41 => d.bool_(&mut self.security_auto_shutdown, "bool"),
            // `ARPProtectionEnabled` — `json:"arp_protection_enabled"` (`config.go:2528`): `bool`
            42 => d.bool_(&mut self.arp_protection_enabled, "bool"),
            // `KMSKeys` — `json:"kms_keys"` (`config.go:2532`): `[]KMSKey`
            43 => d.struct_vec(&mut self.kms_keys, "[]config.KMSKey"),
            // `IMDSDisabled` — `json:"imds_disabled"` (`config.go:2533`): `bool`
            44 => d.bool_(&mut self.imds_disabled, "bool"),
            // `IMDSRequireToken` — `json:"imds_require_token"` (`config.go:2534`): `bool`
            45 => d.bool_(&mut self.imds_require_token, "bool"),
            // `BackupEncryptionEnabled` — `json:"backup_encryption_enabled"` (`config.go:2537`): `bool`
            46 => d.bool_(&mut self.backup_encryption_enabled, "bool"),
            // `BackupEncryptionKey` — `json:"backup_encryption_key"` (`config.go:2540`): `string`
            47 => d.string(&mut self.backup_encryption_key, "string"),
            // `BackupRetentionDays` — `json:"backup_retention_days"` (`config.go:2542`): `int`
            48 => d.int(&mut self.backup_retention_days, "int"),
            // `HostAutoStartMode` — `json:"host_auto_start_mode"` (`config.go:2545`): `string`
            49 => d.string(&mut self.host_auto_start_mode, "string"),
            // `IPAntiSpoofEnabled` — `json:"ip_anti_spoof_enabled"` (`config.go:2548`): `bool`
            50 => d.bool_(&mut self.ip_anti_spoof_enabled, "bool"),
            // `AbuseDetectionEnabled` — `json:"abuse_detection_enabled"` (`config.go:2552`): `bool`
            51 => d.bool_(&mut self.abuse_detection_enabled, "bool"),
            // `AbuseAutoOpenCases` — `json:"abuse_auto_open_cases"` (`config.go:2555`): `bool`
            52 => d.bool_(&mut self.abuse_auto_open_cases, "bool"),
            // `AbuseAutoDispose` — `json:"abuse_auto_dispose"` (`config.go:2559`): `bool`
            53 => d.bool_(&mut self.abuse_auto_dispose, "bool"),
            // `Notifications` — `json:"notifications"` (`config.go:2560`): `NotificationConfig`
            54 => d.struct_(&mut self.notifications),
            // `TaskConcurrency` — `json:"task_concurrency"` (`config.go:2561`): `int`
            55 => d.int(&mut self.task_concurrency, "int"),
            // `TaskQueueMaxPending` — `json:"task_queue_max_pending"` (`config.go:2562`): `int`
            56 => d.int(&mut self.task_queue_max_pending, "int"),
            // `Language` — `json:"language"` (`config.go:2563`): `string`
            57 => d.string(&mut self.language, "string"),
            // `SSL` — `json:"ssl"` (`config.go:2564`): `SSLConfig`
            58 => d.struct_(&mut self.ssl),
            // `SSLCertificates` — `json:"ssl_certificates"` (`config.go:2565`): `map[string]SSLConfig`
            59 => d.map_struct(&mut self.ssl_certificates, "map[string]config.SSLConfig"),
            // `StoragePools` — `json:"storage_pools"` (`config.go:2566`): `[]StoragePool`
            60 => d.struct_vec(&mut self.storage_pools, "[]config.StoragePool"),
            // `SSHKeys` — `json:"ssh_keys"` (`config.go:2567`): `[]SSHKey`
            61 => d.struct_vec(&mut self.ssh_keys, "[]config.SSHKey"),
            // `PolicyRules` — `json:"policy_rules"` (`config.go:2568`): `[]PolicyRule`
            62 => d.struct_vec(&mut self.policy_rules, "[]config.PolicyRule"),
            // `PolicyHistory` — `json:"policy_history"` (`config.go:2569`): `[]PolicyTriggerRecord`
            63 => d.struct_vec(&mut self.policy_history, "[]config.PolicyTriggerRecord"),
            // `Nodes` — `json:"nodes"` (`config.go:2570`): `[]Node`
            64 => d.struct_vec(&mut self.nodes, "[]config.Node"),
            // `AgentPairingKey` — `json:"agent_pairing_key"` (`config.go:2574`): `string`
            65 => d.string(&mut self.agent_pairing_key, "string"),
            // `AgentPairingKeyExpiry` — `json:"agent_pairing_key_expiry"` (`config.go:2575`): `string`
            66 => d.string(&mut self.agent_pairing_key_expiry, "string"),
            // `UpdateSource` — `json:"update_source"` (`config.go:2583`): `UpdateSource`
            67 => d.struct_(&mut self.update_source),
            // `Regions` — `json:"regions"` (`config.go:2584`): `[]Region`
            68 => d.struct_vec(&mut self.regions, "[]config.Region"),
            // `NodeGroups` — `json:"node_groups"` (`config.go:2585`): `[]NodeGroup`
            69 => d.struct_vec(&mut self.node_groups, "[]config.NodeGroup"),
            // `Clusters` — `json:"clusters"` (`config.go:2586`): `[]Cluster`
            70 => d.struct_vec(&mut self.clusters, "[]config.Cluster"),
            // `Cells` — `json:"cells"` (`config.go:2587`): `[]Cell`
            71 => d.struct_vec(&mut self.cells, "[]config.Cell"),
            // `IPGroups` — `json:"ip_groups"` (`config.go:2588`): `[]IPGroup`
            72 => d.struct_vec(&mut self.ip_groups, "[]config.IPGroup"),
            // `IPSegments` — `json:"ip_segments"` (`config.go:2591`): `[]IPSegment`
            73 => d.struct_vec(&mut self.ip_segments, "[]config.IPSegment"),
            // `IPPoolGroups` — `json:"ip_pool_groups"` (`config.go:2592`): `[]IPPoolGroup`
            74 => d.struct_vec(&mut self.ip_pool_groups, "[]config.IPPoolGroup"),
            // `VPCs` — `json:"vpcs"` (`config.go:2594`): `[]VPC`
            75 => d.struct_vec(&mut self.vpcs, "[]config.VPC"),
            // `PlacementGroups` — `json:"placement_groups"` (`config.go:2596`): `[]PlacementGroup`
            76 => d.struct_vec(&mut self.placement_groups, "[]config.PlacementGroup"),
            // `Flavors` — `json:"flavors"` (`config.go:2598`): `[]Flavor`
            77 => d.struct_vec(&mut self.flavors, "[]config.Flavor"),
            // `AlertRules` — `json:"alert_rules"` (`config.go:2600`): `[]AlertRule`
            78 => d.struct_vec(&mut self.alert_rules, "[]config.AlertRule"),
            // `AlertEvents` — `json:"alert_events"` (`config.go:2601`): `[]AlertEvent`
            79 => d.struct_vec(&mut self.alert_events, "[]config.AlertEvent"),
            // `LoadBalancers` — `json:"load_balancers"` (`config.go:2604`): `[]LoadBalancer`
            80 => d.struct_vec(&mut self.load_balancers, "[]config.LoadBalancer"),
            // `MigrationPolicy` — `json:"migration_policy"` (`config.go:2607`): `MigrationPolicy`
            81 => d.struct_(&mut self.migration_policy),
            // `MigrationRecords` — `json:"migration_records"` (`config.go:2608`): `[]MigrationRecord`
            82 => d.struct_vec(&mut self.migration_records, "[]config.MigrationRecord"),
            // `ISOFiles` — `json:"iso_files"` (`config.go:2609`): `[]ISOFile`
            83 => d.struct_vec(&mut self.iso_files, "[]config.ISOFile"),
            // `SecGroups` — `json:"sec_groups"` (`config.go:2610`): `[]secgroup.Group`
            84 => d.struct_vec(&mut self.sec_groups, "[]secgroup.Group"),
            // `SecGroupRules` — `json:"sec_group_rules"` (`config.go:2611`): `[]secgroup.Rule`
            85 => d.struct_vec(&mut self.sec_group_rules, "[]secgroup.Rule"),
            // `SecurityGroupEnforced` — `json:"security_group_enforced"` (`config.go:2617`): `bool`
            86 => d.bool_(&mut self.security_group_enforced, "bool"),
            // `MetricRetentionDays` — `json:"metric_retention_days"` (`config.go:2618`): `int`
            87 => d.int(&mut self.metric_retention_days, "int"),
            // `AuditRetentionDays` — `json:"audit_retention_days"` (`config.go:2619`): `int`
            88 => d.int(&mut self.audit_retention_days, "int"),
            // `RecycleRetentionDays` — `json:"recycle_retention_days"` (`config.go:2626`): `int`
            89 => d.int(&mut self.recycle_retention_days, "int"),
            // `RecycleRetentionHours` — `json:"recycle_retention_hours"` (`config.go:2629`): `int`
            90 => d.int(&mut self.recycle_retention_hours, "int"),
            // `BackupSettings` — `json:"backup_settings"` (`config.go:2630`): `BackupSettings`
            91 => d.struct_(&mut self.backup_settings),
            // `InstanceBackupSettings` — `json:"instance_backup_settings"` (`config.go:2631`): `InstanceBackupSettings`
            92 => d.struct_(&mut self.instance_backup_settings),
            // `RemoteBackupSettings` — `json:"remote_backup_settings"` (`config.go:2633`): `RemoteBackupSettings`
            93 => d.struct_(&mut self.remote_backup_settings),
            // `Backups` — `json:"backups"` (`config.go:2634`): `[]BackupRecord`
            94 => d.struct_vec(&mut self.backups, "[]config.BackupRecord"),
            // `InstanceBackups` — `json:"instance_backups"` (`config.go:2635`): `[]InstanceBackup`
            95 => d.struct_vec(&mut self.instance_backups, "[]config.InstanceBackup"),
            // `BackupPlans` — `json:"backup_plans"` (`config.go:2637`): `[]BackupPlan`
            96 => d.struct_vec(&mut self.backup_plans, "[]config.BackupPlan"),
            // `APIRateLimit` — `json:"api_rate_limit"` (`config.go:2638`): `APIRateLimitConfig`
            97 => d.struct_(&mut self.api_rate_limit),
            // `SMTPSettings` — `json:"smtp_settings"` (`config.go:2639`): `SMTPSettings`
            98 => d.struct_(&mut self.smtp_settings),
            // `DDNSSettings` — `json:"ddns_settings"` (`config.go:2641`): `DDNSSettings`
            99 => d.struct_(&mut self.ddns_settings),
            // `RDNSSettings` — `json:"rdns_settings"` (`config.go:2643`): `RDNSSettings`
            100 => d.struct_(&mut self.rdns_settings),
            // `Tenants` — `json:"tenants"` (`config.go:2644`): `[]Tenant`
            101 => d.struct_vec(&mut self.tenants, "[]config.Tenant"),
            // `ResourcePackages` — `json:"resource_packages"` (`config.go:2647`): `[]ResourcePackage`
            102 => d.struct_vec(&mut self.resource_packages, "[]config.ResourcePackage"),
            // `MemoryOvercommitRatio` — `json:"memory_overcommit_ratio"` (`config.go:2648`): `float64`
            103 => d.float(&mut self.memory_overcommit_ratio, "float64"),
            // `MemoryOvercommitEnabled` — `json:"memory_overcommit_enabled"` (`config.go:2649`): `bool`
            104 => d.bool_(&mut self.memory_overcommit_enabled, "bool"),
            // `KSMTuning` — `json:"ksm_tuning"` (`config.go:2650`): `KSMTuningConfig`
            105 => d.struct_(&mut self.ksm_tuning),
            // `OVNExternal` — `json:"ovn_external"` (`config.go:2653`): `OVNExternalConfig`
            106 => d.struct_(&mut self.ovn_external),
            // `OVNExternalHost` — `json:"ovn_external_host"` (`config.go:2657`): `*OVNExternalHostSpec`
            107 => d.ptr_struct(&mut self.ovn_external_host),
            // `OVNDirtyVPCs` — `json:"ovn_dirty_vpcs"` (`config.go:2661`): `[]string`
            108 => d.strings(&mut self.ovn_dirty_vpcs, "[]string"),
            // `NATSubnetOversubscription` — `json:"nat_subnet_oversubscription"` (`config.go:2665`): `bool`
            109 => d.bool_(&mut self.nat_subnet_oversubscription, "bool"),
            // `DiskOvercommitRatio` — `json:"disk_overcommit_ratio"` (`config.go:2668`): `float64`
            110 => d.float(&mut self.disk_overcommit_ratio, "float64"),
            // `DefaultDiskReadMBps` — `json:"default_disk_read_mbps"` (`config.go:2672`): `int`
            111 => d.int(&mut self.default_disk_read_mbps, "int"),
            // `DefaultDiskWriteMBps` — `json:"default_disk_write_mbps"` (`config.go:2673`): `int`
            112 => d.int(&mut self.default_disk_write_mbps, "int"),
            // `DefaultCPUPercent` — `json:"default_cpu_percent"` (`config.go:2679`): `int`
            113 => d.int(&mut self.default_cpu_percent, "int"),
            // `KVMDefaultCPUMode` — `json:"kvm_default_cpu_mode"` (`config.go:2685`): `string`
            114 => d.string(&mut self.kvm_default_cpu_mode, "string"),
            // `FeatureFlags` — `json:"feature_flags"` (`config.go:2690`): `FeatureFlags`
            115 => d.map_bool(&mut self.feature_flags, "config.FeatureFlags"),
            // `Recipes` — `json:"recipes"` (`config.go:2693`): `[]Recipe`
            116 => d.struct_vec(&mut self.recipes, "[]config.Recipe"),
            // `Webhooks` — `json:"webhooks"` (`config.go:2696`): `[]WebhookSubscription`
            117 => d.struct_vec(&mut self.webhooks, "[]config.WebhookSubscription"),
            // `ScheduledActions` — `json:"scheduled_actions"` (`config.go:2701`): `[]ScheduledAction`
            118 => d.struct_vec(&mut self.scheduled_actions, "[]config.ScheduledAction"),
            // `LoginFooterText` — `json:"login_footer_text"` (`config.go:2705`): `string`
            119 => d.string(&mut self.login_footer_text, "string"),
            // `LoginFooterHidden` — `json:"login_footer_hidden"` (`config.go:2707`): `bool`
            120 => d.bool_(&mut self.login_footer_hidden, "bool"),
            // `BrandName` — `json:"brand_name"` (`config.go:2712`): `string`
            121 => d.string(&mut self.brand_name, "string"),
            // `BrandLogo` — `json:"brand_logo"` (`config.go:2713`): `string`
            122 => d.string(&mut self.brand_logo, "string"),
            // `BrandFavicon` — `json:"brand_favicon"` (`config.go:2714`): `string`
            123 => d.string(&mut self.brand_favicon, "string"),
            // `BrandLoginTitle` — `json:"brand_login_title"` (`config.go:2715`): `string`
            124 => d.string(&mut self.brand_login_title, "string"),
            // `BrandPoweredHidden` — `json:"brand_powered_hidden"` (`config.go:2716`): `bool`
            125 => d.bool_(&mut self.brand_powered_hidden, "bool"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `UpdateSource` as `encoding/json` *decodes* it (`config.go:2387`).
///
/// `KEYS` is 6 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for UpdateSource {
    const NAME: &'static str = "UpdateSource";
    const TYPE: &'static str = "config.UpdateSource";
    const KEYS: &'static [&'static str] = &[
        "platform",
        "owner",
        "repo",
        "branch",
        "token",
        "asset_prefix",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Platform` — `json:"platform"` (`config.go:2388`): `string`
            0 => d.string(&mut self.platform, "string"),
            // `Owner` — `json:"owner"` (`config.go:2389`): `string`
            1 => d.string(&mut self.owner, "string"),
            // `Repo` — `json:"repo"` (`config.go:2390`): `string`
            2 => d.string(&mut self.repo, "string"),
            // `Branch` — `json:"branch"` (`config.go:2391`): `string`
            3 => d.string(&mut self.branch, "string"),
            // `Token` — `json:"token"` (`config.go:2392`): `string`
            4 => d.string(&mut self.token, "string"),
            // `AssetPrefix` — `json:"asset_prefix"` (`config.go:2393`): `string`
            5 => d.string(&mut self.asset_prefix, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `APIRateLimitConfig` as `encoding/json` *decodes* it (`config.go:1957`).
///
/// `KEYS` is 2 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for APIRateLimitConfig {
    const NAME: &'static str = "APIRateLimitConfig";
    const TYPE: &'static str = "config.APIRateLimitConfig";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "per_minute",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`config.go:1958`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `PerMinute` — `json:"per_minute"` (`config.go:1959`): `int`
            1 => d.int(&mut self.per_minute, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `ScheduledAction` as `encoding/json` *decodes* it (`config.go:2720`).
///
/// `KEYS` is 10 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for ScheduledAction {
    const NAME: &'static str = "ScheduledAction";
    const TYPE: &'static str = "config.ScheduledAction";
    const KEYS: &'static [&'static str] = &[
        "id",
        "container_id",
        "container_name",
        "type",
        "repeat",
        "execute_at",
        "last_run_at",
        "enabled",
        "created_at",
        "created_by",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2721`): `string`
            0 => d.string(&mut self.id, "string"),
            // `ContainerID` — `json:"container_id"` (`config.go:2722`): `int`
            1 => d.int(&mut self.container_id, "int"),
            // `ContainerName` — `json:"container_name"` (`config.go:2723`): `string`
            2 => d.string(&mut self.container_name, "string"),
            // `Type` — `json:"type"` (`config.go:2725`): `string`
            3 => d.string(&mut self.type_, "string"),
            // `Repeat` — `json:"repeat"` (`config.go:2726`): `string`
            4 => d.string(&mut self.repeat, "string"),
            // `ExecuteAt` — `json:"execute_at"` (`config.go:2729`): `string`
            5 => d.string(&mut self.execute_at, "string"),
            // `LastRunAt` — `json:"last_run_at"` (`config.go:2731`): `string`
            6 => d.string(&mut self.last_run_at, "string"),
            // `Enabled` — `json:"enabled"` (`config.go:2732`): `bool`
            7 => d.bool_(&mut self.enabled, "bool"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2733`): `string`
            8 => d.string(&mut self.created_at, "string"),
            // `CreatedBy` — `json:"created_by"` (`config.go:2734`): `string`
            9 => d.string(&mut self.created_by, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `WebhookSubscription` as `encoding/json` *decodes* it (`config.go:2743`).
///
/// `KEYS` is 13 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for WebhookSubscription {
    const NAME: &'static str = "WebhookSubscription";
    const TYPE: &'static str = "config.WebhookSubscription";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "url",
        "secret",
        "event_types",
        "enabled",
        "consecutive_failures",
        "last_delivery_at",
        "last_delivery_status",
        "auto_disabled_reason",
        "created_at",
        "owner_subject",
        "owner_type",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2744`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2745`): `string`
            1 => d.string(&mut self.name, "string"),
            // `URL` — `json:"url"` (`config.go:2746`): `string`
            2 => d.string(&mut self.url, "string"),
            // `Secret` — `json:"secret"` (`config.go:2747`): `string`
            3 => d.string(&mut self.secret, "string"),
            // `EventTypes` — `json:"event_types"` (`config.go:2748`): `[]string`
            4 => d.strings(&mut self.event_types, "[]string"),
            // `Enabled` — `json:"enabled"` (`config.go:2749`): `bool`
            5 => d.bool_(&mut self.enabled, "bool"),
            // `ConsecutiveFailures` — `json:"consecutive_failures"` (`config.go:2750`): `int`
            6 => d.int(&mut self.consecutive_failures, "int"),
            // `LastDeliveryAt` — `json:"last_delivery_at"` (`config.go:2751`): `string`
            7 => d.string(&mut self.last_delivery_at, "string"),
            // `LastDeliveryStatus` — `json:"last_delivery_status"` (`config.go:2752`): `string`
            8 => d.string(&mut self.last_delivery_status, "string"),
            // `AutoDisabledReason` — `json:"auto_disabled_reason"` (`config.go:2753`): `string`
            9 => d.string(&mut self.auto_disabled_reason, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2754`): `string`
            10 => d.string(&mut self.created_at, "string"),
            // `OwnerSubject` — `json:"owner_subject"` (`config.go:2758`): `string`
            11 => d.string(&mut self.owner_subject, "string"),
            // `OwnerType` — `json:"owner_type"` (`config.go:2760`): `string`
            12 => d.string(&mut self.owner_type, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `KSMTuningConfig` as `encoding/json` *decodes* it (`config.go:2851`).
///
/// `KEYS` is 4 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for KSMTuningConfig {
    const NAME: &'static str = "KSMTuningConfig";
    const TYPE: &'static str = "config.KSMTuningConfig";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "pages_to_scan",
        "sleep_millisecs",
        "use_tune_ksm",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`config.go:2852`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `PagesToScan` — `json:"pages_to_scan"` (`config.go:2853`): `int`
            1 => d.int(&mut self.pages_to_scan, "int"),
            // `SleepMillisecs` — `json:"sleep_millisecs"` (`config.go:2854`): `int`
            2 => d.int(&mut self.sleep_millisecs, "int"),
            // `UseTuneKSM` — `json:"use_tune_ksm"` (`config.go:2855`): `bool`
            3 => d.bool_(&mut self.use_tune_ksm, "bool"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}
