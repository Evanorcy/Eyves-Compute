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

//! Who may sign in and what they may do: accounts, keys, tenants, quotas.

use crate::goenc;
use crate::gojson;

/// `AdminAccount` as upstream declares it at `config.go:1418`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AdminAccount {
    /// `ID` — `json:"id"` (`config.go:1419`).
    pub id: String,
    /// `Username` — `json:"username"` (`config.go:1420`).
    pub username: String,
    /// `PassHash` — `json:"pass_hash"` (`config.go:1421`).
    pub pass_hash: String,
    /// `Role` — `json:"role"` (`config.go:1422`).
    pub role: String,
    /// `TokenVersion` — `json:"token_version"` (`config.go:1423`).
    pub token_version: i64,
    /// `Disabled` — `json:"disabled",omitempty` (`config.go:1424`).
    pub disabled: bool,
    /// `CreatedAt` — `json:"created_at"` (`config.go:1425`).
    pub created_at: String,
    /// `LastLoginAt` — `json:"last_login_at",omitempty` (`config.go:1426`).
    pub last_login_at: String,
    /// `TOTPSecret` — `json:"totp_secret",omitempty` (`config.go:1429`).
    pub totp_secret: String,
    /// `TOTPEnabled` — `json:"totp_enabled",omitempty` (`config.go:1430`).
    pub totp_enabled: bool,
    /// `BackupCodes` — `json:"backup_codes",omitempty` (`config.go:1431`).
    pub backup_codes: Option<Vec<String>>,
    /// `TOTPLastCounter` — `json:"totp_last_counter",omitempty` (`config.go:1433`).
    pub totp_last_counter: u64,
}

