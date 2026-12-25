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

use super::compute::*;

/// `Node` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_node(value: &Node, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Address" => fingerprint(&value.address),
        "PublicHost" => fingerprint(&value.public_host),
        "Token" => fingerprint(&value.token),
        "InstallKey" => fingerprint(&value.install_key),
        "InstallKeyCreatedAt" => fingerprint(&value.install_key_created_at),
        "InstallKeyIP" => fingerprint(&value.install_key_ip),
        "Status" => fingerprint(&value.status),
        "LastSeen" => fingerprint(&value.last_seen),
        "Version" => fingerprint(&value.version),
        "OSName" => fingerprint(&value.os_name),
        "Kernel" => fingerprint(&value.kernel),
        "QEMUVersion" => fingerprint(&value.qemu_version),
        "UptimeSeconds" => fingerprint(&value.uptime_seconds),
        "Load1" => fingerprint(&value.load1),
        "Load5" => fingerprint(&value.load5),
        "Load15" => fingerprint(&value.load15),
        "SwapTotalMB" => fingerprint(&value.swap_total_mb),
        "SwapUsedMB" => fingerprint(&value.swap_used_mb),
        "KSMSharingMB" => fingerprint(&value.ksm_sharing_mb),
        "IOAwaitMS" => fingerprint(&value.io_await_ms),
        "IOUtilPct" => fingerprint(&value.io_util_pct),
        "RatesKnown" => fingerprint(&value.rates_known),
        "CPUUsedPct" => fingerprint(&value.cpu_used_pct),
        "NetRxBps" => fingerprint(&value.net_rx_bps),
        "NetTxBps" => fingerprint(&value.net_tx_bps),
        "DiskReadBps" => fingerprint(&value.disk_read_bps),
        "DiskWriteBps" => fingerprint(&value.disk_write_bps),
        "CPUCount" => fingerprint(&value.cpu_count),
        "RAMTotalMB" => fingerprint(&value.ram_total_mb),
        "RAMUsedMB" => fingerprint(&value.ram_used_mb),
        "DiskTotalGB" => fingerprint(&value.disk_total_gb),
        "DiskUsedGB" => fingerprint(&value.disk_used_gb),
        "ContainerCount" => fingerprint(&value.container_count),
        "RegionID" => fingerprint(&value.region_id),
        "NodeGroupID" => fingerprint(&value.node_group_id),
        "ClusterID" => fingerprint(&value.cluster_id),
        "CellID" => fingerprint(&value.cell_id),
        "VirtTypes" => fingerprint(&value.virt_types),
        "StorageBackends" => fingerprint(&value.storage_backends),
        "CreatedAt" => fingerprint(&value.created_at),
        "MaintenanceMode" => fingerprint(&value.maintenance_mode),
        "MaintenanceSince" => fingerprint(&value.maintenance_since),
        "Disabled" => fingerprint(&value.disabled),
        "DisabledSince" => fingerprint(&value.disabled_since),
        "NoMigrateOut" => fingerprint(&value.no_migrate_out),
        "MaxAllocRAMMB" => fingerprint(&value.max_alloc_ram_mb),
        "MaxAllocVCPU" => fingerprint(&value.max_alloc_vcpu),
        "DefaultStoragePoolID" => fingerprint(&value.default_storage_pool_id),
        "TLSSkipVerify" => fingerprint(&value.tls_skip_verify),
        "AllowPrivateAddr" => fingerprint(&value.allow_private_addr),
        "VPCHostStatus" => fingerprint(&value.vpc_host_status),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `NodeGroup` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_node_group(value: &NodeGroup, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Description" => fingerprint(&value.description),
        "RegionID" => fingerprint(&value.region_id),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `Cluster` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_cluster(value: &Cluster, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Description" => fingerprint(&value.description),
        "RegionIDs" => fingerprint(&value.region_ids),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `Cell` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_cell(value: &Cell, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Description" => fingerprint(&value.description),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `Region` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_region(value: &Region, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Location" => fingerprint(&value.location),
        "Country" => fingerprint(&value.country),
        "CreatedAt" => fingerprint(&value.created_at),
        "MaxInstances" => fingerprint(&value.max_instances),
        "MaxRAMMB" => fingerprint(&value.max_ram_mb),
        "MaxDiskGB" => fingerprint(&value.max_disk_gb),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `PlacementGroup` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_placement_group(value: &PlacementGroup, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Strategy" => fingerprint(&value.strategy),
        "Members" => fingerprint(&value.members),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `Flavor` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_flavor(value: &Flavor, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Category" => fingerprint(&value.category),
        "VCPU" => fingerprint(&value.vcpu),
        "MemoryMB" => fingerprint(&value.memory_mb),
        "DiskGB" => fingerprint(&value.disk_gb),
        "Description" => fingerprint(&value.description),
        "Enabled" => fingerprint(&value.enabled),
        "CreatedAt" => fingerprint(&value.created_at),
        "UpdatedAt" => fingerprint(&value.updated_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `ISOFile` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_iso_file(value: &ISOFile, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Path" => fingerprint(&value.path),
        "SizeBytes" => fingerprint(&value.size_bytes),
        "OS" => fingerprint(&value.os),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `CustomKVMImage` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_custom_kvm_image(value: &CustomKVMImage, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Description" => fingerprint(&value.description),
        "Distro" => fingerprint(&value.distro),
        "Release" => fingerprint(&value.release),
        "Arch" => fingerprint(&value.arch),
        "URL" => fingerprint(&value.url),
        "Provisioner" => fingerprint(&value.provisioner),
        "SHA256" => fingerprint(&value.sha256),
        "CreatedAt" => fingerprint(&value.created_at),
        "LocalPath" => fingerprint(&value.local_path),
        "SizeBytes" => fingerprint(&value.size_bytes),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `CustomLXCImage` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_custom_lxc_image(value: &CustomLXCImage, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Description" => fingerprint(&value.description),
        "Distro" => fingerprint(&value.distro),
        "Release" => fingerprint(&value.release),
        "Arch" => fingerprint(&value.arch),
        "URL" => fingerprint(&value.url),
        "SHA256" => fingerprint(&value.sha256),
        "CreatedAt" => fingerprint(&value.created_at),
        "Local" => fingerprint(&value.local),
        "LocalPath" => fingerprint(&value.local_path),
        "SizeBytes" => fingerprint(&value.size_bytes),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `StoragePool` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_storage_pool(value: &StoragePool, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Path" => fingerprint(&value.path),
        "MountPoint" => fingerprint(&value.mount_point),
        "ContentTypes" => fingerprint(&value.content_types),
        "DefaultContents" => fingerprint(&value.default_contents),
        "Enabled" => fingerprint(&value.enabled),
        "Backend" => fingerprint(&value.backend),
        "Shared" => fingerprint(&value.shared),
        "WatermarkWarn" => fingerprint(&value.watermark_warn),
        "WatermarkCritical" => fingerprint(&value.watermark_critical),
        "Config" => fingerprint(&value.config),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `(struct, op, path)` for this group's structs — the three input columns of
/// `cfg_fingerprint.csv`. `None` means this tree has no builder for that pair, which is a
/// generator bug rather than a Go divergence.
pub fn project(name: &str, op: &str, path: &str) -> Option<String> {
    match name {
        "Node" => match op {
            "zero" => fp_project_node(&Node::default(), path),
            "empty" => fp_project_node(&empty_node(), path),
            "full" => fp_project_node(&full_node(), path),
            "omit" => fp_project_node(&omit_node(), path),
            "lit" => fp_project_node(&lit_node(), path),
            _ => None,
        },
        "NodeGroup" => match op {
            "zero" => fp_project_node_group(&NodeGroup::default(), path),
            "empty" => fp_project_node_group(&empty_node_group(), path),
            "full" => fp_project_node_group(&full_node_group(), path),
            "omit" => fp_project_node_group(&omit_node_group(), path),
            "lit" => fp_project_node_group(&lit_node_group(), path),
            _ => None,
        },
        "Cluster" => match op {
            "zero" => fp_project_cluster(&Cluster::default(), path),
            "empty" => fp_project_cluster(&empty_cluster(), path),
            "full" => fp_project_cluster(&full_cluster(), path),
            "omit" => fp_project_cluster(&omit_cluster(), path),
            "lit" => fp_project_cluster(&lit_cluster(), path),
            _ => None,
        },
        "Cell" => match op {
            "zero" => fp_project_cell(&Cell::default(), path),
            "empty" => fp_project_cell(&empty_cell(), path),
            "full" => fp_project_cell(&full_cell(), path),
            "omit" => fp_project_cell(&omit_cell(), path),
            "lit" => fp_project_cell(&lit_cell(), path),
            _ => None,
        },
        "Region" => match op {
            "zero" => fp_project_region(&Region::default(), path),
            "empty" => fp_project_region(&empty_region(), path),
            "full" => fp_project_region(&full_region(), path),
            "omit" => fp_project_region(&omit_region(), path),
            "lit" => fp_project_region(&lit_region(), path),
            _ => None,
        },
        "PlacementGroup" => match op {
            "zero" => fp_project_placement_group(&PlacementGroup::default(), path),
            "empty" => fp_project_placement_group(&empty_placement_group(), path),
            "full" => fp_project_placement_group(&full_placement_group(), path),
            "omit" => fp_project_placement_group(&omit_placement_group(), path),
            "lit" => fp_project_placement_group(&lit_placement_group(), path),
            _ => None,
        },
        "Flavor" => match op {
            "zero" => fp_project_flavor(&Flavor::default(), path),
            "empty" => fp_project_flavor(&empty_flavor(), path),
            "full" => fp_project_flavor(&full_flavor(), path),
            "omit" => fp_project_flavor(&omit_flavor(), path),
            "lit" => fp_project_flavor(&lit_flavor(), path),
            _ => None,
        },
        "ISOFile" => match op {
            "zero" => fp_project_iso_file(&ISOFile::default(), path),
            "empty" => fp_project_iso_file(&empty_iso_file(), path),
            "full" => fp_project_iso_file(&full_iso_file(), path),
            "omit" => fp_project_iso_file(&omit_iso_file(), path),
            "lit" => fp_project_iso_file(&lit_iso_file(), path),
            _ => None,
        },
        "CustomKVMImage" => match op {
            "zero" => fp_project_custom_kvm_image(&CustomKVMImage::default(), path),
            "empty" => fp_project_custom_kvm_image(&empty_custom_kvm_image(), path),
            "full" => fp_project_custom_kvm_image(&full_custom_kvm_image(), path),
            "omit" => fp_project_custom_kvm_image(&omit_custom_kvm_image(), path),
            "lit" => fp_project_custom_kvm_image(&lit_custom_kvm_image(), path),
            _ => None,
        },
        "CustomLXCImage" => match op {
            "zero" => fp_project_custom_lxc_image(&CustomLXCImage::default(), path),
            "empty" => fp_project_custom_lxc_image(&empty_custom_lxc_image(), path),
            "full" => fp_project_custom_lxc_image(&full_custom_lxc_image(), path),
            "omit" => fp_project_custom_lxc_image(&omit_custom_lxc_image(), path),
            "lit" => fp_project_custom_lxc_image(&lit_custom_lxc_image(), path),
            _ => None,
        },
        "StoragePool" => match op {
            "zero" => fp_project_storage_pool(&StoragePool::default(), path),
            "empty" => fp_project_storage_pool(&empty_storage_pool(), path),
            "full" => fp_project_storage_pool(&full_storage_pool(), path),
            "omit" => fp_project_storage_pool(&omit_storage_pool(), path),
            "lit" => fp_project_storage_pool(&lit_storage_pool(), path),
            _ => None,
        },
        _ => None,
    }
}
