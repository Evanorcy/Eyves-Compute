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

//! The `app_meta` document itself and the settings that hang directly off it.

use crate::goenc;
use crate::gojson;
use std::collections::BTreeMap;
use crate::cfg_model::{AdminAccount, AlertEvent, AlertRule, ApiKeyConfig, AuditLog, BackupPlan, BackupRecord, BackupSettings, Cell, Cluster, Container, CustomKVMImage, CustomLXCImage, DDNSSettings, FeatureFlags, Flavor, IPGroup, IPPoolGroup, IPSegment, ISOFile, InstanceBackup, InstanceBackupSettings, KMSKey, LoadBalancer, MigrationPolicy, MigrationRecord, Node, NodeGroup, NotificationConfig, OVNExternalConfig, OVNExternalHostSpec, PanelAccessPolicy, PlacementGroup, PolicyRule, PolicyTriggerRecord, PublicIPv4Assignment, PublicIPv6Prefix, RDNSSettings, Recipe, Region, RemoteBackupSettings, ResourcePackage, SMTPSettings, SSHKey, SSLConfig, SavedLoginLog, SavedTask, SecGroup, SecGroupRule, Snapshot, StoragePool, SubUser, Tenant, VPC};

/// `EyvescloudConfig` as upstream declares it at `config.go:2471`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EyvescloudConfig {
    /// `AdminUser` — `json:"admin_user"` (`config.go:2472`).
    pub admin_user: String,
    /// `AdminPassHash` — `json:"admin_pass_hash"` (`config.go:2473`).
    pub admin_pass_hash: String,
    /// `AdminTokenVersion` — `json:"admin_token_version"` (`config.go:2474`).
    pub admin_token_version: i64,
    /// `AdminTOTPSecret` — `json:"admin_totp_secret",omitempty` (`config.go:2475`).
    pub admin_totp_secret: String,
    /// `AdminTOTPEnabled` — `json:"admin_totp_enabled"` (`config.go:2476`).
    pub admin_totp_enabled: bool,
    /// `AdminTOTPLastCounter` — `json:"admin_totp_last_counter",omitempty` (`config.go:2479`).
    pub admin_totp_last_counter: u64,
    /// `AdminBackupCodes` — `json:"admin_backup_codes",omitempty` (`config.go:2480`).
    pub admin_backup_codes: Option<Vec<String>>,
    /// `AdminPath` — `json:"admin_path",omitempty` (`config.go:2482`).
    pub admin_path: String,
    /// `PanelDomain` — `json:"panel_domain",omitempty` (`config.go:2486`).
    pub panel_domain: String,
    /// `TurnstileSiteKey` — `json:"turnstile_site_key",omitempty` (`config.go:2489`).
    pub turnstile_site_key: String,
    /// `TurnstileSecretKey` — `json:"turnstile_secret_key",omitempty` (`config.go:2490`).
    pub turnstile_secret_key: String,
    /// `TurnstileAdminLogin` — `json:"turnstile_admin_login",omitempty` (`config.go:2493`).
    pub turnstile_admin_login: bool,
    /// `TurnstileUserLogin` — `json:"turnstile_user_login",omitempty` (`config.go:2494`).
    pub turnstile_user_login: bool,
    /// `JWTSecret` — `json:"jwt_secret"` (`config.go:2495`).
    pub jwt_secret: String,
    /// `Port` — `json:"port"` (`config.go:2496`).
    pub port: i64,
    /// `DataDir` — `json:"data_dir"` (`config.go:2497`).
    pub data_dir: String,
    /// `Containers` — `json:"containers"` (`config.go:2498`).
    pub containers: Option<Vec<Container>>,
    /// `AutoStartDefaultMigrated` — `json:"autostart_default_migrated",omitempty` (`config.go:2501`).
    pub autostart_default_migrated: bool,
    /// `TenantIPQuotaMigrated` — `json:"tenant_ip_quota_migrated",omitempty` (`config.go:2504`).
    pub tenant_ip_quota_migrated: bool,
    /// `NextContainerID` — `json:"next_container_id"` (`config.go:2505`).
    pub next_container_id: i64,
    /// `NextVNCPort` — `json:"next_vnc_port"` (`config.go:2506`).
    pub next_vnc_port: i64,
    /// `NextSSHPort` — `json:"next_ssh_port"` (`config.go:2507`).
    pub next_ssh_port: i64,
    /// `NATPortStart` — `json:"nat_port_start"` (`config.go:2508`).
    pub nat_port_start: i64,
    /// `NATPortEnd` — `json:"nat_port_end"` (`config.go:2509`).
    pub nat_port_end: i64,
    /// `LXCNATSubnet` — `json:"lxc_nat_subnet"` (`config.go:2510`).
    pub lxc_nat_subnet: String,
    /// `KVMNATSubnet` — `json:"kvm_nat_subnet"` (`config.go:2511`).
    pub kvm_nat_subnet: String,
    /// `SetupComplete` — `json:"setup_complete"` (`config.go:2512`).
    pub setup_complete: bool,
    /// `SubUsers` — `json:"sub_users"` (`config.go:2513`).
    pub sub_users: Option<Vec<SubUser>>,
    /// `Admins` — `json:"admins",omitempty` (`config.go:2514`).
    pub admins: Option<Vec<AdminAccount>>,
    /// `ApiKeys` — `json:"api_keys"` (`config.go:2515`).
    pub api_keys: Option<Vec<ApiKeyConfig>>,
    /// `AuditLogs` — `json:"audit_logs"` (`config.go:2516`).
    pub audit_logs: Option<Vec<AuditLog>>,
    /// `Tasks` — `json:"tasks"` (`config.go:2517`).
    pub tasks: Option<Vec<SavedTask>>,
    /// `LoginLogs` — `json:"login_logs"` (`config.go:2518`).
    pub login_logs: Option<Vec<SavedLoginLog>>,
    /// `EnabledImages` — `json:"enabled_images"` (`config.go:2519`).
    pub enabled_images: Option<Vec<String>>,
    /// `CustomKVMImages` — `json:"custom_kvm_images"` (`config.go:2520`).
    pub custom_kvm_images: Option<Vec<CustomKVMImage>>,
    /// `CustomLXCImages` — `json:"custom_lxc_images"` (`config.go:2521`).
    pub custom_lxc_images: Option<Vec<CustomLXCImage>>,
    /// `Snapshots` — `json:"snapshots"` (`config.go:2522`).
    pub snapshots: Option<Vec<Snapshot>>,
    /// `PublicIPv4Pool` — `json:"public_ipv4_pool"` (`config.go:2523`).
    pub public_ipv4_pool: Option<Vec<PublicIPv4Assignment>>,
    /// `PublicIPv6Prefixes` — `json:"public_ipv6_prefixes"` (`config.go:2524`).
    pub public_ipv6_prefixes: Option<Vec<PublicIPv6Prefix>>,
    /// `WebSSHAllowedOrigins` — `json:"webssh_allowed_origins"` (`config.go:2525`).
    pub webssh_allowed_origins: Option<Vec<String>>,
    /// `PanelAccessPolicy` — `json:"panel_access_policy"` (`config.go:2526`).
    pub panel_access_policy: PanelAccessPolicy,
    /// `SecurityAutoShutdown` — `json:"security_auto_shutdown"` (`config.go:2527`).
    pub security_auto_shutdown: bool,
    /// `ARPProtectionEnabled` — `json:"arp_protection_enabled"` (`config.go:2528`).
    pub arp_protection_enabled: bool,
    /// `KMSKeys` — `json:"kms_keys",omitempty` (`config.go:2532`).
    pub kms_keys: Option<Vec<KMSKey>>,
    /// `IMDSDisabled` — `json:"imds_disabled",omitempty` (`config.go:2533`).
    pub imds_disabled: bool,
    /// `IMDSRequireToken` — `json:"imds_require_token",omitempty` (`config.go:2534`).
    pub imds_require_token: bool,
    /// `BackupEncryptionEnabled` — `json:"backup_encryption_enabled",omitempty` (`config.go:2537`).
    pub backup_encryption_enabled: bool,
    /// `BackupEncryptionKey` — `json:"backup_encryption_key",omitempty` (`config.go:2540`).
    pub backup_encryption_key: String,
    /// `BackupRetentionDays` — `json:"backup_retention_days",omitempty` (`config.go:2542`).
    pub backup_retention_days: i64,
    /// `HostAutoStartMode` — `json:"host_auto_start_mode",omitempty` (`config.go:2545`).
    pub host_auto_start_mode: String,
    /// `IPAntiSpoofEnabled` — `json:"ip_anti_spoof_enabled"` (`config.go:2548`).
    pub ip_anti_spoof_enabled: bool,
    /// `AbuseDetectionEnabled` — `json:"abuse_detection_enabled"` (`config.go:2552`).
    pub abuse_detection_enabled: bool,
    /// `AbuseAutoOpenCases` — `json:"abuse_auto_open_cases"` (`config.go:2555`).
    pub abuse_auto_open_cases: bool,
    /// `AbuseAutoDispose` — `json:"abuse_auto_dispose"` (`config.go:2559`).
    pub abuse_auto_dispose: bool,
    /// `Notifications` — `json:"notifications"` (`config.go:2560`).
    pub notifications: NotificationConfig,
    /// `TaskConcurrency` — `json:"task_concurrency"` (`config.go:2561`).
    pub task_concurrency: i64,
    /// `TaskQueueMaxPending` — `json:"task_queue_max_pending"` (`config.go:2562`).
    pub task_queue_max_pending: i64,
    /// `Language` — `json:"language"` (`config.go:2563`).
    pub language: String,
    /// `SSL` — `json:"ssl"` (`config.go:2564`).
    pub ssl: SSLConfig,
    /// `SSLCertificates` — `json:"ssl_certificates"` (`config.go:2565`).
    pub ssl_certificates: Option<BTreeMap<String, SSLConfig>>,
    /// `StoragePools` — `json:"storage_pools"` (`config.go:2566`).
    pub storage_pools: Option<Vec<StoragePool>>,
    /// `SSHKeys` — `json:"ssh_keys"` (`config.go:2567`).
    pub ssh_keys: Option<Vec<SSHKey>>,
    /// `PolicyRules` — `json:"policy_rules"` (`config.go:2568`).
    pub policy_rules: Option<Vec<PolicyRule>>,
    /// `PolicyHistory` — `json:"policy_history"` (`config.go:2569`).
    pub policy_history: Option<Vec<PolicyTriggerRecord>>,
    /// `Nodes` — `json:"nodes",omitempty` (`config.go:2570`).
    pub nodes: Option<Vec<Node>>,
    /// `AgentPairingKey` — `json:"agent_pairing_key",omitempty` (`config.go:2574`).
    pub agent_pairing_key: String,
    /// `AgentPairingKeyExpiry` — `json:"agent_pairing_key_expiry",omitempty` (`config.go:2575`).
    pub agent_pairing_key_expiry: String,
    /// `UpdateSource` — `json:"update_source"` (`config.go:2583`).
    pub update_source: UpdateSource,
    /// `Regions` — `json:"regions",omitempty` (`config.go:2584`).
    pub regions: Option<Vec<Region>>,
    /// `NodeGroups` — `json:"node_groups",omitempty` (`config.go:2585`).
    pub node_groups: Option<Vec<NodeGroup>>,
    /// `Clusters` — `json:"clusters",omitempty` (`config.go:2586`).
    pub clusters: Option<Vec<Cluster>>,
    /// `Cells` — `json:"cells",omitempty` (`config.go:2587`).
    pub cells: Option<Vec<Cell>>,
    /// `IPGroups` — `json:"ip_groups",omitempty` (`config.go:2588`).
    pub ip_groups: Option<Vec<IPGroup>>,
    /// `IPSegments` — `json:"ip_segments",omitempty` (`config.go:2591`).
    pub ip_segments: Option<Vec<IPSegment>>,
    /// `IPPoolGroups` — `json:"ip_pool_groups",omitempty` (`config.go:2592`).
    pub ip_pool_groups: Option<Vec<IPPoolGroup>>,
    /// `VPCs` — `json:"vpcs",omitempty` (`config.go:2594`).
    pub vpcs: Option<Vec<VPC>>,
    /// `PlacementGroups` — `json:"placement_groups",omitempty` (`config.go:2596`).
    pub placement_groups: Option<Vec<PlacementGroup>>,
    /// `Flavors` — `json:"flavors",omitempty` (`config.go:2598`).
    pub flavors: Option<Vec<Flavor>>,
    /// `AlertRules` — `json:"alert_rules",omitempty` (`config.go:2600`).
    pub alert_rules: Option<Vec<AlertRule>>,
    /// `AlertEvents` — `json:"alert_events",omitempty` (`config.go:2601`).
    pub alert_events: Option<Vec<AlertEvent>>,
    /// `LoadBalancers` — `json:"load_balancers",omitempty` (`config.go:2604`).
    pub load_balancers: Option<Vec<LoadBalancer>>,
    /// `MigrationPolicy` — `json:"migration_policy"` (`config.go:2607`).
    pub migration_policy: MigrationPolicy,
    /// `MigrationRecords` — `json:"migration_records",omitempty` (`config.go:2608`).
    pub migration_records: Option<Vec<MigrationRecord>>,
    /// `ISOFiles` — `json:"iso_files",omitempty` (`config.go:2609`).
    pub iso_files: Option<Vec<ISOFile>>,
    /// `SecGroups` — `json:"sec_groups",omitempty` (`config.go:2610`).
    pub sec_groups: Option<Vec<SecGroup>>,
    /// `SecGroupRules` — `json:"sec_group_rules",omitempty` (`config.go:2611`).
    pub sec_group_rules: Option<Vec<SecGroupRule>>,
    /// `SecurityGroupEnforced` — `json:"security_group_enforced",omitempty` (`config.go:2617`).
    pub security_group_enforced: bool,
    /// `MetricRetentionDays` — `json:"metric_retention_days"` (`config.go:2618`).
    pub metric_retention_days: i64,
    /// `AuditRetentionDays` — `json:"audit_retention_days"` (`config.go:2619`).
    pub audit_retention_days: i64,
    /// `RecycleRetentionDays` — `json:"recycle_retention_days"` (`config.go:2626`).
    pub recycle_retention_days: i64,
    /// `RecycleRetentionHours` — `json:"recycle_retention_hours",omitempty` (`config.go:2629`).
    pub recycle_retention_hours: i64,
    /// `BackupSettings` — `json:"backup_settings"` (`config.go:2630`).
    pub backup_settings: BackupSettings,
    /// `InstanceBackupSettings` — `json:"instance_backup_settings"` (`config.go:2631`).
    pub instance_backup_settings: InstanceBackupSettings,
    /// `RemoteBackupSettings` — `json:"remote_backup_settings"` (`config.go:2633`).
    pub remote_backup_settings: RemoteBackupSettings,
    /// `Backups` — `json:"backups",omitempty` (`config.go:2634`).
    pub backups: Option<Vec<BackupRecord>>,
    /// `InstanceBackups` — `json:"instance_backups",omitempty` (`config.go:2635`).
    pub instance_backups: Option<Vec<InstanceBackup>>,
    /// `BackupPlans` — `json:"backup_plans",omitempty` (`config.go:2637`).
    pub backup_plans: Option<Vec<BackupPlan>>,
    /// `APIRateLimit` — `json:"api_rate_limit"` (`config.go:2638`).
    pub api_rate_limit: APIRateLimitConfig,
    /// `SMTPSettings` — `json:"smtp_settings"` (`config.go:2639`).
    pub smtp_settings: SMTPSettings,
    /// `DDNSSettings` — `json:"ddns_settings"` (`config.go:2641`).
    pub ddns_settings: DDNSSettings,
    /// `RDNSSettings` — `json:"rdns_settings"` (`config.go:2643`).
    pub rdns_settings: RDNSSettings,
    /// `Tenants` — `json:"tenants",omitempty` (`config.go:2644`).
    pub tenants: Option<Vec<Tenant>>,
    /// `ResourcePackages` — `json:"resource_packages",omitempty` (`config.go:2647`).
    pub resource_packages: Option<Vec<ResourcePackage>>,
    /// `MemoryOvercommitRatio` — `json:"memory_overcommit_ratio"` (`config.go:2648`).
    pub memory_overcommit_ratio: f64,
    /// `MemoryOvercommitEnabled` — `json:"memory_overcommit_enabled"` (`config.go:2649`).
    pub memory_overcommit_enabled: bool,
    /// `KSMTuning` — `json:"ksm_tuning"` (`config.go:2650`).
    pub ksm_tuning: KSMTuningConfig,
    /// `OVNExternal` — `json:"ovn_external",omitempty` (`config.go:2653`).
    pub ovn_external: OVNExternalConfig,
    /// `OVNExternalHost` — `json:"ovn_external_host",omitempty` (`config.go:2657`).
    pub ovn_external_host: Option<Box<OVNExternalHostSpec>>,
    /// `OVNDirtyVPCs` — `json:"ovn_dirty_vpcs",omitempty` (`config.go:2661`).
    pub ovn_dirty_vpcs: Option<Vec<String>>,
    /// `NATSubnetOversubscription` — `json:"nat_subnet_oversubscription"` (`config.go:2665`).
    pub nat_subnet_oversubscription: bool,
    /// `DiskOvercommitRatio` — `json:"disk_overcommit_ratio"` (`config.go:2668`).
    pub disk_overcommit_ratio: f64,
    /// `DefaultDiskReadMBps` — `json:"default_disk_read_mbps"` (`config.go:2672`).
    pub default_disk_read_mbps: i64,
    /// `DefaultDiskWriteMBps` — `json:"default_disk_write_mbps"` (`config.go:2673`).
    pub default_disk_write_mbps: i64,
    /// `DefaultCPUPercent` — `json:"default_cpu_percent"` (`config.go:2679`).
    pub default_cpu_percent: i64,
    /// `KVMDefaultCPUMode` — `json:"kvm_default_cpu_mode",omitempty` (`config.go:2685`).
    pub kvm_default_cpu_mode: String,
    /// `FeatureFlags` — `json:"feature_flags",omitempty` (`config.go:2690`).
    pub feature_flags: FeatureFlags,
    /// `Recipes` — `json:"recipes",omitempty` (`config.go:2693`).
    pub recipes: Option<Vec<Recipe>>,
    /// `Webhooks` — `json:"webhooks",omitempty` (`config.go:2696`).
    pub webhooks: Option<Vec<WebhookSubscription>>,
    /// `ScheduledActions` — `json:"scheduled_actions",omitempty` (`config.go:2701`).
    pub scheduled_actions: Option<Vec<ScheduledAction>>,
    /// `LoginFooterText` — `json:"login_footer_text",omitempty` (`config.go:2705`).
    pub login_footer_text: String,
    /// `LoginFooterHidden` — `json:"login_footer_hidden",omitempty` (`config.go:2707`).
    pub login_footer_hidden: bool,
    /// `BrandName` — `json:"brand_name",omitempty` (`config.go:2712`).
    pub brand_name: String,
    /// `BrandLogo` — `json:"brand_logo",omitempty` (`config.go:2713`).
    pub brand_logo: String,
    /// `BrandFavicon` — `json:"brand_favicon",omitempty` (`config.go:2714`).
    pub brand_favicon: String,
    /// `BrandLoginTitle` — `json:"brand_login_title",omitempty` (`config.go:2715`).
    pub brand_login_title: String,
    /// `BrandPoweredHidden` — `json:"brand_powered_hidden",omitempty` (`config.go:2716`).
    pub brand_powered_hidden: bool,
}