impl AdminAccount {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "username");
        goenc::string(out, self.username.as_bytes());
        goenc::key(out, &mut first, "pass_hash");
        goenc::string(out, self.pass_hash.as_bytes());
        goenc::key(out, &mut first, "role");
        goenc::string(out, self.role.as_bytes());
        goenc::key(out, &mut first, "token_version");
        goenc::int(out, self.token_version);
        if self.disabled {
            goenc::key(out, &mut first, "disabled");
            goenc::bool_(out, self.disabled);
        }
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        if !self.last_login_at.is_empty() {
            goenc::key(out, &mut first, "last_login_at");
            goenc::string(out, self.last_login_at.as_bytes());
        }
        if !self.totp_secret.is_empty() {
            goenc::key(out, &mut first, "totp_secret");
            goenc::string(out, self.totp_secret.as_bytes());
        }
        if self.totp_enabled {
            goenc::key(out, &mut first, "totp_enabled");
            goenc::bool_(out, self.totp_enabled);
        }
        if let Some(v) = self.backup_codes.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "backup_codes");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if self.totp_last_counter != 0 {
            goenc::key(out, &mut first, "totp_last_counter");
            goenc::uint(out, self.totp_last_counter);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `SubUser` as upstream declares it at `config.go:1510`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubUser {
    /// `ID` — `json:"id"` (`config.go:1511`).
    pub id: String,
    /// `Username` — `json:"username"` (`config.go:1512`).
    pub username: String,
    /// `Email` — `json:"email",omitempty` (`config.go:1513`).
    pub email: String,
    /// `Password` — `json:"password",omitempty` (`config.go:1514`).
    pub password: String,
    /// `PassHash` — `json:"pass_hash"` (`config.go:1515`).
    pub pass_hash: String,
    /// `Role` — `json:"role"` (`config.go:1516`).
    pub role: String,
    /// `Tenant` — `json:"tenant",omitempty` (`config.go:1517`).
    pub tenant: String,
    /// `ContainerNames` — `json:"container_names"` (`config.go:1518`).
    pub container_names: Option<Vec<String>>,
    /// `ContainerUUIDs` — `json:"container_uuids",omitempty` (`config.go:1519`).
    pub container_uuids: Option<Vec<String>>,
    /// `AllowedImageIDs` — `json:"allowed_image_ids",omitempty` (`config.go:1520`).
    pub allowed_image_ids: Option<Vec<String>>,
    /// `ImageLimitConfigured` — `json:"image_limit_configured",omitempty` (`config.go:1521`).
    pub image_limit_configured: bool,
    /// `Token` — `json:"-"` (`config.go:1522`).
    pub token: String,
    /// `AccessCode` — `json:"access_code"` (`config.go:1523`).
    pub access_code: String,
    /// `AccessCodePassword` — `json:"access_code_password",omitempty` (`config.go:1529`).
    pub access_code_password: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:1530`).
    pub created_at: String,
    /// `TokenVersion` — `json:"token_version"` (`config.go:1531`).
    pub token_version: i64,
    /// `TOTPRequired` — `json:"totp_required",omitempty` (`config.go:1535`).
    pub totp_required: bool,
    /// `TOTPSecret` — `json:"totp_secret",omitempty` (`config.go:1536`).
    pub totp_secret: String,
    /// `TOTPEnabled` — `json:"totp_enabled",omitempty` (`config.go:1537`).
    pub totp_enabled: bool,
    /// `BackupCodes` — `json:"backup_codes",omitempty` (`config.go:1538`).
    pub backup_codes: Option<Vec<String>>,
    /// `TOTPLastCounter` — `json:"totp_last_counter",omitempty` (`config.go:1539`).
    pub totp_last_counter: u64,
}

impl SubUser {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "id");
        goenc::string(out, self.id.as_bytes());
        goenc::key(out, &mut first, "username");
        goenc::string(out, self.username.as_bytes());
        if !self.email.is_empty() {
            goenc::key(out, &mut first, "email");
            goenc::string(out, self.email.as_bytes());
        }
        if !self.password.is_empty() {
            goenc::key(out, &mut first, "password");
            goenc::string(out, self.password.as_bytes());
        }
        goenc::key(out, &mut first, "pass_hash");
        goenc::string(out, self.pass_hash.as_bytes());
        goenc::key(out, &mut first, "role");
        goenc::string(out, self.role.as_bytes());
        if !self.tenant.is_empty() {
            goenc::key(out, &mut first, "tenant");
            goenc::string(out, self.tenant.as_bytes());
        }
        goenc::key(out, &mut first, "container_names");
        match &self.container_names {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), goenc::item_string)?,
        }
        if let Some(v) = self.container_uuids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "container_uuids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if let Some(v) = self.allowed_image_ids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "allowed_image_ids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if self.image_limit_configured {
            goenc::key(out, &mut first, "image_limit_configured");
            goenc::bool_(out, self.image_limit_configured);
        }
        // `Token` carries `json:"-"`: upstream keeps it out of every document, and so does this writer.
        goenc::key(out, &mut first, "access_code");
        goenc::string(out, self.access_code.as_bytes());
        if !self.access_code_password.is_empty() {
            goenc::key(out, &mut first, "access_code_password");
            goenc::string(out, self.access_code_password.as_bytes());
        }
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        goenc::key(out, &mut first, "token_version");
        goenc::int(out, self.token_version);
        if self.totp_required {
            goenc::key(out, &mut first, "totp_required");
            goenc::bool_(out, self.totp_required);
        }
        if !self.totp_secret.is_empty() {
            goenc::key(out, &mut first, "totp_secret");
            goenc::string(out, self.totp_secret.as_bytes());
        }
        if self.totp_enabled {
            goenc::key(out, &mut first, "totp_enabled");
            goenc::bool_(out, self.totp_enabled);
        }
        if let Some(v) = self.backup_codes.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "backup_codes");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if self.totp_last_counter != 0 {
            goenc::key(out, &mut first, "totp_last_counter");
            goenc::uint(out, self.totp_last_counter);
        }
        out.push(b'}');
        Ok(())
    }
}

/// `ApiKeyConfig` as upstream declares it at `config.go:1243`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ApiKeyConfig {
    /// `ID` — `json:"id"` (`config.go:1244`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:1245`).
    pub name: String,
    /// `KeyHash` — `json:"key_hash"` (`config.go:1246`).
    pub key_hash: String,
    /// `KeyFingerprint` — `json:"key_fingerprint",omitempty` (`config.go:1247`).
    pub key_fingerprint: String,
    /// `Prefix` — `json:"prefix"` (`config.go:1248`).
    pub prefix: String,
    /// `IPWhitelist` — `json:"ip_whitelist"` (`config.go:1249`).
    pub ip_whitelist: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:1250`).
    pub created_at: String,
    /// `LastUsed` — `json:"last_used"` (`config.go:1251`).
    pub last_used: String,
    /// `Scopes` — `json:"scopes",omitempty` (`config.go:1252`).
    pub scopes: Option<Vec<String>>,
    /// `ExpiresAt` — `json:"expires_at",omitempty` (`config.go:1253`).
    pub expires_at: String,
    /// `Disabled` — `json:"disabled",omitempty` (`config.go:1254`).
    pub disabled: bool,
    /// `ContainerUUIDs` — `json:"container_uuids",omitempty` (`config.go:1255`).
    pub container_uuids: Option<Vec<String>>,
    /// `LastUsedIP` — `json:"last_used_ip",omitempty` (`config.go:1256`).
    pub last_used_ip: String,
    /// `RateLimitPerMinute` — `json:"rate_limit_per_minute",omitempty` (`config.go:1258`).
    pub rate_limit_per_minute: i64,
    /// `RevokedAt` — `json:"revoked_at",omitempty` (`config.go:1260`).
    pub revoked_at: String,
    /// `OwnerSubUserID` — `json:"owner_sub_user_id",omitempty` (`config.go:1264`).
    pub owner_sub_user_id: String,
}

impl ApiKeyConfig {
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
        goenc::key(out, &mut first, "key_hash");
        goenc::string(out, self.key_hash.as_bytes());
        if !self.key_fingerprint.is_empty() {
            goenc::key(out, &mut first, "key_fingerprint");
            goenc::string(out, self.key_fingerprint.as_bytes());
        }
        goenc::key(out, &mut first, "prefix");
        goenc::string(out, self.prefix.as_bytes());
        goenc::key(out, &mut first, "ip_whitelist");
        goenc::string(out, self.ip_whitelist.as_bytes());
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        goenc::key(out, &mut first, "last_used");
        goenc::string(out, self.last_used.as_bytes());
        if let Some(v) = self.scopes.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "scopes");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if !self.expires_at.is_empty() {
            goenc::key(out, &mut first, "expires_at");
            goenc::string(out, self.expires_at.as_bytes());
        }
        if self.disabled {
            goenc::key(out, &mut first, "disabled");
            goenc::bool_(out, self.disabled);
        }
        if let Some(v) = self.container_uuids.as_ref().filter(|v| !v.is_empty()) {
            goenc::key(out, &mut first, "container_uuids");
            goenc::array(out, v.as_slice(), goenc::item_string)?;
        }
        if !self.last_used_ip.is_empty() {
            goenc::key(out, &mut first, "last_used_ip");
            goenc::string(out, self.last_used_ip.as_bytes());
        }
        if self.rate_limit_per_minute != 0 {
            goenc::key(out, &mut first, "rate_limit_per_minute");
            goenc::int(out, self.rate_limit_per_minute);
        }
        if !self.revoked_at.is_empty() {
            goenc::key(out, &mut first, "revoked_at");
            goenc::string(out, self.revoked_at.as_bytes());
        }
        if !self.owner_sub_user_id.is_empty() {
            goenc::key(out, &mut first, "owner_sub_user_id");
            goenc::string(out, self.owner_sub_user_id.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `SSHKey` as upstream declares it at `config.go:330`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SSHKey {
    /// `ID` — `json:"id"` (`config.go:331`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:332`).
    pub name: String,
    /// `PublicKey` — `json:"public_key"` (`config.go:333`).
    pub public_key: String,
    /// `Fingerprint` — `json:"fingerprint"` (`config.go:334`).
    pub fingerprint: String,
    /// `Type` — `json:"type"` (`config.go:335`).
    pub type_: String,
    /// `OwnerID` — `json:"owner_id"` (`config.go:336`).
    pub owner_id: String,
    /// `CreatedAt` — `json:"created_at"` (`config.go:337`).
    pub created_at: String,
    /// `LastUsedAt` — `json:"last_used_at",omitempty` (`config.go:338`).
    pub last_used_at: String,
}

