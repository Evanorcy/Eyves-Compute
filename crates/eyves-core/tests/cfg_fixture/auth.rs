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

//! `auth.rs`'s structs in every shape that needs a named constructor.

use eyves_core::cfg_model::*;


/// `AdminAccount` as `cfg_model.csv`'s `empty` row describes it (`config.go:1418`).
pub fn empty_admin_account() -> AdminAccount {
    AdminAccount {
        backup_codes: Some(Vec::new()),
        ..Default::default()
    }
}

/// `AdminAccount` as `cfg_model.csv`'s `full` row describes it (`config.go:1418`).
pub fn full_admin_account() -> AdminAccount {
    AdminAccount {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        username: "username\x7f\x01<>&\"\\\té\n".to_string(),
        pass_hash: "pass_hash\x7f\x01<>&\"\\\té\n".to_string(),
        role: "role\x7f\x01<>&\"\\\té\n".to_string(),
        token_version: 11,
        disabled: false,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_login_at: "last_login_at\x7f\x01<>&\"\\\té\n".to_string(),
        totp_secret: "totp_secret\x7f\x01<>&\"\\\té\n".to_string(),
        totp_enabled: true,
        backup_codes: Some(vec!["backup_codes\x7f\x01<>&\"\\\té\n".to_string(), "backup_codes2\x7f\x01<>&\"\\\té\n".to_string(), "backup_codes3\x7f\x01<>&\"\\\té\n".to_string()]),
        totp_last_counter: 19,
        ..Default::default()
    }
}

/// `AdminAccount` as `cfg_model.csv`'s `omit` row describes it (`config.go:1418`).
pub fn omit_admin_account() -> AdminAccount {
    AdminAccount {
        disabled: false,
        last_login_at: "last_login_at\x7f\x01<>&\"\\\té\n".to_string(),
        totp_secret: "totp_secret\x7f\x01<>&\"\\\té\n".to_string(),
        totp_enabled: true,
        backup_codes: Some(vec!["backup_codes\x7f\x01<>&\"\\\té\n".to_string(), "backup_codes2\x7f\x01<>&\"\\\té\n".to_string(), "backup_codes3\x7f\x01<>&\"\\\té\n".to_string()]),
        totp_last_counter: 19,
        ..Default::default()
    }
}

/// `AdminAccount` as `cfg_model.csv`'s `lit` row describes it (`config.go:1418`).
pub fn lit_admin_account() -> AdminAccount {
    AdminAccount {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        username: "username\x7f\x01<>&\"\\\té\n".to_string(),
        pass_hash: "pass_hash\x7f\x01<>&\"\\\té\n".to_string(),
        role: "role\x7f\x01<>&\"\\\té\n".to_string(),
        token_version: 11,
        disabled: false,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_login_at: "last_login_at\x7f\x01<>&\"\\\té\n".to_string(),
        totp_secret: "totp_secret\x7f\x01<>&\"\\\té\n".to_string(),
        totp_enabled: true,
        totp_last_counter: 19,
        ..Default::default()
    }
}

/// `SubUser` as `cfg_model.csv`'s `empty` row describes it (`config.go:1510`).
pub fn empty_sub_user() -> SubUser {
    SubUser {
        container_names: Some(Vec::new()),
        container_uuids: Some(Vec::new()),
        allowed_image_ids: Some(Vec::new()),
        backup_codes: Some(Vec::new()),
        ..Default::default()
    }
}