impl EyvescloudConfig {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "admin_user");
        goenc::string(out, self.admin_user.as_bytes());
        goenc::key(out, &mut first, "admin_pass_hash");
        goenc::string(out, self.admin_pass_hash.as_bytes());
        goenc::key(out, &mut first, "admin_token_version");
        goenc::int(out, self.admin_token_version);
        if !self.admin_totp_secret.is_empty() {
            goenc::key(out, &mut first, "admin_totp_secret");
            goenc::string(out, self.admin_totp_secret.as_bytes());
        }
        goenc::key(out, &mut first, "admin_totp_enabled");
        goenc::bool_(out, self.admin_totp_enabled);
        if self.admin_totp_last_counter != 0 {
            goenc::key(out, &mut first, "admin_totp_last_counter");
            goenc::uint(out, self.admin_totp_last_counter);
        }
        if let Some(v) = self.admin_backup_codes.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "admin_backup_codes");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if !self.admin_path.is_empty() {
            goenc::key(out, &mut first, "admin_path");
            goenc::string(out, self.admin_path.as_bytes());
        }
        if !self.panel_domain.is_empty() {
            goenc::key(out, &mut first, "panel_domain");
            goenc::string(out, self.panel_domain.as_bytes());
        }
        if !self.turnstile_site_key.is_empty() {
            goenc::key(out, &mut first, "turnstile_site_key");
            goenc::string(out, self.turnstile_site_key.as_bytes());
        }
        if !self.turnstile_secret_key.is_empty() {
            goenc::key(out, &mut first, "turnstile_secret_key");
            goenc::string(out, self.turnstile_secret_key.as_bytes());
        }
        if self.turnstile_admin_login {
            goenc::key(out, &mut first, "turnstile_admin_login");
            goenc::bool_(out, self.turnstile_admin_login);
        }
        if self.turnstile_user_login {
            goenc::key(out, &mut first, "turnstile_user_login");
            goenc::bool_(out, self.turnstile_user_login);
        }
        goenc::key(out, &mut first, "jwt_secret");
        goenc::string(out, self.jwt_secret.as_bytes());
        goenc::key(out, &mut first, "port");
        goenc::int(out, self.port);
        goenc::key(out, &mut first, "data_dir");
        goenc::string(out, self.data_dir.as_bytes());
        goenc::key(out, &mut first, "containers");
        match &self.containers {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), Container::write_json)?,
        }
        if self.autostart_default_migrated {
            goenc::key(out, &mut first, "autostart_default_migrated");
            goenc::bool_(out, self.autostart_default_migrated);
        }
        if self.tenant_ip_quota_migrated {
            goenc::key(out, &mut first, "tenant_ip_quota_migrated");
            goenc::bool_(out, self.tenant_ip_quota_migrated);
        }
        goenc::key(out, &mut first, "next_container_id");
        goenc::int(out, self.next_container_id);
        goenc::key(out, &mut first, "next_vnc_port");
        goenc::int(out, self.next_vnc_port);
        goenc::key(out, &mut first, "next_ssh_port");
        goenc::int(out, self.next_ssh_port);
        goenc::key(out, &mut first, "nat_port_start");
        goenc::int(out, self.nat_port_start);
        goenc::key(out, &mut first, "nat_port_end");
        goenc::int(out, self.nat_port_end);
        goenc::key(out, &mut first, "lxc_nat_subnet");
        goenc::string(out, self.lxc_nat_subnet.as_bytes());
        goenc::key(out, &mut first, "kvm_nat_subnet");
        goenc::string(out, self.kvm_nat_subnet.as_bytes());
        goenc::key(out, &mut first, "setup_complete");
        goenc::bool_(out, self.setup_complete);
        goenc::key(out, &mut first, "sub_users");
        match &self.sub_users {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), SubUser::write_json)?,
        }
        if let Some(v) = self.admins.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "admins");
            goenc::array(out, v.as_slice(), AdminAccount::write_json)?;
        }
        goenc::key(out, &mut first, "api_keys");
        match &self.api_keys {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), ApiKeyConfig::write_json)?,
        }
        goenc::key(out, &mut first, "audit_logs");
        match &self.audit_logs {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), AuditLog::write_json)?,
        }
        goenc::key(out, &mut first, "tasks");
        match &self.tasks {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), SavedTask::write_json)?,
        }
        goenc::key(out, &mut first, "login_logs");
        match &self.login_logs {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), SavedLoginLog::write_json)?,
        }
        goenc::key(out, &mut first, "enabled_images");
        match &self.enabled_images {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), goenc::item_string)?,
        }
        goenc::key(out, &mut first, "custom_kvm_images");
        match &self.custom_kvm_images {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), CustomKVMImage::write_json)?,
        }
        goenc::key(out, &mut first, "custom_lxc_images");
        match &self.custom_lxc_images {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), CustomLXCImage::write_json)?,
        }
        goenc::key(out, &mut first, "snapshots");
        match &self.snapshots {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), Snapshot::write_json)?,
        }
        goenc::key(out, &mut first, "public_ipv4_pool");
        match &self.public_ipv4_pool {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), PublicIPv4Assignment::write_json)?,
        }
        goenc::key(out, &mut first, "public_ipv6_prefixes");
        match &self.public_ipv6_prefixes {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), PublicIPv6Prefix::write_json)?,
        }
        goenc::key(out, &mut first, "webssh_allowed_origins");
        match &self.webssh_allowed_origins {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), goenc::item_string)?,
        }
        goenc::key(out, &mut first, "panel_access_policy");
        self.panel_access_policy.write_json(out)?;
        goenc::key(out, &mut first, "security_auto_shutdown");
        goenc::bool_(out, self.security_auto_shutdown);
        goenc::key(out, &mut first, "arp_protection_enabled");
        goenc::bool_(out, self.arp_protection_enabled);
        if let Some(v) = self.kms_keys.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "kms_keys");
            goenc::array(out, v.as_slice(), KMSKey::write_json)?;
        }
        if self.imds_disabled {
            goenc::key(out, &mut first, "imds_disabled");
            goenc::bool_(out, self.imds_disabled);
        }
        if self.imds_require_token {
            goenc::key(out, &mut first, "imds_require_token");
            goenc::bool_(out, self.imds_require_token);
        }
        if self.backup_encryption_enabled {
            goenc::key(out, &mut first, "backup_encryption_enabled");
            goenc::bool_(out, self.backup_encryption_enabled);
        }
        if !self.backup_encryption_key.is_empty() {
            goenc::key(out, &mut first, "backup_encryption_key");
            goenc::string(out, self.backup_encryption_key.as_bytes());
        }
        if self.backup_retention_days != 0 {
            goenc::key(out, &mut first, "backup_retention_days");
            goenc::int(out, self.backup_retention_days);
        }
        if !self.host_auto_start_mode.is_empty() {
            goenc::key(out, &mut first, "host_auto_start_mode");
            goenc::string(out, self.host_auto_start_mode.as_bytes());
        }
        goenc::key(out, &mut first, "ip_anti_spoof_enabled");
        goenc::bool_(out, self.ip_anti_spoof_enabled);
        goenc::key(out, &mut first, "abuse_detection_enabled");
        goenc::bool_(out, self.abuse_detection_enabled);
        goenc::key(out, &mut first, "abuse_auto_open_cases");
        goenc::bool_(out, self.abuse_auto_open_cases);
        goenc::key(out, &mut first, "abuse_auto_dispose");
        goenc::bool_(out, self.abuse_auto_dispose);
        goenc::key(out, &mut first, "notifications");
        self.notifications.write_json(out)?;
        goenc::key(out, &mut first, "task_concurrency");
        goenc::int(out, self.task_concurrency);
        goenc::key(out, &mut first, "task_queue_max_pending");
        goenc::int(out, self.task_queue_max_pending);
        goenc::key(out, &mut first, "language");
        goenc::string(out, self.language.as_bytes());
        goenc::key(out, &mut first, "ssl");
        self.ssl.write_json(out)?;
        goenc::key(out, &mut first, "ssl_certificates");
        match &self.ssl_certificates {
            None => goenc::null(out),
            Some(v) => goenc::object(out, v, SSLConfig::write_json)?,
        }
        goenc::key(out, &mut first, "storage_pools");
        match &self.storage_pools {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), StoragePool::write_json)?,
        }
        goenc::key(out, &mut first, "ssh_keys");
        match &self.ssh_keys {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), SSHKey::write_json)?,
        }
        goenc::key(out, &mut first, "policy_rules");
        match &self.policy_rules {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), PolicyRule::write_json)?,
        }
        goenc::key(out, &mut first, "policy_history");
        match &self.policy_history {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), PolicyTriggerRecord::write_json)?,
        }
        if let Some(v) = self.nodes.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "nodes");
            goenc::array(out, v.as_slice(), Node::write_json)?;
        }
        if !self.agent_pairing_key.is_empty() {
            goenc::key(out, &mut first, "agent_pairing_key");
            goenc::string(out, self.agent_pairing_key.as_bytes());
        }
        if !self.agent_pairing_key_expiry.is_empty() {
            goenc::key(out, &mut first, "agent_pairing_key_expiry");
            goenc::string(out, self.agent_pairing_key_expiry.as_bytes());
        }
        goenc::key(out, &mut first, "update_source");
        self.update_source.write_json(out)?;
        if let Some(v) = self.regions.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "regions");
            goenc::array(out, v.as_slice(), Region::write_json)?;
        }
        if let Some(v) = self.node_groups.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "node_groups");
            goenc::array(out, v.as_slice(), NodeGroup::write_json)?;
        }
        if let Some(v) = self.clusters.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "clusters");
            goenc::array(out, v.as_slice(), Cluster::write_json)?;
        }
        if let Some(v) = self.cells.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "cells");
            goenc::array(out, v.as_slice(), Cell::write_json)?;
        }
        if let Some(v) = self.ip_groups.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "ip_groups");
            goenc::array(out, v.as_slice(), IPGroup::write_json)?;
        }
        if let Some(v) = self.ip_segments.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "ip_segments");
            goenc::array(out, v.as_slice(), IPSegment::write_json)?;
        }
        if let Some(v) = self.ip_pool_groups.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "ip_pool_groups");
            goenc::array(out, v.as_slice(), IPPoolGroup::write_json)?;
        }
        if let Some(v) = self.vpcs.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "vpcs");
            goenc::array(out, v.as_slice(), VPC::write_json)?;
        }
        if let Some(v) = self.placement_groups.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "placement_groups");
            goenc::array(out, v.as_slice(), PlacementGroup::write_json)?;
        }
        if let Some(v) = self.flavors.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "flavors");
            goenc::array(out, v.as_slice(), Flavor::write_json)?;
        }
        if let Some(v) = self.alert_rules.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "alert_rules");
            goenc::array(out, v.as_slice(), AlertRule::write_json)?;
        }
        if let Some(v) = self.alert_events.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "alert_events");
            goenc::array(out, v.as_slice(), AlertEvent::write_json)?;
        }
        if let Some(v) = self.load_balancers.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "load_balancers");
            goenc::array(out, v.as_slice(), LoadBalancer::write_json)?;
        }
        goenc::key(out, &mut first, "migration_policy");
        self.migration_policy.write_json(out)?;
        if let Some(v) = self.migration_records.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "migration_records");
            goenc::array(out, v.as_slice(), MigrationRecord::write_json)?;
        }
        if let Some(v) = self.iso_files.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "iso_files");
            goenc::array(out, v.as_slice(), ISOFile::write_json)?;
        }
        if let Some(v) = self.sec_groups.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "sec_groups");
            goenc::array(out, v.as_slice(), SecGroup::write_json)?;
        }
        if let Some(v) = self.sec_group_rules.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "sec_group_rules");
            goenc::array(out, v.as_slice(), SecGroupRule::write_json)?;
        }
        if self.security_group_enforced {
            goenc::key(out, &mut first, "security_group_enforced");
            goenc::bool_(out, self.security_group_enforced);
        }
        goenc::key(out, &mut first, "metric_retention_days");
        goenc::int(out, self.metric_retention_days);
        goenc::key(out, &mut first, "audit_retention_days");
        goenc::int(out, self.audit_retention_days);
        goenc::key(out, &mut first, "recycle_retention_days");
        goenc::int(out, self.recycle_retention_days);
        if self.recycle_retention_hours != 0 {
            goenc::key(out, &mut first, "recycle_retention_hours");
            goenc::int(out, self.recycle_retention_hours);
        }
        goenc::key(out, &mut first, "backup_settings");
        self.backup_settings.write_json(out)?;
        goenc::key(out, &mut first, "instance_backup_settings");
        self.instance_backup_settings.write_json(out)?;
        goenc::key(out, &mut first, "remote_backup_settings");
        self.remote_backup_settings.write_json(out)?;
        if let Some(v) = self.backups.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "backups");
            goenc::array(out, v.as_slice(), BackupRecord::write_json)?;
        }
        if let Some(v) = self.instance_backups.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "instance_backups");
            goenc::array(out, v.as_slice(), InstanceBackup::write_json)?;
        }
        if let Some(v) = self.backup_plans.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "backup_plans");
            goenc::array(out, v.as_slice(), BackupPlan::write_json)?;
        }
        goenc::key(out, &mut first, "api_rate_limit");
        self.api_rate_limit.write_json(out)?;
        goenc::key(out, &mut first, "smtp_settings");
        self.smtp_settings.write_json(out)?;
        goenc::key(out, &mut first, "ddns_settings");
        self.ddns_settings.write_json(out)?;
        goenc::key(out, &mut first, "rdns_settings");
        self.rdns_settings.write_json(out)?;
        if let Some(v) = self.tenants.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "tenants");
            goenc::array(out, v.as_slice(), Tenant::write_json)?;
        }
        if let Some(v) = self.resource_packages.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "resource_packages");
            goenc::array(out, v.as_slice(), ResourcePackage::write_json)?;
        }
        goenc::key(out, &mut first, "memory_overcommit_ratio");
        goenc::float(out, self.memory_overcommit_ratio)?;
        goenc::key(out, &mut first, "memory_overcommit_enabled");
        goenc::bool_(out, self.memory_overcommit_enabled);
        goenc::key(out, &mut first, "ksm_tuning");
        self.ksm_tuning.write_json(out)?;
        // `json:"ovn_external,omitempty"` is a no-op here — `isEmptyValue` has no struct arm,
        // so the key is written and every non-omitempty key inside it is written too.
        goenc::key(out, &mut first, "ovn_external");
        self.ovn_external.write_json(out)?;
        if let Some(v) = self.ovn_external_host.as_ref() {
            goenc::key(out, &mut first, "ovn_external_host");
            v.write_json(out)?;
        }
        if let Some(v) = self.ovn_dirty_vpcs.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "ovn_dirty_vpcs");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        goenc::key(out, &mut first, "nat_subnet_oversubscription");
        goenc::bool_(out, self.nat_subnet_oversubscription);
        goenc::key(out, &mut first, "disk_overcommit_ratio");
        goenc::float(out, self.disk_overcommit_ratio)?;
        goenc::key(out, &mut first, "default_disk_read_mbps");
        goenc::int(out, self.default_disk_read_mbps);
        goenc::key(out, &mut first, "default_disk_write_mbps");
        goenc::int(out, self.default_disk_write_mbps);
        goenc::key(out, &mut first, "default_cpu_percent");
        goenc::int(out, self.default_cpu_percent);
        if !self.kvm_default_cpu_mode.is_empty() {
            goenc::key(out, &mut first, "kvm_default_cpu_mode");
            goenc::string(out, self.kvm_default_cpu_mode.as_bytes());
        }
        if let Some(v) = self.feature_flags.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "feature_flags");
            goenc::object(out, v, goenc::item_bool)?;
        }
        if let Some(v) = self.recipes.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "recipes");
            goenc::array(out, v.as_slice(), Recipe::write_json)?;
        }
        if let Some(v) = self.webhooks.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "webhooks");
            goenc::array(out, v.as_slice(), WebhookSubscription::write_json)?;
        }
        if let Some(v) = self.scheduled_actions.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "scheduled_actions");
            goenc::array(out, v.as_slice(), ScheduledAction::write_json)?;
        }
        if !self.login_footer_text.is_empty() {
            goenc::key(out, &mut first, "login_footer_text");
            goenc::string(out, self.login_footer_text.as_bytes());
        }
        if self.login_footer_hidden {
            goenc::key(out, &mut first, "login_footer_hidden");
            goenc::bool_(out, self.login_footer_hidden);
        }
        if !self.brand_name.is_empty() {
            goenc::key(out, &mut first, "brand_name");
            goenc::string(out, self.brand_name.as_bytes());
        }
        if !self.brand_logo.is_empty() {
            goenc::key(out, &mut first, "brand_logo");
            goenc::string(out, self.brand_logo.as_bytes());
        }
        if !self.brand_favicon.is_empty() {
            goenc::key(out, &mut first, "brand_favicon");
            goenc::string(out, self.brand_favicon.as_bytes());
        }
        if !self.brand_login_title.is_empty() {
            goenc::key(out, &mut first, "brand_login_title");
            goenc::string(out, self.brand_login_title.as_bytes());
        }
        if self.brand_powered_hidden {
            goenc::key(out, &mut first, "brand_powered_hidden");
            goenc::bool_(out, self.brand_powered_hidden);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `UpdateSource` as upstream declares it at `config.go:2387`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateSource {
    /// `Platform` — `json:"platform"` (`config.go:2388`).
    pub platform: String,
    /// `Owner` — `json:"owner"` (`config.go:2389`).
    pub owner: String,
    /// `Repo` — `json:"repo"` (`config.go:2390`).
    pub repo: String,
    /// `Branch` — `json:"branch",omitempty` (`config.go:2391`).
    pub branch: String,
    /// `Token` — `json:"token",omitempty` (`config.go:2392`).
    pub token: String,
    /// `AssetPrefix` — `json:"asset_prefix",omitempty` (`config.go:2393`).
    pub asset_prefix: String,
}

impl UpdateSource {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "platform");
        goenc::string(out, self.platform.as_bytes());
        goenc::key(out, &mut first, "owner");
        goenc::string(out, self.owner.as_bytes());
        goenc::key(out, &mut first, "repo");
        goenc::string(out, self.repo.as_bytes());
        if !self.branch.is_empty() {
            goenc::key(out, &mut first, "branch");
            goenc::string(out, self.branch.as_bytes());
        }
        if !self.token.is_empty() {
            goenc::key(out, &mut first, "token");
            goenc::string(out, self.token.as_bytes());
        }
        if !self.asset_prefix.is_empty() {
            goenc::key(out, &mut first, "asset_prefix");
            goenc::string(out, self.asset_prefix.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `APIRateLimitConfig` as upstream declares it at `config.go:1957`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct APIRateLimitConfig {
    /// `Enabled` — `json:"enabled"` (`config.go:1958`).
    pub enabled: bool,
    /// `PerMinute` — `json:"per_minute"` (`config.go:1959`).
    pub per_minute: i64,
}

impl APIRateLimitConfig {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "per_minute");
        goenc::int(out, self.per_minute);
        out.push(b'}');
        Ok(())
    }
}

/// `ScheduledAction` as upstream declares it at `config.go:2720`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScheduledAction {
    /// `ID` — `json:"id"` (`config.go:2721`).
    pub id: String,
    /// `ContainerID` — `json:"container_id"` (`config.go:2722`).
    pub container_id: i64,
    /// `ContainerName` — `json:"container_name",omitempty` (`config.go:2723`).
    pub container_name: String,
    /// `Type` — `json:"type"` (`config.go:2725`).
    pub type_: String,
    /// `Repeat` — `json:"repeat",omitempty` (`config.go:2726`).
    pub repeat: String,
    /// `ExecuteAt` — `json:"execute_at"` (`config.go:2729`).
    pub execute_at: String,
    /// `LastRunAt` — `json:"last_run_at",omitempty` (`config.go:2731`).
    pub last_run_at: String,
    /// `Enabled` — `json:"enabled"` (`config.go:2732`).
    pub enabled: bool,
    /// `CreatedAt` — `json:"created_at",omitempty` (`config.go:2733`).
    pub created_at: String,
    /// `CreatedBy` — `json:"created_by",omitempty` (`config.go:2734`).
    pub created_by: String,
}

