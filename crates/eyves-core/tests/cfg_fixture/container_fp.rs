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

use super::container::*;

/// `Container` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_container(value: &Container, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "UUID" => fingerprint(&value.uuid),
        "Name" => fingerprint(&value.name),
        "NodeID" => fingerprint(&value.node_id),
        "NodeLocalID" => fingerprint(&value.node_local_id),
        "Virtualization" => fingerprint(&value.virtualization),
        "LXCName" => fingerprint(&value.lxc_name),
        "KVMName" => fingerprint(&value.kvm_name),
        "DiskImage" => fingerprint(&value.disk_image),
        "StoragePoolID" => fingerprint(&value.storage_pool_id),
        "StoragePath" => fingerprint(&value.storage_path),
        "MACAddress" => fingerprint(&value.mac_address),
        "Template" => fingerprint(&value.template),
        "VCPU" => fingerprint(&value.vcpu),
        "CPUPercent" => fingerprint(&value.cpu_percent),
        "RAMMB" => fingerprint(&value.ram_mb),
        "DiskGB" => fingerprint(&value.disk_gb),
        "DataDiskGB" => fingerprint(&value.data_disk_gb),
        "DataDiskMountPath" => fingerprint(&value.data_disk_mount_path),
        "NetworkBWMbps" => fingerprint(&value.network_bw_mbps),
        "NetworkDownMbps" => fingerprint(&value.network_down_mbps),
        "NetworkUpMbps" => fingerprint(&value.network_up_mbps),
        "MonthlyTrafficGB" => fingerprint(&value.monthly_traffic_gb),
        "TrafficMode" => fingerprint(&value.traffic_mode),
        "TrafficInGB" => fingerprint(&value.traffic_in_gb),
        "TrafficOutGB" => fingerprint(&value.traffic_out_gb),
        "TrafficUsedRX" => fingerprint(&value.traffic_used_rx),
        "TrafficUsedTX" => fingerprint(&value.traffic_used_tx),
        "TrafficResetDate" => fingerprint(&value.traffic_reset_date),
        "TrafficBillType" => fingerprint(&value.traffic_bill_type),
        "TrafficCycleStart" => fingerprint(&value.traffic_cycle_start),
        "IOSpeedMBps" => fingerprint(&value.io_speed_mbps),
        "IOReadMBps" => fingerprint(&value.io_read_mbps),
        "IOWriteMBps" => fingerprint(&value.io_write_mbps),
        "DiskOptions" => fingerprint(&value.disk_options),
        "DataDiskOptions" => fingerprint(&value.data_disk_options),
        "Status" => fingerprint(&value.status),
        "Suspended" => fingerprint(&value.suspended),
        "SuspendedAt" => fingerprint(&value.suspended_at),
        "SuspendedReason" => fingerprint(&value.suspended_reason),
        "RestoreOnHostBoot" => fingerprint(&value.restore_on_host_boot),
        "AutoStart" => fingerprint(&value.auto_start),
        "IP" => fingerprint(&value.ip),
        "LANIPv4Mode" => fingerprint(&value.lan_ipv4_mode),
        "LANInterface" => fingerprint(&value.lan_interface),
        "LANIPv4Address" => fingerprint(&value.lan_ipv4_address),
        "LANIPv4PrefixLen" => fingerprint(&value.lan_ipv4_prefix_len),
        "LANIPv4Gateway" => fingerprint(&value.lan_ipv4_gateway),
        "PublicIPv4s" => fingerprint(&value.public_ipv4s),
        "IPv6" => fingerprint(&value.ipv6),
        "IPv6PrefixLen" => fingerprint(&value.ipv6_prefix_len),
        "IPv6Interface" => fingerprint(&value.ipv6_interface),
        "IPv6Addresses" => fingerprint(&value.ipv6_addresses),
        "VpcID" => fingerprint(&value.vpc_id),
        "VpcIPv4" => fingerprint(&value.vpc_ipv4),
        "VpcIPv6" => fingerprint(&value.vpc_ipv6),
        "VpcMAC" => fingerprint(&value.vpc_mac),
        "VPCNICs" => fingerprint(&value.vpc_nics),
        "VNCPort" => fingerprint(&value.vnc_port),
        "VNCPassword" => fingerprint(&value.vnc_password),
        "SSHPort" => fingerprint(&value.ssh_port),
        "SSHPassword" => fingerprint(&value.ssh_password),
        "SSHHostKey" => fingerprint(&value.ssh_host_key),
        "HVMBootOrder" => fingerprint(&value.hvm_boot_order),
        "HVMNicDriver" => fingerprint(&value.hvm_nic_driver),
        "HVMVNCKeyMap" => fingerprint(&value.hvm_vnc_keymap),
        "HVMAcceleration" => fingerprint(&value.hvm_acceleration),
        "HVMEnableTuntap" => fingerprint(&value.hvm_enable_tuntap),
        "HVMEnablePPP" => fingerprint(&value.hvm_enable_ppp),
        "PortMappings" => fingerprint(&value.port_mappings),
        "PortMappingLimit" => fingerprint(&value.port_mapping_limit),
        "FirewallEnabled" => fingerprint(&value.firewall_enabled),
        "FirewallDefaultAction" => fingerprint(&value.firewall_default_action),
        "FirewallRules" => fingerprint(&value.firewall_rules),
        "AllowedImageIDs" => fingerprint(&value.allowed_image_ids),
        "ImageLimitConfigured" => fingerprint(&value.image_limit_configured),
        "Tenant" => fingerprint(&value.tenant),
        "SnapshotLimit" => fingerprint(&value.snapshot_limit),
        "BackupLimit" => fingerprint(&value.backup_limit),
        "CPUPolicyID" => fingerprint(&value.cpu_policy_id),
        "BWPolicyID" => fingerprint(&value.bandwidth_policy_id),
        "CreatedAt" => fingerprint(&value.created_at),
        "ExpiresAt" => fingerprint(&value.expires_at),
        "SnapshotScheduleEnabled" => fingerprint(&value.snapshot_schedule_enabled),
        "SnapshotScheduleIntervalHours" => fingerprint(&value.snapshot_schedule_interval_hours),
        "SnapshotScheduleTime" => fingerprint(&value.snapshot_schedule_time),
        "SnapshotScheduleLastRun" => fingerprint(&value.snapshot_schedule_last_run),
        "SnapshotScheduleNextRun" => fingerprint(&value.snapshot_schedule_next_run),
        "SnapshotScheduleCreatedBy" => fingerprint(&value.snapshot_schedule_created_by),
        "PolicyBlocked" => fingerprint(&value.policy_blocked),
        "PolicyBlockedReason" => fingerprint(&value.policy_blocked_reason),
        "PolicyBlockedAt" => fingerprint(&value.policy_blocked_at),
        "OwnerSubUserID" => fingerprint(&value.owner_sub_user_id),
        "OwnerUsername" => fingerprint(&value.owner_username),
        "RecycledAt" => fingerprint(&value.recycled_at),
        "RecycleClaim" => fingerprint(&value.recycle_claim),
        "CloudInitUserData" => fingerprint(&value.cloud_init_user_data),
        "RescueEnabled" => fingerprint(&value.rescue_enabled),
        "RescueISOID" => fingerprint(&value.rescue_iso_id),
        "RescueISOPath" => fingerprint(&value.rescue_iso_path),
        "OptionalISOID" => fingerprint(&value.optional_iso_id),
        "OptionalISOPath" => fingerprint(&value.optional_iso_path),
        "Remark" => fingerprint(&value.remark),
        "Locked" => fingerprint(&value.locked),
        "RootVolumeID" => fingerprint(&value.root_volume_id),
        "DataVolumeIDs" => fingerprint(&value.data_volume_ids),
        "SSHKeyIDs" => fingerprint(&value.ssh_key_ids),
        "SecGroupIDs" => fingerprint(&value.sec_group_ids),
        "Tags" => fingerprint(&value.tags),
        "DDNSEnabled" => fingerprint(&value.ddns_enabled),
        "DDNSRecord" => fingerprint(&value.ddns_record),
        "AccessCode" => fingerprint(&value.access_code),
        "AccessCodePassword" => fingerprint(&value.access_code_password),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `PortMapping` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_port_mapping(value: &PortMapping, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ContainerPort" => fingerprint(&value.container_port),
        "HostPort" => fingerprint(&value.host_port),
        "HostIP" => fingerprint(&value.host_ip),
        "Protocol" => fingerprint(&value.protocol),
        "Description" => fingerprint(&value.description),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `FirewallRule` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_firewall_rule(value: &FirewallRule, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Network" => fingerprint(&value.network),
        "Direction" => fingerprint(&value.direction),
        "Protocol" => fingerprint(&value.protocol),
        "Port" => fingerprint(&value.port),
        "SourceIP" => fingerprint(&value.source_ip),
        "Action" => fingerprint(&value.action),
        "Description" => fingerprint(&value.description),
        "Enabled" => fingerprint(&value.enabled),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `PublicIPv4Assignment` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_public_i_pv4_assignment(value: &PublicIPv4Assignment, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Address" => fingerprint(&value.address),
        "Interface" => fingerprint(&value.interface),
        "PrefixLen" => fingerprint(&value.prefix_len),
        "Gateway" => fingerprint(&value.gateway),
        "RDNS" => fingerprint(&value.rdns),
        "Locked" => fingerprint(&value.locked),
        "Group" => fingerprint(&value.group),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `IPv6Assignment` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_i_pv6_assignment(value: &IPv6Assignment, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Address" => fingerprint(&value.address),
        "PrefixLen" => fingerprint(&value.prefix_len),
        "Interface" => fingerprint(&value.interface),
        "RDNS" => fingerprint(&value.rdns),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `PublicIPv6Prefix` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_public_i_pv6_prefix(value: &PublicIPv6Prefix, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Address" => fingerprint(&value.address),
        "Prefix" => fingerprint(&value.prefix),
        "PrefixLen" => fingerprint(&value.prefix_len),
        "Interface" => fingerprint(&value.interface),
        "Gateway" => fingerprint(&value.gateway),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `DiskOptions` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_disk_options(value: &DiskOptions, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Bus" => fingerprint(&value.bus),
        "Cache" => fingerprint(&value.cache),
        "IO" => fingerprint(&value.io),
        "ReadMBps" => fingerprint(&value.read_mbps),
        "WriteMBps" => fingerprint(&value.write_mbps),
        "ReadIOPS" => fingerprint(&value.read_iops),
        "WriteIOPS" => fingerprint(&value.write_iops),
        "ReadBurstMBps" => fingerprint(&value.read_burst_mbps),
        "WriteBurstMBps" => fingerprint(&value.write_burst_mbps),
        "ReadBurstIOPS" => fingerprint(&value.read_burst_iops),
        "WriteBurstIOPS" => fingerprint(&value.write_burst_iops),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `Snapshot` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_snapshot(value: &Snapshot, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "ContainerID" => fingerprint(&value.container_id),
        "ContainerName" => fingerprint(&value.container_name),
        "LXCName" => fingerprint(&value.lxc_name),
        "CreatedAt" => fingerprint(&value.created_at),
        "CreatedBy" => fingerprint(&value.created_by),
        "Scheduled" => fingerprint(&value.scheduled),
        "Path" => fingerprint(&value.path),
        "SizeBytes" => fingerprint(&value.size_bytes),
        "BlockVolumes" => fingerprint(&value.block_volumes),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `SnapshotVolumeRef` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_snapshot_volume_ref(value: &SnapshotVolumeRef, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "PoolID" => fingerprint(&value.pool_id),
        "VolumeID" => fingerprint(&value.volume_id),
        "Backend" => fingerprint(&value.backend),
        "Role" => fingerprint(&value.role),
        "SnapName" => fingerprint(&value.snap_name),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `ContainerVPCNIC` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_container_vpcnic(value: &ContainerVPCNIC, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "VpcID" => fingerprint(&value.vpc_id),
        "IPv4" => fingerprint(&value.ipv4),
        "IPv6" => fingerprint(&value.ipv6),
        "MAC" => fingerprint(&value.mac),
        "Slot" => fingerprint(&value.slot),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `(struct, op, path)` for this group's structs — the three input columns of
/// `cfg_fingerprint.csv`. `None` means this tree has no builder for that pair, which is a
/// generator bug rather than a Go divergence.
pub fn project(name: &str, op: &str, path: &str) -> Option<String> {
    match name {
        "Container" => match op {
            "zero" => fp_project_container(&Container::default(), path),
            "empty" => fp_project_container(&empty_container(), path),
            "full" => fp_project_container(&full_container(), path),
            "omit" => fp_project_container(&omit_container(), path),
            "lit" => fp_project_container(&lit_container(), path),
            _ => None,
        },
        "PortMapping" => match op {
            "zero" => fp_project_port_mapping(&PortMapping::default(), path),
            "empty" => fp_project_port_mapping(&empty_port_mapping(), path),
            "full" => fp_project_port_mapping(&full_port_mapping(), path),
            "omit" => fp_project_port_mapping(&omit_port_mapping(), path),
            "lit" => fp_project_port_mapping(&lit_port_mapping(), path),
            _ => None,
        },
        "FirewallRule" => match op {
            "zero" => fp_project_firewall_rule(&FirewallRule::default(), path),
            "empty" => fp_project_firewall_rule(&empty_firewall_rule(), path),
            "full" => fp_project_firewall_rule(&full_firewall_rule(), path),
            "omit" => fp_project_firewall_rule(&omit_firewall_rule(), path),
            "lit" => fp_project_firewall_rule(&lit_firewall_rule(), path),
            _ => None,
        },
        "PublicIPv4Assignment" => match op {
            "zero" => fp_project_public_i_pv4_assignment(&PublicIPv4Assignment::default(), path),
            "empty" => fp_project_public_i_pv4_assignment(&empty_public_i_pv4_assignment(), path),
            "full" => fp_project_public_i_pv4_assignment(&full_public_i_pv4_assignment(), path),
            "omit" => fp_project_public_i_pv4_assignment(&omit_public_i_pv4_assignment(), path),
            "lit" => fp_project_public_i_pv4_assignment(&lit_public_i_pv4_assignment(), path),
            _ => None,
        },
        "IPv6Assignment" => match op {
            "zero" => fp_project_i_pv6_assignment(&IPv6Assignment::default(), path),
            "empty" => fp_project_i_pv6_assignment(&empty_i_pv6_assignment(), path),
            "full" => fp_project_i_pv6_assignment(&full_i_pv6_assignment(), path),
            "omit" => fp_project_i_pv6_assignment(&omit_i_pv6_assignment(), path),
            "lit" => fp_project_i_pv6_assignment(&lit_i_pv6_assignment(), path),
            _ => None,
        },
        "PublicIPv6Prefix" => match op {
            "zero" => fp_project_public_i_pv6_prefix(&PublicIPv6Prefix::default(), path),
            "empty" => fp_project_public_i_pv6_prefix(&empty_public_i_pv6_prefix(), path),
            "full" => fp_project_public_i_pv6_prefix(&full_public_i_pv6_prefix(), path),
            "omit" => fp_project_public_i_pv6_prefix(&omit_public_i_pv6_prefix(), path),
            "lit" => fp_project_public_i_pv6_prefix(&lit_public_i_pv6_prefix(), path),
            _ => None,
        },
        "DiskOptions" => match op {
            "zero" => fp_project_disk_options(&DiskOptions::default(), path),
            "empty" => fp_project_disk_options(&empty_disk_options(), path),
            "full" => fp_project_disk_options(&full_disk_options(), path),
            "omit" => fp_project_disk_options(&omit_disk_options(), path),
            "lit" => fp_project_disk_options(&lit_disk_options(), path),
            _ => None,
        },
        "Snapshot" => match op {
            "zero" => fp_project_snapshot(&Snapshot::default(), path),
            "empty" => fp_project_snapshot(&empty_snapshot(), path),
            "full" => fp_project_snapshot(&full_snapshot(), path),
            "omit" => fp_project_snapshot(&omit_snapshot(), path),
            "lit" => fp_project_snapshot(&lit_snapshot(), path),
            _ => None,
        },
        "SnapshotVolumeRef" => match op {
            "zero" => fp_project_snapshot_volume_ref(&SnapshotVolumeRef::default(), path),
            "empty" => fp_project_snapshot_volume_ref(&empty_snapshot_volume_ref(), path),
            "full" => fp_project_snapshot_volume_ref(&full_snapshot_volume_ref(), path),
            "omit" => fp_project_snapshot_volume_ref(&omit_snapshot_volume_ref(), path),
            "lit" => fp_project_snapshot_volume_ref(&lit_snapshot_volume_ref(), path),
            _ => None,
        },
        "ContainerVPCNIC" => match op {
            "zero" => fp_project_container_vpcnic(&ContainerVPCNIC::default(), path),
            "empty" => fp_project_container_vpcnic(&empty_container_vpcnic(), path),
            "full" => fp_project_container_vpcnic(&full_container_vpcnic(), path),
            "omit" => fp_project_container_vpcnic(&omit_container_vpcnic(), path),
            "lit" => fp_project_container_vpcnic(&lit_container_vpcnic(), path),
            _ => None,
        },
        _ => None,
    }
}
