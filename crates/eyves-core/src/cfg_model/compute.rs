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

//! Nodes and the placement topology: groups, clusters, cells, regions, flavors, images.

use crate::goenc;
use crate::gojson;
use std::collections::BTreeMap;
use crate::cfg_model::{VPCHostStatus};

/// `Node` as upstream declares it at `config.go:2090`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Node {
    /// `ID` — `json:"id"` (`config.go:2091`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2092`).
    pub name: String,
    /// `Address` — `json:"address",omitempty` (`config.go:2093`).
    pub address: String,
    /// `PublicHost` — `json:"public_host",omitempty` (`config.go:2097`).
    pub public_host: String,
    /// `Token` — `json:"token",omitempty` (`config.go:2098`).
    pub token: String,
    /// `InstallKey` — `json:"install_key",omitempty` (`config.go:2099`).
    pub install_key: String,
    /// `InstallKeyCreatedAt` — `json:"install_key_created_at",omitempty` (`config.go:2100`).
    pub install_key_created_at: String,
    /// `InstallKeyIP` — `json:"install_key_ip",omitempty` (`config.go:2101`).
    pub install_key_ip: String,
    /// `Status` — `json:"status"` (`config.go:2102`).
    pub status: String,
    /// `LastSeen` — `json:"last_seen",omitempty` (`config.go:2103`).
    pub last_seen: String,
    /// `Version` — `json:"version",omitempty` (`config.go:2104`).
    pub version: String,
    /// `OSName` — `json:"os_name",omitempty` (`config.go:2105`).
    pub os_name: String,
    /// `Kernel` — `json:"kernel",omitempty` (`config.go:2106`).
    pub kernel: String,
    /// `QEMUVersion` — `json:"qemu_version",omitempty` (`config.go:2107`).
    pub qemu_version: String,
    /// `UptimeSeconds` — `json:"uptime_seconds",omitempty` (`config.go:2108`).
    pub uptime_seconds: i64,
    /// `Load1` — `json:"load1",omitempty` (`config.go:2109`).
    pub load1: f64,
    /// `Load5` — `json:"load5",omitempty` (`config.go:2110`).
    pub load5: f64,
    /// `Load15` — `json:"load15",omitempty` (`config.go:2111`).
    pub load15: f64,
    /// `SwapTotalMB` — `json:"swap_total_mb",omitempty` (`config.go:2112`).
    pub swap_total_mb: i64,
    /// `SwapUsedMB` — `json:"swap_used_mb",omitempty` (`config.go:2113`).
    pub swap_used_mb: i64,
    /// `KSMSharingMB` — `json:"ksm_sharing_mb",omitempty` (`config.go:2114`).
    pub ksm_sharing_mb: i64,
    /// `IOAwaitMS` — `json:"io_await_ms",omitempty` (`config.go:2115`).
    pub io_await_ms: f64,
    /// `IOUtilPct` — `json:"io_util_pct",omitempty` (`config.go:2116`).
    pub io_util_pct: f64,
    /// `RatesKnown` — `json:"rates_known",omitempty` (`config.go:2121`).
    pub rates_known: bool,
    /// `CPUUsedPct` — `json:"cpu_used_pct",omitempty` (`config.go:2122`).
    pub cpu_used_pct: f64,
    /// `NetRxBps` — `json:"net_rx_bps",omitempty` (`config.go:2123`).
    pub net_rx_bps: i64,
    /// `NetTxBps` — `json:"net_tx_bps",omitempty` (`config.go:2124`).
    pub net_tx_bps: i64,
    /// `DiskReadBps` — `json:"disk_read_bps",omitempty` (`config.go:2125`).
    pub disk_read_bps: i64,
    /// `DiskWriteBps` — `json:"disk_write_bps",omitempty` (`config.go:2126`).
    pub disk_write_bps: i64,
    /// `CPUCount` — `json:"cpu_count",omitempty` (`config.go:2127`).
    pub cpu_count: i64,
    /// `RAMTotalMB` — `json:"ram_total_mb",omitempty` (`config.go:2128`).
    pub ram_total_mb: i64,
    /// `RAMUsedMB` — `json:"ram_used_mb",omitempty` (`config.go:2129`).
    pub ram_used_mb: i64,
    /// `DiskTotalGB` — `json:"disk_total_gb",omitempty` (`config.go:2130`).
    pub disk_total_gb: f64,
    /// `DiskUsedGB` — `json:"disk_used_gb",omitempty` (`config.go:2131`).
    pub disk_used_gb: f64,
    /// `ContainerCount` — `json:"container_count",omitempty` (`config.go:2132`).
    pub container_count: i64,
    /// `RegionID` — `json:"region_id",omitempty` (`config.go:2133`).
    pub region_id: String,
    /// `NodeGroupID` — `json:"node_group_id",omitempty` (`config.go:2134`).
    pub node_group_id: String,
    /// `ClusterID` — `json:"cluster_id",omitempty` (`config.go:2135`).
    pub cluster_id: String,
    /// `CellID` — `json:"cell_id",omitempty` (`config.go:2136`).
    pub cell_id: String,
    /// `VirtTypes` — `json:"virt_types",omitempty` (`config.go:2137`).
    pub virt_types: Option<Vec<String>>,
    /// `StorageBackends` — `json:"storage_backends",omitempty` (`config.go:2142`).
    pub storage_backends: Option<Vec<String>>,
    /// `CreatedAt` — `json:"created_at",omitempty` (`config.go:2143`).
    pub created_at: String,
    /// `MaintenanceMode` — `json:"maintenance_mode",omitempty` (`config.go:2146`).
    pub maintenance_mode: bool,
    /// `MaintenanceSince` — `json:"maintenance_since",omitempty` (`config.go:2147`).
    pub maintenance_since: String,
    /// `Disabled` — `json:"disabled",omitempty` (`config.go:2151`).
    pub disabled: bool,
    /// `DisabledSince` — `json:"disabled_since",omitempty` (`config.go:2152`).
    pub disabled_since: String,
    /// `NoMigrateOut` — `json:"no_migrate_out",omitempty` (`config.go:2155`).
    pub no_migrate_out: bool,
    /// `MaxAllocRAMMB` — `json:"max_alloc_ram_mb",omitempty` (`config.go:2159`).
    pub max_alloc_ram_mb: i64,
    /// `MaxAllocVCPU` — `json:"max_alloc_vcpu",omitempty` (`config.go:2160`).
    pub max_alloc_vcpu: f64,
    /// `DefaultStoragePoolID` — `json:"default_storage_pool_id",omitempty` (`config.go:2163`).
    pub default_storage_pool_id: String,
    /// `TLSSkipVerify` — `json:"tls_skip_verify",omitempty` (`config.go:2166`).
    pub tls_skip_verify: bool,
    /// `AllowPrivateAddr` — `json:"allow_private_addr",omitempty` (`config.go:2169`).
    pub allow_private_addr: bool,
    /// `VPCHostStatus` — `json:"vpc_host_status",omitempty` (`config.go:2173`).
    pub vpc_host_status: Option<BTreeMap<String, VPCHostStatus>>,
}

