// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/rbac/rbac.go:19-342`
// (Permission constants, `Role.HasPermission`, `BuiltinRoles`, `Engine`, `AdminConsoleRole`,
// `MigrateLegacyRole`). Apache-2.0. See NOTICE.

//! The RBAC decision engine, including the admin-console role mapping the v2 capability map runs on.
//!
//! This is the smallest upstream package that is *purely* an authority decision: no database, no
//! HTTP, no clock. It is therefore ported verbatim rather than re-derived, and the interesting part
//! is not the code but the asymmetries, all of which the corpus pins:
//!
//! 1. **Roles and grants do not share a matcher.** [`Role::has_permission`] honours `*` and the
//!    prefix form `admin:*`; the grant loop in [`Engine::authorize`] (rbac.go:269-273) only accepts
//!    an exact permission or a bare `*`. A grant of `container:*` therefore grants nothing. Copying
//!    the richer matcher into the grant path would silently widen every existing grant row.
//! 2. **`AdminConsoleRole("")` is `admin`.** rbac.go:298 folds the empty role into the
//!    full-power role for compatibility with tokens minted before roles existed. It is the one
//!    fail-*open* branch here; [`migrate_legacy_role`] keeps it for the same reason, so the port
//!    must not "fix" it.
//! 3. **Every other unknown value fails closed.** `AdminConsoleRole` returns `None` (rbac.go:318)
//!    and callers must deny — `apiv2_auth.go:231` and `backup_plans.go:263` both do
//!    `ok && HasPermission(...)`. `migrate_legacy_role` instead degrades to `readonly`
//!    (rbac.go:341), never to `admin`.
//! 4. **Validation trims, storage does not.** `UpsertRole`/`AddGrant` reject an ID or subject that is
//!    empty *after* `strings.TrimSpace`, then store the value untrimmed (rbac.go:205, 224). A role
//!    registered as `" admin "` is reachable as `" admin "` and not as `"admin"`.
//!
//! Two deliberate representation changes:
//!
//! - Upstream guards the engine with a `sync.RWMutex`; the port is a plain struct and the caller
//!   owns the lock. A `&mut self` on the two mutators is the same exclusion, acquired at a place
//!   where no Redis or DB call can be in flight.
//! - `fmt.Sprintf("role %q grants %s", …)` embeds a Go-quoted, attacker-influenced role ID in the
//!   audit reason (`agentadmin.go:78` writes it into a `rbac.denied` audit event). `go_quote`
//!   reproduces `strconv.Quote` exactly for the ranges a role ID can realistically hold; see there
//!   for the boundary and why log-forgery — newline and quote injection — sits inside it.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};

use crate::session::trim_space;

/// `strings.TrimSpace` for `&str`.
///
/// The implementation is the byte-level one shared with [`crate::session`] so that "blank" means one
/// thing crate-wide: Go's set is the `White_Space` property — `0x09`–`0x0d`, `0x20`, `0x85`, `0xa0`,
/// `0x1680`, `0x2000`–`0x200a`, `0x2028`–`0x2029`, `0x202f`, `0x205f`, `0x3000` — and the corpus pins
/// NBSP, NEL, U+2028 and U+3000 being trimmed, because excluding any of them would change which role
/// IDs and grant rows are legal. Rust's `str::trim` uses that same set and would agree here; reusing
/// `trim_space` instead keeps the byte-level guard on the JWT secret and this `&str` one from ever
/// drifting apart. A valid-UTF-8 input can only be cut at a rune boundary there (`trim_space`
/// advances by `decode_rune` widths), so the `Err` arm is an unreachable state rather than an input
/// class.
fn trim_space_str(s: &str) -> &str {
    match std::str::from_utf8(trim_space(s.as_bytes())) {
        Ok(t) => t,
        Err(_) => s,
    }
}

/// `PermWildcard` (rbac.go:71): matches every permission, in roles *and* in grants.
pub const PERM_WILDCARD: &str = "*";

