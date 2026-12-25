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

//! `container.rs`'s structs on the fingerprint side. Split off because `container.rs` is
//! already past a thousand lines, and an `impl Fp` per struct does not fit beside it (RD-6).

use crate::cfg_model::{Container, ContainerVPCNIC, DiskOptions, FirewallRule, IPv6Assignment, PortMapping, PublicIPv4Assignment, PublicIPv6Prefix, Snapshot, SnapshotVolumeRef};
use crate::fingerprint::{Fp, FpHasher};

/// `Container` on the fingerprint side (`config.go:154`): the 113 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 63, intIdx 23, floatIdx 3, boolIdx 12, subFields 12.
impl Fp for Container {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 63 field(s), declaration order
        self.uuid.fp_feed(h);
        self.name.fp_feed(h);
        self.node_id.fp_feed(h);
        self.virtualization.fp_feed(h);
        self.lxc_name.fp_feed(h);
        self.kvm_name.fp_feed(h);
        self.disk_image.fp_feed(h);
        self.storage_pool_id.fp_feed(h);
        self.storage_path.fp_feed(h);
        self.mac_address.fp_feed(h);
        self.template.fp_feed(h);
        self.data_disk_mount_path.fp_feed(h);
        self.traffic_mode.fp_feed(h);
        self.traffic_reset_date.fp_feed(h);
        self.traffic_bill_type.fp_feed(h);
        self.traffic_cycle_start.fp_feed(h);
        self.status.fp_feed(h);
        self.suspended_at.fp_feed(h);
        self.suspended_reason.fp_feed(h);
        self.ip.fp_feed(h);
        self.lan_ipv4_mode.fp_feed(h);
        self.lan_interface.fp_feed(h);
        self.lan_ipv4_address.fp_feed(h);
        self.lan_ipv4_gateway.fp_feed(h);
        self.ipv6.fp_feed(h);
        self.ipv6_interface.fp_feed(h);
        self.vpc_id.fp_feed(h);
        self.vpc_ipv4.fp_feed(h);
        self.vpc_ipv6.fp_feed(h);
        self.vpc_mac.fp_feed(h);
        self.vnc_password.fp_feed(h);
        self.ssh_password.fp_feed(h);
        self.ssh_host_key.fp_feed(h);
        self.hvm_boot_order.fp_feed(h);
        self.hvm_nic_driver.fp_feed(h);
        self.hvm_vnc_keymap.fp_feed(h);
        self.hvm_acceleration.fp_feed(h);
        self.firewall_default_action.fp_feed(h);
        self.tenant.fp_feed(h);
        self.cpu_policy_id.fp_feed(h);
        self.bandwidth_policy_id.fp_feed(h);
        self.created_at.fp_feed(h);
        self.expires_at.fp_feed(h);
        self.snapshot_schedule_time.fp_feed(h);
        self.snapshot_schedule_last_run.fp_feed(h);
        self.snapshot_schedule_next_run.fp_feed(h);
        self.snapshot_schedule_created_by.fp_feed(h);
        self.policy_blocked_reason.fp_feed(h);
        self.policy_blocked_at.fp_feed(h);
        self.owner_sub_user_id.fp_feed(h);
        self.owner_username.fp_feed(h);
        self.recycled_at.fp_feed(h);
        self.recycle_claim.fp_feed(h);
        self.cloud_init_user_data.fp_feed(h);
        self.rescue_iso_id.fp_feed(h);
        self.rescue_iso_path.fp_feed(h);
        self.optional_iso_id.fp_feed(h);
        self.optional_iso_path.fp_feed(h);
        self.remark.fp_feed(h);
        self.root_volume_id.fp_feed(h);
        self.ddns_record.fp_feed(h);
        self.access_code.fp_feed(h);
        self.access_code_password.fp_feed(h);
        // intIdx: 23 field(s), declaration order
        self.id.fp_feed(h);
        self.node_local_id.fp_feed(h);
        self.cpu_percent.fp_feed(h);
        self.ram_mb.fp_feed(h);
        self.network_bw_mbps.fp_feed(h);
        self.network_down_mbps.fp_feed(h);
        self.network_up_mbps.fp_feed(h);
        self.monthly_traffic_gb.fp_feed(h);
        self.traffic_in_gb.fp_feed(h);
        self.traffic_out_gb.fp_feed(h);
        self.traffic_used_rx.fp_feed(h);
        self.traffic_used_tx.fp_feed(h);
        self.io_speed_mbps.fp_feed(h);
        self.io_read_mbps.fp_feed(h);
        self.io_write_mbps.fp_feed(h);
        self.lan_ipv4_prefix_len.fp_feed(h);
        self.ipv6_prefix_len.fp_feed(h);
        self.vnc_port.fp_feed(h);
        self.ssh_port.fp_feed(h);
        self.port_mapping_limit.fp_feed(h);
        self.snapshot_limit.fp_feed(h);
        self.backup_limit.fp_feed(h);
        self.snapshot_schedule_interval_hours.fp_feed(h);
        // floatIdx: 3 field(s), declaration order
        self.vcpu.fp_feed(h);
        self.disk_gb.fp_feed(h);
        self.data_disk_gb.fp_feed(h);
        // boolIdx: 12 field(s), declaration order
        self.suspended.fp_feed(h);
        self.restore_on_host_boot.fp_feed(h);
        self.auto_start.fp_feed(h);
        self.hvm_enable_tuntap.fp_feed(h);
        self.hvm_enable_ppp.fp_feed(h);
        self.firewall_enabled.fp_feed(h);
        self.image_limit_configured.fp_feed(h);
        self.snapshot_schedule_enabled.fp_feed(h);
        self.policy_blocked.fp_feed(h);
        self.rescue_enabled.fp_feed(h);
        self.locked.fp_feed(h);
        self.ddns_enabled.fp_feed(h);
        // subFields: 12 field(s), declaration order
        self.disk_options.fp_feed(h);
        self.data_disk_options.fp_feed(h);
        self.public_ipv4s.fp_feed(h);
        self.ipv6_addresses.fp_feed(h);
        self.vpc_nics.fp_feed(h);
        self.port_mappings.fp_feed(h);
        self.firewall_rules.fp_feed(h);
        self.allowed_image_ids.fp_feed(h);
        self.data_volume_ids.fp_feed(h);
        self.ssh_key_ids.fp_feed(h);
        self.sec_group_ids.fp_feed(h);
        self.tags.fp_feed(h);
    }
}