/// `SubUser` as `cfg_model.csv`'s `full` row describes it (`config.go:1510`).
pub fn full_sub_user() -> SubUser {
    SubUser {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        username: "username\x7f\x01<>&\"\\\té\n".to_string(),
        email: "email\x7f\x01<>&\"\\\té\n".to_string(),
        password: "password\x7f\x01<>&\"\\\té\n".to_string(),
        pass_hash: "pass_hash\x7f\x01<>&\"\\\té\n".to_string(),
        role: "role\x7f\x01<>&\"\\\té\n".to_string(),
        tenant: "tenant\x7f\x01<>&\"\\\té\n".to_string(),
        container_names: Some(vec!["container_names\x7f\x01<>&\"\\\té\n".to_string(), "container_names2\x7f\x01<>&\"\\\té\n".to_string(), "container_names3\x7f\x01<>&\"\\\té\n".to_string()]),
        container_uuids: Some(vec!["container_uuids\x7f\x01<>&\"\\\té\n".to_string(), "container_uuids2\x7f\x01<>&\"\\\té\n".to_string(), "container_uuids3\x7f\x01<>&\"\\\té\n".to_string()]),
        allowed_image_ids: Some(vec!["allowed_image_ids\x7f\x01<>&\"\\\té\n".to_string(), "allowed_image_ids2\x7f\x01<>&\"\\\té\n".to_string(), "allowed_image_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        image_limit_configured: true,
        access_code: "access_code\x7f\x01<>&\"\\\té\n".to_string(),
        access_code_password: "access_code_password\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        token_version: -16,
        totp_required: true,
        totp_secret: "totp_secret\x7f\x01<>&\"\\\té\n".to_string(),
        totp_enabled: true,
        backup_codes: Some(vec!["backup_codes\x7f\x01<>&\"\\\té\n".to_string(), "backup_codes2\x7f\x01<>&\"\\\té\n".to_string(), "backup_codes3\x7f\x01<>&\"\\\té\n".to_string()]),
        totp_last_counter: 28,
        ..Default::default()
    }
}

/// `SubUser` as `cfg_model.csv`'s `omit` row describes it (`config.go:1510`).
pub fn omit_sub_user() -> SubUser {
    SubUser {
        email: "email\x7f\x01<>&\"\\\té\n".to_string(),
        password: "password\x7f\x01<>&\"\\\té\n".to_string(),
        tenant: "tenant\x7f\x01<>&\"\\\té\n".to_string(),
        container_uuids: Some(vec!["container_uuids\x7f\x01<>&\"\\\té\n".to_string(), "container_uuids2\x7f\x01<>&\"\\\té\n".to_string(), "container_uuids3\x7f\x01<>&\"\\\té\n".to_string()]),
        allowed_image_ids: Some(vec!["allowed_image_ids\x7f\x01<>&\"\\\té\n".to_string(), "allowed_image_ids2\x7f\x01<>&\"\\\té\n".to_string(), "allowed_image_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        image_limit_configured: true,
        access_code_password: "access_code_password\x7f\x01<>&\"\\\té\n".to_string(),
        totp_required: true,
        totp_secret: "totp_secret\x7f\x01<>&\"\\\té\n".to_string(),
        totp_enabled: true,
        backup_codes: Some(vec!["backup_codes\x7f\x01<>&\"\\\té\n".to_string(), "backup_codes2\x7f\x01<>&\"\\\té\n".to_string(), "backup_codes3\x7f\x01<>&\"\\\té\n".to_string()]),
        totp_last_counter: 28,
        ..Default::default()
    }
}

/// `SubUser` as `cfg_model.csv`'s `lit` row describes it (`config.go:1510`).
pub fn lit_sub_user() -> SubUser {
    SubUser {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        username: "username\x7f\x01<>&\"\\\té\n".to_string(),
        email: "email\x7f\x01<>&\"\\\té\n".to_string(),
        password: "password\x7f\x01<>&\"\\\té\n".to_string(),
        pass_hash: "pass_hash\x7f\x01<>&\"\\\té\n".to_string(),
        role: "role\x7f\x01<>&\"\\\té\n".to_string(),
        tenant: "tenant\x7f\x01<>&\"\\\té\n".to_string(),
        image_limit_configured: true,
        access_code: "access_code\x7f\x01<>&\"\\\té\n".to_string(),
        access_code_password: "access_code_password\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        token_version: -16,
        totp_required: true,
        totp_secret: "totp_secret\x7f\x01<>&\"\\\té\n".to_string(),
        totp_enabled: true,
        totp_last_counter: 28,
        ..Default::default()
    }
}

/// `ApiKeyConfig` as `cfg_model.csv`'s `empty` row describes it (`config.go:1243`).
pub fn empty_api_key_config() -> ApiKeyConfig {
    ApiKeyConfig {
        scopes: Some(Vec::new()),
        container_uuids: Some(Vec::new()),
        ..Default::default()
    }
}

/// `ApiKeyConfig` as `cfg_model.csv`'s `full` row describes it (`config.go:1243`).
pub fn full_api_key_config() -> ApiKeyConfig {
    ApiKeyConfig {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        key_hash: "key_hash\x7f\x01<>&\"\\\té\n".to_string(),
        key_fingerprint: "key_fingerprint\x7f\x01<>&\"\\\té\n".to_string(),
        prefix: "prefix\x7f\x01<>&\"\\\té\n".to_string(),
        ip_whitelist: "ip_whitelist\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_used: "last_used\x7f\x01<>&\"\\\té\n".to_string(),
        scopes: Some(vec!["scopes\x7f\x01<>&\"\\\té\n".to_string(), "scopes2\x7f\x01<>&\"\\\té\n".to_string(), "scopes3\x7f\x01<>&\"\\\té\n".to_string()]),
        expires_at: "expires_at\x7f\x01<>&\"\\\té\n".to_string(),
        disabled: true,
        container_uuids: Some(vec!["container_uuids\x7f\x01<>&\"\\\té\n".to_string(), "container_uuids2\x7f\x01<>&\"\\\té\n".to_string(), "container_uuids3\x7f\x01<>&\"\\\té\n".to_string()]),
        last_used_ip: "last_used_ip\x7f\x01<>&\"\\\té\n".to_string(),
        rate_limit_per_minute: 20,
        revoked_at: "revoked_at\x7f\x01<>&\"\\\té\n".to_string(),
        owner_sub_user_id: "owner_sub_user_id\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ApiKeyConfig` as `cfg_model.csv`'s `omit` row describes it (`config.go:1243`).
pub fn omit_api_key_config() -> ApiKeyConfig {
    ApiKeyConfig {
        key_fingerprint: "key_fingerprint\x7f\x01<>&\"\\\té\n".to_string(),
        scopes: Some(vec!["scopes\x7f\x01<>&\"\\\té\n".to_string(), "scopes2\x7f\x01<>&\"\\\té\n".to_string(), "scopes3\x7f\x01<>&\"\\\té\n".to_string()]),
        expires_at: "expires_at\x7f\x01<>&\"\\\té\n".to_string(),
        disabled: true,
        container_uuids: Some(vec!["container_uuids\x7f\x01<>&\"\\\té\n".to_string(), "container_uuids2\x7f\x01<>&\"\\\té\n".to_string(), "container_uuids3\x7f\x01<>&\"\\\té\n".to_string()]),
        last_used_ip: "last_used_ip\x7f\x01<>&\"\\\té\n".to_string(),
        rate_limit_per_minute: 20,
        revoked_at: "revoked_at\x7f\x01<>&\"\\\té\n".to_string(),
        owner_sub_user_id: "owner_sub_user_id\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ApiKeyConfig` as `cfg_model.csv`'s `lit` row describes it (`config.go:1243`).
pub fn lit_api_key_config() -> ApiKeyConfig {
    ApiKeyConfig {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        key_hash: "key_hash\x7f\x01<>&\"\\\té\n".to_string(),
        key_fingerprint: "key_fingerprint\x7f\x01<>&\"\\\té\n".to_string(),
        prefix: "prefix\x7f\x01<>&\"\\\té\n".to_string(),
        ip_whitelist: "ip_whitelist\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_used: "last_used\x7f\x01<>&\"\\\té\n".to_string(),
        expires_at: "expires_at\x7f\x01<>&\"\\\té\n".to_string(),
        disabled: true,
        last_used_ip: "last_used_ip\x7f\x01<>&\"\\\té\n".to_string(),
        rate_limit_per_minute: 20,
        revoked_at: "revoked_at\x7f\x01<>&\"\\\té\n".to_string(),
        owner_sub_user_id: "owner_sub_user_id\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SSHKey` as `cfg_model.csv`'s `empty` row describes it (`config.go:330`).
pub fn empty_ssh_key() -> SSHKey {
    SSHKey::default()
}

/// `SSHKey` as `cfg_model.csv`'s `full` row describes it (`config.go:330`).
pub fn full_ssh_key() -> SSHKey {
    SSHKey {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        public_key: "public_key\x7f\x01<>&\"\\\té\n".to_string(),
        fingerprint: "fingerprint\x7f\x01<>&\"\\\té\n".to_string(),
        type_: "type\x7f\x01<>&\"\\\té\n".to_string(),
        owner_id: "owner_id\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_used_at: "last_used_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SSHKey` as `cfg_model.csv`'s `omit` row describes it (`config.go:330`).
pub fn omit_ssh_key() -> SSHKey {
    SSHKey {
        last_used_at: "last_used_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SSHKey` as `cfg_model.csv`'s `lit` row describes it (`config.go:330`).
pub fn lit_ssh_key() -> SSHKey {
    SSHKey {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        public_key: "public_key\x7f\x01<>&\"\\\té\n".to_string(),
        fingerprint: "fingerprint\x7f\x01<>&\"\\\té\n".to_string(),
        type_: "type\x7f\x01<>&\"\\\té\n".to_string(),
        owner_id: "owner_id\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        last_used_at: "last_used_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PanelAccessPolicy` as `cfg_model.csv`'s `empty` row describes it (`panel_access.go:12`).
pub fn empty_panel_access_policy() -> PanelAccessPolicy {
    PanelAccessPolicy {
        allowed_sources: Some(Vec::new()),
        trusted_proxies: Some(Vec::new()),
        blocked_sources: Some(Vec::new()),
        ..Default::default()
    }
}

/// `PanelAccessPolicy` as `cfg_model.csv`'s `full` row describes it (`panel_access.go:12`).
pub fn full_panel_access_policy() -> PanelAccessPolicy {
    PanelAccessPolicy {
        enabled: true,
        allowed_sources: Some(vec!["allowed_sources\x7f\x01<>&\"\\\té\n".to_string(), "allowed_sources2\x7f\x01<>&\"\\\té\n".to_string(), "allowed_sources3\x7f\x01<>&\"\\\té\n".to_string()]),
        trusted_proxies: Some(vec!["trusted_proxies\x7f\x01<>&\"\\\té\n".to_string(), "trusted_proxies2\x7f\x01<>&\"\\\té\n".to_string(), "trusted_proxies3\x7f\x01<>&\"\\\té\n".to_string()]),
        blocked_sources: Some(vec!["blocked_sources\x7f\x01<>&\"\\\té\n".to_string(), "blocked_sources2\x7f\x01<>&\"\\\té\n".to_string(), "blocked_sources3\x7f\x01<>&\"\\\té\n".to_string()]),
        ..Default::default()
    }
}

/// `PanelAccessPolicy` as `cfg_model.csv`'s `omit` row describes it (`panel_access.go:12`).
pub fn omit_panel_access_policy() -> PanelAccessPolicy {
    PanelAccessPolicy::default()
}

/// `PanelAccessPolicy` as `cfg_model.csv`'s `lit` row describes it (`panel_access.go:12`).
pub fn lit_panel_access_policy() -> PanelAccessPolicy {
    PanelAccessPolicy {
        enabled: true,
        ..Default::default()
    }
}

/// `Tenant` as `cfg_model.csv`'s `empty` row describes it (`config.go:2029`).
pub fn empty_tenant() -> Tenant {
    Tenant::default()
}

/// `Tenant` as `cfg_model.csv`'s `full` row describes it (`config.go:2029`).
pub fn full_tenant() -> Tenant {
    Tenant {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        container_quota: -4,
        vcpu_quota: 11,
        ram_quota_mb: 12,
        disk_quota_gb: 13,
        bandwidth_down_mbps: -8,
        bandwidth_up_mbps: 15,
        sub_user_quota: 16,
        public_ipv4_quota: 17,
        ipv6_quota: -12,
        enabled: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Tenant` as `cfg_model.csv`'s `omit` row describes it (`config.go:2029`).
pub fn omit_tenant() -> Tenant {
    Tenant {
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Tenant` as `cfg_model.csv`'s `lit` row describes it (`config.go:2029`).
pub fn lit_tenant() -> Tenant {
    Tenant {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        container_quota: -4,
        vcpu_quota: 11,
        ram_quota_mb: 12,
        disk_quota_gb: 13,
        bandwidth_down_mbps: -8,
        bandwidth_up_mbps: 15,
        sub_user_quota: 16,
        public_ipv4_quota: 17,
        ipv6_quota: -12,
        enabled: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ResourcePackage` as `cfg_model.csv`'s `empty` row describes it (`config.go:2053`).
pub fn empty_resource_package() -> ResourcePackage {
    ResourcePackage::default()
}

/// `ResourcePackage` as `cfg_model.csv`'s `full` row describes it (`config.go:2053`).
pub fn full_resource_package() -> ResourcePackage {
    ResourcePackage {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        container_quota: -4,
        vcpu_quota: 11,
        ram_quota_mb: 12,
        disk_quota_gb: 13,
        bandwidth_down_mbps: -8,
        bandwidth_up_mbps: 15,
        sub_user_quota: 16,
        public_ipv4_quota: 17,
        ipv6_quota: -12,
        enabled: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ResourcePackage` as `cfg_model.csv`'s `omit` row describes it (`config.go:2053`).
pub fn omit_resource_package() -> ResourcePackage {
    ResourcePackage {
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ResourcePackage` as `cfg_model.csv`'s `lit` row describes it (`config.go:2053`).
pub fn lit_resource_package() -> ResourcePackage {
    ResourcePackage {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        container_quota: -4,
        vcpu_quota: 11,
        ram_quota_mb: 12,
        disk_quota_gb: 13,
        bandwidth_down_mbps: -8,
        bandwidth_up_mbps: 15,
        sub_user_quota: 16,
        public_ipv4_quota: 17,
        ipv6_quota: -12,
        enabled: true,
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}
