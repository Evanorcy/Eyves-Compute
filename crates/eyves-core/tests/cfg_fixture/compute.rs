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

//! `compute.rs`'s structs in every shape that needs a named constructor.

use eyves_core::cfg_model::*;

use std::collections::BTreeMap;

/// `Node` as `cfg_model.csv`'s `empty` row describes it (`config.go:2090`).
pub fn empty_node() -> Node {
    Node {
        virt_types: Some(Vec::new()),
        storage_backends: Some(Vec::new()),
        vpc_host_status: Some(BTreeMap::new()),
        ..Default::default()
    }
}

/// `Node` as `cfg_model.csv`'s `full` row describes it (`config.go:2090`).
pub fn full_node() -> Node {
    Node {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        public_host: "public_host\x7f\x01<>&\"\\\té\n".to_string(),
        token: "token\x7f\x01<>&\"\\\té\n".to_string(),
        install_key: "install_key\x7f\x01<>&\"\\\té\n".to_string(),
        install_key_created_at: "install_key_created_at\x7f\x01<>&\"\\\té\n".to_string(),
        install_key_ip: "install_key_ip\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        last_seen: "last_seen\x7f\x01<>&\"\\\té\n".to_string(),
        version: "version\x7f\x01<>&\"\\\té\n".to_string(),
        os_name: "os_name\x7f\x01<>&\"\\\té\n".to_string(),
        kernel: "kernel\x7f\x01<>&\"\\\té\n".to_string(),
        qemu_version: "qemu_version\x7f\x01<>&\"\\\té\n".to_string(),
        uptime_seconds: 21,
        load1: 1e21,
        load5: 1.5,
        load15: -1.25,
        swap_total_mb: 25,
        swap_used_mb: -20,
        ksm_sharing_mb: 27,
        io_await_ms: -1.25,
        io_util_pct: -0.0,
        rates_known: false,
        cpu_used_pct: 1.5,
        net_rx_bps: 32,
        net_tx_bps: 33,
        disk_read_bps: -28,
        disk_write_bps: 35,
        cpu_count: 36,
        ram_total_mb: 37,
        ram_used_mb: -32,
        disk_total_gb: 1.5,
        disk_used_gb: -1.25,
        container_count: 41,
        region_id: "region_id\x7f\x01<>&\"\\\té\n".to_string(),
        node_group_id: "node_group_id\x7f\x01<>&\"\\\té\n".to_string(),
        cluster_id: "cluster_id\x7f\x01<>&\"\\\té\n".to_string(),
        cell_id: "cell_id\x7f\x01<>&\"\\\té\n".to_string(),
        virt_types: Some(vec!["virt_types\x7f\x01<>&\"\\\té\n".to_string(), "virt_types2\x7f\x01<>&\"\\\té\n".to_string(), "virt_types3\x7f\x01<>&\"\\\té\n".to_string()]),
        storage_backends: Some(vec!["storage_backends\x7f\x01<>&\"\\\té\n".to_string(), "storage_backends2\x7f\x01<>&\"\\\té\n".to_string(), "storage_backends3\x7f\x01<>&\"\\\té\n".to_string()]),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        maintenance_mode: true,
        maintenance_since: "maintenance_since\x7f\x01<>&\"\\\té\n".to_string(),
        disabled: false,
        disabled_since: "disabled_since\x7f\x01<>&\"\\\té\n".to_string(),
        no_migrate_out: true,
        max_alloc_ram_mb: -48,
        max_alloc_vcpu: 1.5,
        default_storage_pool_id: "default_storage_pool_id\x7f\x01<>&\"\\\té\n".to_string(),
        tls_skip_verify: false,
        allow_private_addr: true,
        vpc_host_status: Some(BTreeMap::from([("a".to_string(), super::network::full_vpc_host_status()), ("Z".to_string(), super::network::full_vpc_host_status()), ("<b>".to_string(), super::network::full_vpc_host_status())])),
        ..Default::default()
    }
}

