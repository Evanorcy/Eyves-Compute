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

//! VPCs, IP pools, SSL material, the OVN bridge and the security groups.

use crate::goenc;
use crate::gojson;
use crate::cfg_model::{Action, Direction, Protocol};

/// `VPC` as upstream declares it at `vpc.go:28`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VPC {
    /// `ID` — `json:"id"` (`vpc.go:29`).
    pub id: String,
    /// `Name` — `json:"name"` (`vpc.go:30`).
    pub name: String,
    /// `Tenant` — `json:"tenant",omitempty` (`vpc.go:32`).
    pub tenant: String,
    /// `CIDR` — `json:"cidr"` (`vpc.go:34`).
    pub cidr: String,
    /// `Gateway` — `json:"gateway"` (`vpc.go:37`).
    pub gateway: String,
    /// `PrefixBits` — `json:"prefix_bits"` (`vpc.go:38`).
    pub prefix_bits: i64,
    /// `IPv6CIDR` — `json:"ipv6_cidr",omitempty` (`vpc.go:41`).
    pub ipv6_cidr: String,
    /// `IPv6Gateway` — `json:"ipv6_gateway",omitempty` (`vpc.go:42`).
    pub ipv6_gateway: String,
    /// `Serial` — `json:"serial"` (`vpc.go:45`).
    pub serial: i64,
    /// `NodeIDs` — `json:"node_ids",omitempty` (`vpc.go:46`).
    pub node_ids: Option<Vec<String>>,
    /// `Description` — `json:"description",omitempty` (`vpc.go:47`).
    pub description: String,
    /// `CreatedAt` — `json:"created_at",omitempty` (`vpc.go:48`).
    pub created_at: String,
    /// `Backend` — `json:"backend",omitempty` (`vpc.go:52`).
    pub backend: String,
    /// `DefaultNetwork` — `json:"default_network",omitempty` (`vpc.go:57`).
    pub default_network: bool,
    /// `Egress` — `json:"egress",omitempty` (`vpc.go:62`).
    pub egress: bool,
    /// `OverlayUnderlay` — `json:"overlay_underlay",omitempty` (`vpc.go:72`).
    pub overlay_underlay: String,
    /// `Peers` — `json:"peers",omitempty` (`vpc.go:78`).
    pub peers: Option<Vec<String>>,
    /// `Subnets` — `json:"subnets",omitempty` (`vpc.go:82`).
    pub subnets: Option<Vec<VPCSubnet>>,
    /// `MTU` — `json:"mtu",omitempty` (`vpc.go:86`).
    pub mtu: i64,
    /// `OverlayLocal` — `json:"overlay_local",omitempty` (`vpc.go:92`).
    pub overlay_local: String,
    /// `OverlayPeers` — `json:"overlay_peers",omitempty` (`vpc.go:93`).
    pub overlay_peers: Option<Vec<String>>,
    /// `OverlayNoGateway` — `json:"overlay_no_gateway",omitempty` (`vpc.go:103`).
    pub overlay_no_gateway: bool,
}