impl Node {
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
        if !self.address.is_empty() {
            goenc::key(out, &mut first, "address");
            goenc::string(out, self.address.as_bytes());
        }
        if !self.public_host.is_empty() {
            goenc::key(out, &mut first, "public_host");
            goenc::string(out, self.public_host.as_bytes());
        }
        if !self.token.is_empty() {
            goenc::key(out, &mut first, "token");
            goenc::string(out, self.token.as_bytes());
        }
        if !self.install_key.is_empty() {
            goenc::key(out, &mut first, "install_key");
            goenc::string(out, self.install_key.as_bytes());
        }
        if !self.install_key_created_at.is_empty() {
            goenc::key(out, &mut first, "install_key_created_at");
            goenc::string(out, self.install_key_created_at.as_bytes());
        }
        if !self.install_key_ip.is_empty() {
            goenc::key(out, &mut first, "install_key_ip");
            goenc::string(out, self.install_key_ip.as_bytes());
        }
        goenc::key(out, &mut first, "status");
        goenc::string(out, self.status.as_bytes());
        if !self.last_seen.is_empty() {
            goenc::key(out, &mut first, "last_seen");
            goenc::string(out, self.last_seen.as_bytes());
        }
        if !self.version.is_empty() {
            goenc::key(out, &mut first, "version");
            goenc::string(out, self.version.as_bytes());
        }
        if !self.os_name.is_empty() {
            goenc::key(out, &mut first, "os_name");
            goenc::string(out, self.os_name.as_bytes());
        }
        if !self.kernel.is_empty() {
            goenc::key(out, &mut first, "kernel");
            goenc::string(out, self.kernel.as_bytes());
        }
        if !self.qemu_version.is_empty() {
            goenc::key(out, &mut first, "qemu_version");
            goenc::string(out, self.qemu_version.as_bytes());
        }
        if self.uptime_seconds != 0 {
            goenc::key(out, &mut first, "uptime_seconds");
            goenc::int(out, self.uptime_seconds);
        }
        if self.load1 != 0.0 {
            goenc::key(out, &mut first, "load1");
            goenc::float(out, self.load1)?;
        }
        if self.load5 != 0.0 {
            goenc::key(out, &mut first, "load5");
            goenc::float(out, self.load5)?;
        }
        if self.load15 != 0.0 {
            goenc::key(out, &mut first, "load15");
            goenc::float(out, self.load15)?;
        }
        if self.swap_total_mb != 0 {
            goenc::key(out, &mut first, "swap_total_mb");
            goenc::int(out, self.swap_total_mb);
        }
        if self.swap_used_mb != 0 {
            goenc::key(out, &mut first, "swap_used_mb");
            goenc::int(out, self.swap_used_mb);
        }
        if self.ksm_sharing_mb != 0 {
            goenc::key(out, &mut first, "ksm_sharing_mb");
            goenc::int(out, self.ksm_sharing_mb);
        }
        if self.io_await_ms != 0.0 {
            goenc::key(out, &mut first, "io_await_ms");
            goenc::float(out, self.io_await_ms)?;
        }
        if self.io_util_pct != 0.0 {
            goenc::key(out, &mut first, "io_util_pct");
            goenc::float(out, self.io_util_pct)?;
        }
        if self.rates_known {
            goenc::key(out, &mut first, "rates_known");
            goenc::bool_(out, self.rates_known);
        }
        if self.cpu_used_pct != 0.0 {
            goenc::key(out, &mut first, "cpu_used_pct");
            goenc::float(out, self.cpu_used_pct)?;
        }
        if self.net_rx_bps != 0 {
            goenc::key(out, &mut first, "net_rx_bps");
            goenc::int(out, self.net_rx_bps);
        }
        if self.net_tx_bps != 0 {
            goenc::key(out, &mut first, "net_tx_bps");
            goenc::int(out, self.net_tx_bps);
        }
        if self.disk_read_bps != 0 {
            goenc::key(out, &mut first, "disk_read_bps");
            goenc::int(out, self.disk_read_bps);
        }
        if self.disk_write_bps != 0 {
            goenc::key(out, &mut first, "disk_write_bps");
            goenc::int(out, self.disk_write_bps);
        }
        if self.cpu_count != 0 {
            goenc::key(out, &mut first, "cpu_count");
            goenc::int(out, self.cpu_count);
        }
        if self.ram_total_mb != 0 {
            goenc::key(out, &mut first, "ram_total_mb");
            goenc::int(out, self.ram_total_mb);
        }
        if self.ram_used_mb != 0 {
            goenc::key(out, &mut first, "ram_used_mb");
            goenc::int(out, self.ram_used_mb);
        }
        if self.disk_total_gb != 0.0 {
            goenc::key(out, &mut first, "disk_total_gb");
            goenc::float(out, self.disk_total_gb)?;
        }
        if self.disk_used_gb != 0.0 {
            goenc::key(out, &mut first, "disk_used_gb");
            goenc::float(out, self.disk_used_gb)?;
        }
        if self.container_count != 0 {
            goenc::key(out, &mut first, "container_count");
            goenc::int(out, self.container_count);
        }
        if !self.region_id.is_empty() {
            goenc::key(out, &mut first, "region_id");
            goenc::string(out, self.region_id.as_bytes());
        }
        if !self.node_group_id.is_empty() {
            goenc::key(out, &mut first, "node_group_id");
            goenc::string(out, self.node_group_id.as_bytes());
        }
        if !self.cluster_id.is_empty() {
            goenc::key(out, &mut first, "cluster_id");
            goenc::string(out, self.cluster_id.as_bytes());
        }
        if !self.cell_id.is_empty() {
            goenc::key(out, &mut first, "cell_id");
            goenc::string(out, self.cell_id.as_bytes());
        }
        if let Some(v) = self.virt_types.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "virt_types");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if let Some(v) = self.storage_backends.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "storage_backends");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        if self.maintenance_mode {
            goenc::key(out, &mut first, "maintenance_mode");
            goenc::bool_(out, self.maintenance_mode);
        }
        if !self.maintenance_since.is_empty() {
            goenc::key(out, &mut first, "maintenance_since");
            goenc::string(out, self.maintenance_since.as_bytes());
        }
        if self.disabled {
            goenc::key(out, &mut first, "disabled");
            goenc::bool_(out, self.disabled);
        }
        if !self.disabled_since.is_empty() {
            goenc::key(out, &mut first, "disabled_since");
            goenc::string(out, self.disabled_since.as_bytes());
        }
        if self.no_migrate_out {
            goenc::key(out, &mut first, "no_migrate_out");
            goenc::bool_(out, self.no_migrate_out);
        }
        if self.max_alloc_ram_mb != 0 {
            goenc::key(out, &mut first, "max_alloc_ram_mb");
            goenc::int(out, self.max_alloc_ram_mb);
        }
        if self.max_alloc_vcpu != 0.0 {
            goenc::key(out, &mut first, "max_alloc_vcpu");
            goenc::float(out, self.max_alloc_vcpu)?;
        }
        if !self.default_storage_pool_id.is_empty() {
            goenc::key(out, &mut first, "default_storage_pool_id");
            goenc::string(out, self.default_storage_pool_id.as_bytes());
        }
        if self.tls_skip_verify {
            goenc::key(out, &mut first, "tls_skip_verify");
            goenc::bool_(out, self.tls_skip_verify);
        }
        if self.allow_private_addr {
            goenc::key(out, &mut first, "allow_private_addr");
            goenc::bool_(out, self.allow_private_addr);
        }
        if let Some(v) = self.vpc_host_status.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "vpc_host_status");
            goenc::object(out, v, VPCHostStatus::write_json)?;
        }
        out.push(b'}');
        Ok(())
    }
}

