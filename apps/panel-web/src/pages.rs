// SPDX-License-Identifier: Apache-2.0

//! Pages. Each one is a route target and owns its own loading/empty/error states.
//!
//! Every page mounts the same way: skeleton first, then a staggered entrance of
//! the real content. A list must never flash an empty frame, and swapping skeleton
//! for content must not move any box (identical geometry).
//!
//! Style note for anyone editing: `rsx!` inline format strings accept **identifiers
//! and expressions** but not `if`/`match`. Conditional classes are therefore
//! pre-computed into a local `String` above the `rsx!` block.

use crate::api::{DataSource, Instance, InstanceStatus, Kpi, Mock};
use crate::app::Route;
use crate::runtime::{fmt_fixed, fmt_int, rel_age, sleep_ms};
use crate::state::{AppState, Lang, Role, Theme, Toast, ToastLevel};
use crate::ui::*;
use dioxus::prelude::*;

/// Artificial latency so the skeleton path is exercised by the demo build.
const LOAD_MS: i32 = 520;

fn source() -> Mock {
    Mock
}

/// The shared microsecond clock. On wasm this is `Date.now()`; `SystemTime` is a
/// panic-ing stub there, which under `panic = "abort"` takes the whole page down.
fn now_us() -> i64 {
    eyves_core::clock::now_us()
}