impl VPC {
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
        if !self.tenant.is_empty() {
            goenc::key(out, &mut first, "tenant");
            goenc::string(out, self.tenant.as_bytes());
        }
        goenc::key(out, &mut first, "cidr");
        goenc::string(out, self.cidr.as_bytes());
        goenc::key(out, &mut first, "gateway");
        goenc::string(out, self.gateway.as_bytes());
        goenc::key(out, &mut first, "prefix_bits");
        goenc::int(out, self.prefix_bits);
        if !self.ipv6_cidr.is_empty() {
            goenc::key(out, &mut first, "ipv6_cidr");
            goenc::string(out, self.ipv6_cidr.as_bytes());
        }
        if !self.ipv6_gateway.is_empty() {
            goenc::key(out, &mut first, "ipv6_gateway");
            goenc::string(out, self.ipv6_gateway.as_bytes());
        }
        goenc::key(out, &mut first, "serial");
        goenc::int(out, self.serial);
        if let Some(v) = self.node_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "node_ids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if !self.description.is_empty() {
            goenc::key(out, &mut first, "description");
            goenc::string(out, self.description.as_bytes());
        }
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        if !self.backend.is_empty() {
            goenc::key(out, &mut first, "backend");
            goenc::string(out, self.backend.as_bytes());
        }
        if self.default_network {
            goenc::key(out, &mut first, "default_network");
            goenc::bool_(out, self.default_network);
        }
        if self.egress {
            goenc::key(out, &mut first, "egress");
            goenc::bool_(out, self.egress);
        }
        if !self.overlay_underlay.is_empty() {
            goenc::key(out, &mut first, "overlay_underlay");
            goenc::string(out, self.overlay_underlay.as_bytes());
        }
        if let Some(v) = self.peers.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "peers");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if let Some(v) = self.subnets.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "subnets");
            goenc::array(out, v.as_slice(), VPCSubnet::write_json)?;
        }
        if self.mtu != 0 {
            goenc::key(out, &mut first, "mtu");
            goenc::int(out, self.mtu);
        }
        if !self.overlay_local.is_empty() {
            goenc::key(out, &mut first, "overlay_local");
            goenc::string(out, self.overlay_local.as_bytes());
        }
        if let Some(v) = self.overlay_peers.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "overlay_peers");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if self.overlay_no_gateway {
            goenc::key(out, &mut first, "overlay_no_gateway");
            goenc::bool_(out, self.overlay_no_gateway);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `VPCHostStatus` as upstream declares it at `vpc.go:116`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VPCHostStatus {
    /// `Bridge` — `json:"bridge",omitempty` (`vpc.go:117`).
    pub bridge: String,
    /// `Exists` — `json:"exists"` (`vpc.go:118`).
    pub exists: bool,
    /// `Gateway` — `json:"gateway",omitempty` (`vpc.go:119`).
    pub gateway: String,
    /// `Gateways` — `json:"gateways",omitempty` (`vpc.go:122`).
    pub gateways: Option<Vec<String>>,
    /// `Gateway6` — `json:"gateway6",omitempty` (`vpc.go:125`).
    pub gateway6: String,
    /// `Overlay` — `json:"overlay",omitempty` (`vpc.go:126`).
    pub overlay: Option<Box<VPCHostOverlay>>,
}

impl VPCHostStatus {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        if !self.bridge.is_empty() {
            goenc::key(out, &mut first, "bridge");
            goenc::string(out, self.bridge.as_bytes());
        }
        goenc::key(out, &mut first, "exists");
        goenc::bool_(out, self.exists);
        if !self.gateway.is_empty() {
            goenc::key(out, &mut first, "gateway");
            goenc::string(out, self.gateway.as_bytes());
        }
        if let Some(v) = self.gateways.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "gateways");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if !self.gateway6.is_empty() {
            goenc::key(out, &mut first, "gateway6");
            goenc::string(out, self.gateway6.as_bytes());
        }
        if let Some(v) = self.overlay.as_ref() {
            goenc::key(out, &mut first, "overlay");
            v.write_json(out)?;
        }
        out.push(b'}');
        Ok(())
    }
}

/// `VPCHostOverlay` as upstream declares it at `vpc.go:131`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VPCHostOverlay {
    /// `Exists` — `json:"exists"` (`vpc.go:132`).
    pub exists: bool,
    /// `VNI` — `json:"vni",omitempty` (`vpc.go:133`).
    pub vni: i64,
    /// `Local` — `json:"local",omitempty` (`vpc.go:134`).
    pub local: String,
    /// `Peers` — `json:"peers",omitempty` (`vpc.go:135`).
    pub peers: Option<Vec<String>>,
    /// `Error` — `json:"error",omitempty` (`vpc.go:136`).
    pub error: String,
}

