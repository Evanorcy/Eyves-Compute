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

//! `(struct, op) -> JSON bytes`, which is what `cfg_model.csv`'s two input columns mean.
//!
//! Five shapes per struct, because each one isolates a different `encoding/json` rule:
//!
//! | op | built by | what it forces the writer to get right |
//! |---|---|---|
//! | `zero` | `T::default()` | a nil slice, map or pointer writes `null`; `omitempty` fields
//! |        |              | vanish; a struct with `omitempty` is still written, with all of
//! |        |              | its own non-omitempty keys |
//! | `empty` | every container non-nil but empty | `[]` and `{}` instead of `null` — and still
//! |        |              | dropped by `omitempty`, since `isEmptyValue` looks at `Len()` |
//! | `full` | every field a distinct baked literal | the key/value pairing across 943 fields,
//! |        |              | exact integers, the HTML escaper, map keys sorted by raw bytes |
//! | `omit` | only `omitempty` fields, baked | which fields carry the option and which do not |
//! | `lit` | as `full`, but one element per container | a *seed* small enough that
//! |       |              | cfg_model_read.csv can hold one document per (struct, seed, doc) |
//!
//! `full`, `omit` and `lit` recurse, so one row exercises a whole subtree rather than one level of
//! it: `zero`/`full` on `EyvescloudConfig` alone reaches every struct in the closure.

use eyves_core::cfg_model::*;
use eyves_core::gojson;

mod document;
mod document_seed;
mod document_fp;
mod container;
mod container_seed;
mod container_fp;
mod network;
mod network_seed;
mod network_fp;
mod compute;
mod compute_seed;
mod compute_fp;
mod backup;
mod backup_seed;
mod backup_fp;
mod auth;
mod auth_seed;
mod auth_fp;
mod audit;
mod audit_seed;
mod audit_fp;
mod observe;
mod observe_seed;
mod observe_fp;
mod seed;

pub use self::document::*;
pub use self::container::*;
pub use self::network::*;
pub use self::compute::*;
pub use self::backup::*;
pub use self::auth::*;
pub use self::audit::*;
pub use self::observe::*;
pub use self::seed::read;

/// Every struct in the closure, in the order the generator walked it — `cfg_model.csv`'s
/// `struct` column has to name exactly these.
pub const STRUCTS: &[&str] = &[
    "EyvescloudConfig",
    "UpdateSource",
    "APIRateLimitConfig",
    "ScheduledAction",
    "WebhookSubscription",
    "KSMTuningConfig",
    "Container",
    "PortMapping",
    "FirewallRule",
    "PublicIPv4Assignment",
    "IPv6Assignment",
    "PublicIPv6Prefix",
    "DiskOptions",
    "Snapshot",
    "SnapshotVolumeRef",
    "ContainerVPCNIC",
    "VPC",
    "VPCHostStatus",
    "VPCHostOverlay",
    "VPCSubnet",
    "IPGroup",
    "IPSegment",
    "IPPoolGroup",
    "SSLConfig",
    "OVNExternalConfig",
    "OVNExternalHostSpec",
    "OVNExternalHostRoute",
    "SecGroup",
    "SecGroupRule",
    "Node",
    "NodeGroup",
    "Cluster",
    "Cell",
    "Region",
    "PlacementGroup",
    "Flavor",
    "ISOFile",
    "CustomKVMImage",
    "CustomLXCImage",
    "StoragePool",
    "BackupSettings",
    "InstanceBackupSettings",
    "RemoteBackupSettings",
    "BackupRecord",
    "InstanceBackup",
    "BackupPlan",
    "BackupPlanRun",
    "KMSKey",
    "KMSKeyVersion",
    "AdminAccount",
    "SubUser",
    "ApiKeyConfig",
    "SSHKey",
    "PanelAccessPolicy",
    "Tenant",
    "ResourcePackage",
    "AuditLog",
    "SavedTask",
    "SavedLoginLog",
    "PolicyCondition",
    "PolicyRule",
    "PolicyTriggerRecord",
    "Recipe",
    "AlertCondition",
    "AlertConditionReading",
    "AlertRule",
    "AlertEvent",
    "LoadBalancer",
    "LBBackend",
    "LBHealthCheck",
    "NotificationConfig",
    "SMTPSettings",
    "DDNSSettings",
    "RDNSSettings",
    "MigrationPolicy",
    "MigrationRecord",
];