// Container lifecycle (rbac.go:25-35).
pub const PERM_CONTAINER_READ: &str = "container:read";
pub const PERM_CONTAINER_POWER: &str = "container:power";
pub const PERM_CONTAINER_REINSTALL: &str = "container:reinstall";
pub const PERM_CONTAINER_PASSWORD: &str = "container:password";
pub const PERM_CONTAINER_ACCOUNT: &str = "container:account";
pub const PERM_CONTAINER_NETWORK: &str = "container:network";
pub const PERM_CONTAINER_DELETE: &str = "container:delete";
pub const PERM_CONTAINER_CREATE: &str = "container:create";
pub const PERM_CONTAINER_SSH_KEY: &str = "container:ssh-key";

// Images, templates, snapshots (rbac.go:37-45).
pub const PERM_IMAGE_READ: &str = "image:read";
pub const PERM_IMAGE_MANAGE: &str = "image:manage";
pub const PERM_TEMPLATE_MANAGE: &str = "template:manage";
pub const PERM_SNAPSHOT_READ: &str = "snapshot:read";
pub const PERM_SNAPSHOT_CREATE: &str = "snapshot:create";
pub const PERM_SNAPSHOT_DELETE: &str = "snapshot:delete";
pub const PERM_SNAPSHOT_RESTORE: &str = "snapshot:restore";
pub const PERM_SNAPSHOT_SCHEDULE: &str = "snapshot:schedule";

// Network, hosts, terminals (rbac.go:47-54).
pub const PERM_ROUTING_READ: &str = "routing:read";
pub const PERM_ROUTING_MANAGE: &str = "routing:manage";
pub const PERM_HOST_READ: &str = "host:read";
pub const PERM_HOST_MANAGE: &str = "host:manage";
pub const PERM_TERMINAL_SSH: &str = "terminal:ssh";
pub const PERM_TERMINAL_VNC: &str = "terminal:vnc";

// Audit, tenants, API keys, system, admin plane (rbac.go:56-69).
pub const PERM_AUDIT_READ: &str = "audit:read";
pub const PERM_AUDIT_SETTINGS: &str = "audit:settings";
pub const PERM_TENANT_READ: &str = "tenant:read";
pub const PERM_TENANT_MANAGE: &str = "tenant:manage";
pub const PERM_API_KEY_READ: &str = "apikey:read";
pub const PERM_API_KEY_CREATE: &str = "apikey:create";
pub const PERM_API_KEY_UPDATE: &str = "apikey:update";
pub const PERM_API_KEY_DELETE: &str = "apikey:delete";
pub const PERM_SYSTEM_SETTINGS: &str = "system:settings";
pub const PERM_ADMIN_ACCESS: &str = "admin:access";

/// `AllPermissions` (rbac.go:75-91) — the 33 managed permission points, in upstream order.
///
/// The order is part of the corpus contract: upstream returns a slice, and the matrix test walks it.
/// `PermWildcard` is deliberately *not* in it.
pub fn all_permissions() -> &'static [&'static str] {
    &[
        PERM_CONTAINER_READ,
        PERM_CONTAINER_POWER,
        PERM_CONTAINER_REINSTALL,
        PERM_CONTAINER_PASSWORD,
        PERM_CONTAINER_ACCOUNT,
        PERM_CONTAINER_NETWORK,
        PERM_CONTAINER_DELETE,
        PERM_CONTAINER_CREATE,
        PERM_CONTAINER_SSH_KEY,
        PERM_IMAGE_READ,
        PERM_IMAGE_MANAGE,
        PERM_TEMPLATE_MANAGE,
        PERM_SNAPSHOT_READ,
        PERM_SNAPSHOT_CREATE,
        PERM_SNAPSHOT_DELETE,
        PERM_SNAPSHOT_RESTORE,
        PERM_SNAPSHOT_SCHEDULE,
        PERM_ROUTING_READ,
        PERM_ROUTING_MANAGE,
        PERM_HOST_READ,
        PERM_HOST_MANAGE,
        PERM_TERMINAL_SSH,
        PERM_TERMINAL_VNC,
        PERM_AUDIT_READ,
        PERM_AUDIT_SETTINGS,
        PERM_TENANT_READ,
        PERM_TENANT_MANAGE,
        PERM_API_KEY_READ,
        PERM_API_KEY_CREATE,
        PERM_API_KEY_UPDATE,
        PERM_API_KEY_DELETE,
        PERM_SYSTEM_SETTINGS,
        PERM_ADMIN_ACCESS,
    ]
}

