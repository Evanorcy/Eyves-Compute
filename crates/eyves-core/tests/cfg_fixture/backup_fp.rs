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

use super::backup::*;

/// `BackupSettings` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_backup_settings(value: &BackupSettings, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "IntervalHours" => fingerprint(&value.interval_hours),
        "Keep" => fingerprint(&value.keep),
        "Directory" => fingerprint(&value.directory),
        "LastBackupAt" => fingerprint(&value.last_backup_at),
        "LastBackupFile" => fingerprint(&value.last_backup_file),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `InstanceBackupSettings` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_instance_backup_settings(value: &InstanceBackupSettings, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "IntervalHours" => fingerprint(&value.interval_hours),
        "Keep" => fingerprint(&value.keep),
        "LastRunAt" => fingerprint(&value.last_run_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `RemoteBackupSettings` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_remote_backup_settings(value: &RemoteBackupSettings, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "Kind" => fingerprint(&value.kind),
        "Host" => fingerprint(&value.host),
        "Port" => fingerprint(&value.port),
        "User" => fingerprint(&value.user),
        "RemoteDir" => fingerprint(&value.remote_dir),
        "KeyPath" => fingerprint(&value.key_path),
        "S3Endpoint" => fingerprint(&value.s3_endpoint),
        "S3Region" => fingerprint(&value.s3_region),
        "S3Bucket" => fingerprint(&value.s3_bucket),
        "S3Prefix" => fingerprint(&value.s3_prefix),
        "S3AccessKeyID" => fingerprint(&value.s3_access_key_id),
        "S3SecretAccessKey" => fingerprint(&value.s3_secret_access_key),
        "S3SessionToken" => fingerprint(&value.s3_session_token),
        "S3PathStyle" => fingerprint(&value.s3_path_style),
        "S3SkipTLSVerify" => fingerprint(&value.s3_skip_tls_verify),
        "S3PartSizeMB" => fingerprint(&value.s3_part_size_mb),
        "LastResult" => fingerprint(&value.last_result),
        "LastError" => fingerprint(&value.last_error),
        "LastRunAt" => fingerprint(&value.last_run_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `BackupRecord` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_backup_record(value: &BackupRecord, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Filename" => fingerprint(&value.filename),
        "SizeBytes" => fingerprint(&value.size_bytes),
        "Kind" => fingerprint(&value.kind),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `InstanceBackup` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_instance_backup(value: &InstanceBackup, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "ContainerID" => fingerprint(&value.container_id),
        "ContainerName" => fingerprint(&value.container_name),
        "Kind" => fingerprint(&value.kind),
        "CreatedAt" => fingerprint(&value.created_at),
        "CreatedBy" => fingerprint(&value.created_by),
        "Scheduled" => fingerprint(&value.scheduled),
        "Path" => fingerprint(&value.path),
        "SizeBytes" => fingerprint(&value.size_bytes),
        "Encrypted" => fingerprint(&value.encrypted),
        "Encryption" => fingerprint(&value.encryption),
        "RemoteUploaded" => fingerprint(&value.remote_uploaded),
        "RemoteError" => fingerprint(&value.remote_error),
        "Incremental" => fingerprint(&value.incremental),
        "BaseBackupID" => fingerprint(&value.base_backup_id),
        "FullFallbackReason" => fingerprint(&value.full_fallback_reason),
        "RestoreStatus" => fingerprint(&value.restore_status),
        "LastRestoreAt" => fingerprint(&value.last_restore_at),
        "LastRestoreError" => fingerprint(&value.last_restore_error),
        "LastRestoreRequestID" => fingerprint(&value.last_restore_request_id),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `BackupPlan` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_backup_plan(value: &BackupPlan, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "ContainerID" => fingerprint(&value.container_id),
        "Cron" => fingerprint(&value.cron),
        "Enabled" => fingerprint(&value.enabled),
        "Keep" => fingerprint(&value.keep),
        "Incremental" => fingerprint(&value.incremental),
        "CreatedAt" => fingerprint(&value.created_at),
        "LastRunAt" => fingerprint(&value.last_run_at),
        "NextRunAt" => fingerprint(&value.next_run_at),
        "LastStatus" => fingerprint(&value.last_status),
        "LastError" => fingerprint(&value.last_error),
        "OwnerType" => fingerprint(&value.owner_type),
        "OwnerID" => fingerprint(&value.owner_id),
        "Runs" => fingerprint(&value.runs),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `BackupPlanRun` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_backup_plan_run(value: &BackupPlanRun, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "At" => fingerprint(&value.at),
        "Status" => fingerprint(&value.status),
        "Backups" => fingerprint(&value.backups),
        "Failed" => fingerprint(&value.failed),
        "Error" => fingerprint(&value.error),
        "DurationMs" => fingerprint(&value.duration_ms),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `KMSKey` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_kms_key(value: &KMSKey, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Description" => fingerprint(&value.description),
        "Algorithm" => fingerprint(&value.algorithm),
        "Status" => fingerprint(&value.status),
        "CreatedAt" => fingerprint(&value.created_at),
        "RotatedAt" => fingerprint(&value.rotated_at),
        "Versions" => fingerprint(&value.versions),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `KMSKeyVersion` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_kms_key_version(value: &KMSKeyVersion, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Version" => fingerprint(&value.version),
        "Material" => fingerprint(&value.material),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `(struct, op, path)` for this group's structs — the three input columns of
/// `cfg_fingerprint.csv`. `None` means this tree has no builder for that pair, which is a
/// generator bug rather than a Go divergence.
pub fn project(name: &str, op: &str, path: &str) -> Option<String> {
    match name {
        "BackupSettings" => match op {
            "zero" => fp_project_backup_settings(&BackupSettings::default(), path),
            "empty" => fp_project_backup_settings(&empty_backup_settings(), path),
            "full" => fp_project_backup_settings(&full_backup_settings(), path),
            "omit" => fp_project_backup_settings(&omit_backup_settings(), path),
            "lit" => fp_project_backup_settings(&lit_backup_settings(), path),
            _ => None,
        },
        "InstanceBackupSettings" => match op {
            "zero" => fp_project_instance_backup_settings(&InstanceBackupSettings::default(), path),
            "empty" => fp_project_instance_backup_settings(&empty_instance_backup_settings(), path),
            "full" => fp_project_instance_backup_settings(&full_instance_backup_settings(), path),
            "omit" => fp_project_instance_backup_settings(&omit_instance_backup_settings(), path),
            "lit" => fp_project_instance_backup_settings(&lit_instance_backup_settings(), path),
            _ => None,
        },
        "RemoteBackupSettings" => match op {
            "zero" => fp_project_remote_backup_settings(&RemoteBackupSettings::default(), path),
            "empty" => fp_project_remote_backup_settings(&empty_remote_backup_settings(), path),
            "full" => fp_project_remote_backup_settings(&full_remote_backup_settings(), path),
            "omit" => fp_project_remote_backup_settings(&omit_remote_backup_settings(), path),
            "lit" => fp_project_remote_backup_settings(&lit_remote_backup_settings(), path),
            _ => None,
        },
        "BackupRecord" => match op {
            "zero" => fp_project_backup_record(&BackupRecord::default(), path),
            "empty" => fp_project_backup_record(&empty_backup_record(), path),
            "full" => fp_project_backup_record(&full_backup_record(), path),
            "omit" => fp_project_backup_record(&omit_backup_record(), path),
            "lit" => fp_project_backup_record(&lit_backup_record(), path),
            _ => None,
        },
        "InstanceBackup" => match op {
            "zero" => fp_project_instance_backup(&InstanceBackup::default(), path),
            "empty" => fp_project_instance_backup(&empty_instance_backup(), path),
            "full" => fp_project_instance_backup(&full_instance_backup(), path),
            "omit" => fp_project_instance_backup(&omit_instance_backup(), path),
            "lit" => fp_project_instance_backup(&lit_instance_backup(), path),
            _ => None,
        },
        "BackupPlan" => match op {
            "zero" => fp_project_backup_plan(&BackupPlan::default(), path),
            "empty" => fp_project_backup_plan(&empty_backup_plan(), path),
            "full" => fp_project_backup_plan(&full_backup_plan(), path),
            "omit" => fp_project_backup_plan(&omit_backup_plan(), path),
            "lit" => fp_project_backup_plan(&lit_backup_plan(), path),
            _ => None,
        },
        "BackupPlanRun" => match op {
            "zero" => fp_project_backup_plan_run(&BackupPlanRun::default(), path),
            "empty" => fp_project_backup_plan_run(&empty_backup_plan_run(), path),
            "full" => fp_project_backup_plan_run(&full_backup_plan_run(), path),
            "omit" => fp_project_backup_plan_run(&omit_backup_plan_run(), path),
            "lit" => fp_project_backup_plan_run(&lit_backup_plan_run(), path),
            _ => None,
        },
        "KMSKey" => match op {
            "zero" => fp_project_kms_key(&KMSKey::default(), path),
            "empty" => fp_project_kms_key(&empty_kms_key(), path),
            "full" => fp_project_kms_key(&full_kms_key(), path),
            "omit" => fp_project_kms_key(&omit_kms_key(), path),
            "lit" => fp_project_kms_key(&lit_kms_key(), path),
            _ => None,
        },
        "KMSKeyVersion" => match op {
            "zero" => fp_project_kms_key_version(&KMSKeyVersion::default(), path),
            "empty" => fp_project_kms_key_version(&empty_kms_key_version(), path),
            "full" => fp_project_kms_key_version(&full_kms_key_version(), path),
            "omit" => fp_project_kms_key_version(&omit_kms_key_version(), path),
            "lit" => fp_project_kms_key_version(&lit_kms_key_version(), path),
            _ => None,
        },
        _ => None,
    }
}