impl SSHKey {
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
        goenc::key(out, &mut first, "public_key");
        goenc::string(out, self.public_key.as_bytes());
        goenc::key(out, &mut first, "fingerprint");
        goenc::string(out, self.fingerprint.as_bytes());
        goenc::key(out, &mut first, "type");
        goenc::string(out, self.type_.as_bytes());
        goenc::key(out, &mut first, "owner_id");
        goenc::string(out, self.owner_id.as_bytes());
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        if !self.last_used_at.is_empty() {
            goenc::key(out, &mut first, "last_used_at");
            goenc::string(out, self.last_used_at.as_bytes());
        }
        out.push(b'}');
        Ok(())
    }
}

/// `PanelAccessPolicy` as upstream declares it at `panel_access.go:12`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PanelAccessPolicy {
    /// `Enabled` — `json:"enabled"` (`panel_access.go:13`).
    pub enabled: bool,
    /// `AllowedSources` — `json:"allowed_sources"` (`panel_access.go:14`).
    pub allowed_sources: Option<Vec<String>>,
    /// `TrustedProxies` — `json:"trusted_proxies"` (`panel_access.go:18`).
    pub trusted_proxies: Option<Vec<String>>,
    /// `BlockedSources` — `json:"blocked_sources"` (`panel_access.go:22`).
    pub blocked_sources: Option<Vec<String>>,
}

