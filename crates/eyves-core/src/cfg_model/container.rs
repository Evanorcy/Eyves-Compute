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

//! One record per instance, and the rows nested inside it.

use crate::goenc;
use crate::gojson;
use std::collections::BTreeMap;

/// `Container` as upstream declares it at `config.go:154`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Container {
    /// `ID` — `json:"id"` (`config.go:155`).
    pub id: i64,
    /// `UUID` — `json:"uuid"` (`config.go:156`).
    pub uuid: String,
    /// `Name` — `json:"name"` (`config.go:157`).
    pub name: String,
    /// `NodeID` — `json:"node_id",omitempty` (`config.go:158`).
    pub node_id: String,
    /// `NodeLocalID` — `json:"node_local_id",omitempty` (`config.go:161`).
    pub node_local_id: i64,
    /// `Virtualization` — `json:"virtualization",omitempty` (`config.go:162`).
    pub virtualization: String,
    /// `LXCName` — `json:"lxc_name",omitempty` (`config.go:163`).
    pub lxc_name: String,
    /// `KVMName` — `json:"kvm_name",omitempty` (`config.go:164`).
    pub kvm_name: String,
    /// `DiskImage` — `json:"disk_image",omitempty` (`config.go:165`).
    pub disk_image: String,
    /// `StoragePoolID` — `json:"storage_pool_id",omitempty` (`config.go:166`).
    pub storage_pool_id: String,
    /// `StoragePath` — `json:"storage_path",omitempty` (`config.go:167`).
    pub storage_path: String,
    /// `MACAddress` — `json:"mac_address",omitempty` (`config.go:168`).
    pub mac_address: String,
    /// `Template` — `json:"template"` (`config.go:169`).
    pub template: String,
    /// `VCPU` — `json:"vcpu"` (`config.go:170`).
    pub vcpu: f64,
    /// `CPUPercent` — `json:"cpu_percent",omitempty` (`config.go:173`).
    pub cpu_percent: i64,
    /// `RAMMB` — `json:"ram_mb"` (`config.go:174`).
    pub ram_mb: i64,
    /// `DiskGB` — `json:"disk_gb"` (`config.go:175`).
    pub disk_gb: f64,
    /// `DataDiskGB` — `json:"data_disk_gb",omitempty` (`config.go:176`).
    pub data_disk_gb: f64,
    /// `DataDiskMountPath` — `json:"data_disk_mount_path",omitempty` (`config.go:177`).
    pub data_disk_mount_path: String,
    /// `NetworkBWMbps` — `json:"network_bw_mbps"` (`config.go:178`).
    pub network_bw_mbps: i64,
    /// `NetworkDownMbps` — `json:"network_down_mbps"` (`config.go:179`).
    pub network_down_mbps: i64,
    /// `NetworkUpMbps` — `json:"network_up_mbps"` (`config.go:180`).
    pub network_up_mbps: i64,
    /// `MonthlyTrafficGB` — `json:"monthly_traffic_gb"` (`config.go:181`).
    pub monthly_traffic_gb: i64,
    /// `TrafficMode` — `json:"traffic_mode"` (`config.go:182`).
    pub traffic_mode: String,
    /// `TrafficInGB` — `json:"traffic_in_gb"` (`config.go:183`).
    pub traffic_in_gb: i64,
    /// `TrafficOutGB` — `json:"traffic_out_gb"` (`config.go:184`).
    pub traffic_out_gb: i64,
    /// `TrafficUsedRX` — `json:"traffic_used_rx"` (`config.go:185`).
    pub traffic_used_rx: i64,
    /// `TrafficUsedTX` — `json:"traffic_used_tx"` (`config.go:186`).
    pub traffic_used_tx: i64,
    /// `TrafficResetDate` — `json:"traffic_reset_date"` (`config.go:187`).
    pub traffic_reset_date: String,
    /// `TrafficBillType` — `json:"traffic_bill_type",omitempty` (`config.go:189`).
    pub traffic_bill_type: String,
    /// `TrafficCycleStart` — `json:"traffic_cycle_start",omitempty` (`config.go:191`).
    pub traffic_cycle_start: String,
    /// `IOSpeedMBps` — `json:"io_speed_mbps"` (`config.go:192`).
    pub io_speed_mbps: i64,
    /// `IOReadMBps` — `json:"io_read_mbps"` (`config.go:193`).
    pub io_read_mbps: i64,
    /// `IOWriteMBps` — `json:"io_write_mbps"` (`config.go:194`).
    pub io_write_mbps: i64,
    /// `DiskOptions` — `json:"disk_options",omitempty` (`config.go:196`).
    pub disk_options: DiskOptions,
    /// `DataDiskOptions` — `json:"data_disk_options",omitempty` (`config.go:198`).
    pub data_disk_options: DiskOptions,
    /// `Status` — `json:"status"` (`config.go:199`).
    pub status: String,
    /// `Suspended` — `json:"suspended",omitempty` (`config.go:203`).
    pub suspended: bool,
    /// `SuspendedAt` — `json:"suspended_at",omitempty` (`config.go:204`).
    pub suspended_at: String,
    /// `SuspendedReason` — `json:"suspended_reason",omitempty` (`config.go:205`).
    pub suspended_reason: String,
    /// `RestoreOnHostBoot` — `json:"restore_on_host_boot",omitempty` (`config.go:206`).
    pub restore_on_host_boot: bool,
    /// `AutoStart` — `json:"auto_start",omitempty` (`config.go:211`).
    pub auto_start: bool,
    /// `IP` — `json:"ip"` (`config.go:212`).
    pub ip: String,
    /// `LANIPv4Mode` — `json:"lan_ipv4_mode",omitempty` (`config.go:213`).
    pub lan_ipv4_mode: String,
    /// `LANInterface` — `json:"lan_interface",omitempty` (`config.go:214`).
    pub lan_interface: String,
    /// `LANIPv4Address` — `json:"lan_ipv4_address",omitempty` (`config.go:215`).
    pub lan_ipv4_address: String,
    /// `LANIPv4PrefixLen` — `json:"lan_ipv4_prefix_len",omitempty` (`config.go:216`).
    pub lan_ipv4_prefix_len: i64,
    /// `LANIPv4Gateway` — `json:"lan_ipv4_gateway",omitempty` (`config.go:217`).
    pub lan_ipv4_gateway: String,
    /// `PublicIPv4s` — `json:"public_ipv4s",omitempty` (`config.go:218`).
    pub public_ipv4s: Option<Vec<PublicIPv4Assignment>>,
    /// `IPv6` — `json:"ipv6"` (`config.go:219`).
    pub ipv6: String,
    /// `IPv6PrefixLen` — `json:"ipv6_prefix_len"` (`config.go:220`).
    pub ipv6_prefix_len: i64,
    /// `IPv6Interface` — `json:"ipv6_interface"` (`config.go:221`).
    pub ipv6_interface: String,
    /// `IPv6Addresses` — `json:"ipv6_addresses",omitempty` (`config.go:222`).
    pub ipv6_addresses: Option<Vec<IPv6Assignment>>,
    /// `VpcID` — `json:"vpc_id",omitempty` (`config.go:227`).
    pub vpc_id: String,
    /// `VpcIPv4` — `json:"vpc_ipv4",omitempty` (`config.go:228`).
    pub vpc_ipv4: String,
    /// `VpcIPv6` — `json:"vpc_ipv6",omitempty` (`config.go:231`).
    pub vpc_ipv6: String,
    /// `VpcMAC` — `json:"vpc_mac",omitempty` (`config.go:232`).
    pub vpc_mac: String,
    /// `VPCNICs` — `json:"vpc_nics",omitempty` (`config.go:236`).
    pub vpc_nics: Option<Vec<ContainerVPCNIC>>,
    /// `VNCPort` — `json:"vnc_port"` (`config.go:237`).
    pub vnc_port: i64,
    /// `VNCPassword` — `json:"vnc_password",omitempty` (`config.go:238`).
    pub vnc_password: String,
    /// `SSHPort` — `json:"ssh_port"` (`config.go:239`).
    pub ssh_port: i64,
    /// `SSHPassword` — `json:"ssh_password"` (`config.go:240`).
    pub ssh_password: String,
    /// `SSHHostKey` — `json:"ssh_host_key",omitempty` (`config.go:241`).
    pub ssh_host_key: String,
    /// `HVMBootOrder` — `json:"hvm_boot_order",omitempty` (`config.go:243`).
    pub hvm_boot_order: String,
    /// `HVMNicDriver` — `json:"hvm_nic_driver",omitempty` (`config.go:244`).
    pub hvm_nic_driver: String,
    /// `HVMVNCKeyMap` — `json:"hvm_vnc_keymap",omitempty` (`config.go:245`).
    pub hvm_vnc_keymap: String,
    /// `HVMAcceleration` — `json:"hvm_acceleration",omitempty` (`config.go:246`).
    pub hvm_acceleration: String,
    /// `HVMEnableTuntap` — `json:"hvm_enable_tuntap",omitempty` (`config.go:247`).
    pub hvm_enable_tuntap: bool,
    /// `HVMEnablePPP` — `json:"hvm_enable_ppp",omitempty` (`config.go:248`).
    pub hvm_enable_ppp: bool,
    /// `PortMappings` — `json:"port_mappings"` (`config.go:249`).
    pub port_mappings: Option<Vec<PortMapping>>,
    /// `PortMappingLimit` — `json:"port_mapping_limit"` (`config.go:250`).
    pub port_mapping_limit: i64,
    /// `FirewallEnabled` — `json:"firewall_enabled"` (`config.go:251`).
    pub firewall_enabled: bool,
    /// `FirewallDefaultAction` — `json:"firewall_default_action"` (`config.go:252`).
    pub firewall_default_action: String,
    /// `FirewallRules` — `json:"firewall_rules"` (`config.go:253`).
    pub firewall_rules: Option<Vec<FirewallRule>>,
    /// `AllowedImageIDs` — `json:"allowed_image_ids",omitempty` (`config.go:254`).
    pub allowed_image_ids: Option<Vec<String>>,
    /// `ImageLimitConfigured` — `json:"image_limit_configured",omitempty` (`config.go:255`).
    pub image_limit_configured: bool,
    /// `Tenant` — `json:"tenant",omitempty` (`config.go:256`).
    pub tenant: String,
    /// `SnapshotLimit` — `json:"snapshot_limit"` (`config.go:257`).
    pub snapshot_limit: i64,
    /// `BackupLimit` — `json:"backup_limit"` (`config.go:260`).
    pub backup_limit: i64,
    /// `CPUPolicyID` — `json:"cpu_policy_id",omitempty` (`config.go:264`).
    pub cpu_policy_id: String,
    /// `BWPolicyID` — `json:"bandwidth_policy_id",omitempty` (`config.go:265`).
    pub bandwidth_policy_id: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:266`).
    pub created_at: String,
    /// `ExpiresAt` — `json:"expires_at"` (`config.go:267`).
    pub expires_at: String,
    /// `SnapshotScheduleEnabled` — `json:"snapshot_schedule_enabled"` (`config.go:268`).
    pub snapshot_schedule_enabled: bool,
    /// `SnapshotScheduleIntervalHours` — `json:"snapshot_schedule_interval_hours"` (`config.go:269`).
    pub snapshot_schedule_interval_hours: i64,
    /// `SnapshotScheduleTime` — `json:"snapshot_schedule_time"` (`config.go:270`).
    pub snapshot_schedule_time: String,
    /// `SnapshotScheduleLastRun` — `json:"snapshot_schedule_last_run"` (`config.go:271`).
    pub snapshot_schedule_last_run: String,
    /// `SnapshotScheduleNextRun` — `json:"snapshot_schedule_next_run"` (`config.go:272`).
    pub snapshot_schedule_next_run: String,
    /// `SnapshotScheduleCreatedBy` — `json:"snapshot_schedule_created_by"` (`config.go:273`).
    pub snapshot_schedule_created_by: String,
    /// `PolicyBlocked` — `json:"policy_blocked"` (`config.go:274`).
    pub policy_blocked: bool,
    /// `PolicyBlockedReason` — `json:"policy_blocked_reason",omitempty` (`config.go:275`).
    pub policy_blocked_reason: String,
    /// `PolicyBlockedAt` — `json:"policy_blocked_at",omitempty` (`config.go:276`).
    pub policy_blocked_at: String,
    /// `OwnerSubUserID` — `json:"owner_sub_user_id",omitempty` (`config.go:277`).
    pub owner_sub_user_id: String,
    /// `OwnerUsername` — `json:"owner_username",omitempty` (`config.go:280`).
    pub owner_username: String,
    /// `RecycledAt` — `json:"recycled_at",omitempty` (`config.go:283`).
    pub recycled_at: String,
    /// `RecycleClaim` — `json:"recycle_claim",omitempty` (`config.go:287`).
    pub recycle_claim: String,
    /// `CloudInitUserData` — `json:"cloud_init_user_data",omitempty` (`config.go:288`).
    pub cloud_init_user_data: String,
    /// `RescueEnabled` — `json:"rescue_enabled",omitempty` (`config.go:289`).
    pub rescue_enabled: bool,
    /// `RescueISOID` — `json:"rescue_iso_id",omitempty` (`config.go:290`).
    pub rescue_iso_id: String,
    /// `RescueISOPath` — `json:"rescue_iso_path",omitempty` (`config.go:291`).
    pub rescue_iso_path: String,
    /// `OptionalISOID` — `json:"optional_iso_id",omitempty` (`config.go:296`).
    pub optional_iso_id: String,
    /// `OptionalISOPath` — `json:"optional_iso_path",omitempty` (`config.go:297`).
    pub optional_iso_path: String,
    /// `Remark` — `json:"remark",omitempty` (`config.go:300`).
    pub remark: String,
    /// `Locked` — `json:"locked",omitempty` (`config.go:301`).
    pub locked: bool,
    /// `RootVolumeID` — `json:"root_volume_id",omitempty` (`config.go:304`).
    pub root_volume_id: String,
    /// `DataVolumeIDs` — `json:"data_volume_ids",omitempty` (`config.go:306`).
    pub data_volume_ids: Option<Vec<String>>,
    /// `SSHKeyIDs` — `json:"ssh_key_ids",omitempty` (`config.go:309`).
    pub ssh_key_ids: Option<Vec<String>>,
    /// `SecGroupIDs` — `json:"sec_group_ids",omitempty` (`config.go:310`).
    pub sec_group_ids: Option<Vec<String>>,
    /// `Tags` — `json:"tags",omitempty` (`config.go:313`).
    pub tags: Option<BTreeMap<String, String>>,
    /// `DDNSEnabled` — `json:"ddns_enabled",omitempty` (`config.go:317`).
    pub ddns_enabled: bool,
    /// `DDNSRecord` — `json:"ddns_record",omitempty` (`config.go:318`).
    pub ddns_record: String,
    /// `AccessCode` — `json:"access_code",omitempty` (`config.go:324`).
    pub access_code: String,
    /// `AccessCodePassword` — `json:"access_code_password",omitempty` (`config.go:325`).
    pub access_code_password: String,
}

impl Container {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::int(out, self.id);
        goenc::key(out, &mut first, "uuid");
        goenc::string(out, self.uuid.as_bytes());
        goenc::key(out, &mut first, "name");
        goenc::string(out, self.name.as_bytes());
        if !self.node_id.is_empty() {
            goenc::key(out, &mut first, "node_id");
            goenc::string(out, self.node_id.as_bytes());
        }
        if self.node_local_id != 0 {
            goenc::key(out, &mut first, "node_local_id");
            goenc::int(out, self.node_local_id);
        }
        if !self.virtualization.is_empty() {
            goenc::key(out, &mut first, "virtualization");
            goenc::string(out, self.virtualization.as_bytes());
        }
        if !self.lxc_name.is_empty() {
            goenc::key(out, &mut first, "lxc_name");
            goenc::string(out, self.lxc_name.as_bytes());
        }
        if !self.kvm_name.is_empty() {
            goenc::key(out, &mut first, "kvm_name");
            goenc::string(out, self.kvm_name.as_bytes());
        }
        if !self.disk_image.is_empty() {
            goenc::key(out, &mut first, "disk_image");
            goenc::string(out, self.disk_image.as_bytes());
        }
        if !self.storage_pool_id.is_empty() {
            goenc::key(out, &mut first, "storage_pool_id");
            goenc::string(out, self.storage_pool_id.as_bytes());
        }
        if !self.storage_path.is_empty() {
            goenc::key(out, &mut first, "storage_path");
            goenc::string(out, self.storage_path.as_bytes());
        }
        if !self.mac_address.is_empty() {
            goenc::key(out, &mut first, "mac_address");
            goenc::string(out, self.mac_address.as_bytes());
        }
        goenc::key(out, &mut first, "template");
        goenc::string(out, self.template.as_bytes());
        goenc::key(out, &mut first, "vcpu");
        goenc::float(out, self.vcpu)?;
        if self.cpu_percent != 0 {
            goenc::key(out, &mut first, "cpu_percent");
            goenc::int(out, self.cpu_percent);
        }
        goenc::key(out, &mut first, "ram_mb");
        goenc::int(out, self.ram_mb);
        goenc::key(out, &mut first, "disk_gb");
        goenc::float(out, self.disk_gb)?;
        if self.data_disk_gb != 0.0 {
            goenc::key(out, &mut first, "data_disk_gb");
            goenc::float(out, self.data_disk_gb)?;
        }
        if !self.data_disk_mount_path.is_empty() {
            goenc::key(out, &mut first, "data_disk_mount_path");
            goenc::string(out, self.data_disk_mount_path.as_bytes());
        }
        goenc::key(out, &mut first, "network_bw_mbps");
        goenc::int(out, self.network_bw_mbps);
        goenc::key(out, &mut first, "network_down_mbps");
        goenc::int(out, self.network_down_mbps);
        goenc::key(out, &mut first, "network_up_mbps");
        goenc::int(out, self.network_up_mbps);
        goenc::key(out, &mut first, "monthly_traffic_gb");
        goenc::int(out, self.monthly_traffic_gb);
        goenc::key(out, &mut first, "traffic_mode");
        goenc::string(out, self.traffic_mode.as_bytes());
        goenc::key(out, &mut first, "traffic_in_gb");
        goenc::int(out, self.traffic_in_gb);
        goenc::key(out, &mut first, "traffic_out_gb");
        goenc::int(out, self.traffic_out_gb);
        goenc::key(out, &mut first, "traffic_used_rx");
        goenc::int(out, self.traffic_used_rx);
        goenc::key(out, &mut first, "traffic_used_tx");
        goenc::int(out, self.traffic_used_tx);
        goenc::key(out, &mut first, "traffic_reset_date");
        goenc::string(out, self.traffic_reset_date.as_bytes());
        if !self.traffic_bill_type.is_empty() {
            goenc::key(out, &mut first, "traffic_bill_type");
            goenc::string(out, self.traffic_bill_type.as_bytes());
        }
        if !self.traffic_cycle_start.is_empty() {
            goenc::key(out, &mut first, "traffic_cycle_start");
            goenc::string(out, self.traffic_cycle_start.as_bytes());
        }
        goenc::key(out, &mut first, "io_speed_mbps");
        goenc::int(out, self.io_speed_mbps);
        goenc::key(out, &mut first, "io_read_mbps");
        goenc::int(out, self.io_read_mbps);
        goenc::key(out, &mut first, "io_write_mbps");
        goenc::int(out, self.io_write_mbps);
        // `json:"disk_options,omitempty"` is a no-op here — `isEmptyValue` has no struct arm,
        // so the key is written and every non-omitempty key inside it is written too.
        goenc::key(out, &mut first, "disk_options");
        self.disk_options.write_json(out)?;
        // `json:"data_disk_options,omitempty"` is a no-op here — `isEmptyValue` has no struct arm,
        // so the key is written and every non-omitempty key inside it is written too.
        goenc::key(out, &mut first, "data_disk_options");
        self.data_disk_options.write_json(out)?;
        goenc::key(out, &mut first, "status");
        goenc::string(out, self.status.as_bytes());
        if self.suspended {
            goenc::key(out, &mut first, "suspended");
            goenc::bool_(out, self.suspended);
        }
        if !self.suspended_at.is_empty() {
            goenc::key(out, &mut first, "suspended_at");
            goenc::string(out, self.suspended_at.as_bytes());
        }
        if !self.suspended_reason.is_empty() {
            goenc::key(out, &mut first, "suspended_reason");
            goenc::string(out, self.suspended_reason.as_bytes());
        }
        if self.restore_on_host_boot {
            goenc::key(out, &mut first, "restore_on_host_boot");
            goenc::bool_(out, self.restore_on_host_boot);
        }
        if self.auto_start {
            goenc::key(out, &mut first, "auto_start");
            goenc::bool_(out, self.auto_start);
        }
        goenc::key(out, &mut first, "ip");
        goenc::string(out, self.ip.as_bytes());
        if !self.lan_ipv4_mode.is_empty() {
            goenc::key(out, &mut first, "lan_ipv4_mode");
            goenc::string(out, self.lan_ipv4_mode.as_bytes());
        }
        if !self.lan_interface.is_empty() {
            goenc::key(out, &mut first, "lan_interface");
            goenc::string(out, self.lan_interface.as_bytes());
        }
        if !self.lan_ipv4_address.is_empty() {
            goenc::key(out, &mut first, "lan_ipv4_address");
            goenc::string(out, self.lan_ipv4_address.as_bytes());
        }
        if self.lan_ipv4_prefix_len != 0 {
            goenc::key(out, &mut first, "lan_ipv4_prefix_len");
            goenc::int(out, self.lan_ipv4_prefix_len);
        }
        if !self.lan_ipv4_gateway.is_empty() {
            goenc::key(out, &mut first, "lan_ipv4_gateway");
            goenc::string(out, self.lan_ipv4_gateway.as_bytes());
        }
        if let Some(v) = self.public_ipv4s.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "public_ipv4s");
            goenc::array(out, v.as_slice(), PublicIPv4Assignment::write_json)?;
        }
        goenc::key(out, &mut first, "ipv6");
        goenc::string(out, self.ipv6.as_bytes());
        goenc::key(out, &mut first, "ipv6_prefix_len");
        goenc::int(out, self.ipv6_prefix_len);
        goenc::key(out, &mut first, "ipv6_interface");
        goenc::string(out, self.ipv6_interface.as_bytes());
        if let Some(v) = self.ipv6_addresses.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "ipv6_addresses");
            goenc::array(out, v.as_slice(), IPv6Assignment::write_json)?;
        }
        if !self.vpc_id.is_empty() {
            goenc::key(out, &mut first, "vpc_id");
            goenc::string(out, self.vpc_id.as_bytes());
        }
        if !self.vpc_ipv4.is_empty() {
            goenc::key(out, &mut first, "vpc_ipv4");
            goenc::string(out, self.vpc_ipv4.as_bytes());
        }
        if !self.vpc_ipv6.is_empty() {
            goenc::key(out, &mut first, "vpc_ipv6");
            goenc::string(out, self.vpc_ipv6.as_bytes());
        }
        if !self.vpc_mac.is_empty() {
            goenc::key(out, &mut first, "vpc_mac");
            goenc::string(out, self.vpc_mac.as_bytes());
        }
        if let Some(v) = self.vpc_nics.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "vpc_nics");
            goenc::array(out, v.as_slice(), ContainerVPCNIC::write_json)?;
        }
        goenc::key(out, &mut first, "vnc_port");
        goenc::int(out, self.vnc_port);
        if !self.vnc_password.is_empty() {
            goenc::key(out, &mut first, "vnc_password");
            goenc::string(out, self.vnc_password.as_bytes());
        }
        goenc::key(out, &mut first, "ssh_port");
        goenc::int(out, self.ssh_port);
        goenc::key(out, &mut first, "ssh_password");
        goenc::string(out, self.ssh_password.as_bytes());
        if !self.ssh_host_key.is_empty() {
            goenc::key(out, &mut first, "ssh_host_key");
            goenc::string(out, self.ssh_host_key.as_bytes());
        }
        if !self.hvm_boot_order.is_empty() {
            goenc::key(out, &mut first, "hvm_boot_order");
            goenc::string(out, self.hvm_boot_order.as_bytes());
        }
        if !self.hvm_nic_driver.is_empty() {
            goenc::key(out, &mut first, "hvm_nic_driver");
            goenc::string(out, self.hvm_nic_driver.as_bytes());
        }
        if !self.hvm_vnc_keymap.is_empty() {
            goenc::key(out, &mut first, "hvm_vnc_keymap");
            goenc::string(out, self.hvm_vnc_keymap.as_bytes());
        }
        if !self.hvm_acceleration.is_empty() {
            goenc::key(out, &mut first, "hvm_acceleration");
            goenc::string(out, self.hvm_acceleration.as_bytes());
        }
        if self.hvm_enable_tuntap {
            goenc::key(out, &mut first, "hvm_enable_tuntap");
            goenc::bool_(out, self.hvm_enable_tuntap);
        }
        if self.hvm_enable_ppp {
            goenc::key(out, &mut first, "hvm_enable_ppp");
            goenc::bool_(out, self.hvm_enable_ppp);
        }
        goenc::key(out, &mut first, "port_mappings");
        match &self.port_mappings {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), PortMapping::write_json)?,
        }
        goenc::key(out, &mut first, "port_mapping_limit");
        goenc::int(out, self.port_mapping_limit);
        goenc::key(out, &mut first, "firewall_enabled");
        goenc::bool_(out, self.firewall_enabled);
        goenc::key(out, &mut first, "firewall_default_action");
        goenc::string(out, self.firewall_default_action.as_bytes());
        goenc::key(out, &mut first, "firewall_rules");
        match &self.firewall_rules {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), FirewallRule::write_json)?,
        }
        if let Some(v) = self.allowed_image_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "allowed_image_ids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if self.image_limit_configured {
            goenc::key(out, &mut first, "image_limit_configured");
            goenc::bool_(out, self.image_limit_configured);
        }
        if !self.tenant.is_empty() {
            goenc::key(out, &mut first, "tenant");
            goenc::string(out, self.tenant.as_bytes());
        }
        goenc::key(out, &mut first, "snapshot_limit");
        goenc::int(out, self.snapshot_limit);
        goenc::key(out, &mut first, "backup_limit");
        goenc::int(out, self.backup_limit);
        if !self.cpu_policy_id.is_empty() {
            goenc::key(out, &mut first, "cpu_policy_id");
            goenc::string(out, self.cpu_policy_id.as_bytes());
        }
        if !self.bandwidth_policy_id.is_empty() {
            goenc::key(out, &mut first, "bandwidth_policy_id");
            goenc::string(out, self.bandwidth_policy_id.as_bytes());
        }
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        goenc::key(out, &mut first, "expires_at");
        goenc::string(out, self.expires_at.as_bytes());
        goenc::key(out, &mut first, "snapshot_schedule_enabled");
        goenc::bool_(out, self.snapshot_schedule_enabled);
        goenc::key(out, &mut first, "snapshot_schedule_interval_hours");
        goenc::int(out, self.snapshot_schedule_interval_hours);
        goenc::key(out, &mut first, "snapshot_schedule_time");
        goenc::string(out, self.snapshot_schedule_time.as_bytes());
        goenc::key(out, &mut first, "snapshot_schedule_last_run");
        goenc::string(out, self.snapshot_schedule_last_run.as_bytes());
        goenc::key(out, &mut first, "snapshot_schedule_next_run");
        goenc::string(out, self.snapshot_schedule_next_run.as_bytes());
        goenc::key(out, &mut first, "snapshot_schedule_created_by");
        goenc::string(out, self.snapshot_schedule_created_by.as_bytes());
        goenc::key(out, &mut first, "policy_blocked");
        goenc::bool_(out, self.policy_blocked);
        if !self.policy_blocked_reason.is_empty() {
            goenc::key(out, &mut first, "policy_blocked_reason");
            goenc::string(out, self.policy_blocked_reason.as_bytes());
        }
        if !self.policy_blocked_at.is_empty() {
            goenc::key(out, &mut first, "policy_blocked_at");
            goenc::string(out, self.policy_blocked_at.as_bytes());
        }
        if !self.owner_sub_user_id.is_empty() {
            goenc::key(out, &mut first, "owner_sub_user_id");
            goenc::string(out, self.owner_sub_user_id.as_bytes());
        }
        if !self.owner_username.is_empty() {
            goenc::key(out, &mut first, "owner_username");
            goenc::string(out, self.owner_username.as_bytes());
        }
        if !self.recycled_at.is_empty() {
            goenc::key(out, &mut first, "recycled_at");
            goenc::string(out, self.recycled_at.as_bytes());
        }
        if !self.recycle_claim.is_empty() {
            goenc::key(out, &mut first, "recycle_claim");
            goenc::string(out, self.recycle_claim.as_bytes());
        }
        if !self.cloud_init_user_data.is_empty() {
            goenc::key(out, &mut first, "cloud_init_user_data");
            goenc::string(out, self.cloud_init_user_data.as_bytes());
        }
        if self.rescue_enabled {
            goenc::key(out, &mut first, "rescue_enabled");
            goenc::bool_(out, self.rescue_enabled);
        }
        if !self.rescue_iso_id.is_empty() {
            goenc::key(out, &mut first, "rescue_iso_id");
            goenc::string(out, self.rescue_iso_id.as_bytes());
        }
        if !self.rescue_iso_path.is_empty() {
            goenc::key(out, &mut first, "rescue_iso_path");
            goenc::string(out, self.rescue_iso_path.as_bytes());
        }
        if !self.optional_iso_id.is_empty() {
            goenc::key(out, &mut first, "optional_iso_id");
            goenc::string(out, self.optional_iso_id.as_bytes());
        }
        if !self.optional_iso_path.is_empty() {
            goenc::key(out, &mut first, "optional_iso_path");
            goenc::string(out, self.optional_iso_path.as_bytes());
        }
        if !self.remark.is_empty() {
            goenc::key(out, &mut first, "remark");
            goenc::string(out, self.remark.as_bytes());
        }
        if self.locked {
            goenc::key(out, &mut first, "locked");
            goenc::bool_(out, self.locked);
        }
        if !self.root_volume_id.is_empty() {
            goenc::key(out, &mut first, "root_volume_id");
            goenc::string(out, self.root_volume_id.as_bytes());
        }
        if let Some(v) = self.data_volume_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "data_volume_ids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if let Some(v) = self.ssh_key_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "ssh_key_ids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if let Some(v) = self.sec_group_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "sec_group_ids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if let Some(v) = self.tags.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "tags");
            goenc::object(out, v, goenc::item_string)?;
        }
        if self.ddns_enabled {
            goenc::key(out, &mut first, "ddns_enabled");
            goenc::bool_(out, self.ddns_enabled);
        }
        if !self.ddns_record.is_empty() {
            goenc::key(out, &mut first, "ddns_record");
            goenc::string(out, self.ddns_record.as_bytes());
        }
        if !self.access_code.is_empty() {
            goenc::key(out, &mut first, "access_code");
            goenc::string(out, self.access_code.as_bytes());
        }
        if !self.access_code_password.is_empty() {
            goenc::key(out, &mut first, "access_code_password");
            goenc::string(out, self.access_code_password.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `PortMapping` as upstream declares it at `config.go:30`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortMapping {
    /// `ContainerPort` — `json:"container_port"` (`config.go:31`).
    pub container_port: i64,
    /// `HostPort` — `json:"host_port"` (`config.go:32`).
    pub host_port: i64,
    /// `HostIP` — `json:"host_ip",omitempty` (`config.go:33`).
    pub host_ip: String,
    /// `Protocol` — `json:"protocol"` (`config.go:34`).
    pub protocol: String,
    /// `Description` — `json:"description"` (`config.go:35`).
    pub description: String,
}

impl PortMapping {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "container_port");
        goenc::int(out, self.container_port);
        goenc::key(out, &mut first, "host_port");
        goenc::int(out, self.host_port);
        if !self.host_ip.is_empty() {
            goenc::key(out, &mut first, "host_ip");
            goenc::string(out, self.host_ip.as_bytes());
        }
        goenc::key(out, &mut first, "protocol");
        goenc::string(out, self.protocol.as_bytes());
        goenc::key(out, &mut first, "description");
        goenc::string(out, self.description.as_bytes());
        out.push(b'}');
        Ok(())
    }
}

/// `FirewallRule` as upstream declares it at `config.go:38`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FirewallRule {
    /// `ID` — `json:"id"` (`config.go:39`).
    pub id: String,
    /// `Network` — `json:"network",omitempty` (`config.go:40`).
    pub network: String,
    /// `Direction` — `json:"direction"` (`config.go:41`).
    pub direction: String,
    /// `Protocol` — `json:"protocol"` (`config.go:42`).
    pub protocol: String,
    /// `Port` — `json:"port"` (`config.go:43`).
    pub port: String,
    /// `SourceIP` — `json:"source_ip"` (`config.go:44`).
    pub source_ip: String,
    /// `Action` — `json:"action"` (`config.go:45`).
    pub action: String,
    /// `Description` — `json:"description"` (`config.go:46`).
    pub description: String,
    /// `Enabled` — `json:"enabled"` (`config.go:47`).
    pub enabled: bool,
}

impl FirewallRule {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        if !self.network.is_empty() {
            goenc::key(out, &mut first, "network");
            goenc::string(out, self.network.as_bytes());
        }
        goenc::key(out, &mut first, "direction");
        goenc::string(out, self.direction.as_bytes());
        goenc::key(out, &mut first, "protocol");
        goenc::string(out, self.protocol.as_bytes());
        goenc::key(out, &mut first, "port");
        goenc::string(out, self.port.as_bytes());
        goenc::key(out, &mut first, "source_ip");
        goenc::string(out, self.source_ip.as_bytes());
        goenc::key(out, &mut first, "action");
        goenc::string(out, self.action.as_bytes());
        goenc::key(out, &mut first, "description");
        goenc::string(out, self.description.as_bytes());
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        out.push(b'}');
        Ok(())
    }
}

/// `PublicIPv4Assignment` as upstream declares it at `config.go:50`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PublicIPv4Assignment {
    /// `Address` — `json:"address"` (`config.go:51`).
    pub address: String,
    /// `Interface` — `json:"interface",omitempty` (`config.go:52`).
    pub interface: String,
    /// `PrefixLen` — `json:"prefix_len",omitempty` (`config.go:53`).
    pub prefix_len: i64,
    /// `Gateway` — `json:"gateway",omitempty` (`config.go:54`).
    pub gateway: String,
    /// `RDNS` — `json:"rdns",omitempty` (`config.go:57`).
    pub rdns: String,
    /// `Locked` — `json:"locked",omitempty` (`config.go:61`).
    pub locked: bool,
    /// `Group` — `json:"group",omitempty` (`config.go:65`).
    pub group: String,
}

impl PublicIPv4Assignment {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "address");
        goenc::string(out, self.address.as_bytes());
        if !self.interface.is_empty() {
            goenc::key(out, &mut first, "interface");
            goenc::string(out, self.interface.as_bytes());
        }
        if self.prefix_len != 0 {
            goenc::key(out, &mut first, "prefix_len");
            goenc::int(out, self.prefix_len);
        }
        if !self.gateway.is_empty() {
            goenc::key(out, &mut first, "gateway");
            goenc::string(out, self.gateway.as_bytes());
        }
        if !self.rdns.is_empty() {
            goenc::key(out, &mut first, "rdns");
            goenc::string(out, self.rdns.as_bytes());
        }
        if self.locked {
            goenc::key(out, &mut first, "locked");
            goenc::bool_(out, self.locked);
        }
        if !self.group.is_empty() {
            goenc::key(out, &mut first, "group");
            goenc::string(out, self.group.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `IPv6Assignment` as upstream declares it at `config.go:68`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IPv6Assignment {
    /// `Address` — `json:"address"` (`config.go:69`).
    pub address: String,
    /// `PrefixLen` — `json:"prefix_len"` (`config.go:70`).
    pub prefix_len: i64,
    /// `Interface` — `json:"interface",omitempty` (`config.go:71`).
    pub interface: String,
    /// `RDNS` — `json:"rdns",omitempty` (`config.go:73`).
    pub rdns: String,
}

impl IPv6Assignment {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "address");
        goenc::string(out, self.address.as_bytes());
        goenc::key(out, &mut first, "prefix_len");
        goenc::int(out, self.prefix_len);
        if !self.interface.is_empty() {
            goenc::key(out, &mut first, "interface");
            goenc::string(out, self.interface.as_bytes());
        }
        if !self.rdns.is_empty() {
            goenc::key(out, &mut first, "rdns");
            goenc::string(out, self.rdns.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `PublicIPv6Prefix` as upstream declares it at `config.go:76`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PublicIPv6Prefix {
    /// `Address` — `json:"address"` (`config.go:77`).
    pub address: String,
    /// `Prefix` — `json:"prefix",omitempty` (`config.go:78`).
    pub prefix: String,
    /// `PrefixLen` — `json:"prefix_len"` (`config.go:79`).
    pub prefix_len: i64,
    /// `Interface` — `json:"interface",omitempty` (`config.go:80`).
    pub interface: String,
    /// `Gateway` — `json:"gateway",omitempty` (`config.go:81`).
    pub gateway: String,
}

impl PublicIPv6Prefix {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "address");
        goenc::string(out, self.address.as_bytes());
        if !self.prefix.is_empty() {
            goenc::key(out, &mut first, "prefix");
            goenc::string(out, self.prefix.as_bytes());
        }
        goenc::key(out, &mut first, "prefix_len");
        goenc::int(out, self.prefix_len);
        if !self.interface.is_empty() {
            goenc::key(out, &mut first, "interface");
            goenc::string(out, self.interface.as_bytes());
        }
        if !self.gateway.is_empty() {
            goenc::key(out, &mut first, "gateway");
            goenc::string(out, self.gateway.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `DiskOptions` as upstream declares it at `config.go:139`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiskOptions {
    /// `Bus` — `json:"bus",omitempty` (`config.go:140`).
    pub bus: String,
    /// `Cache` — `json:"cache",omitempty` (`config.go:141`).
    pub cache: String,
    /// `IO` — `json:"io",omitempty` (`config.go:142`).
    pub io: String,
    /// `ReadMBps` — `json:"read_mbps",omitempty` (`config.go:143`).
    pub read_mbps: i64,
    /// `WriteMBps` — `json:"write_mbps",omitempty` (`config.go:144`).
    pub write_mbps: i64,
    /// `ReadIOPS` — `json:"read_iops",omitempty` (`config.go:145`).
    pub read_iops: i64,
    /// `WriteIOPS` — `json:"write_iops",omitempty` (`config.go:146`).
    pub write_iops: i64,
    /// `ReadBurstMBps` — `json:"read_burst_mbps",omitempty` (`config.go:147`).
    pub read_burst_mbps: i64,
    /// `WriteBurstMBps` — `json:"write_burst_mbps",omitempty` (`config.go:148`).
    pub write_burst_mbps: i64,
    /// `ReadBurstIOPS` — `json:"read_burst_iops",omitempty` (`config.go:149`).
    pub read_burst_iops: i64,
    /// `WriteBurstIOPS` — `json:"write_burst_iops",omitempty` (`config.go:150`).
    pub write_burst_iops: i64,
}

impl DiskOptions {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        if !self.bus.is_empty() {
            goenc::key(out, &mut first, "bus");
            goenc::string(out, self.bus.as_bytes());
        }
        if !self.cache.is_empty() {
            goenc::key(out, &mut first, "cache");
            goenc::string(out, self.cache.as_bytes());
        }
        if !self.io.is_empty() {
            goenc::key(out, &mut first, "io");
            goenc::string(out, self.io.as_bytes());
        }
        if self.read_mbps != 0 {
            goenc::key(out, &mut first, "read_mbps");
            goenc::int(out, self.read_mbps);
        }
        if self.write_mbps != 0 {
            goenc::key(out, &mut first, "write_mbps");
            goenc::int(out, self.write_mbps);
        }
        if self.read_iops != 0 {
            goenc::key(out, &mut first, "read_iops");
            goenc::int(out, self.read_iops);
        }
        if self.write_iops != 0 {
            goenc::key(out, &mut first, "write_iops");
            goenc::int(out, self.write_iops);
        }
        if self.read_burst_mbps != 0 {
            goenc::key(out, &mut first, "read_burst_mbps");
            goenc::int(out, self.read_burst_mbps);
        }
        if self.write_burst_mbps != 0 {
            goenc::key(out, &mut first, "write_burst_mbps");
            goenc::int(out, self.write_burst_mbps);
        }
        if self.read_burst_iops != 0 {
            goenc::key(out, &mut first, "read_burst_iops");
            goenc::int(out, self.read_burst_iops);
        }
        if self.write_burst_iops != 0 {
            goenc::key(out, &mut first, "write_burst_iops");
            goenc::int(out, self.write_burst_iops);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `Snapshot` as upstream declares it at `config.go:1631`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    /// `ID` — `json:"id"` (`config.go:1632`).
    pub id: String,
    /// `ContainerID` — `json:"container_id"` (`config.go:1633`).
    pub container_id: i64,
    /// `ContainerName` — `json:"container_name"` (`config.go:1634`).
    pub container_name: String,
    /// `LXCName` — `json:"lxc_name"` (`config.go:1635`).
    pub lxc_name: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:1636`).
    pub created_at: String,
    /// `CreatedBy` — `json:"created_by"` (`config.go:1637`).
    pub created_by: String,
    /// `Scheduled` — `json:"scheduled"` (`config.go:1638`).
    pub scheduled: bool,
    /// `Path` — `json:"path"` (`config.go:1639`).
    pub path: String,
    /// `SizeBytes` — `json:"size_bytes"` (`config.go:1640`).
    pub size_bytes: i64,
    /// `BlockVolumes` — `json:"block_volumes",omitempty` (`config.go:1644`).
    pub block_volumes: Option<Vec<SnapshotVolumeRef>>,
}

