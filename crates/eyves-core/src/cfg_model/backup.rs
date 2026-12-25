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

//! Backup settings, records and plans, with the KMS keys they reference.

use crate::goenc;
use crate::gojson;

/// `BackupSettings` as upstream declares it at `config.go:1871`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BackupSettings {
    /// `Enabled` — `json:"enabled"` (`config.go:1872`).
    pub enabled: bool,
    /// `IntervalHours` — `json:"interval_hours"` (`config.go:1873`).
    pub interval_hours: i64,
    /// `Keep` — `json:"keep"` (`config.go:1874`).
    pub keep: i64,
    /// `Directory` — `json:"directory",omitempty` (`config.go:1875`).
    pub directory: String,
    /// `LastBackupAt` — `json:"last_backup_at",omitempty` (`config.go:1876`).
    pub last_backup_at: String,
    /// `LastBackupFile` — `json:"last_backup_file",omitempty` (`config.go:1877`).
    pub last_backup_file: String,
}

impl BackupSettings {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "interval_hours");
        goenc::int(out, self.interval_hours);
        goenc::key(out, &mut first, "keep");
        goenc::int(out, self.keep);
        if !self.directory.is_empty() {
            goenc::key(out, &mut first, "directory");
            goenc::string(out, self.directory.as_bytes());
        }
        if !self.last_backup_at.is_empty() {
            goenc::key(out, &mut first, "last_backup_at");
            goenc::string(out, self.last_backup_at.as_bytes());
        }
        if !self.last_backup_file.is_empty() {
            goenc::key(out, &mut first, "last_backup_file");
            goenc::string(out, self.last_backup_file.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `InstanceBackupSettings` as upstream declares it at `config.go:1882`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstanceBackupSettings {
    /// `Enabled` — `json:"enabled"` (`config.go:1883`).
    pub enabled: bool,
    /// `IntervalHours` — `json:"interval_hours"` (`config.go:1884`).
    pub interval_hours: i64,
    /// `Keep` — `json:"keep"` (`config.go:1885`).
    pub keep: i64,
    /// `LastRunAt` — `json:"last_run_at",omitempty` (`config.go:1886`).
    pub last_run_at: String,
}

impl InstanceBackupSettings {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "interval_hours");
        goenc::int(out, self.interval_hours);
        goenc::key(out, &mut first, "keep");
        goenc::int(out, self.keep);
        if !self.last_run_at.is_empty() {
            goenc::key(out, &mut first, "last_run_at");
            goenc::string(out, self.last_run_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `RemoteBackupSettings` as upstream declares it at `config.go:1909`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoteBackupSettings {
    /// `Enabled` — `json:"enabled"` (`config.go:1910`).
    pub enabled: bool,
    /// `Kind` — `json:"kind",omitempty` (`config.go:1911`).
    pub kind: String,
    /// `Host` — `json:"host"` (`config.go:1914`).
    pub host: String,
    /// `Port` — `json:"port"` (`config.go:1915`).
    pub port: i64,
    /// `User` — `json:"user"` (`config.go:1916`).
    pub user: String,
    /// `RemoteDir` — `json:"remote_dir"` (`config.go:1917`).
    pub remote_dir: String,
    /// `KeyPath` — `json:"key_path",omitempty` (`config.go:1918`).
    pub key_path: String,
    /// `S3Endpoint` — `json:"s3_endpoint",omitempty` (`config.go:1921`).
    pub s3_endpoint: String,
    /// `S3Region` — `json:"s3_region",omitempty` (`config.go:1922`).
    pub s3_region: String,
    /// `S3Bucket` — `json:"s3_bucket",omitempty` (`config.go:1923`).
    pub s3_bucket: String,
    /// `S3Prefix` — `json:"s3_prefix",omitempty` (`config.go:1924`).
    pub s3_prefix: String,
    /// `S3AccessKeyID` — `json:"s3_access_key_id",omitempty` (`config.go:1925`).
    pub s3_access_key_id: String,
    /// `S3SecretAccessKey` — `json:"s3_secret_access_key",omitempty` (`config.go:1926`).
    pub s3_secret_access_key: String,
    /// `S3SessionToken` — `json:"s3_session_token",omitempty` (`config.go:1927`).
    pub s3_session_token: String,
    /// `S3PathStyle` — `json:"s3_path_style"` (`config.go:1928`).
    pub s3_path_style: bool,
    /// `S3SkipTLSVerify` — `json:"s3_skip_tls_verify"` (`config.go:1929`).
    pub s3_skip_tls_verify: bool,
    /// `S3PartSizeMB` — `json:"s3_part_size_mb",omitempty` (`config.go:1930`).
    pub s3_part_size_mb: i64,
    /// `LastResult` — `json:"last_result",omitempty` (`config.go:1933`).
    pub last_result: String,
    /// `LastError` — `json:"last_error",omitempty` (`config.go:1934`).
    pub last_error: String,
    /// `LastRunAt` — `json:"last_run_at",omitempty` (`config.go:1935`).
    pub last_run_at: String,
}

impl RemoteBackupSettings {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        if !self.kind.is_empty() {
            goenc::key(out, &mut first, "kind");
            goenc::string(out, self.kind.as_bytes());
        }
        goenc::key(out, &mut first, "host");
        goenc::string(out, self.host.as_bytes());
        goenc::key(out, &mut first, "port");
        goenc::int(out, self.port);
        goenc::key(out, &mut first, "user");
        goenc::string(out, self.user.as_bytes());
        goenc::key(out, &mut first, "remote_dir");
        goenc::string(out, self.remote_dir.as_bytes());
        if !self.key_path.is_empty() {
            goenc::key(out, &mut first, "key_path");
            goenc::string(out, self.key_path.as_bytes());
        }
        if !self.s3_endpoint.is_empty() {
            goenc::key(out, &mut first, "s3_endpoint");
            goenc::string(out, self.s3_endpoint.as_bytes());
        }
        if !self.s3_region.is_empty() {
            goenc::key(out, &mut first, "s3_region");
            goenc::string(out, self.s3_region.as_bytes());
        }
        if !self.s3_bucket.is_empty() {
            goenc::key(out, &mut first, "s3_bucket");
            goenc::string(out, self.s3_bucket.as_bytes());
        }
        if !self.s3_prefix.is_empty() {
            goenc::key(out, &mut first, "s3_prefix");
            goenc::string(out, self.s3_prefix.as_bytes());
        }
        if !self.s3_access_key_id.is_empty() {
            goenc::key(out, &mut first, "s3_access_key_id");
            goenc::string(out, self.s3_access_key_id.as_bytes());
        }
        if !self.s3_secret_access_key.is_empty() {
            goenc::key(out, &mut first, "s3_secret_access_key");
            goenc::string(out, self.s3_secret_access_key.as_bytes());
        }
        if !self.s3_session_token.is_empty() {
            goenc::key(out, &mut first, "s3_session_token");
            goenc::string(out, self.s3_session_token.as_bytes());
        }
        goenc::key(out, &mut first, "s3_path_style");
        goenc::bool_(out, self.s3_path_style);
        goenc::key(out, &mut first, "s3_skip_tls_verify");
        goenc::bool_(out, self.s3_skip_tls_verify);
        if self.s3_part_size_mb != 0 {
            goenc::key(out, &mut first, "s3_part_size_mb");
            goenc::int(out, self.s3_part_size_mb);
        }
        if !self.last_result.is_empty() {
            goenc::key(out, &mut first, "last_result");
            goenc::string(out, self.last_result.as_bytes());
        }
        if !self.last_error.is_empty() {
            goenc::key(out, &mut first, "last_error");
            goenc::string(out, self.last_error.as_bytes());
        }
        if !self.last_run_at.is_empty() {
            goenc::key(out, &mut first, "last_run_at");
            goenc::string(out, self.last_run_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `BackupRecord` as upstream declares it at `config.go:1794`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BackupRecord {
    /// `ID` — `json:"id"` (`config.go:1795`).
    pub id: String,
    /// `Filename` — `json:"filename"` (`config.go:1796`).
    pub filename: String,
    /// `SizeBytes` — `json:"size_bytes"` (`config.go:1797`).
    pub size_bytes: i64,
    /// `Kind` — `json:"kind"` (`config.go:1798`).
    pub kind: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:1799`).
    pub created_at: String,
}

impl BackupRecord {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "filename");
        goenc::string(out, self.filename.as_bytes());
        goenc::key(out, &mut first, "size_bytes");
        goenc::int(out, self.size_bytes);
        goenc::key(out, &mut first, "kind");
        goenc::string(out, self.kind.as_bytes());
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        out.push(b'}');
        Ok(())
    }
}

/// `InstanceBackup` as upstream declares it at `config.go:1806`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstanceBackup {
    /// `ID` — `json:"id"` (`config.go:1807`).
    pub id: String,
    /// `ContainerID` — `json:"container_id"` (`config.go:1808`).
    pub container_id: i64,
    /// `ContainerName` — `json:"container_name"` (`config.go:1809`).
    pub container_name: String,
    /// `Kind` — `json:"kind"` (`config.go:1810`).
    pub kind: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:1811`).
    pub created_at: String,
    /// `CreatedBy` — `json:"created_by"` (`config.go:1812`).
    pub created_by: String,
    /// `Scheduled` — `json:"scheduled",omitempty` (`config.go:1813`).
    pub scheduled: bool,
    /// `Path` — `json:"path"` (`config.go:1814`).
    pub path: String,
    /// `SizeBytes` — `json:"size_bytes"` (`config.go:1815`).
    pub size_bytes: i64,
    /// `Encrypted` — `json:"encrypted",omitempty` (`config.go:1818`).
    pub encrypted: bool,
    /// `Encryption` — `json:"encryption",omitempty` (`config.go:1819`).
    pub encryption: String,
    /// `RemoteUploaded` — `json:"remote_uploaded",omitempty` (`config.go:1822`).
    pub remote_uploaded: bool,
    /// `RemoteError` — `json:"remote_error",omitempty` (`config.go:1823`).
    pub remote_error: String,
    /// `Incremental` — `json:"incremental",omitempty` (`config.go:1826`).
    pub incremental: bool,
    /// `BaseBackupID` — `json:"base_backup_id",omitempty` (`config.go:1829`).
    pub base_backup_id: String,
    /// `FullFallbackReason` — `json:"full_fallback_reason",omitempty` (`config.go:1832`).
    pub full_fallback_reason: String,
    /// `RestoreStatus` — `json:"restore_status",omitempty` (`config.go:1835`).
    pub restore_status: String,
    /// `LastRestoreAt` — `json:"last_restore_at",omitempty` (`config.go:1837`).
    pub last_restore_at: String,
    /// `LastRestoreError` — `json:"last_restore_error",omitempty` (`config.go:1839`).
    pub last_restore_error: String,
    /// `LastRestoreRequestID` — `json:"last_restore_request_id",omitempty` (`config.go:1841`).
    pub last_restore_request_id: String,
}

impl InstanceBackup {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "container_id");
        goenc::int(out, self.container_id);
        goenc::key(out, &mut first, "container_name");
        goenc::string(out, self.container_name.as_bytes());
        goenc::key(out, &mut first, "kind");
        goenc::string(out, self.kind.as_bytes());
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        goenc::key(out, &mut first, "created_by");
        goenc::string(out, self.created_by.as_bytes());
        if self.scheduled {
            goenc::key(out, &mut first, "scheduled");
            goenc::bool_(out, self.scheduled);
        }
        goenc::key(out, &mut first, "path");
        goenc::string(out, self.path.as_bytes());
        goenc::key(out, &mut first, "size_bytes");
        goenc::int(out, self.size_bytes);
        if self.encrypted {
            goenc::key(out, &mut first, "encrypted");
            goenc::bool_(out, self.encrypted);
        }
        if !self.encryption.is_empty() {
            goenc::key(out, &mut first, "encryption");
            goenc::string(out, self.encryption.as_bytes());
        }
        if self.remote_uploaded {
            goenc::key(out, &mut first, "remote_uploaded");
            goenc::bool_(out, self.remote_uploaded);
        }
        if !self.remote_error.is_empty() {
            goenc::key(out, &mut first, "remote_error");
            goenc::string(out, self.remote_error.as_bytes());
        }
        if self.incremental {
            goenc::key(out, &mut first, "incremental");
            goenc::bool_(out, self.incremental);
        }
        if !self.base_backup_id.is_empty() {
            goenc::key(out, &mut first, "base_backup_id");
            goenc::string(out, self.base_backup_id.as_bytes());
        }
        if !self.full_fallback_reason.is_empty() {
            goenc::key(out, &mut first, "full_fallback_reason");
            goenc::string(out, self.full_fallback_reason.as_bytes());
        }
        if !self.restore_status.is_empty() {
            goenc::key(out, &mut first, "restore_status");
            goenc::string(out, self.restore_status.as_bytes());
        }
        if !self.last_restore_at.is_empty() {
            goenc::key(out, &mut first, "last_restore_at");
            goenc::string(out, self.last_restore_at.as_bytes());
        }
        if !self.last_restore_error.is_empty() {
            goenc::key(out, &mut first, "last_restore_error");
            goenc::string(out, self.last_restore_error.as_bytes());
        }
        if !self.last_restore_request_id.is_empty() {
            goenc::key(out, &mut first, "last_restore_request_id");
            goenc::string(out, self.last_restore_request_id.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `BackupPlan` as upstream declares it at `backup_plan.go:12`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BackupPlan {
    /// `ID` — `json:"id"` (`backup_plan.go:13`).
    pub id: String,
    /// `Name` — `json:"name"` (`backup_plan.go:14`).
    pub name: String,
    /// `ContainerID` — `json:"container_id"` (`backup_plan.go:15`).
    pub container_id: i64,
    /// `Cron` — `json:"cron"` (`backup_plan.go:16`).
    pub cron: String,
    /// `Enabled` — `json:"enabled"` (`backup_plan.go:17`).
    pub enabled: bool,
    /// `Keep` — `json:"keep"` (`backup_plan.go:18`).
    pub keep: i64,
    /// `Incremental` — `json:"incremental",omitempty` (`backup_plan.go:22`).
    pub incremental: bool,
    /// `CreatedAt` — `json:"created_at",omitempty` (`backup_plan.go:23`).
    pub created_at: String,
    /// `LastRunAt` — `json:"last_run_at",omitempty` (`backup_plan.go:25`).
    pub last_run_at: String,
    /// `NextRunAt` — `json:"next_run_at",omitempty` (`backup_plan.go:26`).
    pub next_run_at: String,
    /// `LastStatus` — `json:"last_status",omitempty` (`backup_plan.go:27`).
    pub last_status: String,
    /// `LastError` — `json:"last_error",omitempty` (`backup_plan.go:28`).
    pub last_error: String,
    /// `OwnerType` — `json:"owner_type",omitempty` (`backup_plan.go:33`).
    pub owner_type: String,
    /// `OwnerID` — `json:"owner_id",omitempty` (`backup_plan.go:34`).
    pub owner_id: String,
    /// `Runs` — `json:"runs",omitempty` (`backup_plan.go:36`).
    pub runs: Option<Vec<BackupPlanRun>>,
}

impl BackupPlan {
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
        goenc::key(out, &mut first, "container_id");
        goenc::int(out, self.container_id);
        goenc::key(out, &mut first, "cron");
        goenc::string(out, self.cron.as_bytes());
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "keep");
        goenc::int(out, self.keep);
        if self.incremental {
            goenc::key(out, &mut first, "incremental");
            goenc::bool_(out, self.incremental);
        }
        if !self.created_at.is_empty() {
            goenc::key(out, &mut first, "created_at");
            goenc::string(out, self.created_at.as_bytes());
        }
        if !self.last_run_at.is_empty() {
            goenc::key(out, &mut first, "last_run_at");
            goenc::string(out, self.last_run_at.as_bytes());
        }
        if !self.next_run_at.is_empty() {
            goenc::key(out, &mut first, "next_run_at");
            goenc::string(out, self.next_run_at.as_bytes());
        }
        if !self.last_status.is_empty() {
            goenc::key(out, &mut first, "last_status");
            goenc::string(out, self.last_status.as_bytes());
        }
        if !self.last_error.is_empty() {
            goenc::key(out, &mut first, "last_error");
            goenc::string(out, self.last_error.as_bytes());
        }
        if !self.owner_type.is_empty() {
            goenc::key(out, &mut first, "owner_type");
            goenc::string(out, self.owner_type.as_bytes());
        }
        if !self.owner_id.is_empty() {
            goenc::key(out, &mut first, "owner_id");
            goenc::string(out, self.owner_id.as_bytes());
        }
        if let Some(v) = self.runs.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "runs");
            goenc::array(out, v.as_slice(), BackupPlanRun::write_json)?;
        }
        out.push(b'}');
        Ok(())
    }
}

/// `BackupPlanRun` as upstream declares it at `backup_plan.go:40`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BackupPlanRun {
    /// `At` — `json:"at"` (`backup_plan.go:41`).
    pub at: String,
    /// `Status` — `json:"status"` (`backup_plan.go:42`).
    pub status: String,
    /// `Backups` — `json:"backups"` (`backup_plan.go:43`).
    pub backups: i64,
    /// `Failed` — `json:"failed"` (`backup_plan.go:44`).
    pub failed: i64,
    /// `Error` — `json:"error",omitempty` (`backup_plan.go:45`).
    pub error: String,
    /// `DurationMs` — `json:"duration_ms"` (`backup_plan.go:46`).
    pub duration_ms: i64,
}

impl BackupPlanRun {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "at");
        goenc::string(out, self.at.as_bytes());
        goenc::key(out, &mut first, "status");
        goenc::string(out, self.status.as_bytes());
        goenc::key(out, &mut first, "backups");
        goenc::int(out, self.backups);
        goenc::key(out, &mut first, "failed");
        goenc::int(out, self.failed);
        if !self.error.is_empty() {
            goenc::key(out, &mut first, "error");
            goenc::string(out, self.error.as_bytes());
        }
        goenc::key(out, &mut first, "duration_ms");
        goenc::int(out, self.duration_ms);
        out.push(b'}');
        Ok(())
    }
}

/// `KMSKey` as upstream declares it at `kms.go:11`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KMSKey {
    /// `ID` — `json:"id"` (`kms.go:12`).
    pub id: String,
    /// `Name` — `json:"name"` (`kms.go:13`).
    pub name: String,
    /// `Description` — `json:"description",omitempty` (`kms.go:14`).
    pub description: String,
    /// `Algorithm` — `json:"algorithm"` (`kms.go:15`).
    pub algorithm: String,
    /// `Status` — `json:"status"` (`kms.go:16`).
    pub status: String,
    /// `CreatedAt` — `json:"created_at"` (`kms.go:17`).
    pub created_at: String,
    /// `RotatedAt` — `json:"rotated_at",omitempty` (`kms.go:18`).
    pub rotated_at: String,
    /// `Versions` — `json:"versions"` (`kms.go:19`).
    pub versions: Option<Vec<KMSKeyVersion>>,
}