/// `Role` (rbac.go:94-98).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Role {
    pub id: String,
    pub name: String,
    pub permissions: Vec<String>,
}

impl Role {
    /// `Role.HasPermission` (rbac.go:101-118).
    ///
    /// Three ways a granted point matches, evaluated per grant in declaration order: an exact
    /// `*`, an exact string compare, or — only when the grant *ends in `:*`* — a prefix compare
    /// against the grant with the `*` removed, which keeps the colon. So `admin:*` covers
    /// `admin:access` and also `admin:` itself, while `admin*` covers nothing (no `:*` suffix) and
    /// `container:read` never covers `container:readx`.
    pub fn has_permission(&self, perm: &str) -> bool {
        self.permissions.iter().any(|granted| {
            if granted == PERM_WILDCARD || granted == perm {
                return true;
            }
            // Go: strings.HasSuffix(granted, ":*") then strings.TrimSuffix(granted, "*").
            match granted.strip_suffix("*") {
                Some(prefix) if prefix.ends_with(':') => perm.starts_with(prefix),
                _ => false,
            }
        })
    }
}

/// `BuiltinRoles` (rbac.go:150-201) — the four platform roles `NewEngine` preloads.
pub fn builtin_roles() -> Vec<Role> {
    let role = |id: &str, name: &str, perms: &[&str]| Role {
        id: id.to_string(),
        name: name.to_string(),
        permissions: perms.iter().map(|p| (*p).to_string()).collect(),
    };
    vec![
        role("admin", "Administrator", &[PERM_WILDCARD]),
        role(
            "owner",
            "Tenant owner",
            &[
                PERM_CONTAINER_READ,
                PERM_CONTAINER_POWER,
                PERM_CONTAINER_REINSTALL,
                PERM_CONTAINER_PASSWORD,
                PERM_CONTAINER_ACCOUNT,
                PERM_CONTAINER_NETWORK,
                PERM_CONTAINER_DELETE,
                PERM_CONTAINER_CREATE,
                PERM_CONTAINER_SSH_KEY,
                PERM_IMAGE_READ,
                PERM_TEMPLATE_MANAGE,
                PERM_SNAPSHOT_READ,
                PERM_SNAPSHOT_CREATE,
                PERM_SNAPSHOT_DELETE,
                PERM_SNAPSHOT_RESTORE,
                PERM_SNAPSHOT_SCHEDULE,
                PERM_ROUTING_READ,
                PERM_ROUTING_MANAGE,
                PERM_HOST_READ,
                PERM_TERMINAL_SSH,
                PERM_TERMINAL_VNC,
                PERM_API_KEY_READ,
                PERM_API_KEY_CREATE,
                PERM_API_KEY_UPDATE,
                PERM_API_KEY_DELETE,
                PERM_TENANT_READ,
            ],
        ),
        role(
            "operator",
            "Operator",
            &[
                PERM_CONTAINER_READ,
                PERM_CONTAINER_POWER,
                PERM_CONTAINER_REINSTALL,
                PERM_CONTAINER_PASSWORD,
                PERM_CONTAINER_ACCOUNT,
                PERM_CONTAINER_NETWORK,
                PERM_CONTAINER_SSH_KEY,
                PERM_IMAGE_READ,
                PERM_SNAPSHOT_READ,
                PERM_SNAPSHOT_CREATE,
                PERM_SNAPSHOT_DELETE,
                PERM_SNAPSHOT_RESTORE,
                PERM_SNAPSHOT_SCHEDULE,
                PERM_ROUTING_READ,
                PERM_HOST_READ,
                PERM_TERMINAL_SSH,
                PERM_TERMINAL_VNC,
                PERM_TENANT_READ,
            ],
        ),
        role(
            "readonly",
            "Read only",
            &[
                PERM_CONTAINER_READ,
                PERM_IMAGE_READ,
                PERM_SNAPSHOT_READ,
                PERM_ROUTING_READ,
                PERM_HOST_READ,
                PERM_TERMINAL_SSH,
                PERM_TERMINAL_VNC,
                PERM_TENANT_READ,
            ],
        ),
    ]
}