impl PanelAccessPolicy {
    /// `json.Marshal` for this value. Errors only the way `encoding/json` does: a non-finite
    /// `float64` anywhere in the tree. The fixtures in `tests/cfg_fixture` hold none, but a
    /// decoded document can, and `f64` is what upstream's `float64` fields are.
    pub fn write_json(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        let mut first = true;
        out.push(b'{');
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "allowed_sources");
        match &self.allowed_sources {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), goenc::item_string)?,
        }
        goenc::key(out, &mut first, "trusted_proxies");
        match &self.trusted_proxies {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), goenc::item_string)?,
        }
        goenc::key(out, &mut first, "blocked_sources");
        match &self.blocked_sources {
            None => goenc::null(out),
            Some(v) => goenc::array(out, v.as_slice(), goenc::item_string)?,
        }
        out.push(b'}');
        Ok(())
    }
}

/// `Tenant` as upstream declares it at `config.go:2029`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tenant {
    /// `ID` — `json:"id"` (`config.go:2030`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2031`).
    pub name: String,
    /// `Description` — `json:"description",omitempty` (`config.go:2032`).
    pub description: String,
    /// `ContainerQuota` — `json:"container_quota"` (`config.go:2033`).
    pub container_quota: i64,
    /// `VCPUQuota` — `json:"vcpu_quota"` (`config.go:2034`).
    pub vcpu_quota: i64,
    /// `RAMQuotaMB` — `json:"ram_quota_mb"` (`config.go:2035`).
    pub ram_quota_mb: i64,
    /// `DiskQuotaGB` — `json:"disk_quota_gb"` (`config.go:2036`).
    pub disk_quota_gb: i64,
    /// `BandwidthDownMbps` — `json:"bandwidth_down_mbps"` (`config.go:2038`).
    pub bandwidth_down_mbps: i64,
    /// `BandwidthUpMbps` — `json:"bandwidth_up_mbps"` (`config.go:2039`).
    pub bandwidth_up_mbps: i64,
    /// `SubUserQuota` — `json:"sub_user_quota"` (`config.go:2041`).
    pub sub_user_quota: i64,
    /// `PublicIPv4Quota` — `json:"public_ipv4_quota"` (`config.go:2044`).
    pub public_ipv4_quota: i64,
    /// `IPv6Quota` — `json:"ipv6_quota"` (`config.go:2045`).
    pub ipv6_quota: i64,
    /// `Enabled` — `json:"enabled"` (`config.go:2046`).
    pub enabled: bool,
    /// `CreatedAt` — `json:"created_at"` (`config.go:2047`).
    pub created_at: String,
}

