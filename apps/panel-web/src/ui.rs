// SPDX-License-Identifier: Apache-2.0

//! Reusable components. Every one of them either *is* a motion recipe or composes
//! one; none of them write `transition:` inline.

use crate::api::InstanceStatus;
use crate::runtime::*;
use crate::state::{AppState, ToastLevel};
use dioxus::prelude::*;

/// Stagger index → the `--i` custom property consumed by `.m-*` recipes.
fn idx(i: usize) -> String {
    format!("--i:{};", stagger(i))
}

fn stagger(i: usize) -> usize {
    i.min(crate::design::motion::STAGGER_MAX_INDEX)
}

/// Surface card that fades up on mount.
#[component]
pub fn Card(
    i: usize,
    children: Element,
    #[props(default = String::new())] extra_class: String,
) -> Element {
    rsx! {
        div {
            class: "{extra_class} card m-fade-up m-lift",
            style: "{idx(i)}",
            {children}
        }
    }
}

/// Headline that stays put while its numbers roll.
#[component]
pub fn CountUp(target: f64, decimals: u8, #[props(default = String::new())] suffix: String) -> Element {
    let mut shown = use_signal(|| 0f64);
    // Deliberately not `use_effect`: reading `shown` inside a reactive effect would
    // resubscribe on every frame and loop forever. `use_resource` runs once per
    // change of the *props* it captures, and writes are not subscriptions.
    use_resource(move || async move {
        for f in 1..=FRAMES_SLOW {
            let t = f as f64 / FRAMES_SLOW as f64;
            shown.set(tween(0.0, target, t));
            sleep_ms(FRAME_MS).await;
        }
        shown.set(target);
    });
    rsx! {
        span {
            class: "kpi-value",
            "{fmt_fixed((shown)(), decimals)}"
            span { class: "unit", "{suffix}" }
        }
    }
}

/// Bar sparkline. Heights are `scaleY` transforms, so the draw-in never triggers
/// layout.
#[component]
pub fn Sparkline(series: Vec<f64>, height: u32, tone: String) -> Element {
    let max = series.iter().copied().fold(f64::MIN, f64::max).max(1.0);
    let min = series.iter().copied().fold(f64::MAX, f64::min);
    let span = (max - min).max(f64::EPSILON);
    rsx! {
        div {
            class: "bars",
            style: "height:{height}px",
            for (i, v) in series.into_iter().enumerate() {
                div {
                    key: "{i}",
                    class: "bar {tone}",
                    style: "transform:scaleY({((v - min) / span * 0.86 + 0.14).clamp(0.06, 1.0)}); transition-delay:{i * 14}ms",
                }
            }
        }
    }
}

#[component]
pub fn Delta(pct: f64) -> Element {
    let up = pct >= 0.0;
    let cls = if up { "kpi-delta up" } else { "kpi-delta down" };
    let text = format!("{}{}%", if up { "▲ " } else { "▼ " }, fmt_fixed(pct.abs(), 1));
    rsx! {
        span { class: "{cls}", "{text}" }
    }
}

/// Status pill: transitional states get the pulse ring, terminal ones stay still.
#[component]
pub fn StatusPill(status: InstanceStatus, label: String) -> Element {
    let live = match status {
        InstanceStatus::Starting | InstanceStatus::Building => " m-pending",
        InstanceStatus::Running => " m-live",
        _ => "",
    };
    rsx! {
        span { class: "{status.pill_class()}{live}", div { class: "dot" } "{label}" }
    }
}

/// Skeleton placeholder matching the card it will be replaced by — same box, so
/// the swap does not move anything.
#[component]
pub fn SkeletonCard(i: usize, lines: u32) -> Element {
    rsx! {
        div {
            class: "card m-fade-in",
            style: "{idx(i)}",
            div { class: "m-skeleton m-skeleton-block", style: "height:12px;width:38%;margin-bottom:14px" }
            div { class: "m-skeleton m-skeleton-block", style: "height:28px;width:62%;margin-bottom:14px" }
            for l in 0..lines {
                div { key: "{l}", class: "m-skeleton m-skeleton-block", style: "height:9px;width:{70 - l as usize * 12}%;margin-bottom:8px" }
            }
        }
    }
}