/// The JSON `write_json` produced for one fixture. `None` means this tree has no builder for
/// that `(struct, op)` pair, which is a generator bug rather than a Go divergence — the
/// replay test says so in those words instead of reporting an empty document.
pub fn build(name: &str, op: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let written: Result<(), gojson::Error> = match name {
        "EyvescloudConfig" => match op {
            "zero" => EyvescloudConfig::default().write_json(&mut out),
            "empty" => empty_eyvescloud_config().write_json(&mut out),
            "full" => full_eyvescloud_config().write_json(&mut out),
            "omit" => omit_eyvescloud_config().write_json(&mut out),
            "lit" => lit_eyvescloud_config().write_json(&mut out),
            _ => return None,
        },
        "UpdateSource" => match op {
            "zero" => UpdateSource::default().write_json(&mut out),
            "empty" => empty_update_source().write_json(&mut out),
            "full" => full_update_source().write_json(&mut out),
            "omit" => omit_update_source().write_json(&mut out),
            "lit" => lit_update_source().write_json(&mut out),
            _ => return None,
        },
        "APIRateLimitConfig" => match op {
            "zero" => APIRateLimitConfig::default().write_json(&mut out),
            "empty" => empty_api_rate_limit_config().write_json(&mut out),
            "full" => full_api_rate_limit_config().write_json(&mut out),
            "omit" => omit_api_rate_limit_config().write_json(&mut out),
            "lit" => lit_api_rate_limit_config().write_json(&mut out),
            _ => return None,
        },
        "ScheduledAction" => match op {
            "zero" => ScheduledAction::default().write_json(&mut out),
            "empty" => empty_scheduled_action().write_json(&mut out),
            "full" => full_scheduled_action().write_json(&mut out),
            "omit" => omit_scheduled_action().write_json(&mut out),
            "lit" => lit_scheduled_action().write_json(&mut out),
            _ => return None,
        },
        "WebhookSubscription" => match op {
            "zero" => WebhookSubscription::default().write_json(&mut out),
            "empty" => empty_webhook_subscription().write_json(&mut out),
            "full" => full_webhook_subscription().write_json(&mut out),
            "omit" => omit_webhook_subscription().write_json(&mut out),
            "lit" => lit_webhook_subscription().write_json(&mut out),
            _ => return None,
        },
        "KSMTuningConfig" => match op {
            "zero" => KSMTuningConfig::default().write_json(&mut out),
            "empty" => empty_ksm_tuning_config().write_json(&mut out),
            "full" => full_ksm_tuning_config().write_json(&mut out),
            "omit" => omit_ksm_tuning_config().write_json(&mut out),
            "lit" => lit_ksm_tuning_config().write_json(&mut out),
            _ => return None,
        },
        "Container" => match op {
            "zero" => Container::default().write_json(&mut out),
            "empty" => empty_container().write_json(&mut out),
            "full" => full_container().write_json(&mut out),
            "omit" => omit_container().write_json(&mut out),
            "lit" => lit_container().write_json(&mut out),
            _ => return None,
        },
        "PortMapping" => match op {
            "zero" => PortMapping::default().write_json(&mut out),
            "empty" => empty_port_mapping().write_json(&mut out),
            "full" => full_port_mapping().write_json(&mut out),
            "omit" => omit_port_mapping().write_json(&mut out),
            "lit" => lit_port_mapping().write_json(&mut out),
            _ => return None,
        },
        "FirewallRule" => match op {
            "zero" => FirewallRule::default().write_json(&mut out),
            "empty" => empty_firewall_rule().write_json(&mut out),
            "full" => full_firewall_rule().write_json(&mut out),
            "omit" => omit_firewall_rule().write_json(&mut out),
            "lit" => lit_firewall_rule().write_json(&mut out),
            _ => return None,
        },
        "PublicIPv4Assignment" => match op {
            "zero" => PublicIPv4Assignment::default().write_json(&mut out),
            "empty" => empty_public_i_pv4_assignment().write_json(&mut out),
            "full" => full_public_i_pv4_assignment().write_json(&mut out),
            "omit" => omit_public_i_pv4_assignment().write_json(&mut out),
            "lit" => lit_public_i_pv4_assignment().write_json(&mut out),
            _ => return None,
        },
        "IPv6Assignment" => match op {
            "zero" => IPv6Assignment::default().write_json(&mut out),
            "empty" => empty_i_pv6_assignment().write_json(&mut out),
            "full" => full_i_pv6_assignment().write_json(&mut out),
            "omit" => omit_i_pv6_assignment().write_json(&mut out),
            "lit" => lit_i_pv6_assignment().write_json(&mut out),
            _ => return None,
        },
        "PublicIPv6Prefix" => match op {
            "zero" => PublicIPv6Prefix::default().write_json(&mut out),
            "empty" => empty_public_i_pv6_prefix().write_json(&mut out),
            "full" => full_public_i_pv6_prefix().write_json(&mut out),
            "omit" => omit_public_i_pv6_prefix().write_json(&mut out),
            "lit" => lit_public_i_pv6_prefix().write_json(&mut out),
            _ => return None,
        },
        "DiskOptions" => match op {
            "zero" => DiskOptions::default().write_json(&mut out),
            "empty" => empty_disk_options().write_json(&mut out),
            "full" => full_disk_options().write_json(&mut out),
            "omit" => omit_disk_options().write_json(&mut out),
            "lit" => lit_disk_options().write_json(&mut out),
            _ => return None,
        },
        "Snapshot" => match op {
            "zero" => Snapshot::default().write_json(&mut out),
            "empty" => empty_snapshot().write_json(&mut out),
            "full" => full_snapshot().write_json(&mut out),
            "omit" => omit_snapshot().write_json(&mut out),
            "lit" => lit_snapshot().write_json(&mut out),
            _ => return None,
        },
        "SnapshotVolumeRef" => match op {
            "zero" => SnapshotVolumeRef::default().write_json(&mut out),
            "empty" => empty_snapshot_volume_ref().write_json(&mut out),
            "full" => full_snapshot_volume_ref().write_json(&mut out),
            "omit" => omit_snapshot_volume_ref().write_json(&mut out),
            "lit" => lit_snapshot_volume_ref().write_json(&mut out),
            _ => return None,
        },
        "ContainerVPCNIC" => match op {
            "zero" => ContainerVPCNIC::default().write_json(&mut out),
            "empty" => empty_container_vpcnic().write_json(&mut out),
            "full" => full_container_vpcnic().write_json(&mut out),
            "omit" => omit_container_vpcnic().write_json(&mut out),
            "lit" => lit_container_vpcnic().write_json(&mut out),
            _ => return None,
        },
        "VPC" => match op {
            "zero" => VPC::default().write_json(&mut out),
            "empty" => empty_vpc().write_json(&mut out),
            "full" => full_vpc().write_json(&mut out),
            "omit" => omit_vpc().write_json(&mut out),
            "lit" => lit_vpc().write_json(&mut out),
            _ => return None,
        },
        "VPCHostStatus" => match op {
            "zero" => VPCHostStatus::default().write_json(&mut out),
            "empty" => empty_vpc_host_status().write_json(&mut out),
            "full" => full_vpc_host_status().write_json(&mut out),
            "omit" => omit_vpc_host_status().write_json(&mut out),
            "lit" => lit_vpc_host_status().write_json(&mut out),
            _ => return None,
        },
        "VPCHostOverlay" => match op {
            "zero" => VPCHostOverlay::default().write_json(&mut out),
            "empty" => empty_vpc_host_overlay().write_json(&mut out),
            "full" => full_vpc_host_overlay().write_json(&mut out),
            "omit" => omit_vpc_host_overlay().write_json(&mut out),
            "lit" => lit_vpc_host_overlay().write_json(&mut out),
            _ => return None,
        },
        "VPCSubnet" => match op {
            "zero" => VPCSubnet::default().write_json(&mut out),
            "empty" => empty_vpc_subnet().write_json(&mut out),
            "full" => full_vpc_subnet().write_json(&mut out),
            "omit" => omit_vpc_subnet().write_json(&mut out),
            "lit" => lit_vpc_subnet().write_json(&mut out),
            _ => return None,
        },
        "IPGroup" => match op {
            "zero" => IPGroup::default().write_json(&mut out),
            "empty" => empty_ip_group().write_json(&mut out),
            "full" => full_ip_group().write_json(&mut out),
            "omit" => omit_ip_group().write_json(&mut out),
            "lit" => lit_ip_group().write_json(&mut out),
            _ => return None,
        },
        "IPSegment" => match op {
            "zero" => IPSegment::default().write_json(&mut out),
            "empty" => empty_ip_segment().write_json(&mut out),
            "full" => full_ip_segment().write_json(&mut out),
            "omit" => omit_ip_segment().write_json(&mut out),
            "lit" => lit_ip_segment().write_json(&mut out),
            _ => return None,
        },
        "IPPoolGroup" => match op {
            "zero" => IPPoolGroup::default().write_json(&mut out),
            "empty" => empty_ip_pool_group().write_json(&mut out),
            "full" => full_ip_pool_group().write_json(&mut out),
            "omit" => omit_ip_pool_group().write_json(&mut out),
            "lit" => lit_ip_pool_group().write_json(&mut out),
            _ => return None,
        },
        "SSLConfig" => match op {
            "zero" => SSLConfig::default().write_json(&mut out),
            "empty" => empty_ssl_config().write_json(&mut out),
            "full" => full_ssl_config().write_json(&mut out),
            "omit" => omit_ssl_config().write_json(&mut out),
            "lit" => lit_ssl_config().write_json(&mut out),
            _ => return None,
        },
        "OVNExternalConfig" => match op {
            "zero" => OVNExternalConfig::default().write_json(&mut out),
            "empty" => empty_ovn_external_config().write_json(&mut out),
            "full" => full_ovn_external_config().write_json(&mut out),
            "omit" => omit_ovn_external_config().write_json(&mut out),
            "lit" => lit_ovn_external_config().write_json(&mut out),
            _ => return None,
        },
        "OVNExternalHostSpec" => match op {
            "zero" => OVNExternalHostSpec::default().write_json(&mut out),
            "empty" => empty_ovn_external_host_spec().write_json(&mut out),
            "full" => full_ovn_external_host_spec().write_json(&mut out),
            "omit" => omit_ovn_external_host_spec().write_json(&mut out),
            "lit" => lit_ovn_external_host_spec().write_json(&mut out),
            _ => return None,
        },
        "OVNExternalHostRoute" => match op {
            "zero" => OVNExternalHostRoute::default().write_json(&mut out),
            "empty" => empty_ovn_external_host_route().write_json(&mut out),
            "full" => full_ovn_external_host_route().write_json(&mut out),
            "omit" => omit_ovn_external_host_route().write_json(&mut out),
            "lit" => lit_ovn_external_host_route().write_json(&mut out),
            _ => return None,
        },
        "SecGroup" => match op {
            "zero" => SecGroup::default().write_json(&mut out),
            "empty" => empty_sec_group().write_json(&mut out),
            "full" => full_sec_group().write_json(&mut out),
            "omit" => omit_sec_group().write_json(&mut out),
            "lit" => lit_sec_group().write_json(&mut out),
            _ => return None,
        },
        "SecGroupRule" => match op {
            "zero" => SecGroupRule::default().write_json(&mut out),
            "empty" => empty_sec_group_rule().write_json(&mut out),
            "full" => full_sec_group_rule().write_json(&mut out),
            "omit" => omit_sec_group_rule().write_json(&mut out),
            "lit" => lit_sec_group_rule().write_json(&mut out),
            _ => return None,
        },
        "Node" => match op {
            "zero" => Node::default().write_json(&mut out),
            "empty" => empty_node().write_json(&mut out),
            "full" => full_node().write_json(&mut out),
            "omit" => omit_node().write_json(&mut out),
            "lit" => lit_node().write_json(&mut out),
            _ => return None,
        },
        "NodeGroup" => match op {
            "zero" => NodeGroup::default().write_json(&mut out),
            "empty" => empty_node_group().write_json(&mut out),
            "full" => full_node_group().write_json(&mut out),
            "omit" => omit_node_group().write_json(&mut out),
            "lit" => lit_node_group().write_json(&mut out),
            _ => return None,
        },
        "Cluster" => match op {
            "zero" => Cluster::default().write_json(&mut out),
            "empty" => empty_cluster().write_json(&mut out),
            "full" => full_cluster().write_json(&mut out),
            "omit" => omit_cluster().write_json(&mut out),
            "lit" => lit_cluster().write_json(&mut out),
            _ => return None,
        },
        "Cell" => match op {
            "zero" => Cell::default().write_json(&mut out),
            "empty" => empty_cell().write_json(&mut out),
            "full" => full_cell().write_json(&mut out),
            "omit" => omit_cell().write_json(&mut out),
            "lit" => lit_cell().write_json(&mut out),
            _ => return None,
        },
        "Region" => match op {
            "zero" => Region::default().write_json(&mut out),
            "empty" => empty_region().write_json(&mut out),
            "full" => full_region().write_json(&mut out),
            "omit" => omit_region().write_json(&mut out),
            "lit" => lit_region().write_json(&mut out),
            _ => return None,
        },
        "PlacementGroup" => match op {
            "zero" => PlacementGroup::default().write_json(&mut out),
            "empty" => empty_placement_group().write_json(&mut out),
            "full" => full_placement_group().write_json(&mut out),
            "omit" => omit_placement_group().write_json(&mut out),
            "lit" => lit_placement_group().write_json(&mut out),
            _ => return None,
        },
        "Flavor" => match op {
            "zero" => Flavor::default().write_json(&mut out),
            "empty" => empty_flavor().write_json(&mut out),
            "full" => full_flavor().write_json(&mut out),
            "omit" => omit_flavor().write_json(&mut out),
            "lit" => lit_flavor().write_json(&mut out),
            _ => return None,
        },
        "ISOFile" => match op {
            "zero" => ISOFile::default().write_json(&mut out),
            "empty" => empty_iso_file().write_json(&mut out),
            "full" => full_iso_file().write_json(&mut out),
            "omit" => omit_iso_file().write_json(&mut out),
            "lit" => lit_iso_file().write_json(&mut out),
            _ => return None,
        },
        "CustomKVMImage" => match op {
            "zero" => CustomKVMImage::default().write_json(&mut out),
            "empty" => empty_custom_kvm_image().write_json(&mut out),
            "full" => full_custom_kvm_image().write_json(&mut out),
            "omit" => omit_custom_kvm_image().write_json(&mut out),
            "lit" => lit_custom_kvm_image().write_json(&mut out),
            _ => return None,
        },
        "CustomLXCImage" => match op {
            "zero" => CustomLXCImage::default().write_json(&mut out),
            "empty" => empty_custom_lxc_image().write_json(&mut out),
            "full" => full_custom_lxc_image().write_json(&mut out),
            "omit" => omit_custom_lxc_image().write_json(&mut out),
            "lit" => lit_custom_lxc_image().write_json(&mut out),
            _ => return None,
        },
        "StoragePool" => match op {
            "zero" => StoragePool::default().write_json(&mut out),
            "empty" => empty_storage_pool().write_json(&mut out),
            "full" => full_storage_pool().write_json(&mut out),
            "omit" => omit_storage_pool().write_json(&mut out),
            "lit" => lit_storage_pool().write_json(&mut out),
            _ => return None,
        },
        "BackupSettings" => match op {
            "zero" => BackupSettings::default().write_json(&mut out),
            "empty" => empty_backup_settings().write_json(&mut out),
            "full" => full_backup_settings().write_json(&mut out),
            "omit" => omit_backup_settings().write_json(&mut out),
            "lit" => lit_backup_settings().write_json(&mut out),
            _ => return None,
        },
        "InstanceBackupSettings" => match op {
            "zero" => InstanceBackupSettings::default().write_json(&mut out),
            "empty" => empty_instance_backup_settings().write_json(&mut out),
            "full" => full_instance_backup_settings().write_json(&mut out),
            "omit" => omit_instance_backup_settings().write_json(&mut out),
            "lit" => lit_instance_backup_settings().write_json(&mut out),
            _ => return None,
        },
        "RemoteBackupSettings" => match op {
            "zero" => RemoteBackupSettings::default().write_json(&mut out),
            "empty" => empty_remote_backup_settings().write_json(&mut out),
            "full" => full_remote_backup_settings().write_json(&mut out),
            "omit" => omit_remote_backup_settings().write_json(&mut out),
            "lit" => lit_remote_backup_settings().write_json(&mut out),
            _ => return None,
        },
        "BackupRecord" => match op {
            "zero" => BackupRecord::default().write_json(&mut out),
            "empty" => empty_backup_record().write_json(&mut out),
            "full" => full_backup_record().write_json(&mut out),
            "omit" => omit_backup_record().write_json(&mut out),
            "lit" => lit_backup_record().write_json(&mut out),
            _ => return None,
        },
        "InstanceBackup" => match op {
            "zero" => InstanceBackup::default().write_json(&mut out),
            "empty" => empty_instance_backup().write_json(&mut out),
            "full" => full_instance_backup().write_json(&mut out),
            "omit" => omit_instance_backup().write_json(&mut out),
            "lit" => lit_instance_backup().write_json(&mut out),
            _ => return None,
        },
        "BackupPlan" => match op {
            "zero" => BackupPlan::default().write_json(&mut out),
            "empty" => empty_backup_plan().write_json(&mut out),
            "full" => full_backup_plan().write_json(&mut out),
            "omit" => omit_backup_plan().write_json(&mut out),
            "lit" => lit_backup_plan().write_json(&mut out),
            _ => return None,
        },
        "BackupPlanRun" => match op {
            "zero" => BackupPlanRun::default().write_json(&mut out),
            "empty" => empty_backup_plan_run().write_json(&mut out),
            "full" => full_backup_plan_run().write_json(&mut out),
            "omit" => omit_backup_plan_run().write_json(&mut out),
            "lit" => lit_backup_plan_run().write_json(&mut out),
            _ => return None,
        },
        "KMSKey" => match op {
            "zero" => KMSKey::default().write_json(&mut out),
            "empty" => empty_kms_key().write_json(&mut out),
            "full" => full_kms_key().write_json(&mut out),
            "omit" => omit_kms_key().write_json(&mut out),
            "lit" => lit_kms_key().write_json(&mut out),
            _ => return None,
        },
        "KMSKeyVersion" => match op {
            "zero" => KMSKeyVersion::default().write_json(&mut out),
            "empty" => empty_kms_key_version().write_json(&mut out),
            "full" => full_kms_key_version().write_json(&mut out),
            "omit" => omit_kms_key_version().write_json(&mut out),
            "lit" => lit_kms_key_version().write_json(&mut out),
            _ => return None,
        },
        "AdminAccount" => match op {
            "zero" => AdminAccount::default().write_json(&mut out),
            "empty" => empty_admin_account().write_json(&mut out),
            "full" => full_admin_account().write_json(&mut out),
            "omit" => omit_admin_account().write_json(&mut out),
            "lit" => lit_admin_account().write_json(&mut out),
            _ => return None,
        },
        "SubUser" => match op {
            "zero" => SubUser::default().write_json(&mut out),
            "empty" => empty_sub_user().write_json(&mut out),
            "full" => full_sub_user().write_json(&mut out),
            "omit" => omit_sub_user().write_json(&mut out),
            "lit" => lit_sub_user().write_json(&mut out),
            _ => return None,
        },
        "ApiKeyConfig" => match op {
            "zero" => ApiKeyConfig::default().write_json(&mut out),
            "empty" => empty_api_key_config().write_json(&mut out),
            "full" => full_api_key_config().write_json(&mut out),
            "omit" => omit_api_key_config().write_json(&mut out),
            "lit" => lit_api_key_config().write_json(&mut out),
            _ => return None,
        },
        "SSHKey" => match op {
            "zero" => SSHKey::default().write_json(&mut out),
            "empty" => empty_ssh_key().write_json(&mut out),
            "full" => full_ssh_key().write_json(&mut out),
            "omit" => omit_ssh_key().write_json(&mut out),
            "lit" => lit_ssh_key().write_json(&mut out),
            _ => return None,
        },
        "PanelAccessPolicy" => match op {
            "zero" => PanelAccessPolicy::default().write_json(&mut out),
            "empty" => empty_panel_access_policy().write_json(&mut out),
            "full" => full_panel_access_policy().write_json(&mut out),
            "omit" => omit_panel_access_policy().write_json(&mut out),
            "lit" => lit_panel_access_policy().write_json(&mut out),
            _ => return None,
        },
        "Tenant" => match op {
            "zero" => Tenant::default().write_json(&mut out),
            "empty" => empty_tenant().write_json(&mut out),
            "full" => full_tenant().write_json(&mut out),
            "omit" => omit_tenant().write_json(&mut out),
            "lit" => lit_tenant().write_json(&mut out),
            _ => return None,
        },
        "ResourcePackage" => match op {
            "zero" => ResourcePackage::default().write_json(&mut out),
            "empty" => empty_resource_package().write_json(&mut out),
            "full" => full_resource_package().write_json(&mut out),
            "omit" => omit_resource_package().write_json(&mut out),
            "lit" => lit_resource_package().write_json(&mut out),
            _ => return None,
        },
        "AuditLog" => match op {
            "zero" => AuditLog::default().write_json(&mut out),
            "empty" => empty_audit_log().write_json(&mut out),
            "full" => full_audit_log().write_json(&mut out),
            "omit" => omit_audit_log().write_json(&mut out),
            "lit" => lit_audit_log().write_json(&mut out),
            _ => return None,
        },
        "SavedTask" => match op {
            "zero" => SavedTask::default().write_json(&mut out),
            "empty" => empty_saved_task().write_json(&mut out),
            "full" => full_saved_task().write_json(&mut out),
            "omit" => omit_saved_task().write_json(&mut out),
            "lit" => lit_saved_task().write_json(&mut out),
            _ => return None,
        },
        "SavedLoginLog" => match op {
            "zero" => SavedLoginLog::default().write_json(&mut out),
            "empty" => empty_saved_login_log().write_json(&mut out),
            "full" => full_saved_login_log().write_json(&mut out),
            "omit" => omit_saved_login_log().write_json(&mut out),
            "lit" => lit_saved_login_log().write_json(&mut out),
            _ => return None,
        },
        "PolicyCondition" => match op {
            "zero" => PolicyCondition::default().write_json(&mut out),
            "empty" => empty_policy_condition().write_json(&mut out),
            "full" => full_policy_condition().write_json(&mut out),
            "omit" => omit_policy_condition().write_json(&mut out),
            "lit" => lit_policy_condition().write_json(&mut out),
            _ => return None,
        },
        "PolicyRule" => match op {
            "zero" => PolicyRule::default().write_json(&mut out),
            "empty" => empty_policy_rule().write_json(&mut out),
            "full" => full_policy_rule().write_json(&mut out),
            "omit" => omit_policy_rule().write_json(&mut out),
            "lit" => lit_policy_rule().write_json(&mut out),
            _ => return None,
        },
        "PolicyTriggerRecord" => match op {
            "zero" => PolicyTriggerRecord::default().write_json(&mut out),
            "empty" => empty_policy_trigger_record().write_json(&mut out),
            "full" => full_policy_trigger_record().write_json(&mut out),
            "omit" => omit_policy_trigger_record().write_json(&mut out),
            "lit" => lit_policy_trigger_record().write_json(&mut out),
            _ => return None,
        },
        "Recipe" => match op {
            "zero" => Recipe::default().write_json(&mut out),
            "empty" => empty_recipe().write_json(&mut out),
            "full" => full_recipe().write_json(&mut out),
            "omit" => omit_recipe().write_json(&mut out),
            "lit" => lit_recipe().write_json(&mut out),
            _ => return None,
        },
        "AlertCondition" => match op {
            "zero" => AlertCondition::default().write_json(&mut out),
            "empty" => empty_alert_condition().write_json(&mut out),
            "full" => full_alert_condition().write_json(&mut out),
            "omit" => omit_alert_condition().write_json(&mut out),
            "lit" => lit_alert_condition().write_json(&mut out),
            _ => return None,
        },
        "AlertConditionReading" => match op {
            "zero" => AlertConditionReading::default().write_json(&mut out),
            "empty" => empty_alert_condition_reading().write_json(&mut out),
            "full" => full_alert_condition_reading().write_json(&mut out),
            "omit" => omit_alert_condition_reading().write_json(&mut out),
            "lit" => lit_alert_condition_reading().write_json(&mut out),
            _ => return None,
        },
        "AlertRule" => match op {
            "zero" => AlertRule::default().write_json(&mut out),
            "empty" => empty_alert_rule().write_json(&mut out),
            "full" => full_alert_rule().write_json(&mut out),
            "omit" => omit_alert_rule().write_json(&mut out),
            "lit" => lit_alert_rule().write_json(&mut out),
            _ => return None,
        },
        "AlertEvent" => match op {
            "zero" => AlertEvent::default().write_json(&mut out),
            "empty" => empty_alert_event().write_json(&mut out),
            "full" => full_alert_event().write_json(&mut out),
            "omit" => omit_alert_event().write_json(&mut out),
            "lit" => lit_alert_event().write_json(&mut out),
            _ => return None,
        },
        "LoadBalancer" => match op {
            "zero" => LoadBalancer::default().write_json(&mut out),
            "empty" => empty_load_balancer().write_json(&mut out),
            "full" => full_load_balancer().write_json(&mut out),
            "omit" => omit_load_balancer().write_json(&mut out),
            "lit" => lit_load_balancer().write_json(&mut out),
            _ => return None,
        },
        "LBBackend" => match op {
            "zero" => LBBackend::default().write_json(&mut out),
            "empty" => empty_lb_backend().write_json(&mut out),
            "full" => full_lb_backend().write_json(&mut out),
            "omit" => omit_lb_backend().write_json(&mut out),
            "lit" => lit_lb_backend().write_json(&mut out),
            _ => return None,
        },
        "LBHealthCheck" => match op {
            "zero" => LBHealthCheck::default().write_json(&mut out),
            "empty" => empty_lb_health_check().write_json(&mut out),
            "full" => full_lb_health_check().write_json(&mut out),
            "omit" => omit_lb_health_check().write_json(&mut out),
            "lit" => lit_lb_health_check().write_json(&mut out),
            _ => return None,
        },
        "NotificationConfig" => match op {
            "zero" => NotificationConfig::default().write_json(&mut out),
            "empty" => empty_notification_config().write_json(&mut out),
            "full" => full_notification_config().write_json(&mut out),
            "omit" => omit_notification_config().write_json(&mut out),
            "lit" => lit_notification_config().write_json(&mut out),
            _ => return None,
        },
        "SMTPSettings" => match op {
            "zero" => SMTPSettings::default().write_json(&mut out),
            "empty" => empty_smtp_settings().write_json(&mut out),
            "full" => full_smtp_settings().write_json(&mut out),
            "omit" => omit_smtp_settings().write_json(&mut out),
            "lit" => lit_smtp_settings().write_json(&mut out),
            _ => return None,
        },
        "DDNSSettings" => match op {
            "zero" => DDNSSettings::default().write_json(&mut out),
            "empty" => empty_ddns_settings().write_json(&mut out),
            "full" => full_ddns_settings().write_json(&mut out),
            "omit" => omit_ddns_settings().write_json(&mut out),
            "lit" => lit_ddns_settings().write_json(&mut out),
            _ => return None,
        },
        "RDNSSettings" => match op {
            "zero" => RDNSSettings::default().write_json(&mut out),
            "empty" => empty_rdns_settings().write_json(&mut out),
            "full" => full_rdns_settings().write_json(&mut out),
            "omit" => omit_rdns_settings().write_json(&mut out),
            "lit" => lit_rdns_settings().write_json(&mut out),
            _ => return None,
        },
        "MigrationPolicy" => match op {
            "zero" => MigrationPolicy::default().write_json(&mut out),
            "empty" => empty_migration_policy().write_json(&mut out),
            "full" => full_migration_policy().write_json(&mut out),
            "omit" => omit_migration_policy().write_json(&mut out),
            "lit" => lit_migration_policy().write_json(&mut out),
            _ => return None,
        },
        "MigrationRecord" => match op {
            "zero" => MigrationRecord::default().write_json(&mut out),
            "empty" => empty_migration_record().write_json(&mut out),
            "full" => full_migration_record().write_json(&mut out),
            "omit" => omit_migration_record().write_json(&mut out),
            "lit" => lit_migration_record().write_json(&mut out),
            _ => return None,
        },
        _ => return None,
    };
    written.ok().map(|()| out)
}

