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

//! `container.rs`'s structs on the read side. Split off because `container.rs` is already
//! 1,137 lines and nine more arms per field would put it past the review limit (RD-6).

use crate::cfg_model::{Container, ContainerVPCNIC, DiskOptions, FirewallRule, IPv6Assignment, PortMapping, PublicIPv4Assignment, PublicIPv6Prefix, Snapshot, SnapshotVolumeRef};
use crate::godecode::{Decode, Read};

/// `Container` as `encoding/json` *decodes* it (`config.go:154`).
///
/// `KEYS` is 113 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for Container {
    const NAME: &'static str = "Container";
    const TYPE: &'static str = "config.Container";
    const KEYS: &'static [&'static str] = &[
        "id",
        "uuid",
        "name",
        "node_id",
        "node_local_id",
        "virtualization",
        "lxc_name",
        "kvm_name",
        "disk_image",
        "storage_pool_id",
        "storage_path",
        "mac_address",
        "template",
        "vcpu",
        "cpu_percent",
        "ram_mb",
        "disk_gb",
        "data_disk_gb",
        "data_disk_mount_path",
        "network_bw_mbps",
        "network_down_mbps",
        "network_up_mbps",
        "monthly_traffic_gb",
        "traffic_mode",
        "traffic_in_gb",
        "traffic_out_gb",
        "traffic_used_rx",
        "traffic_used_tx",
        "traffic_reset_date",
        "traffic_bill_type",
        "traffic_cycle_start",
        "io_speed_mbps",
        "io_read_mbps",
        "io_write_mbps",
        "disk_options",
        "data_disk_options",
        "status",
        "suspended",
        "suspended_at",
        "suspended_reason",
        "restore_on_host_boot",
        "auto_start",
        "ip",
        "lan_ipv4_mode",
        "lan_interface",
        "lan_ipv4_address",
        "lan_ipv4_prefix_len",
        "lan_ipv4_gateway",
        "public_ipv4s",
        "ipv6",
        "ipv6_prefix_len",
        "ipv6_interface",
        "ipv6_addresses",
        "vpc_id",
        "vpc_ipv4",
        "vpc_ipv6",
        "vpc_mac",
        "vpc_nics",
        "vnc_port",
        "vnc_password",
        "ssh_port",
        "ssh_password",
        "ssh_host_key",
        "hvm_boot_order",
        "hvm_nic_driver",
        "hvm_vnc_keymap",
        "hvm_acceleration",
        "hvm_enable_tuntap",
        "hvm_enable_ppp",
        "port_mappings",
        "port_mapping_limit",
        "firewall_enabled",
        "firewall_default_action",
        "firewall_rules",
        "allowed_image_ids",
        "image_limit_configured",
        "tenant",
        "snapshot_limit",
        "backup_limit",
        "cpu_policy_id",
        "bandwidth_policy_id",
        "created_at",
        "expires_at",
        "snapshot_schedule_enabled",
        "snapshot_schedule_interval_hours",
        "snapshot_schedule_time",
        "snapshot_schedule_last_run",
        "snapshot_schedule_next_run",
        "snapshot_schedule_created_by",
        "policy_blocked",
        "policy_blocked_reason",
        "policy_blocked_at",
        "owner_sub_user_id",
        "owner_username",
        "recycled_at",
        "recycle_claim",
        "cloud_init_user_data",
        "rescue_enabled",
        "rescue_iso_id",
        "rescue_iso_path",
        "optional_iso_id",
        "optional_iso_path",
        "remark",
        "locked",
        "root_volume_id",
        "data_volume_ids",
        "ssh_key_ids",
        "sec_group_ids",
        "tags",
        "ddns_enabled",
        "ddns_record",
        "access_code",
        "access_code_password",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:155`): `int`
            0 => d.int(&mut self.id, "int"),
            // `UUID` — `json:"uuid"` (`config.go:156`): `string`
            1 => d.string(&mut self.uuid, "string"),
            // `Name` — `json:"name"` (`config.go:157`): `string`
            2 => d.string(&mut self.name, "string"),
            // `NodeID` — `json:"node_id"` (`config.go:158`): `string`
            3 => d.string(&mut self.node_id, "string"),
            // `NodeLocalID` — `json:"node_local_id"` (`config.go:161`): `int`
            4 => d.int(&mut self.node_local_id, "int"),
            // `Virtualization` — `json:"virtualization"` (`config.go:162`): `string`
            5 => d.string(&mut self.virtualization, "string"),
            // `LXCName` — `json:"lxc_name"` (`config.go:163`): `string`
            6 => d.string(&mut self.lxc_name, "string"),
            // `KVMName` — `json:"kvm_name"` (`config.go:164`): `string`
            7 => d.string(&mut self.kvm_name, "string"),
            // `DiskImage` — `json:"disk_image"` (`config.go:165`): `string`
            8 => d.string(&mut self.disk_image, "string"),
            // `StoragePoolID` — `json:"storage_pool_id"` (`config.go:166`): `string`
            9 => d.string(&mut self.storage_pool_id, "string"),
            // `StoragePath` — `json:"storage_path"` (`config.go:167`): `string`
            10 => d.string(&mut self.storage_path, "string"),
            // `MACAddress` — `json:"mac_address"` (`config.go:168`): `string`
            11 => d.string(&mut self.mac_address, "string"),
            // `Template` — `json:"template"` (`config.go:169`): `string`
            12 => d.string(&mut self.template, "string"),
            // `VCPU` — `json:"vcpu"` (`config.go:170`): `float64`
            13 => d.float(&mut self.vcpu, "float64"),
            // `CPUPercent` — `json:"cpu_percent"` (`config.go:173`): `int`
            14 => d.int(&mut self.cpu_percent, "int"),
            // `RAMMB` — `json:"ram_mb"` (`config.go:174`): `int`
            15 => d.int(&mut self.ram_mb, "int"),
            // `DiskGB` — `json:"disk_gb"` (`config.go:175`): `float64`
            16 => d.float(&mut self.disk_gb, "float64"),
            // `DataDiskGB` — `json:"data_disk_gb"` (`config.go:176`): `float64`
            17 => d.float(&mut self.data_disk_gb, "float64"),
            // `DataDiskMountPath` — `json:"data_disk_mount_path"` (`config.go:177`): `string`
            18 => d.string(&mut self.data_disk_mount_path, "string"),
            // `NetworkBWMbps` — `json:"network_bw_mbps"` (`config.go:178`): `int`
            19 => d.int(&mut self.network_bw_mbps, "int"),
            // `NetworkDownMbps` — `json:"network_down_mbps"` (`config.go:179`): `int`
            20 => d.int(&mut self.network_down_mbps, "int"),
            // `NetworkUpMbps` — `json:"network_up_mbps"` (`config.go:180`): `int`
            21 => d.int(&mut self.network_up_mbps, "int"),
            // `MonthlyTrafficGB` — `json:"monthly_traffic_gb"` (`config.go:181`): `int`
            22 => d.int(&mut self.monthly_traffic_gb, "int"),
            // `TrafficMode` — `json:"traffic_mode"` (`config.go:182`): `string`
            23 => d.string(&mut self.traffic_mode, "string"),
            // `TrafficInGB` — `json:"traffic_in_gb"` (`config.go:183`): `int`
            24 => d.int(&mut self.traffic_in_gb, "int"),
            // `TrafficOutGB` — `json:"traffic_out_gb"` (`config.go:184`): `int`
            25 => d.int(&mut self.traffic_out_gb, "int"),
            // `TrafficUsedRX` — `json:"traffic_used_rx"` (`config.go:185`): `int64`
            26 => d.int(&mut self.traffic_used_rx, "int64"),
            // `TrafficUsedTX` — `json:"traffic_used_tx"` (`config.go:186`): `int64`
            27 => d.int(&mut self.traffic_used_tx, "int64"),
            // `TrafficResetDate` — `json:"traffic_reset_date"` (`config.go:187`): `string`
            28 => d.string(&mut self.traffic_reset_date, "string"),
            // `TrafficBillType` — `json:"traffic_bill_type"` (`config.go:189`): `string`
            29 => d.string(&mut self.traffic_bill_type, "string"),
            // `TrafficCycleStart` — `json:"traffic_cycle_start"` (`config.go:191`): `string`
            30 => d.string(&mut self.traffic_cycle_start, "string"),
            // `IOSpeedMBps` — `json:"io_speed_mbps"` (`config.go:192`): `int`
            31 => d.int(&mut self.io_speed_mbps, "int"),
            // `IOReadMBps` — `json:"io_read_mbps"` (`config.go:193`): `int`
            32 => d.int(&mut self.io_read_mbps, "int"),
            // `IOWriteMBps` — `json:"io_write_mbps"` (`config.go:194`): `int`
            33 => d.int(&mut self.io_write_mbps, "int"),
            // `DiskOptions` — `json:"disk_options"` (`config.go:196`): `DiskOptions`
            34 => d.struct_(&mut self.disk_options),
            // `DataDiskOptions` — `json:"data_disk_options"` (`config.go:198`): `DiskOptions`
            35 => d.struct_(&mut self.data_disk_options),
            // `Status` — `json:"status"` (`config.go:199`): `string`
            36 => d.string(&mut self.status, "string"),
            // `Suspended` — `json:"suspended"` (`config.go:203`): `bool`
            37 => d.bool_(&mut self.suspended, "bool"),
            // `SuspendedAt` — `json:"suspended_at"` (`config.go:204`): `string`
            38 => d.string(&mut self.suspended_at, "string"),
            // `SuspendedReason` — `json:"suspended_reason"` (`config.go:205`): `string`
            39 => d.string(&mut self.suspended_reason, "string"),
            // `RestoreOnHostBoot` — `json:"restore_on_host_boot"` (`config.go:206`): `bool`
            40 => d.bool_(&mut self.restore_on_host_boot, "bool"),
            // `AutoStart` — `json:"auto_start"` (`config.go:211`): `bool`
            41 => d.bool_(&mut self.auto_start, "bool"),
            // `IP` — `json:"ip"` (`config.go:212`): `string`
            42 => d.string(&mut self.ip, "string"),
            // `LANIPv4Mode` — `json:"lan_ipv4_mode"` (`config.go:213`): `string`
            43 => d.string(&mut self.lan_ipv4_mode, "string"),
            // `LANInterface` — `json:"lan_interface"` (`config.go:214`): `string`
            44 => d.string(&mut self.lan_interface, "string"),
            // `LANIPv4Address` — `json:"lan_ipv4_address"` (`config.go:215`): `string`
            45 => d.string(&mut self.lan_ipv4_address, "string"),
            // `LANIPv4PrefixLen` — `json:"lan_ipv4_prefix_len"` (`config.go:216`): `int`
            46 => d.int(&mut self.lan_ipv4_prefix_len, "int"),
            // `LANIPv4Gateway` — `json:"lan_ipv4_gateway"` (`config.go:217`): `string`
            47 => d.string(&mut self.lan_ipv4_gateway, "string"),
            // `PublicIPv4s` — `json:"public_ipv4s"` (`config.go:218`): `[]PublicIPv4Assignment`
            48 => d.struct_vec(&mut self.public_ipv4s, "[]config.PublicIPv4Assignment"),
            // `IPv6` — `json:"ipv6"` (`config.go:219`): `string`
            49 => d.string(&mut self.ipv6, "string"),
            // `IPv6PrefixLen` — `json:"ipv6_prefix_len"` (`config.go:220`): `int`
            50 => d.int(&mut self.ipv6_prefix_len, "int"),
            // `IPv6Interface` — `json:"ipv6_interface"` (`config.go:221`): `string`
            51 => d.string(&mut self.ipv6_interface, "string"),
            // `IPv6Addresses` — `json:"ipv6_addresses"` (`config.go:222`): `[]IPv6Assignment`
            52 => d.struct_vec(&mut self.ipv6_addresses, "[]config.IPv6Assignment"),
            // `VpcID` — `json:"vpc_id"` (`config.go:227`): `string`
            53 => d.string(&mut self.vpc_id, "string"),
            // `VpcIPv4` — `json:"vpc_ipv4"` (`config.go:228`): `string`
            54 => d.string(&mut self.vpc_ipv4, "string"),
            // `VpcIPv6` — `json:"vpc_ipv6"` (`config.go:231`): `string`
            55 => d.string(&mut self.vpc_ipv6, "string"),
            // `VpcMAC` — `json:"vpc_mac"` (`config.go:232`): `string`
            56 => d.string(&mut self.vpc_mac, "string"),
            // `VPCNICs` — `json:"vpc_nics"` (`config.go:236`): `[]ContainerVPCNIC`
            57 => d.struct_vec(&mut self.vpc_nics, "[]config.ContainerVPCNIC"),
            // `VNCPort` — `json:"vnc_port"` (`config.go:237`): `int`
            58 => d.int(&mut self.vnc_port, "int"),
            // `VNCPassword` — `json:"vnc_password"` (`config.go:238`): `string`
            59 => d.string(&mut self.vnc_password, "string"),
            // `SSHPort` — `json:"ssh_port"` (`config.go:239`): `int`
            60 => d.int(&mut self.ssh_port, "int"),
            // `SSHPassword` — `json:"ssh_password"` (`config.go:240`): `string`
            61 => d.string(&mut self.ssh_password, "string"),
            // `SSHHostKey` — `json:"ssh_host_key"` (`config.go:241`): `string`
            62 => d.string(&mut self.ssh_host_key, "string"),
            // `HVMBootOrder` — `json:"hvm_boot_order"` (`config.go:243`): `string`
            63 => d.string(&mut self.hvm_boot_order, "string"),
            // `HVMNicDriver` — `json:"hvm_nic_driver"` (`config.go:244`): `string`
            64 => d.string(&mut self.hvm_nic_driver, "string"),
            // `HVMVNCKeyMap` — `json:"hvm_vnc_keymap"` (`config.go:245`): `string`
            65 => d.string(&mut self.hvm_vnc_keymap, "string"),
            // `HVMAcceleration` — `json:"hvm_acceleration"` (`config.go:246`): `string`
            66 => d.string(&mut self.hvm_acceleration, "string"),
            // `HVMEnableTuntap` — `json:"hvm_enable_tuntap"` (`config.go:247`): `bool`
            67 => d.bool_(&mut self.hvm_enable_tuntap, "bool"),
            // `HVMEnablePPP` — `json:"hvm_enable_ppp"` (`config.go:248`): `bool`
            68 => d.bool_(&mut self.hvm_enable_ppp, "bool"),
            // `PortMappings` — `json:"port_mappings"` (`config.go:249`): `[]PortMapping`
            69 => d.struct_vec(&mut self.port_mappings, "[]config.PortMapping"),
            // `PortMappingLimit` — `json:"port_mapping_limit"` (`config.go:250`): `int`
            70 => d.int(&mut self.port_mapping_limit, "int"),
            // `FirewallEnabled` — `json:"firewall_enabled"` (`config.go:251`): `bool`
            71 => d.bool_(&mut self.firewall_enabled, "bool"),
            // `FirewallDefaultAction` — `json:"firewall_default_action"` (`config.go:252`): `string`
            72 => d.string(&mut self.firewall_default_action, "string"),
            // `FirewallRules` — `json:"firewall_rules"` (`config.go:253`): `[]FirewallRule`
            73 => d.struct_vec(&mut self.firewall_rules, "[]config.FirewallRule"),
            // `AllowedImageIDs` — `json:"allowed_image_ids"` (`config.go:254`): `[]string`
            74 => d.strings(&mut self.allowed_image_ids, "[]string"),
            // `ImageLimitConfigured` — `json:"image_limit_configured"` (`config.go:255`): `bool`
            75 => d.bool_(&mut self.image_limit_configured, "bool"),
            // `Tenant` — `json:"tenant"` (`config.go:256`): `string`
            76 => d.string(&mut self.tenant, "string"),
            // `SnapshotLimit` — `json:"snapshot_limit"` (`config.go:257`): `int`
            77 => d.int(&mut self.snapshot_limit, "int"),
            // `BackupLimit` — `json:"backup_limit"` (`config.go:260`): `int`
            78 => d.int(&mut self.backup_limit, "int"),
            // `CPUPolicyID` — `json:"cpu_policy_id"` (`config.go:264`): `string`
            79 => d.string(&mut self.cpu_policy_id, "string"),
            // `BWPolicyID` — `json:"bandwidth_policy_id"` (`config.go:265`): `string`
            80 => d.string(&mut self.bandwidth_policy_id, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:266`): `string`
            81 => d.string(&mut self.created_at, "string"),
            // `ExpiresAt` — `json:"expires_at"` (`config.go:267`): `string`
            82 => d.string(&mut self.expires_at, "string"),
            // `SnapshotScheduleEnabled` — `json:"snapshot_schedule_enabled"` (`config.go:268`): `bool`
            83 => d.bool_(&mut self.snapshot_schedule_enabled, "bool"),
            // `SnapshotScheduleIntervalHours` — `json:"snapshot_schedule_interval_hours"` (`config.go:269`): `int`
            84 => d.int(&mut self.snapshot_schedule_interval_hours, "int"),
            // `SnapshotScheduleTime` — `json:"snapshot_schedule_time"` (`config.go:270`): `string`
            85 => d.string(&mut self.snapshot_schedule_time, "string"),
            // `SnapshotScheduleLastRun` — `json:"snapshot_schedule_last_run"` (`config.go:271`): `string`
            86 => d.string(&mut self.snapshot_schedule_last_run, "string"),
            // `SnapshotScheduleNextRun` — `json:"snapshot_schedule_next_run"` (`config.go:272`): `string`
            87 => d.string(&mut self.snapshot_schedule_next_run, "string"),
            // `SnapshotScheduleCreatedBy` — `json:"snapshot_schedule_created_by"` (`config.go:273`): `string`
            88 => d.string(&mut self.snapshot_schedule_created_by, "string"),
            // `PolicyBlocked` — `json:"policy_blocked"` (`config.go:274`): `bool`
            89 => d.bool_(&mut self.policy_blocked, "bool"),
            // `PolicyBlockedReason` — `json:"policy_blocked_reason"` (`config.go:275`): `string`
            90 => d.string(&mut self.policy_blocked_reason, "string"),
            // `PolicyBlockedAt` — `json:"policy_blocked_at"` (`config.go:276`): `string`
            91 => d.string(&mut self.policy_blocked_at, "string"),
            // `OwnerSubUserID` — `json:"owner_sub_user_id"` (`config.go:277`): `string`
            92 => d.string(&mut self.owner_sub_user_id, "string"),
            // `OwnerUsername` — `json:"owner_username"` (`config.go:280`): `string`
            93 => d.string(&mut self.owner_username, "string"),
            // `RecycledAt` — `json:"recycled_at"` (`config.go:283`): `string`
            94 => d.string(&mut self.recycled_at, "string"),
            // `RecycleClaim` — `json:"recycle_claim"` (`config.go:287`): `string`
            95 => d.string(&mut self.recycle_claim, "string"),
            // `CloudInitUserData` — `json:"cloud_init_user_data"` (`config.go:288`): `string`
            96 => d.string(&mut self.cloud_init_user_data, "string"),
            // `RescueEnabled` — `json:"rescue_enabled"` (`config.go:289`): `bool`
            97 => d.bool_(&mut self.rescue_enabled, "bool"),
            // `RescueISOID` — `json:"rescue_iso_id"` (`config.go:290`): `string`
            98 => d.string(&mut self.rescue_iso_id, "string"),
            // `RescueISOPath` — `json:"rescue_iso_path"` (`config.go:291`): `string`
            99 => d.string(&mut self.rescue_iso_path, "string"),
            // `OptionalISOID` — `json:"optional_iso_id"` (`config.go:296`): `string`
            100 => d.string(&mut self.optional_iso_id, "string"),
            // `OptionalISOPath` — `json:"optional_iso_path"` (`config.go:297`): `string`
            101 => d.string(&mut self.optional_iso_path, "string"),
            // `Remark` — `json:"remark"` (`config.go:300`): `string`
            102 => d.string(&mut self.remark, "string"),
            // `Locked` — `json:"locked"` (`config.go:301`): `bool`
            103 => d.bool_(&mut self.locked, "bool"),
            // `RootVolumeID` — `json:"root_volume_id"` (`config.go:304`): `string`
            104 => d.string(&mut self.root_volume_id, "string"),
            // `DataVolumeIDs` — `json:"data_volume_ids"` (`config.go:306`): `[]string`
            105 => d.strings(&mut self.data_volume_ids, "[]string"),
            // `SSHKeyIDs` — `json:"ssh_key_ids"` (`config.go:309`): `[]string`
            106 => d.strings(&mut self.ssh_key_ids, "[]string"),
            // `SecGroupIDs` — `json:"sec_group_ids"` (`config.go:310`): `[]string`
            107 => d.strings(&mut self.sec_group_ids, "[]string"),
            // `Tags` — `json:"tags"` (`config.go:313`): `map[string]string`
            108 => d.map_string(&mut self.tags, "map[string]string"),
            // `DDNSEnabled` — `json:"ddns_enabled"` (`config.go:317`): `bool`
            109 => d.bool_(&mut self.ddns_enabled, "bool"),
            // `DDNSRecord` — `json:"ddns_record"` (`config.go:318`): `string`
            110 => d.string(&mut self.ddns_record, "string"),
            // `AccessCode` — `json:"access_code"` (`config.go:324`): `string`
            111 => d.string(&mut self.access_code, "string"),
            // `AccessCodePassword` — `json:"access_code_password"` (`config.go:325`): `string`
            112 => d.string(&mut self.access_code_password, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `PortMapping` as `encoding/json` *decodes* it (`config.go:30`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for PortMapping {
    const NAME: &'static str = "PortMapping";
    const TYPE: &'static str = "config.PortMapping";
    const KEYS: &'static [&'static str] = &[
        "container_port",
        "host_port",
        "host_ip",
        "protocol",
        "description",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ContainerPort` — `json:"container_port"` (`config.go:31`): `int`
            0 => d.int(&mut self.container_port, "int"),
            // `HostPort` — `json:"host_port"` (`config.go:32`): `int`
            1 => d.int(&mut self.host_port, "int"),
            // `HostIP` — `json:"host_ip"` (`config.go:33`): `string`
            2 => d.string(&mut self.host_ip, "string"),
            // `Protocol` — `json:"protocol"` (`config.go:34`): `string`
            3 => d.string(&mut self.protocol, "string"),
            // `Description` — `json:"description"` (`config.go:35`): `string`
            4 => d.string(&mut self.description, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `FirewallRule` as `encoding/json` *decodes* it (`config.go:38`).
///
/// `KEYS` is 9 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for FirewallRule {
    const NAME: &'static str = "FirewallRule";
    const TYPE: &'static str = "config.FirewallRule";
    const KEYS: &'static [&'static str] = &[
        "id",
        "network",
        "direction",
        "protocol",
        "port",
        "source_ip",
        "action",
        "description",
        "enabled",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:39`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Network` — `json:"network"` (`config.go:40`): `string`
            1 => d.string(&mut self.network, "string"),
            // `Direction` — `json:"direction"` (`config.go:41`): `string`
            2 => d.string(&mut self.direction, "string"),
            // `Protocol` — `json:"protocol"` (`config.go:42`): `string`
            3 => d.string(&mut self.protocol, "string"),
            // `Port` — `json:"port"` (`config.go:43`): `string`
            4 => d.string(&mut self.port, "string"),
            // `SourceIP` — `json:"source_ip"` (`config.go:44`): `string`
            5 => d.string(&mut self.source_ip, "string"),
            // `Action` — `json:"action"` (`config.go:45`): `string`
            6 => d.string(&mut self.action, "string"),
            // `Description` — `json:"description"` (`config.go:46`): `string`
            7 => d.string(&mut self.description, "string"),
            // `Enabled` — `json:"enabled"` (`config.go:47`): `bool`
            8 => d.bool_(&mut self.enabled, "bool"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `PublicIPv4Assignment` as `encoding/json` *decodes* it (`config.go:50`).
///
/// `KEYS` is 7 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for PublicIPv4Assignment {
    const NAME: &'static str = "PublicIPv4Assignment";
    const TYPE: &'static str = "config.PublicIPv4Assignment";
    const KEYS: &'static [&'static str] = &[
        "address",
        "interface",
        "prefix_len",
        "gateway",
        "rdns",
        "locked",
        "group",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Address` — `json:"address"` (`config.go:51`): `string`
            0 => d.string(&mut self.address, "string"),
            // `Interface` — `json:"interface"` (`config.go:52`): `string`
            1 => d.string(&mut self.interface, "string"),
            // `PrefixLen` — `json:"prefix_len"` (`config.go:53`): `int`
            2 => d.int(&mut self.prefix_len, "int"),
            // `Gateway` — `json:"gateway"` (`config.go:54`): `string`
            3 => d.string(&mut self.gateway, "string"),
            // `RDNS` — `json:"rdns"` (`config.go:57`): `string`
            4 => d.string(&mut self.rdns, "string"),
            // `Locked` — `json:"locked"` (`config.go:61`): `bool`
            5 => d.bool_(&mut self.locked, "bool"),
            // `Group` — `json:"group"` (`config.go:65`): `string`
            6 => d.string(&mut self.group, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `IPv6Assignment` as `encoding/json` *decodes* it (`config.go:68`).
///
/// `KEYS` is 4 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for IPv6Assignment {
    const NAME: &'static str = "IPv6Assignment";
    const TYPE: &'static str = "config.IPv6Assignment";
    const KEYS: &'static [&'static str] = &[
        "address",
        "prefix_len",
        "interface",
        "rdns",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Address` — `json:"address"` (`config.go:69`): `string`
            0 => d.string(&mut self.address, "string"),
            // `PrefixLen` — `json:"prefix_len"` (`config.go:70`): `int`
            1 => d.int(&mut self.prefix_len, "int"),
            // `Interface` — `json:"interface"` (`config.go:71`): `string`
            2 => d.string(&mut self.interface, "string"),
            // `RDNS` — `json:"rdns"` (`config.go:73`): `string`
            3 => d.string(&mut self.rdns, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `PublicIPv6Prefix` as `encoding/json` *decodes* it (`config.go:76`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for PublicIPv6Prefix {
    const NAME: &'static str = "PublicIPv6Prefix";
    const TYPE: &'static str = "config.PublicIPv6Prefix";
    const KEYS: &'static [&'static str] = &[
        "address",
        "prefix",
        "prefix_len",
        "interface",
        "gateway",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Address` — `json:"address"` (`config.go:77`): `string`
            0 => d.string(&mut self.address, "string"),
            // `Prefix` — `json:"prefix"` (`config.go:78`): `string`
            1 => d.string(&mut self.prefix, "string"),
            // `PrefixLen` — `json:"prefix_len"` (`config.go:79`): `int`
            2 => d.int(&mut self.prefix_len, "int"),
            // `Interface` — `json:"interface"` (`config.go:80`): `string`
            3 => d.string(&mut self.interface, "string"),
            // `Gateway` — `json:"gateway"` (`config.go:81`): `string`
            4 => d.string(&mut self.gateway, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `DiskOptions` as `encoding/json` *decodes* it (`config.go:139`).
///
/// `KEYS` is 11 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for DiskOptions {
    const NAME: &'static str = "DiskOptions";
    const TYPE: &'static str = "config.DiskOptions";
    const KEYS: &'static [&'static str] = &[
        "bus",
        "cache",
        "io",
        "read_mbps",
        "write_mbps",
        "read_iops",
        "write_iops",
        "read_burst_mbps",
        "write_burst_mbps",
        "read_burst_iops",
        "write_burst_iops",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Bus` — `json:"bus"` (`config.go:140`): `string`
            0 => d.string(&mut self.bus, "string"),
            // `Cache` — `json:"cache"` (`config.go:141`): `string`
            1 => d.string(&mut self.cache, "string"),
            // `IO` — `json:"io"` (`config.go:142`): `string`
            2 => d.string(&mut self.io, "string"),
            // `ReadMBps` — `json:"read_mbps"` (`config.go:143`): `int`
            3 => d.int(&mut self.read_mbps, "int"),
            // `WriteMBps` — `json:"write_mbps"` (`config.go:144`): `int`
            4 => d.int(&mut self.write_mbps, "int"),
            // `ReadIOPS` — `json:"read_iops"` (`config.go:145`): `int`
            5 => d.int(&mut self.read_iops, "int"),
            // `WriteIOPS` — `json:"write_iops"` (`config.go:146`): `int`
            6 => d.int(&mut self.write_iops, "int"),
            // `ReadBurstMBps` — `json:"read_burst_mbps"` (`config.go:147`): `int`
            7 => d.int(&mut self.read_burst_mbps, "int"),
            // `WriteBurstMBps` — `json:"write_burst_mbps"` (`config.go:148`): `int`
            8 => d.int(&mut self.write_burst_mbps, "int"),
            // `ReadBurstIOPS` — `json:"read_burst_iops"` (`config.go:149`): `int`
            9 => d.int(&mut self.read_burst_iops, "int"),
            // `WriteBurstIOPS` — `json:"write_burst_iops"` (`config.go:150`): `int`
            10 => d.int(&mut self.write_burst_iops, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `Snapshot` as `encoding/json` *decodes* it (`config.go:1631`).
///
/// `KEYS` is 10 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for Snapshot {
    const NAME: &'static str = "Snapshot";
    const TYPE: &'static str = "config.Snapshot";
    const KEYS: &'static [&'static str] = &[
        "id",
        "container_id",
        "container_name",
        "lxc_name",
        "created_at",
        "created_by",
        "scheduled",
        "path",
        "size_bytes",
        "block_volumes",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:1632`): `string`
            0 => d.string(&mut self.id, "string"),
            // `ContainerID` — `json:"container_id"` (`config.go:1633`): `int`
            1 => d.int(&mut self.container_id, "int"),
            // `ContainerName` — `json:"container_name"` (`config.go:1634`): `string`
            2 => d.string(&mut self.container_name, "string"),
            // `LXCName` — `json:"lxc_name"` (`config.go:1635`): `string`
            3 => d.string(&mut self.lxc_name, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:1636`): `string`
            4 => d.string(&mut self.created_at, "string"),
            // `CreatedBy` — `json:"created_by"` (`config.go:1637`): `string`
            5 => d.string(&mut self.created_by, "string"),
            // `Scheduled` — `json:"scheduled"` (`config.go:1638`): `bool`
            6 => d.bool_(&mut self.scheduled, "bool"),
            // `Path` — `json:"path"` (`config.go:1639`): `string`
            7 => d.string(&mut self.path, "string"),
            // `SizeBytes` — `json:"size_bytes"` (`config.go:1640`): `int64`
            8 => d.int(&mut self.size_bytes, "int64"),
            // `BlockVolumes` — `json:"block_volumes"` (`config.go:1644`): `[]SnapshotVolumeRef`
            9 => d.struct_vec(&mut self.block_volumes, "[]config.SnapshotVolumeRef"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `SnapshotVolumeRef` as `encoding/json` *decodes* it (`config.go:1650`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for SnapshotVolumeRef {
    const NAME: &'static str = "SnapshotVolumeRef";
    const TYPE: &'static str = "config.SnapshotVolumeRef";
    const KEYS: &'static [&'static str] = &[
        "pool_id",
        "volume_id",
        "backend",
        "role",
        "snap_name",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `PoolID` — `json:"pool_id"` (`config.go:1651`): `string`
            0 => d.string(&mut self.pool_id, "string"),
            // `VolumeID` — `json:"volume_id"` (`config.go:1652`): `string`
            1 => d.string(&mut self.volume_id, "string"),
            // `Backend` — `json:"backend"` (`config.go:1653`): `string`
            2 => d.string(&mut self.backend, "string"),
            // `Role` — `json:"role"` (`config.go:1654`): `string`
            3 => d.string(&mut self.role, "string"),
            // `SnapName` — `json:"snap_name"` (`config.go:1659`): `string`
            4 => d.string(&mut self.snap_name, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `ContainerVPCNIC` as `encoding/json` *decodes* it (`vpc.go:632`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for ContainerVPCNIC {
    const NAME: &'static str = "ContainerVPCNIC";
    const TYPE: &'static str = "config.ContainerVPCNIC";
    const KEYS: &'static [&'static str] = &[
        "vpc_id",
        "ipv4",
        "ipv6",
        "mac",
        "slot",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `VpcID` — `json:"vpc_id"` (`vpc.go:633`): `string`
            0 => d.string(&mut self.vpc_id, "string"),
            // `IPv4` — `json:"ipv4"` (`vpc.go:634`): `string`
            1 => d.string(&mut self.ipv4, "string"),
            // `IPv6` — `json:"ipv6"` (`vpc.go:635`): `string`
            2 => d.string(&mut self.ipv6, "string"),
            // `MAC` — `json:"mac"` (`vpc.go:636`): `string`
            3 => d.string(&mut self.mac, "string"),
            // `Slot` — `json:"slot"` (`vpc.go:637`): `int`
            4 => d.int(&mut self.slot, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}
