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

//! `compute.rs`'s structs on the fingerprint side. Split off because `container.rs` is
//! already past a thousand lines, and an `impl Fp` per struct does not fit beside it (RD-6).

use crate::cfg_model::{Cell, Cluster, CustomKVMImage, CustomLXCImage, Flavor, ISOFile, Node, NodeGroup, PlacementGroup, Region, StoragePool};
use crate::fingerprint::{Fp, FpHasher};

/// `Node` on the fingerprint side (`config.go:2090`): the 53 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 22, intIdx 13, floatIdx 9, boolIdx 6, subFields 3.
impl Fp for Node {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 22 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.address.fp_feed(h);
        self.public_host.fp_feed(h);
        self.token.fp_feed(h);
        self.install_key.fp_feed(h);
        self.install_key_created_at.fp_feed(h);
        self.install_key_ip.fp_feed(h);
        self.status.fp_feed(h);
        self.last_seen.fp_feed(h);
        self.version.fp_feed(h);
        self.os_name.fp_feed(h);
        self.kernel.fp_feed(h);
        self.qemu_version.fp_feed(h);
        self.region_id.fp_feed(h);
        self.node_group_id.fp_feed(h);
        self.cluster_id.fp_feed(h);
        self.cell_id.fp_feed(h);
        self.created_at.fp_feed(h);
        self.maintenance_since.fp_feed(h);
        self.disabled_since.fp_feed(h);
        self.default_storage_pool_id.fp_feed(h);
        // intIdx: 13 field(s), declaration order
        self.uptime_seconds.fp_feed(h);
        self.swap_total_mb.fp_feed(h);
        self.swap_used_mb.fp_feed(h);
        self.ksm_sharing_mb.fp_feed(h);
        self.net_rx_bps.fp_feed(h);
        self.net_tx_bps.fp_feed(h);
        self.disk_read_bps.fp_feed(h);
        self.disk_write_bps.fp_feed(h);
        self.cpu_count.fp_feed(h);
        self.ram_total_mb.fp_feed(h);
        self.ram_used_mb.fp_feed(h);
        self.container_count.fp_feed(h);
        self.max_alloc_ram_mb.fp_feed(h);
        // floatIdx: 9 field(s), declaration order
        self.load1.fp_feed(h);
        self.load5.fp_feed(h);
        self.load15.fp_feed(h);
        self.io_await_ms.fp_feed(h);
        self.io_util_pct.fp_feed(h);
        self.cpu_used_pct.fp_feed(h);
        self.disk_total_gb.fp_feed(h);
        self.disk_used_gb.fp_feed(h);
        self.max_alloc_vcpu.fp_feed(h);
        // boolIdx: 6 field(s), declaration order
        self.rates_known.fp_feed(h);
        self.maintenance_mode.fp_feed(h);
        self.disabled.fp_feed(h);
        self.no_migrate_out.fp_feed(h);
        self.tls_skip_verify.fp_feed(h);
        self.allow_private_addr.fp_feed(h);
        // subFields: 3 field(s), declaration order
        self.virt_types.fp_feed(h);
        self.storage_backends.fp_feed(h);
        self.vpc_host_status.fp_feed(h);
    }
}

/// `NodeGroup` on the fingerprint side (`config.go:2183`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 5.
impl Fp for NodeGroup {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 5 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.description.fp_feed(h);
        self.region_id.fp_feed(h);
        self.created_at.fp_feed(h);
    }
}

/// `Cluster` on the fingerprint side (`config.go:2194`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, subFields 1.
impl Fp for Cluster {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.description.fp_feed(h);
        self.created_at.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.region_ids.fp_feed(h);
    }
}

/// `Cell` on the fingerprint side (`config.go:2208`): the 4 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4.
impl Fp for Cell {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.description.fp_feed(h);
        self.created_at.fp_feed(h);
    }
}

/// `Region` on the fingerprint side (`config.go:2216`): the 8 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 5, intIdx 2, floatIdx 1.
impl Fp for Region {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 5 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.location.fp_feed(h);
        self.country.fp_feed(h);
        self.created_at.fp_feed(h);
        // intIdx: 2 field(s), declaration order
        self.max_instances.fp_feed(h);
        self.max_ram_mb.fp_feed(h);
        // floatIdx: 1 field(s), declaration order
        self.max_disk_gb.fp_feed(h);
    }
}

/// `PlacementGroup` on the fingerprint side (`placement.go:14`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, subFields 1.
impl Fp for PlacementGroup {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.strategy.fp_feed(h);
        self.created_at.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.members.fp_feed(h);
    }
}

/// `Flavor` on the fingerprint side (`flavor.go:28`): the 10 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 6, intIdx 1, floatIdx 2, boolIdx 1.
impl Fp for Flavor {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 6 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.category.fp_feed(h);
        self.description.fp_feed(h);
        self.created_at.fp_feed(h);
        self.updated_at.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.memory_mb.fp_feed(h);
        // floatIdx: 2 field(s), declaration order
        self.vcpu.fp_feed(h);
        self.disk_gb.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}

/// `ISOFile` on the fingerprint side (`config.go:2366`): the 6 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 5, intIdx 1.
impl Fp for ISOFile {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 5 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.path.fp_feed(h);
        self.os.fp_feed(h);
        self.created_at.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.size_bytes.fp_feed(h);
    }
}

/// `CustomKVMImage` on the fingerprint side (`config.go:2880`): the 12 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 11, intIdx 1.
impl Fp for CustomKVMImage {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 11 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.description.fp_feed(h);
        self.distro.fp_feed(h);
        self.release.fp_feed(h);
        self.arch.fp_feed(h);
        self.url.fp_feed(h);
        self.provisioner.fp_feed(h);
        self.sha256.fp_feed(h);
        self.created_at.fp_feed(h);
        self.local_path.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.size_bytes.fp_feed(h);
    }
}

/// `CustomLXCImage` on the fingerprint side (`config.go:2898`): the 12 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 10, intIdx 1, boolIdx 1.
impl Fp for CustomLXCImage {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 10 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.description.fp_feed(h);
        self.distro.fp_feed(h);
        self.release.fp_feed(h);
        self.arch.fp_feed(h);
        self.url.fp_feed(h);
        self.sha256.fp_feed(h);
        self.created_at.fp_feed(h);
        self.local_path.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.size_bytes.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.local.fp_feed(h);
    }
}

/// `StoragePool` on the fingerprint side (`config.go:1694`): the 12 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 5, intIdx 2, boolIdx 2, subFields 3.
impl Fp for StoragePool {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 5 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.path.fp_feed(h);
        self.mount_point.fp_feed(h);
        self.backend.fp_feed(h);
        // intIdx: 2 field(s), declaration order
        self.watermark_warn.fp_feed(h);
        self.watermark_critical.fp_feed(h);
        // boolIdx: 2 field(s), declaration order
        self.enabled.fp_feed(h);
        self.shared.fp_feed(h);
        // subFields: 3 field(s), declaration order
        self.content_types.fp_feed(h);
        self.default_contents.fp_feed(h);
        self.config.fp_feed(h);
    }
}