/// Every struct with how many fields `buildFPPlan` walks — `cfg_fingerprint.csv` must hold one
/// row per `(struct, op)` pair for `-` plus one per field. The count comes from the same
/// inventory as the arms in `<group>_fp.rs`, so what it checks is the *fixture* against
/// upstream's own `reflect` field list, including the `json:"-"` fields `cfg_model.csv`
/// never shows.
pub const FIELD_COUNTS: &[(&str, usize)] = &[
    ("EyvescloudConfig", 126),
    ("UpdateSource", 6),
    ("APIRateLimitConfig", 2),
    ("ScheduledAction", 10),
    ("WebhookSubscription", 13),
    ("KSMTuningConfig", 4),
    ("Container", 113),
    ("PortMapping", 5),
    ("FirewallRule", 9),
    ("PublicIPv4Assignment", 7),
    ("IPv6Assignment", 4),
    ("PublicIPv6Prefix", 5),
    ("DiskOptions", 11),
    ("Snapshot", 10),
    ("SnapshotVolumeRef", 5),
    ("ContainerVPCNIC", 5),
    ("VPC", 22),
    ("VPCHostStatus", 6),
    ("VPCHostOverlay", 5),
    ("VPCSubnet", 5),
    ("IPGroup", 7),
    ("IPSegment", 15),
    ("IPPoolGroup", 6),
    ("SSLConfig", 9),
    ("OVNExternalConfig", 7),
    ("OVNExternalHostSpec", 5),
    ("OVNExternalHostRoute", 2),
    ("SecGroup", 4),
    ("SecGroupRule", 12),
    ("Node", 53),
    ("NodeGroup", 5),
    ("Cluster", 5),
    ("Cell", 4),
    ("Region", 8),
    ("PlacementGroup", 5),
    ("Flavor", 10),
    ("ISOFile", 6),
    ("CustomKVMImage", 12),
    ("CustomLXCImage", 12),
    ("StoragePool", 12),
    ("BackupSettings", 6),
    ("InstanceBackupSettings", 4),
    ("RemoteBackupSettings", 20),
    ("BackupRecord", 5),
    ("InstanceBackup", 20),
    ("BackupPlan", 15),
    ("BackupPlanRun", 6),
    ("KMSKey", 8),
    ("KMSKeyVersion", 3),
    ("AdminAccount", 12),
    ("SubUser", 21),
    ("ApiKeyConfig", 16),
    ("SSHKey", 8),
    ("PanelAccessPolicy", 4),
    ("Tenant", 14),
    ("ResourcePackage", 14),
    ("AuditLog", 11),
    ("SavedTask", 13),
    ("SavedLoginLog", 5),
    ("PolicyCondition", 3),
    ("PolicyRule", 21),
    ("PolicyTriggerRecord", 8),
    ("Recipe", 9),
    ("AlertCondition", 3),
    ("AlertConditionReading", 6),
    ("AlertRule", 16),
    ("AlertEvent", 18),
    ("LoadBalancer", 13),
    ("LBBackend", 5),
    ("LBHealthCheck", 7),
    ("NotificationConfig", 11),
    ("SMTPSettings", 7),
    ("DDNSSettings", 6),
    ("RDNSSettings", 5),
    ("MigrationPolicy", 9),
    ("MigrationRecord", 19),
];