impl VPCHostOverlay {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "exists");
        goenc::bool_(out, self.exists);
        if self.vni != 0 {
            goenc::key(out, &mut first, "vni");
            goenc::int(out, self.vni);
        }
        if !self.local.is_empty() {
            goenc::key(out, &mut first, "local");
            goenc::string(out, self.local.as_bytes());
        }
        if let Some(v) = self.peers.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "peers");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if !self.error.is_empty() {
            goenc::key(out, &mut first, "error");
            goenc::string(out, self.error.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `VPCSubnet` as upstream declares it at `vpc.go:809`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VPCSubnet {
    /// `ID` — `json:"id",omitempty` (`vpc.go:810`).
    pub id: String,
    /// `Name` — `json:"name",omitempty` (`vpc.go:811`).
    pub name: String,
    /// `CIDR` — `json:"cidr"` (`vpc.go:812`).
    pub cidr: String,
    /// `Gateway` — `json:"gateway"` (`vpc.go:813`).
    pub gateway: String,
    /// `PrefixBits` — `json:"prefix_bits"` (`vpc.go:814`).
    pub prefix_bits: i64,
}

impl VPCSubnet {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        if !self.id.is_empty() {
            goenc::key(out, &mut first, "id");
            goenc::string(out, self.id.as_bytes());
        }
        if !self.name.is_empty() {
            goenc::key(out, &mut first, "name");
            goenc::string(out, self.name.as_bytes());
        }
        goenc::key(out, &mut first, "cidr");
        goenc::string(out, self.cidr.as_bytes());
        goenc::key(out, &mut first, "gateway");
        goenc::string(out, self.gateway.as_bytes());
        goenc::key(out, &mut first, "prefix_bits");
        goenc::int(out, self.prefix_bits);
        out.push(b'}');
        Ok(())
    }
}

/// `IPGroup` as upstream declares it at `config.go:2315`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IPGroup {
    /// `ID` — `json:"id"` (`config.go:2316`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2317`).
    pub name: String,
    /// `FaultOpen` — `json:"fault_open",omitempty` (`config.go:2318`).
    pub fault_open: String,
    /// `Enable` — `json:"enable",omitempty` (`config.go:2319`).
    pub enable: Option<Vec<String>>,
    /// `Standby` — `json:"standby",omitempty` (`config.go:2320`).
    pub standby: Option<Vec<String>>,
    /// `AutoFailover` — `json:"auto_failover",omitempty` (`config.go:2322`).
    pub auto_failover: bool,
    /// `CreatedAt` — `json:"created_at",omitempty` (`config.go:2323`).
    pub created_at: String,
}

impl IPGroup {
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
        if !self.fault_open.is_empty() {
            goenc::key(out, &mut first, "fault_open");
            goenc::string(out, self.fault_open.as_bytes());
        }
        if let Some(v) = self.enable.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "enable");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if let Some(v) = self.standby.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "standby");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if self.auto_failover {
            goenc::key(out, &mut first, "auto_failover");
            goenc::bool_(out, self.auto_failover);
        }
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `IPSegment` as upstream declares it at `config.go:2331`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IPSegment {
    /// `ID` — `json:"id"` (`config.go:2332`).
    pub id: String,
    /// `Kind` — `json:"kind"` (`config.go:2333`).
    pub kind: String,
    /// `Name` — `json:"name"` (`config.go:2334`).
    pub name: String,
    /// `Start` — `json:"start",omitempty` (`config.go:2337`).
    pub start: String,
    /// `End` — `json:"end",omitempty` (`config.go:2338`).
    pub end: String,
    /// `Addresses` — `json:"addresses",omitempty` (`config.go:2339`).
    pub addresses: Option<Vec<String>>,
    /// `Prefix` — `json:"prefix",omitempty` (`config.go:2341`).
    pub prefix: String,
    /// `Gateway` — `json:"gateway",omitempty` (`config.go:2343`).
    pub gateway: String,
    /// `Mask` — `json:"mask",omitempty` (`config.go:2344`).
    pub mask: String,
    /// `PrefixLen` — `json:"prefix_len",omitempty` (`config.go:2345`).
    pub prefix_len: i64,
    /// `DNS1` — `json:"dns1",omitempty` (`config.go:2346`).
    pub dns1: String,
    /// `DNS2` — `json:"dns2",omitempty` (`config.go:2347`).
    pub dns2: String,
    /// `NodeIDs` — `json:"node_ids",omitempty` (`config.go:2349`).
    pub node_ids: Option<Vec<String>>,
    /// `Description` — `json:"description",omitempty` (`config.go:2350`).
    pub description: String,
    /// `CreatedAt` — `json:"created_at",omitempty` (`config.go:2351`).
    pub created_at: String,
}

