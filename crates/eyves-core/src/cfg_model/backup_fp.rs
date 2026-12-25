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

//! `backup.rs`'s structs on the fingerprint side. Split off because `container.rs` is
//! already past a thousand lines, and an `impl Fp` per struct does not fit beside it (RD-6).

use crate::cfg_model::{BackupPlan, BackupPlanRun, BackupRecord, BackupSettings, InstanceBackup, InstanceBackupSettings, KMSKey, KMSKeyVersion, RemoteBackupSettings};
use crate::fingerprint::{Fp, FpHasher};

/// `BackupSettings` on the fingerprint side (`config.go:1871`): the 6 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 3, intIdx 2, boolIdx 1.
impl Fp for BackupSettings {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 3 field(s), declaration order
        self.directory.fp_feed(h);
        self.last_backup_at.fp_feed(h);
        self.last_backup_file.fp_feed(h);
        // intIdx: 2 field(s), declaration order
        self.interval_hours.fp_feed(h);
        self.keep.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}

/// `InstanceBackupSettings` on the fingerprint side (`config.go:1882`): the 4 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 1, intIdx 2, boolIdx 1.
impl Fp for InstanceBackupSettings {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 1 field(s), declaration order
        self.last_run_at.fp_feed(h);
        // intIdx: 2 field(s), declaration order
        self.interval_hours.fp_feed(h);
        self.keep.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}

/// `RemoteBackupSettings` on the fingerprint side (`config.go:1909`): the 20 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 15, intIdx 2, boolIdx 3.
impl Fp for RemoteBackupSettings {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 15 field(s), declaration order
        self.kind.fp_feed(h);
        self.host.fp_feed(h);
        self.user.fp_feed(h);
        self.remote_dir.fp_feed(h);
        self.key_path.fp_feed(h);
        self.s3_endpoint.fp_feed(h);
        self.s3_region.fp_feed(h);
        self.s3_bucket.fp_feed(h);
        self.s3_prefix.fp_feed(h);
        self.s3_access_key_id.fp_feed(h);
        self.s3_secret_access_key.fp_feed(h);
        self.s3_session_token.fp_feed(h);
        self.last_result.fp_feed(h);
        self.last_error.fp_feed(h);
        self.last_run_at.fp_feed(h);
        // intIdx: 2 field(s), declaration order
        self.port.fp_feed(h);
        self.s3_part_size_mb.fp_feed(h);
        // boolIdx: 3 field(s), declaration order
        self.enabled.fp_feed(h);
        self.s3_path_style.fp_feed(h);
        self.s3_skip_tls_verify.fp_feed(h);
    }
}

/// `BackupRecord` on the fingerprint side (`config.go:1794`): the 5 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 4, intIdx 1.
impl Fp for BackupRecord {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 4 field(s), declaration order
        self.id.fp_feed(h);
        self.filename.fp_feed(h);
        self.kind.fp_feed(h);
        self.created_at.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.size_bytes.fp_feed(h);
    }
}

/// `InstanceBackup` on the fingerprint side (`config.go:1806`): the 20 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 14, intIdx 2, boolIdx 4.
impl Fp for InstanceBackup {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 14 field(s), declaration order
        self.id.fp_feed(h);
        self.container_name.fp_feed(h);
        self.kind.fp_feed(h);
        self.created_at.fp_feed(h);
        self.created_by.fp_feed(h);
        self.path.fp_feed(h);
        self.encryption.fp_feed(h);
        self.remote_error.fp_feed(h);
        self.base_backup_id.fp_feed(h);
        self.full_fallback_reason.fp_feed(h);
        self.restore_status.fp_feed(h);
        self.last_restore_at.fp_feed(h);
        self.last_restore_error.fp_feed(h);
        self.last_restore_request_id.fp_feed(h);
        // intIdx: 2 field(s), declaration order
        self.container_id.fp_feed(h);
        self.size_bytes.fp_feed(h);
        // boolIdx: 4 field(s), declaration order
        self.scheduled.fp_feed(h);
        self.encrypted.fp_feed(h);
        self.remote_uploaded.fp_feed(h);
        self.incremental.fp_feed(h);
    }
}

/// `BackupPlan` on the fingerprint side (`backup_plan.go:12`): the 15 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 10, intIdx 2, boolIdx 2, subFields 1.
impl Fp for BackupPlan {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 10 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.cron.fp_feed(h);
        self.created_at.fp_feed(h);
        self.last_run_at.fp_feed(h);
        self.next_run_at.fp_feed(h);
        self.last_status.fp_feed(h);
        self.last_error.fp_feed(h);
        self.owner_type.fp_feed(h);
        self.owner_id.fp_feed(h);
        // intIdx: 2 field(s), declaration order
        self.container_id.fp_feed(h);
        self.keep.fp_feed(h);
        // boolIdx: 2 field(s), declaration order
        self.enabled.fp_feed(h);
        self.incremental.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.runs.fp_feed(h);
    }
}

/// `BackupPlanRun` on the fingerprint side (`backup_plan.go:40`): the 6 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 3, intIdx 3.
impl Fp for BackupPlanRun {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 3 field(s), declaration order
        self.at.fp_feed(h);
        self.status.fp_feed(h);
        self.error.fp_feed(h);
        // intIdx: 3 field(s), declaration order
        self.backups.fp_feed(h);
        self.failed.fp_feed(h);
        self.duration_ms.fp_feed(h);
    }
}

/// `KMSKey` on the fingerprint side (`kms.go:11`): the 8 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 7, subFields 1.
impl Fp for KMSKey {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 7 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.description.fp_feed(h);
        self.algorithm.fp_feed(h);
        self.status.fp_feed(h);
        self.created_at.fp_feed(h);
        self.rotated_at.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.versions.fp_feed(h);
    }
}

/// `KMSKeyVersion` on the fingerprint side (`kms.go:5`): the 3 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 2, intIdx 1.
impl Fp for KMSKeyVersion {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 2 field(s), declaration order
        self.material.fp_feed(h);
        self.created_at.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.version.fp_feed(h);
    }
}
