// SPDX-License-Identifier: Apache-2.0

//! Session, theme and locale — the three pieces of global state the shell owns.
//!
//! Everything else is per-page signal state. Upstream keeps these in module-level
//! mutable singletons (`utils/panelPath.ts`, `utils/i18n.ts`); here they are
//! Dioxus contexts so a test can construct an app with a fixed session.

#[cfg(target_arch = "wasm32")]
use dioxus::prelude::*;
use std::collections::HashMap;

/// Which chrome colour scheme to render.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub fn attr(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// Supported UI languages. Upstream ships zh + en only (`utils/i18n.ts`, 4,743
/// lines, 1,711 Chinese keys), so the port keeps a two-locale union rather than
/// an open code list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

/// The upstream i18n is a *greedy Chinese substring replacer*
/// (`translateText` at `utils/i18n.ts:4593`, greedy pass at `:4660-4690`): any
/// Chinese run found inside a rendered string is swapped for its English
/// equivalent. That is why 154 backend error strings are dictionary keys and why
/// `errMessage` (`utils/apiError.ts:10-29`) can leak untranslated Chinese.
///
/// The port replaces substring matching with keyed lookup. `t` takes an explicit
/// key; anything unkeyed is rendered verbatim instead of being half-translated.
pub struct I18n {
    pub lang: Lang,
    entries: HashMap<&'static str, (&'static str, &'static str)>,
}

macro_rules! dict {
    ($($k:literal => ($zh:literal, $en:literal)),* $(,)?) => {{
        let mut m = HashMap::new();
        $(m.insert($k, ($zh, $en));)*
        m
    }};
}

impl I18n {
    pub fn new(lang: Lang) -> Self {
        Self {
            lang,
            entries: dict! {
                "nav.dashboard"   => ("总览", "Overview"),
                "nav.instances"   => ("实例", "Instances"),
                "nav.tasks"       => ("任务", "Tasks"),
                "console"         => ("控制台", "Console"),
                "nodes"           => ("节点", "Nodes"),
                "settings"        => ("设置", "Settings"),
                "kpi.running"     => ("运行中实例", "Running instances"),
                "kpi.cpu"         => ("CPU 平均负载", "Average CPU load"),
                "kpi.mem"         => ("内存使用", "Memory in use"),
                "kpi.net"         => ("出口带宽", "Egress bandwidth"),
                "kpi.tasks"       => ("进行中任务", "Active tasks"),
                "kpi.quota"       => ("配额占用", "Quota used"),
                "label.name"      => ("名称", "Name"),
                "label.status"    => ("状态", "Status"),
                "label.ip"        => ("IP 地址", "IP address"),
                "label.spec"      => ("规格", "Spec"),
                "label.node"      => ("节点", "Node"),
                "label.created"   => ("创建时间", "Created"),
                "label.usage"     => ("资源占用", "Usage"),
                "label.actions"   => ("操作", "Actions"),
                "st.running"      => ("运行中", "Running"),
                "st.stopped"      => ("已停止", "Stopped"),
                "st.starting"     => ("启动中", "Starting"),
                "st.building"     => ("创建中", "Building"),
                "st.error"        => ("异常", "Error"),
                "act.start"       => ("启动", "Start"),
                "act.stop"        => ("停止", "Stop"),
                "act.reboot"      => ("重启", "Reboot"),
                "act.ssh"         => ("WebSSH", "WebSSH"),
                "act.vnc"         => ("VNC", "VNC"),
                "act.destroy"     => ("销毁", "Destroy"),
                "empty.instances" => ("没有匹配的实例", "No matching instances"),
                "act.refresh"     => ("刷新", "Refresh"),
                "act.refreshed"   => ("已刷新", "Refreshed"),
                "act.new"         => ("创建实例", "New instance"),
                "act.replay"      => ("重播", "Replay"),
                "search.instances"=> ("名称 / IP / 节点", "Name / IP / node"),
                "nav.network"     => ("网络", "Network"),
                "net.gateway"     => ("网关", "Gateway"),
                "net.bandwidth"   => ("带宽", "Bandwidth"),
                "net.sg"          => ("安全组", "Security group"),
                "spec.virt"       => ("虚拟化", "Virtualisation"),
                "spec.ram"        => ("内存", "Memory"),
                "spec.disk"       => ("系统盘", "System disk"),
                "settings.sub"    => ("外观 · 语言 · 动效", "Appearance, language, motion"),
                "settings.appearance" => ("外观", "Appearance"),
                "settings.motion" => ("动效预览", "Motion preview"),
                "settings.dict"   => ("词典键", "Dictionary keys"),
                "theme.light"     => ("浅色", "Light"),
                "theme.dark"      => ("深色", "Dark"),
                "notfound"        => ("没有这个页面", "Page not found"),
                "login.title"     => ("登录控制面板", "Sign in to the control panel"),
                "login.user"      => ("用户名", "Username"),
                "login.pass"      => ("密码", "Password"),
                "login.submit"    => ("登录", "Sign in"),
                "err.badcred"     => ("用户名或密码错误", "Invalid username or password"),
            },
        }
    }