/// `NodeGroup` as upstream declares it at `config.go:2183`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeGroup {
    /// `ID` — `json:"id"` (`config.go:2184`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2185`).
    pub name: String,
    /// `Description` — `json:"description",omitempty` (`config.go:2186`).
    pub description: String,
    /// `RegionID` — `json:"region_id",omitempty` (`config.go:2187`).
    pub region_id: String,
    /// `CreatedAt` — `json:"created_at",omitempty` (`config.go:2188`).
    pub created_at: String,
}

impl NodeGroup {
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
        if !self.description.is_empty() {
            goenc::key(out, &mut first, "description");
            goenc::string(out, self.description.as_bytes());
        }
        if !self.region_id.is_empty() {
            goenc::key(out, &mut first, "region_id");
            goenc::string(out, self.region_id.as_bytes());
        }
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `Cluster` as upstream declares it at `config.go:2194`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cluster {
    /// `ID` — `json:"id"` (`config.go:2195`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2196`).
    pub name: String,
    /// `Description` — `json:"description",omitempty` (`config.go:2197`).
    pub description: String,
    /// `RegionIDs` — `json:"region_ids",omitempty` (`config.go:2198`).
    pub region_ids: Option<Vec<String>>,
    /// `CreatedAt` — `json:"created_at",omitempty` (`config.go:2199`).
    pub created_at: String,
}

impl Cluster {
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
        if !self.description.is_empty() {
            goenc::key(out, &mut first, "description");
            goenc::string(out, self.description.as_bytes());
        }
        if let Some(v) = self.region_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "region_ids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `Cell` as upstream declares it at `config.go:2208`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    /// `ID` — `json:"id"` (`config.go:2209`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2210`).
    pub name: String,
    /// `Description` — `json:"description",omitempty` (`config.go:2211`).
    pub description: String,
    /// `CreatedAt` — `json:"created_at",omitempty` (`config.go:2212`).
    pub created_at: String,
}

impl Cell {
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
        if !self.description.is_empty() {
            goenc::key(out, &mut first, "description");
            goenc::string(out, self.description.as_bytes());
        }
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `Region` as upstream declares it at `config.go:2216`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Region {
    /// `ID` — `json:"id"` (`config.go:2217`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2218`).
    pub name: String,
    /// `Location` — `json:"location",omitempty` (`config.go:2219`).
    pub location: String,
    /// `Country` — `json:"country",omitempty` (`config.go:2222`).
    pub country: String,
    /// `CreatedAt` — `json:"created_at",omitempty` (`config.go:2223`).
    pub created_at: String,
    /// `MaxInstances` — `json:"max_instances",omitempty` (`config.go:2226`).
    pub max_instances: i64,
    /// `MaxRAMMB` — `json:"max_ram_mb",omitempty` (`config.go:2227`).
    pub max_ram_mb: i64,
    /// `MaxDiskGB` — `json:"max_disk_gb",omitempty` (`config.go:2228`).
    pub max_disk_gb: f64,
}

impl Region {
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
        if !self.location.is_empty() {
            goenc::key(out, &mut first, "location");
            goenc::string(out, self.location.as_bytes());
        }
        if !self.country.is_empty() {
            goenc::key(out, &mut first, "country");
            goenc::string(out, self.country.as_bytes());
        }
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        if self.max_instances != 0 {
            goenc::key(out, &mut first, "max_instances");
            goenc::int(out, self.max_instances);
        }
        if self.max_ram_mb != 0 {
            goenc::key(out, &mut first, "max_ram_mb");
            goenc::int(out, self.max_ram_mb);
        }
        if self.max_disk_gb != 0.0 {
            goenc::key(out, &mut first, "max_disk_gb");
            goenc::float(out, self.max_disk_gb)?;
        }
        out.push(b'}');
        Ok(())
    }
}

/// `PlacementGroup` as upstream declares it at `placement.go:14`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacementGroup {
    /// `ID` — `json:"id"` (`placement.go:15`).
    pub id: String,
    /// `Name` — `json:"name"` (`placement.go:16`).
    pub name: String,
    /// `Strategy` — `json:"strategy"` (`placement.go:17`).
    pub strategy: String,
    /// `Members` — `json:"members",omitempty` (`placement.go:18`).
    pub members: Option<Vec<String>>,
    /// `CreatedAt` — `json:"created_at",omitempty` (`placement.go:19`).
    pub created_at: String,
}