/// `Node` as `cfg_model.csv`'s `omit` row describes it (`config.go:2090`).
pub fn omit_node() -> Node {
    Node {
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        public_host: "public_host\x7f\x01<>&\"\\\té\n".to_string(),
        token: "token\x7f\x01<>&\"\\\té\n".to_string(),
        install_key: "install_key\x7f\x01<>&\"\\\té\n".to_string(),
        install_key_created_at: "install_key_created_at\x7f\x01<>&\"\\\té\n".to_string(),
        install_key_ip: "install_key_ip\x7f\x01<>&\"\\\té\n".to_string(),
        last_seen: "last_seen\x7f\x01<>&\"\\\té\n".to_string(),
        version: "version\x7f\x01<>&\"\\\té\n".to_string(),
        os_name: "os_name\x7f\x01<>&\"\\\té\n".to_string(),
        kernel: "kernel\x7f\x01<>&\"\\\té\n".to_string(),
        qemu_version: "qemu_version\x7f\x01<>&\"\\\té\n".to_string(),
        uptime_seconds: 21,
        load1: 1e21,
        load5: 1.5,
        load15: -1.25,
        swap_total_mb: 25,
        swap_used_mb: -20,
        ksm_sharing_mb: 27,
        io_await_ms: -1.25,
        io_util_pct: -0.0,
        rates_known: false,
        cpu_used_pct: 1.5,
        net_rx_bps: 32,
        net_tx_bps: 33,
        disk_read_bps: -28,
        disk_write_bps: 35,
        cpu_count: 36,
        ram_total_mb: 37,
        ram_used_mb: -32,
        disk_total_gb: 1.5,
        disk_used_gb: -1.25,
        container_count: 41,
        region_id: "region_id\x7f\x01<>&\"\\\té\n".to_string(),
        node_group_id: "node_group_id\x7f\x01<>&\"\\\té\n".to_string(),
        cluster_id: "cluster_id\x7f\x01<>&\"\\\té\n".to_string(),
        cell_id: "cell_id\x7f\x01<>&\"\\\té\n".to_string(),
        virt_types: Some(vec!["virt_types\x7f\x01<>&\"\\\té\n".to_string(), "virt_types2\x7f\x01<>&\"\\\té\n".to_string(), "virt_types3\x7f\x01<>&\"\\\té\n".to_string()]),
        storage_backends: Some(vec!["storage_backends\x7f\x01<>&\"\\\té\n".to_string(), "storage_backends2\x7f\x01<>&\"\\\té\n".to_string(), "storage_backends3\x7f\x01<>&\"\\\té\n".to_string()]),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        maintenance_mode: true,
        maintenance_since: "maintenance_since\x7f\x01<>&\"\\\té\n".to_string(),
        disabled: false,
        disabled_since: "disabled_since\x7f\x01<>&\"\\\té\n".to_string(),
        no_migrate_out: true,
        max_alloc_ram_mb: -48,
        max_alloc_vcpu: 1.5,
        default_storage_pool_id: "default_storage_pool_id\x7f\x01<>&\"\\\té\n".to_string(),
        tls_skip_verify: false,
        allow_private_addr: true,
        vpc_host_status: Some(BTreeMap::from([("a".to_string(), super::network::full_vpc_host_status()), ("Z".to_string(), super::network::full_vpc_host_status()), ("<b>".to_string(), super::network::full_vpc_host_status())])),
        ..Default::default()
    }
}

