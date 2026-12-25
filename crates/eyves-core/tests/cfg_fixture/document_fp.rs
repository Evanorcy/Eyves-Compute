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

use super::document::*;

/// `EyvescloudConfig` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_eyvescloud_config(value: &EyvescloudConfig, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "AdminUser" => fingerprint(&value.admin_user),
        "AdminPassHash" => fingerprint(&value.admin_pass_hash),
        "AdminTokenVersion" => fingerprint(&value.admin_token_version),
        "AdminTOTPSecret" => fingerprint(&value.admin_totp_secret),
        "AdminTOTPEnabled" => fingerprint(&value.admin_totp_enabled),
        "AdminTOTPLastCounter" => fingerprint(&value.admin_totp_last_counter),
        "AdminBackupCodes" => fingerprint(&value.admin_backup_codes),
        "AdminPath" => fingerprint(&value.admin_path),
        "PanelDomain" => fingerprint(&value.panel_domain),
        "TurnstileSiteKey" => fingerprint(&value.turnstile_site_key),
        "TurnstileSecretKey" => fingerprint(&value.turnstile_secret_key),
        "TurnstileAdminLogin" => fingerprint(&value.turnstile_admin_login),
        "TurnstileUserLogin" => fingerprint(&value.turnstile_user_login),
        "JWTSecret" => fingerprint(&value.jwt_secret),
        "Port" => fingerprint(&value.port),
        "DataDir" => fingerprint(&value.data_dir),
        "Containers" => fingerprint(&value.containers),
        "AutoStartDefaultMigrated" => fingerprint(&value.autostart_default_migrated),
        "TenantIPQuotaMigrated" => fingerprint(&value.tenant_ip_quota_migrated),
        "NextContainerID" => fingerprint(&value.next_container_id),
        "NextVNCPort" => fingerprint(&value.next_vnc_port),
        "NextSSHPort" => fingerprint(&value.next_ssh_port),
        "NATPortStart" => fingerprint(&value.nat_port_start),
        "NATPortEnd" => fingerprint(&value.nat_port_end),
        "LXCNATSubnet" => fingerprint(&value.lxc_nat_subnet),
        "KVMNATSubnet" => fingerprint(&value.kvm_nat_subnet),
        "SetupComplete" => fingerprint(&value.setup_complete),
        "SubUsers" => fingerprint(&value.sub_users),
        "Admins" => fingerprint(&value.admins),
        "ApiKeys" => fingerprint(&value.api_keys),
        "AuditLogs" => fingerprint(&value.audit_logs),
        "Tasks" => fingerprint(&value.tasks),
        "LoginLogs" => fingerprint(&value.login_logs),
        "EnabledImages" => fingerprint(&value.enabled_images),
        "CustomKVMImages" => fingerprint(&value.custom_kvm_images),
        "CustomLXCImages" => fingerprint(&value.custom_lxc_images),
        "Snapshots" => fingerprint(&value.snapshots),
        "PublicIPv4Pool" => fingerprint(&value.public_ipv4_pool),
        "PublicIPv6Prefixes" => fingerprint(&value.public_ipv6_prefixes),
        "WebSSHAllowedOrigins" => fingerprint(&value.webssh_allowed_origins),
        "PanelAccessPolicy" => fingerprint(&value.panel_access_policy),
        "SecurityAutoShutdown" => fingerprint(&value.security_auto_shutdown),
        "ARPProtectionEnabled" => fingerprint(&value.arp_protection_enabled),
        "KMSKeys" => fingerprint(&value.kms_keys),
        "IMDSDisabled" => fingerprint(&value.imds_disabled),
        "IMDSRequireToken" => fingerprint(&value.imds_require_token),
        "BackupEncryptionEnabled" => fingerprint(&value.backup_encryption_enabled),
        "BackupEncryptionKey" => fingerprint(&value.backup_encryption_key),
        "BackupRetentionDays" => fingerprint(&value.backup_retention_days),
        "HostAutoStartMode" => fingerprint(&value.host_auto_start_mode),
        "IPAntiSpoofEnabled" => fingerprint(&value.ip_anti_spoof_enabled),
        "AbuseDetectionEnabled" => fingerprint(&value.abuse_detection_enabled),
        "AbuseAutoOpenCases" => fingerprint(&value.abuse_auto_open_cases),
        "AbuseAutoDispose" => fingerprint(&value.abuse_auto_dispose),
        "Notifications" => fingerprint(&value.notifications),
        "TaskConcurrency" => fingerprint(&value.task_concurrency),
        "TaskQueueMaxPending" => fingerprint(&value.task_queue_max_pending),
        "Language" => fingerprint(&value.language),
        "SSL" => fingerprint(&value.ssl),
        "SSLCertificates" => fingerprint(&value.ssl_certificates),
        "StoragePools" => fingerprint(&value.storage_pools),
        "SSHKeys" => fingerprint(&value.ssh_keys),
        "PolicyRules" => fingerprint(&value.policy_rules),
        "PolicyHistory" => fingerprint(&value.policy_history),
        "Nodes" => fingerprint(&value.nodes),
        "AgentPairingKey" => fingerprint(&value.agent_pairing_key),
        "AgentPairingKeyExpiry" => fingerprint(&value.agent_pairing_key_expiry),
        "UpdateSource" => fingerprint(&value.update_source),
        "Regions" => fingerprint(&value.regions),
        "NodeGroups" => fingerprint(&value.node_groups),
        "Clusters" => fingerprint(&value.clusters),
        "Cells" => fingerprint(&value.cells),
        "IPGroups" => fingerprint(&value.ip_groups),
        "IPSegments" => fingerprint(&value.ip_segments),
        "IPPoolGroups" => fingerprint(&value.ip_pool_groups),
        "VPCs" => fingerprint(&value.vpcs),
        "PlacementGroups" => fingerprint(&value.placement_groups),
        "Flavors" => fingerprint(&value.flavors),
        "AlertRules" => fingerprint(&value.alert_rules),
        "AlertEvents" => fingerprint(&value.alert_events),
        "LoadBalancers" => fingerprint(&value.load_balancers),
        "MigrationPolicy" => fingerprint(&value.migration_policy),
        "MigrationRecords" => fingerprint(&value.migration_records),
        "ISOFiles" => fingerprint(&value.iso_files),
        "SecGroups" => fingerprint(&value.sec_groups),
        "SecGroupRules" => fingerprint(&value.sec_group_rules),
        "SecurityGroupEnforced" => fingerprint(&value.security_group_enforced),
        "MetricRetentionDays" => fingerprint(&value.metric_retention_days),
        "AuditRetentionDays" => fingerprint(&value.audit_retention_days),
        "RecycleRetentionDays" => fingerprint(&value.recycle_retention_days),
        "RecycleRetentionHours" => fingerprint(&value.recycle_retention_hours),
        "BackupSettings" => fingerprint(&value.backup_settings),
        "InstanceBackupSettings" => fingerprint(&value.instance_backup_settings),
        "RemoteBackupSettings" => fingerprint(&value.remote_backup_settings),
        "Backups" => fingerprint(&value.backups),
        "InstanceBackups" => fingerprint(&value.instance_backups),
        "BackupPlans" => fingerprint(&value.backup_plans),
        "APIRateLimit" => fingerprint(&value.api_rate_limit),
        "SMTPSettings" => fingerprint(&value.smtp_settings),
        "DDNSSettings" => fingerprint(&value.ddns_settings),
        "RDNSSettings" => fingerprint(&value.rdns_settings),
        "Tenants" => fingerprint(&value.tenants),
        "ResourcePackages" => fingerprint(&value.resource_packages),
        "MemoryOvercommitRatio" => fingerprint(&value.memory_overcommit_ratio),
        "MemoryOvercommitEnabled" => fingerprint(&value.memory_overcommit_enabled),
        "KSMTuning" => fingerprint(&value.ksm_tuning),
        "OVNExternal" => fingerprint(&value.ovn_external),
        "OVNExternalHost" => fingerprint(&value.ovn_external_host),
        "OVNDirtyVPCs" => fingerprint(&value.ovn_dirty_vpcs),
        "NATSubnetOversubscription" => fingerprint(&value.nat_subnet_oversubscription),
        "DiskOvercommitRatio" => fingerprint(&value.disk_overcommit_ratio),
        "DefaultDiskReadMBps" => fingerprint(&value.default_disk_read_mbps),
        "DefaultDiskWriteMBps" => fingerprint(&value.default_disk_write_mbps),
        "DefaultCPUPercent" => fingerprint(&value.default_cpu_percent),
        "KVMDefaultCPUMode" => fingerprint(&value.kvm_default_cpu_mode),
        "FeatureFlags" => fingerprint(&value.feature_flags),
        "Recipes" => fingerprint(&value.recipes),
        "Webhooks" => fingerprint(&value.webhooks),
        "ScheduledActions" => fingerprint(&value.scheduled_actions),
        "LoginFooterText" => fingerprint(&value.login_footer_text),
        "LoginFooterHidden" => fingerprint(&value.login_footer_hidden),
        "BrandName" => fingerprint(&value.brand_name),
        "BrandLogo" => fingerprint(&value.brand_logo),
        "BrandFavicon" => fingerprint(&value.brand_favicon),
        "BrandLoginTitle" => fingerprint(&value.brand_login_title),
        "BrandPoweredHidden" => fingerprint(&value.brand_powered_hidden),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `UpdateSource` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_update_source(value: &UpdateSource, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Platform" => fingerprint(&value.platform),
        "Owner" => fingerprint(&value.owner),
        "Repo" => fingerprint(&value.repo),
        "Branch" => fingerprint(&value.branch),
        "Token" => fingerprint(&value.token),
        "AssetPrefix" => fingerprint(&value.asset_prefix),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `APIRateLimitConfig` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_api_rate_limit_config(value: &APIRateLimitConfig, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "PerMinute" => fingerprint(&value.per_minute),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `ScheduledAction` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_scheduled_action(value: &ScheduledAction, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "ContainerID" => fingerprint(&value.container_id),
        "ContainerName" => fingerprint(&value.container_name),
        "Type" => fingerprint(&value.type_),
        "Repeat" => fingerprint(&value.repeat),
        "ExecuteAt" => fingerprint(&value.execute_at),
        "LastRunAt" => fingerprint(&value.last_run_at),
        "Enabled" => fingerprint(&value.enabled),
        "CreatedAt" => fingerprint(&value.created_at),
        "CreatedBy" => fingerprint(&value.created_by),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `WebhookSubscription` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_webhook_subscription(value: &WebhookSubscription, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "URL" => fingerprint(&value.url),
        "Secret" => fingerprint(&value.secret),
        "EventTypes" => fingerprint(&value.event_types),
        "Enabled" => fingerprint(&value.enabled),
        "ConsecutiveFailures" => fingerprint(&value.consecutive_failures),
        "LastDeliveryAt" => fingerprint(&value.last_delivery_at),
        "LastDeliveryStatus" => fingerprint(&value.last_delivery_status),
        "AutoDisabledReason" => fingerprint(&value.auto_disabled_reason),
        "CreatedAt" => fingerprint(&value.created_at),
        "OwnerSubject" => fingerprint(&value.owner_subject),
        "OwnerType" => fingerprint(&value.owner_type),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `KSMTuningConfig` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_ksm_tuning_config(value: &KSMTuningConfig, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "PagesToScan" => fingerprint(&value.pages_to_scan),
        "SleepMillisecs" => fingerprint(&value.sleep_millisecs),
        "UseTuneKSM" => fingerprint(&value.use_tune_ksm),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `(struct, op, path)` for this group's structs — the three input columns of
/// `cfg_fingerprint.csv`. `None` means this tree has no builder for that pair, which is a
/// generator bug rather than a Go divergence.
pub fn project(name: &str, op: &str, path: &str) -> Option<String> {
    match name {
        "EyvescloudConfig" => match op {
            "zero" => fp_project_eyvescloud_config(&EyvescloudConfig::default(), path),
            "empty" => fp_project_eyvescloud_config(&empty_eyvescloud_config(), path),
            "full" => fp_project_eyvescloud_config(&full_eyvescloud_config(), path),
            "omit" => fp_project_eyvescloud_config(&omit_eyvescloud_config(), path),
            "lit" => fp_project_eyvescloud_config(&lit_eyvescloud_config(), path),
            _ => None,
        },
        "UpdateSource" => match op {
            "zero" => fp_project_update_source(&UpdateSource::default(), path),
            "empty" => fp_project_update_source(&empty_update_source(), path),
            "full" => fp_project_update_source(&full_update_source(), path),
            "omit" => fp_project_update_source(&omit_update_source(), path),
            "lit" => fp_project_update_source(&lit_update_source(), path),
            _ => None,
        },
        "APIRateLimitConfig" => match op {
            "zero" => fp_project_api_rate_limit_config(&APIRateLimitConfig::default(), path),
            "empty" => fp_project_api_rate_limit_config(&empty_api_rate_limit_config(), path),
            "full" => fp_project_api_rate_limit_config(&full_api_rate_limit_config(), path),
            "omit" => fp_project_api_rate_limit_config(&omit_api_rate_limit_config(), path),
            "lit" => fp_project_api_rate_limit_config(&lit_api_rate_limit_config(), path),
            _ => None,
        },
        "ScheduledAction" => match op {
            "zero" => fp_project_scheduled_action(&ScheduledAction::default(), path),
            "empty" => fp_project_scheduled_action(&empty_scheduled_action(), path),
            "full" => fp_project_scheduled_action(&full_scheduled_action(), path),
            "omit" => fp_project_scheduled_action(&omit_scheduled_action(), path),
            "lit" => fp_project_scheduled_action(&lit_scheduled_action(), path),
            _ => None,
        },
        "WebhookSubscription" => match op {
            "zero" => fp_project_webhook_subscription(&WebhookSubscription::default(), path),
            "empty" => fp_project_webhook_subscription(&empty_webhook_subscription(), path),
            "full" => fp_project_webhook_subscription(&full_webhook_subscription(), path),
            "omit" => fp_project_webhook_subscription(&omit_webhook_subscription(), path),
            "lit" => fp_project_webhook_subscription(&lit_webhook_subscription(), path),
            _ => None,
        },
        "KSMTuningConfig" => match op {
            "zero" => fp_project_ksm_tuning_config(&KSMTuningConfig::default(), path),
            "empty" => fp_project_ksm_tuning_config(&empty_ksm_tuning_config(), path),
            "full" => fp_project_ksm_tuning_config(&full_ksm_tuning_config(), path),
            "omit" => fp_project_ksm_tuning_config(&omit_ksm_tuning_config(), path),
            "lit" => fp_project_ksm_tuning_config(&lit_ksm_tuning_config(), path),
            _ => None,
        },
        _ => None,
    }
}