impl IPSegment {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "kind");
        goenc::string(out, self.kind.as_bytes());
        goenc::key(out, &mut first, "name");
        goenc::string(out, self.name.as_bytes());
        if !self.start.is_empty() {
            goenc::key(out, &mut first, "start");
            goenc::string(out, self.start.as_bytes());
        }
        if !self.end.is_empty() {
            goenc::key(out, &mut first, "end");
            goenc::string(out, self.end.as_bytes());
        }
        if let Some(v) = self.addresses.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "addresses");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if !self.prefix.is_empty() {
            goenc::key(out, &mut first, "prefix");
            goenc::string(out, self.prefix.as_bytes());
        }
        if !self.gateway.is_empty() {
            goenc::key(out, &mut first, "gateway");
            goenc::string(out, self.gateway.as_bytes());
        }
        if !self.mask.is_empty() {
            goenc::key(out, &mut first, "mask");
            goenc::string(out, self.mask.as_bytes());
        }
        if self.prefix_len != 0 {
            goenc::key(out, &mut first, "prefix_len");
            goenc::int(out, self.prefix_len);
        }
        if !self.dns1.is_empty() {
            goenc::key(out, &mut first, "dns1");
            goenc::string(out, self.dns1.as_bytes());
        }
        if !self.dns2.is_empty() {
            goenc::key(out, &mut first, "dns2");
            goenc::string(out, self.dns2.as_bytes());
        }
        if let Some(v) = self.node_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "node_ids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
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

/// `IPPoolGroup` as upstream declares it at `config.go:2356`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IPPoolGroup {
    /// `ID` — `json:"id"` (`config.go:2357`).
    pub id: String,
    /// `Kind` — `json:"kind"` (`config.go:2358`).
    pub kind: String,
    /// `Name` — `json:"name"` (`config.go:2359`).
    pub name: String,
    /// `Description` — `json:"description",omitempty` (`config.go:2360`).
    pub description: String,
    /// `SegmentIDs` — `json:"segment_ids",omitempty` (`config.go:2361`).
    pub segment_ids: Option<Vec<String>>,
    /// `CreatedAt` — `json:"created_at",omitempty` (`config.go:2362`).
    pub created_at: String,
}

impl IPPoolGroup {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "kind");
        goenc::string(out, self.kind.as_bytes());
        goenc::key(out, &mut first, "name");
        goenc::string(out, self.name.as_bytes());
        if !self.description.is_empty() {
            goenc::key(out, &mut first, "description");
            goenc::string(out, self.description.as_bytes());
        }
        if let Some(v) = self.segment_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "segment_ids");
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

/// `SSLConfig` as upstream declares it at `config.go:1669`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SSLConfig {
    /// `Enabled` — `json:"enabled"` (`config.go:1670`).
    pub enabled: bool,
    /// `Mode` — `json:"mode"` (`config.go:1671`).
    pub mode: String,
    /// `Target` — `json:"target"` (`config.go:1672`).
    pub target: String,
    /// `Email` — `json:"email",omitempty` (`config.go:1673`).
    pub email: String,
    /// `CertPath` — `json:"cert_path",omitempty` (`config.go:1674`).
    pub cert_path: String,
    /// `KeyPath` — `json:"key_path",omitempty` (`config.go:1675`).
    pub key_path: String,
    /// `LastIssuedAt` — `json:"last_issued_at",omitempty` (`config.go:1676`).
    pub last_issued_at: String,
    /// `LastError` — `json:"last_error",omitempty` (`config.go:1677`).
    pub last_error: String,
    /// `HTTPRedirectPort` — `json:"http_redirect_port",omitempty` (`config.go:1683`).
    pub http_redirect_port: i64,
}