/// `Node` as `cfg_model.csv`'s `lit` row describes it (`config.go:2090`).
pub fn lit_node() -> Node {
    Node {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        public_host: "public_host\x7f\x01<>&\"\\\té\n".to_string(),
        token: "token\x7f\x01<>&\"\\\té\n".to_string(),
        install_key: "install_key\x7f\x01<>&\"\\\té\n".to_string(),
        install_key_created_at: "install_key_created_at\x7f\x01<>&\"\\\té\n".to_string(),
        install_key_ip: "install_key_ip\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        last_seen: "last_seen\x7f\x01<>&\"\\\té\n".to_string(),
        version: "version\x7f\x01<>&\"\\\té\n".to_string(),
        os_name: "os_name\x7f\x01<>&\"\\\té\n".to_string(),
        kernel: "kernel\x7f\x01<>&\"\\\té\n".to_string(),
        qemu_version: "qemu_version\x7f\x01<>&\"\\\té\n".to_string(),
        uptime_seconds: 21,
        load1: 1e21,
        load5: 1.5,
        load15: -1.25,
        swap_total_mb: 25,
        swap_used_mb: -20,
        ksm_sharing_mb: 27,
        io_await_ms: -1.25,
        io_util_pct: -0.0,
        rates_known: false,
        cpu_used_pct: 1.5,
        net_rx_bps: 32,
        net_tx_bps: 33,
        disk_read_bps: -28,
        disk_write_bps: 35,
        cpu_count: 36,
        ram_total_mb: 37,
        ram_used_mb: -32,
        disk_total_gb: 1.5,
        disk_used_gb: -1.25,
        container_count: 41,
        region_id: "region_id\x7f\x01<>&\"\\\té\n".to_string(),
        node_group_id: "node_group_id\x7f\x01<>&\"\\\té\n".to_string(),
        cluster_id: "cluster_id\x7f\x01<>&\"\\\té\n".to_string(),
        cell_id: "cell_id\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        maintenance_mode: true,
        maintenance_since: "maintenance_since\x7f\x01<>&\"\\\té\n".to_string(),
        disabled: false,
        disabled_since: "disabled_since\x7f\x01<>&\"\\\té\n".to_string(),
        no_migrate_out: true,
        max_alloc_ram_mb: -48,
        max_alloc_vcpu: 1.5,
        default_storage_pool_id: "default_storage_pool_id\x7f\x01<>&\"\\\té\n".to_string(),
        tls_skip_verify: false,
        allow_private_addr: true,
        ..Default::default()
    }
}

/// `NodeGroup` as `cfg_model.csv`'s `empty` row describes it (`config.go:2183`).
pub fn empty_node_group() -> NodeGroup {
    NodeGroup::default()
}