/// `PortMapping` on the fingerprint side (`config.go:30`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 3, intIdx 2.
impl Fp for PortMapping {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 3 field(s), declaration order
        self.host_ip.fp_feed(h);
        self.protocol.fp_feed(h);
        self.description.fp_feed(h);
        // intIdx: 2 field(s), declaration order
        self.container_port.fp_feed(h);
        self.host_port.fp_feed(h);
    }
}

/// `FirewallRule` on the fingerprint side (`config.go:38`): the 9 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 8, boolIdx 1.
impl Fp for FirewallRule {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 8 field(s), declaration order
        self.id.fp_feed(h);
        self.network.fp_feed(h);
        self.direction.fp_feed(h);
        self.protocol.fp_feed(h);
        self.port.fp_feed(h);
        self.source_ip.fp_feed(h);
        self.action.fp_feed(h);
        self.description.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}

/// `PublicIPv4Assignment` on the fingerprint side (`config.go:50`): the 7 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 5, intIdx 1, boolIdx 1.
impl Fp for PublicIPv4Assignment {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 5 field(s), declaration order
        self.address.fp_feed(h);
        self.interface.fp_feed(h);
        self.gateway.fp_feed(h);
        self.rdns.fp_feed(h);
        self.group.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.prefix_len.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.locked.fp_feed(h);
    }
}

/// `IPv6Assignment` on the fingerprint side (`config.go:68`): the 4 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 3, intIdx 1.
impl Fp for IPv6Assignment {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 3 field(s), declaration order
        self.address.fp_feed(h);
        self.interface.fp_feed(h);
        self.rdns.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.prefix_len.fp_feed(h);
    }
}

/// `PublicIPv6Prefix` on the fingerprint side (`config.go:76`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, intIdx 1.
impl Fp for PublicIPv6Prefix {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.address.fp_feed(h);
        self.prefix.fp_feed(h);
        self.interface.fp_feed(h);
        self.gateway.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.prefix_len.fp_feed(h);
    }
}

/// `DiskOptions` on the fingerprint side (`config.go:139`): the 11 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 3, intIdx 8.
impl Fp for DiskOptions {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 3 field(s), declaration order
        self.bus.fp_feed(h);
        self.cache.fp_feed(h);
        self.io.fp_feed(h);
        // intIdx: 8 field(s), declaration order
        self.read_mbps.fp_feed(h);
        self.write_mbps.fp_feed(h);
        self.read_iops.fp_feed(h);
        self.write_iops.fp_feed(h);
        self.read_burst_mbps.fp_feed(h);
        self.write_burst_mbps.fp_feed(h);
        self.read_burst_iops.fp_feed(h);
        self.write_burst_iops.fp_feed(h);
    }
}

/// `Snapshot` on the fingerprint side (`config.go:1631`): the 10 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 6, intIdx 2, boolIdx 1, subFields 1.
impl Fp for Snapshot {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 6 field(s), declaration order
        self.id.fp_feed(h);
        self.container_name.fp_feed(h);
        self.lxc_name.fp_feed(h);
        self.created_at.fp_feed(h);
        self.created_by.fp_feed(h);
        self.path.fp_feed(h);
        // intIdx: 2 field(s), declaration order
        self.container_id.fp_feed(h);
        self.size_bytes.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.scheduled.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.block_volumes.fp_feed(h);
    }
}

/// `SnapshotVolumeRef` on the fingerprint side (`config.go:1650`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 5.
impl Fp for SnapshotVolumeRef {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 5 field(s), declaration order
        self.pool_id.fp_feed(h);
        self.volume_id.fp_feed(h);
        self.backend.fp_feed(h);
        self.role.fp_feed(h);
        self.snap_name.fp_feed(h);
    }
}

/// `ContainerVPCNIC` on the fingerprint side (`vpc.go:632`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, intIdx 1.
impl Fp for ContainerVPCNIC {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.vpc_id.fp_feed(h);
        self.ipv4.fp_feed(h);
        self.ipv6.fp_feed(h);
        self.mac.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.slot.fp_feed(h);
    }
}
