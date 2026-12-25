// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/config/store_meta.go:150-332` (`metaEntries`).
//
// Differential fixture: crates/eyves-configstore/tests/meta_entries.csv (631 rows), recorded and replayed by
// refbackend/internal/config/rustoracle_meta_entries_test.go against the real unexported function and the
// real `full_EyvescloudConfig()`. See NOTICE.

//! The one list of which `app_meta` keys exist — 124 of them, in the order upstream writes them.
//!
//! Upstream's comment on `metaEntries` (store_meta.go:148) is a load-bearing sentence for the whole panel:
//! **这是 app_meta 的唯一产出清单** — anything this function does not return is *deleted* by the next save,
//! and anything it returns under a new name orphaning an old one leaves a row in the database nobody reads.
//! The two failure modes are silent in opposite directions: a dropped key makes the panel forget something on
//! restart (the file's own comments count seven such bugs — the security groups, `vpcs`, `load_balancers`,
//! `flavors`, `migration_*`, `cells`, and the seven enterprise collections added at the end), and a renamed
//! key keeps the old value while reading nothing.
//!
//! ```text
//! meta_entries(cfg, now, keys)   the whole table, as MetaEntry values
//! ```
//!
//! **Why this file is a transcription and why that needed a corpus.** Every row is a name plus a config
//! field, so the code reads as trivia — and trivia is what a port is tempted to type from memory. The fixture
//! runs Go's real `metaEntries` on a real populated config and records, per key, `src()|%T`, `fingerprint`,
//! the four `storedSane` verdicts, the guard asked about its own plaintext document, and the built text. A
//! getter pointing at the neighbouring field is invisible in the source and obvious in the `fp` column,
//! because the two fields hash differently; a `textKey` written where Go used a `jsonKey` is invisible in the
//! built text for today's value and obvious in `src`, which prints `[]string` and not `string`.
//!
//! **`fp` alone is not enough, and the fixture proves it on this very table.** `tenants` and
//! `resource_packages` have the *same* fingerprint (`db42e31091f51fc5`) for the fixture's config, because the
//! two structs carry the same values in the same field order and a nil-versus-empty slice hashes alike. Only
//! the `src` column — Go's `%T` — tells those keys apart, which is why [`crate::store_meta::MetaSource::Typed`] records a type
//! word instead of letting the port hash a `Value` and lose it.
//!
//! **Three divergences from Go, each forced by the port having no process state:**
//!
//!   - `now` is a parameter. Go formats `time.Now()` inside the function (`store_meta.go:154`), so the
//!     `updated_at` entry is the one row whose source this fixture cannot reproduce byte for byte; the
//!     `tsfmt` rows pin the layout (`2006-01-02 15:04:05`) against fixed instants instead, and the `fp` row
//!     for that key records `ts`. Same shape as `normalize::VERSION_REPO` and `ssl_paths::SslPathEnv`.
//!   - `keys` is the node-token key provider, threaded into the 13 keys that seal something. Upstream reads
//!     its process-wide KMS/node-token state from inside `EncryptNodeToken`.
//!   - The update-source getter re-normalises per call, as Go does — `us` is a function, not a value, so
//!     `NormalizeUpdateSource` runs again for every `src()` and every `build()`. It is pure, so the repeated
//!     work is only work; hoisting it would be the RD-20 kind of tidy-up that changes when a stale value is
//!     noticed, and it is left alone.
//!
//! **What is *not* here.** `seedMetaFingerprints` and `diffMeta` (store_meta.go:339 / :369) consume this list
//! but are separate functions with their own seams — the first needs the loaded `app_meta` map, the second a
//! transaction — and they arrive with RS-05b-3-sd. This module produces entries, nothing else.

use crate::node_token::NodeTokenKeys;
use crate::normalize::{normalize_language, normalize_update_source, UpdateSourceDefaults};
use crate::secret_registry::at_rest_json_secret_fields;
use crate::store_meta::{
    MetaEntry, bool_key, float_key, int_key, normalized_text_key, secret_key, text_key,
    typed_json_key, typed_json_secret_key, typed_secret_struct_key,
};
use eyves_core::cfg_model::{
    AdminAccount, AlertEvent, AlertRule, APIRateLimitConfig, BackupPlan, BackupRecord, BackupSettings, Cell,
    Cluster, CustomKVMImage, CustomLXCImage, DDNSSettings, EyvescloudConfig, Flavor, InstanceBackup,
    InstanceBackupSettings, IPGroup, IPPoolGroup, IPSegment, ISOFile, KMSKey, KSMTuningConfig, LoadBalancer,
    MigrationPolicy, MigrationRecord, NodeGroup, NotificationConfig, OVNExternalConfig,
    OVNExternalHostSpec, PanelAccessPolicy, PlacementGroup, PolicyRule, PolicyTriggerRecord,
    PublicIPv4Assignment, PublicIPv6Prefix, RDNSSettings, Recipe, Region, RemoteBackupSettings,
    ResourcePackage, ScheduledAction, SecGroup, SecGroupRule, SMTPSettings, SSHKey, SSLConfig, StoragePool,
    Tenant, UpdateSource, VPC, WebhookSubscription,
};
use eyves_core::fingerprint::Fp;
use eyves_core::goenc;
use eyves_core::gojson;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The element-writer shape `goenc::array` and `goenc::object` take.
type Item<T> = fn(&T, &mut Vec<u8>) -> Result<(), gojson::Error>;