impl Snapshot {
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
        goenc::key(out, &mut first, "container_name");
        goenc::string(out, self.container_name.as_bytes());
        goenc::key(out, &mut first, "lxc_name");
        goenc::string(out, self.lxc_name.as_bytes());
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        goenc::key(out, &mut first, "created_by");
        goenc::string(out, self.created_by.as_bytes());
        goenc::key(out, &mut first, "scheduled");
        goenc::bool_(out, self.scheduled);
        goenc::key(out, &mut first, "path");
        goenc::string(out, self.path.as_bytes());
        goenc::key(out, &mut first, "size_bytes");
        goenc::int(out, self.size_bytes);
        if let Some(v) = self.block_volumes.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "block_volumes");
            goenc::array(out, v.as_slice(), SnapshotVolumeRef::write_json)?;
        }
        out.push(b'}');
        Ok(())
    }
}

/// `SnapshotVolumeRef` as upstream declares it at `config.go:1650`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnapshotVolumeRef {
    /// `PoolID` — `json:"pool_id"` (`config.go:1651`).
    pub pool_id: String,
    /// `VolumeID` — `json:"volume_id"` (`config.go:1652`).
    pub volume_id: String,
    /// `Backend` — `json:"backend"` (`config.go:1653`).
    pub backend: String,
    /// `Role` — `json:"role",omitempty` (`config.go:1654`).
    pub role: String,
    /// `SnapName` — `json:"snap_name",omitempty` (`config.go:1659`).
    pub snap_name: String,
}

