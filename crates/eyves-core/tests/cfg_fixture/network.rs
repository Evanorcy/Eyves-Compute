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

//! `network.rs`'s structs in every shape that needs a named constructor.

use eyves_core::cfg_model::*;


/// `VPC` as `cfg_model.csv`'s `empty` row describes it (`vpc.go:28`).
pub fn empty_vpc() -> VPC {
    VPC {
        node_ids: Some(Vec::new()),
        peers: Some(Vec::new()),
        subnets: Some(Vec::new()),
        overlay_peers: Some(Vec::new()),
        ..Default::default()
    }
}

/// `VPC` as `cfg_model.csv`'s `full` row describes it (`vpc.go:28`).
pub fn full_vpc() -> VPC {
    VPC {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        tenant: "tenant\x7f\x01<>&\"\\\té\n".to_string(),
        cidr: "cidr\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_bits: 12,
        ipv6_cidr: "ipv6_cidr\x7f\x01<>&\"\\\té\n".to_string(),
        ipv6_gateway: "ipv6_gateway\x7f\x01<>&\"\\\té\n".to_string(),
        serial: 15,
        node_ids: Some(vec!["node_ids\x7f\x01<>&\"\\\té\n".to_string(), "node_ids2\x7f\x01<>&\"\\\té\n".to_string(), "node_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        backend: "backend\x7f\x01<>&\"\\\té\n".to_string(),
        default_network: true,
        egress: false,
        overlay_underlay: "overlay_underlay\x7f\x01<>&\"\\\té\n".to_string(),
        peers: Some(vec!["peers\x7f\x01<>&\"\\\té\n".to_string(), "peers2\x7f\x01<>&\"\\\té\n".to_string(), "peers3\x7f\x01<>&\"\\\té\n".to_string()]),
        subnets: Some(vec![super::network::full_vpc_subnet(), super::network::full_vpc_subnet(), super::network::full_vpc_subnet()]),
        mtu: 25,
        overlay_local: "overlay_local\x7f\x01<>&\"\\\té\n".to_string(),
        overlay_peers: Some(vec!["overlay_peers\x7f\x01<>&\"\\\té\n".to_string(), "overlay_peers2\x7f\x01<>&\"\\\té\n".to_string(), "overlay_peers3\x7f\x01<>&\"\\\té\n".to_string()]),
        overlay_no_gateway: true,
        ..Default::default()
    }
}

/// `VPC` as `cfg_model.csv`'s `omit` row describes it (`vpc.go:28`).
pub fn omit_vpc() -> VPC {
    VPC {
        tenant: "tenant\x7f\x01<>&\"\\\té\n".to_string(),
        ipv6_cidr: "ipv6_cidr\x7f\x01<>&\"\\\té\n".to_string(),
        ipv6_gateway: "ipv6_gateway\x7f\x01<>&\"\\\té\n".to_string(),
        node_ids: Some(vec!["node_ids\x7f\x01<>&\"\\\té\n".to_string(), "node_ids2\x7f\x01<>&\"\\\té\n".to_string(), "node_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        backend: "backend\x7f\x01<>&\"\\\té\n".to_string(),
        default_network: true,
        egress: false,
        overlay_underlay: "overlay_underlay\x7f\x01<>&\"\\\té\n".to_string(),
        peers: Some(vec!["peers\x7f\x01<>&\"\\\té\n".to_string(), "peers2\x7f\x01<>&\"\\\té\n".to_string(), "peers3\x7f\x01<>&\"\\\té\n".to_string()]),
        subnets: Some(vec![super::network::full_vpc_subnet(), super::network::full_vpc_subnet(), super::network::full_vpc_subnet()]),
        mtu: 25,
        overlay_local: "overlay_local\x7f\x01<>&\"\\\té\n".to_string(),
        overlay_peers: Some(vec!["overlay_peers\x7f\x01<>&\"\\\té\n".to_string(), "overlay_peers2\x7f\x01<>&\"\\\té\n".to_string(), "overlay_peers3\x7f\x01<>&\"\\\té\n".to_string()]),
        overlay_no_gateway: true,
        ..Default::default()
    }
}

/// `VPC` as `cfg_model.csv`'s `lit` row describes it (`vpc.go:28`).
pub fn lit_vpc() -> VPC {
    VPC {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        tenant: "tenant\x7f\x01<>&\"\\\té\n".to_string(),
        cidr: "cidr\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_bits: 12,
        ipv6_cidr: "ipv6_cidr\x7f\x01<>&\"\\\té\n".to_string(),
        ipv6_gateway: "ipv6_gateway\x7f\x01<>&\"\\\té\n".to_string(),
        serial: 15,
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        backend: "backend\x7f\x01<>&\"\\\té\n".to_string(),
        default_network: true,
        egress: false,
        overlay_underlay: "overlay_underlay\x7f\x01<>&\"\\\té\n".to_string(),
        mtu: 25,
        overlay_local: "overlay_local\x7f\x01<>&\"\\\té\n".to_string(),
        overlay_no_gateway: true,
        ..Default::default()
    }
}

/// `VPCHostStatus` as `cfg_model.csv`'s `empty` row describes it (`vpc.go:116`).
pub fn empty_vpc_host_status() -> VPCHostStatus {
    VPCHostStatus {
        gateways: Some(Vec::new()),
        overlay: Some(Box::new(VPCHostOverlay::default())),
        ..Default::default()
    }
}

/// `VPCHostStatus` as `cfg_model.csv`'s `full` row describes it (`vpc.go:116`).
pub fn full_vpc_host_status() -> VPCHostStatus {
    VPCHostStatus {
        bridge: "bridge\x7f\x01<>&\"\\\té\n".to_string(),
        exists: true,
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        gateways: Some(vec!["gateways\x7f\x01<>&\"\\\té\n".to_string(), "gateways2\x7f\x01<>&\"\\\té\n".to_string(), "gateways3\x7f\x01<>&\"\\\té\n".to_string()]),
        gateway6: "gateway6\x7f\x01<>&\"\\\té\n".to_string(),
        overlay: Some(Box::new(super::network::full_vpc_host_overlay())),
        ..Default::default()
    }
}

/// `VPCHostStatus` as `cfg_model.csv`'s `omit` row describes it (`vpc.go:116`).
pub fn omit_vpc_host_status() -> VPCHostStatus {
    VPCHostStatus {
        bridge: "bridge\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        gateways: Some(vec!["gateways\x7f\x01<>&\"\\\té\n".to_string(), "gateways2\x7f\x01<>&\"\\\té\n".to_string(), "gateways3\x7f\x01<>&\"\\\té\n".to_string()]),
        gateway6: "gateway6\x7f\x01<>&\"\\\té\n".to_string(),
        overlay: Some(Box::new(super::network::full_vpc_host_overlay())),
        ..Default::default()
    }
}

/// `VPCHostStatus` as `cfg_model.csv`'s `lit` row describes it (`vpc.go:116`).
pub fn lit_vpc_host_status() -> VPCHostStatus {
    VPCHostStatus {
        bridge: "bridge\x7f\x01<>&\"\\\té\n".to_string(),
        exists: true,
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        gateway6: "gateway6\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `VPCHostOverlay` as `cfg_model.csv`'s `empty` row describes it (`vpc.go:131`).
pub fn empty_vpc_host_overlay() -> VPCHostOverlay {
    VPCHostOverlay {
        peers: Some(Vec::new()),
        ..Default::default()
    }
}

/// `VPCHostOverlay` as `cfg_model.csv`'s `full` row describes it (`vpc.go:131`).
pub fn full_vpc_host_overlay() -> VPCHostOverlay {
    VPCHostOverlay {
        exists: true,
        vni: 8,
        local: "local\x7f\x01<>&\"\\\té\n".to_string(),
        peers: Some(vec!["peers\x7f\x01<>&\"\\\té\n".to_string(), "peers2\x7f\x01<>&\"\\\té\n".to_string(), "peers3\x7f\x01<>&\"\\\té\n".to_string()]),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `VPCHostOverlay` as `cfg_model.csv`'s `omit` row describes it (`vpc.go:131`).
pub fn omit_vpc_host_overlay() -> VPCHostOverlay {
    VPCHostOverlay {
        vni: 8,
        local: "local\x7f\x01<>&\"\\\té\n".to_string(),
        peers: Some(vec!["peers\x7f\x01<>&\"\\\té\n".to_string(), "peers2\x7f\x01<>&\"\\\té\n".to_string(), "peers3\x7f\x01<>&\"\\\té\n".to_string()]),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `VPCHostOverlay` as `cfg_model.csv`'s `lit` row describes it (`vpc.go:131`).
pub fn lit_vpc_host_overlay() -> VPCHostOverlay {
    VPCHostOverlay {
        exists: true,
        vni: 8,
        local: "local\x7f\x01<>&\"\\\té\n".to_string(),
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `VPCSubnet` as `cfg_model.csv`'s `empty` row describes it (`vpc.go:809`).
pub fn empty_vpc_subnet() -> VPCSubnet {
    VPCSubnet::default()
}

/// `VPCSubnet` as `cfg_model.csv`'s `full` row describes it (`vpc.go:809`).
pub fn full_vpc_subnet() -> VPCSubnet {
    VPCSubnet {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        cidr: "cidr\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_bits: 11,
        ..Default::default()
    }
}

/// `VPCSubnet` as `cfg_model.csv`'s `omit` row describes it (`vpc.go:809`).
pub fn omit_vpc_subnet() -> VPCSubnet {
    VPCSubnet {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `VPCSubnet` as `cfg_model.csv`'s `lit` row describes it (`vpc.go:809`).
pub fn lit_vpc_subnet() -> VPCSubnet {
    VPCSubnet {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        cidr: "cidr\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_bits: 11,
        ..Default::default()
    }
}

/// `IPGroup` as `cfg_model.csv`'s `empty` row describes it (`config.go:2315`).
pub fn empty_ip_group() -> IPGroup {
    IPGroup {
        enable: Some(Vec::new()),
        standby: Some(Vec::new()),
        ..Default::default()
    }
}

/// `IPGroup` as `cfg_model.csv`'s `full` row describes it (`config.go:2315`).
pub fn full_ip_group() -> IPGroup {
    IPGroup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        fault_open: "fault_open\x7f\x01<>&\"\\\té\n".to_string(),
        enable: Some(vec!["enable\x7f\x01<>&\"\\\té\n".to_string(), "enable2\x7f\x01<>&\"\\\té\n".to_string(), "enable3\x7f\x01<>&\"\\\té\n".to_string()]),
        standby: Some(vec!["standby\x7f\x01<>&\"\\\té\n".to_string(), "standby2\x7f\x01<>&\"\\\té\n".to_string(), "standby3\x7f\x01<>&\"\\\té\n".to_string()]),
        auto_failover: false,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPGroup` as `cfg_model.csv`'s `omit` row describes it (`config.go:2315`).
pub fn omit_ip_group() -> IPGroup {
    IPGroup {
        fault_open: "fault_open\x7f\x01<>&\"\\\té\n".to_string(),
        enable: Some(vec!["enable\x7f\x01<>&\"\\\té\n".to_string(), "enable2\x7f\x01<>&\"\\\té\n".to_string(), "enable3\x7f\x01<>&\"\\\té\n".to_string()]),
        standby: Some(vec!["standby\x7f\x01<>&\"\\\té\n".to_string(), "standby2\x7f\x01<>&\"\\\té\n".to_string(), "standby3\x7f\x01<>&\"\\\té\n".to_string()]),
        auto_failover: false,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPGroup` as `cfg_model.csv`'s `lit` row describes it (`config.go:2315`).
pub fn lit_ip_group() -> IPGroup {
    IPGroup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        fault_open: "fault_open\x7f\x01<>&\"\\\té\n".to_string(),
        auto_failover: false,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPSegment` as `cfg_model.csv`'s `empty` row describes it (`config.go:2331`).
pub fn empty_ip_segment() -> IPSegment {
    IPSegment {
        addresses: Some(Vec::new()),
        node_ids: Some(Vec::new()),
        ..Default::default()
    }
}

/// `IPSegment` as `cfg_model.csv`'s `full` row describes it (`config.go:2331`).
pub fn full_ip_segment() -> IPSegment {
    IPSegment {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        start: "start\x7f\x01<>&\"\\\té\n".to_string(),
        end: "end\x7f\x01<>&\"\\\té\n".to_string(),
        addresses: Some(vec!["addresses\x7f\x01<>&\"\\\té\n".to_string(), "addresses2\x7f\x01<>&\"\\\té\n".to_string(), "addresses3\x7f\x01<>&\"\\\té\n".to_string()]),
        prefix: "prefix\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        mask: "mask\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_len: 16,
        dns1: "dns1\x7f\x01<>&\"\\\té\n".to_string(),
        dns2: "dns2\x7f\x01<>&\"\\\té\n".to_string(),
        node_ids: Some(vec!["node_ids\x7f\x01<>&\"\\\té\n".to_string(), "node_ids2\x7f\x01<>&\"\\\té\n".to_string(), "node_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPSegment` as `cfg_model.csv`'s `omit` row describes it (`config.go:2331`).
pub fn omit_ip_segment() -> IPSegment {
    IPSegment {
        start: "start\x7f\x01<>&\"\\\té\n".to_string(),
        end: "end\x7f\x01<>&\"\\\té\n".to_string(),
        addresses: Some(vec!["addresses\x7f\x01<>&\"\\\té\n".to_string(), "addresses2\x7f\x01<>&\"\\\té\n".to_string(), "addresses3\x7f\x01<>&\"\\\té\n".to_string()]),
        prefix: "prefix\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        mask: "mask\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_len: 16,
        dns1: "dns1\x7f\x01<>&\"\\\té\n".to_string(),
        dns2: "dns2\x7f\x01<>&\"\\\té\n".to_string(),
        node_ids: Some(vec!["node_ids\x7f\x01<>&\"\\\té\n".to_string(), "node_ids2\x7f\x01<>&\"\\\té\n".to_string(), "node_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPSegment` as `cfg_model.csv`'s `lit` row describes it (`config.go:2331`).
pub fn lit_ip_segment() -> IPSegment {
    IPSegment {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        start: "start\x7f\x01<>&\"\\\té\n".to_string(),
        end: "end\x7f\x01<>&\"\\\té\n".to_string(),
        prefix: "prefix\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        mask: "mask\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_len: 16,
        dns1: "dns1\x7f\x01<>&\"\\\té\n".to_string(),
        dns2: "dns2\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPPoolGroup` as `cfg_model.csv`'s `empty` row describes it (`config.go:2356`).
pub fn empty_ip_pool_group() -> IPPoolGroup {
    IPPoolGroup {
        segment_ids: Some(Vec::new()),
        ..Default::default()
    }
}

/// `IPPoolGroup` as `cfg_model.csv`'s `full` row describes it (`config.go:2356`).
pub fn full_ip_pool_group() -> IPPoolGroup {
    IPPoolGroup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        segment_ids: Some(vec!["segment_ids\x7f\x01<>&\"\\\té\n".to_string(), "segment_ids2\x7f\x01<>&\"\\\té\n".to_string(), "segment_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPPoolGroup` as `cfg_model.csv`'s `omit` row describes it (`config.go:2356`).
pub fn omit_ip_pool_group() -> IPPoolGroup {
    IPPoolGroup {
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        segment_ids: Some(vec!["segment_ids\x7f\x01<>&\"\\\té\n".to_string(), "segment_ids2\x7f\x01<>&\"\\\té\n".to_string(), "segment_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPPoolGroup` as `cfg_model.csv`'s `lit` row describes it (`config.go:2356`).
pub fn lit_ip_pool_group() -> IPPoolGroup {
    IPPoolGroup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SSLConfig` as `cfg_model.csv`'s `empty` row describes it (`config.go:1669`).
pub fn empty_ssl_config() -> SSLConfig {
    SSLConfig::default()
}

/// `SSLConfig` as `cfg_model.csv`'s `full` row describes it (`config.go:1669`).
pub fn full_ssl_config() -> SSLConfig {
    SSLConfig {
        enabled: true,
        mode: "mode\x7f\x01<>&\"\\\té\n".to_string(),
        target: "target\x7f\x01<>&\"\\\té\n".to_string(),
        email: "email\x7f\x01<>&\"\\\té\n".to_string(),
        cert_path: "cert_path\x7f\x01<>&\"\\\té\n".to_string(),
        key_path: "key_path\x7f\x01<>&\"\\\té\n".to_string(),
        last_issued_at: "last_issued_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_error: "last_error\x7f\x01<>&\"\\\té\n".to_string(),
        http_redirect_port: 15,
        ..Default::default()
    }
}

/// `SSLConfig` as `cfg_model.csv`'s `omit` row describes it (`config.go:1669`).
pub fn omit_ssl_config() -> SSLConfig {
    SSLConfig {
        email: "email\x7f\x01<>&\"\\\té\n".to_string(),
        cert_path: "cert_path\x7f\x01<>&\"\\\té\n".to_string(),
        key_path: "key_path\x7f\x01<>&\"\\\té\n".to_string(),
        last_issued_at: "last_issued_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_error: "last_error\x7f\x01<>&\"\\\té\n".to_string(),
        http_redirect_port: 15,
        ..Default::default()
    }
}

/// `SSLConfig` as `cfg_model.csv`'s `lit` row describes it (`config.go:1669`).
pub fn lit_ssl_config() -> SSLConfig {
    SSLConfig {
        enabled: true,
        mode: "mode\x7f\x01<>&\"\\\té\n".to_string(),
        target: "target\x7f\x01<>&\"\\\té\n".to_string(),
        email: "email\x7f\x01<>&\"\\\té\n".to_string(),
        cert_path: "cert_path\x7f\x01<>&\"\\\té\n".to_string(),
        key_path: "key_path\x7f\x01<>&\"\\\té\n".to_string(),
        last_issued_at: "last_issued_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_error: "last_error\x7f\x01<>&\"\\\té\n".to_string(),
        http_redirect_port: 15,
        ..Default::default()
    }
}

/// `OVNExternalConfig` as `cfg_model.csv`'s `empty` row describes it (`config.go:2769`).
pub fn empty_ovn_external_config() -> OVNExternalConfig {
    OVNExternalConfig {
        chassis: Some(Vec::new()),
        gateway_nodes: Some(Vec::new()),
        ..Default::default()
    }
}

/// `OVNExternalConfig` as `cfg_model.csv`'s `full` row describes it (`config.go:2769`).
pub fn full_ovn_external_config() -> OVNExternalConfig {
    OVNExternalConfig {
        enabled: true,
        switch_name: "switch_name\x7f\x01<>&\"\\\té\n".to_string(),
        bridge: "bridge\x7f\x01<>&\"\\\té\n".to_string(),
        router_ip: "router_ip\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        chassis: Some(vec!["chassis\x7f\x01<>&\"\\\té\n".to_string(), "chassis2\x7f\x01<>&\"\\\té\n".to_string(), "chassis3\x7f\x01<>&\"\\\té\n".to_string()]),
        gateway_nodes: Some(vec!["gateway_nodes\x7f\x01<>&\"\\\té\n".to_string(), "gateway_nodes2\x7f\x01<>&\"\\\té\n".to_string(), "gateway_nodes3\x7f\x01<>&\"\\\té\n".to_string()]),
        ..Default::default()
    }
}

/// `OVNExternalConfig` as `cfg_model.csv`'s `omit` row describes it (`config.go:2769`).
pub fn omit_ovn_external_config() -> OVNExternalConfig {
    OVNExternalConfig {
        switch_name: "switch_name\x7f\x01<>&\"\\\té\n".to_string(),
        bridge: "bridge\x7f\x01<>&\"\\\té\n".to_string(),
        router_ip: "router_ip\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        chassis: Some(vec!["chassis\x7f\x01<>&\"\\\té\n".to_string(), "chassis2\x7f\x01<>&\"\\\té\n".to_string(), "chassis3\x7f\x01<>&\"\\\té\n".to_string()]),
        gateway_nodes: Some(vec!["gateway_nodes\x7f\x01<>&\"\\\té\n".to_string(), "gateway_nodes2\x7f\x01<>&\"\\\té\n".to_string(), "gateway_nodes3\x7f\x01<>&\"\\\té\n".to_string()]),
        ..Default::default()
    }
}

/// `OVNExternalConfig` as `cfg_model.csv`'s `lit` row describes it (`config.go:2769`).
pub fn lit_ovn_external_config() -> OVNExternalConfig {
    OVNExternalConfig {
        enabled: true,
        switch_name: "switch_name\x7f\x01<>&\"\\\té\n".to_string(),
        bridge: "bridge\x7f\x01<>&\"\\\té\n".to_string(),
        router_ip: "router_ip\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `OVNExternalHostSpec` as `cfg_model.csv`'s `empty` row describes it (`config.go:6796`).
pub fn empty_ovn_external_host_spec() -> OVNExternalHostSpec {
    OVNExternalHostSpec {
        routes: Some(Vec::new()),
        ..Default::default()
    }
}

/// `OVNExternalHostSpec` as `cfg_model.csv`'s `full` row describes it (`config.go:6796`).
pub fn full_ovn_external_host_spec() -> OVNExternalHostSpec {
    OVNExternalHostSpec {
        switch_name: "switch_name\x7f\x01<>&\"\\\té\n".to_string(),
        bridge: "bridge\x7f\x01<>&\"\\\té\n".to_string(),
        router_ip: "router_ip\x7f\x01<>&\"\\\té\n".to_string(),
        host_ip: "host_ip\x7f\x01<>&\"\\\té\n".to_string(),
        routes: Some(vec![super::network::full_ovn_external_host_route(), super::network::full_ovn_external_host_route(), super::network::full_ovn_external_host_route()]),
        ..Default::default()
    }
}

/// `OVNExternalHostSpec` as `cfg_model.csv`'s `omit` row describes it (`config.go:6796`).
pub fn omit_ovn_external_host_spec() -> OVNExternalHostSpec {
    OVNExternalHostSpec {
        routes: Some(vec![super::network::full_ovn_external_host_route(), super::network::full_ovn_external_host_route(), super::network::full_ovn_external_host_route()]),
        ..Default::default()
    }
}

/// `OVNExternalHostSpec` as `cfg_model.csv`'s `lit` row describes it (`config.go:6796`).
pub fn lit_ovn_external_host_spec() -> OVNExternalHostSpec {
    OVNExternalHostSpec {
        switch_name: "switch_name\x7f\x01<>&\"\\\té\n".to_string(),
        bridge: "bridge\x7f\x01<>&\"\\\té\n".to_string(),
        router_ip: "router_ip\x7f\x01<>&\"\\\té\n".to_string(),
        host_ip: "host_ip\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `OVNExternalHostRoute` as `cfg_model.csv`'s `empty` row describes it (`config.go:6805`).
pub fn empty_ovn_external_host_route() -> OVNExternalHostRoute {
    OVNExternalHostRoute::default()
}

/// `OVNExternalHostRoute` as `cfg_model.csv`'s `full` row describes it (`config.go:6805`).
pub fn full_ovn_external_host_route() -> OVNExternalHostRoute {
    OVNExternalHostRoute {
        subnet: "subnet\x7f\x01<>&\"\\\té\n".to_string(),
        via: "via\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `OVNExternalHostRoute` as `cfg_model.csv`'s `omit` row describes it (`config.go:6805`).
pub fn omit_ovn_external_host_route() -> OVNExternalHostRoute {
    OVNExternalHostRoute::default()
}

/// `OVNExternalHostRoute` as `cfg_model.csv`'s `lit` row describes it (`config.go:6805`).
pub fn lit_ovn_external_host_route() -> OVNExternalHostRoute {
    OVNExternalHostRoute {
        subnet: "subnet\x7f\x01<>&\"\\\té\n".to_string(),
        via: "via\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SecGroup` as `cfg_model.csv`'s `empty` row describes it (`secgroup.go:55`).
pub fn empty_sec_group() -> SecGroup {
    SecGroup::default()
}

/// `SecGroup` as `cfg_model.csv`'s `full` row describes it (`secgroup.go:55`).
pub fn full_sec_group() -> SecGroup {
    SecGroup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        tenant_id: "tenant_id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        default_action: "default_action\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SecGroup` as `cfg_model.csv`'s `omit` row describes it (`secgroup.go:55`).
pub fn omit_sec_group() -> SecGroup {
    SecGroup::default()
}

/// `SecGroup` as `cfg_model.csv`'s `lit` row describes it (`secgroup.go:55`).
pub fn lit_sec_group() -> SecGroup {
    SecGroup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        tenant_id: "tenant_id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        default_action: "default_action\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SecGroupRule` as `cfg_model.csv`'s `empty` row describes it (`secgroup.go:63`).
pub fn empty_sec_group_rule() -> SecGroupRule {
    SecGroupRule::default()
}

/// `SecGroupRule` as `cfg_model.csv`'s `full` row describes it (`secgroup.go:63`).
pub fn full_sec_group_rule() -> SecGroupRule {
    SecGroupRule {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        group_id: "group_id\x7f\x01<>&\"\\\té\n".to_string(),
        direction: "direction\x7f\x01<>&\"\\\té\n".to_string(),
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        src_mask: "src_mask\x7f\x01<>&\"\\\té\n".to_string(),
        dst_mask: "dst_mask\x7f\x01<>&\"\\\té\n".to_string(),
        src_port: 13,
        dst_port: -8,
        dst_port_end: 15,
        action: "action\x7f\x01<>&\"\\\té\n".to_string(),
        priority: 17,
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SecGroupRule` as `cfg_model.csv`'s `omit` row describes it (`secgroup.go:63`).
pub fn omit_sec_group_rule() -> SecGroupRule {
    SecGroupRule {
        src_mask: "src_mask\x7f\x01<>&\"\\\té\n".to_string(),
        dst_mask: "dst_mask\x7f\x01<>&\"\\\té\n".to_string(),
        src_port: 13,
        dst_port: -8,
        dst_port_end: 15,
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SecGroupRule` as `cfg_model.csv`'s `lit` row describes it (`secgroup.go:63`).
pub fn lit_sec_group_rule() -> SecGroupRule {
    SecGroupRule {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        group_id: "group_id\x7f\x01<>&\"\\\té\n".to_string(),
        direction: "direction\x7f\x01<>&\"\\\té\n".to_string(),
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        src_mask: "src_mask\x7f\x01<>&\"\\\té\n".to_string(),
        dst_mask: "dst_mask\x7f\x01<>&\"\\\té\n".to_string(),
        src_port: 13,
        dst_port: -8,
        dst_port_end: 15,
        action: "action\x7f\x01<>&\"\\\té\n".to_string(),
        priority: 17,
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}