impl Tenant {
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
        goenc::key(out, &mut first, "container_quota");
        goenc::int(out, self.container_quota);
        goenc::key(out, &mut first, "vcpu_quota");
        goenc::int(out, self.vcpu_quota);
        goenc::key(out, &mut first, "ram_quota_mb");
        goenc::int(out, self.ram_quota_mb);
        goenc::key(out, &mut first, "disk_quota_gb");
        goenc::int(out, self.disk_quota_gb);
        goenc::key(out, &mut first, "bandwidth_down_mbps");
        goenc::int(out, self.bandwidth_down_mbps);
        goenc::key(out, &mut first, "bandwidth_up_mbps");
        goenc::int(out, self.bandwidth_up_mbps);
        goenc::key(out, &mut first, "sub_user_quota");
        goenc::int(out, self.sub_user_quota);
        goenc::key(out, &mut first, "public_ipv4_quota");
        goenc::int(out, self.public_ipv4_quota);
        goenc::key(out, &mut first, "ipv6_quota");
        goenc::int(out, self.ipv6_quota);
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        out.push(b'}');
        Ok(())
    }
}

/// `ResourcePackage` as upstream declares it at `config.go:2053`.
///
/// The JSON shape is `encoding/json`'s *struct* encoder: keys in field declaration order,
/// `omitempty` per `isEmptyValue`, integers written exactly. That is not what
/// [`crate::gojson::marshal`] does, which is why this is not a `Value` under another name
/// (RD-30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackage {
    /// `ID` — `json:"id"` (`config.go:2054`).
    pub id: String,
    /// `Name` — `json:"name"` (`config.go:2055`).
    pub name: String,
    /// `Description` — `json:"description",omitempty` (`config.go:2056`).
    pub description: String,
    /// `ContainerQuota` — `json:"container_quota"` (`config.go:2057`).
    pub container_quota: i64,
    /// `VCPUQuota` — `json:"vcpu_quota"` (`config.go:2058`).
    pub vcpu_quota: i64,
    /// `RAMQuotaMB` — `json:"ram_quota_mb"` (`config.go:2059`).
    pub ram_quota_mb: i64,
    /// `DiskQuotaGB` — `json:"disk_quota_gb"` (`config.go:2060`).
    pub disk_quota_gb: i64,
    /// `BandwidthDownMbps` — `json:"bandwidth_down_mbps"` (`config.go:2061`).
    pub bandwidth_down_mbps: i64,
    /// `BandwidthUpMbps` — `json:"bandwidth_up_mbps"` (`config.go:2062`).
    pub bandwidth_up_mbps: i64,
    /// `SubUserQuota` — `json:"sub_user_quota"` (`config.go:2063`).
    pub sub_user_quota: i64,
    /// `PublicIPv4Quota` — `json:"public_ipv4_quota"` (`config.go:2064`).
    pub public_ipv4_quota: i64,
    /// `IPv6Quota` — `json:"ipv6_quota"` (`config.go:2065`).
    pub ipv6_quota: i64,
    /// `Enabled` — `json:"enabled"` (`config.go:2066`).
    pub enabled: bool,
    /// `CreatedAt` — `json:"created_at"` (`config.go:2067`).
    pub created_at: String,
}

impl ResourcePackage {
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
        goenc::key(out, &mut first, "container_quota");
        goenc::int(out, self.container_quota);
        goenc::key(out, &mut first, "vcpu_quota");
        goenc::int(out, self.vcpu_quota);
        goenc::key(out, &mut first, "ram_quota_mb");
        goenc::int(out, self.ram_quota_mb);
        goenc::key(out, &mut first, "disk_quota_gb");
        goenc::int(out, self.disk_quota_gb);
        goenc::key(out, &mut first, "bandwidth_down_mbps");
        goenc::int(out, self.bandwidth_down_mbps);
        goenc::key(out, &mut first, "bandwidth_up_mbps");
        goenc::int(out, self.bandwidth_up_mbps);
        goenc::key(out, &mut first, "sub_user_quota");
        goenc::int(out, self.sub_user_quota);
        goenc::key(out, &mut first, "public_ipv4_quota");
        goenc::int(out, self.public_ipv4_quota);
        goenc::key(out, &mut first, "ipv6_quota");
        goenc::int(out, self.ipv6_quota);
        goenc::key(out, &mut first, "enabled");
        goenc::bool_(out, self.enabled);
        goenc::key(out, &mut first, "created_at");
        goenc::string(out, self.created_at.as_bytes());
        out.push(b'}');
        Ok(())
    }
}