impl ScheduledAction {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "container_id");
        goenc::int(out, self.container_id);
        if !self.container_name.is_empty() {
            goenc::key(out, &mut first, "container_name");
            goenc::string(out, self.container_name.as_bytes());
        }
        goenc::key(out, &mut first, "type");
        goenc::string(out, self.type_.as_bytes());
        if !self.repeat.is_empty() {
            goenc::key(out, &mut first, "repeat");
            goenc::string(out, self.repeat.as_bytes());
        }
        goenc::key(out, &mut first, "execute_at");
        goenc::string(out, self.execute_at.as_bytes());
        if !self.last_run_at.is_empty() {
            goenc::key(out, &mut first, "last_run_at");
            goenc::string(out, self.last_run_at.as_bytes());
        }
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        if !self.created_by.is_empty() {
            goenc::key(out, &mut first, "created_by");
            goenc::string(out, self.created_by.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `WebhookSubscription` as upstream declares it at `config.go:2743`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WebhookSubscription {
    /// `ID` — `json:"id"` (`config.go:2744`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2745`).
    pub name: String,
    /// `URL` — `json:"url"` (`config.go:2746`).
    pub url: String,
    /// `Secret` — `json:"secret",omitempty` (`config.go:2747`).
    pub secret: String,
    /// `EventTypes` — `json:"event_types",omitempty` (`config.go:2748`).
    pub event_types: Option<Vec<String>>,
    /// `Enabled` — `json:"enabled"` (`config.go:2749`).
    pub enabled: bool,
    /// `ConsecutiveFailures` — `json:"consecutive_failures",omitempty` (`config.go:2750`).
    pub consecutive_failures: i64,
    /// `LastDeliveryAt` — `json:"last_delivery_at",omitempty` (`config.go:2751`).
    pub last_delivery_at: String,
    /// `LastDeliveryStatus` — `json:"last_delivery_status",omitempty` (`config.go:2752`).
    pub last_delivery_status: String,
    /// `AutoDisabledReason` — `json:"auto_disabled_reason",omitempty` (`config.go:2753`).
    pub auto_disabled_reason: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:2754`).
    pub created_at: String,
    /// `OwnerSubject` — `json:"owner_subject",omitempty` (`config.go:2758`).
    pub owner_subject: String,
    /// `OwnerType` — `json:"owner_type",omitempty` (`config.go:2760`).
    pub owner_type: String,
}

impl WebhookSubscription {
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
        goenc::key(out, &mut first, "url");
        goenc::string(out, self.url.as_bytes());
        if !self.secret.is_empty() {
            goenc::key(out, &mut first, "secret");
            goenc::string(out, self.secret.as_bytes());
        }
        if let Some(v) = self.event_types.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "event_types");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        if self.consecutive_failures != 0 {
            goenc::key(out, &mut first, "consecutive_failures");
            goenc::int(out, self.consecutive_failures);
        }
        if !self.last_delivery_at.is_empty() {
            goenc::key(out, &mut first, "last_delivery_at");
            goenc::string(out, self.last_delivery_at.as_bytes());
        }
        if !self.last_delivery_status.is_empty() {
            goenc::key(out, &mut first, "last_delivery_status");
            goenc::string(out, self.last_delivery_status.as_bytes());
        }
        if !self.auto_disabled_reason.is_empty() {
            goenc::key(out, &mut first, "auto_disabled_reason");
            goenc::string(out, self.auto_disabled_reason.as_bytes());
        }
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        if !self.owner_subject.is_empty() {
            goenc::key(out, &mut first, "owner_subject");
            goenc::string(out, self.owner_subject.as_bytes());
        }
        if !self.owner_type.is_empty() {
            goenc::key(out, &mut first, "owner_type");
            goenc::string(out, self.owner_type.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `KSMTuningConfig` as upstream declares it at `config.go:2851`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KSMTuningConfig {
    /// `Enabled` — `json:"enabled"` (`config.go:2852`).
    pub enabled: bool,
    /// `PagesToScan` — `json:"pages_to_scan"` (`config.go:2853`).
    pub pages_to_scan: i64,
    /// `SleepMillisecs` — `json:"sleep_millisecs"` (`config.go:2854`).
    pub sleep_millisecs: i64,
    /// `UseTuneKSM` — `json:"use_tune_ksm"` (`config.go:2855`).
    pub use_tune_ksm: bool,
}

impl KSMTuningConfig {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "pages_to_scan");
        goenc::int(out, self.pages_to_scan);
        goenc::key(out, &mut first, "sleep_millisecs");
        goenc::int(out, self.sleep_millisecs);
        goenc::key(out, &mut first, "use_tune_ksm");
        goenc::bool_(out, self.use_tune_ksm);
        out.push(b'}');
        Ok(())
    }
}