impl PlacementGroup {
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
        goenc::key(out, &mut first, "strategy");
        goenc::string(out, self.strategy.as_bytes());
        if let Some(v) = self.members.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "members");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `Flavor` as upstream declares it at `flavor.go:28`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flavor {
    /// `ID` — `json:"id"` (`flavor.go:29`).
    pub id: String,
    /// `Name` — `json:"name"` (`flavor.go:30`).
    pub name: String,
    /// `Category` — `json:"category"` (`flavor.go:31`).
    pub category: String,
    /// `VCPU` — `json:"vcpu"` (`flavor.go:32`).
    pub vcpu: f64,
    /// `MemoryMB` — `json:"memory_mb"` (`flavor.go:33`).
    pub memory_mb: i64,
    /// `DiskGB` — `json:"disk_gb"` (`flavor.go:34`).
    pub disk_gb: f64,
    /// `Description` — `json:"description",omitempty` (`flavor.go:35`).
    pub description: String,
    /// `Enabled` — `json:"enabled"` (`flavor.go:36`).
    pub enabled: bool,
    /// `CreatedAt` — `json:"created_at",omitempty` (`flavor.go:37`).
    pub created_at: String,
    /// `UpdatedAt` — `json:"updated_at",omitempty` (`flavor.go:38`).
    pub updated_at: String,
}