/// `ResourceGrant` (rbac.go:122-127). An empty `resource_id` means "every resource of this type".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceGrant {
    pub subject: String,
    pub resource_type: String,
    pub resource_id: String,
    pub permissions: Vec<String>,
}

/// Why a decision was made — the three values rbac.go:240 documents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Role,
    Grant,
    DefaultDeny,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Role => "role",
            Source::Grant => "grant",
            Source::DefaultDeny => "default-deny",
        }
    }
}

/// `Decision` (rbac.go:237-241).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub allow: bool,
    pub reason: String,
    pub source: Source,
}

/// The three `errors.New` strings of rbac.go:206, 225, 228.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationError {
    RoleIdRequired,
    GrantSubjectRequired,
    GrantResourceTypeRequired,
}

impl ValidationError {
    /// The message Go returns, byte for byte — the API layer surfaces it in a 400 body.
    pub fn go_message(self) -> &'static str {
        match self {
            ValidationError::RoleIdRequired => "rbac: role id is required",
            ValidationError::GrantSubjectRequired => "rbac: grant subject required",
            ValidationError::GrantResourceTypeRequired => "rbac: grant resource type required",
        }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.go_message())
    }
}

impl std::error::Error for ValidationError {}

/// `Engine` (rbac.go:130-134) without the `sync.RWMutex`: see the module header.
#[derive(Clone, Debug)]
pub struct Engine {
    roles: BTreeMap<String, Role>,
    grants: Vec<ResourceGrant>,
}

impl Engine {
    /// `NewEngine` (rbac.go:137-143): builtins preloaded, no grants.
    ///
    /// There is deliberately no `Default`: Go's zero `Engine{}` has *no* roles, so a hand-built
    /// empty engine is a different object from `NewEngine()` and would deny every request.
    pub fn new() -> Self {
        let mut roles = BTreeMap::new();
        for role in builtin_roles() {
            roles.insert(role.id.clone(), role);
        }
        Self { roles, grants: Vec::new() }
    }

    /// `Engine.UpsertRole` (rbac.go:204-212).
    pub fn upsert_role(&mut self, role: Role) -> Result<(), ValidationError> {
        if trim_space_str(&role.id).is_empty() {
            return Err(ValidationError::RoleIdRequired);
        }
        self.roles.insert(role.id.clone(), role);
        Ok(())
    }

    /// `Engine.GetRole` (rbac.go:215-220). Exact key: no trim, no case folding.
    pub fn get_role(&self, id: &str) -> Option<&Role> {
        self.roles.get(id)
    }

    /// `Engine.AddGrant` (rbac.go:223-234). Appends; duplicates are kept and the first match wins.
    pub fn add_grant(&mut self, grant: ResourceGrant) -> Result<(), ValidationError> {
        if trim_space_str(&grant.subject).is_empty() {
            return Err(ValidationError::GrantSubjectRequired);
        }
        if trim_space_str(&grant.resource_type).is_empty() {
            return Err(ValidationError::GrantResourceTypeRequired);
        }
        self.grants.push(grant);
        Ok(())
    }

