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

//! `backup.rs`'s structs on the read side. Split off because `container.rs` is already
//! 1,137 lines and nine more arms per field would put it past the review limit (RD-6).

use crate::cfg_model::{BackupPlan, BackupPlanRun, BackupRecord, BackupSettings, InstanceBackup, InstanceBackupSettings, KMSKey, KMSKeyVersion, RemoteBackupSettings};
use crate::godecode::{Decode, Read};

/// `BackupSettings` as `encoding/json` *decodes* it (`config.go:1871`).
///
/// `KEYS` is 6 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for BackupSettings {
    const NAME: &'static str = "BackupSettings";
    const TYPE: &'static str = "config.BackupSettings";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "interval_hours",
        "keep",
        "directory",
        "last_backup_at",
        "last_backup_file",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`config.go:1872`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `IntervalHours` — `json:"interval_hours"` (`config.go:1873`): `int`
            1 => d.int(&mut self.interval_hours, "int"),
            // `Keep` — `json:"keep"` (`config.go:1874`): `int`
            2 => d.int(&mut self.keep, "int"),
            // `Directory` — `json:"directory"` (`config.go:1875`): `string`
            3 => d.string(&mut self.directory, "string"),
            // `LastBackupAt` — `json:"last_backup_at"` (`config.go:1876`): `string`
            4 => d.string(&mut self.last_backup_at, "string"),
            // `LastBackupFile` — `json:"last_backup_file"` (`config.go:1877`): `string`
            5 => d.string(&mut self.last_backup_file, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `InstanceBackupSettings` as `encoding/json` *decodes* it (`config.go:1882`).
///
/// `KEYS` is 4 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for InstanceBackupSettings {
    const NAME: &'static str = "InstanceBackupSettings";
    const TYPE: &'static str = "config.InstanceBackupSettings";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "interval_hours",
        "keep",
        "last_run_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`config.go:1883`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `IntervalHours` — `json:"interval_hours"` (`config.go:1884`): `int`
            1 => d.int(&mut self.interval_hours, "int"),
            // `Keep` — `json:"keep"` (`config.go:1885`): `int`
            2 => d.int(&mut self.keep, "int"),
            // `LastRunAt` — `json:"last_run_at"` (`config.go:1886`): `string`
            3 => d.string(&mut self.last_run_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `RemoteBackupSettings` as `encoding/json` *decodes* it (`config.go:1909`).
///
/// `KEYS` is 20 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for RemoteBackupSettings {
    const NAME: &'static str = "RemoteBackupSettings";
    const TYPE: &'static str = "config.RemoteBackupSettings";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "kind",
        "host",
        "port",
        "user",
        "remote_dir",
        "key_path",
        "s3_endpoint",
        "s3_region",
        "s3_bucket",
        "s3_prefix",
        "s3_access_key_id",
        "s3_secret_access_key",
        "s3_session_token",
        "s3_path_style",
        "s3_skip_tls_verify",
        "s3_part_size_mb",
        "last_result",
        "last_error",
        "last_run_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`config.go:1910`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `Kind` — `json:"kind"` (`config.go:1911`): `string`
            1 => d.string(&mut self.kind, "string"),
            // `Host` — `json:"host"` (`config.go:1914`): `string`
            2 => d.string(&mut self.host, "string"),
            // `Port` — `json:"port"` (`config.go:1915`): `int`
            3 => d.int(&mut self.port, "int"),
            // `User` — `json:"user"` (`config.go:1916`): `string`
            4 => d.string(&mut self.user, "string"),
            // `RemoteDir` — `json:"remote_dir"` (`config.go:1917`): `string`
            5 => d.string(&mut self.remote_dir, "string"),
            // `KeyPath` — `json:"key_path"` (`config.go:1918`): `string`
            6 => d.string(&mut self.key_path, "string"),
            // `S3Endpoint` — `json:"s3_endpoint"` (`config.go:1921`): `string`
            7 => d.string(&mut self.s3_endpoint, "string"),
            // `S3Region` — `json:"s3_region"` (`config.go:1922`): `string`
            8 => d.string(&mut self.s3_region, "string"),
            // `S3Bucket` — `json:"s3_bucket"` (`config.go:1923`): `string`
            9 => d.string(&mut self.s3_bucket, "string"),
            // `S3Prefix` — `json:"s3_prefix"` (`config.go:1924`): `string`
            10 => d.string(&mut self.s3_prefix, "string"),
            // `S3AccessKeyID` — `json:"s3_access_key_id"` (`config.go:1925`): `string`
            11 => d.string(&mut self.s3_access_key_id, "string"),
            // `S3SecretAccessKey` — `json:"s3_secret_access_key"` (`config.go:1926`): `string`
            12 => d.string(&mut self.s3_secret_access_key, "string"),
            // `S3SessionToken` — `json:"s3_session_token"` (`config.go:1927`): `string`
            13 => d.string(&mut self.s3_session_token, "string"),
            // `S3PathStyle` — `json:"s3_path_style"` (`config.go:1928`): `bool`
            14 => d.bool_(&mut self.s3_path_style, "bool"),
            // `S3SkipTLSVerify` — `json:"s3_skip_tls_verify"` (`config.go:1929`): `bool`
            15 => d.bool_(&mut self.s3_skip_tls_verify, "bool"),
            // `S3PartSizeMB` — `json:"s3_part_size_mb"` (`config.go:1930`): `int`
            16 => d.int(&mut self.s3_part_size_mb, "int"),
            // `LastResult` — `json:"last_result"` (`config.go:1933`): `string`
            17 => d.string(&mut self.last_result, "string"),
            // `LastError` — `json:"last_error"` (`config.go:1934`): `string`
            18 => d.string(&mut self.last_error, "string"),
            // `LastRunAt` — `json:"last_run_at"` (`config.go:1935`): `string`
            19 => d.string(&mut self.last_run_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `BackupRecord` as `encoding/json` *decodes* it (`config.go:1794`).
///
/// `KEYS` is 5 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for BackupRecord {
    const NAME: &'static str = "BackupRecord";
    const TYPE: &'static str = "config.BackupRecord";
    const KEYS: &'static [&'static str] = &[
        "id",
        "filename",
        "size_bytes",
        "kind",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:1795`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Filename` — `json:"filename"` (`config.go:1796`): `string`
            1 => d.string(&mut self.filename, "string"),
            // `SizeBytes` — `json:"size_bytes"` (`config.go:1797`): `int64`
            2 => d.int(&mut self.size_bytes, "int64"),
            // `Kind` — `json:"kind"` (`config.go:1798`): `string`
            3 => d.string(&mut self.kind, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:1799`): `string`
            4 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `InstanceBackup` as `encoding/json` *decodes* it (`config.go:1806`).
///
/// `KEYS` is 20 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for InstanceBackup {
    const NAME: &'static str = "InstanceBackup";
    const TYPE: &'static str = "config.InstanceBackup";
    const KEYS: &'static [&'static str] = &[
        "id",
        "container_id",
        "container_name",
        "kind",
        "created_at",
        "created_by",
        "scheduled",
        "path",
        "size_bytes",
        "encrypted",
        "encryption",
        "remote_uploaded",
        "remote_error",
        "incremental",
        "base_backup_id",
        "full_fallback_reason",
        "restore_status",
        "last_restore_at",
        "last_restore_error",
        "last_restore_request_id",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:1807`): `string`
            0 => d.string(&mut self.id, "string"),
            // `ContainerID` — `json:"container_id"` (`config.go:1808`): `int`
            1 => d.int(&mut self.container_id, "int"),
            // `ContainerName` — `json:"container_name"` (`config.go:1809`): `string`
            2 => d.string(&mut self.container_name, "string"),
            // `Kind` — `json:"kind"` (`config.go:1810`): `string`
            3 => d.string(&mut self.kind, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:1811`): `string`
            4 => d.string(&mut self.created_at, "string"),
            // `CreatedBy` — `json:"created_by"` (`config.go:1812`): `string`
            5 => d.string(&mut self.created_by, "string"),
            // `Scheduled` — `json:"scheduled"` (`config.go:1813`): `bool`
            6 => d.bool_(&mut self.scheduled, "bool"),
            // `Path` — `json:"path"` (`config.go:1814`): `string`
            7 => d.string(&mut self.path, "string"),
            // `SizeBytes` — `json:"size_bytes"` (`config.go:1815`): `int64`
            8 => d.int(&mut self.size_bytes, "int64"),
            // `Encrypted` — `json:"encrypted"` (`config.go:1818`): `bool`
            9 => d.bool_(&mut self.encrypted, "bool"),
            // `Encryption` — `json:"encryption"` (`config.go:1819`): `string`
            10 => d.string(&mut self.encryption, "string"),
            // `RemoteUploaded` — `json:"remote_uploaded"` (`config.go:1822`): `bool`
            11 => d.bool_(&mut self.remote_uploaded, "bool"),
            // `RemoteError` — `json:"remote_error"` (`config.go:1823`): `string`
            12 => d.string(&mut self.remote_error, "string"),
            // `Incremental` — `json:"incremental"` (`config.go:1826`): `bool`
            13 => d.bool_(&mut self.incremental, "bool"),
            // `BaseBackupID` — `json:"base_backup_id"` (`config.go:1829`): `string`
            14 => d.string(&mut self.base_backup_id, "string"),
            // `FullFallbackReason` — `json:"full_fallback_reason"` (`config.go:1832`): `string`
            15 => d.string(&mut self.full_fallback_reason, "string"),
            // `RestoreStatus` — `json:"restore_status"` (`config.go:1835`): `string`
            16 => d.string(&mut self.restore_status, "string"),
            // `LastRestoreAt` — `json:"last_restore_at"` (`config.go:1837`): `string`
            17 => d.string(&mut self.last_restore_at, "string"),
            // `LastRestoreError` — `json:"last_restore_error"` (`config.go:1839`): `string`
            18 => d.string(&mut self.last_restore_error, "string"),
            // `LastRestoreRequestID` — `json:"last_restore_request_id"` (`config.go:1841`): `string`
            19 => d.string(&mut self.last_restore_request_id, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `BackupPlan` as `encoding/json` *decodes* it (`backup_plan.go:12`).
///
/// `KEYS` is 15 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for BackupPlan {
    const NAME: &'static str = "BackupPlan";
    const TYPE: &'static str = "config.BackupPlan";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "container_id",
        "cron",
        "enabled",
        "keep",
        "incremental",
        "created_at",
        "last_run_at",
        "next_run_at",
        "last_status",
        "last_error",
        "owner_type",
        "owner_id",
        "runs",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`backup_plan.go:13`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`backup_plan.go:14`): `string`
            1 => d.string(&mut self.name, "string"),
            // `ContainerID` — `json:"container_id"` (`backup_plan.go:15`): `int`
            2 => d.int(&mut self.container_id, "int"),
            // `Cron` — `json:"cron"` (`backup_plan.go:16`): `string`
            3 => d.string(&mut self.cron, "string"),
            // `Enabled` — `json:"enabled"` (`backup_plan.go:17`): `bool`
            4 => d.bool_(&mut self.enabled, "bool"),
            // `Keep` — `json:"keep"` (`backup_plan.go:18`): `int`
            5 => d.int(&mut self.keep, "int"),
            // `Incremental` — `json:"incremental"` (`backup_plan.go:22`): `bool`
            6 => d.bool_(&mut self.incremental, "bool"),
            // `CreatedAt` — `json:"created_at"` (`backup_plan.go:23`): `string`
            7 => d.string(&mut self.created_at, "string"),
            // `LastRunAt` — `json:"last_run_at"` (`backup_plan.go:25`): `string`
            8 => d.string(&mut self.last_run_at, "string"),
            // `NextRunAt` — `json:"next_run_at"` (`backup_plan.go:26`): `string`
            9 => d.string(&mut self.next_run_at, "string"),
            // `LastStatus` — `json:"last_status"` (`backup_plan.go:27`): `string`
            10 => d.string(&mut self.last_status, "string"),
            // `LastError` — `json:"last_error"` (`backup_plan.go:28`): `string`
            11 => d.string(&mut self.last_error, "string"),
            // `OwnerType` — `json:"owner_type"` (`backup_plan.go:33`): `string`
            12 => d.string(&mut self.owner_type, "string"),
            // `OwnerID` — `json:"owner_id"` (`backup_plan.go:34`): `string`
            13 => d.string(&mut self.owner_id, "string"),
            // `Runs` — `json:"runs"` (`backup_plan.go:36`): `[]BackupPlanRun`
            14 => d.struct_vec(&mut self.runs, "[]config.BackupPlanRun"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `BackupPlanRun` as `encoding/json` *decodes* it (`backup_plan.go:40`).
///
/// `KEYS` is 6 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for BackupPlanRun {
    const NAME: &'static str = "BackupPlanRun";
    const TYPE: &'static str = "config.BackupPlanRun";
    const KEYS: &'static [&'static str] = &[
        "at",
        "status",
        "backups",
        "failed",
        "error",
        "duration_ms",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `At` — `json:"at"` (`backup_plan.go:41`): `string`
            0 => d.string(&mut self.at, "string"),
            // `Status` — `json:"status"` (`backup_plan.go:42`): `string`
            1 => d.string(&mut self.status, "string"),
            // `Backups` — `json:"backups"` (`backup_plan.go:43`): `int`
            2 => d.int(&mut self.backups, "int"),
            // `Failed` — `json:"failed"` (`backup_plan.go:44`): `int`
            3 => d.int(&mut self.failed, "int"),
            // `Error` — `json:"error"` (`backup_plan.go:45`): `string`
            4 => d.string(&mut self.error, "string"),
            // `DurationMs` — `json:"duration_ms"` (`backup_plan.go:46`): `int64`
            5 => d.int(&mut self.duration_ms, "int64"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `KMSKey` as `encoding/json` *decodes* it (`kms.go:11`).
///
/// `KEYS` is 8 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for KMSKey {
    const NAME: &'static str = "KMSKey";
    const TYPE: &'static str = "config.KMSKey";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "description",
        "algorithm",
        "status",
        "created_at",
        "rotated_at",
        "versions",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`kms.go:12`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`kms.go:13`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Description` — `json:"description"` (`kms.go:14`): `string`
            2 => d.string(&mut self.description, "string"),
            // `Algorithm` — `json:"algorithm"` (`kms.go:15`): `string`
            3 => d.string(&mut self.algorithm, "string"),
            // `Status` — `json:"status"` (`kms.go:16`): `string`
            4 => d.string(&mut self.status, "string"),
            // `CreatedAt` — `json:"created_at"` (`kms.go:17`): `string`
            5 => d.string(&mut self.created_at, "string"),
            // `RotatedAt` — `json:"rotated_at"` (`kms.go:18`): `string`
            6 => d.string(&mut self.rotated_at, "string"),
            // `Versions` — `json:"versions"` (`kms.go:19`): `[]KMSKeyVersion`
            7 => d.struct_vec(&mut self.versions, "[]config.KMSKeyVersion"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `KMSKeyVersion` as `encoding/json` *decodes* it (`kms.go:5`).
///
/// `KEYS` is 3 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for KMSKeyVersion {
    const NAME: &'static str = "KMSKeyVersion";
    const TYPE: &'static str = "config.KMSKeyVersion";
    const KEYS: &'static [&'static str] = &[
        "version",
        "material",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Version` — `json:"version"` (`kms.go:6`): `int`
            0 => d.int(&mut self.version, "int"),
            // `Material` — `json:"material"` (`kms.go:7`): `string`
            1 => d.string(&mut self.material, "string"),
            // `CreatedAt` — `json:"created_at"` (`kms.go:8`): `string`
            2 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}
