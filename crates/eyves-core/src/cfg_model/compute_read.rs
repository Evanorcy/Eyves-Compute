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

//! `compute.rs`'s structs on the read side. Split off because `container.rs` is already
//! 1,137 lines and nine more arms per field would put it past the review limit (RD-6).

use crate::cfg_model::{Cell, Cluster, CustomKVMImage, CustomLXCImage, Flavor, ISOFile, Node, NodeGroup, PlacementGroup, Region, StoragePool};
use crate::godecode::{Decode, Read};

/// `Node` as `encoding/json` *decodes* it (`config.go:2090`).
///
/// `KEYS` is 53 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for Node {
    const NAME: &'static str = "Node";
    const TYPE: &'static str = "config.Node";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "address",
        "public_host",
        "token",
        "install_key",
        "install_key_created_at",
        "install_key_ip",
        "status",
        "last_seen",
        "version",
        "os_name",
        "kernel",
        "qemu_version",
        "uptime_seconds",
        "load1",
        "load5",
        "load15",
        "swap_total_mb",
        "swap_used_mb",
        "ksm_sharing_mb",
        "io_await_ms",
        "io_util_pct",
        "rates_known",
        "cpu_used_pct",
        "net_rx_bps",
        "net_tx_bps",
        "disk_read_bps",
        "disk_write_bps",
        "cpu_count",
        "ram_total_mb",
        "ram_used_mb",
        "disk_total_gb",
        "disk_used_gb",
        "container_count",
        "region_id",
        "node_group_id",
        "cluster_id",
        "cell_id",
        "virt_types",
        "storage_backends",
        "created_at",
        "maintenance_mode",
        "maintenance_since",
        "disabled",
        "disabled_since",
        "no_migrate_out",
        "max_alloc_ram_mb",
        "max_alloc_vcpu",
        "default_storage_pool_id",
        "tls_skip_verify",
        "allow_private_addr",
        "vpc_host_status",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2091`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2092`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Address` — `json:"address"` (`config.go:2093`): `string`
            2 => d.string(&mut self.address, "string"),
            // `PublicHost` — `json:"public_host"` (`config.go:2097`): `string`
            3 => d.string(&mut self.public_host, "string"),
            // `Token` — `json:"token"` (`config.go:2098`): `string`
            4 => d.string(&mut self.token, "string"),
            // `InstallKey` — `json:"install_key"` (`config.go:2099`): `string`
            5 => d.string(&mut self.install_key, "string"),
            // `InstallKeyCreatedAt` — `json:"install_key_created_at"` (`config.go:2100`): `string`
            6 => d.string(&mut self.install_key_created_at, "string"),
            // `InstallKeyIP` — `json:"install_key_ip"` (`config.go:2101`): `string`
            7 => d.string(&mut self.install_key_ip, "string"),
            // `Status` — `json:"status"` (`config.go:2102`): `string`
            8 => d.string(&mut self.status, "string"),
            // `LastSeen` — `json:"last_seen"` (`config.go:2103`): `string`
            9 => d.string(&mut self.last_seen, "string"),
            // `Version` — `json:"version"` (`config.go:2104`): `string`
            10 => d.string(&mut self.version, "string"),
            // `OSName` — `json:"os_name"` (`config.go:2105`): `string`
            11 => d.string(&mut self.os_name, "string"),
            // `Kernel` — `json:"kernel"` (`config.go:2106`): `string`
            12 => d.string(&mut self.kernel, "string"),
            // `QEMUVersion` — `json:"qemu_version"` (`config.go:2107`): `string`
            13 => d.string(&mut self.qemu_version, "string"),
            // `UptimeSeconds` — `json:"uptime_seconds"` (`config.go:2108`): `int64`
            14 => d.int(&mut self.uptime_seconds, "int64"),
            // `Load1` — `json:"load1"` (`config.go:2109`): `float64`
            15 => d.float(&mut self.load1, "float64"),
            // `Load5` — `json:"load5"` (`config.go:2110`): `float64`
            16 => d.float(&mut self.load5, "float64"),
            // `Load15` — `json:"load15"` (`config.go:2111`): `float64`
            17 => d.float(&mut self.load15, "float64"),
            // `SwapTotalMB` — `json:"swap_total_mb"` (`config.go:2112`): `int64`
            18 => d.int(&mut self.swap_total_mb, "int64"),
            // `SwapUsedMB` — `json:"swap_used_mb"` (`config.go:2113`): `int64`
            19 => d.int(&mut self.swap_used_mb, "int64"),
            // `KSMSharingMB` — `json:"ksm_sharing_mb"` (`config.go:2114`): `int64`
            20 => d.int(&mut self.ksm_sharing_mb, "int64"),
            // `IOAwaitMS` — `json:"io_await_ms"` (`config.go:2115`): `float64`
            21 => d.float(&mut self.io_await_ms, "float64"),
            // `IOUtilPct` — `json:"io_util_pct"` (`config.go:2116`): `float64`
            22 => d.float(&mut self.io_util_pct, "float64"),
            // `RatesKnown` — `json:"rates_known"` (`config.go:2121`): `bool`
            23 => d.bool_(&mut self.rates_known, "bool"),
            // `CPUUsedPct` — `json:"cpu_used_pct"` (`config.go:2122`): `float64`
            24 => d.float(&mut self.cpu_used_pct, "float64"),
            // `NetRxBps` — `json:"net_rx_bps"` (`config.go:2123`): `int64`
            25 => d.int(&mut self.net_rx_bps, "int64"),
            // `NetTxBps` — `json:"net_tx_bps"` (`config.go:2124`): `int64`
            26 => d.int(&mut self.net_tx_bps, "int64"),
            // `DiskReadBps` — `json:"disk_read_bps"` (`config.go:2125`): `int64`
            27 => d.int(&mut self.disk_read_bps, "int64"),
            // `DiskWriteBps` — `json:"disk_write_bps"` (`config.go:2126`): `int64`
            28 => d.int(&mut self.disk_write_bps, "int64"),
            // `CPUCount` — `json:"cpu_count"` (`config.go:2127`): `int`
            29 => d.int(&mut self.cpu_count, "int"),
            // `RAMTotalMB` — `json:"ram_total_mb"` (`config.go:2128`): `int64`
            30 => d.int(&mut self.ram_total_mb, "int64"),
            // `RAMUsedMB` — `json:"ram_used_mb"` (`config.go:2129`): `int64`
            31 => d.int(&mut self.ram_used_mb, "int64"),
            // `DiskTotalGB` — `json:"disk_total_gb"` (`config.go:2130`): `float64`
            32 => d.float(&mut self.disk_total_gb, "float64"),
            // `DiskUsedGB` — `json:"disk_used_gb"` (`config.go:2131`): `float64`
            33 => d.float(&mut self.disk_used_gb, "float64"),
            // `ContainerCount` — `json:"container_count"` (`config.go:2132`): `int`
            34 => d.int(&mut self.container_count, "int"),
            // `RegionID` — `json:"region_id"` (`config.go:2133`): `string`
            35 => d.string(&mut self.region_id, "string"),
            // `NodeGroupID` — `json:"node_group_id"` (`config.go:2134`): `string`
            36 => d.string(&mut self.node_group_id, "string"),
            // `ClusterID` — `json:"cluster_id"` (`config.go:2135`): `string`
            37 => d.string(&mut self.cluster_id, "string"),
            // `CellID` — `json:"cell_id"` (`config.go:2136`): `string`
            38 => d.string(&mut self.cell_id, "string"),
            // `VirtTypes` — `json:"virt_types"` (`config.go:2137`): `[]string`
            39 => d.strings(&mut self.virt_types, "[]string"),
            // `StorageBackends` — `json:"storage_backends"` (`config.go:2142`): `[]string`
            40 => d.strings(&mut self.storage_backends, "[]string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2143`): `string`
            41 => d.string(&mut self.created_at, "string"),
            // `MaintenanceMode` — `json:"maintenance_mode"` (`config.go:2146`): `bool`
            42 => d.bool_(&mut self.maintenance_mode, "bool"),
            // `MaintenanceSince` — `json:"maintenance_since"` (`config.go:2147`): `string`
            43 => d.string(&mut self.maintenance_since, "string"),
            // `Disabled` — `json:"disabled"` (`config.go:2151`): `bool`
            44 => d.bool_(&mut self.disabled, "bool"),
            // `DisabledSince` — `json:"disabled_since"` (`config.go:2152`): `string`
            45 => d.string(&mut self.disabled_since, "string"),
            // `NoMigrateOut` — `json:"no_migrate_out"` (`config.go:2155`): `bool`
            46 => d.bool_(&mut self.no_migrate_out, "bool"),
            // `MaxAllocRAMMB` — `json:"max_alloc_ram_mb"` (`config.go:2159`): `int64`
            47 => d.int(&mut self.max_alloc_ram_mb, "int64"),
            // `MaxAllocVCPU` — `json:"max_alloc_vcpu"` (`config.go:2160`): `float64`
            48 => d.float(&mut self.max_alloc_vcpu, "float64"),
            // `DefaultStoragePoolID` — `json:"default_storage_pool_id"` (`config.go:2163`): `string`
            49 => d.string(&mut self.default_storage_pool_id, "string"),
            // `TLSSkipVerify` — `json:"tls_skip_verify"` (`config.go:2166`): `bool`
            50 => d.bool_(&mut self.tls_skip_verify, "bool"),
            // `AllowPrivateAddr` — `json:"allow_private_addr"` (`config.go:2169`): `bool`
            51 => d.bool_(&mut self.allow_private_addr, "bool"),
            // `VPCHostStatus` — `json:"vpc_host_status"` (`config.go:2173`): `map[string]VPCHostStatus`
            52 => d.map_struct(&mut self.vpc_host_status, "map[string]config.VPCHostStatus"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `NodeGroup` as `encoding/json` *decodes* it (`config.go:2183`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for NodeGroup {
    const NAME: &'static str = "NodeGroup";
    const TYPE: &'static str = "config.NodeGroup";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "description",
        "region_id",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2184`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2185`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Description` — `json:"description"` (`config.go:2186`): `string`
            2 => d.string(&mut self.description, "string"),
            // `RegionID` — `json:"region_id"` (`config.go:2187`): `string`
            3 => d.string(&mut self.region_id, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2188`): `string`
            4 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `Cluster` as `encoding/json` *decodes* it (`config.go:2194`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for Cluster {
    const NAME: &'static str = "Cluster";
    const TYPE: &'static str = "config.Cluster";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "description",
        "region_ids",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2195`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2196`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Description` — `json:"description"` (`config.go:2197`): `string`
            2 => d.string(&mut self.description, "string"),
            // `RegionIDs` — `json:"region_ids"` (`config.go:2198`): `[]string`
            3 => d.strings(&mut self.region_ids, "[]string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2199`): `string`
            4 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `Cell` as `encoding/json` *decodes* it (`config.go:2208`).
///
/// `KEYS` is 4 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for Cell {
    const NAME: &'static str = "Cell";
    const TYPE: &'static str = "config.Cell";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "description",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2209`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2210`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Description` — `json:"description"` (`config.go:2211`): `string`
            2 => d.string(&mut self.description, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2212`): `string`
            3 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `Region` as `encoding/json` *decodes* it (`config.go:2216`).
///
/// `KEYS` is 8 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for Region {
    const NAME: &'static str = "Region";
    const TYPE: &'static str = "config.Region";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "location",
        "country",
        "created_at",
        "max_instances",
        "max_ram_mb",
        "max_disk_gb",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2217`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2218`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Location` — `json:"location"` (`config.go:2219`): `string`
            2 => d.string(&mut self.location, "string"),
            // `Country` — `json:"country"` (`config.go:2222`): `string`
            3 => d.string(&mut self.country, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2223`): `string`
            4 => d.string(&mut self.created_at, "string"),
            // `MaxInstances` — `json:"max_instances"` (`config.go:2226`): `int`
            5 => d.int(&mut self.max_instances, "int"),
            // `MaxRAMMB` — `json:"max_ram_mb"` (`config.go:2227`): `int64`
            6 => d.int(&mut self.max_ram_mb, "int64"),
            // `MaxDiskGB` — `json:"max_disk_gb"` (`config.go:2228`): `float64`
            7 => d.float(&mut self.max_disk_gb, "float64"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `PlacementGroup` as `encoding/json` *decodes* it (`placement.go:14`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for PlacementGroup {
    const NAME: &'static str = "PlacementGroup";
    const TYPE: &'static str = "config.PlacementGroup";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "strategy",
        "members",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`placement.go:15`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`placement.go:16`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Strategy` — `json:"strategy"` (`placement.go:17`): `string`
            2 => d.string(&mut self.strategy, "string"),
            // `Members` — `json:"members"` (`placement.go:18`): `[]string`
            3 => d.strings(&mut self.members, "[]string"),
            // `CreatedAt` — `json:"created_at"` (`placement.go:19`): `string`
            4 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `Flavor` as `encoding/json` *decodes* it (`flavor.go:28`).
///
/// `KEYS` is 10 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for Flavor {
    const NAME: &'static str = "Flavor";
    const TYPE: &'static str = "config.Flavor";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "category",
        "vcpu",
        "memory_mb",
        "disk_gb",
        "description",
        "enabled",
        "created_at",
        "updated_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`flavor.go:29`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`flavor.go:30`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Category` — `json:"category"` (`flavor.go:31`): `string`
            2 => d.string(&mut self.category, "string"),
            // `VCPU` — `json:"vcpu"` (`flavor.go:32`): `float64`
            3 => d.float(&mut self.vcpu, "float64"),
            // `MemoryMB` — `json:"memory_mb"` (`flavor.go:33`): `int`
            4 => d.int(&mut self.memory_mb, "int"),
            // `DiskGB` — `json:"disk_gb"` (`flavor.go:34`): `float64`
            5 => d.float(&mut self.disk_gb, "float64"),
            // `Description` — `json:"description"` (`flavor.go:35`): `string`
            6 => d.string(&mut self.description, "string"),
            // `Enabled` — `json:"enabled"` (`flavor.go:36`): `bool`
            7 => d.bool_(&mut self.enabled, "bool"),
            // `CreatedAt` — `json:"created_at"` (`flavor.go:37`): `string`
            8 => d.string(&mut self.created_at, "string"),
            // `UpdatedAt` — `json:"updated_at"` (`flavor.go:38`): `string`
            9 => d.string(&mut self.updated_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `ISOFile` as `encoding/json` *decodes* it (`config.go:2366`).
///
/// `KEYS` is 6 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for ISOFile {
    const NAME: &'static str = "ISOFile";
    const TYPE: &'static str = "config.ISOFile";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "path",
        "size_bytes",
        "os",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2367`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2368`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Path` — `json:"path"` (`config.go:2369`): `string`
            2 => d.string(&mut self.path, "string"),
            // `SizeBytes` — `json:"size_bytes"` (`config.go:2370`): `int64`
            3 => d.int(&mut self.size_bytes, "int64"),
            // `OS` — `json:"os"` (`config.go:2371`): `string`
            4 => d.string(&mut self.os, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2372`): `string`
            5 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `CustomKVMImage` as `encoding/json` *decodes* it (`config.go:2880`).
///
/// `KEYS` is 12 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for CustomKVMImage {
    const NAME: &'static str = "CustomKVMImage";
    const TYPE: &'static str = "config.CustomKVMImage";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "description",
        "distro",
        "release",
        "arch",
        "url",
        "provisioner",
        "sha256",
        "created_at",
        "local_path",
        "size_bytes",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2881`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2882`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Description` — `json:"description"` (`config.go:2883`): `string`
            2 => d.string(&mut self.description, "string"),
            // `Distro` — `json:"distro"` (`config.go:2884`): `string`
            3 => d.string(&mut self.distro, "string"),
            // `Release` — `json:"release"` (`config.go:2885`): `string`
            4 => d.string(&mut self.release, "string"),
            // `Arch` — `json:"arch"` (`config.go:2886`): `string`
            5 => d.string(&mut self.arch, "string"),
            // `URL` — `json:"url"` (`config.go:2887`): `string`
            6 => d.string(&mut self.url, "string"),
            // `Provisioner` — `json:"provisioner"` (`config.go:2888`): `string`
            7 => d.string(&mut self.provisioner, "string"),
            // `SHA256` — `json:"sha256"` (`config.go:2889`): `string`
            8 => d.string(&mut self.sha256, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2890`): `string`
            9 => d.string(&mut self.created_at, "string"),
            // `LocalPath` — `json:"local_path"` (`config.go:2893`): `string`
            10 => d.string(&mut self.local_path, "string"),
            // `SizeBytes` — `json:"size_bytes"` (`config.go:2894`): `int64`
            11 => d.int(&mut self.size_bytes, "int64"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `CustomLXCImage` as `encoding/json` *decodes* it (`config.go:2898`).
///
/// `KEYS` is 12 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for CustomLXCImage {
    const NAME: &'static str = "CustomLXCImage";
    const TYPE: &'static str = "config.CustomLXCImage";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "description",
        "distro",
        "release",
        "arch",
        "url",
        "sha256",
        "created_at",
        "local",
        "local_path",
        "size_bytes",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2899`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2900`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Description` — `json:"description"` (`config.go:2901`): `string`
            2 => d.string(&mut self.description, "string"),
            // `Distro` — `json:"distro"` (`config.go:2902`): `string`
            3 => d.string(&mut self.distro, "string"),
            // `Release` — `json:"release"` (`config.go:2903`): `string`
            4 => d.string(&mut self.release, "string"),
            // `Arch` — `json:"arch"` (`config.go:2904`): `string`
            5 => d.string(&mut self.arch, "string"),
            // `URL` — `json:"url"` (`config.go:2905`): `string`
            6 => d.string(&mut self.url, "string"),
            // `SHA256` — `json:"sha256"` (`config.go:2906`): `string`
            7 => d.string(&mut self.sha256, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2907`): `string`
            8 => d.string(&mut self.created_at, "string"),
            // `Local` — `json:"local"` (`config.go:2910`): `bool`
            9 => d.bool_(&mut self.local, "bool"),
            // `LocalPath` — `json:"local_path"` (`config.go:2912`): `string`
            10 => d.string(&mut self.local_path, "string"),
            // `SizeBytes` — `json:"size_bytes"` (`config.go:2913`): `int64`
            11 => d.int(&mut self.size_bytes, "int64"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `StoragePool` as `encoding/json` *decodes* it (`config.go:1694`).
///
/// `KEYS` is 12 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for StoragePool {
    const NAME: &'static str = "StoragePool";
    const TYPE: &'static str = "config.StoragePool";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "path",
        "mount_point",
        "content_types",
        "default_contents",
        "enabled",
        "backend",
        "shared",
        "watermark_warn",
        "watermark_critical",
        "config",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:1695`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:1696`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Path` — `json:"path"` (`config.go:1697`): `string`
            2 => d.string(&mut self.path, "string"),
            // `MountPoint` — `json:"mount_point"` (`config.go:1698`): `string`
            3 => d.string(&mut self.mount_point, "string"),
            // `ContentTypes` — `json:"content_types"` (`config.go:1699`): `[]string`
            4 => d.strings(&mut self.content_types, "[]string"),
            // `DefaultContents` — `json:"default_contents"` (`config.go:1700`): `[]string`
            5 => d.strings(&mut self.default_contents, "[]string"),
            // `Enabled` — `json:"enabled"` (`config.go:1701`): `bool`
            6 => d.bool_(&mut self.enabled, "bool"),
            // `Backend` — `json:"backend"` (`config.go:1707`): `string`
            7 => d.string(&mut self.backend, "string"),
            // `Shared` — `json:"shared"` (`config.go:1709`): `bool`
            8 => d.bool_(&mut self.shared, "bool"),
            // `WatermarkWarn` — `json:"watermark_warn"` (`config.go:1711`): `int`
            9 => d.int(&mut self.watermark_warn, "int"),
            // `WatermarkCritical` — `json:"watermark_critical"` (`config.go:1713`): `int`
            10 => d.int(&mut self.watermark_critical, "int"),
            // `Config` — `json:"config"` (`config.go:1717`): `map[string]string`
            11 => d.map_string(&mut self.config, "map[string]string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}
