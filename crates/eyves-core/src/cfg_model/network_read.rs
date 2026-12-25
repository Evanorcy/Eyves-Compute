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

//! `network.rs`'s structs on the read side. Split off because `container.rs` is already
//! 1,137 lines and nine more arms per field would put it past the review limit (RD-6).

use crate::cfg_model::{IPGroup, IPPoolGroup, IPSegment, OVNExternalConfig, OVNExternalHostRoute, OVNExternalHostSpec, SSLConfig, SecGroup, SecGroupRule, VPC, VPCHostOverlay, VPCHostStatus, VPCSubnet};
use crate::godecode::{Decode, Read};

/// `VPC` as `encoding/json` *decodes* it (`vpc.go:28`).
///
/// `KEYS` is 22 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for VPC {
    const NAME: &'static str = "VPC";
    const TYPE: &'static str = "config.VPC";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "tenant",
        "cidr",
        "gateway",
        "prefix_bits",
        "ipv6_cidr",
        "ipv6_gateway",
        "serial",
        "node_ids",
        "description",
        "created_at",
        "backend",
        "default_network",
        "egress",
        "overlay_underlay",
        "peers",
        "subnets",
        "mtu",
        "overlay_local",
        "overlay_peers",
        "overlay_no_gateway",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`vpc.go:29`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`vpc.go:30`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Tenant` — `json:"tenant"` (`vpc.go:32`): `string`
            2 => d.string(&mut self.tenant, "string"),
            // `CIDR` — `json:"cidr"` (`vpc.go:34`): `string`
            3 => d.string(&mut self.cidr, "string"),
            // `Gateway` — `json:"gateway"` (`vpc.go:37`): `string`
            4 => d.string(&mut self.gateway, "string"),
            // `PrefixBits` — `json:"prefix_bits"` (`vpc.go:38`): `int`
            5 => d.int(&mut self.prefix_bits, "int"),
            // `IPv6CIDR` — `json:"ipv6_cidr"` (`vpc.go:41`): `string`
            6 => d.string(&mut self.ipv6_cidr, "string"),
            // `IPv6Gateway` — `json:"ipv6_gateway"` (`vpc.go:42`): `string`
            7 => d.string(&mut self.ipv6_gateway, "string"),
            // `Serial` — `json:"serial"` (`vpc.go:45`): `int`
            8 => d.int(&mut self.serial, "int"),
            // `NodeIDs` — `json:"node_ids"` (`vpc.go:46`): `[]string`
            9 => d.strings(&mut self.node_ids, "[]string"),
            // `Description` — `json:"description"` (`vpc.go:47`): `string`
            10 => d.string(&mut self.description, "string"),
            // `CreatedAt` — `json:"created_at"` (`vpc.go:48`): `string`
            11 => d.string(&mut self.created_at, "string"),
            // `Backend` — `json:"backend"` (`vpc.go:52`): `string`
            12 => d.string(&mut self.backend, "string"),
            // `DefaultNetwork` — `json:"default_network"` (`vpc.go:57`): `bool`
            13 => d.bool_(&mut self.default_network, "bool"),
            // `Egress` — `json:"egress"` (`vpc.go:62`): `bool`
            14 => d.bool_(&mut self.egress, "bool"),
            // `OverlayUnderlay` — `json:"overlay_underlay"` (`vpc.go:72`): `string`
            15 => d.string(&mut self.overlay_underlay, "string"),
            // `Peers` — `json:"peers"` (`vpc.go:78`): `[]string`
            16 => d.strings(&mut self.peers, "[]string"),
            // `Subnets` — `json:"subnets"` (`vpc.go:82`): `[]VPCSubnet`
            17 => d.struct_vec(&mut self.subnets, "[]config.VPCSubnet"),
            // `MTU` — `json:"mtu"` (`vpc.go:86`): `int`
            18 => d.int(&mut self.mtu, "int"),
            // `OverlayLocal` — `json:"overlay_local"` (`vpc.go:92`): `string`
            19 => d.string(&mut self.overlay_local, "string"),
            // `OverlayPeers` — `json:"overlay_peers"` (`vpc.go:93`): `[]string`
            20 => d.strings(&mut self.overlay_peers, "[]string"),
            // `OverlayNoGateway` — `json:"overlay_no_gateway"` (`vpc.go:103`): `bool`
            21 => d.bool_(&mut self.overlay_no_gateway, "bool"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `VPCHostStatus` as `encoding/json` *decodes* it (`vpc.go:116`).
///
/// `KEYS` is 6 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for VPCHostStatus {
    const NAME: &'static str = "VPCHostStatus";
    const TYPE: &'static str = "config.VPCHostStatus";
    const KEYS: &'static [&'static str] = &[
        "bridge",
        "exists",
        "gateway",
        "gateways",
        "gateway6",
        "overlay",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Bridge` — `json:"bridge"` (`vpc.go:117`): `string`
            0 => d.string(&mut self.bridge, "string"),
            // `Exists` — `json:"exists"` (`vpc.go:118`): `bool`
            1 => d.bool_(&mut self.exists, "bool"),
            // `Gateway` — `json:"gateway"` (`vpc.go:119`): `string`
            2 => d.string(&mut self.gateway, "string"),
            // `Gateways` — `json:"gateways"` (`vpc.go:122`): `[]string`
            3 => d.strings(&mut self.gateways, "[]string"),
            // `Gateway6` — `json:"gateway6"` (`vpc.go:125`): `string`
            4 => d.string(&mut self.gateway6, "string"),
            // `Overlay` — `json:"overlay"` (`vpc.go:126`): `*VPCHostOverlay`
            5 => d.ptr_struct(&mut self.overlay),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `VPCHostOverlay` as `encoding/json` *decodes* it (`vpc.go:131`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for VPCHostOverlay {
    const NAME: &'static str = "VPCHostOverlay";
    const TYPE: &'static str = "config.VPCHostOverlay";
    const KEYS: &'static [&'static str] = &[
        "exists",
        "vni",
        "local",
        "peers",
        "error",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Exists` — `json:"exists"` (`vpc.go:132`): `bool`
            0 => d.bool_(&mut self.exists, "bool"),
            // `VNI` — `json:"vni"` (`vpc.go:133`): `int`
            1 => d.int(&mut self.vni, "int"),
            // `Local` — `json:"local"` (`vpc.go:134`): `string`
            2 => d.string(&mut self.local, "string"),
            // `Peers` — `json:"peers"` (`vpc.go:135`): `[]string`
            3 => d.strings(&mut self.peers, "[]string"),
            // `Error` — `json:"error"` (`vpc.go:136`): `string`
            4 => d.string(&mut self.error, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `VPCSubnet` as `encoding/json` *decodes* it (`vpc.go:809`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for VPCSubnet {
    const NAME: &'static str = "VPCSubnet";
    const TYPE: &'static str = "config.VPCSubnet";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "cidr",
        "gateway",
        "prefix_bits",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`vpc.go:810`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`vpc.go:811`): `string`
            1 => d.string(&mut self.name, "string"),
            // `CIDR` — `json:"cidr"` (`vpc.go:812`): `string`
            2 => d.string(&mut self.cidr, "string"),
            // `Gateway` — `json:"gateway"` (`vpc.go:813`): `string`
            3 => d.string(&mut self.gateway, "string"),
            // `PrefixBits` — `json:"prefix_bits"` (`vpc.go:814`): `int`
            4 => d.int(&mut self.prefix_bits, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `IPGroup` as `encoding/json` *decodes* it (`config.go:2315`).
///
/// `KEYS` is 7 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for IPGroup {
    const NAME: &'static str = "IPGroup";
    const TYPE: &'static str = "config.IPGroup";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "fault_open",
        "enable",
        "standby",
        "auto_failover",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2316`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2317`): `string`
            1 => d.string(&mut self.name, "string"),
            // `FaultOpen` — `json:"fault_open"` (`config.go:2318`): `string`
            2 => d.string(&mut self.fault_open, "string"),
            // `Enable` — `json:"enable"` (`config.go:2319`): `[]string`
            3 => d.strings(&mut self.enable, "[]string"),
            // `Standby` — `json:"standby"` (`config.go:2320`): `[]string`
            4 => d.strings(&mut self.standby, "[]string"),
            // `AutoFailover` — `json:"auto_failover"` (`config.go:2322`): `bool`
            5 => d.bool_(&mut self.auto_failover, "bool"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2323`): `string`
            6 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `IPSegment` as `encoding/json` *decodes* it (`config.go:2331`).
///
/// `KEYS` is 15 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for IPSegment {
    const NAME: &'static str = "IPSegment";
    const TYPE: &'static str = "config.IPSegment";
    const KEYS: &'static [&'static str] = &[
        "id",
        "kind",
        "name",
        "start",
        "end",
        "addresses",
        "prefix",
        "gateway",
        "mask",
        "prefix_len",
        "dns1",
        "dns2",
        "node_ids",
        "description",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2332`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Kind` — `json:"kind"` (`config.go:2333`): `string`
            1 => d.string(&mut self.kind, "string"),
            // `Name` — `json:"name"` (`config.go:2334`): `string`
            2 => d.string(&mut self.name, "string"),
            // `Start` — `json:"start"` (`config.go:2337`): `string`
            3 => d.string(&mut self.start, "string"),
            // `End` — `json:"end"` (`config.go:2338`): `string`
            4 => d.string(&mut self.end, "string"),
            // `Addresses` — `json:"addresses"` (`config.go:2339`): `[]string`
            5 => d.strings(&mut self.addresses, "[]string"),
            // `Prefix` — `json:"prefix"` (`config.go:2341`): `string`
            6 => d.string(&mut self.prefix, "string"),
            // `Gateway` — `json:"gateway"` (`config.go:2343`): `string`
            7 => d.string(&mut self.gateway, "string"),
            // `Mask` — `json:"mask"` (`config.go:2344`): `string`
            8 => d.string(&mut self.mask, "string"),
            // `PrefixLen` — `json:"prefix_len"` (`config.go:2345`): `int`
            9 => d.int(&mut self.prefix_len, "int"),
            // `DNS1` — `json:"dns1"` (`config.go:2346`): `string`
            10 => d.string(&mut self.dns1, "string"),
            // `DNS2` — `json:"dns2"` (`config.go:2347`): `string`
            11 => d.string(&mut self.dns2, "string"),
            // `NodeIDs` — `json:"node_ids"` (`config.go:2349`): `[]string`
            12 => d.strings(&mut self.node_ids, "[]string"),
            // `Description` — `json:"description"` (`config.go:2350`): `string`
            13 => d.string(&mut self.description, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2351`): `string`
            14 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `IPPoolGroup` as `encoding/json` *decodes* it (`config.go:2356`).
///
/// `KEYS` is 6 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for IPPoolGroup {
    const NAME: &'static str = "IPPoolGroup";
    const TYPE: &'static str = "config.IPPoolGroup";
    const KEYS: &'static [&'static str] = &[
        "id",
        "kind",
        "name",
        "description",
        "segment_ids",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2357`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Kind` — `json:"kind"` (`config.go:2358`): `string`
            1 => d.string(&mut self.kind, "string"),
            // `Name` — `json:"name"` (`config.go:2359`): `string`
            2 => d.string(&mut self.name, "string"),
            // `Description` — `json:"description"` (`config.go:2360`): `string`
            3 => d.string(&mut self.description, "string"),
            // `SegmentIDs` — `json:"segment_ids"` (`config.go:2361`): `[]string`
            4 => d.strings(&mut self.segment_ids, "[]string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2362`): `string`
            5 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `SSLConfig` as `encoding/json` *decodes* it (`config.go:1669`).
///
/// `KEYS` is 9 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for SSLConfig {
    const NAME: &'static str = "SSLConfig";
    const TYPE: &'static str = "config.SSLConfig";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "mode",
        "target",
        "email",
        "cert_path",
        "key_path",
        "last_issued_at",
        "last_error",
        "http_redirect_port",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`config.go:1670`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `Mode` — `json:"mode"` (`config.go:1671`): `string`
            1 => d.string(&mut self.mode, "string"),
            // `Target` — `json:"target"` (`config.go:1672`): `string`
            2 => d.string(&mut self.target, "string"),
            // `Email` — `json:"email"` (`config.go:1673`): `string`
            3 => d.string(&mut self.email, "string"),
            // `CertPath` — `json:"cert_path"` (`config.go:1674`): `string`
            4 => d.string(&mut self.cert_path, "string"),
            // `KeyPath` — `json:"key_path"` (`config.go:1675`): `string`
            5 => d.string(&mut self.key_path, "string"),
            // `LastIssuedAt` — `json:"last_issued_at"` (`config.go:1676`): `string`
            6 => d.string(&mut self.last_issued_at, "string"),
            // `LastError` — `json:"last_error"` (`config.go:1677`): `string`
            7 => d.string(&mut self.last_error, "string"),
            // `HTTPRedirectPort` — `json:"http_redirect_port"` (`config.go:1683`): `int`
            8 => d.int(&mut self.http_redirect_port, "int"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `OVNExternalConfig` as `encoding/json` *decodes* it (`config.go:2769`).
///
/// `KEYS` is 7 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for OVNExternalConfig {
    const NAME: &'static str = "OVNExternalConfig";
    const TYPE: &'static str = "config.OVNExternalConfig";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "switch_name",
        "bridge",
        "router_ip",
        "gateway",
        "chassis",
        "gateway_nodes",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`config.go:2770`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `SwitchName` — `json:"switch_name"` (`config.go:2771`): `string`
            1 => d.string(&mut self.switch_name, "string"),
            // `Bridge` — `json:"bridge"` (`config.go:2773`): `string`
            2 => d.string(&mut self.bridge, "string"),
            // `RouterIP` — `json:"router_ip"` (`config.go:2774`): `string`
            3 => d.string(&mut self.router_ip, "string"),
            // `Gateway` — `json:"gateway"` (`config.go:2775`): `string`
            4 => d.string(&mut self.gateway, "string"),
            // `Chassis` — `json:"chassis"` (`config.go:2776`): `[]string`
            5 => d.strings(&mut self.chassis, "[]string"),
            // `GatewayNodes` — `json:"gateway_nodes"` (`config.go:2780`): `[]string`
            6 => d.strings(&mut self.gateway_nodes, "[]string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `OVNExternalHostSpec` as `encoding/json` *decodes* it (`config.go:6796`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for OVNExternalHostSpec {
    const NAME: &'static str = "OVNExternalHostSpec";
    const TYPE: &'static str = "config.OVNExternalHostSpec";
    const KEYS: &'static [&'static str] = &[
        "switch_name",
        "bridge",
        "router_ip",
        "host_ip",
        "routes",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `SwitchName` — `json:"switch_name"` (`config.go:6797`): `string`
            0 => d.string(&mut self.switch_name, "string"),
            // `Bridge` — `json:"bridge"` (`config.go:6798`): `string`
            1 => d.string(&mut self.bridge, "string"),
            // `RouterIP` — `json:"router_ip"` (`config.go:6799`): `string`
            2 => d.string(&mut self.router_ip, "string"),
            // `HostIP` — `json:"host_ip"` (`config.go:6800`): `string`
            3 => d.string(&mut self.host_ip, "string"),
            // `Routes` — `json:"routes"` (`config.go:6801`): `[]OVNExternalHostRoute`
            4 => d.struct_vec(&mut self.routes, "[]config.OVNExternalHostRoute"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `OVNExternalHostRoute` as `encoding/json` *decodes* it (`config.go:6805`).
///
/// `KEYS` is 2 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for OVNExternalHostRoute {
    const NAME: &'static str = "OVNExternalHostRoute";
    const TYPE: &'static str = "config.OVNExternalHostRoute";
    const KEYS: &'static [&'static str] = &[
        "subnet",
        "via",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Subnet` — `json:"subnet"` (`config.go:6806`): `string`
            0 => d.string(&mut self.subnet, "string"),
            // `Via` — `json:"via"` (`config.go:6807`): `string`
            1 => d.string(&mut self.via, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `Group` as `encoding/json` *decodes* it (`secgroup.go:55`).
///
/// `KEYS` is 4 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for SecGroup {
    const NAME: &'static str = "Group";
    const TYPE: &'static str = "secgroup.Group";
    const KEYS: &'static [&'static str] = &[
        "id",
        "tenant_id",
        "name",
        "default_action",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`secgroup.go:56`): `string`
            0 => d.string(&mut self.id, "string"),
            // `TenantID` — `json:"tenant_id"` (`secgroup.go:57`): `string`
            1 => d.string(&mut self.tenant_id, "string"),
            // `Name` — `json:"name"` (`secgroup.go:58`): `string`
            2 => d.string(&mut self.name, "string"),
            // `DefaultAction` — `json:"default_action"` (`secgroup.go:59`): `Action`
            3 => d.string(&mut self.default_action, "secgroup.Action"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `Rule` as `encoding/json` *decodes* it (`secgroup.go:63`).
///
/// `KEYS` is 12 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for SecGroupRule {
    const NAME: &'static str = "Rule";
    const TYPE: &'static str = "secgroup.Rule";
    const KEYS: &'static [&'static str] = &[
        "id",
        "group_id",
        "direction",
        "protocol",
        "src_mask",
        "dst_mask",
        "src_port",
        "dst_port",
        "dst_port_end",
        "action",
        "priority",
        "description",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`secgroup.go:64`): `string`
            0 => d.string(&mut self.id, "string"),
            // `GroupID` — `json:"group_id"` (`secgroup.go:65`): `string`
            1 => d.string(&mut self.group_id, "string"),
            // `Direction` — `json:"direction"` (`secgroup.go:66`): `Direction`
            2 => d.string(&mut self.direction, "secgroup.Direction"),
            // `Protocol` — `json:"protocol"` (`secgroup.go:67`): `Protocol`
            3 => d.string(&mut self.protocol, "secgroup.Protocol"),
            // `SrcMask` — `json:"src_mask"` (`secgroup.go:68`): `string`
            4 => d.string(&mut self.src_mask, "string"),
            // `DstMask` — `json:"dst_mask"` (`secgroup.go:69`): `string`
            5 => d.string(&mut self.dst_mask, "string"),
            // `SrcPort` — `json:"src_port"` (`secgroup.go:70`): `int`
            6 => d.int(&mut self.src_port, "int"),
            // `DstPort` — `json:"dst_port"` (`secgroup.go:71`): `int`
            7 => d.int(&mut self.dst_port, "int"),
            // `DstPortEnd` — `json:"dst_port_end"` (`secgroup.go:75`): `int`
            8 => d.int(&mut self.dst_port_end, "int"),
            // `Action` — `json:"action"` (`secgroup.go:76`): `Action`
            9 => d.string(&mut self.action, "secgroup.Action"),
            // `Priority` — `json:"priority"` (`secgroup.go:77`): `int`
            10 => d.int(&mut self.priority, "int"),
            // `Description` — `json:"description"` (`secgroup.go:78`): `string`
            11 => d.string(&mut self.description, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}