impl SSLConfig {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "mode");
        goenc::string(out, self.mode.as_bytes());
        goenc::key(out, &mut first, "target");
        goenc::string(out, self.target.as_bytes());
        if !self.email.is_empty() {
            goenc::key(out, &mut first, "email");
            goenc::string(out, self.email.as_bytes());
        }
        if !self.cert_path.is_empty() {
            goenc::key(out, &mut first, "cert_path");
            goenc::string(out, self.cert_path.as_bytes());
        }
        if !self.key_path.is_empty() {
            goenc::key(out, &mut first, "key_path");
            goenc::string(out, self.key_path.as_bytes());
        }
        if !self.last_issued_at.is_empty() {
            goenc::key(out, &mut first, "last_issued_at");
            goenc::string(out, self.last_issued_at.as_bytes());
        }
        if !self.last_error.is_empty() {
            goenc::key(out, &mut first, "last_error");
            goenc::string(out, self.last_error.as_bytes());
        }
        if self.http_redirect_port != 0 {
            goenc::key(out, &mut first, "http_redirect_port");
            goenc::int(out, self.http_redirect_port);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `OVNExternalConfig` as upstream declares it at `config.go:2769`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OVNExternalConfig {
    /// `Enabled` — `json:"enabled"` (`config.go:2770`).
    pub enabled: bool,
    /// `SwitchName` — `json:"switch_name",omitempty` (`config.go:2771`).
    pub switch_name: String,
    /// `Bridge` — `json:"bridge",omitempty` (`config.go:2773`).
    pub bridge: String,
    /// `RouterIP` — `json:"router_ip",omitempty` (`config.go:2774`).
    pub router_ip: String,
    /// `Gateway` — `json:"gateway",omitempty` (`config.go:2775`).
    pub gateway: String,
    /// `Chassis` — `json:"chassis",omitempty` (`config.go:2776`).
    pub chassis: Option<Vec<String>>,
    /// `GatewayNodes` — `json:"gateway_nodes",omitempty` (`config.go:2780`).
    pub gateway_nodes: Option<Vec<String>>,
}

impl OVNExternalConfig {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        if !self.switch_name.is_empty() {
            goenc::key(out, &mut first, "switch_name");
            goenc::string(out, self.switch_name.as_bytes());
        }
        if !self.bridge.is_empty() {
            goenc::key(out, &mut first, "bridge");
            goenc::string(out, self.bridge.as_bytes());
        }
        if !self.router_ip.is_empty() {
            goenc::key(out, &mut first, "router_ip");
            goenc::string(out, self.router_ip.as_bytes());
        }
        if !self.gateway.is_empty() {
            goenc::key(out, &mut first, "gateway");
            goenc::string(out, self.gateway.as_bytes());
        }
        if let Some(v) = self.chassis.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "chassis");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if let Some(v) = self.gateway_nodes.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "gateway_nodes");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        out.push(b'}');
        Ok(())
    }
}

/// `OVNExternalHostSpec` as upstream declares it at `config.go:6796`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OVNExternalHostSpec {
    /// `SwitchName` — `json:"switch_name"` (`config.go:6797`).
    pub switch_name: String,
    /// `Bridge` — `json:"bridge"` (`config.go:6798`).
    pub bridge: String,
    /// `RouterIP` — `json:"router_ip"` (`config.go:6799`).
    pub router_ip: String,
    /// `HostIP` — `json:"host_ip"` (`config.go:6800`).
    pub host_ip: String,
    /// `Routes` — `json:"routes",omitempty` (`config.go:6801`).
    pub routes: Option<Vec<OVNExternalHostRoute>>,
}

impl OVNExternalHostSpec {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "switch_name");
        goenc::string(out, self.switch_name.as_bytes());
        goenc::key(out, &mut first, "bridge");
        goenc::string(out, self.bridge.as_bytes());
        goenc::key(out, &mut first, "router_ip");
        goenc::string(out, self.router_ip.as_bytes());
        goenc::key(out, &mut first, "host_ip");
        goenc::string(out, self.host_ip.as_bytes());
        if let Some(v) = self.routes.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "routes");
            goenc::array(out, v.as_slice(), OVNExternalHostRoute::write_json)?;
        }
        out.push(b'}');
        Ok(())
    }
}

