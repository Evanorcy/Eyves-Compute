// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The same structs on the fingerprint side: `store_fingerprint.go`'s FNV-1a feed, which is what
// decides whether `diffMeta` (`store_meta.go:369`) rewrites a row at all. Group order by
// `reflect.Kind` — *not* the declaration order `write_json` in `<group>.rs` uses, which is why
// the two halves are separate files answering separate fixtures.
//
// Differential fixture: crates/eyves-core/tests/cfg_fingerprint.csv, recorded by
// refbackend/internal/config/rustoracle_fingerprint_test.go. See NOTICE.

//! `network.rs`'s structs on the fingerprint side. Split off because `container.rs` is
//! already past a thousand lines, and an `impl Fp` per struct does not fit beside it (RD-6).

use crate::cfg_model::{IPGroup, IPPoolGroup, IPSegment, OVNExternalConfig, OVNExternalHostRoute, OVNExternalHostSpec, SSLConfig, SecGroup, SecGroupRule, VPC, VPCHostOverlay, VPCHostStatus, VPCSubnet};
use crate::fingerprint::{Fp, FpHasher};

/// `VPC` on the fingerprint side (`vpc.go:28`): the 22 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 12, intIdx 3, boolIdx 3, subFields 4.
impl Fp for VPC {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 12 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.tenant.fp_feed(h);
        self.cidr.fp_feed(h);
        self.gateway.fp_feed(h);
        self.ipv6_cidr.fp_feed(h);
        self.ipv6_gateway.fp_feed(h);
        self.description.fp_feed(h);
        self.created_at.fp_feed(h);
        self.backend.fp_feed(h);
        self.overlay_underlay.fp_feed(h);
        self.overlay_local.fp_feed(h);
        // intIdx: 3 field(s), declaration order
        self.prefix_bits.fp_feed(h);
        self.serial.fp_feed(h);
        self.mtu.fp_feed(h);
        // boolIdx: 3 field(s), declaration order
        self.default_network.fp_feed(h);
        self.egress.fp_feed(h);
        self.overlay_no_gateway.fp_feed(h);
        // subFields: 4 field(s), declaration order
        self.node_ids.fp_feed(h);
        self.peers.fp_feed(h);
        self.subnets.fp_feed(h);
        self.overlay_peers.fp_feed(h);
    }
}

/// `VPCHostStatus` on the fingerprint side (`vpc.go:116`): the 6 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 3, boolIdx 1, subFields 2.
impl Fp for VPCHostStatus {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 3 field(s), declaration order
        self.bridge.fp_feed(h);
        self.gateway.fp_feed(h);
        self.gateway6.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.exists.fp_feed(h);
        // subFields: 2 field(s), declaration order
        self.gateways.fp_feed(h);
        self.overlay.fp_feed(h);
    }
}

/// `VPCHostOverlay` on the fingerprint side (`vpc.go:131`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 2, intIdx 1, boolIdx 1, subFields 1.
impl Fp for VPCHostOverlay {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 2 field(s), declaration order
        self.local.fp_feed(h);
        self.error.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.vni.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.exists.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.peers.fp_feed(h);
    }
}

/// `VPCSubnet` on the fingerprint side (`vpc.go:809`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, intIdx 1.
impl Fp for VPCSubnet {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.cidr.fp_feed(h);
        self.gateway.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.prefix_bits.fp_feed(h);
    }
}

/// `IPGroup` on the fingerprint side (`config.go:2315`): the 7 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, boolIdx 1, subFields 2.
impl Fp for IPGroup {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.fault_open.fp_feed(h);
        self.created_at.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.auto_failover.fp_feed(h);
        // subFields: 2 field(s), declaration order
        self.enable.fp_feed(h);
        self.standby.fp_feed(h);
    }
}

/// `IPSegment` on the fingerprint side (`config.go:2331`): the 15 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 12, intIdx 1, subFields 2.
impl Fp for IPSegment {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 12 field(s), declaration order
        self.id.fp_feed(h);
        self.kind.fp_feed(h);
        self.name.fp_feed(h);
        self.start.fp_feed(h);
        self.end.fp_feed(h);
        self.prefix.fp_feed(h);
        self.gateway.fp_feed(h);
        self.mask.fp_feed(h);
        self.dns1.fp_feed(h);
        self.dns2.fp_feed(h);
        self.description.fp_feed(h);
        self.created_at.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.prefix_len.fp_feed(h);
        // subFields: 2 field(s), declaration order
        self.addresses.fp_feed(h);
        self.node_ids.fp_feed(h);
    }
}

/// `IPPoolGroup` on the fingerprint side (`config.go:2356`): the 6 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 5, subFields 1.
impl Fp for IPPoolGroup {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 5 field(s), declaration order
        self.id.fp_feed(h);
        self.kind.fp_feed(h);
        self.name.fp_feed(h);
        self.description.fp_feed(h);
        self.created_at.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.segment_ids.fp_feed(h);
    }
}

/// `SSLConfig` on the fingerprint side (`config.go:1669`): the 9 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 7, intIdx 1, boolIdx 1.
impl Fp for SSLConfig {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 7 field(s), declaration order
        self.mode.fp_feed(h);
        self.target.fp_feed(h);
        self.email.fp_feed(h);
        self.cert_path.fp_feed(h);
        self.key_path.fp_feed(h);
        self.last_issued_at.fp_feed(h);
        self.last_error.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.http_redirect_port.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}

/// `OVNExternalConfig` on the fingerprint side (`config.go:2769`): the 7 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, boolIdx 1, subFields 2.
impl Fp for OVNExternalConfig {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.switch_name.fp_feed(h);
        self.bridge.fp_feed(h);
        self.router_ip.fp_feed(h);
        self.gateway.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
        // subFields: 2 field(s), declaration order
        self.chassis.fp_feed(h);
        self.gateway_nodes.fp_feed(h);
    }
}

/// `OVNExternalHostSpec` on the fingerprint side (`config.go:6796`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, subFields 1.
impl Fp for OVNExternalHostSpec {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.switch_name.fp_feed(h);
        self.bridge.fp_feed(h);
        self.router_ip.fp_feed(h);
        self.host_ip.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.routes.fp_feed(h);
    }
}

/// `OVNExternalHostRoute` on the fingerprint side (`config.go:6805`): the 2 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 2.
impl Fp for OVNExternalHostRoute {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 2 field(s), declaration order
        self.subnet.fp_feed(h);
        self.via.fp_feed(h);
    }
}

/// `Group` on the fingerprint side (`secgroup.go:55`): the 4 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4.
impl Fp for SecGroup {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.id.fp_feed(h);
        self.tenant_id.fp_feed(h);
        self.name.fp_feed(h);
        self.default_action.fp_feed(h);
    }
}

/// `Rule` on the fingerprint side (`secgroup.go:63`): the 12 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 8, intIdx 4.
impl Fp for SecGroupRule {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 8 field(s), declaration order
        self.id.fp_feed(h);
        self.group_id.fp_feed(h);
        self.direction.fp_feed(h);
        self.protocol.fp_feed(h);
        self.src_mask.fp_feed(h);
        self.dst_mask.fp_feed(h);
        self.action.fp_feed(h);
        self.description.fp_feed(h);
        // intIdx: 4 field(s), declaration order
        self.src_port.fp_feed(h);
        self.dst_port.fp_feed(h);
        self.dst_port_end.fp_feed(h);
        self.priority.fp_feed(h);
    }
}
