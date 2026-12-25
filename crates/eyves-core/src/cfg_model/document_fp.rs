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

//! `document.rs`'s structs on the fingerprint side. Split off because `container.rs` is
//! already past a thousand lines, and an `impl Fp` per struct does not fit beside it (RD-6).

use crate::cfg_model::{APIRateLimitConfig, EyvescloudConfig, KSMTuningConfig, ScheduledAction, UpdateSource, WebhookSubscription};
use crate::fingerprint::{Fp, FpHasher};

/// `EyvescloudConfig` on the fingerprint side (`config.go:2471`): the 126 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 22, intIdx 17, uintIdx 1, floatIdx 2, boolIdx 20, subFields 64.
impl Fp for EyvescloudConfig {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 22 field(s), declaration order
        self.admin_user.fp_feed(h);
        self.admin_pass_hash.fp_feed(h);
        self.admin_totp_secret.fp_feed(h);
        self.admin_path.fp_feed(h);
        self.panel_domain.fp_feed(h);
        self.turnstile_site_key.fp_feed(h);
        self.turnstile_secret_key.fp_feed(h);
        self.jwt_secret.fp_feed(h);
        self.data_dir.fp_feed(h);
        self.lxc_nat_subnet.fp_feed(h);
        self.kvm_nat_subnet.fp_feed(h);
        self.backup_encryption_key.fp_feed(h);
        self.host_auto_start_mode.fp_feed(h);
        self.language.fp_feed(h);
        self.agent_pairing_key.fp_feed(h);
        self.agent_pairing_key_expiry.fp_feed(h);
        self.kvm_default_cpu_mode.fp_feed(h);
        self.login_footer_text.fp_feed(h);
        self.brand_name.fp_feed(h);
        self.brand_logo.fp_feed(h);
        self.brand_favicon.fp_feed(h);
        self.brand_login_title.fp_feed(h);
        // intIdx: 17 field(s), declaration order
        self.admin_token_version.fp_feed(h);
        self.port.fp_feed(h);
        self.next_container_id.fp_feed(h);
        self.next_vnc_port.fp_feed(h);
        self.next_ssh_port.fp_feed(h);
        self.nat_port_start.fp_feed(h);
        self.nat_port_end.fp_feed(h);
        self.backup_retention_days.fp_feed(h);
        self.task_concurrency.fp_feed(h);
        self.task_queue_max_pending.fp_feed(h);
        self.metric_retention_days.fp_feed(h);
        self.audit_retention_days.fp_feed(h);
        self.recycle_retention_days.fp_feed(h);
        self.recycle_retention_hours.fp_feed(h);
        self.default_disk_read_mbps.fp_feed(h);
        self.default_disk_write_mbps.fp_feed(h);
        self.default_cpu_percent.fp_feed(h);
        // uintIdx: 1 field(s), declaration order
        self.admin_totp_last_counter.fp_feed(h);
        // floatIdx: 2 field(s), declaration order
        self.memory_overcommit_ratio.fp_feed(h);
        self.disk_overcommit_ratio.fp_feed(h);
        // boolIdx: 20 field(s), declaration order
        self.admin_totp_enabled.fp_feed(h);
        self.turnstile_admin_login.fp_feed(h);
        self.turnstile_user_login.fp_feed(h);
        self.autostart_default_migrated.fp_feed(h);
        self.tenant_ip_quota_migrated.fp_feed(h);
        self.setup_complete.fp_feed(h);
        self.security_auto_shutdown.fp_feed(h);
        self.arp_protection_enabled.fp_feed(h);
        self.imds_disabled.fp_feed(h);
        self.imds_require_token.fp_feed(h);
        self.backup_encryption_enabled.fp_feed(h);
        self.ip_anti_spoof_enabled.fp_feed(h);
        self.abuse_detection_enabled.fp_feed(h);
        self.abuse_auto_open_cases.fp_feed(h);
        self.abuse_auto_dispose.fp_feed(h);
        self.security_group_enforced.fp_feed(h);
        self.memory_overcommit_enabled.fp_feed(h);
        self.nat_subnet_oversubscription.fp_feed(h);
        self.login_footer_hidden.fp_feed(h);
        self.brand_powered_hidden.fp_feed(h);
        // subFields: 64 field(s), declaration order
        self.admin_backup_codes.fp_feed(h);
        self.containers.fp_feed(h);
        self.sub_users.fp_feed(h);
        self.admins.fp_feed(h);
        self.api_keys.fp_feed(h);
        self.audit_logs.fp_feed(h);
        self.tasks.fp_feed(h);
        self.login_logs.fp_feed(h);
        self.enabled_images.fp_feed(h);
        self.custom_kvm_images.fp_feed(h);
        self.custom_lxc_images.fp_feed(h);
        self.snapshots.fp_feed(h);
        self.public_ipv4_pool.fp_feed(h);
        self.public_ipv6_prefixes.fp_feed(h);
        self.webssh_allowed_origins.fp_feed(h);
        self.panel_access_policy.fp_feed(h);
        self.kms_keys.fp_feed(h);
        self.notifications.fp_feed(h);
        self.ssl.fp_feed(h);
        self.ssl_certificates.fp_feed(h);
        self.storage_pools.fp_feed(h);
        self.ssh_keys.fp_feed(h);
        self.policy_rules.fp_feed(h);
        self.policy_history.fp_feed(h);
        self.nodes.fp_feed(h);
        self.update_source.fp_feed(h);
        self.regions.fp_feed(h);
        self.node_groups.fp_feed(h);
        self.clusters.fp_feed(h);
        self.cells.fp_feed(h);
        self.ip_groups.fp_feed(h);
        self.ip_segments.fp_feed(h);
        self.ip_pool_groups.fp_feed(h);
        self.vpcs.fp_feed(h);
        self.placement_groups.fp_feed(h);
        self.flavors.fp_feed(h);
        self.alert_rules.fp_feed(h);
        self.alert_events.fp_feed(h);
        self.load_balancers.fp_feed(h);
        self.migration_policy.fp_feed(h);
        self.migration_records.fp_feed(h);
        self.iso_files.fp_feed(h);
        self.sec_groups.fp_feed(h);
        self.sec_group_rules.fp_feed(h);
        self.backup_settings.fp_feed(h);
        self.instance_backup_settings.fp_feed(h);
        self.remote_backup_settings.fp_feed(h);
        self.backups.fp_feed(h);
        self.instance_backups.fp_feed(h);
        self.backup_plans.fp_feed(h);
        self.api_rate_limit.fp_feed(h);
        self.smtp_settings.fp_feed(h);
        self.ddns_settings.fp_feed(h);
        self.rdns_settings.fp_feed(h);
        self.tenants.fp_feed(h);
        self.resource_packages.fp_feed(h);
        self.ksm_tuning.fp_feed(h);
        self.ovn_external.fp_feed(h);
        self.ovn_external_host.fp_feed(h);
        self.ovn_dirty_vpcs.fp_feed(h);
        self.feature_flags.fp_feed(h);
        self.recipes.fp_feed(h);
        self.webhooks.fp_feed(h);
        self.scheduled_actions.fp_feed(h);
    }
}