/// `OVNExternalHostRoute` as upstream declares it at `config.go:6805`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OVNExternalHostRoute {
    /// `Subnet` — `json:"subnet"` (`config.go:6806`).
    pub subnet: String,
    /// `Via` — `json:"via"` (`config.go:6807`).
    pub via: String,
}

impl OVNExternalHostRoute {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "subnet");
        goenc::string(out, self.subnet.as_bytes());
        goenc::key(out, &mut first, "via");
        goenc::string(out, self.via.as_bytes());
        out.push(b'}');
        Ok(())
    }
}

/// `Group` as upstream declares it at `secgroup.go:55`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SecGroup {
    /// `ID` — `json:"id"` (`secgroup.go:56`).
    pub id: String,
    /// `TenantID` — `json:"tenant_id"` (`secgroup.go:57`).
    pub tenant_id: String,
    /// `Name` — `json:"name"` (`secgroup.go:58`).
    pub name: String,
    /// `DefaultAction` — `json:"default_action"` (`secgroup.go:59`).
    pub default_action: Action,
}

impl SecGroup {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "tenant_id");
        goenc::string(out, self.tenant_id.as_bytes());
        goenc::key(out, &mut first, "name");
        goenc::string(out, self.name.as_bytes());
        goenc::key(out, &mut first, "default_action");
        goenc::string(out, self.default_action.as_bytes());
        out.push(b'}');
        Ok(())
    }
}

/// `Rule` as upstream declares it at `secgroup.go:63`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SecGroupRule {
    /// `ID` — `json:"id"` (`secgroup.go:64`).
    pub id: String,
    /// `GroupID` — `json:"group_id"` (`secgroup.go:65`).
    pub group_id: String,
    /// `Direction` — `json:"direction"` (`secgroup.go:66`).
    pub direction: Direction,
    /// `Protocol` — `json:"protocol"` (`secgroup.go:67`).
    pub protocol: Protocol,
    /// `SrcMask` — `json:"src_mask",omitempty` (`secgroup.go:68`).
    pub src_mask: String,
    /// `DstMask` — `json:"dst_mask",omitempty` (`secgroup.go:69`).
    pub dst_mask: String,
    /// `SrcPort` — `json:"src_port",omitempty` (`secgroup.go:70`).
    pub src_port: i64,
    /// `DstPort` — `json:"dst_port",omitempty` (`secgroup.go:71`).
    pub dst_port: i64,
    /// `DstPortEnd` — `json:"dst_port_end",omitempty` (`secgroup.go:75`).
    pub dst_port_end: i64,
    /// `Action` — `json:"action"` (`secgroup.go:76`).
    pub action: Action,
    /// `Priority` — `json:"priority"` (`secgroup.go:77`).
    pub priority: i64,
    /// `Description` — `json:"description",omitempty` (`secgroup.go:78`).
    pub description: String,
}

impl SecGroupRule {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "group_id");
        goenc::string(out, self.group_id.as_bytes());
        goenc::key(out, &mut first, "direction");
        goenc::string(out, self.direction.as_bytes());
        goenc::key(out, &mut first, "protocol");
        goenc::string(out, self.protocol.as_bytes());
        if !self.src_mask.is_empty() {
            goenc::key(out, &mut first, "src_mask");
            goenc::string(out, self.src_mask.as_bytes());
        }
        if !self.dst_mask.is_empty() {
            goenc::key(out, &mut first, "dst_mask");
            goenc::string(out, self.dst_mask.as_bytes());
        }
        if self.src_port != 0 {
            goenc::key(out, &mut first, "src_port");
            goenc::int(out, self.src_port);
        }
        if self.dst_port != 0 {
            goenc::key(out, &mut first, "dst_port");
            goenc::int(out, self.dst_port);
        }
        if self.dst_port_end != 0 {
            goenc::key(out, &mut first, "dst_port_end");
            goenc::int(out, self.dst_port_end);
        }
        goenc::key(out, &mut first, "action");
        goenc::string(out, self.action.as_bytes());
        goenc::key(out, &mut first, "priority");
        goenc::int(out, self.priority);
        if !self.description.is_empty() {
            goenc::key(out, &mut first, "description");
            goenc::string(out, self.description.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}