    /// `Engine.Authorize` (rbac.go:251-276).
    ///
    /// Role first, then grants in insertion order, then default-deny. `resource` empty means a
    /// non-resource permission, which still matches a grant whose `resource_type` is empty — the
    /// compare at rbac.go:263 is a plain equality on the type, not an "anything goes" rule.
    ///
    /// The grant reason is built from the *request's* `resource`/`resource_id` (rbac.go:270), not
    /// from the matched row, so an allow-by-grant names no grant: two rows that both cover the
    /// request produce byte-identical decisions. Insertion order is therefore not observable through
    /// the returned `Decision` at all — reversing the scan leaves every corpus record green, which is
    /// why that mutation is not in the injection list. It also means a `rbac.denied`-adjacent audit
    /// line can never show which grant row authorised a call; only the role branch is attributable.
    pub fn authorize(
        &self,
        subject: &str,
        role_id: &str,
        resource: &str,
        resource_id: &str,
        perm: &str,
    ) -> Decision {
        if let Some(role) = self.roles.get(role_id) {
            if role.has_permission(perm) {
                return Decision {
                    allow: true,
                    reason: format!("role {} grants {}", go_quote(role_id), perm),
                    source: Source::Role,
                };
            }
        }
        for grant in &self.grants {
            if grant.subject != subject || grant.resource_type != resource {
                continue;
            }
            if !grant.resource_id.is_empty() && grant.resource_id != resource_id {
                continue;
            }
            if grant
                .permissions
                .iter()
                .any(|p| p == perm || p == PERM_WILDCARD)
            {
                return Decision {
                    allow: true,
                    reason: format!("grant on {resource}/{resource_id}"),
                    source: Source::Grant,
                };
            }
        }
        Decision {
            allow: false,
            reason: format!("no permission for {perm} on {resource}/{resource_id}"),
            source: Source::DefaultDeny,
        }
    }
}

/// Admin-console role IDs (rbac.go:283-287).
pub const ADMIN_CONSOLE_ADMIN: &str = "admin";
pub const ADMIN_CONSOLE_OPERATOR: &str = "operator";
pub const ADMIN_CONSOLE_READONLY: &str = "readonly";

/// `AdminConsoleRole` (rbac.go:296-319).
///
/// `None` for anything unrecognised, which callers must treat as deny. The input is trimmed and
/// lower-cased first, so `" OPERATOR "` is accepted; the empty string is `admin` — see the header.
pub fn admin_console_role(id: &str) -> Option<Role> {
    let key = go_to_lower(trim_space_str(id));
    let (role_id, name, perms): (&str, &str, &[&str]) = match key.as_str() {
        "" | ADMIN_CONSOLE_ADMIN => (
            ADMIN_CONSOLE_ADMIN,
            "Administrator",
            &[PERM_WILDCARD],
        ),
        ADMIN_CONSOLE_OPERATOR => (
            ADMIN_CONSOLE_OPERATOR,
            "Operator",
            &[
                PERM_CONTAINER_READ,
                PERM_CONTAINER_POWER,
                PERM_CONTAINER_REINSTALL,
                PERM_CONTAINER_PASSWORD,
                PERM_CONTAINER_ACCOUNT,
                PERM_CONTAINER_NETWORK,
                PERM_CONTAINER_CREATE,
                PERM_CONTAINER_DELETE,
                PERM_CONTAINER_SSH_KEY,
                PERM_IMAGE_READ,
                PERM_TEMPLATE_MANAGE,
                PERM_SNAPSHOT_READ,
                PERM_SNAPSHOT_CREATE,
                PERM_SNAPSHOT_DELETE,
                PERM_SNAPSHOT_RESTORE,
                PERM_SNAPSHOT_SCHEDULE,
                PERM_ROUTING_READ,
                PERM_ROUTING_MANAGE,
                PERM_HOST_READ,
                PERM_TERMINAL_SSH,
                PERM_TERMINAL_VNC,
                PERM_AUDIT_READ,
                PERM_TENANT_READ,
            ],
        ),
        ADMIN_CONSOLE_READONLY | "viewer" | "read" => (
            ADMIN_CONSOLE_READONLY,
            "Read only",
            &[
                PERM_CONTAINER_READ,
                PERM_IMAGE_READ,
                PERM_SNAPSHOT_READ,
                PERM_ROUTING_READ,
                PERM_HOST_READ,
                PERM_AUDIT_READ,
                PERM_TENANT_READ,
                PERM_TERMINAL_SSH,
                PERM_TERMINAL_VNC,
            ],
        ),
        _ => return None,
    };
    Some(Role {
        id: role_id.to_string(),
        name: name.to_string(),
        permissions: perms.iter().map(|p| (*p).to_string()).collect(),
    })
}