#[component]
pub fn Dashboard() -> Element {
    let mut app = use_context::<AppState>();
    let i18n = app.i18n();
    let title = i18n.t("nav.dashboard").to_string();
    let tasks_title = i18n.t("nav.tasks").to_string();
    let inst_title = i18n.t("nav.instances").to_string();
    let refresh_label = format!("↻ {}", i18n.t("act.refresh"));
    let refreshed_msg = i18n.t("act.refreshed").to_string();
    let create_label = format!("+ {}", i18n.t("act.new"));
    let kpis = use_resource(|| async move {
        sleep_ms(LOAD_MS).await;
        source().kpis()
    });
    let rows = use_resource(|| async move {
        sleep_ms(LOAD_MS + 180).await;
        source().instances()
    });
    let tasks = use_resource(|| async move {
        sleep_ms(LOAD_MS + 90).await;
        source().tasks()
    });

    let ready = (kpis)().is_some() && (rows)().is_some();
    let skel: Vec<usize> = (0..4).collect();
    let live_kpis: Vec<(usize, Kpi)> = (kpis)()
        .map(|v| v.iter().cloned().enumerate().collect())
        .unwrap_or_default();
    let live_tasks: Vec<(usize, crate::api::TaskRow, String)> = (tasks)()
        .map(|v| {
            v.iter()
                .enumerate()
                .map(|(i, t)| (i, t.clone(), i18n.t(t.status.i18n_key()).to_string()))
                .collect()
        })
        .unwrap_or_default();
    let live_rows: Vec<(usize, Instance, String)> = (rows)()
        .map(|v| {
            v.iter()
                .take(6)
                .enumerate()
                .map(|(i, r)| (i, r.clone(), i18n.t(r.status.i18n_key()).to_string()))
                .collect()
        })
        .unwrap_or_default();

    rsx! {
        div { class: "m-route",
            PageHead {
                title,
                sub: "eyves-cn-shanghai · 14 nodes · 3 pools".to_string(),
                actions: rsx! {
                    button {
                        class: "btn ghost m-press",
                        onclick: move |_| app.toast.set(Some(Toast { text: refreshed_msg.clone(), level: ToastLevel::Info, seq: 1 })),
                        "{refresh_label}"
                    }
                    button { class: "btn primary m-press", "{create_label}" }
                },
            }

            if !ready {
                div { class: "grid kpi",
                    for i in skel {
                        SkeletonCard { key: "{i}", i, lines: 2 }
                    }
                }
            } else {
                div { class: "grid kpi",
                    for (i, k) in live_kpis {
                        KpiCard { key: "{k.label_key}", i, kpi: k }
                    }
                }
            }

            div { class: "grid two", style: "margin-top:var(--sp-4)",
                Card {
                    i: 4,
                    extra_class: "wide".to_string(),
                    h3 { "{tasks_title}" }
                    if live_tasks.is_empty() {
                        div { class: "stack",
                            SkeletonRow { i: 0 }
                            SkeletonRow { i: 1 }
                        }
                    } else {
                        div { class: "stack",
                            for (i, t, label) in live_tasks {
                                TaskCard { key: "{t.id}", i, task: t, label }
                            }
                        }
                    }
                }
                Card {
                    i: 5,
                    h3 { "{inst_title}" }
                    div { class: "mini-list",
                        for (i, r, label) in live_rows {
                            MiniRow { key: "{r.id}", i, row: r, label }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TaskCard(i: usize, task: crate::api::TaskRow, label: String) -> Element {
    let style = format!("--i:{i};");
    rsx! {
        div {
            class: "task m-row-in",
            style: "{style}",
            StatusPill { status: task.status, label }
            div { class: "task-body",
                div { class: "row",
                    b { "{task.target}" }
                    span { class: "tiny", "{task.message}" }
                }
                div { class: "row", Progress { pct: task.progress, tone: tone_for(task.status) } }
            }
        }
    }
}

fn tone_for(s: InstanceStatus) -> &'static str {
    match s {
        InstanceStatus::Error => "err",
        InstanceStatus::Building | InstanceStatus::Starting => "warn",
        _ => "ok",
    }
}

/// Shared page header so the title/action rhythm cannot drift between screens.
#[component]
fn PageHead(title: String, sub: String, actions: Element) -> Element {
    rsx! {
        div { class: "page-head",
            div {
                h1 { "{title}" }
                p { "{sub}" }
            }
            div { class: "spacer" }
            div { class: "row", {actions} }
        }
    }
}

#[component]
fn KpiCard(i: usize, kpi: Kpi) -> Element {
    let app = use_context::<AppState>();
    let i18n = app.i18n();
    let label = i18n.t(kpi.label_key).to_string();
    rsx! {
        Card {
            i,
            div { class: "kpi-top",
                span { class: "sub", "{label}" }
                Delta { pct: kpi.delta_pct }
            }
            CountUp { target: kpi.value, decimals: kpi.decimals, suffix: kpi.unit.to_string() }
            Sparkline { series: kpi.series.clone(), height: 42, tone: tone(kpi.delta_pct) }
        }
    }
}

fn tone(delta: f64) -> String {
    if delta >= 0.0 { "tone-ok".to_string() } else { "tone-warn".to_string() }
}

#[component]
fn MiniRow(i: usize, row: Instance, label: String) -> Element {
    let nav = use_navigator();
    let id = row.id.clone();
    let style = format!("--i:{i};");
    rsx! {
        div {
            class: "mini m-row-in",
            style: "{style}",
            onclick: move |_| { let _ = nav.replace(Route::InstanceDetail { id: id.clone() }); },
            span { class: "mono name", "{row.name}" }
            span { class: "tiny", "{row.node}" }
            StatusPill { status: row.status, label }
        }
    }
}

#[component]
pub fn Instances() -> Element {
    let app = use_context::<AppState>();
    let i18n = app.i18n();
    let title = i18n.t("nav.instances").to_string();
    let all = use_resource(|| async move {
        sleep_ms(LOAD_MS).await;
        source().instances()
    });
    let mut q = app.query;
    let mut filter = use_signal(|| String::from("all"));

    // `(sig)()` is the owning read: dioxus 0.7's `Callable` impl for a Readable
    // clones out (`Resource<T>` reads as `Option<T>`, None until the future
    // settles), whereas `sig.as_ref()` borrows through a guard and silently yields
    // None for a resource that has not published yet — which reads as an empty list.
    let loaded: Vec<Instance> = (all)().unwrap_or_default();
    let list: Vec<(usize, Instance, String)> = loaded
        .iter()
        .enumerate()
        .filter(|(_, i)| {
            let needle = (q)().trim().to_lowercase();
            let hit = needle.is_empty()
                || i.name.to_lowercase().contains(&needle)
                || i.ipv4.contains(&needle)
                || i.node.to_lowercase().contains(&needle);
            let by_state = (filter)() == "all" || status_slug(i.status) == (filter)();
            hit && by_state
        })
        .map(|(i, r)| (i, r.clone(), i18n.t(r.status.i18n_key()).to_string()))
        .collect();

    let chips: Vec<(String, String, bool)> = vec![
        ("all".to_string(), i18n.t("nav.instances").to_string(), (filter)() == "all"),
        ("running".to_string(), i18n.t("st.running").to_string(), (filter)() == "running"),
        ("building".to_string(), i18n.t("st.building").to_string(), (filter)() == "building"),
        ("stopped".to_string(), i18n.t("st.stopped").to_string(), (filter)() == "stopped"),
        ("error".to_string(), i18n.t("st.error").to_string(), (filter)() == "error"),
    ];
    let counters = format!("{} / {}", fmt_int(list.len() as f64), fmt_int(loaded.len() as f64));
    let search_ph = i18n.t("search.instances").to_string();
    let skel_rows: Vec<usize> = (0..5).collect();

    rsx! {
        div { class: "m-route",
            PageHead {
                title,
                sub: counters,
                actions: rsx! {
                    div { class: "search m-fade-color",
                        span { "🔍" }
                        input {
                            placeholder: "{search_ph}",
                            value: "{(q)()}",
                            oninput: move |e| q.set(e.value()),
                        }
                    }
                },
            }

            div { class: "chips", style: "margin-bottom:var(--sp-4)",
                for (i, (slug, label, on)) in chips.into_iter().enumerate() {
                    Chip {
                        key: "{i}",
                        i,
                        label,
                        on,
                        picked: move |_| filter.set(slug.clone()),
                    }
                }
            }

            div { class: "card", style: "padding:var(--sp-3) var(--sp-4) var(--sp-4)",
                if loaded.is_empty() {
                    table { class: "tbl",
                        tbody {
                            for i in skel_rows {
                                SkeletonRow { key: "{i}", i }
                            }
                        }
                    }
                } else if list.is_empty() {
                    div { class: "empty m-fade-up",
                        span { "🗂" }
                        div { "{i18n.t(\"empty.instances\")}" }
                    }
                } else {
                    table { class: "tbl",
                        thead {
                            tr {
                                th { "{i18n.t(\"label.name\")}" }
                                th { "{i18n.t(\"label.status\")}" }
                                th { "{i18n.t(\"label.ip\")}" }
                                th { "{i18n.t(\"label.spec\")}" }
                                th { "{i18n.t(\"label.node\")}" }
                                th { class: "num", "{i18n.t(\"label.usage\")}" }
                                th { class: "num", "{i18n.t(\"label.created\")}" }
                            }
                        }
                        tbody {
                            for (i, row, label) in list {
                                InstanceRow { key: "{row.id}", i, row, label }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Chip(i: usize, label: String, on: bool, picked: EventHandler<()>) -> Element {
    let cls = if on { "chip m-press m-fade-color on" } else { "chip m-press m-fade-color" };
    let style = format!("--i:{i};");
    rsx! {
        button {
            class: "{cls}",
            style: "{style}",
            onclick: move |_| picked.call(()),
            "{label}"
        }
    }
}

fn status_slug(s: InstanceStatus) -> &'static str {
    match s {
        InstanceStatus::Running => "running",
        InstanceStatus::Stopped => "stopped",
        InstanceStatus::Starting => "starting",
        InstanceStatus::Building => "building",
        InstanceStatus::Error => "error",
    }
}

#[component]
fn InstanceRow(i: usize, row: Instance, label: String) -> Element {
    let nav = use_navigator();
    let id = row.id.clone();
    let style = format!("--i:{i};");
    let cpu = format!("transform:scaleX({});", (row.cpu_pct / 100.0).clamp(0.02, 1.0));
    let mem = format!("transform:scaleX({});", (row.mem_pct / 100.0).clamp(0.02, 1.0));
    let spec = format!(
        "{} vCPU · {} GiB · {} GB",
        fmt_fixed(row.vcpu, 0),
        row.ram_mb / 1024,
        row.disk_gb
    );
    let age = rel_age(row.created_us, now_us());
    let virt = row.virt.label().to_string();

    rsx! {
        tr {
            class: "m-row-in",
            style: "{style}",
            onclick: move |_| { let _ = nav.replace(Route::InstanceDetail { id: id.clone() }); },
            td {
                div { class: "row",
                    span { class: "vt", "{virt}" }
                    b { "{row.name}" }
                }
            }
            td { StatusPill { status: row.status, label } }
            td { class: "mono tiny", "{row.ipv4}" }
            td { class: "tiny", "{spec}" }
            td { class: "tiny", "{row.node}" }
            td {
                class: "num usage",
                div { class: "usage-bar", title: "CPU", div { class: "u-fill", style: "{cpu}" } }
                div { class: "usage-bar", title: "MEM", div { class: "u-fill mem", style: "{mem}" } }
            }
            td { class: "num tiny", "{age}" }
        }
    }
}

#[component]
pub fn InstanceDetail(id: String) -> Element {
    let mut app = use_context::<AppState>();
    let i18n = app.i18n();
    // `use_resource` holds an `FnMut`, so the key has to be re-cloned on every
    // re-run rather than moved into the inner `async move`.
    let row = use_resource(move || {
        let id = id.clone();
        async move {
            sleep_ms(LOAD_MS).await;
            source().instances().into_iter().find(|i| i.id == id)
        }
    });
    let mut tab = use_signal(|| 0usize);
    let nav = use_navigator();
    let back = i18n.t("nav.instances").to_string();

    let tabs = vec![
        i18n.t("label.usage").to_string(),
        i18n.t("nav.network").to_string(),
        i18n.t("console").to_string(),
    ];
    let which = (tab)();
    let inst = (row)().flatten();

    let Some(inst) = inst else {
        return rsx! {
            div { class: "m-route stack",
                SkeletonCard { i: 0, lines: 4 }
                SkeletonCard { i: 1, lines: 3 }
            }
        };
    };

    let series = source().series_for(&inst.id);
    let name = inst.name.clone();
    let status_label = i18n.t(inst.status.i18n_key()).to_string();
    let act_start = i18n.t("act.start").to_string();
    let act_reboot = i18n.t("act.reboot").to_string();
    let act_stop = i18n.t("act.stop").to_string();
    let act_destroy = i18n.t("act.destroy").to_string();
    let usage_title = i18n.t("label.usage").to_string();
    let spec_title = i18n.t("label.spec").to_string();
    let k_node = i18n.t("label.node").to_string();
    let k_created = i18n.t("label.created").to_string();
    let k_net = i18n.t("nav.network").to_string();
    let k_gw = i18n.t("net.gateway").to_string();
    let k_bw = i18n.t("net.bandwidth").to_string();
    let k_sg = i18n.t("net.sg").to_string();
    let k_virt = i18n.t("spec.virt").to_string();
    let k_ram = i18n.t("spec.ram").to_string();
    let k_disk = i18n.t("spec.disk").to_string();
    let toast_msg = act_start.clone();
    let age = rel_age(inst.created_us, now_us());
    let vcpu = fmt_fixed(inst.vcpu, 1);
    let ram = format!("{} MiB", fmt_int(inst.ram_mb as f64));
    let disk = format!("{} GB", inst.disk_gb);
    let virt = inst.virt.label().to_string();
    let ipv4 = inst.ipv4.clone();
    let node = inst.node.clone();
    let id_cell = inst.id.clone();

    rsx! {
        div { class: "m-route",
            div { class: "page-head",
                button {
                    class: "btn ghost sm m-press",
                    onclick: move |_| { let _ = nav.replace(Route::Instances {}); },
                    "← {back}"
                }
                div {
                    h1 { "{name}" }
                    p { class: "row",
                        StatusPill { status: inst.status, label: status_label }
                        span { class: "tiny mono", "{id_cell}" }
                    }
                }
                div { class: "spacer" }
                button {
                    class: "btn sm m-press",
                    onclick: move |_| app.toast.set(Some(Toast { text: toast_msg.clone(), level: ToastLevel::Info, seq: 2 })),
                    "{act_start}"
                }
                button { class: "btn sm m-press", "{act_reboot}" }
                button { class: "btn sm m-press", "{act_stop}" }
                button { class: "btn danger sm m-press", "{act_destroy}" }
            }

            Tabs { tabs, on: which, set: move |i| tab.set(i) }

            match which {
                1 => rsx! {
                    Card {
                        i: 0,
                        h3 { "{k_net}" }
                        div { class: "kv",
                            KeyVal { k: "IPv4".to_string(), v: ipv4 }
                            KeyVal { k: "IPv6".to_string(), v: "2400:8900::a11:3f".to_string() }
                            KeyVal { k: k_gw, v: "10.20.4.1".to_string() }
                            KeyVal { k: k_bw, v: "200 Mbps 峰值 / 95 计费".to_string() }
                            KeyVal { k: k_sg, v: "sg-web-default (12 条规则)".to_string() }
                        }
                    }
                },
                2 => rsx! { Terminal { name: name.clone() } },
                _ => rsx! {
                    div { class: "grid two",
                        Card {
                            i: 0,
                            h3 { "{usage_title}" }
                            div { class: "gauges",
                                Gauge { pct: inst.cpu_pct, label: "CPU".to_string() }
                                Gauge { pct: inst.mem_pct, label: "MEM".to_string() }
                                Gauge { pct: 41.0, label: "DISK".to_string() }
                            }
                            Sparkline { series, height: 74, tone: "tone-ok".to_string() }
                        }
                        Card {
                            i: 1,
                            h3 { "{spec_title}" }
                            div { class: "kv",
                                KeyVal { k: k_virt, v: virt }
                                KeyVal { k: "vCPU".to_string(), v: vcpu }
                                KeyVal { k: k_ram, v: ram }
                                KeyVal { k: k_disk, v: disk }
                                KeyVal { k: k_node, v: node }
                                KeyVal { k: k_created, v: age }
                            }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn KeyVal(k: String, v: String) -> Element {
    rsx! {
        div { class: "kv-row",
            span { class: "tiny", "{k}" }
            span { class: "mono", "{v}" }
        }
    }
}

/// Console stand-in. The real screen mounts `@xterm/xterm` 6.0 over a WebSocket
/// with the `eyvescloud-ticket.<ticket>` subprotocol (contract F-4); in Dioxus that
/// bridge lives behind `web-sys` because a JS library needs a real DOM node, not an
/// `Element`.
#[component]
pub fn Terminal(name: String) -> Element {
    let mut lines = use_signal(|| 0usize);
    let script: Vec<(&'static str, String)> = vec![
        ("dim", format!("$ ssh root@{name}")),
        ("ok", format!("Connected to {name} (LXC, node-sh-01)")),
        ("", format!("Linux {name} 6.8.0-49-generic x86_64")),
        ("dim", "WebSSH ticket redeemed · TTL 60s · one-shot".to_string()),
        ("", format!("root@{name}:~# systemctl status nginx")),
        ("ok", "● nginx.service - A high performance Web server".to_string()),
        ("", "     Active: active (running) since Tue 2026-12-23 15:41:02 CST".to_string()),
        ("", "     Memory: 18.4M   Tasks: 4".to_string()),
        ("dim", format!("root@{name}:~#")),
    ];
    let total = script.len();
    use_resource(move || async move {
        for i in 0..total {
            sleep_ms(150).await;
            lines.set(i + 1);
        }
    });
    let shown = (lines)().clamp(1, total);
    let body: Vec<(usize, &'static str, String, bool)> = script
        .iter()
        .enumerate()
        .take(shown)
        .map(|(i, (tone, text))| (i, *tone, text.clone(), i + 1 == shown))
        .collect();

    rsx! {
        div { class: "card",
            div { class: "term",
                for (i, tone, text, fresh) in body {
                    TermLine { key: "{i}", i, tone, text, fresh }
                }
            }
            div { class: "tiny", style: "margin-top:var(--sp-3)",
                "示例数据：真实终端由 @xterm/xterm 6.0 通过 eyvescloud-ticket.<ticket> 子协议接管 DOM（F-4）。"
            }
        }
    }
}

#[component]
fn TermLine(i: usize, tone: &'static str, text: String, fresh: bool) -> Element {
    let cls = if fresh { "line m-slide-in fresh" } else { "line m-slide-in" };
    let style = format!("--i:{i};");
    rsx! {
        div {
            class: "{cls}",
            style: "{style}",
            span { class: "{tone}", "{text}" }
            if fresh {
                span { class: "m-caret", "▋" }
            }
        }
    }
}

#[component]
pub fn Login() -> Element {
    let mut app = use_context::<AppState>();
    let i18n = app.i18n();
    let mut busy = use_signal(|| false);
    let mut user = use_signal(String::new);
    let mut pass = use_signal(String::new);
    let nav = use_navigator();

    let title = i18n.t("login.title").to_string();
    let l_user = i18n.t("login.user").to_string();
    let l_pass = i18n.t("login.pass").to_string();
    let l_submit = i18n.t("login.submit").to_string();
    let ok_msg = i18n.t("act.start").to_string();
    let btn = if (busy)() { "…".to_string() } else { l_submit.clone() };

    rsx! {
        div { class: "login m-fade-in",
            div { class: "login-card card m-scale-in",
                div { class: "brand-mark big", "E" }
                h1 { "{title}" }
                p { class: "sub", "EyvesCloud v3.6.37 · Rust + Dioxus" }
                label { class: "field",
                    span { "{l_user}" }
                    input {
                        value: "{(user)()}",
                        oninput: move |e| user.set(e.value()),
                        placeholder: "root",
                    }
                }
                label { class: "field",
                    span { "{l_pass}" }
                    input {
                        r#type: "password",
                        value: "{(pass)()}",
                        oninput: move |e| pass.set(e.value()),
                        placeholder: "••••••••",
                    }
                }
                div { class: "altcha m-fade-in",
                    "ALTCHA 2.3.0 挑战占位（F-2：widget 直接操作 DOM，需 Custom Element 注册）"
                }
                button {
                    class: "btn primary wide m-press",
                    disabled: (busy)(),
                    onclick: move |_| {
                        busy.set(true);
                        let mut b = busy;
                        let n = nav.clone();
                        let mut s = app.session;
                        let msg = ok_msg.clone();
                        spawn(async move {
                            sleep_ms(600).await;
                            b.set(false);
                            s.set(Some(crate::state::Session::default()));
                            app.toast.set(Some(Toast { text: msg, level: ToastLevel::Ok, seq: 3 }));
                            let _ = n.push(Route::Dashboard {});
                        });
                    },
                    if (busy)() {
                        span { class: "spinner m-spin", "◌" }
                    }
                    "{btn}"
                }
                div { class: "tiny",
                    "由 Go 侧 serveSPAIndex 注入 __EYVES_ADMIN_PATH_VALUE__ / __EYVES_ADMIN_NONCE__（F-1）"
                }
            }
        }
    }
}

#[component]
pub fn Settings() -> Element {
    let mut app = use_context::<AppState>();
    let i18n = app.i18n();
    let mut replay = use_signal(|| 0u64);
    let session = (app.session)().clone();
    let role = session.as_ref().map(|s| s.role).unwrap_or(Role::SubUser);
    let base = session.map(|s| s.admin_base).unwrap_or_default();

    let theme = (app.theme)();
    let light_cls = if theme == Theme::Light { "chip m-press on" } else { "chip m-press" };
    let dark_cls = if theme == Theme::Dark { "chip m-press on" } else { "chip m-press" };
    let lang = (app.lang)();
    let lang_label = if lang == Lang::Zh { "English" } else { "中文" };
    let keys = fmt_int(app.i18n().len() as f64);
    let title = i18n.t("settings").to_string();
    let sub = i18n.t("settings.sub").to_string();
    let appearance = i18n.t("settings.appearance").to_string();
    let motion = i18n.t("settings.motion").to_string();
    let dict_keys = i18n.t("settings.dict").to_string();
    let light_label = format!("☀ {}", i18n.t("theme.light"));
    let dark_label = format!("🌙 {}", i18n.t("theme.dark"));
    let replay_label = format!("▶ {}", i18n.t("act.replay"));
    let replay_key = (replay)();

    rsx! {
        div { class: "m-route",
            PageHead { title, sub, actions: rsx! { } }
            div { class: "grid two",
                Card {
                    i: 0,
                    h3 { "{appearance}" }
                    div { class: "row",
                        button { class: "{light_cls}", onclick: move |_| app.theme.set(Theme::Light), "{light_label}" }
                        button { class: "{dark_cls}", onclick: move |_| app.theme.set(Theme::Dark), "{dark_label}" }
                        span { class: "spacer" }
                        button {
                            class: "chip m-press",
                            onclick: move |_| {
                                app.lang.set(if (app.lang)() == Lang::Zh { Lang::En } else { Lang::Zh });
                            },
                            "{lang_label}"
                        }
                    }
                    div { class: "divider" }
                    div { class: "kv",
                        KeyVal { k: "admin base".to_string(), v: base }
                        KeyVal { k: "role".to_string(), v: format!("{role:?}") }
                        KeyVal { k: dict_keys, v: keys }
                    }
                }
                Card {
                    i: 1,
                    h3 { "{motion}" }
                    div { class: "row", style: "margin-bottom:var(--sp-3)",
                        button {
                            class: "btn sm m-press",
                            onclick: move |_| replay.with_mut(|r| *r += 1),
                            "{replay_label}"
                        }
                        span { class: "tiny", "fade-up / scale-in / slide-in / pop / row stagger" }
                    }
                    // Single-item keyed loop: rsx only allows `key` on the first node
                    // of a block or of a loop body, and bumping the key is what forces
                    // the demo tiles to remount so their entrance animations replay.
                    for seed in [replay_key] {
                        div { key: "{seed}", class: "demo-grid",
                            div { class: "demo m-fade-up", style: "--i:0;", "fade-up" }
                            div { class: "demo m-scale-in", style: "--i:1;", "scale-in" }
                            div { class: "demo m-slide-in", style: "--i:2;", "slide-in" }
                            div { class: "demo m-pop", style: "--i:3;", "pop" }
                            div { class: "demo m-row-in", style: "--i:4;", "row-in" }
                            div { class: "demo m-fade-in", style: "--i:5;", "fade-in" }
                        }
                    }
                    div { class: "divider" }
                    div { class: "row wrap",
                        span { class: "pill ok m-live", div { class: "dot" }, "running" }
                        span { class: "pill warn m-pending", div { class: "dot" }, "building" }
                        div { class: "m-bar-track", style: "flex:1;min-width:120px", div { class: "m-bar-fill" } }
                    }
                }
            }
        }
    }
}

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    // The Routable derive builds each variant's props from the matched URL, so the
    // catch-all component has to accept `segments` even though the page ignores it.
    let _ = &segments;
    let app = use_context::<AppState>();
    let msg = app.t("notfound");
    rsx! {
        div { class: "empty m-fade-up",
            span { "404" }
            div { "{msg}" }
        }
    }
}
