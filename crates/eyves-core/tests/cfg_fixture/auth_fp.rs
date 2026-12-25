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

use super::auth::*;

/// `AdminAccount` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_admin_account(value: &AdminAccount, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Username" => fingerprint(&value.username),
        "PassHash" => fingerprint(&value.pass_hash),
        "Role" => fingerprint(&value.role),
        "TokenVersion" => fingerprint(&value.token_version),
        "Disabled" => fingerprint(&value.disabled),
        "CreatedAt" => fingerprint(&value.created_at),
        "LastLoginAt" => fingerprint(&value.last_login_at),
        "TOTPSecret" => fingerprint(&value.totp_secret),
        "TOTPEnabled" => fingerprint(&value.totp_enabled),
        "BackupCodes" => fingerprint(&value.backup_codes),
        "TOTPLastCounter" => fingerprint(&value.totp_last_counter),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `SubUser` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_sub_user(value: &SubUser, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Username" => fingerprint(&value.username),
        "Email" => fingerprint(&value.email),
        "Password" => fingerprint(&value.password),
        "PassHash" => fingerprint(&value.pass_hash),
        "Role" => fingerprint(&value.role),
        "Tenant" => fingerprint(&value.tenant),
        "ContainerNames" => fingerprint(&value.container_names),
        "ContainerUUIDs" => fingerprint(&value.container_uuids),
        "AllowedImageIDs" => fingerprint(&value.allowed_image_ids),
        "ImageLimitConfigured" => fingerprint(&value.image_limit_configured),
        "Token" => fingerprint(&value.token),
        "AccessCode" => fingerprint(&value.access_code),
        "AccessCodePassword" => fingerprint(&value.access_code_password),
        "CreatedAt" => fingerprint(&value.created_at),
        "TokenVersion" => fingerprint(&value.token_version),
        "TOTPRequired" => fingerprint(&value.totp_required),
        "TOTPSecret" => fingerprint(&value.totp_secret),
        "TOTPEnabled" => fingerprint(&value.totp_enabled),
        "BackupCodes" => fingerprint(&value.backup_codes),
        "TOTPLastCounter" => fingerprint(&value.totp_last_counter),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `ApiKeyConfig` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_api_key_config(value: &ApiKeyConfig, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "KeyHash" => fingerprint(&value.key_hash),
        "KeyFingerprint" => fingerprint(&value.key_fingerprint),
        "Prefix" => fingerprint(&value.prefix),
        "IPWhitelist" => fingerprint(&value.ip_whitelist),
        "CreatedAt" => fingerprint(&value.created_at),
        "LastUsed" => fingerprint(&value.last_used),
        "Scopes" => fingerprint(&value.scopes),
        "ExpiresAt" => fingerprint(&value.expires_at),
        "Disabled" => fingerprint(&value.disabled),
        "ContainerUUIDs" => fingerprint(&value.container_uuids),
        "LastUsedIP" => fingerprint(&value.last_used_ip),
        "RateLimitPerMinute" => fingerprint(&value.rate_limit_per_minute),
        "RevokedAt" => fingerprint(&value.revoked_at),
        "OwnerSubUserID" => fingerprint(&value.owner_sub_user_id),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `SSHKey` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_ssh_key(value: &SSHKey, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "PublicKey" => fingerprint(&value.public_key),
        "Fingerprint" => fingerprint(&value.fingerprint),
        "Type" => fingerprint(&value.type_),
        "OwnerID" => fingerprint(&value.owner_id),
        "CreatedAt" => fingerprint(&value.created_at),
        "LastUsedAt" => fingerprint(&value.last_used_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `PanelAccessPolicy` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_panel_access_policy(value: &PanelAccessPolicy, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "Enabled" => fingerprint(&value.enabled),
        "AllowedSources" => fingerprint(&value.allowed_sources),
        "TrustedProxies" => fingerprint(&value.trusted_proxies),
        "BlockedSources" => fingerprint(&value.blocked_sources),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `Tenant` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_tenant(value: &Tenant, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Description" => fingerprint(&value.description),
        "ContainerQuota" => fingerprint(&value.container_quota),
        "VCPUQuota" => fingerprint(&value.vcpu_quota),
        "RAMQuotaMB" => fingerprint(&value.ram_quota_mb),
        "DiskQuotaGB" => fingerprint(&value.disk_quota_gb),
        "BandwidthDownMbps" => fingerprint(&value.bandwidth_down_mbps),
        "BandwidthUpMbps" => fingerprint(&value.bandwidth_up_mbps),
        "SubUserQuota" => fingerprint(&value.sub_user_quota),
        "PublicIPv4Quota" => fingerprint(&value.public_ipv4_quota),
        "IPv6Quota" => fingerprint(&value.ipv6_quota),
        "Enabled" => fingerprint(&value.enabled),
        "CreatedAt" => fingerprint(&value.created_at),
        // An unknown path is a fixture that outgrew the inventory, not a value to hash.
        _ => return None,
    })
}

/// `ResourcePackage` projected to one `cfg_fingerprint.csv` `path` value.
fn fp_project_resource_package(value: &ResourcePackage, path: &str) -> Option<String> {
    Some(match path {
        "-" => fingerprint(value),
        "ID" => fingerprint(&value.id),
        "Name" => fingerprint(&value.name),
        "Description" => fingerprint(&value.description),
        "ContainerQuota" => fingerprint(&value.container_quota),
        "VCPUQuota" => fingerprint(&value.vcpu_quota),
        "RAMQuotaMB" => fingerprint(&value.ram_quota_mb),
        "DiskQuotaGB" => fingerprint(&value.disk_quota_gb),
        "BandwidthDownMbps" => fingerprint(&value.bandwidth_down_mbps),
        "BandwidthUpMbps" => fingerprint(&value.bandwidth_up_mbps),
        "SubUserQuota" => fingerprint(&value.sub_user_quota),
        "PublicIPv4Quota" => fingerprint(&value.public_ipv4_quota),
        "IPv6Quota" => fingerprint(&value.ipv6_quota),
        "Enabled" => fingerprint(&value.enabled),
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
        "AdminAccount" => match op {
            "zero" => fp_project_admin_account(&AdminAccount::default(), path),
            "empty" => fp_project_admin_account(&empty_admin_account(), path),
            "full" => fp_project_admin_account(&full_admin_account(), path),
            "omit" => fp_project_admin_account(&omit_admin_account(), path),
            "lit" => fp_project_admin_account(&lit_admin_account(), path),
            _ => None,
        },
        "SubUser" => match op {
            "zero" => fp_project_sub_user(&SubUser::default(), path),
            "empty" => fp_project_sub_user(&empty_sub_user(), path),
            "full" => fp_project_sub_user(&full_sub_user(), path),
            "omit" => fp_project_sub_user(&omit_sub_user(), path),
            "lit" => fp_project_sub_user(&lit_sub_user(), path),
            _ => None,
        },
        "ApiKeyConfig" => match op {
            "zero" => fp_project_api_key_config(&ApiKeyConfig::default(), path),
            "empty" => fp_project_api_key_config(&empty_api_key_config(), path),
            "full" => fp_project_api_key_config(&full_api_key_config(), path),
            "omit" => fp_project_api_key_config(&omit_api_key_config(), path),
            "lit" => fp_project_api_key_config(&lit_api_key_config(), path),
            _ => None,
        },
        "SSHKey" => match op {
            "zero" => fp_project_ssh_key(&SSHKey::default(), path),
            "empty" => fp_project_ssh_key(&empty_ssh_key(), path),
            "full" => fp_project_ssh_key(&full_ssh_key(), path),
            "omit" => fp_project_ssh_key(&omit_ssh_key(), path),
            "lit" => fp_project_ssh_key(&lit_ssh_key(), path),
            _ => None,
        },
        "PanelAccessPolicy" => match op {
            "zero" => fp_project_panel_access_policy(&PanelAccessPolicy::default(), path),
            "empty" => fp_project_panel_access_policy(&empty_panel_access_policy(), path),
            "full" => fp_project_panel_access_policy(&full_panel_access_policy(), path),
            "omit" => fp_project_panel_access_policy(&omit_panel_access_policy(), path),
            "lit" => fp_project_panel_access_policy(&lit_panel_access_policy(), path),
            _ => None,
        },
        "Tenant" => match op {
            "zero" => fp_project_tenant(&Tenant::default(), path),
            "empty" => fp_project_tenant(&empty_tenant(), path),
            "full" => fp_project_tenant(&full_tenant(), path),
            "omit" => fp_project_tenant(&omit_tenant(), path),
            "lit" => fp_project_tenant(&lit_tenant(), path),
            _ => None,
        },
        "ResourcePackage" => match op {
            "zero" => fp_project_resource_package(&ResourcePackage::default(), path),
            "empty" => fp_project_resource_package(&empty_resource_package(), path),
            "full" => fp_project_resource_package(&full_resource_package(), path),
            "omit" => fp_project_resource_package(&omit_resource_package(), path),
            "lit" => fp_project_resource_package(&lit_resource_package(), path),
            _ => None,
        },
        _ => None,
    }
}
