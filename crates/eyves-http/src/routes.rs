// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/server/server.go:118-629` (the `setupRoutes`
// registration table) and the routing decision of Go 1.26 `net/http.(*ServeMux)`
// (`findHandler`, `matchOrRedirect`, `exactMatch`, `cleanPath`, `Redirect`,
// `net/url.(*URL).String`) (Apache-2.0). See NOTICE.

//! The legacy route table, and what Go's `ServeMux` actually decides about it.
//!
//! This is **RR-1 / RT-9** written down: 341 `mux.HandleFunc` calls, 340 under `/api`, 47 of them
//! subtree patterns, plus the `"/"` catch-all that only exists when the embedded frontend is
//! compiled in. The table is not transcribed by hand and is not hand-checked — [`REGISTRATIONS`]
//! is compared against `tests/route_table.csv`, which a `go/ast` walk of `server.go` produces, so a
//! route added upstream shows up as a failing test rather than as a 404 in production. The routing
//! rules are pinned the same way, against `tests/routes.csv` — 639 request probes asked of the real
//! mux in both build shapes.
//!
//! # What the matcher models, and what it deliberately does not
//!
//! Matching runs on the **escaped** path, not the decoded one, so `%2F` is an ordinary segment and
//! `%2e%2e` is not a parent reference ([`Frontend::find`] takes `escaped_path` for that reason).
//! Turning a request target into an escaped path is `url.Parse`/`http.ReadRequest` work and belongs
//! to the server adapter, not here.
//!
//! Three properties of the *table* let the port avoid reproducing Go's whole pattern grammar. They
//! are asserted by the oracle that writes the corpus, so they fail loudly if upstream ever changes:
//!
//! * no pattern carries a method, so **405 Method Not Allowed is unreachable** — every pattern
//!   matches every method, which is why `POST /api/login` routes exactly like `GET /api/login`. It
//!   also means the panel has never had a method-level authorisation boundary; the guards column is
//!   the only one.
//! * no pattern carries a host, so `stripHostPort(r.Host)` has nothing to discriminate on.
//! * no pattern contains a wildcard (`{}`, `{$}`) or a `?`, so `exactMatch` reduces to
//!   *pattern string == path*, and longest-match reduces to a byte-wise prefix scan of a table that
//!   is sorted ascending (a longer pattern always sorts after its own prefixes).
//!
//! # The three outcomes
//!
//! [`Match::Route`] means the mux hands the request to a registration. [`Match::NotFound`] is the
//! `nil` pattern with a 404. [`Match::Redirect`] is a 307 that the mux answers *before* any handler
//! runs — there are two independent sources of it and they differ in ways a port tends to merge:
//!
//! * **bare subtree** (`/api/agent/tasks` → `/api/agent/tasks/`): taken when the path is not itself a
//!   pattern, does not end in `/`, and appending `/` makes it one exactly. Only two of the 47 subtree
//!   patterns lack their bare form — `/api/agent/tasks/` and `/api/custom-image-blob/` — because
//!   upstream usually registers both spellings, so this is rare but real. It applies to **CONNECT
//!   too**, even though CONNECT is otherwise not canonicalised.
//! * **uncleaned path** (`//api/login`, `/api/login/.`, `/api/x/../%2F` → cleaned): taken only for
//!   non-CONNECT, and only after the bare-subtree test, so `//api/agent/tasks` redirects to the
//!   *slash* form, not to the cleaned path.
//!
//! Go 1.22 changed both redirects from 301 to 307; the corpus is generated on go1.26.11 with
//! `GODEBUG=httpmuxgo121` unset, so nothing here reproduces the 1.21 mux.
//!
//! The redirect target is not simply the cleaned path. `findHandler` rebuilds it as
//! `url.URL{Path: cleaned, RawQuery: query}.String()`, and `URL.String` escapes the path *again*, so
//! an already-escaped segment is double-escaped on the way out: `/api/%2e%2e/./login` gets
//! `Location: /api/%252e%252e/login`. [`Match::Redirect`] then runs `path.Clean` over the result and
//! restores a trailing slash, which is a no-op here because the path is already clean and `/` survives
//! escaping. That asymmetry — `%2F` in a *request* is left alone, `%2F` in a *redirect
//! target* becomes `%252F` — is why the two cases are separate functions rather than one helper.
//!
//! The last step before the header goes out is `http.Redirect`'s `hexEscapeNonASCII`
//! (`net/http/server.go:2273`), which rewrites every byte at or above 0x80 in the **whole Location**,
//! query included, using **lower-case** hex. It is not a no-op: `escape_path` only covers the path,
//! while `RawQuery` is appended verbatim, so `?a=日本` leaves as `?a=%e6%97%a5%e6%9c%ac` and `?a=\xff`
//! as `?a=%ff`. Bytes already written by `escape_path` are ASCII and stay as they are, which is why
//! the pass is upper-case-agnostic: `?a=%FF` survives as `%FF`, untouched. An earlier revision of this
//! file asserted the pass could not matter; `adapter_target.csv` disproved it, and both cases are now
//! fixtures.
//!
//! For the bare-subtree case the target is built from the **decoded** path, which is why it looks
//! unescaped in the corpus. It is not a coincidence needing a special case: that branch is only
//! reachable when the cleaned path equals a registered pattern minus its trailing `/`, and no
//! registered pattern contains a `%`, so decoded and escaped are the same bytes there.

use eyves_core::gourl;

use crate::serve::hex_escape_non_ascii_str;

/// One `mux.HandleFunc` call in `server.go`.
///
/// `guards` is the middleware chain outside-in, `>`-joined, with wrapper arguments kept verbatim —
/// `AuthMiddleware>ScopeMiddleware("container:read")` is literally
/// `corsMiddleware(api.AuthMiddleware(api.ScopeMiddleware("container:read", api.HandleX)))` at that
/// line. It stays a string rather than a parsed type because the corpus is a string and RS-08 is the
/// card that gives handlers and guards a Rust representation; inventing one here would only be a
/// second place for the contract to drift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Registration {
    /// The registered pattern, which for this table is also the path it matches exactly.
    pub path: &'static str,
    /// Line of the `mux.HandleFunc` call in `server.go`, so a reviewer can open the registration.
    pub line: u32,
    /// Whether `corsMiddleware` wraps the handler. Five routes skip it: the `"/"` catch-all and the
    /// four WebSocket/blob routes, which is a CORS and security-header fact, not a routing one.
    pub cors: bool,
    /// The guard chain, empty when the handler is registered bare.
    pub guards: &'static str,
    /// Terminal handler expression (`api.HandleLogin`), or `closure` where `setupRoutes` writes the
    /// handler inline — the shape of the six `/api` routes whose sub-path parsing exists only in that
    /// literal.
    pub handler: &'static str,
}

impl Registration {
    /// A subtree pattern: it matches its own path *and* everything below it.
    pub fn is_subtree(&self) -> bool {
        self.path.ends_with('/')
    }
}