/// `MigrateLegacyRole` (rbac.go:330-342): legacy role strings to new role IDs, unknown → readonly.
///
/// `owner` stays `owner`. Collapsing it into `admin` — the mistake this function exists to prevent
/// (rbac.go:324) — would give a tenant role `admin:access`.
pub fn migrate_legacy_role(legacy: &str) -> &'static str {
    let key = go_to_lower(trim_space_str(legacy));
    match key.as_str() {
        "" | "admin" => ADMIN_CONSOLE_ADMIN,
        "owner" => "owner",
        "operator" => ADMIN_CONSOLE_OPERATOR,
        _ => ADMIN_CONSOLE_READONLY,
    }
}

/// `strings.ToLower` (rbac.go:297, 331).
///
/// Go maps each rune through the Unicode *simple* case folding; Rust's `str::to_lowercase` applies
/// the *full* mapping, which for a handful of runes yields more than one rune — U+0130 `İ` becomes
/// `i` + U+0307 in Rust but plain `i` in Go. Taking the first rune of the Rust expansion is Go's
/// simple mapping for every code point in the case tables, so the two agree here. ASCII skips the
/// allocation, as Go's fast path does.
fn go_to_lower(s: &str) -> String {
    if s.is_ascii() {
        return s.to_ascii_lowercase();
    }
    s.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect()
}

/// `strconv.Quote`, as used by `%q` in the role-source reason (rbac.go:257).
///
/// Exact for U+0000–U+00FF and for every Unicode space, line-separator and paragraph-separator
/// (`IsPrint` excludes `Zl`/`Zp`/`Zs` other than `0x20`). Beyond that, Go additionally escapes the
/// `Cc`/`Cf`/`Cs`/`Co`/`Cn` categories, which needs the full category tables; this port treats the
/// remaining non-ASCII runes as printable. Nothing that decides access passes through here — it is
/// audit-reason text — and the forgery-relevant characters (newline, carriage return, tab, quote,
/// backslash, every other ASCII control byte) are all inside the exact range, so a `rbac.denied`
/// audit line cannot be split or quoted apart by a role ID.
///
/// Go also escapes the raw bytes of an invalid-UTF-8 string as `\xNN`; a Rust `&str` cannot hold
/// those bytes, so that input class does not exist here.
fn go_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        if c == '"' || c == '\\' {
            // Go backslashes these two before even asking whether they are printable.
            out.push('\\');
            out.push(c);
        } else if go_is_print(c) {
            out.push(c);
        } else {
            match c {
                '\u{7}' => out.push_str("\\a"),
                '\u{8}' => out.push_str("\\b"),
                '\u{b}' => out.push_str("\\v"),
                '\u{c}' => out.push_str("\\f"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                _ => {
                    let r = c as u32;
                    if r < 0x20 || r == 0x7f {
                        let _ = write!(out, "\\x{r:02x}");
                    } else if r < 0x10000 {
                        let _ = write!(out, "\\u{r:04x}");
                    } else {
                        let _ = write!(out, "\\U{r:08x}");
                    }
                }
            }
        }
    }
    out.push('"');
    out
}

/// `unicode.IsPrint` over the range [`go_quote`] claims exactness for: `0x20`–`0x7e` are printable,
/// other ASCII is not, in Latin-1 only `0x80`–`0x9f` (`Cc`), `0xa0` (`Zs`) and `0xad` (`Cf`) are
/// excluded, and outside Latin-1 the `Zl`/`Zp`/`Zs` set is closed and enumerable.
fn go_is_print(c: char) -> bool {
    let r = c as u32;
    if r < 0x80 {
        return (0x20..=0x7e).contains(&r);
    }
    if r <= 0xff {
        return !(0x80..=0x9f).contains(&r) && r != 0xa0 && r != 0xad;
    }
    !(matches!(r, 0x1680 | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000)
        || (0x2000..=0x200a).contains(&r))
}