/// `UpdateSource` on the fingerprint side (`config.go:2387`): the 6 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 6.
impl Fp for UpdateSource {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 6 field(s), declaration order
        self.platform.fp_feed(h);
        self.owner.fp_feed(h);
        self.repo.fp_feed(h);
        self.branch.fp_feed(h);
        self.token.fp_feed(h);
        self.asset_prefix.fp_feed(h);
    }
}

/// `APIRateLimitConfig` on the fingerprint side (`config.go:1957`): the 2 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// intIdx 1, boolIdx 1.
impl Fp for APIRateLimitConfig {
    fn fp_feed(&self, h: &mut FpHasher) {
        // intIdx: 1 field(s), declaration order
        self.per_minute.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}

/// `ScheduledAction` on the fingerprint side (`config.go:2720`): the 10 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 8, intIdx 1, boolIdx 1.
impl Fp for ScheduledAction {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 8 field(s), declaration order
        self.id.fp_feed(h);
        self.container_name.fp_feed(h);
        self.type_.fp_feed(h);
        self.repeat.fp_feed(h);
        self.execute_at.fp_feed(h);
        self.last_run_at.fp_feed(h);
        self.created_at.fp_feed(h);
        self.created_by.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.container_id.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
    }
}

/// `WebhookSubscription` on the fingerprint side (`config.go:2743`): the 13 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// strIdx 10, intIdx 1, boolIdx 1, subFields 1.
impl Fp for WebhookSubscription {
    fn fp_feed(&self, h: &mut FpHasher) {
        // strIdx: 10 field(s), declaration order
        self.id.fp_feed(h);
        self.name.fp_feed(h);
        self.url.fp_feed(h);
        self.secret.fp_feed(h);
        self.last_delivery_at.fp_feed(h);
        self.last_delivery_status.fp_feed(h);
        self.auto_disabled_reason.fp_feed(h);
        self.created_at.fp_feed(h);
        self.owner_subject.fp_feed(h);
        self.owner_type.fp_feed(h);
        // intIdx: 1 field(s), declaration order
        self.consecutive_failures.fp_feed(h);
        // boolIdx: 1 field(s), declaration order
        self.enabled.fp_feed(h);
        // subFields: 1 field(s), declaration order
        self.event_types.fp_feed(h);
    }
}

/// `KSMTuningConfig` on the fingerprint side (`config.go:2851`): the 4 writes
/// `fpFeed` makes for one value of it, in the order the plan groups them —
/// intIdx 2, boolIdx 2.
impl Fp for KSMTuningConfig {
    fn fp_feed(&self, h: &mut FpHasher) {
        // intIdx: 2 field(s), declaration order
        self.pages_to_scan.fp_feed(h);
        self.sleep_millisecs.fp_feed(h);
        // boolIdx: 2 field(s), declaration order
        self.enabled.fp_feed(h);
        self.use_tune_ksm.fp_feed(h);
    }
}