/// `json.Marshal` of a Go slice field, nil included: `nil` slice → `null`, empty slice → `[]`.
///
/// The distinction survives into the stored text and not into the fingerprint — `Fp for Option<Vec<T>>`
/// writes length 0 for either arm — which is exactly the asymmetry the `build` and `fp` columns of
/// `meta_entries.csv` record separately for `vpcs`-shaped keys.
fn opt_list<T>(out: &mut Vec<u8>, value: &Option<Vec<T>>, item: Item<T>) -> Result<(), gojson::Error> {
    match value {
        None => {
            goenc::null(out);
            Ok(())
        }
        Some(list) => goenc::array(out, list.as_slice(), item),
    }
}

/// `json.Marshal` of a `map[string]T` field. Go's map encoder sorts keys, which is what `BTreeMap` already is.
fn opt_map<V>(out: &mut Vec<u8>, value: &Option<BTreeMap<String, V>>, item: Item<V>) -> Result<(), gojson::Error> {
    match value {
        None => {
            goenc::null(out);
            Ok(())
        }
        Some(map) => goenc::object(out, map, item),
    }
}

/// `json.Marshal` of a Go pointer field: `nil` → `null`, otherwise the pointee with no extra marker.
fn opt_ptr<T>(out: &mut Vec<u8>, value: &Option<Box<T>>, item: Item<T>) -> Result<(), gojson::Error> {
    match value {
        None => {
            goenc::null(out);
            Ok(())
        }
        Some(inner) => item(inner, out),
    }
}

/// `json.Marshal` of a value-typed struct field.
fn value<T>(out: &mut Vec<u8>, inner: &T, item: Item<T>) -> Result<(), gojson::Error> {
    item(inner, out)
}

/// `us` (store_meta.go:152): the config's update source *as this release reads it*.
///
/// Every one of the six `update_source_*` keys goes through it, so a stale stored triple (the retired
/// `github:eyves86/eyves-vm-panel` default) is rewritten on the next save instead of being trusted forever.
/// Called per closure rather than once, exactly as Go's `us()` is — see the module note.
fn us(cfg: &EyvescloudConfig) -> UpdateSource {
    normalize_update_source(&cfg.update_source, &UpdateSourceDefaults::builtin())
}

/// A `func() string { return cfg.X }` getter over one string field.
///
/// These four helpers exist because the table is 124 rows of nothing but getters, and typing
/// `{ let c = Arc::clone(cfg); move || c.Field.clone() }` a hundred times is a hundred places to mis-name a
/// field — the one mistake a transcription cannot afford, since a wrong field still compiles and still
/// produces a plausible fingerprint.
fn gstr<F>(cfg: &Arc<EyvescloudConfig>, field: F) -> impl Fn() -> String + Send + Sync + 'static
where
    F: Fn(&EyvescloudConfig) -> &str + Send + Sync + 'static,
{
    let c = Arc::clone(cfg);
    move || field(&c).to_string()
}

/// A `func() int { return cfg.X }` getter over one integer field.
fn gi64<F>(cfg: &Arc<EyvescloudConfig>, field: F) -> impl Fn() -> i64 + Send + Sync + 'static
where
    F: Fn(&EyvescloudConfig) -> i64 + Send + Sync + 'static,
{
    let c = Arc::clone(cfg);
    move || field(&c)
}

/// A `func() bool { return cfg.X }` getter over one switch field.
fn gbool<F>(cfg: &Arc<EyvescloudConfig>, field: F) -> impl Fn() -> bool + Send + Sync + 'static
where
    F: Fn(&EyvescloudConfig) -> bool + Send + Sync + 'static,
{
    let c = Arc::clone(cfg);
    move || field(&c)
}

/// A `func() float64 { return cfg.X }` getter over one ratio field.
fn gf64<F>(cfg: &Arc<EyvescloudConfig>, field: F) -> impl Fn() -> f64 + Send + Sync + 'static
where
    F: Fn(&EyvescloudConfig) -> f64 + Send + Sync + 'static,
{
    let c = Arc::clone(cfg);
    move || field(&c)
}

