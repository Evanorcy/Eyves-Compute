// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// Fixture builders behind crates/eyves-core/tests/cfg_model.csv. The same shapes the Go
// oracle builds in refbackend/internal/config/rustoracle_model_build_*.go, from the same
// baked literals. One table used to emit both halves, which is what made the pair trustworthy; since
// the generator is gone the agreement is proved from the other side instead — the Go oracle's
// answers are replayed against these constructors, and `tools/oracles/cfgschema` checks the
// declarations.

//! `backup.rs`'s structs in every shape that needs a named constructor.

use eyves_core::cfg_model::*;


/// `BackupSettings` as `cfg_model.csv`'s `empty` row describes it (`config.go:1871`).
pub fn empty_backup_settings() -> BackupSettings {
    BackupSettings::default()
}

/// `BackupSettings` as `cfg_model.csv`'s `full` row describes it (`config.go:1871`).
pub fn full_backup_settings() -> BackupSettings {
    BackupSettings {
        enabled: true,
        interval_hours: 8,
        keep: 9,
        directory: "directory\x7f\x01<>&\"\\\té\n".to_string(),
        last_backup_at: "last_backup_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_backup_file: "last_backup_file\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `BackupSettings` as `cfg_model.csv`'s `omit` row describes it (`config.go:1871`).
pub fn omit_backup_settings() -> BackupSettings {
    BackupSettings {
        directory: "directory\x7f\x01<>&\"\\\té\n".to_string(),
        last_backup_at: "last_backup_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_backup_file: "last_backup_file\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `BackupSettings` as `cfg_model.csv`'s `lit` row describes it (`config.go:1871`).
pub fn lit_backup_settings() -> BackupSettings {
    BackupSettings {
        enabled: true,
        interval_hours: 8,
        keep: 9,
        directory: "directory\x7f\x01<>&\"\\\té\n".to_string(),
        last_backup_at: "last_backup_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_backup_file: "last_backup_file\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `InstanceBackupSettings` as `cfg_model.csv`'s `empty` row describes it (`config.go:1882`).
pub fn empty_instance_backup_settings() -> InstanceBackupSettings {
    InstanceBackupSettings::default()
}

/// `InstanceBackupSettings` as `cfg_model.csv`'s `full` row describes it (`config.go:1882`).
pub fn full_instance_backup_settings() -> InstanceBackupSettings {
    InstanceBackupSettings {
        enabled: true,
        interval_hours: 8,
        keep: 9,
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `InstanceBackupSettings` as `cfg_model.csv`'s `omit` row describes it (`config.go:1882`).
pub fn omit_instance_backup_settings() -> InstanceBackupSettings {
    InstanceBackupSettings {
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `InstanceBackupSettings` as `cfg_model.csv`'s `lit` row describes it (`config.go:1882`).
pub fn lit_instance_backup_settings() -> InstanceBackupSettings {
    InstanceBackupSettings {
        enabled: true,
        interval_hours: 8,
        keep: 9,
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `RemoteBackupSettings` as `cfg_model.csv`'s `empty` row describes it (`config.go:1909`).
pub fn empty_remote_backup_settings() -> RemoteBackupSettings {
    RemoteBackupSettings::default()
}

/// `RemoteBackupSettings` as `cfg_model.csv`'s `full` row describes it (`config.go:1909`).
pub fn full_remote_backup_settings() -> RemoteBackupSettings {
    RemoteBackupSettings {
        enabled: true,
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        host: "host\x7f\x01<>&\"\\\té\n".to_string(),
        port: -4,
        user: "user\x7f\x01<>&\"\\\té\n".to_string(),
        remote_dir: "remote_dir\x7f\x01<>&\"\\\té\n".to_string(),
        key_path: "key_path\x7f\x01<>&\"\\\té\n".to_string(),
        s3_endpoint: "s3_endpoint\x7f\x01<>&\"\\\té\n".to_string(),
        s3_region: "s3_region\x7f\x01<>&\"\\\té\n".to_string(),
        s3_bucket: "s3_bucket\x7f\x01<>&\"\\\té\n".to_string(),
        s3_prefix: "s3_prefix\x7f\x01<>&\"\\\té\n".to_string(),
        s3_access_key_id: "s3_access_key_id\x7f\x01<>&\"\\\té\n".to_string(),
        s3_secret_access_key: "s3_secret_access_key\x7f\x01<>&\"\\\té\n".to_string(),
        s3_session_token: "s3_session_token\x7f\x01<>&\"\\\té\n".to_string(),
        s3_path_style: false,
        s3_skip_tls_verify: true,
        s3_part_size_mb: 23,
        last_result: "last_result\x7f\x01<>&\"\\\té\n".to_string(),
        last_error: "last_error\x7f\x01<>&\"\\\té\n".to_string(),
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `RemoteBackupSettings` as `cfg_model.csv`'s `omit` row describes it (`config.go:1909`).
pub fn omit_remote_backup_settings() -> RemoteBackupSettings {
    RemoteBackupSettings {
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        key_path: "key_path\x7f\x01<>&\"\\\té\n".to_string(),
        s3_endpoint: "s3_endpoint\x7f\x01<>&\"\\\té\n".to_string(),
        s3_region: "s3_region\x7f\x01<>&\"\\\té\n".to_string(),
        s3_bucket: "s3_bucket\x7f\x01<>&\"\\\té\n".to_string(),
        s3_prefix: "s3_prefix\x7f\x01<>&\"\\\té\n".to_string(),
        s3_access_key_id: "s3_access_key_id\x7f\x01<>&\"\\\té\n".to_string(),
        s3_secret_access_key: "s3_secret_access_key\x7f\x01<>&\"\\\té\n".to_string(),
        s3_session_token: "s3_session_token\x7f\x01<>&\"\\\té\n".to_string(),
        s3_part_size_mb: 23,
        last_result: "last_result\x7f\x01<>&\"\\\té\n".to_string(),
        last_error: "last_error\x7f\x01<>&\"\\\té\n".to_string(),
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `RemoteBackupSettings` as `cfg_model.csv`'s `lit` row describes it (`config.go:1909`).
pub fn lit_remote_backup_settings() -> RemoteBackupSettings {
    RemoteBackupSettings {
        enabled: true,
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        host: "host\x7f\x01<>&\"\\\té\n".to_string(),
        port: -4,
        user: "user\x7f\x01<>&\"\\\té\n".to_string(),
        remote_dir: "remote_dir\x7f\x01<>&\"\\\té\n".to_string(),
        key_path: "key_path\x7f\x01<>&\"\\\té\n".to_string(),
        s3_endpoint: "s3_endpoint\x7f\x01<>&\"\\\té\n".to_string(),
        s3_region: "s3_region\x7f\x01<>&\"\\\té\n".to_string(),
        s3_bucket: "s3_bucket\x7f\x01<>&\"\\\té\n".to_string(),
        s3_prefix: "s3_prefix\x7f\x01<>&\"\\\té\n".to_string(),
        s3_access_key_id: "s3_access_key_id\x7f\x01<>&\"\\\té\n".to_string(),
        s3_secret_access_key: "s3_secret_access_key\x7f\x01<>&\"\\\té\n".to_string(),
        s3_session_token: "s3_session_token\x7f\x01<>&\"\\\té\n".to_string(),
        s3_path_style: false,
        s3_skip_tls_verify: true,
        s3_part_size_mb: 23,
        last_result: "last_result\x7f\x01<>&\"\\\té\n".to_string(),
        last_error: "last_error\x7f\x01<>&\"\\\té\n".to_string(),
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `BackupRecord` as `cfg_model.csv`'s `empty` row describes it (`config.go:1794`).
pub fn empty_backup_record() -> BackupRecord {
    BackupRecord::default()
}

/// `BackupRecord` as `cfg_model.csv`'s `full` row describes it (`config.go:1794`).
pub fn full_backup_record() -> BackupRecord {
    BackupRecord {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        filename: "filename\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: 9,
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `BackupRecord` as `cfg_model.csv`'s `omit` row describes it (`config.go:1794`).
pub fn omit_backup_record() -> BackupRecord {
    BackupRecord::default()
}

/// `BackupRecord` as `cfg_model.csv`'s `lit` row describes it (`config.go:1794`).
pub fn lit_backup_record() -> BackupRecord {
    BackupRecord {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        filename: "filename\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: 9,
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `InstanceBackup` as `cfg_model.csv`'s `empty` row describes it (`config.go:1806`).
pub fn empty_instance_backup() -> InstanceBackup {
    InstanceBackup::default()
}

/// `InstanceBackup` as `cfg_model.csv`'s `full` row describes it (`config.go:1806`).
pub fn full_instance_backup() -> InstanceBackup {
    InstanceBackup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: 8,
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        created_by: "created_by\x7f\x01<>&\"\\\té\n".to_string(),
        scheduled: true,
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: 15,
        encrypted: true,
        encryption: "encryption\x7f\x01<>&\"\\\té\n".to_string(),
        remote_uploaded: false,
        remote_error: "remote_error\x7f\x01<>&\"\\\té\n".to_string(),
        incremental: true,
        base_backup_id: "base_backup_id\x7f\x01<>&\"\\\té\n".to_string(),
        full_fallback_reason: "full_fallback_reason\x7f\x01<>&\"\\\té\n".to_string(),
        restore_status: "restore_status\x7f\x01<>&\"\\\té\n".to_string(),
        last_restore_at: "last_restore_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_restore_error: "last_restore_error\x7f\x01<>&\"\\\té\n".to_string(),
        last_restore_request_id: "last_restore_request_id\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `InstanceBackup` as `cfg_model.csv`'s `omit` row describes it (`config.go:1806`).
pub fn omit_instance_backup() -> InstanceBackup {
    InstanceBackup {
        scheduled: true,
        encrypted: true,
        encryption: "encryption\x7f\x01<>&\"\\\té\n".to_string(),
        remote_uploaded: false,
        remote_error: "remote_error\x7f\x01<>&\"\\\té\n".to_string(),
        incremental: true,
        base_backup_id: "base_backup_id\x7f\x01<>&\"\\\té\n".to_string(),
        full_fallback_reason: "full_fallback_reason\x7f\x01<>&\"\\\té\n".to_string(),
        restore_status: "restore_status\x7f\x01<>&\"\\\té\n".to_string(),
        last_restore_at: "last_restore_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_restore_error: "last_restore_error\x7f\x01<>&\"\\\té\n".to_string(),
        last_restore_request_id: "last_restore_request_id\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `InstanceBackup` as `cfg_model.csv`'s `lit` row describes it (`config.go:1806`).
pub fn lit_instance_backup() -> InstanceBackup {
    InstanceBackup {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: 8,
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        kind: "kind\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        created_by: "created_by\x7f\x01<>&\"\\\té\n".to_string(),
        scheduled: true,
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: 15,
        encrypted: true,
        encryption: "encryption\x7f\x01<>&\"\\\té\n".to_string(),
        remote_uploaded: false,
        remote_error: "remote_error\x7f\x01<>&\"\\\té\n".to_string(),
        incremental: true,
        base_backup_id: "base_backup_id\x7f\x01<>&\"\\\té\n".to_string(),
        full_fallback_reason: "full_fallback_reason\x7f\x01<>&\"\\\té\n".to_string(),
        restore_status: "restore_status\x7f\x01<>&\"\\\té\n".to_string(),
        last_restore_at: "last_restore_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_restore_error: "last_restore_error\x7f\x01<>&\"\\\té\n".to_string(),
        last_restore_request_id: "last_restore_request_id\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `BackupPlan` as `cfg_model.csv`'s `empty` row describes it (`backup_plan.go:12`).
pub fn empty_backup_plan() -> BackupPlan {
    BackupPlan {
        runs: Some(Vec::new()),
        ..Default::default()
    }
}

/// `BackupPlan` as `cfg_model.csv`'s `full` row describes it (`backup_plan.go:12`).
pub fn full_backup_plan() -> BackupPlan {
    BackupPlan {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: 9,
        cron: "cron\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: true,
        keep: 12,
        incremental: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        next_run_at: "next_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_status: "last_status\x7f\x01<>&\"\\\té\n".to_string(),
        last_error: "last_error\x7f\x01<>&\"\\\té\n".to_string(),
        owner_type: "owner_type\x7f\x01<>&\"\\\té\n".to_string(),
        owner_id: "owner_id\x7f\x01<>&\"\\\té\n".to_string(),
        runs: Some(vec![super::backup::full_backup_plan_run(), super::backup::full_backup_plan_run(), super::backup::full_backup_plan_run()]),
        ..Default::default()
    }
}

/// `BackupPlan` as `cfg_model.csv`'s `omit` row describes it (`backup_plan.go:12`).
pub fn omit_backup_plan() -> BackupPlan {
    BackupPlan {
        incremental: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        next_run_at: "next_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_status: "last_status\x7f\x01<>&\"\\\té\n".to_string(),
        last_error: "last_error\x7f\x01<>&\"\\\té\n".to_string(),
        owner_type: "owner_type\x7f\x01<>&\"\\\té\n".to_string(),
        owner_id: "owner_id\x7f\x01<>&\"\\\té\n".to_string(),
        runs: Some(vec![super::backup::full_backup_plan_run(), super::backup::full_backup_plan_run(), super::backup::full_backup_plan_run()]),
        ..Default::default()
    }
}

/// `BackupPlan` as `cfg_model.csv`'s `lit` row describes it (`backup_plan.go:12`).
pub fn lit_backup_plan() -> BackupPlan {
    BackupPlan {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: 9,
        cron: "cron\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: true,
        keep: 12,
        incremental: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_run_at: "last_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        next_run_at: "next_run_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_status: "last_status\x7f\x01<>&\"\\\té\n".to_string(),
        last_error: "last_error\x7f\x01<>&\"\\\té\n".to_string(),
        owner_type: "owner_type\x7f\x01<>&\"\\\té\n".to_string(),
        owner_id: "owner_id\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `BackupPlanRun` as `cfg_model.csv`'s `empty` row describes it (`backup_plan.go:40`).
pub fn empty_backup_plan_run() -> BackupPlanRun {
    BackupPlanRun::default()
}

/// `BackupPlanRun` as `cfg_model.csv`'s `full` row describes it (`backup_plan.go:40`).
pub fn full_backup_plan_run() -> BackupPlanRun {
    BackupPlanRun {
        at: "at\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        backups: 9,
        failed: -4,
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        duration_ms: 12,
        ..Default::default()
    }
}

/// `BackupPlanRun` as `cfg_model.csv`'s `omit` row describes it (`backup_plan.go:40`).
pub fn omit_backup_plan_run() -> BackupPlanRun {
    BackupPlanRun {
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `BackupPlanRun` as `cfg_model.csv`'s `lit` row describes it (`backup_plan.go:40`).
pub fn lit_backup_plan_run() -> BackupPlanRun {
    BackupPlanRun {
        at: "at\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        backups: 9,
        failed: -4,
        error: "error\x7f\x01<>&\"\\\té\n".to_string(),
        duration_ms: 12,
        ..Default::default()
    }
}

/// `KMSKey` as `cfg_model.csv`'s `empty` row describes it (`kms.go:11`).
pub fn empty_kms_key() -> KMSKey {
    KMSKey {
        versions: Some(Vec::new()),
        ..Default::default()
    }
}

/// `KMSKey` as `cfg_model.csv`'s `full` row describes it (`kms.go:11`).
pub fn full_kms_key() -> KMSKey {
    KMSKey {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        algorithm: "algorithm\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        rotated_at: "rotated_at\x7f\x01<>&\"\\\té\n".to_string(),
        versions: Some(vec![super::backup::full_kms_key_version(), super::backup::full_kms_key_version(), super::backup::full_kms_key_version()]),
        ..Default::default()
    }
}

/// `KMSKey` as `cfg_model.csv`'s `omit` row describes it (`kms.go:11`).
pub fn omit_kms_key() -> KMSKey {
    KMSKey {
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        rotated_at: "rotated_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `KMSKey` as `cfg_model.csv`'s `lit` row describes it (`kms.go:11`).
pub fn lit_kms_key() -> KMSKey {
    KMSKey {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        algorithm: "algorithm\x7f\x01<>&\"\\\té\n".to_string(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        rotated_at: "rotated_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `KMSKeyVersion` as `cfg_model.csv`'s `empty` row describes it (`kms.go:5`).
pub fn empty_kms_key_version() -> KMSKeyVersion {
    KMSKeyVersion::default()
}

/// `KMSKeyVersion` as `cfg_model.csv`'s `full` row describes it (`kms.go:5`).
pub fn full_kms_key_version() -> KMSKeyVersion {
    KMSKeyVersion {
        version: 7,
        material: "material\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `KMSKeyVersion` as `cfg_model.csv`'s `omit` row describes it (`kms.go:5`).
pub fn omit_kms_key_version() -> KMSKeyVersion {
    KMSKeyVersion::default()
}

/// `KMSKeyVersion` as `cfg_model.csv`'s `lit` row describes it (`kms.go:5`).
pub fn lit_kms_key_version() -> KMSKeyVersion {
    KMSKeyVersion {
        version: 7,
        material: "material\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}