/// `NodeGroup` as `cfg_model.csv`'s `full` row describes it (`config.go:2183`).
pub fn full_node_group() -> NodeGroup {
    NodeGroup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        region_id: "region_id\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `NodeGroup` as `cfg_model.csv`'s `omit` row describes it (`config.go:2183`).
pub fn omit_node_group() -> NodeGroup {
    NodeGroup {
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        region_id: "region_id\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `NodeGroup` as `cfg_model.csv`'s `lit` row describes it (`config.go:2183`).
pub fn lit_node_group() -> NodeGroup {
    NodeGroup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        region_id: "region_id\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Cluster` as `cfg_model.csv`'s `empty` row describes it (`config.go:2194`).
pub fn empty_cluster() -> Cluster {
    Cluster {
        region_ids: Some(Vec::new()),
        ..Default::default()
    }
}

/// `Cluster` as `cfg_model.csv`'s `full` row describes it (`config.go:2194`).
pub fn full_cluster() -> Cluster {
    Cluster {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        region_ids: Some(vec!["region_ids\x7f\x01<>&\"\\\té\n".to_string(), "region_ids2\x7f\x01<>&\"\\\té\n".to_string(), "region_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Cluster` as `cfg_model.csv`'s `omit` row describes it (`config.go:2194`).
pub fn omit_cluster() -> Cluster {
    Cluster {
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        region_ids: Some(vec!["region_ids\x7f\x01<>&\"\\\té\n".to_string(), "region_ids2\x7f\x01<>&\"\\\té\n".to_string(), "region_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Cluster` as `cfg_model.csv`'s `lit` row describes it (`config.go:2194`).
pub fn lit_cluster() -> Cluster {
    Cluster {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Cell` as `cfg_model.csv`'s `empty` row describes it (`config.go:2208`).
pub fn empty_cell() -> Cell {
    Cell::default()
}

/// `Cell` as `cfg_model.csv`'s `full` row describes it (`config.go:2208`).
pub fn full_cell() -> Cell {
    Cell {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Cell` as `cfg_model.csv`'s `omit` row describes it (`config.go:2208`).
pub fn omit_cell() -> Cell {
    Cell {
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Cell` as `cfg_model.csv`'s `lit` row describes it (`config.go:2208`).
pub fn lit_cell() -> Cell {
    Cell {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Region` as `cfg_model.csv`'s `empty` row describes it (`config.go:2216`).
pub fn empty_region() -> Region {
    Region::default()
}

/// `Region` as `cfg_model.csv`'s `full` row describes it (`config.go:2216`).
pub fn full_region() -> Region {
    Region {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        location: "location\x7f\x01<>&\"\\\té\n".to_string(),
        country: "country\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        max_instances: 12,
        max_ram_mb: 13,
        max_disk_gb: 1e21,
        ..Default::default()
    }
}

/// `Region` as `cfg_model.csv`'s `omit` row describes it (`config.go:2216`).
pub fn omit_region() -> Region {
    Region {
        location: "location\x7f\x01<>&\"\\\té\n".to_string(),
        country: "country\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        max_instances: 12,
        max_ram_mb: 13,
        max_disk_gb: 1e21,
        ..Default::default()
    }
}

/// `Region` as `cfg_model.csv`'s `lit` row describes it (`config.go:2216`).
pub fn lit_region() -> Region {
    Region {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        location: "location\x7f\x01<>&\"\\\té\n".to_string(),
        country: "country\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        max_instances: 12,
        max_ram_mb: 13,
        max_disk_gb: 1e21,
        ..Default::default()
    }
}

/// `PlacementGroup` as `cfg_model.csv`'s `empty` row describes it (`placement.go:14`).
pub fn empty_placement_group() -> PlacementGroup {
    PlacementGroup {
        members: Some(Vec::new()),
        ..Default::default()
    }
}

/// `PlacementGroup` as `cfg_model.csv`'s `full` row describes it (`placement.go:14`).
pub fn full_placement_group() -> PlacementGroup {
    PlacementGroup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        strategy: "strategy\x7f\x01<>&\"\\\té\n".to_string(),
        members: Some(vec!["members\x7f\x01<>&\"\\\té\n".to_string(), "members2\x7f\x01<>&\"\\\té\n".to_string(), "members3\x7f\x01<>&\"\\\té\n".to_string()]),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PlacementGroup` as `cfg_model.csv`'s `omit` row describes it (`placement.go:14`).
pub fn omit_placement_group() -> PlacementGroup {
    PlacementGroup {
        members: Some(vec!["members\x7f\x01<>&\"\\\té\n".to_string(), "members2\x7f\x01<>&\"\\\té\n".to_string(), "members3\x7f\x01<>&\"\\\té\n".to_string()]),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PlacementGroup` as `cfg_model.csv`'s `lit` row describes it (`placement.go:14`).
pub fn lit_placement_group() -> PlacementGroup {
    PlacementGroup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        strategy: "strategy\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Flavor` as `cfg_model.csv`'s `empty` row describes it (`flavor.go:28`).
pub fn empty_flavor() -> Flavor {
    Flavor::default()
}

/// `Flavor` as `cfg_model.csv`'s `full` row describes it (`flavor.go:28`).
pub fn full_flavor() -> Flavor {
    Flavor {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        category: "category\x7f\x01<>&\"\\\té\n".to_string(),
        vcpu: 1e21,
        memory_mb: 11,
        disk_gb: -1.25,
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Flavor` as `cfg_model.csv`'s `omit` row describes it (`flavor.go:28`).
pub fn omit_flavor() -> Flavor {
    Flavor {
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Flavor` as `cfg_model.csv`'s `lit` row describes it (`flavor.go:28`).
pub fn lit_flavor() -> Flavor {
    Flavor {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        category: "category\x7f\x01<>&\"\\\té\n".to_string(),
        vcpu: 1e21,
        memory_mb: 11,
        disk_gb: -1.25,
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        updated_at: "updated_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ISOFile` as `cfg_model.csv`'s `empty` row describes it (`config.go:2366`).
pub fn empty_iso_file() -> ISOFile {
    ISOFile::default()
}

/// `ISOFile` as `cfg_model.csv`'s `full` row describes it (`config.go:2366`).
pub fn full_iso_file() -> ISOFile {
    ISOFile {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: -4,
        os: "os\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ISOFile` as `cfg_model.csv`'s `omit` row describes it (`config.go:2366`).
pub fn omit_iso_file() -> ISOFile {
    ISOFile {
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: -4,
        os: "os\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ISOFile` as `cfg_model.csv`'s `lit` row describes it (`config.go:2366`).
pub fn lit_iso_file() -> ISOFile {
    ISOFile {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: -4,
        os: "os\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `CustomKVMImage` as `cfg_model.csv`'s `empty` row describes it (`config.go:2880`).
pub fn empty_custom_kvm_image() -> CustomKVMImage {
    CustomKVMImage::default()
}

/// `CustomKVMImage` as `cfg_model.csv`'s `full` row describes it (`config.go:2880`).
pub fn full_custom_kvm_image() -> CustomKVMImage {
    CustomKVMImage {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        distro: "distro\x7f\x01<>&\"\\\té\n".to_string(),
        release: "release\x7f\x01<>&\"\\\té\n".to_string(),
        arch: "arch\x7f\x01<>&\"\\\té\n".to_string(),
        url: "url\x7f\x01<>&\"\\\té\n".to_string(),
        provisioner: "provisioner\x7f\x01<>&\"\\\té\n".to_string(),
        sha256: "sha256\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        local_path: "local_path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: -12,
        ..Default::default()
    }
}

/// `CustomKVMImage` as `cfg_model.csv`'s `omit` row describes it (`config.go:2880`).
pub fn omit_custom_kvm_image() -> CustomKVMImage {
    CustomKVMImage {
        sha256: "sha256\x7f\x01<>&\"\\\té\n".to_string(),
        local_path: "local_path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: -12,
        ..Default::default()
    }
}

/// `CustomKVMImage` as `cfg_model.csv`'s `lit` row describes it (`config.go:2880`).
pub fn lit_custom_kvm_image() -> CustomKVMImage {
    CustomKVMImage {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        distro: "distro\x7f\x01<>&\"\\\té\n".to_string(),
        release: "release\x7f\x01<>&\"\\\té\n".to_string(),
        arch: "arch\x7f\x01<>&\"\\\té\n".to_string(),
        url: "url\x7f\x01<>&\"\\\té\n".to_string(),
        provisioner: "provisioner\x7f\x01<>&\"\\\té\n".to_string(),
        sha256: "sha256\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        local_path: "local_path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: -12,
        ..Default::default()
    }
}

/// `CustomLXCImage` as `cfg_model.csv`'s `empty` row describes it (`config.go:2898`).
pub fn empty_custom_lxc_image() -> CustomLXCImage {
    CustomLXCImage::default()
}

/// `CustomLXCImage` as `cfg_model.csv`'s `full` row describes it (`config.go:2898`).
pub fn full_custom_lxc_image() -> CustomLXCImage {
    CustomLXCImage {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        distro: "distro\x7f\x01<>&\"\\\té\n".to_string(),
        release: "release\x7f\x01<>&\"\\\té\n".to_string(),
        arch: "arch\x7f\x01<>&\"\\\té\n".to_string(),
        url: "url\x7f\x01<>&\"\\\té\n".to_string(),
        sha256: "sha256\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        local: true,
        local_path: "local_path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: -12,
        ..Default::default()
    }
}

/// `CustomLXCImage` as `cfg_model.csv`'s `omit` row describes it (`config.go:2898`).
pub fn omit_custom_lxc_image() -> CustomLXCImage {
    CustomLXCImage {
        sha256: "sha256\x7f\x01<>&\"\\\té\n".to_string(),
        local: true,
        local_path: "local_path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: -12,
        ..Default::default()
    }
}

/// `CustomLXCImage` as `cfg_model.csv`'s `lit` row describes it (`config.go:2898`).
pub fn lit_custom_lxc_image() -> CustomLXCImage {
    CustomLXCImage {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        distro: "distro\x7f\x01<>&\"\\\té\n".to_string(),
        release: "release\x7f\x01<>&\"\\\té\n".to_string(),
        arch: "arch\x7f\x01<>&\"\\\té\n".to_string(),
        url: "url\x7f\x01<>&\"\\\té\n".to_string(),
        sha256: "sha256\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        local: true,
        local_path: "local_path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: -12,
        ..Default::default()
    }
}

/// `StoragePool` as `cfg_model.csv`'s `empty` row describes it (`config.go:1694`).
pub fn empty_storage_pool() -> StoragePool {
    StoragePool {
        content_types: Some(Vec::new()),
        default_contents: Some(Vec::new()),
        config: Some(BTreeMap::new()),
        ..Default::default()
    }
}

/// `StoragePool` as `cfg_model.csv`'s `full` row describes it (`config.go:1694`).
pub fn full_storage_pool() -> StoragePool {
    StoragePool {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        mount_point: "mount_point\x7f\x01<>&\"\\\té\n".to_string(),
        content_types: Some(vec!["content_types\x7f\x01<>&\"\\\té\n".to_string(), "content_types2\x7f\x01<>&\"\\\té\n".to_string(), "content_types3\x7f\x01<>&\"\\\té\n".to_string()]),
        default_contents: Some(vec!["default_contents\x7f\x01<>&\"\\\té\n".to_string(), "default_contents2\x7f\x01<>&\"\\\té\n".to_string(), "default_contents3\x7f\x01<>&\"\\\té\n".to_string()]),
        enabled: true,
        backend: "backend\x7f\x01<>&\"\\\té\n".to_string(),
        shared: false,
        watermark_warn: 16,
        watermark_critical: 17,
        config: Some(BTreeMap::from([("a".to_string(), "config\x7f\x01<>&\"\\\té\n".to_string()), ("Z".to_string(), "config\x7f\x01<>&\"\\\té\n".to_string()), ("<b>".to_string(), "config\x7f\x01<>&\"\\\té\n".to_string())])),
        ..Default::default()
    }
}

/// `StoragePool` as `cfg_model.csv`'s `omit` row describes it (`config.go:1694`).
pub fn omit_storage_pool() -> StoragePool {
    StoragePool {
        mount_point: "mount_point\x7f\x01<>&\"\\\té\n".to_string(),
        default_contents: Some(vec!["default_contents\x7f\x01<>&\"\\\té\n".to_string(), "default_contents2\x7f\x01<>&\"\\\té\n".to_string(), "default_contents3\x7f\x01<>&\"\\\té\n".to_string()]),
        backend: "backend\x7f\x01<>&\"\\\té\n".to_string(),
        shared: false,
        watermark_warn: 16,
        watermark_critical: 17,
        config: Some(BTreeMap::from([("a".to_string(), "config\x7f\x01<>&\"\\\té\n".to_string()), ("Z".to_string(), "config\x7f\x01<>&\"\\\té\n".to_string()), ("<b>".to_string(), "config\x7f\x01<>&\"\\\té\n".to_string())])),
        ..Default::default()
    }
}

/// `StoragePool` as `cfg_model.csv`'s `lit` row describes it (`config.go:1694`).
pub fn lit_storage_pool() -> StoragePool {
    StoragePool {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        mount_point: "mount_point\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: true,
        backend: "backend\x7f\x01<>&\"\\\té\n".to_string(),
        shared: false,
        watermark_warn: 16,
        watermark_critical: 17,
        ..Default::default()
    }
}
