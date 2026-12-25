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

//! `auth.rs`'s structs on the read side. Split off because `container.rs` is already
//! 1,137 lines and nine more arms per field would put it past the review limit (RD-6).

use crate::cfg_model::{AdminAccount, ApiKeyConfig, PanelAccessPolicy, ResourcePackage, SSHKey, SubUser, Tenant};
use crate::godecode::{Decode, Read};

/// `AdminAccount` as `encoding/json` *decodes* it (`config.go:1418`).
///
/// `KEYS` is 12 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for AdminAccount {
    const NAME: &'static str = "AdminAccount";
    const TYPE: &'static str = "config.AdminAccount";
    const KEYS: &'static [&'static str] = &[
        "id",
        "username",
        "pass_hash",
        "role",
        "token_version",
        "disabled",
        "created_at",
        "last_login_at",
        "totp_secret",
        "totp_enabled",
        "backup_codes",
        "totp_last_counter",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:1419`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Username` — `json:"username"` (`config.go:1420`): `string`
            1 => d.string(&mut self.username, "string"),
            // `PassHash` — `json:"pass_hash"` (`config.go:1421`): `string`
            2 => d.string(&mut self.pass_hash, "string"),
            // `Role` — `json:"role"` (`config.go:1422`): `string`
            3 => d.string(&mut self.role, "string"),
            // `TokenVersion` — `json:"token_version"` (`config.go:1423`): `int`
            4 => d.int(&mut self.token_version, "int"),
            // `Disabled` — `json:"disabled"` (`config.go:1424`): `bool`
            5 => d.bool_(&mut self.disabled, "bool"),
            // `CreatedAt` — `json:"created_at"` (`config.go:1425`): `string`
            6 => d.string(&mut self.created_at, "string"),
            // `LastLoginAt` — `json:"last_login_at"` (`config.go:1426`): `string`
            7 => d.string(&mut self.last_login_at, "string"),
            // `TOTPSecret` — `json:"totp_secret"` (`config.go:1429`): `string`
            8 => d.string(&mut self.totp_secret, "string"),
            // `TOTPEnabled` — `json:"totp_enabled"` (`config.go:1430`): `bool`
            9 => d.bool_(&mut self.totp_enabled, "bool"),
            // `BackupCodes` — `json:"backup_codes"` (`config.go:1431`): `[]string`
            10 => d.strings(&mut self.backup_codes, "[]string"),
            // `TOTPLastCounter` — `json:"totp_last_counter"` (`config.go:1433`): `uint64`
            11 => d.uint(&mut self.totp_last_counter, "uint64"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `SubUser` as `encoding/json` *decodes* it (`config.go:1510`).
///
/// `KEYS` is 20 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for SubUser {
    const NAME: &'static str = "SubUser";
    const TYPE: &'static str = "config.SubUser";
    const KEYS: &'static [&'static str] = &[
        "id",
        "username",
        "email",
        "password",
        "pass_hash",
        "role",
        "tenant",
        "container_names",
        "container_uuids",
        "allowed_image_ids",
        "image_limit_configured",
        "access_code",
        "access_code_password",
        "created_at",
        "token_version",
        "totp_required",
        "totp_secret",
        "totp_enabled",
        "backup_codes",
        "totp_last_counter",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:1511`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Username` — `json:"username"` (`config.go:1512`): `string`
            1 => d.string(&mut self.username, "string"),
            // `Email` — `json:"email"` (`config.go:1513`): `string`
            2 => d.string(&mut self.email, "string"),
            // `Password` — `json:"password"` (`config.go:1514`): `string`
            3 => d.string(&mut self.password, "string"),
            // `PassHash` — `json:"pass_hash"` (`config.go:1515`): `string`
            4 => d.string(&mut self.pass_hash, "string"),
            // `Role` — `json:"role"` (`config.go:1516`): `string`
            5 => d.string(&mut self.role, "string"),
            // `Tenant` — `json:"tenant"` (`config.go:1517`): `string`
            6 => d.string(&mut self.tenant, "string"),
            // `ContainerNames` — `json:"container_names"` (`config.go:1518`): `[]string`
            7 => d.strings(&mut self.container_names, "[]string"),
            // `ContainerUUIDs` — `json:"container_uuids"` (`config.go:1519`): `[]string`
            8 => d.strings(&mut self.container_uuids, "[]string"),
            // `AllowedImageIDs` — `json:"allowed_image_ids"` (`config.go:1520`): `[]string`
            9 => d.strings(&mut self.allowed_image_ids, "[]string"),
            // `ImageLimitConfigured` — `json:"image_limit_configured"` (`config.go:1521`): `bool`
            10 => d.bool_(&mut self.image_limit_configured, "bool"),
            // `AccessCode` — `json:"access_code"` (`config.go:1523`): `string`
            11 => d.string(&mut self.access_code, "string"),
            // `AccessCodePassword` — `json:"access_code_password"` (`config.go:1529`): `string`
            12 => d.string(&mut self.access_code_password, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:1530`): `string`
            13 => d.string(&mut self.created_at, "string"),
            // `TokenVersion` — `json:"token_version"` (`config.go:1531`): `int`
            14 => d.int(&mut self.token_version, "int"),
            // `TOTPRequired` — `json:"totp_required"` (`config.go:1535`): `bool`
            15 => d.bool_(&mut self.totp_required, "bool"),
            // `TOTPSecret` — `json:"totp_secret"` (`config.go:1536`): `string`
            16 => d.string(&mut self.totp_secret, "string"),
            // `TOTPEnabled` — `json:"totp_enabled"` (`config.go:1537`): `bool`
            17 => d.bool_(&mut self.totp_enabled, "bool"),
            // `BackupCodes` — `json:"backup_codes"` (`config.go:1538`): `[]string`
            18 => d.strings(&mut self.backup_codes, "[]string"),
            // `TOTPLastCounter` — `json:"totp_last_counter"` (`config.go:1539`): `uint64`
            19 => d.uint(&mut self.totp_last_counter, "uint64"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `ApiKeyConfig` as `encoding/json` *decodes* it (`config.go:1243`).
///
/// `KEYS` is 16 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for ApiKeyConfig {
    const NAME: &'static str = "ApiKeyConfig";
    const TYPE: &'static str = "config.ApiKeyConfig";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "key_hash",
        "key_fingerprint",
        "prefix",
        "ip_whitelist",
        "created_at",
        "last_used",
        "scopes",
        "expires_at",
        "disabled",
        "container_uuids",
        "last_used_ip",
        "rate_limit_per_minute",
        "revoked_at",
        "owner_sub_user_id",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:1244`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:1245`): `string`
            1 => d.string(&mut self.name, "string"),
            // `KeyHash` — `json:"key_hash"` (`config.go:1246`): `string`
            2 => d.string(&mut self.key_hash, "string"),
            // `KeyFingerprint` — `json:"key_fingerprint"` (`config.go:1247`): `string`
            3 => d.string(&mut self.key_fingerprint, "string"),
            // `Prefix` — `json:"prefix"` (`config.go:1248`): `string`
            4 => d.string(&mut self.prefix, "string"),
            // `IPWhitelist` — `json:"ip_whitelist"` (`config.go:1249`): `string`
            5 => d.string(&mut self.ip_whitelist, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:1250`): `string`
            6 => d.string(&mut self.created_at, "string"),
            // `LastUsed` — `json:"last_used"` (`config.go:1251`): `string`
            7 => d.string(&mut self.last_used, "string"),
            // `Scopes` — `json:"scopes"` (`config.go:1252`): `[]string`
            8 => d.strings(&mut self.scopes, "[]string"),
            // `ExpiresAt` — `json:"expires_at"` (`config.go:1253`): `string`
            9 => d.string(&mut self.expires_at, "string"),
            // `Disabled` — `json:"disabled"` (`config.go:1254`): `bool`
            10 => d.bool_(&mut self.disabled, "bool"),
            // `ContainerUUIDs` — `json:"container_uuids"` (`config.go:1255`): `[]string`
            11 => d.strings(&mut self.container_uuids, "[]string"),
            // `LastUsedIP` — `json:"last_used_ip"` (`config.go:1256`): `string`
            12 => d.string(&mut self.last_used_ip, "string"),
            // `RateLimitPerMinute` — `json:"rate_limit_per_minute"` (`config.go:1258`): `int`
            13 => d.int(&mut self.rate_limit_per_minute, "int"),
            // `RevokedAt` — `json:"revoked_at"` (`config.go:1260`): `string`
            14 => d.string(&mut self.revoked_at, "string"),
            // `OwnerSubUserID` — `json:"owner_sub_user_id"` (`config.go:1264`): `string`
            15 => d.string(&mut self.owner_sub_user_id, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `SSHKey` as `encoding/json` *decodes* it (`config.go:330`).
///
/// `KEYS` is 8 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for SSHKey {
    const NAME: &'static str = "SSHKey";
    const TYPE: &'static str = "config.SSHKey";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "public_key",
        "fingerprint",
        "type",
        "owner_id",
        "created_at",
        "last_used_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:331`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:332`): `string`
            1 => d.string(&mut self.name, "string"),
            // `PublicKey` — `json:"public_key"` (`config.go:333`): `string`
            2 => d.string(&mut self.public_key, "string"),
            // `Fingerprint` — `json:"fingerprint"` (`config.go:334`): `string`
            3 => d.string(&mut self.fingerprint, "string"),
            // `Type` — `json:"type"` (`config.go:335`): `string`
            4 => d.string(&mut self.type_, "string"),
            // `OwnerID` — `json:"owner_id"` (`config.go:336`): `string`
            5 => d.string(&mut self.owner_id, "string"),
            // `CreatedAt` — `json:"created_at"` (`config.go:337`): `string`
            6 => d.string(&mut self.created_at, "string"),
            // `LastUsedAt` — `json:"last_used_at"` (`config.go:338`): `string`
            7 => d.string(&mut self.last_used_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `PanelAccessPolicy` as `encoding/json` *decodes* it (`panel_access.go:12`).
///
/// `KEYS` is 4 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for PanelAccessPolicy {
    const NAME: &'static str = "PanelAccessPolicy";
    const TYPE: &'static str = "config.PanelAccessPolicy";
    const KEYS: &'static [&'static str] = &[
        "enabled",
        "allowed_sources",
        "trusted_proxies",
        "blocked_sources",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `Enabled` — `json:"enabled"` (`panel_access.go:13`): `bool`
            0 => d.bool_(&mut self.enabled, "bool"),
            // `AllowedSources` — `json:"allowed_sources"` (`panel_access.go:14`): `[]string`
            1 => d.strings(&mut self.allowed_sources, "[]string"),
            // `TrustedProxies` — `json:"trusted_proxies"` (`panel_access.go:18`): `[]string`
            2 => d.strings(&mut self.trusted_proxies, "[]string"),
            // `BlockedSources` — `json:"blocked_sources"` (`panel_access.go:22`): `[]string`
            3 => d.strings(&mut self.blocked_sources, "[]string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `Tenant` as `encoding/json` *decodes* it (`config.go:2029`).
///
/// `KEYS` is 14 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for Tenant {
    const NAME: &'static str = "Tenant";
    const TYPE: &'static str = "config.Tenant";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "description",
        "container_quota",
        "vcpu_quota",
        "ram_quota_mb",
        "disk_quota_gb",
        "bandwidth_down_mbps",
        "bandwidth_up_mbps",
        "sub_user_quota",
        "public_ipv4_quota",
        "ipv6_quota",
        "enabled",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2030`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2031`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Description` — `json:"description"` (`config.go:2032`): `string`
            2 => d.string(&mut self.description, "string"),
            // `ContainerQuota` — `json:"container_quota"` (`config.go:2033`): `int`
            3 => d.int(&mut self.container_quota, "int"),
            // `VCPUQuota` — `json:"vcpu_quota"` (`config.go:2034`): `int`
            4 => d.int(&mut self.vcpu_quota, "int"),
            // `RAMQuotaMB` — `json:"ram_quota_mb"` (`config.go:2035`): `int64`
            5 => d.int(&mut self.ram_quota_mb, "int64"),
            // `DiskQuotaGB` — `json:"disk_quota_gb"` (`config.go:2036`): `int64`
            6 => d.int(&mut self.disk_quota_gb, "int64"),
            // `BandwidthDownMbps` — `json:"bandwidth_down_mbps"` (`config.go:2038`): `int`
            7 => d.int(&mut self.bandwidth_down_mbps, "int"),
            // `BandwidthUpMbps` — `json:"bandwidth_up_mbps"` (`config.go:2039`): `int`
            8 => d.int(&mut self.bandwidth_up_mbps, "int"),
            // `SubUserQuota` — `json:"sub_user_quota"` (`config.go:2041`): `int`
            9 => d.int(&mut self.sub_user_quota, "int"),
            // `PublicIPv4Quota` — `json:"public_ipv4_quota"` (`config.go:2044`): `int`
            10 => d.int(&mut self.public_ipv4_quota, "int"),
            // `IPv6Quota` — `json:"ipv6_quota"` (`config.go:2045`): `int`
            11 => d.int(&mut self.ipv6_quota, "int"),
            // `Enabled` — `json:"enabled"` (`config.go:2046`): `bool`
            12 => d.bool_(&mut self.enabled, "bool"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2047`): `string`
            13 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}


/// `ResourcePackage` as `encoding/json` *decodes* it (`config.go:2053`).
///
/// `KEYS` is 14 names in field declaration order — `structFields.byExactName`'s key
/// set — and arm `i` of `read_field` stores into the field `KEYS[i]` names.
impl Read for ResourcePackage {
    const NAME: &'static str = "ResourcePackage";
    const TYPE: &'static str = "config.ResourcePackage";
    const KEYS: &'static [&'static str] = &[
        "id",
        "name",
        "description",
        "container_quota",
        "vcpu_quota",
        "ram_quota_mb",
        "disk_quota_gb",
        "bandwidth_down_mbps",
        "bandwidth_up_mbps",
        "sub_user_quota",
        "public_ipv4_quota",
        "ipv6_quota",
        "enabled",
        "created_at",
    ];

    fn read_field(&mut self, d: &mut Decode<'_>, i: usize) {
        match i {
            // `ID` — `json:"id"` (`config.go:2054`): `string`
            0 => d.string(&mut self.id, "string"),
            // `Name` — `json:"name"` (`config.go:2055`): `string`
            1 => d.string(&mut self.name, "string"),
            // `Description` — `json:"description"` (`config.go:2056`): `string`
            2 => d.string(&mut self.description, "string"),
            // `ContainerQuota` — `json:"container_quota"` (`config.go:2057`): `int`
            3 => d.int(&mut self.container_quota, "int"),
            // `VCPUQuota` — `json:"vcpu_quota"` (`config.go:2058`): `int`
            4 => d.int(&mut self.vcpu_quota, "int"),
            // `RAMQuotaMB` — `json:"ram_quota_mb"` (`config.go:2059`): `int64`
            5 => d.int(&mut self.ram_quota_mb, "int64"),
            // `DiskQuotaGB` — `json:"disk_quota_gb"` (`config.go:2060`): `int64`
            6 => d.int(&mut self.disk_quota_gb, "int64"),
            // `BandwidthDownMbps` — `json:"bandwidth_down_mbps"` (`config.go:2061`): `int`
            7 => d.int(&mut self.bandwidth_down_mbps, "int"),
            // `BandwidthUpMbps` — `json:"bandwidth_up_mbps"` (`config.go:2062`): `int`
            8 => d.int(&mut self.bandwidth_up_mbps, "int"),
            // `SubUserQuota` — `json:"sub_user_quota"` (`config.go:2063`): `int`
            9 => d.int(&mut self.sub_user_quota, "int"),
            // `PublicIPv4Quota` — `json:"public_ipv4_quota"` (`config.go:2064`): `int`
            10 => d.int(&mut self.public_ipv4_quota, "int"),
            // `IPv6Quota` — `json:"ipv6_quota"` (`config.go:2065`): `int`
            11 => d.int(&mut self.ipv6_quota, "int"),
            // `Enabled` — `json:"enabled"` (`config.go:2066`): `bool`
            12 => d.bool_(&mut self.enabled, "bool"),
            // `CreatedAt` — `json:"created_at"` (`config.go:2067`): `string`
            13 => d.string(&mut self.created_at, "string"),
            // `object` only ever passes an index it found in `KEYS`, so this arm cannot be
            // reached. Skipping is what it would have to do anyway: the value belongs to no
            // field, and a decoder that panicked here would turn one bad stored row into a
            // panel that cannot start.
            _ => d.skip_value(),
        }
    }
}