impl Flavor {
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
        goenc::key(out, &mut first, "category");
        goenc::string(out, self.category.as_bytes());
        goenc::key(out, &mut first, "vcpu");
        goenc::float(out, self.vcpu)?;
        goenc::key(out, &mut first, "memory_mb");
        goenc::int(out, self.memory_mb);
        goenc::key(out, &mut first, "disk_gb");
        goenc::float(out, self.disk_gb)?;
        if !self.description.is_empty() {
            goenc::key(out, &mut first, "description");
            goenc::string(out, self.description.as_bytes());
        }
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        if !self.updated_at.is_empty() {
            goenc::key(out, &mut first, "updated_at");
            goenc::string(out, self.updated_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `ISOFile` as upstream declares it at `config.go:2366`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ISOFile {
    /// `ID` — `json:"id"` (`config.go:2367`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2368`).
    pub name: String,
    /// `Path` — `json:"path",omitempty` (`config.go:2369`).
    pub path: String,
    /// `SizeBytes` — `json:"size_bytes",omitempty` (`config.go:2370`).
    pub size_bytes: i64,
    /// `OS` — `json:"os",omitempty` (`config.go:2371`).
    pub os: String,
    /// `CreatedAt` — `json:"created_at",omitempty` (`config.go:2372`).
    pub created_at: String,
}

impl ISOFile {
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
        if !self.path.is_empty() {
            goenc::key(out, &mut first, "path");
            goenc::string(out, self.path.as_bytes());
        }
        if self.size_bytes != 0 {
            goenc::key(out, &mut first, "size_bytes");
            goenc::int(out, self.size_bytes);
        }
        if !self.os.is_empty() {
            goenc::key(out, &mut first, "os");
            goenc::string(out, self.os.as_bytes());
        }
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `CustomKVMImage` as upstream declares it at `config.go:2880`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomKVMImage {
    /// `ID` — `json:"id"` (`config.go:2881`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2882`).
    pub name: String,
    /// `Description` — `json:"description"` (`config.go:2883`).
    pub description: String,
    /// `Distro` — `json:"distro"` (`config.go:2884`).
    pub distro: String,
    /// `Release` — `json:"release"` (`config.go:2885`).
    pub release: String,
    /// `Arch` — `json:"arch"` (`config.go:2886`).
    pub arch: String,
    /// `URL` — `json:"url"` (`config.go:2887`).
    pub url: String,
    /// `Provisioner` — `json:"provisioner"` (`config.go:2888`).
    pub provisioner: String,
    /// `SHA256` — `json:"sha256",omitempty` (`config.go:2889`).
    pub sha256: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:2890`).
    pub created_at: String,
    /// `LocalPath` — `json:"local_path",omitempty` (`config.go:2893`).
    pub local_path: String,
    /// `SizeBytes` — `json:"size_bytes",omitempty` (`config.go:2894`).
    pub size_bytes: i64,
}

impl CustomKVMImage {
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
        goenc::key(out, &mut first, "description");
        goenc::string(out, self.description.as_bytes());
        goenc::key(out, &mut first, "distro");
        goenc::string(out, self.distro.as_bytes());
        goenc::key(out, &mut first, "release");
        goenc::string(out, self.release.as_bytes());
        goenc::key(out, &mut first, "arch");
        goenc::string(out, self.arch.as_bytes());
        goenc::key(out, &mut first, "url");
        goenc::string(out, self.url.as_bytes());
        goenc::key(out, &mut first, "provisioner");
        goenc::string(out, self.provisioner.as_bytes());
        if !self.sha256.is_empty() {
            goenc::key(out, &mut first, "sha256");
            goenc::string(out, self.sha256.as_bytes());
        }
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        if !self.local_path.is_empty() {
            goenc::key(out, &mut first, "local_path");
            goenc::string(out, self.local_path.as_bytes());
        }
        if self.size_bytes != 0 {
            goenc::key(out, &mut first, "size_bytes");
            goenc::int(out, self.size_bytes);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `CustomLXCImage` as upstream declares it at `config.go:2898`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomLXCImage {
    /// `ID` — `json:"id"` (`config.go:2899`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2900`).
    pub name: String,
    /// `Description` — `json:"description"` (`config.go:2901`).
    pub description: String,
    /// `Distro` — `json:"distro"` (`config.go:2902`).
    pub distro: String,
    /// `Release` — `json:"release"` (`config.go:2903`).
    pub release: String,
    /// `Arch` — `json:"arch"` (`config.go:2904`).
    pub arch: String,
    /// `URL` — `json:"url"` (`config.go:2905`).
    pub url: String,
    /// `SHA256` — `json:"sha256",omitempty` (`config.go:2906`).
    pub sha256: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:2907`).
    pub created_at: String,
    /// `Local` — `json:"local",omitempty` (`config.go:2910`).
    pub local: bool,
    /// `LocalPath` — `json:"local_path",omitempty` (`config.go:2912`).
    pub local_path: String,
    /// `SizeBytes` — `json:"size_bytes",omitempty` (`config.go:2913`).
    pub size_bytes: i64,
}

impl CustomLXCImage {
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
        goenc::key(out, &mut first, "description");
        goenc::string(out, self.description.as_bytes());
        goenc::key(out, &mut first, "distro");
        goenc::string(out, self.distro.as_bytes());
        goenc::key(out, &mut first, "release");
        goenc::string(out, self.release.as_bytes());
        goenc::key(out, &mut first, "arch");
        goenc::string(out, self.arch.as_bytes());
        goenc::key(out, &mut first, "url");
        goenc::string(out, self.url.as_bytes());
        if !self.sha256.is_empty() {
            goenc::key(out, &mut first, "sha256");
            goenc::string(out, self.sha256.as_bytes());
        }
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        if self.local {
            goenc::key(out, &mut first, "local");
            goenc::bool_(out, self.local);
        }
        if !self.local_path.is_empty() {
            goenc::key(out, &mut first, "local_path");
            goenc::string(out, self.local_path.as_bytes());
        }
        if self.size_bytes != 0 {
            goenc::key(out, &mut first, "size_bytes");
            goenc::int(out, self.size_bytes);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `StoragePool` as upstream declares it at `config.go:1694`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoragePool {
    /// `ID` — `json:"id"` (`config.go:1695`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:1696`).
    pub name: String,
    /// `Path` — `json:"path"` (`config.go:1697`).
    pub path: String,
    /// `MountPoint` — `json:"mount_point",omitempty` (`config.go:1698`).
    pub mount_point: String,
    /// `ContentTypes` — `json:"content_types"` (`config.go:1699`).
    pub content_types: Option<Vec<String>>,
    /// `DefaultContents` — `json:"default_contents",omitempty` (`config.go:1700`).
    pub default_contents: Option<Vec<String>>,
    /// `Enabled` — `json:"enabled"` (`config.go:1701`).
    pub enabled: bool,
    /// `Backend` — `json:"backend",omitempty` (`config.go:1707`).
    pub backend: String,
    /// `Shared` — `json:"shared",omitempty` (`config.go:1709`).
    pub shared: bool,
    /// `WatermarkWarn` — `json:"watermark_warn",omitempty` (`config.go:1711`).
    pub watermark_warn: i64,
    /// `WatermarkCritical` — `json:"watermark_critical",omitempty` (`config.go:1713`).
    pub watermark_critical: i64,
    /// `Config` — `json:"config",omitempty` (`config.go:1717`).
    pub config: Option<BTreeMap<String, String>>,
}

impl StoragePool {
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
        goenc::key(out, &mut first, "path");
        goenc::string(out, self.path.as_bytes());
        if !self.mount_point.is_empty() {
            goenc::key(out, &mut first, "mount_point");
            goenc::string(out, self.mount_point.as_bytes());
        }
        goenc::key(out, &mut first, "content_types");
        match &self.content_types {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), goenc::item_string)?,
        }
        if let Some(v) = self.default_contents.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "default_contents");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        if !self.backend.is_empty() {
            goenc::key(out, &mut first, "backend");
            goenc::string(out, self.backend.as_bytes());
        }
        if self.shared {
            goenc::key(out, &mut first, "shared");
            goenc::bool_(out, self.shared);
        }
        if self.watermark_warn != 0 {
            goenc::key(out, &mut first, "watermark_warn");
            goenc::int(out, self.watermark_warn);
        }
        if self.watermark_critical != 0 {
            goenc::key(out, &mut first, "watermark_critical");
            goenc::int(out, self.watermark_critical);
        }
        if let Some(v) = self.config.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "config");
            goenc::object(out, v, goenc::item_string)?;
        }
        out.push(b'}');
        Ok(())
    }
}