impl KMSKey {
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
        if !self.description.is_empty() {
            goenc::key(out, &mut first, "description");
            goenc::string(out, self.description.as_bytes());
        }
        goenc::key(out, &mut first, "algorithm");
        goenc::string(out, self.algorithm.as_bytes());
        goenc::key(out, &mut first, "status");
        goenc::string(out, self.status.as_bytes());
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        if !self.rotated_at.is_empty() {
            goenc::key(out, &mut first, "rotated_at");
            goenc::string(out, self.rotated_at.as_bytes());
        }
        goenc::key(out, &mut first, "versions");
        match &self.versions {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), KMSKeyVersion::write_json)?,
        }
        out.push(b'}');
        Ok(())
    }
}

/// `KMSKeyVersion` as upstream declares it at `kms.go:5`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KMSKeyVersion {
    /// `Version` — `json:"version"` (`kms.go:6`).
    pub version: i64,
    /// `Material` — `json:"material"` (`kms.go:7`).
    pub material: String,
    /// `CreatedAt` — `json:"created_at"` (`kms.go:8`).
    pub created_at: String,
}

impl KMSKeyVersion {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "version");
        goenc::int(out, self.version);
        goenc::key(out, &mut first, "material");
        goenc::string(out, self.material.as_bytes());
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        out.push(b'}');
        Ok(())
    }
}