/// Every route `setupRoutes` registers, sorted by pattern.
///
/// The first entry is the `"/"` static catch-all (`server.go:614`), which [`Frontend::Absent`]
/// drops; the `route_table` test in `tests/http_contract.rs` asserts that ordering and every other
/// column against `tests/route_table.csv`.
pub const REGISTRATIONS: &[Registration] = &[
    Registration { path: "/", line: 614, cors: false, guards: "", handler: "closure" },
    Registration { path: "/api/2fa/disable", line: 146, cors: true, guards: "AdminSessionMiddleware", handler: "api.Handle2FADisable" },
    Registration { path: "/api/2fa/enable", line: 145, cors: true, guards: "AdminSessionMiddleware", handler: "api.Handle2FAEnable" },
    Registration { path: "/api/2fa/regenerate-backup-codes", line: 147, cors: true, guards: "AdminSessionMiddleware", handler: "api.Handle2FARegenerateBackupCodes" },
    Registration { path: "/api/2fa/setup", line: 144, cors: true, guards: "AdminSessionMiddleware", handler: "api.Handle2FASetup" },
    Registration { path: "/api/2fa/status", line: 143, cors: true, guards: "AdminSessionMiddleware", handler: "api.Handle2FAStatus" },
    Registration { path: "/api/access-policy", line: 132, cors: true, guards: "AdminMiddleware", handler: "api.HandlePanelAccessPolicy" },
    Registration { path: "/api/admin-path", line: 134, cors: true, guards: "AuthMiddleware", handler: "api.HandleAdminPathSettings" },
    Registration { path: "/api/admins", line: 236, cors: true, guards: "AuthMiddleware", handler: "api.HandleAdmins" },
    Registration { path: "/api/admins/", line: 237, cors: true, guards: "AuthMiddleware", handler: "api.HandleAdminItem" },
    Registration { path: "/api/agent/abuse/block", line: 464, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentAbuseBlock" },
    Registration { path: "/api/agent/abuse/unblock", line: 465, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentAbuseUnblock" },
    Registration { path: "/api/agent/action", line: 413, cors: true, guards: "AgentTokenMiddleware", handler: "api.AgentContainerActionFromQuery" },
    Registration { path: "/api/agent/autostart-policy", line: 446, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentAutoStartPolicy" },
    Registration { path: "/api/agent/containers", line: 411, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentContainers" },
    Registration { path: "/api/agent/containers/", line: 412, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentContainerAction" },
    Registration { path: "/api/agent/disks", line: 448, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleDisks" },
    Registration { path: "/api/agent/disks/", line: 449, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleDiskSubRoutes" },
    Registration { path: "/api/agent/host-report", line: 431, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentHostReport" },
    Registration { path: "/api/agent/images", line: 416, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentImages" },
    Registration { path: "/api/agent/images/availability", line: 455, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentImageAvailability" },
    Registration { path: "/api/agent/images/delete", line: 457, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentImageDelete" },
    Registration { path: "/api/agent/images/download", line: 456, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentImageDownload" },
    Registration { path: "/api/agent/images/sync", line: 417, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentImageSync" },
    Registration { path: "/api/agent/imds-settings", line: 458, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentIMDSSettings" },
    Registration { path: "/api/agent/lb/status", line: 424, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentLBStatus" },
    Registration { path: "/api/agent/lb/sync", line: 423, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentLBSync" },
    Registration { path: "/api/agent/migrate/cleanup", line: 429, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentMigrateCleanup" },
    Registration { path: "/api/agent/migrate/finalize", line: 428, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentMigrateFinalize" },
    Registration { path: "/api/agent/migrate/key", line: 426, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentMigrateKey" },
    Registration { path: "/api/agent/migrate/prepare", line: 427, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentMigratePrepare" },
    Registration { path: "/api/agent/network-pool", line: 435, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleRouting" },
    Registration { path: "/api/agent/network-pool/ensure", line: 439, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentNetworkPoolEnsure" },
    Registration { path: "/api/agent/network-status", line: 421, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentNetworkStatus" },
    Registration { path: "/api/agent/node-backup", line: 418, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentNodeBackup" },
    Registration { path: "/api/agent/ovn-preflight", line: 470, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentOVNPreflight" },
    Registration { path: "/api/agent/ovn/external", line: 472, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentOVNExternal" },
    Registration { path: "/api/agent/pairing-key", line: 477, cors: true, guards: "AdminMiddleware", handler: "api.HandleAgentPairingKey" },
    Registration { path: "/api/agent/register", line: 478, cors: true, guards: "OptionalAuthMiddleware", handler: "api.HandleAgentRegister" },
    Registration { path: "/api/agent/restart", line: 479, cors: true, guards: "AdminMiddleware", handler: "api.HandleAgentRestart" },
    Registration { path: "/api/agent/secgroup/apply", line: 461, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentSecGroupApply" },
    Registration { path: "/api/agent/self-update", line: 453, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentSelfUpdate" },
    Registration { path: "/api/agent/ssh-ticket", line: 450, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentSSHTicket" },
    Registration { path: "/api/agent/status", line: 476, cors: true, guards: "AdminMiddleware", handler: "api.HandleAgentStatus" },
    Registration { path: "/api/agent/storage", line: 443, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleStorage" },
    Registration { path: "/api/agent/storage/summary", line: 444, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentStorageSummary" },
    Registration { path: "/api/agent/tasks/", line: 415, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentTaskStatus" },
    Registration { path: "/api/agent/vnc-ticket", line: 451, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentVNCTicket" },
    Registration { path: "/api/agent/vpc/bridge", line: 468, cors: true, guards: "AgentTokenMiddleware", handler: "api.HandleAgentVPCBridge" },
    Registration { path: "/api/api-keys", line: 233, cors: true, guards: "AdminMiddleware", handler: "api.HandleApiKeys" },
    Registration { path: "/api/api-keys/", line: 234, cors: true, guards: "AdminMiddleware", handler: "api.HandleApiKeyDelete" },
    Registration { path: "/api/audit-logs", line: 217, cors: true, guards: "AdminMiddleware", handler: "api.HandleAuditLogs" },
    Registration { path: "/api/audit-logs/export", line: 251, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandleAuditLogExport" },
    Registration { path: "/api/audit/settings", line: 252, cors: true, guards: "AdminMiddleware", handler: "api.HandleAuditSettings" },
    Registration { path: "/api/backup", line: 257, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupCreate" },
    Registration { path: "/api/backup-encryption", line: 186, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupEncryptionSettings" },
    Registration { path: "/api/backup-plans", line: 194, cors: true, guards: "AuthMiddleware", handler: "api.HandleBackupPlans" },
    Registration { path: "/api/backup-plans/", line: 195, cors: true, guards: "AuthMiddleware", handler: "api.HandleBackupPlanSubRoutes" },
    Registration { path: "/api/backup/download", line: 259, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupDownload" },
    Registration { path: "/api/backup/list", line: 258, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupList" },
    Registration { path: "/api/backup/remote-settings", line: 263, cors: true, guards: "AdminMiddleware", handler: "api.HandleRemoteBackupSettings" },
    Registration { path: "/api/backup/remote-test", line: 264, cors: true, guards: "AdminMiddleware", handler: "api.HandleRemoteBackupTest" },
    Registration { path: "/api/backup/restore", line: 260, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupRestore" },
    Registration { path: "/api/backup/settings", line: 255, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupSettings" },
    Registration { path: "/api/batch-action", line: 198, cors: true, guards: "AdminMiddleware", handler: "api.HandleBatchAction" },
    Registration { path: "/api/batch-create", line: 196, cors: true, guards: "AdminMiddleware", handler: "api.HandleBatchCreate" },
    Registration { path: "/api/batch-create/preflight", line: 197, cors: true, guards: "AdminMiddleware", handler: "api.HandleBatchCreatePreflight" },
    Registration { path: "/api/billing/collect", line: 391, cors: true, guards: "AdminMiddleware", handler: "api.HandleBillingCollect" },
    Registration { path: "/api/billing/invoices", line: 392, cors: true, guards: "AdminMiddleware", handler: "api.HandleBillingInvoices" },
    Registration { path: "/api/billing/rate-card", line: 388, cors: true, guards: "AdminMiddleware", handler: "api.HandleBillingRateCard" },
    Registration { path: "/api/billing/reconcile", line: 393, cors: true, guards: "AdminMiddleware", handler: "api.HandleBillingReconcile" },
    Registration { path: "/api/billing/summary", line: 389, cors: true, guards: "AdminMiddleware", handler: "api.HandleBillingSummary" },
    Registration { path: "/api/billing/usage", line: 390, cors: true, guards: "AdminMiddleware", handler: "api.HandleBillingUsage" },
    Registration { path: "/api/brand", line: 123, cors: true, guards: "", handler: "api.HandleBrand" },
    Registration { path: "/api/cells", line: 354, cors: true, guards: "AdminMiddleware", handler: "api.HandleCells" },
    Registration { path: "/api/cells/", line: 355, cors: true, guards: "AdminMiddleware", handler: "closure" },
    Registration { path: "/api/change-password", line: 127, cors: true, guards: "AdminSessionMiddleware", handler: "api.HandleAdminPasswordChange" },
    Registration { path: "/api/change-username", line: 128, cors: true, guards: "AdminSessionMiddleware", handler: "api.HandleAdminUsernameChange" },
    Registration { path: "/api/check-auth", line: 124, cors: true, guards: "AuthMiddleware", handler: "api.HandleCheckAuth" },
    Registration { path: "/api/check-update", line: 597, cors: true, guards: "AdminMiddleware", handler: "api.HandleCheckUpdate" },
    Registration { path: "/api/clusters", line: 345, cors: true, guards: "AdminMiddleware", handler: "api.HandleClusters" },
    Registration { path: "/api/clusters/", line: 346, cors: true, guards: "AdminMiddleware", handler: "closure" },
    Registration { path: "/api/console", line: 228, cors: false, guards: "", handler: "api.HandleWebConsole" },
    Registration { path: "/api/containers", line: 148, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleContainers" },
    Registration { path: "/api/containers/", line: 151, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleSingleContainer" },
    Registration { path: "/api/containers/list", line: 149, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleContainerListAlias" },
    Registration { path: "/api/containers/rescue", line: 402, cors: true, guards: "AdminMiddleware", handler: "api.HandleContainerRescue" },
    Registration { path: "/api/containers/usage-batch", line: 150, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleContainersUsageBatch" },
    Registration { path: "/api/custom-image-blob/", line: 399, cors: false, guards: "", handler: "api.HandleCustomImageBlob" },
    Registration { path: "/api/custom-images/upload", line: 398, cors: true, guards: "AdminMiddleware", handler: "api.HandleCustomImageUpload" },
    Registration { path: "/api/dashboard", line: 160, cors: true, guards: "AdminMiddleware", handler: "api.HandleDashboard" },
    Registration { path: "/api/disks", line: 177, cors: true, guards: "AdminMiddleware", handler: "api.HandleDisks" },
    Registration { path: "/api/disks/", line: 178, cors: true, guards: "AdminMiddleware", handler: "api.HandleDiskSubRoutes" },
    Registration { path: "/api/feature-flags", line: 370, cors: true, guards: "AuthMiddleware", handler: "api.HandleFeatureFlags" },
    Registration { path: "/api/health", line: 296, cors: true, guards: "", handler: "api.HandleHealth" },
    Registration { path: "/api/health/detail", line: 297, cors: true, guards: "AdminMiddleware", handler: "api.HandleHealthDetail" },
    Registration { path: "/api/host-history", line: 166, cors: true, guards: "AdminMiddleware", handler: "api.HandleHostHistory" },
    Registration { path: "/api/host-info", line: 165, cors: true, guards: "AdminMiddleware", handler: "api.HandleHostInfo" },
    Registration { path: "/api/host-report", line: 168, cors: true, guards: "AdminMiddleware", handler: "api.HandleHostReport" },
    Registration { path: "/api/images", line: 153, cors: true, guards: "AdminMiddleware", handler: "api.HandleImages" },
    Registration { path: "/api/images/cancel", line: 156, cors: true, guards: "AdminMiddleware", handler: "api.HandleImageCancel" },
    Registration { path: "/api/images/custom", line: 154, cors: true, guards: "AdminMiddleware", handler: "api.HandleCustomKVMImages" },
    Registration { path: "/api/images/delete", line: 157, cors: true, guards: "AdminMiddleware", handler: "api.HandleImageDelete" },
    Registration { path: "/api/images/download", line: 155, cors: true, guards: "AdminMiddleware", handler: "api.HandleImageDownload" },
    Registration { path: "/api/images/enabled", line: 159, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleEnabledImages" },
    Registration { path: "/api/images/toggle", line: 158, cors: true, guards: "AdminMiddleware", handler: "api.HandleImageToggle" },
    Registration { path: "/api/imds-settings", line: 187, cors: true, guards: "AdminMiddleware", handler: "api.HandleIMDSSettings" },
    Registration { path: "/api/instance-backup/settings", line: 256, cors: true, guards: "AdminMiddleware", handler: "api.HandleInstanceBackupSettings" },
    Registration { path: "/api/integrations/whmcs", line: 267, cors: true, guards: "AdminMiddleware", handler: "api.HandleWHMCSModule" },
    Registration { path: "/api/integrations/whmcs/download", line: 268, cors: true, guards: "AdminMiddleware", handler: "api.HandleWHMCSDownload" },
    Registration { path: "/api/ip-groups", line: 373, cors: true, guards: "AdminMiddleware", handler: "api.HandleIPGroups" },
    Registration { path: "/api/ip-groups/", line: 374, cors: true, guards: "AdminMiddleware", handler: "api.HandleIPGroupSubRoutes" },
    Registration { path: "/api/ipam/groups", line: 379, cors: true, guards: "AdminMiddleware", handler: "api.HandleIPAMGroups" },
    Registration { path: "/api/ipam/groups/", line: 380, cors: true, guards: "AdminMiddleware", handler: "api.HandleIPAMGroupSub" },
    Registration { path: "/api/ipam/segments", line: 377, cors: true, guards: "AdminMiddleware", handler: "api.HandleIPAMSegments" },
    Registration { path: "/api/ipam/segments/", line: 378, cors: true, guards: "AdminMiddleware", handler: "api.HandleIPAMSegmentSub" },
    Registration { path: "/api/ipv6/status", line: 179, cors: true, guards: "AdminMiddleware", handler: "api.HandleIPv6Status" },
    Registration { path: "/api/isos", line: 395, cors: true, guards: "AdminMiddleware", handler: "api.HandleISOs" },
    Registration { path: "/api/isos/", line: 400, cors: true, guards: "AdminMiddleware", handler: "api.HandleISOItem" },
    Registration { path: "/api/isos/attach", line: 401, cors: true, guards: "AdminMiddleware", handler: "api.HandleContainerISOAction" },
    Registration { path: "/api/isos/upload", line: 396, cors: true, guards: "AdminMiddleware", handler: "api.HandleISOUpload" },
    Registration { path: "/api/kms/decrypt", line: 192, cors: true, guards: "AdminMiddleware", handler: "api.HandleKMSDecrypt" },
    Registration { path: "/api/kms/encrypt", line: 191, cors: true, guards: "AdminMiddleware", handler: "api.HandleKMSEncrypt" },
    Registration { path: "/api/kms/generate-data-key", line: 193, cors: true, guards: "AdminMiddleware", handler: "api.HandleKMSGenerateDataKey" },
    Registration { path: "/api/kms/keys", line: 189, cors: true, guards: "AdminMiddleware", handler: "api.HandleKMSKeys" },
    Registration { path: "/api/kms/keys/", line: 190, cors: true, guards: "AdminMiddleware", handler: "api.HandleKMSKeySub" },
    Registration { path: "/api/language", line: 119, cors: true, guards: "", handler: "api.HandleLanguage" },
    Registration { path: "/api/load-balancers", line: 242, cors: true, guards: "AdminMiddleware", handler: "api.HandleLoadBalancers" },
    Registration { path: "/api/load-balancers/", line: 243, cors: true, guards: "AdminMiddleware", handler: "api.HandleLoadBalancerItem" },
    Registration { path: "/api/login", line: 118, cors: true, guards: "", handler: "api.HandleLogin" },
    Registration { path: "/api/login-footer", line: 121, cors: true, guards: "", handler: "api.HandleLoginFooter" },
    Registration { path: "/api/login-logs", line: 129, cors: true, guards: "AdminMiddleware", handler: "api.HandleLoginLogs" },
    Registration { path: "/api/login/captcha/challenge", line: 138, cors: true, guards: "", handler: "api.HandleLoginCaptchaChallenge" },
    Registration { path: "/api/logout", line: 126, cors: true, guards: "", handler: "api.HandleLogout" },
    Registration { path: "/api/metrics", line: 299, cors: true, guards: "AdminMiddleware", handler: "api.HandleMetrics" },
    Registration { path: "/api/metrics/retention", line: 366, cors: true, guards: "AdminMiddleware", handler: "api.HandleMetricRetentionSettings" },
    Registration { path: "/api/migrate/import", line: 244, cors: true, guards: "AdminMiddleware", handler: "api.HandleMigrateImport" },
    Registration { path: "/api/migration-orchestrator", line: 247, cors: true, guards: "AdminMiddleware", handler: "api.HandleMigrationOrchestrator" },
    Registration { path: "/api/migration-orchestrator/", line: 248, cors: true, guards: "AdminMiddleware", handler: "api.HandleMigrationOrchestrator" },
    Registration { path: "/api/monitoring/containers", line: 167, cors: true, guards: "AdminMiddleware", handler: "api.HandleContainerMonitoring" },
    Registration { path: "/api/node-groups", line: 336, cors: true, guards: "AdminMiddleware", handler: "api.HandleNodeGroups" },
    Registration { path: "/api/node-groups/", line: 337, cors: true, guards: "AdminMiddleware", handler: "closure" },
    Registration { path: "/api/nodes", line: 332, cors: true, guards: "AdminMiddleware", handler: "api.HandleNodes" },
    Registration { path: "/api/nodes/", line: 335, cors: true, guards: "", handler: "api.HandleNodeSubRoutes" },
    Registration { path: "/api/nodes/binary", line: 363, cors: true, guards: "", handler: "api.HandleNodeBinary" },
    Registration { path: "/api/nodes/schedule", line: 334, cors: true, guards: "AdminMiddleware", handler: "api.HandleNodeSchedule" },
    Registration { path: "/api/notifications", line: 224, cors: true, guards: "AdminMiddleware", handler: "api.HandleNotificationSettings" },
    Registration { path: "/api/notifications/test", line: 225, cors: true, guards: "AdminMiddleware", handler: "api.HandleNotificationTest" },
    Registration { path: "/api/openapi.json", line: 302, cors: true, guards: "", handler: "api.HandleOpenAPI" },
    Registration { path: "/api/overcommit/settings", line: 367, cors: true, guards: "AdminMiddleware", handler: "api.HandleOvercommitSettings" },
    Registration { path: "/api/ovn-preflight", line: 162, cors: true, guards: "AdminMiddleware", handler: "api.HandleOVNPreflight" },
    Registration { path: "/api/ovn/external", line: 163, cors: true, guards: "AdminMiddleware", handler: "api.HandleOVNExternalSettings" },
    Registration { path: "/api/ovn/health", line: 164, cors: true, guards: "AdminMiddleware", handler: "api.HandleOVNHealth" },
    Registration { path: "/api/panel-domain", line: 136, cors: true, guards: "AdminMiddleware", handler: "api.HandlePanelDomainSettings" },
    Registration { path: "/api/placement-groups", line: 240, cors: true, guards: "AdminMiddleware", handler: "api.HandlePlacementGroups" },
    Registration { path: "/api/placement-groups/", line: 241, cors: true, guards: "AdminMiddleware", handler: "api.HandlePlacementGroupItem" },
    Registration { path: "/api/policies", line: 238, cors: true, guards: "AdminMiddleware", handler: "api.HandlePolicies" },
    Registration { path: "/api/policies/", line: 239, cors: true, guards: "AdminMiddleware", handler: "api.HandlePolicyItem" },
    Registration { path: "/api/rate-limit/settings", line: 303, cors: true, guards: "AdminMiddleware", handler: "api.HandleRateLimitSettings" },
    Registration { path: "/api/ready", line: 298, cors: true, guards: "", handler: "api.HandleReady" },
    Registration { path: "/api/recipes", line: 279, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleRecipes" },
    Registration { path: "/api/recipes/", line: 280, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleRecipeItem" },
    Registration { path: "/api/recycle-bin", line: 405, cors: true, guards: "AuthMiddleware", handler: "api.HandleRecycleBin" },
    Registration { path: "/api/recycle-bin/settings", line: 408, cors: true, guards: "AdminMiddleware", handler: "api.HandleRecycleBinSettings" },
    Registration { path: "/api/regions", line: 371, cors: true, guards: "AdminMiddleware", handler: "api.HandleRegions" },
    Registration { path: "/api/regions/", line: 372, cors: true, guards: "AdminMiddleware", handler: "api.HandleRegionItem" },
    Registration { path: "/api/resource-packages", line: 308, cors: true, guards: "AdminMiddleware", handler: "api.HandleResourcePackages" },
    Registration { path: "/api/resource-packages/", line: 309, cors: true, guards: "AdminMiddleware", handler: "api.HandleResourcePackageItem" },
    Registration { path: "/api/routing", line: 171, cors: true, guards: "AdminMiddleware", handler: "api.HandleRouting" },
    Registration { path: "/api/routing/ipv4-scan", line: 170, cors: true, guards: "AdminMiddleware", handler: "api.HandleRoutingIPv4Scan" },
    Registration { path: "/api/security-group-enforcement", line: 285, cors: true, guards: "AuthMiddleware", handler: "api.HandleSecGroupEnforcement" },
    Registration { path: "/api/security-groups", line: 283, cors: true, guards: "AuthMiddleware", handler: "api.HandleSecGroups" },
    Registration { path: "/api/security-groups/", line: 286, cors: true, guards: "AuthMiddleware", handler: "closure" },
    Registration { path: "/api/security/abuse-summary", line: 222, cors: true, guards: "AdminMiddleware", handler: "api.HandleAbuseSummary" },
    Registration { path: "/api/security/alerts", line: 218, cors: true, guards: "AdminMiddleware", handler: "api.HandleSecurityAlerts" },
    Registration { path: "/api/security/check", line: 219, cors: true, guards: "AdminMiddleware", handler: "api.HandleSecurityCheck" },
    Registration { path: "/api/security/logs", line: 220, cors: true, guards: "AdminMiddleware", handler: "api.HandleSecurityLogs" },
    Registration { path: "/api/security/settings", line: 223, cors: true, guards: "AdminMiddleware", handler: "api.HandleSecuritySettings" },
    Registration { path: "/api/security/summary", line: 221, cors: true, guards: "AdminMiddleware", handler: "api.HandleContainerSecuritySummary" },
    Registration { path: "/api/snapshots", line: 169, cors: true, guards: "AdminMiddleware", handler: "api.HandleSnapshots" },
    Registration { path: "/api/ssh", line: 227, cors: false, guards: "", handler: "api.HandleWebSSH" },
    Registration { path: "/api/ssh-keys", line: 271, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleSSHKeys" },
    Registration { path: "/api/ssh-keys/", line: 272, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleSSHKeyItem" },
    Registration { path: "/api/ssh-ticket", line: 226, cors: true, guards: "AuthMiddleware", handler: "api.HandleWebSSHTicket" },
    Registration { path: "/api/ssl", line: 130, cors: true, guards: "AdminMiddleware", handler: "api.HandleSSLSettings" },
    Registration { path: "/api/storage", line: 172, cors: true, guards: "AdminMiddleware", handler: "api.HandleStorage" },
    Registration { path: "/api/storage/overview", line: 175, cors: true, guards: "AdminMiddleware", handler: "api.HandleStorageOverview" },
    Registration { path: "/api/storage/summary", line: 174, cors: true, guards: "AdminMiddleware", handler: "api.HandleStorageSummary" },
    Registration { path: "/api/sub-user/access", line: 201, cors: true, guards: "", handler: "api.HandleSubUserAccessCode" },
    Registration { path: "/api/sub-user/api-keys", line: 213, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserAPIKeys" },
    Registration { path: "/api/sub-user/api-keys/", line: 214, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserAPIKeyDelete" },
    Registration { path: "/api/sub-user/change-password", line: 202, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserChangePassword" },
    Registration { path: "/api/sub-user/create", line: 199, cors: true, guards: "AdminMiddleware", handler: "api.HandleSubUserCreate" },
    Registration { path: "/api/sub-user/login", line: 200, cors: true, guards: "", handler: "api.HandleSubUserLogin" },
    Registration { path: "/api/sub-user/profile", line: 203, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserProfile" },
    Registration { path: "/api/sub-user/rotate-access-code-password", line: 205, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserSelfRotateAccessCodePassword" },
    Registration { path: "/api/sub-user/rotate-password", line: 204, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserSelfRotatePassword" },
    Registration { path: "/api/sub-user/totp/disable", line: 210, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserTOTPDisable" },
    Registration { path: "/api/sub-user/totp/enable", line: 209, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserTOTPEnable" },
    Registration { path: "/api/sub-user/totp/regenerate-backup-codes", line: 211, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserTOTPRegenerateBackupCodes" },
    Registration { path: "/api/sub-user/totp/setup", line: 208, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserTOTPSetup" },
    Registration { path: "/api/sub-user/totp/status", line: 207, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserTOTPStatus" },
    Registration { path: "/api/sub-users", line: 215, cors: true, guards: "AdminMiddleware", handler: "api.HandleSubUserList" },
    Registration { path: "/api/sub-users/", line: 216, cors: true, guards: "AdminMiddleware", handler: "api.HandleSubUserAction" },
    Registration { path: "/api/task-queue/settings", line: 185, cors: true, guards: "AdminMiddleware", handler: "api.HandleTaskQueueSettings" },
    Registration { path: "/api/tasks", line: 180, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleTasks" },
    Registration { path: "/api/tasks/", line: 184, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleTaskSubRoutes" },
    Registration { path: "/api/tasks/compat", line: 183, cors: true, guards: "AuthMiddleware", handler: "api.HandleTaskCompat" },
    Registration { path: "/api/tasks/history", line: 181, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleTaskHistory" },
    Registration { path: "/api/tasks/stats", line: 182, cors: true, guards: "AuthMiddleware", handler: "api.HandleTaskStats" },
    Registration { path: "/api/templates", line: 152, cors: true, guards: "AuthMiddleware", handler: "api.HandleTemplates" },
    Registration { path: "/api/tenants", line: 306, cors: true, guards: "AdminMiddleware", handler: "api.HandleTenants" },
    Registration { path: "/api/tenants/", line: 307, cors: true, guards: "AdminMiddleware", handler: "api.HandleTenantItem" },
    Registration { path: "/api/traffic-ranking", line: 161, cors: true, guards: "AdminMiddleware", handler: "api.HandleTrafficRanking" },
    Registration { path: "/api/turnstile/config", line: 139, cors: true, guards: "", handler: "api.HandleTurnstileConfig" },
    Registration { path: "/api/turnstile/settings", line: 140, cors: true, guards: "AdminMiddleware", handler: "api.HandleTurnstileSettings" },
    Registration { path: "/api/turnstile/verify", line: 141, cors: true, guards: "AdminMiddleware", handler: "api.HandleTurnstileVerify" },
    Registration { path: "/api/update", line: 601, cors: true, guards: "AdminMiddleware", handler: "api.HandlePanelUpdate" },
    Registration { path: "/api/update-source", line: 608, cors: true, guards: "AdminMiddleware", handler: "api.HandleUpdateSource" },
    Registration { path: "/api/update/releases", line: 604, cors: true, guards: "AdminMiddleware", handler: "api.HandleUpdateReleases" },
    Registration { path: "/api/v1/access-policy", line: 535, cors: true, guards: "AdminMiddleware", handler: "api.HandlePanelAccessPolicy" },
    Registration { path: "/api/v1/admin-path", line: 536, cors: true, guards: "AuthMiddleware", handler: "api.HandleAdminPathSettings" },
    Registration { path: "/api/v1/admins", line: 549, cors: true, guards: "AuthMiddleware", handler: "api.HandleAdmins" },
    Registration { path: "/api/v1/admins/", line: 550, cors: true, guards: "AuthMiddleware", handler: "api.HandleAdminItem" },
    Registration { path: "/api/v1/api-keys", line: 547, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandleApiKeys" },
    Registration { path: "/api/v1/api-keys/", line: 548, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandleApiKeyDelete" },
    Registration { path: "/api/v1/audit-logs", line: 531, cors: true, guards: "AuthMiddleware", handler: "api.HandleAuditLogs" },
    Registration { path: "/api/v1/audit-logs/export", line: 312, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandleAuditLogExport" },
    Registration { path: "/api/v1/audit/settings", line: 313, cors: true, guards: "AdminMiddleware", handler: "api.HandleAuditSettings" },
    Registration { path: "/api/v1/backup", line: 316, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupCreate" },
    Registration { path: "/api/v1/backup-plans", line: 514, cors: true, guards: "AuthMiddleware", handler: "api.HandleBackupPlans" },
    Registration { path: "/api/v1/backup-plans/", line: 515, cors: true, guards: "AuthMiddleware", handler: "api.HandleBackupPlanSubRoutes" },
    Registration { path: "/api/v1/backup/download", line: 318, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupDownload" },
    Registration { path: "/api/v1/backup/list", line: 317, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupList" },
    Registration { path: "/api/v1/backup/remote-settings", line: 320, cors: true, guards: "AdminMiddleware", handler: "api.HandleRemoteBackupSettings" },
    Registration { path: "/api/v1/backup/remote-test", line: 321, cors: true, guards: "AdminMiddleware", handler: "api.HandleRemoteBackupTest" },
    Registration { path: "/api/v1/backup/restore", line: 319, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupRestore" },
    Registration { path: "/api/v1/backup/settings", line: 314, cors: true, guards: "AdminMiddleware", handler: "api.HandleBackupSettings" },
    Registration { path: "/api/v1/batch-action", line: 518, cors: true, guards: "AuthMiddleware", handler: "api.HandleBatchAction" },
    Registration { path: "/api/v1/batch-create", line: 516, cors: true, guards: "AuthMiddleware", handler: "api.HandleBatchCreate" },
    Registration { path: "/api/v1/batch-create/preflight", line: 517, cors: true, guards: "AuthMiddleware", handler: "api.HandleBatchCreatePreflight" },
    Registration { path: "/api/v1/billing/me", line: 394, cors: true, guards: "AuthMiddleware", handler: "api.HandleTenantBilling" },
    Registration { path: "/api/v1/check-update", line: 598, cors: true, guards: "AdminMiddleware", handler: "api.HandleCheckUpdate" },
    Registration { path: "/api/v1/containers", line: 488, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleContainers" },
    Registration { path: "/api/v1/containers/", line: 490, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleSingleContainer" },
    Registration { path: "/api/v1/containers/list", line: 489, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleContainerListAlias" },
    Registration { path: "/api/v1/dashboard", line: 482, cors: true, guards: "AuthMiddleware", handler: "api.HandleDashboard" },
    Registration { path: "/api/v1/ddns", line: 527, cors: true, guards: "AdminMiddleware", handler: "api.HandleDDNSSettings" },
    Registration { path: "/api/v1/ddns/test", line: 528, cors: true, guards: "AdminMiddleware", handler: "api.HandleDDNSTest" },
    Registration { path: "/api/v1/health", line: 322, cors: true, guards: "", handler: "api.HandleHealth" },
    Registration { path: "/api/v1/health/detail", line: 323, cors: true, guards: "AdminMiddleware", handler: "api.HandleHealthDetail" },
    Registration { path: "/api/v1/host-history", line: 500, cors: true, guards: "AuthMiddleware", handler: "api.HandleHostHistory" },
    Registration { path: "/api/v1/host-info", line: 499, cors: true, guards: "AuthMiddleware", handler: "api.HandleHostInfo" },
    Registration { path: "/api/v1/host-report", line: 502, cors: true, guards: "AuthMiddleware", handler: "api.HandleHostReport" },
    Registration { path: "/api/v1/images", line: 492, cors: true, guards: "AuthMiddleware", handler: "api.HandleImages" },
    Registration { path: "/api/v1/images/cancel", line: 495, cors: true, guards: "AuthMiddleware", handler: "api.HandleImageCancel" },
    Registration { path: "/api/v1/images/custom", line: 493, cors: true, guards: "AuthMiddleware", handler: "api.HandleCustomKVMImages" },
    Registration { path: "/api/v1/images/delete", line: 496, cors: true, guards: "AuthMiddleware", handler: "api.HandleImageDelete" },
    Registration { path: "/api/v1/images/download", line: 494, cors: true, guards: "AuthMiddleware", handler: "api.HandleImageDownload" },
    Registration { path: "/api/v1/images/enabled", line: 498, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleEnabledImages" },
    Registration { path: "/api/v1/images/toggle", line: 497, cors: true, guards: "AuthMiddleware", handler: "api.HandleImageToggle" },
    Registration { path: "/api/v1/instance-backup/settings", line: 315, cors: true, guards: "AdminMiddleware", handler: "api.HandleInstanceBackupSettings" },
    Registration { path: "/api/v1/integrations/whmcs", line: 571, cors: true, guards: "AdminMiddleware", handler: "api.HandleWHMCSModule" },
    Registration { path: "/api/v1/integrations/whmcs/download", line: 572, cors: true, guards: "AdminMiddleware", handler: "api.HandleWHMCSDownload" },
    Registration { path: "/api/v1/ipv6/status", line: 507, cors: true, guards: "AuthMiddleware", handler: "api.HandleIPv6Status" },
    Registration { path: "/api/v1/language", line: 487, cors: true, guards: "", handler: "api.HandleLanguage" },
    Registration { path: "/api/v1/load-balancers", line: 555, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandleLoadBalancers" },
    Registration { path: "/api/v1/load-balancers/", line: 556, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandleLoadBalancerItem" },
    Registration { path: "/api/v1/login-logs", line: 532, cors: true, guards: "AuthMiddleware", handler: "api.HandleLoginLogs" },
    Registration { path: "/api/v1/metrics", line: 325, cors: true, guards: "AdminMiddleware", handler: "api.HandleMetrics" },
    Registration { path: "/api/v1/migrate/import", line: 557, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandleMigrateImport" },
    Registration { path: "/api/v1/monitoring/containers", line: 501, cors: true, guards: "AuthMiddleware>ScopeMiddleware(\"container:read\")", handler: "api.HandleContainerMonitoring" },
    Registration { path: "/api/v1/notifications", line: 543, cors: true, guards: "AuthMiddleware", handler: "api.HandleNotificationSettings" },
    Registration { path: "/api/v1/notifications/test", line: 544, cors: true, guards: "AuthMiddleware", handler: "api.HandleNotificationTest" },
    Registration { path: "/api/v1/openapi.json", line: 326, cors: true, guards: "", handler: "api.HandleOpenAPI" },
    Registration { path: "/api/v1/ovn-preflight", line: 484, cors: true, guards: "AdminMiddleware", handler: "api.HandleOVNPreflight" },
    Registration { path: "/api/v1/ovn/external", line: 485, cors: true, guards: "AdminMiddleware", handler: "api.HandleOVNExternalSettings" },
    Registration { path: "/api/v1/ovn/health", line: 486, cors: true, guards: "AdminMiddleware", handler: "api.HandleOVNHealth" },
    Registration { path: "/api/v1/placement-groups", line: 553, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandlePlacementGroups" },
    Registration { path: "/api/v1/placement-groups/", line: 554, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandlePlacementGroupItem" },
    Registration { path: "/api/v1/policies", line: 551, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandlePolicies" },
    Registration { path: "/api/v1/policies/", line: 552, cors: true, guards: "AuthMiddleware>AdminMiddleware", handler: "api.HandlePolicyItem" },
    Registration { path: "/api/v1/rate-limit/settings", line: 327, cors: true, guards: "AdminMiddleware", handler: "api.HandleRateLimitSettings" },
    Registration { path: "/api/v1/ready", line: 324, cors: true, guards: "", handler: "api.HandleReady" },
    Registration { path: "/api/v1/recipes", line: 575, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleRecipes" },
    Registration { path: "/api/v1/recipes/", line: 576, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleRecipeItem" },
    Registration { path: "/api/v1/recycle-bin", line: 404, cors: true, guards: "AuthMiddleware", handler: "api.HandleRecycleBin" },
    Registration { path: "/api/v1/recycle-bin/settings", line: 407, cors: true, guards: "AdminMiddleware", handler: "api.HandleRecycleBinSettings" },
    Registration { path: "/api/v1/routing", line: 505, cors: true, guards: "AuthMiddleware", handler: "api.HandleRouting" },
    Registration { path: "/api/v1/routing/ipv4-scan", line: 504, cors: true, guards: "AuthMiddleware", handler: "api.HandleRoutingIPv4Scan" },
    Registration { path: "/api/v1/security-groups", line: 579, cors: true, guards: "AuthMiddleware", handler: "api.HandleSecGroups" },
    Registration { path: "/api/v1/security-groups/", line: 580, cors: true, guards: "AuthMiddleware", handler: "closure" },
    Registration { path: "/api/v1/security/abuse-summary", line: 541, cors: true, guards: "AuthMiddleware>ScopeMiddleware(\"security:read\")", handler: "api.HandleAbuseSummary" },
    Registration { path: "/api/v1/security/alerts", line: 537, cors: true, guards: "AuthMiddleware>ScopeMiddleware(\"security:read\")", handler: "api.HandleSecurityAlerts" },
    Registration { path: "/api/v1/security/check", line: 538, cors: true, guards: "AuthMiddleware>ScopeMiddleware(\"security:check\")", handler: "api.HandleSecurityCheck" },
    Registration { path: "/api/v1/security/logs", line: 539, cors: true, guards: "AuthMiddleware>ScopeMiddleware(\"security:read\")", handler: "api.HandleSecurityLogs" },
    Registration { path: "/api/v1/security/settings", line: 542, cors: true, guards: "AuthMiddleware", handler: "api.HandleSecuritySettings" },
    Registration { path: "/api/v1/security/summary", line: 540, cors: true, guards: "AuthMiddleware>ScopeMiddleware(\"security:read\")", handler: "api.HandleContainerSecuritySummary" },
    Registration { path: "/api/v1/smtp", line: 525, cors: true, guards: "AdminMiddleware", handler: "api.HandleSMTPSettings" },
    Registration { path: "/api/v1/smtp/test", line: 526, cors: true, guards: "AdminMiddleware", handler: "api.HandleSMTPTest" },
    Registration { path: "/api/v1/snapshots", line: 503, cors: true, guards: "AuthMiddleware>ScopeMiddleware(\"snapshot:read\")", handler: "api.HandleSnapshots" },
    Registration { path: "/api/v1/ssh-keys", line: 567, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleSSHKeys" },
    Registration { path: "/api/v1/ssh-keys/", line: 568, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleSSHKeyItem" },
    Registration { path: "/api/v1/ssh-ticket", line: 545, cors: true, guards: "AuthMiddleware", handler: "api.HandleWebSSHTicket" },
    Registration { path: "/api/v1/ssl", line: 533, cors: true, guards: "AdminMiddleware", handler: "api.HandleSSLSettings" },
    Registration { path: "/api/v1/storage", line: 506, cors: true, guards: "AdminMiddleware", handler: "api.HandleStorage" },
    Registration { path: "/api/v1/sub-user/change-password", line: 520, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserChangePassword" },
    Registration { path: "/api/v1/sub-user/create", line: 519, cors: true, guards: "AdminMiddleware", handler: "api.HandleSubUserCreate" },
    Registration { path: "/api/v1/sub-user/profile", line: 521, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserProfile" },
    Registration { path: "/api/v1/sub-user/rotate-access-code-password", line: 523, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserSelfRotateAccessCodePassword" },
    Registration { path: "/api/v1/sub-user/rotate-password", line: 522, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserSelfRotatePassword" },
    Registration { path: "/api/v1/sub-users", line: 529, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserList" },
    Registration { path: "/api/v1/sub-users/", line: 530, cors: true, guards: "AuthMiddleware", handler: "api.HandleSubUserAction" },
    Registration { path: "/api/v1/swap", line: 558, cors: true, guards: "AuthMiddleware", handler: "closure" },
    Registration { path: "/api/v1/task-queue/settings", line: 513, cors: true, guards: "AdminMiddleware", handler: "api.HandleTaskQueueSettings" },
    Registration { path: "/api/v1/tasks", line: 508, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleTasks" },
    Registration { path: "/api/v1/tasks/", line: 512, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleTaskSubRoutes" },
    Registration { path: "/api/v1/tasks/compat", line: 511, cors: true, guards: "AuthMiddleware", handler: "api.HandleTaskCompat" },
    Registration { path: "/api/v1/tasks/history", line: 509, cors: true, guards: "AuthMiddleware>SubUserMiddleware", handler: "api.HandleTaskHistory" },
    Registration { path: "/api/v1/tasks/stats", line: 510, cors: true, guards: "AuthMiddleware", handler: "api.HandleTaskStats" },
    Registration { path: "/api/v1/templates", line: 491, cors: true, guards: "AuthMiddleware", handler: "api.HandleTemplates" },
    Registration { path: "/api/v1/tenants", line: 328, cors: true, guards: "AdminMiddleware", handler: "api.HandleTenants" },
    Registration { path: "/api/v1/tenants/", line: 329, cors: true, guards: "AdminMiddleware", handler: "api.HandleTenantItem" },
    Registration { path: "/api/v1/traffic-ranking", line: 483, cors: true, guards: "AdminMiddleware", handler: "api.HandleTrafficRanking" },
    Registration { path: "/api/v1/update", line: 602, cors: true, guards: "AdminMiddleware", handler: "api.HandlePanelUpdate" },
    Registration { path: "/api/v1/update-source", line: 609, cors: true, guards: "AdminMiddleware", handler: "api.HandleUpdateSource" },
    Registration { path: "/api/v1/update/releases", line: 605, cors: true, guards: "AdminMiddleware", handler: "api.HandleUpdateReleases" },
    Registration { path: "/api/v1/usage", line: 524, cors: true, guards: "AuthMiddleware", handler: "api.HandleUsageExport" },
    Registration { path: "/api/v1/vnc-ticket", line: 546, cors: true, guards: "AuthMiddleware", handler: "api.HandleVNCTicket" },
    Registration { path: "/api/v1/vpcs/tenant", line: 386, cors: true, guards: "AuthMiddleware", handler: "api.HandleTenantVPCs" },
    Registration { path: "/api/v1/webhooks", line: 590, cors: true, guards: "AdminMiddleware", handler: "api.HandleWebhooks" },
    Registration { path: "/api/v1/webhooks/", line: 591, cors: true, guards: "AdminMiddleware", handler: "api.HandleWebhookItem" },
    Registration { path: "/api/v1/webssh-origins", line: 534, cors: true, guards: "AdminMiddleware", handler: "api.HandleWebSSHOriginSettings" },
    Registration { path: "/api/version", line: 594, cors: true, guards: "", handler: "api.HandleVersion" },
    Registration { path: "/api/vnc", line: 230, cors: false, guards: "", handler: "api.HandleVNCProxy" },
    Registration { path: "/api/vnc-ticket", line: 229, cors: true, guards: "AuthMiddleware", handler: "api.HandleVNCTicket" },
    Registration { path: "/api/vpcs", line: 383, cors: true, guards: "AdminMiddleware", handler: "api.HandleVPCs" },
    Registration { path: "/api/vpcs/", line: 384, cors: true, guards: "AdminMiddleware", handler: "api.HandleVPCSub" },
    Registration { path: "/api/webhooks", line: 275, cors: true, guards: "AdminMiddleware", handler: "api.HandleWebhooks" },
    Registration { path: "/api/webhooks/", line: 276, cors: true, guards: "AdminMiddleware", handler: "api.HandleWebhookItem" },
    Registration { path: "/api/webssh-origins", line: 131, cors: true, guards: "AdminMiddleware", handler: "api.HandleWebSSHOriginSettings" },
];

/// Whether the embedded frontend is part of the build, which is what `server.go:612`'s
/// `if webFS != nil` turns into: with it, `"/"` catches everything unmatched; without it, unmatched
/// paths 404. `webFS` is set in `Run()` (`server.go:956`) from `GetEmbeddedFS()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frontend {
    /// `webFS != nil`: the `"/"` catch-all is registered. Corpus column `static=web`.
    Embedded,
    /// `webFS == nil`: it is not. Corpus column `static=nil`.
    Absent,
}

impl Frontend {
    /// The patterns registered in this build.
    pub fn table(self) -> &'static [Registration] {
        match self {
            // `REGISTRATIONS[0]` is the catch-all; the differential test pins that.
            Frontend::Embedded => REGISTRATIONS,
            Frontend::Absent => &REGISTRATIONS[1..],
        }
    }

    /// The registration that would serve `escaped_path`, ignoring the redirect rules. Useful for
    /// finding the guard chain of a path; `None` means the mux would not reach a handler.
    pub fn lookup(self, escaped_path: &str) -> Option<&'static Registration> {
        find_registration(self.table(), escaped_path)
    }

    /// What `(*http.ServeMux).Handler` would do with a request.
    ///
    /// `escaped_path` is `r.URL.EscapedPath()` and `query` is `r.URL.RawQuery` — `None` and
    /// `Some("")` both mean no query, and the difference between them never reaches the wire.
    pub fn find(
        self,
        method: &str,
        escaped_path: &str,
        query: Option<&str>,
    ) -> Match<'static> {
        let table = self.table();

        if method == "CONNECT" {
            // Not canonicalised: matched on the escaped path as it arrived, and the cleaned-path
            // redirect below is skipped entirely. The trailing-slash redirect still applies.
            if let Some(node) = bare_subtree(table, escaped_path) {
                return Match::Redirect {
                    pattern: Some(node.path),
                    location: redirect_location_raw(node.path, query),
                };
            }
            return match find_registration(table, escaped_path) {
                Some(registration) => Match::Route { registration },
                None => Match::NotFound,
            };
        }

        let cleaned = clean_path(escaped_path);

        // Order matters and is upstream's: the bare-subtree redirect is tried before the path is
        // reported as uncleaned, so `//api/agent/tasks` answers with `/api/agent/tasks/` rather than
        // with the cleaned `/api/agent/tasks`.
        if let Some(node) = bare_subtree(table, &cleaned) {
            return Match::Redirect {
                pattern: Some(node.path),
                location: redirect_location_raw(node.path, query),
            };
        }

        let found = find_registration(table, &cleaned);
        if cleaned != escaped_path {
            // `RedirectHandler` receives `url.URL{Path: cleaned, RawQuery: query}.String()`, i.e. the
            // cleaned path re-escaped. The pattern reported alongside it is whatever matches the
            // cleaned path — `None` in an `Absent` build, which the corpus records as an empty cell.
            return Match::Redirect {
                pattern: found.map(|registration| registration.path),
                location: redirect_location(&cleaned, query),
            };
        }

        match found {
            Some(registration) => Match::Route { registration },
            // matchingMethods can only return something if a pattern carried a method, and none does,
            // so the stdlib's 405 branch is unreachable for this table.
            None => Match::NotFound,
        }
    }
}

/// What the mux decides. The two non-`Route` outcomes are the only responses the router itself
/// writes; `Route` means control reaches a handler, which owns its own status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Match<'a> {
    /// Dispatch to a registered handler. Corpus status `route`.
    Route {
        /// The registration whose handler runs.
        registration: &'a Registration,
    },
    /// `RedirectHandler(url, 307)`. Corpus status `307`, `extra` column = `location`.
    Redirect {
        /// The pattern that will match once the redirect is followed, or `None` when even that does
        /// not exist (an `Absent` build asked for `/api/login/..`). Corpus `pattern` column.
        pattern: Option<&'a str>,
        /// The `Location` header value, query included.
        location: String,
    },
    /// `NotFoundHandler()`, empty pattern. Corpus status `404`.
    NotFound,
}

impl Match<'_> {
    /// The status the mux itself writes, or `None` for [`Match::Route`] where the handler decides.
    pub fn status(&self) -> Option<u16> {
        match self {
            Match::Route { .. } => None,
            Match::Redirect { .. } => Some(TEMPORARY_REDIRECT),
            Match::NotFound => Some(NOT_FOUND),
        }
    }
}

/// `StatusTemporaryRedirect`: what Go 1.22+ uses for both mux redirects.
pub const TEMPORARY_REDIRECT: u16 = 307;
/// `StatusNotFound`.
pub const NOT_FOUND: u16 = 404;

/// The longest registered pattern matching `path`, or `None`.
///
/// Longest, because that is what the segment-wise tree ends up doing for a table of literal exact
/// and literal subtree patterns: the scan runs from the end of a table sorted ascending, and a
/// pattern that is a byte-prefix of another always sorts before it. A subtree pattern matches by
/// prefix, an exact pattern only by equality — which is what stops the exact pattern
/// `/api/containers/1` from serving `/api/containers/1x`, the way a naive byte-prefix match for
/// every pattern would.
fn find_registration(table: &'static [Registration], path: &str) -> Option<&'static Registration> {
    table.iter().rev().find(|registration| {
        registration.path == path
            || (registration.is_subtree() && path.starts_with(registration.path))
    })
}

/// The node a `/tree` → `/tree/` redirect would go to, or `None` when no redirect applies.
///
/// Direct port of the condition in `matchOrRedirect`: skip when the path is empty or already ends
/// in `/`, skip when the path matched a pattern exactly (`exactMatch`), then require that appending
/// `/` matches a pattern *exactly* — a prefix match is not enough, because `exactMatch` is
/// re-checked on the second lookup.
fn bare_subtree(table: &'static [Registration], path: &str) -> Option<&'static Registration> {
    if path.is_empty() || path.ends_with('/') {
        return None;
    }
    // exactMatch: a node whose pattern equals the path is an exact match, so no redirect.
    if find_registration(table, path).is_some_and(|matched| matched.path == path) {
        return None;
    }
    table.iter().find(|registration| registration.path == format!("{path}/"))
}

/// `net/http.cleanPath`: root the path, then `path.Clean`, then put the trailing slash back if the
/// input had one and the result is not the root.
pub fn clean_path(p: &str) -> String {
    if p.is_empty() {
        return "/".to_string();
    }
    let rooted = if p.starts_with('/') {
        p.to_string()
    } else {
        format!("/{p}")
    };
    let trailing = rooted.ends_with('/');
    let cleaned = path_clean(&rooted);
    if trailing && cleaned != "/" {
        format!("{cleaned}/")
    } else {
        cleaned
    }
}

/// `path.Clean` for a rooted path: drop empty and `.` segments, resolve `..`, and never escape the
/// root (a rooted `..` at the top is discarded, not kept as `../`).
fn path_clean(p: &str) -> String {
    let mut segments: Vec<&str> = Vec::new();
    for segment in p.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    let mut out = String::with_capacity(p.len() + 1);
    out.push('/');
    out.push_str(&segments.join("/"));
    out
}

/// The `Location` for the cleaned-path redirect: rebuild `url.URL{Path: cleaned}.String()`, then let
/// `http.Redirect` run `path.Clean` over it with the trailing slash restored.
///
/// `Redirect`'s second clean looks redundant and is not quite: it is what makes a query-bearing
/// target end up as `path?query` rather than as a cleaned path with the query in the middle, since
/// `Redirect` splits at the first `?` before cleaning. `escape_path` never emits a `?` (`?` is
/// escaped to `%3F`), so the split can only land on the appended query, and the two orders agree.
/// `hexEscapeNonASCII` — the last thing `Redirect` does — cannot change anything on the path part,
/// because [`escape_path`] already left only ASCII behind; it still runs, because the query has not
/// been through anything.
fn redirect_location(cleaned: &str, query: Option<&str>) -> String {
    let escaped = escape_path(cleaned);
    hex_escape_non_ascii_str(&with_query(&escaped, query))
}

/// The same final header for the bare-subtree branch, whose path is already in stored form.
fn redirect_location_raw(path: &str, query: Option<&str>) -> String {
    hex_escape_non_ascii_str(&with_query(path, query))
}

/// `net/url.(*URL).String`'s escaping of `Path`, delegated to the one `shouldEscape` table in the
/// port ([`eyves_core::gourl::escape_path`]). Returning text is safe: every byte at or above 0x80 is
/// percent-encoded, so the output is ASCII by construction.
fn escape_path(p: &str) -> String {
    gourl::escape_path(p.as_bytes()).into_iter().map(char::from).collect()
}

/// Append `?query` the way `url.URL.String` and `Redirect` leave it.
fn with_query(path: &str, query: Option<&str>) -> String {
    match query {
        Some(query) if !query.is_empty() => format!("{path}?{query}"),
        _ => path.to_string(),
    }
}