/// `(struct, op, path)` -> the hex upstream's `fingerprint()` gives that projection,
/// i.e. `cfg_fingerprint.csv`'s derived column.
///
/// Not reproducible from [`build`]: the fingerprint hasher takes the *value*, and the
/// document it would have come from is a different standard over it. So this dispatch builds
/// the same composite literals `modelBuild` does, then hands one field to the hasher.
pub fn fingerprint(name: &str, op: &str, path: &str) -> Option<String> {
    let group: fn(&str, &str, &str) -> Option<String> = match name {
        "EyvescloudConfig" | "UpdateSource" | "APIRateLimitConfig" | "ScheduledAction" | "WebhookSubscription" | "KSMTuningConfig" =>
            self::document_fp::project,
        "Container" | "PortMapping" | "FirewallRule" | "PublicIPv4Assignment" | "IPv6Assignment" | "PublicIPv6Prefix" | "DiskOptions" | "Snapshot" | "SnapshotVolumeRef" | "ContainerVPCNIC" =>
            self::container_fp::project,
        "VPC" | "VPCHostStatus" | "VPCHostOverlay" | "VPCSubnet" | "IPGroup" | "IPSegment" | "IPPoolGroup" | "SSLConfig" | "OVNExternalConfig" | "OVNExternalHostSpec" | "OVNExternalHostRoute" | "SecGroup" | "SecGroupRule" =>
            self::network_fp::project,
        "Node" | "NodeGroup" | "Cluster" | "Cell" | "Region" | "PlacementGroup" | "Flavor" | "ISOFile" | "CustomKVMImage" | "CustomLXCImage" | "StoragePool" =>
            self::compute_fp::project,
        "BackupSettings" | "InstanceBackupSettings" | "RemoteBackupSettings" | "BackupRecord" | "InstanceBackup" | "BackupPlan" | "BackupPlanRun" | "KMSKey" | "KMSKeyVersion" =>
            self::backup_fp::project,
        "AdminAccount" | "SubUser" | "ApiKeyConfig" | "SSHKey" | "PanelAccessPolicy" | "Tenant" | "ResourcePackage" =>
            self::auth_fp::project,
        "AuditLog" | "SavedTask" | "SavedLoginLog" | "PolicyCondition" | "PolicyRule" | "PolicyTriggerRecord" | "Recipe" =>
            self::audit_fp::project,
        "AlertCondition" | "AlertConditionReading" | "AlertRule" | "AlertEvent" | "LoadBalancer" | "LBBackend" | "LBHealthCheck" | "NotificationConfig" | "SMTPSettings" | "DDNSSettings" | "RDNSSettings" | "MigrationPolicy" | "MigrationRecord" =>
            self::observe_fp::project,
        _ => return None,
    };
    group(name, op, path)
}
