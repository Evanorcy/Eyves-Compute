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

use super::network::*;

/// `VPC` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_vpc(value: &VPC, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Tenant" => fingerprint(&value.tenant),
        "CIDR" => fingerprint(&value.cidr),
        "Gateway" => fingerprint(&value.gateway),
        "PrefixBits" => fingerprint(&value.prefix_bits),
        "IPv6CIDR" => fingerprint(&value.ipv6_cidr),
        "IPv6Gateway" => fingerprint(&value.ipv6_gateway),
        "Serial" => fingerprint(&value.serial),
        "NodeIDs" => fingerprint(&value.node_ids),
        "Description" => fingerprint(&value.description),
        "CreatedAt" => fingerprint(&value.created_at),
        "Backend" => fingerprint(&value.backend),
        "DefaultNetwork" => fingerprint(&value.default_network),
        "Egress" => fingerprint(&value.egress),
        "OverlayUnderlay" => fingerprint(&value.overlay_underlay),
        "Peers" => fingerprint(&value.peers),
        "Subnets" => fingerprint(&value.subnets),
        "MTU" => fingerprint(&value.mtu),
        "OverlayLocal" => fingerprint(&value.overlay_local),
        "OverlayPeers" => fingerprint(&value.overlay_peers),
        "OverlayNoGateway" => fingerprint(&value.overlay_no_gateway),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `VPCHostStatus` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_vpc_host_status(value: &VPCHostStatus, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Bridge" => fingerprint(&value.bridge),
        "Exists" => fingerprint(&value.exists),
        "Gateway" => fingerprint(&value.gateway),
        "Gateways" => fingerprint(&value.gateways),
        "Gateway6" => fingerprint(&value.gateway6),
        "Overlay" => fingerprint(&value.overlay),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `VPCHostOverlay` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_vpc_host_overlay(value: &VPCHostOverlay, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Exists" => fingerprint(&value.exists),
        "VNI" => fingerprint(&value.vni),
        "Local" => fingerprint(&value.local),
        "Peers" => fingerprint(&value.peers),
        "Error" => fingerprint(&value.error),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `VPCSubnet` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_vpc_subnet(value: &VPCSubnet, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "CIDR" => fingerprint(&value.cidr),
        "Gateway" => fingerprint(&value.gateway),
        "PrefixBits" => fingerprint(&value.prefix_bits),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `IPGroup` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_ip_group(value: &IPGroup, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "FaultOpen" => fingerprint(&value.fault_open),
        "Enable" => fingerprint(&value.enable),
        "Standby" => fingerprint(&value.standby),
        "AutoFailover" => fingerprint(&value.auto_failover),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `IPSegment` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_ip_segment(value: &IPSegment, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Kind" => fingerprint(&value.kind),
        "Name" => fingerprint(&value.name),
        "Start" => fingerprint(&value.start),
        "End" => fingerprint(&value.end),
        "Addresses" => fingerprint(&value.addresses),
        "Prefix" => fingerprint(&value.prefix),
        "Gateway" => fingerprint(&value.gateway),
        "Mask" => fingerprint(&value.mask),
        "PrefixLen" => fingerprint(&value.prefix_len),
        "DNS1" => fingerprint(&value.dns1),
        "DNS2" => fingerprint(&value.dns2),
        "NodeIDs" => fingerprint(&value.node_ids),
        "Description" => fingerprint(&value.description),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `IPPoolGroup` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_ip_pool_group(value: &IPPoolGroup, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Kind" => fingerprint(&value.kind),
        "Name" => fingerprint(&value.name),
        "Description" => fingerprint(&value.description),
        "SegmentIDs" => fingerprint(&value.segment_ids),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `SSLConfig` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_ssl_config(value: &SSLConfig, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "Mode" => fingerprint(&value.mode),
        "Target" => fingerprint(&value.target),
        "Email" => fingerprint(&value.email),
        "CertPath" => fingerprint(&value.cert_path),
        "KeyPath" => fingerprint(&value.key_path),
        "LastIssuedAt" => fingerprint(&value.last_issued_at),
        "LastError" => fingerprint(&value.last_error),
        "HTTPRedirectPort" => fingerprint(&value.http_redirect_port),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `OVNExternalConfig` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_ovn_external_config(value: &OVNExternalConfig, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "SwitchName" => fingerprint(&value.switch_name),
        "Bridge" => fingerprint(&value.bridge),
        "RouterIP" => fingerprint(&value.router_ip),
        "Gateway" => fingerprint(&value.gateway),
        "Chassis" => fingerprint(&value.chassis),
        "GatewayNodes" => fingerprint(&value.gateway_nodes),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `OVNExternalHostSpec` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_ovn_external_host_spec(value: &OVNExternalHostSpec, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "SwitchName" => fingerprint(&value.switch_name),
        "Bridge" => fingerprint(&value.bridge),
        "RouterIP" => fingerprint(&value.router_ip),
        "HostIP" => fingerprint(&value.host_ip),
        "Routes" => fingerprint(&value.routes),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `OVNExternalHostRoute` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_ovn_external_host_route(value: &OVNExternalHostRoute, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Subnet" => fingerprint(&value.subnet),
        "Via" => fingerprint(&value.via),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `Group` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_sec_group(value: &SecGroup, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "TenantID" => fingerprint(&value.tenant_id),
        "Name" => fingerprint(&value.name),
        "DefaultAction" => fingerprint(&value.default_action),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `Rule` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_sec_group_rule(value: &SecGroupRule, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "GroupID" => fingerprint(&value.group_id),
        "Direction" => fingerprint(&value.direction),
        "Protocol" => fingerprint(&value.protocol),
        "SrcMask" => fingerprint(&value.src_mask),
        "DstMask" => fingerprint(&value.dst_mask),
        "SrcPort" => fingerprint(&value.src_port),
        "DstPort" => fingerprint(&value.dst_port),
        "DstPortEnd" => fingerprint(&value.dst_port_end),
        "Action" => fingerprint(&value.action),
        "Priority" => fingerprint(&value.priority),
        "Description" => fingerprint(&value.description),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `(struct, op, path)` for this group's structs — the three input columns of
/// `cfg_fingerprint.csv`. `None` means this tree has no builder for that pair, which is a
/// generator bug rather than a Go divergence.
pub fn project(name: &str, op: &str, path: &str) -> Option<String> {
    match name {
        "VPC" => match op {
            "zero" => fp_project_vpc(&VPC::default(), path),
            "empty" => fp_project_vpc(&empty_vpc(), path),
            "full" => fp_project_vpc(&full_vpc(), path),
            "omit" => fp_project_vpc(&omit_vpc(), path),
            "lit" => fp_project_vpc(&lit_vpc(), path),
            _ => None,
        },
        "VPCHostStatus" => match op {
            "zero" => fp_project_vpc_host_status(&VPCHostStatus::default(), path),
            "empty" => fp_project_vpc_host_status(&empty_vpc_host_status(), path),
            "full" => fp_project_vpc_host_status(&full_vpc_host_status(), path),
            "omit" => fp_project_vpc_host_status(&omit_vpc_host_status(), path),
            "lit" => fp_project_vpc_host_status(&lit_vpc_host_status(), path),
            _ => None,
        },
        "VPCHostOverlay" => match op {
            "zero" => fp_project_vpc_host_overlay(&VPCHostOverlay::default(), path),
            "empty" => fp_project_vpc_host_overlay(&empty_vpc_host_overlay(), path),
            "full" => fp_project_vpc_host_overlay(&full_vpc_host_overlay(), path),
            "omit" => fp_project_vpc_host_overlay(&omit_vpc_host_overlay(), path),
            "lit" => fp_project_vpc_host_overlay(&lit_vpc_host_overlay(), path),
            _ => None,
        },
        "VPCSubnet" => match op {
            "zero" => fp_project_vpc_subnet(&VPCSubnet::default(), path),
            "empty" => fp_project_vpc_subnet(&empty_vpc_subnet(), path),
            "full" => fp_project_vpc_subnet(&full_vpc_subnet(), path),
            "omit" => fp_project_vpc_subnet(&omit_vpc_subnet(), path),
            "lit" => fp_project_vpc_subnet(&lit_vpc_subnet(), path),
            _ => None,
        },
        "IPGroup" => match op {
            "zero" => fp_project_ip_group(&IPGroup::default(), path),
            "empty" => fp_project_ip_group(&empty_ip_group(), path),
            "full" => fp_project_ip_group(&full_ip_group(), path),
            "omit" => fp_project_ip_group(&omit_ip_group(), path),
            "lit" => fp_project_ip_group(&lit_ip_group(), path),
            _ => None,
        },
        "IPSegment" => match op {
            "zero" => fp_project_ip_segment(&IPSegment::default(), path),
            "empty" => fp_project_ip_segment(&empty_ip_segment(), path),
            "full" => fp_project_ip_segment(&full_ip_segment(), path),
            "omit" => fp_project_ip_segment(&omit_ip_segment(), path),
            "lit" => fp_project_ip_segment(&lit_ip_segment(), path),
            _ => None,
        },
        "IPPoolGroup" => match op {
            "zero" => fp_project_ip_pool_group(&IPPoolGroup::default(), path),
            "empty" => fp_project_ip_pool_group(&empty_ip_pool_group(), path),
            "full" => fp_project_ip_pool_group(&full_ip_pool_group(), path),
            "omit" => fp_project_ip_pool_group(&omit_ip_pool_group(), path),
            "lit" => fp_project_ip_pool_group(&lit_ip_pool_group(), path),
            _ => None,
        },
        "SSLConfig" => match op {
            "zero" => fp_project_ssl_config(&SSLConfig::default(), path),
            "empty" => fp_project_ssl_config(&empty_ssl_config(), path),
            "full" => fp_project_ssl_config(&full_ssl_config(), path),
            "omit" => fp_project_ssl_config(&omit_ssl_config(), path),
            "lit" => fp_project_ssl_config(&lit_ssl_config(), path),
            _ => None,
        },
        "OVNExternalConfig" => match op {
            "zero" => fp_project_ovn_external_config(&OVNExternalConfig::default(), path),
            "empty" => fp_project_ovn_external_config(&empty_ovn_external_config(), path),
            "full" => fp_project_ovn_external_config(&full_ovn_external_config(), path),
            "omit" => fp_project_ovn_external_config(&omit_ovn_external_config(), path),
            "lit" => fp_project_ovn_external_config(&lit_ovn_external_config(), path),
            _ => None,
        },
        "OVNExternalHostSpec" => match op {
            "zero" => fp_project_ovn_external_host_spec(&OVNExternalHostSpec::default(), path),
            "empty" => fp_project_ovn_external_host_spec(&empty_ovn_external_host_spec(), path),
            "full" => fp_project_ovn_external_host_spec(&full_ovn_external_host_spec(), path),
            "omit" => fp_project_ovn_external_host_spec(&omit_ovn_external_host_spec(), path),
            "lit" => fp_project_ovn_external_host_spec(&lit_ovn_external_host_spec(), path),
            _ => None,
        },
        "OVNExternalHostRoute" => match op {
            "zero" => fp_project_ovn_external_host_route(&OVNExternalHostRoute::default(), path),
            "empty" => fp_project_ovn_external_host_route(&empty_ovn_external_host_route(), path),
            "full" => fp_project_ovn_external_host_route(&full_ovn_external_host_route(), path),
            "omit" => fp_project_ovn_external_host_route(&omit_ovn_external_host_route(), path),
            "lit" => fp_project_ovn_external_host_route(&lit_ovn_external_host_route(), path),
            _ => None,
        },
        "SecGroup" => match op {
            "zero" => fp_project_sec_group(&SecGroup::default(), path),
            "empty" => fp_project_sec_group(&empty_sec_group(), path),
            "full" => fp_project_sec_group(&full_sec_group(), path),
            "omit" => fp_project_sec_group(&omit_sec_group(), path),
            "lit" => fp_project_sec_group(&lit_sec_group(), path),
            _ => None,
        },
        "SecGroupRule" => match op {
            "zero" => fp_project_sec_group_rule(&SecGroupRule::default(), path),
            "empty" => fp_project_sec_group_rule(&empty_sec_group_rule(), path),
            "full" => fp_project_sec_group_rule(&full_sec_group_rule(), path),
            "omit" => fp_project_sec_group_rule(&omit_sec_group_rule(), path),
            "lit" => fp_project_sec_group_rule(&lit_sec_group_rule(), path),
            _ => None,
        },
        _ => None,
    }
}
