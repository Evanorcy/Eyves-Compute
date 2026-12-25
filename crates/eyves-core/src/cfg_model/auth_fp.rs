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

//! `auth.rs`'s structs on the fingerprint side. Split off because `container.rs` is
//! already past a thousand lines, and an `impl Fp` per struct does not fit beside it (RD-6).

use crate::cfg_model::{AdminAccount, ApiKeyConfig, PanelAccessPolicy, ResourcePackage, SSHKey, SubUser, Tenant};
use crate::fingerprint::{Fp, FpHasher};

/// `AdminAccount` on the fingerprint side (`config.go:1418`): the 12 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 7, intIdx 1, uintIdx 1, boolIdx 2, subFields 1.
impl Fp for AdminAccount {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 7 field(s), declaration order
        self.id.fp_feed(h);
        self.username.fp_feed(h);
        self.pass_hash.fp_feed(h);
        self.role.fp_feed(h);
        self.created_at.fp_feed(h);
        self.last_login_at.fp_feed(h);
        self.totp_secret.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.token_version.fp_feed(h);
        // uintIdx: 1 field(s), declaration order
        self.totp_last_counter.fp_feed(h);
        // boolIdx: 2 field(s), declaration order
        self.disabled.fp_feed(h);
        self.totp_enabled.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.backup_codes.fp_feed(h);
    }
}

/// `SubUser` on the fingerprint side (`config.go:1510`): the 21 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 12, intIdx 1, uintIdx 1, boolIdx 3, subFields 4.
impl Fp for SubUser {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 12 field(s), declaration order
        self.id.fp_feed(h);
        self.username.fp_feed(h);
        self.email.fp_feed(h);
        self.password.fp_feed(h);
        self.pass_hash.fp_feed(h);
        self.role.fp_feed(h);
        self.tenant.fp_feed(h);
        self.token.fp_feed(h);
        self.access_code.fp_feed(h);
        self.access_code_password.fp_feed(h);
        self.created_at.fp_feed(h);
        self.totp_secret.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.token_version.fp_feed(h);
        // uintIdx: 1 field(s), declaration order
        self.totp_last_counter.fp_feed(h);
        // boolIdx: 3 field(s), declaration order
        self.image_limit_configured.fp_feed(h);
        self.totp_required.fp_feed(h);
        self.totp_enabled.fp_feed(h);
        // subFields: 4 field(s), declaration order
        self.container_names.fp_feed(h);
        self.container_uuids.fp_feed(h);
        self.allowed_image_ids.fp_feed(h);
        self.backup_codes.fp_feed(h);
    }
}

/// `ApiKeyConfig` on the fingerprint side (`config.go:1243`): the 16 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 12, intIdx 1, boolIdx 1, subFields 2.
impl Fp for ApiKeyConfig {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 12 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.key_hash.fp_feed(h);
        self.key_fingerprint.fp_feed(h);
        self.prefix.fp_feed(h);
        self.ip_whitelist.fp_feed(h);
        self.created_at.fp_feed(h);
        self.last_used.fp_feed(h);
        self.expires_at.fp_feed(h);
        self.last_used_ip.fp_feed(h);
        self.revoked_at.fp_feed(h);
        self.owner_sub_user_id.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.rate_limit_per_minute.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.disabled.fp_feed(h);
        // subFields: 2 field(s), declaration order
        self.scopes.fp_feed(h);
        self.container_uuids.fp_feed(h);
    }
}

/// `SSHKey` on the fingerprint side (`config.go:330`): the 8 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 8.
impl Fp for SSHKey {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 8 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.public_key.fp_feed(h);
        self.fingerprint.fp_feed(h);
        self.type_.fp_feed(h);
        self.owner_id.fp_feed(h);
        self.created_at.fp_feed(h);
        self.last_used_at.fp_feed(h);
    }
}

/// `PanelAccessPolicy` on the fingerprint side (`panel_access.go:12`): the 4 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// boolIdx 1, subFields 3.
impl Fp for PanelAccessPolicy {
    fn fp_feed(&self, h: &mut FpHasher) {
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
        // subFields: 3 field(s), declaration order
        self.allowed_sources.fp_feed(h);
        self.trusted_proxies.fp_feed(h);
        self.blocked_sources.fp_feed(h);
    }
}

/// `Tenant` on the fingerprint side (`config.go:2029`): the 14 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, intIdx 9, boolIdx 1.
impl Fp for Tenant {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.description.fp_feed(h);
        self.created_at.fp_feed(h);
        // intIdx: 9 field(s), declaration order
        self.container_quota.fp_feed(h);
        self.vcpu_quota.fp_feed(h);
        self.ram_quota_mb.fp_feed(h);
        self.disk_quota_gb.fp_feed(h);
        self.bandwidth_down_mbps.fp_feed(h);
        self.bandwidth_up_mbps.fp_feed(h);
        self.sub_user_quota.fp_feed(h);
        self.public_ipv4_quota.fp_feed(h);
        self.ipv6_quota.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}

/// `ResourcePackage` on the fingerprint side (`config.go:2053`): the 14 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, intIdx 9, boolIdx 1.
impl Fp for ResourcePackage {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.description.fp_feed(h);
        self.created_at.fp_feed(h);
        // intIdx: 9 field(s), declaration order
        self.container_quota.fp_feed(h);
        self.vcpu_quota.fp_feed(h);
        self.ram_quota_mb.fp_feed(h);
        self.disk_quota_gb.fp_feed(h);
        self.bandwidth_down_mbps.fp_feed(h);
        self.bandwidth_up_mbps.fp_feed(h);
        self.sub_user_quota.fp_feed(h);
        self.public_ipv4_quota.fp_feed(h);
        self.ipv6_quota.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}