    pub fn t<'a>(&self, key: &'a str) -> &'a str {
        let (zh, en) = self.entries.get(key).copied().unwrap_or((key, key));
        match self.lang {
            Lang::Zh => zh,
            Lang::En => en,
        }
    }

    /// Number of keys — asserted against a floor in tests so a screen cannot ship
    /// with an unlocalised label by accident.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Logged-in principal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub user: String,
    pub role: Role,
    /// Value the Go server injects into `index.html`
    /// (`server.go:660 serveSPAIndex`, placeholder `adminPathPlaceholder` at
    /// `:647`). The Rust port must read the same injected global rather than
    /// hard-coding `/admin`, otherwise F-1 breaks on custom-path installs.
    pub admin_base: String,
    /// CSP nonce from `__EYVES_ADMIN_NONCE__` (`adminNoncePlaceholder`, `:653`).
    /// Every inline style the port emits has to carry it.
    pub nonce: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    SubUser,
    Admin,
    Owner,
}

impl Role {
    /// Whether this role may see a management page. Mirrors the legacy guard
    /// distribution in the route table (Admin 170 / Auth 76 / SubUser 23).
    pub fn can_manage(self) -> bool {
        matches!(self, Self::Admin | Self::Owner)
    }
}

impl Default for Session {
    fn default() -> Self {
        Self {
            user: "root".into(),
            role: Role::Owner,
            admin_base: "/admin".into(),
            nonce: None,
        }
    }
}

/// App-wide context bundle provided once at the root.
///
/// `PartialEq` is required because `#[component]` props are compared to decide
/// whether a subtree re-renders; for a `Copy` bundle of `Signal`s that comparison
/// is by signal identity, which is exactly what we want.
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, PartialEq)]
pub struct AppState {
    pub theme: Signal<Theme>,
    pub lang: Signal<Lang>,
    pub session: Signal<Option<Session>>,
    pub sidebar_open: Signal<bool>,
    pub query: Signal<String>,
    /// Monotonic counter bumped by `notify()`; the toast strip renders off it.
    pub toast: Signal<Option<Toast>>,
}

#[derive(Clone, PartialEq)]
pub struct Toast {
    pub text: String,
    pub level: ToastLevel,
    pub seq: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastLevel {
    Info,
    Ok,
    Warn,
    Err,
}

#[cfg(target_arch = "wasm32")]
impl AppState {
    pub fn new() -> Self {
        Self {
            theme: use_signal(|| Theme::Dark),
            lang: use_signal(|| Lang::Zh),
            session: use_signal(|| Some(Session::default())),
            sidebar_open: use_signal(|| false),
            query: use_signal(String::new),
            toast: use_signal(|| None),
        }
    }

    pub fn i18n(&self) -> I18n {
        I18n::new((self.lang)())
    }

    pub fn t(&self, key: &str) -> String {
        self.i18n().t(key).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_both_localisations() {
        // Protocol names stay as-is in Chinese UI copy — "VNC" and "WebSSH" are the
        // product terms upstream uses in both locales (see the zh strings in
        // `utils/i18n.ts`), so they are exempt from the "zh must contain CJK" rule.
        const ACRONYMS: &[&str] = &["act.vnc", "act.ssh"];
        let i = I18n::new(Lang::En);
        for (k, (zh, en)) in &i.entries {
            assert!(!zh.is_empty() && !en.is_empty(), "{k}");
            assert_ne!(k, zh, "{k} maps to itself (zh)");
            assert_ne!(k, en, "{k} maps to itself (en)");
            if !ACRONYMS.contains(k) {
                assert!(zh.chars().any(|c| c as u32 > 0x2fff), "{k} zh has no CJK");
            }
            assert!(en.is_ascii(), "{k} en should be pure ASCII: {en}");
        }
        assert!(i.len() >= 40);
    }

    #[test]
    fn unknown_key_falls_through_verbatim() {
        let i = I18n::new(Lang::En);
        assert_eq!(i.t("nope.nope"), "nope.nope");
    }

    #[test]
    fn theme_toggles_and_serialises() {
        assert_eq!(Theme::Light.next(), Theme::Dark);
        assert_eq!(Theme::Dark.next(), Theme::Light);
        assert_eq!(Theme::Dark.attr(), "dark");
    }

    #[test]
    fn role_matrix() {
        assert!(Role::Owner.can_manage());
        assert!(Role::Admin.can_manage());
        assert!(!Role::SubUser.can_manage());
    }
}