#[component]
pub fn SkeletonRow(i: usize) -> Element {
    rsx! {
        tr {
            key: "sk-{i}",
            style: "{idx(i)}",
            for w in [46, 22, 18, 14] {
                td {
                    div { class: "m-skeleton m-skeleton-block", style: "height:11px;width:{w}%" }
                }
            }
        }
    }
}

/// rsx formatted attributes only accept identifiers and expressions inside `{}`,
/// so every conditional class name is computed in plain Rust first.
fn tab_class(i: usize, on: usize) -> String {
    if i == on {
        "tab m-fade-color on".to_string()
    } else {
        "tab m-fade-color".to_string()
    }
}

/// Segmented tabs with a sliding underline. The ink moves with `transform` only —
/// no measuring, no layout animation.
#[component]
pub fn Tabs(tabs: Vec<String>, on: usize, set: EventHandler<usize>) -> Element {
    let n = tabs.len().max(1);
    rsx! {
        div {
            class: "tabs",
            for (i, t) in tabs.into_iter().enumerate() {
                button {
                    key: "{i}",
                    class: tab_class(i, on),
                    onclick: move |_| set.call(i),
                    "{t}"
                }
            }
            div {
                class: "tab-ink",
                style: "width:{100.0 / n as f64}%;transform:translate3d({on as f64 * 100.0}%,0,0)",
            }
        }
    }
}

/// Determinate progress for task rows; the fill uses scaleX so width changes are
/// compositor-only.
#[component]
pub fn Progress(pct: u8, tone: &'static str) -> Element {
    let fill = format!("p-fill p-fill-{tone}");
    let scale = format!("transform:scaleX({})", pct.min(100) as f64 / 100.0);
    rsx! {
        div {
            class: "m-bar-track",
            style: "flex:1",
            div { class: "{fill}", style: "{scale}" }
        }
        span { class: "tiny num", style: "min-width:34px", "{pct}%" }
    }
}

#[component]
pub fn ToastStack(app: AppState) -> Element {
    let t = (app.toast)().clone();
    rsx! {
        div {
            class: "toasts",
            if let Some(t) = t {
                div {
                    key: "{t.seq}",
                    class: "toast m-toast toast-{level_class(t.level)}",
                    "{t.text}"
                }
            }
        }
    }
}

fn level_class(l: ToastLevel) -> &'static str {
    match l {
        ToastLevel::Info => "info",
        ToastLevel::Ok => "ok",
        ToastLevel::Warn => "warn",
        ToastLevel::Err => "err",
    }
}

/// Circular gauge for CPU/memory percent, animated with `stroke-dashoffset`.
#[component]
pub fn Gauge(pct: f64, label: String) -> Element {
    let r = 26.0;
    let c = 2.0 * std::f64::consts::PI * r;
    let dash = c * (pct.clamp(0.0, 100.0) / 100.0);
    let tone = if pct > 85.0 { "err" } else if pct > 65.0 { "warn" } else { "ok" };
    rsx! {
        div {
            class: "gauge",
            svg {
                view_box: "0 0 64 64",
                width: "64",
                height: "64",
                circle { cx: "32", cy: "32", r: "26", class: "g-track" }
                circle {
                    cx: "32", cy: "32", r: "26",
                    class: "g-fill g-{tone}",
                    stroke_dasharray: "{dash} {c - dash}",
                    stroke_dashoffset: "{c * 0.25}",
                }
            }
            div { class: "g-text", "{fmt_fixed(pct, 0)}", span { class: "g-unit", "%" } }
            div { class: "tiny", "{label}" }
        }
    }
}