impl SnapshotVolumeRef {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "pool_id");
        goenc::string(out, self.pool_id.as_bytes());
        goenc::key(out, &mut first, "volume_id");
        goenc::string(out, self.volume_id.as_bytes());
        goenc::key(out, &mut first, "backend");
        goenc::string(out, self.backend.as_bytes());
        if !self.role.is_empty() {
            goenc::key(out, &mut first, "role");
            goenc::string(out, self.role.as_bytes());
        }
        if !self.snap_name.is_empty() {
            goenc::key(out, &mut first, "snap_name");
            goenc::string(out, self.snap_name.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `ContainerVPCNIC` as upstream declares it at `vpc.go:632`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerVPCNIC {
    /// `VpcID` — `json:"vpc_id"` (`vpc.go:633`).
    pub vpc_id: String,
    /// `IPv4` — `json:"ipv4"` (`vpc.go:634`).
    pub ipv4: String,
    /// `IPv6` — `json:"ipv6",omitempty` (`vpc.go:635`).
    pub ipv6: String,
    /// `MAC` — `json:"mac"` (`vpc.go:636`).
    pub mac: String,
    /// `Slot` — `json:"slot"` (`vpc.go:637`).
    pub slot: i64,
}

impl ContainerVPCNIC {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "vpc_id");
        goenc::string(out, self.vpc_id.as_bytes());
        goenc::key(out, &mut first, "ipv4");
        goenc::string(out, self.ipv4.as_bytes());
        if !self.ipv6.is_empty() {
            goenc::key(out, &mut first, "ipv6");
            goenc::string(out, self.ipv6.as_bytes());
        }
        goenc::key(out, &mut first, "mac");
        goenc::string(out, self.mac.as_bytes());
        goenc::key(out, &mut first, "slot");
        goenc::int(out, self.slot);
        out.push(b'}');
        Ok(())
    }
}