/// `metaEntries` (store_meta.go:150), in the order Go builds its literal.
///
/// `now` is `time.Now().Format("2006-01-02 15:04:05")` as the caller computed it — see the module note.
/// `keys` resolves the node-token key on demand, and is called only by the 13 keys that seal a credential,
/// which is the point of `diffMeta` existing: an unchanged key never reaches `build` and so never needs a key.
pub fn meta_entries<K>(cfg: &Arc<EyvescloudConfig>, now: &str, keys: K) -> Vec<MetaEntry>
where
    K: Fn() -> Result<NodeTokenKeys, String> + Send + Sync + 'static,
{
    // A *factory* of key providers, not a provider: 13 entries need their own handle on `K`, and neither
    // `K` nor `Arc<K>` is `Copy` (`Arc` deliberately implements `Clone` and not `Copy`), so handing the same
    // value to two constructors is a move. Each call takes one reference count and returns a closure that
    // calls through `&K` — the shape Go has, where `metaEntries` builds 13 closures over one variable.
    let provider = {
        let keys = Arc::new(keys);
        move || {
            let k = Arc::clone(&keys);
            move || Arc::as_ref(&k)()
        }
    };

    let mut out: Vec<MetaEntry> = Vec::with_capacity(124);

    // ---- admin identity: the keys whose loss re-enables a revoked session or a bypassed 2FA ----
    out.push(text_key("admin_user", gstr(cfg, |c| &c.admin_user)));
    out.push(text_key("admin_pass_hash", gstr(cfg, |c| &c.admin_pass_hash)));
    // AdminTokenVersion must be stored (upstream's 渗透测试 F-01): without it a restart resets the version to
    // 0 and every JWT the operator revoked by changing their password comes back to life.
    out.push(int_key("admin_token_version", gi64(cfg, |c| c.admin_token_version)));
    out.push(secret_key("admin_totp_secret", gstr(cfg, |c| &c.admin_totp_secret), provider()));
    out.push(bool_key("admin_totp_enabled", gbool(cfg, |c| c.admin_totp_enabled)));
    // Go converts the stored counter to `int` inside the getter, so the plan is the `Int` one and `%T` is
    // `int`, even though the field is `int64` (`AdminTOTPLastCounter`, config.go:2479) and the port's is `u64`.
    out.push(int_key("admin_totp_last_counter", gi64(cfg, |c| c.admin_totp_last_counter as i64)));
    out.push(typed_json_key(
        "admin_backup_codes",
        cfg,
        |c, h| c.admin_backup_codes.fp_feed(h),
        |c, o| opt_list(o, &c.admin_backup_codes, goenc::item_string),
        "[]string",
    ));
    // Admins carry a TOTP secret each, so the document goes out with that field sealed.
    out.push(typed_json_secret_key(
        "admins",
        cfg,
        |c, h| c.admins.fp_feed(h),
        |c, o| opt_list(o, &c.admins, AdminAccount::write_json),
        "[]config.AdminAccount",
        at_rest_json_secret_fields("admins"),
        provider(),
    ));
    out.push(text_key("admin_path", gstr(cfg, |c| &c.admin_path)));
    out.push(secret_key("jwt_secret", gstr(cfg, |c| &c.jwt_secret), provider()));

    // ---- sizing and addressing ----
    out.push(int_key("port", gi64(cfg, |c| c.port)));
    out.push(text_key("data_dir", gstr(cfg, |c| &c.data_dir)));
    out.push(int_key("next_container_id", gi64(cfg, |c| c.next_container_id)));
    out.push(int_key("next_vnc_port", gi64(cfg, |c| c.next_vnc_port)));
    out.push(int_key("next_ssh_port", gi64(cfg, |c| c.next_ssh_port)));
    out.push(int_key("nat_port_start", gi64(cfg, |c| c.nat_port_start)));
    out.push(int_key("nat_port_end", gi64(cfg, |c| c.nat_port_end)));
    out.push(text_key("lxc_nat_subnet", gstr(cfg, |c| &c.lxc_nat_subnet)));
    out.push(text_key("kvm_nat_subnet", gstr(cfg, |c| &c.kvm_nat_subnet)));

    // ---- one-way migration markers. Dropping one makes the next boot redo a migration the operator undid. ----
    out.push(bool_key("setup_complete", gbool(cfg, |c| c.setup_complete)));
    out.push(bool_key("autostart_default_migrated", gbool(cfg, |c| c.autostart_default_migrated)));
    out.push(bool_key("tenant_ip_quota_migrated", gbool(cfg, |c| c.tenant_ip_quota_migrated)));
    out.push(bool_key("security_auto_shutdown", gbool(cfg, |c| c.security_auto_shutdown)));
    out.push(bool_key("backup_encryption_enabled", gbool(cfg, |c| c.backup_encryption_enabled)));
    out.push(bool_key("imds_disabled", gbool(cfg, |c| c.imds_disabled)));
    out.push(bool_key("imds_require_token", gbool(cfg, |c| c.imds_require_token)));
    out.push(secret_key("backup_encryption_key", gstr(cfg, |c| &c.backup_encryption_key), provider()));
    // `jsonKey` over an `int`, not `intKey`. For every value either one can hold the stored text is the same,
    // so the corpus cannot see the difference — it is transcribed as written anyway, because that is what
    // makes the table readable against Go's, and because `json.Marshal` of a type whose JSON form is not the
    // decimal text is a difference that *would* show up the moment the field's type changed.
    out.push(typed_json_key(
        "backup_retention_days",
        cfg,
        |c, h| c.backup_retention_days.fp_feed(h),
        |c, o| {
            goenc::int(o, c.backup_retention_days);
            Ok(())
        },
        "int",
    ));
    // KMS keys are the sealing material itself; upstream stores the list as plaintext JSON and this port
    // follows it (RT-45's rule: reproduce the release, do not improve it in passing).
    out.push(typed_json_key(
        "kms_keys",
        cfg,
        |c, h| c.kms_keys.fp_feed(h),
        |c, o| opt_list(o, &c.kms_keys, KMSKey::write_json),
        "[]config.KMSKey",
    ));
    // 宿主开机自启总开关: empty / `on` means on, `off` means off — separate from each instance's `auto_start`.
    out.push(text_key("host_auto_start_mode", gstr(cfg, |c| &c.host_auto_start_mode)));
    out.push(bool_key("arp_protection_enabled", gbool(cfg, |c| c.arp_protection_enabled)));
    out.push(bool_key("ip_anti_spoof_enabled", gbool(cfg, |c| c.ip_anti_spoof_enabled)));
    out.push(bool_key("abuse_detection_enabled", gbool(cfg, |c| c.abuse_detection_enabled)));
    out.push(bool_key("abuse_auto_open_cases", gbool(cfg, |c| c.abuse_auto_open_cases)));
    out.push(bool_key("abuse_auto_dispose", gbool(cfg, |c| c.abuse_auto_dispose)));
    out.push(int_key("task_concurrency", gi64(cfg, |c| c.task_concurrency)));
    out.push(int_key("task_queue_max_pending", gi64(cfg, |c| c.task_queue_max_pending)));

    // ---- presentation. `language` is the only key whose getter runs a normaliser inline. ----
    out.push(text_key("language", {
        let c = Arc::clone(cfg);
        move || normalize_language(c.language.as_bytes())
    }));
    out.push(text_key("login_footer_text", gstr(cfg, |c| &c.login_footer_text)));
    out.push(bool_key("login_footer_hidden", gbool(cfg, |c| c.login_footer_hidden)));
    out.push(text_key("brand_name", gstr(cfg, |c| &c.brand_name)));
    out.push(text_key("brand_logo", gstr(cfg, |c| &c.brand_logo)));
    out.push(text_key("brand_favicon", gstr(cfg, |c| &c.brand_favicon)));
    out.push(text_key("brand_login_title", gstr(cfg, |c| &c.brand_login_title)));
    out.push(bool_key("brand_powered_hidden", gbool(cfg, |c| c.brand_powered_hidden)));
    out.push(text_key("panel_domain", gstr(cfg, |c| &c.panel_domain)));

    // ---- turnstile: the site key is public (the widget renders it), the secret key is not ----
    out.push(text_key("turnstile_site_key", gstr(cfg, |c| &c.turnstile_site_key)));
    out.push(secret_key("turnstile_secret_key", gstr(cfg, |c| &c.turnstile_secret_key), provider()));
    out.push(bool_key("turnstile_admin_login", gbool(cfg, |c| c.turnstile_admin_login)));
    out.push(bool_key("turnstile_user_login", gbool(cfg, |c| c.turnstile_user_login)));

    // ---- agent pairing: a one-time credential with a 24h TTL ----
    out.push(secret_key("agent_pairing_key", gstr(cfg, |c| &c.agent_pairing_key), provider()));
    out.push(text_key("agent_pairing_key_expiry", gstr(cfg, |c| &c.agent_pairing_key_expiry)));

    // ---- the update source, normalised: five plaintext halves plus one sealed token ----
    out.push(normalized_text_key("update_source_platform", {
        let c = Arc::clone(cfg);
        move || us(&c).platform
    }));
    out.push(normalized_text_key("update_source_owner", {
        let c = Arc::clone(cfg);
        move || us(&c).owner
    }));
    out.push(normalized_text_key("update_source_repo", {
        let c = Arc::clone(cfg);
        move || us(&c).repo
    }));
    out.push(normalized_text_key("update_source_branch", {
        let c = Arc::clone(cfg);
        move || us(&c).branch
    }));
    out.push(normalized_text_key("update_source_asset_prefix", {
        let c = Arc::clone(cfg);
        move || us(&c).asset_prefix
    }));
    // The one hand-written `metaEntry` in Go's table, and the one key whose `src` and `build` name different
    // halves of the same value: the fingerprint covers the whole normalised source while only its token is
    // sealed. Sealing the token is what keeps a private fetch credential out of the database; hashing the
    // whole struct is what makes a platform change force a write. `rand:enc:v1::67` is that pair as a cell.
    out.push(typed_secret_struct_key(
        "update_source_token",
        cfg,
        |c, h| us(c).fp_feed(h),
        |c, o| us(c).write_json(o),
        "config.UpdateSource",
        |c| us(c).token,
        provider(),
    ));

    // ---- documents ----
    out.push(typed_json_key(
        "ssl",
        cfg,
        |c, h| c.ssl.fp_feed(h),
        |c, o| value(o, &c.ssl, SSLConfig::write_json),
        "config.SSLConfig",
    ));
    out.push(typed_json_key(
        "ssl_certificates",
        cfg,
        |c, h| c.ssl_certificates.fp_feed(h),
        |c, o| opt_map(o, &c.ssl_certificates, SSLConfig::write_json),
        "map[string]config.SSLConfig",
    ));
    out.push(typed_json_key(
        "public_ipv4_pool",
        cfg,
        |c, h| c.public_ipv4_pool.fp_feed(h),
        |c, o| opt_list(o, &c.public_ipv4_pool, PublicIPv4Assignment::write_json),
        "[]config.PublicIPv4Assignment",
    ));
    out.push(typed_json_key(
        "public_ipv6_prefixes",
        cfg,
        |c, h| c.public_ipv6_prefixes.fp_feed(h),
        |c, o| opt_list(o, &c.public_ipv6_prefixes, PublicIPv6Prefix::write_json),
        "[]config.PublicIPv6Prefix",
    ));
    out.push(typed_json_key(
        "webssh_allowed_origins",
        cfg,
        |c, h| c.webssh_allowed_origins.fp_feed(h),
        |c, o| opt_list(o, &c.webssh_allowed_origins, goenc::item_string),
        "[]string",
    ));
    out.push(typed_json_key(
        "panel_access_policy",
        cfg,
        |c, h| c.panel_access_policy.fp_feed(h),
        |c, o| value(o, &c.panel_access_policy, PanelAccessPolicy::write_json),
        "config.PanelAccessPolicy",
    ));
    out.push(typed_json_key(
        "storage_pools",
        cfg,
        |c, h| c.storage_pools.fp_feed(h),
        |c, o| opt_list(o, &c.storage_pools, StoragePool::write_json),
        "[]config.StoragePool",
    ));
    out.push(typed_json_key(
        "custom_kvm_images",
        cfg,
        |c, h| c.custom_kvm_images.fp_feed(h),
        |c, o| opt_list(o, &c.custom_kvm_images, CustomKVMImage::write_json),
        "[]config.CustomKVMImage",
    ));
    out.push(typed_json_key(
        "custom_lxc_images",
        cfg,
        |c, h| c.custom_lxc_images.fp_feed(h),
        |c, o| opt_list(o, &c.custom_lxc_images, CustomLXCImage::write_json),
        "[]config.CustomLXCImage",
    ));
    out.push(typed_json_key(
        "policy_rules",
        cfg,
        |c, h| c.policy_rules.fp_feed(h),
        |c, o| opt_list(o, &c.policy_rules, PolicyRule::write_json),
        "[]config.PolicyRule",
    ));
    out.push(typed_json_key(
        "policy_history",
        cfg,
        |c, h| c.policy_history.fp_feed(h),
        |c, o| opt_list(o, &c.policy_history, PolicyTriggerRecord::write_json),
        "[]config.PolicyTriggerRecord",
    ));
    // 安全组此前**完全没有落库** — the fields lived in memory only, so every group and rule vanished on
    // restart; upstream's own comment counts 78 production `app_meta` keys with no `sec_group*` among them.
    out.push(typed_json_key(
        "sec_groups",
        cfg,
        |c, h| c.sec_groups.fp_feed(h),
        |c, o| opt_list(o, &c.sec_groups, SecGroup::write_json),
        "[]secgroup.Group",
    ));
    out.push(typed_json_key(
        "sec_group_rules",
        cfg,
        |c, h| c.sec_group_rules.fp_feed(h),
        |c, o| opt_list(o, &c.sec_group_rules, SecGroupRule::write_json),
        "[]secgroup.Rule",
    ));
    out.push(bool_key("security_group_enforced", gbool(cfg, |c| c.security_group_enforced)));
    // Nodes left this list for their own table (`loadNodes` / `upsertNodeRow` / `diffNodes`), because at 30k
    // nodes serialising and sealing the whole key cost 129 ms and 9.5 MB per save. The historical row is
    // moved by `migrateLegacyNodesRow`. A port that re-added `nodes` here would fight that table — and the
    // corpus would not notice, since `EyvescloudConfig::nodes` is not in this list at all.
    out.push(typed_json_key(
        "regions",
        cfg,
        |c, h| c.regions.fp_feed(h),
        |c, o| opt_list(o, &c.regions, Region::write_json),
        "[]config.Region",
    ));
    out.push(typed_json_key(
        "ip_groups",
        cfg,
        |c, h| c.ip_groups.fp_feed(h),
        |c, o| opt_list(o, &c.ip_groups, IPGroup::write_json),
        "[]config.IPGroup",
    ));
    out.push(typed_json_key(
        "ip_segments",
        cfg,
        |c, h| c.ip_segments.fp_feed(h),
        |c, o| opt_list(o, &c.ip_segments, IPSegment::write_json),
        "[]config.IPSegment",
    ));
    out.push(typed_json_key(
        "ip_pool_groups",
        cfg,
        |c, h| c.ip_pool_groups.fp_feed(h),
        |c, o| opt_list(o, &c.ip_pool_groups, IPPoolGroup::write_json),
        "[]config.IPPoolGroup",
    ));
    // 私有网络: losing this key empties the VPC page while the `eyvpc*` bridges, the isolation rules and the
    // instance addresses all still exist on the hosts — addresses nobody owns any more. Same family as
    // `ip_segments`.
    out.push(typed_json_key(
        "vpcs",
        cfg,
        |c, h| c.vpcs.fp_feed(h),
        |c, o| opt_list(o, &c.vpcs, VPC::write_json),
        "[]config.VPC",
    ));
    // 负载均衡: losing it empties the list while HAProxy on the node keeps forwarding — a false UI that
    // nobody can any longer change or delete.
    out.push(typed_json_key(
        "load_balancers",
        cfg,
        |c, h| c.load_balancers.fp_feed(h),
        |c, o| opt_list(o, &c.load_balancers, LoadBalancer::write_json),
        "[]config.LoadBalancer",
    ));
    out.push(typed_json_key(
        "placement_groups",
        cfg,
        |c, h| c.placement_groups.fp_feed(h),
        |c, o| opt_list(o, &c.placement_groups, PlacementGroup::write_json),
        "[]config.PlacementGroup",
    ));
    // 实例规格族: losing it empties the create page's flavor dropdown while existing instances keep the
    // numbers they were created with, so the operator concludes flavors were never saved.
    out.push(typed_json_key(
        "flavors",
        cfg,
        |c, h| c.flavors.fp_feed(h),
        |c, o| opt_list(o, &c.flavors, Flavor::write_json),
        "[]config.Flavor",
    ));
    out.push(typed_json_key(
        "alert_rules",
        cfg,
        |c, h| c.alert_rules.fp_feed(h),
        |c, o| opt_list(o, &c.alert_rules, AlertRule::write_json),
        "[]config.AlertRule",
    ));
    out.push(typed_json_key(
        "alert_events",
        cfg,
        |c, h| c.alert_events.fp_feed(h),
        |c, o| opt_list(o, &c.alert_events, AlertEvent::write_json),
        "[]config.AlertEvent",
    ));
    // Auto-migration: policy and ledger must be stored as a pair, or the panel shows auto-migration having
    // silently stopped while its decisions are still being applied.
    out.push(typed_json_key(
        "migration_policy",
        cfg,
        |c, h| c.migration_policy.fp_feed(h),
        |c, o| value(o, &c.migration_policy, MigrationPolicy::write_json),
        "config.MigrationPolicy",
    ));
    out.push(typed_json_key(
        "migration_records",
        cfg,
        |c, h| c.migration_records.fp_feed(h),
        |c, o| opt_list(o, &c.migration_records, MigrationRecord::write_json),
        "[]config.MigrationRecord",
    ));
    out.push(typed_json_key(
        "iso_files",
        cfg,
        |c, h| c.iso_files.fp_feed(h),
        |c, o| opt_list(o, &c.iso_files, ISOFile::write_json),
        "[]config.ISOFile",
    ));
    out.push(int_key("metric_retention_days", gi64(cfg, |c| c.metric_retention_days)));
    out.push(int_key("audit_retention_days", gi64(cfg, |c| c.audit_retention_days)));
    out.push(int_key("recycle_retention_days", gi64(cfg, |c| c.recycle_retention_days)));
    out.push(int_key("recycle_retention_hours", gi64(cfg, |c| c.recycle_retention_hours)));

    // ---- backup and settings documents, four of which hold credentials inside them ----
    out.push(typed_json_key(
        "backup_settings",
        cfg,
        |c, h| c.backup_settings.fp_feed(h),
        |c, o| value(o, &c.backup_settings, BackupSettings::write_json),
        "config.BackupSettings",
    ));
    out.push(typed_json_key(
        "instance_backup_settings",
        cfg,
        |c, h| c.instance_backup_settings.fp_feed(h),
        |c, o| value(o, &c.instance_backup_settings, InstanceBackupSettings::write_json),
        "config.InstanceBackupSettings",
    ));
    // 异地备份: the S3 target's secret and session token live inside an ordinary settings document, so
    // plaintext storage means whoever holds the config database can read and write every off-site archive.
    out.push(typed_json_secret_key(
        "remote_backup_settings",
        cfg,
        |c, h| c.remote_backup_settings.fp_feed(h),
        |c, o| value(o, &c.remote_backup_settings, RemoteBackupSettings::write_json),
        "config.RemoteBackupSettings",
        at_rest_json_secret_fields("remote_backup_settings"),
        provider(),
    ));
    // SMTPSettings.password is an account credential: until this key became a `jsonSecretKey` the mailbox
    // password sat in the configuration database in plaintext (`1\x1F1\x1F0\x1F1` is the one guard row that
    // differs from its family, and it differs because of one field name).
    out.push(typed_json_secret_key(
        "smtp_settings",
        cfg,
        |c, h| c.smtp_settings.fp_feed(h),
        |c, o| value(o, &c.smtp_settings, SMTPSettings::write_json),
        "config.SMTPSettings",
        at_rest_json_secret_fields("smtp_settings"),
        provider(),
    ));
    // DDNS api_token / auth_header: whoever holds them can rewrite any DNS record.
    out.push(typed_json_secret_key(
        "ddns_settings",
        cfg,
        |c, h| c.ddns_settings.fp_feed(h),
        |c, o| value(o, &c.ddns_settings, DDNSSettings::write_json),
        "config.DDNSSettings",
        at_rest_json_secret_fields("ddns_settings"),
        provider(),
    ));
    out.push(typed_json_secret_key(
        "rdns_settings",
        cfg,
        |c, h| c.rdns_settings.fp_feed(h),
        |c, o| value(o, &c.rdns_settings, RDNSSettings::write_json),
        "config.RDNSSettings",
        at_rest_json_secret_fields("rdns_settings"),
        provider(),
    ));
    out.push(typed_json_key(
        "backups",
        cfg,
        |c, h| c.backups.fp_feed(h),
        |c, o| opt_list(o, &c.backups, BackupRecord::write_json),
        "[]config.BackupRecord",
    ));
    out.push(typed_json_key(
        "instance_backups",
        cfg,
        |c, h| c.instance_backups.fp_feed(h),
        |c, o| opt_list(o, &c.instance_backups, InstanceBackup::write_json),
        "[]config.InstanceBackup",
    ));
    out.push(typed_json_key(
        "backup_plans",
        cfg,
        |c, h| c.backup_plans.fp_feed(h),
        |c, o| opt_list(o, &c.backup_plans, BackupPlan::write_json),
        "[]config.BackupPlan",
    ));
    out.push(typed_json_key(
        "api_rate_limit",
        cfg,
        |c, h| c.api_rate_limit.fp_feed(h),
        |c, o| value(o, &c.api_rate_limit, APIRateLimitConfig::write_json),
        "config.APIRateLimitConfig",
    ));
    out.push(typed_json_key(
        "tenants",
        cfg,
        |c, h| c.tenants.fp_feed(h),
        |c, o| opt_list(o, &c.tenants, Tenant::write_json),
        "[]config.Tenant",
    ));
    out.push(typed_json_key(
        "resource_packages",
        cfg,
        |c, h| c.resource_packages.fp_feed(h),
        |c, o| opt_list(o, &c.resource_packages, ResourcePackage::write_json),
        "[]config.ResourcePackage",
    ));
    out.push(bool_key("memory_overcommit_enabled", gbool(cfg, |c| c.memory_overcommit_enabled)));
    out.push(float_key("memory_overcommit_ratio", gf64(cfg, |c| c.memory_overcommit_ratio)));
    out.push(bool_key("nat_subnet_oversubscription", gbool(cfg, |c| c.nat_subnet_oversubscription)));
    out.push(float_key("disk_overcommit_ratio", gf64(cfg, |c| c.disk_overcommit_ratio)));
    out.push(int_key("default_disk_read_mbps", gi64(cfg, |c| c.default_disk_read_mbps)));
    out.push(int_key("default_disk_write_mbps", gi64(cfg, |c| c.default_disk_write_mbps)));
    out.push(int_key("default_cpu_percent", gi64(cfg, |c| c.default_cpu_percent)));
    out.push(text_key("kvm_default_cpu_mode", gstr(cfg, |c| &c.kvm_default_cpu_mode)));
    out.push(typed_json_key(
        "ksm_tuning",
        cfg,
        |c, h| c.ksm_tuning.fp_feed(h),
        |c, o| value(o, &c.ksm_tuning, KSMTuningConfig::write_json),
        "config.KSMTuningConfig",
    ));

    // ---- OVN: the desired host wiring is replayed after a host reboot, and the dirty queue is what makes a
    // crash lose at most one change instead of the last one silently. ----
    out.push(typed_json_key(
        "ovn_external",
        cfg,
        |c, h| c.ovn_external.fp_feed(h),
        |c, o| value(o, &c.ovn_external, OVNExternalConfig::write_json),
        "config.OVNExternalConfig",
    ));
    out.push(typed_json_key(
        "ovn_external_host",
        cfg,
        |c, h| c.ovn_external_host.fp_feed(h),
        |c, o| opt_ptr(o, &c.ovn_external_host, OVNExternalHostSpec::write_json),
        "*config.OVNExternalHostSpec",
    ));
    out.push(typed_json_key(
        "ovn_dirty_vpcs",
        cfg,
        |c, h| c.ovn_dirty_vpcs.fp_feed(h),
        |c, o| opt_list(o, &c.ovn_dirty_vpcs, goenc::item_string),
        "[]string",
    ));
    // `config.FeatureFlags` is a named `map[string]bool` (`cfg_model/mod.rs`), so this is the one document key
    // whose Rust shape is a type alias rather than a struct with a `write_json`.
    out.push(typed_json_key(
        "feature_flags",
        cfg,
        |c, h| c.feature_flags.fp_feed(h),
        |c, o| opt_map(o, &c.feature_flags, goenc::item_bool),
        "config.FeatureFlags",
    ));

    // ---- the two bookkeeping keys. `schema_version` is a literal, not a field. ----
    out.push(text_key("schema_version", || "1".to_string()));
    // Go writes this entry as a bare struct literal because its `nowStr` is a local; in the port the shape is
    // exactly [`text_key`]'s — src and build return the same string, no guard. `same:19` in the fixture is
    // upstream's precondition #1 (store_meta.go:26) checked on the only key where it could not be assumed.
    out.push(text_key("updated_at", {
        let now = now.to_string();
        move || now.clone()
    }));

    // ---- the seven enterprise collections that had no persistence path at all before this list ----
    out.push(typed_json_key(
        "ssh_keys",
        cfg,
        |c, h| c.ssh_keys.fp_feed(h),
        |c, o| opt_list(o, &c.ssh_keys, SSHKey::write_json),
        "[]config.SSHKey",
    ));
    // A webhook's HMAC secret lets its holder forge callbacks; the notification config's SMTP password lets
    // its holder send mail as the panel. Both are inside documents that are otherwise ordinary settings.
    out.push(typed_json_secret_key(
        "webhooks",
        cfg,
        |c, h| c.webhooks.fp_feed(h),
        |c, o| opt_list(o, &c.webhooks, WebhookSubscription::write_json),
        "[]config.WebhookSubscription",
        at_rest_json_secret_fields("webhooks"),
        provider(),
    ));
    out.push(typed_json_key(
        "recipes",
        cfg,
        |c, h| c.recipes.fp_feed(h),
        |c, o| opt_list(o, &c.recipes, Recipe::write_json),
        "[]config.Recipe",
    ));
    out.push(typed_json_key(
        "scheduled_actions",
        cfg,
        |c, h| c.scheduled_actions.fp_feed(h),
        |c, o| opt_list(o, &c.scheduled_actions, ScheduledAction::write_json),
        "[]config.ScheduledAction",
    ));
    out.push(typed_json_key(
        "node_groups",
        cfg,
        |c, h| c.node_groups.fp_feed(h),
        |c, o| opt_list(o, &c.node_groups, NodeGroup::write_json),
        "[]config.NodeGroup",
    ));
    out.push(typed_json_key(
        "clusters",
        cfg,
        |c, h| c.clusters.fp_feed(h),
        |c, o| opt_list(o, &c.clusters, Cluster::write_json),
        "[]config.Cluster",
    ));
    out.push(typed_json_key(
        "cells",
        cfg,
        |c, h| c.cells.fp_feed(h),
        |c, o| opt_list(o, &c.cells, Cell::write_json),
        "[]config.Cell",
    ));
    out.push(typed_json_secret_key(
        "notifications",
        cfg,
        |c, h| c.notifications.fp_feed(h),
        |c, o| value(o, &c.notifications, NotificationConfig::write_json),
        "config.NotificationConfig",
        at_rest_json_secret_fields("notifications"),
        provider(),
    ));

    out
}
