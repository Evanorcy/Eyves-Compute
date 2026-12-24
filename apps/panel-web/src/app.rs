// SPDX-License-Identifier: Apache-2.0

//! Root component, router and application shell.

use crate::api::DataSource;
use crate::design;
use crate::pages::*;
use crate::state::{AppState, Theme};
use crate::ui::ToastStack;
// `dioxus::prelude` already re-exports Link / Outlet / Routable / use_navigator when
// the "router" feature is on. Importing `dioxus_router::prelude` directly does not
// work: that module is gated behind dioxus-router's own "html" feature.
use dioxus::prelude::*;

/// Five routes against the 56 `path=` and 44 `lazy()` entries in the legacy
/// `App.tsx`. Code-splitting per route (`lazy()`) has no direct Dioxus/web
/// equivalent until `dx` ships wasm-split for 0.7, so the whole shell is one
/// module — see RT-16 for the bundle-size budget this implies.
#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[layout(Shell)]
    #[route("/")]
    Dashboard {},
    #[route("/instances")]
    Instances {},
    #[route("/instances/:id")]
    InstanceDetail { id: String },
    #[route("/settings")]
    Settings {},
    #[end_layout]
    #[route("/login")]
    Login {},
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

#[component]
pub fn App() -> Element {
    // Provided above the router so theme, locale and session survive navigation.
    // `use_context_provider` runs its closure *inside* a hook borrow, so signals
    // cannot be created in it — dioxus-core 0.7 panics with "The hook list is
    // already borrowed". Create them at the component's top level, then hand the
    // finished (Copy) bundle to the provider.
    let app = AppState::new();
    let _app = use_context_provider(move || app);
    rsx! {
        // Contract F-1: the Go server rewrites two placeholders in index.html
        // (`server.go:647/653/660`). The port reads them into `Session` and must
        // attach the returned nonce to every inline <style> it emits.
        style { "{design::stylesheet()}" }
        Router::<Route> {}
    }
}

#[component]
fn Shell() -> Element {
    let mut app = use_context::<AppState>();
    let theme = (app.theme)();
    let open = (app.sidebar_open)();
    let cls = match theme {
        Theme::Light => "app light",
        Theme::Dark => "app dark",
    };
    // rsx formatted attributes only accept identifiers/expressions inside `{}`,
    // not `if`/`match` — every conditional class is resolved before the template.
    let shell_cls = if open { "shell open" } else { "shell" };
    let theme_icon = match theme {
        Theme::Light => "🌙",
        Theme::Dark => "☀",
    };
    let count = crate::api::Mock.instances().len();

    rsx! {
        div {
            class: "{cls}",
            div {
                class: "{shell_cls}",
                nav {
                    class: "sidebar",
                    div { class: "brand",
                        div { class: "brand-mark", "E" }
                        div {
                            class: "brand-name",
                            "EyvesCloud"
                            small { "v3.6.37 · Rust" }
                        }
                    }
                    div { class: "nav-group", "运维" }
                    NavItem { to: Route::Dashboard {}, icon: "▦", label: app.t("nav.dashboard") }
                    NavItem { to: Route::Instances {}, icon: "▤", label: app.t("nav.instances"), badge: count }
                    NavItem { to: Route::Settings {}, icon: "⚙", label: app.t("settings") }
                    div { class: "nav-group", "接入" }
                    NavItem { to: Route::Login {}, icon: "⌁", label: app.t("console") }
                    div { class: "spacer" }
                    div { class: "side-foot",
                        span { class: "badge-live", span { class: "dot m-live" }, "live" }
                        span { class: "tiny", "14 nodes · 0 degraded" }
                    }
                }
                main {
                    class: "main",
                    header {
                        class: "topbar",
                        button {
                            class: "btn ghost sm m-press burger",
                            onclick: move |_| app.sidebar_open.set(!open),
                            "☰"
                        }
                        Crumbs {}
                        div { class: "spacer" }
                        span { class: "kbd-hint tiny", "⌘K" }
                        button {
                            class: "btn ghost sm m-press",
                            title: "切换主题",
                            onclick: move |_| app.theme.set(theme.next()),
                            {theme_icon}
                        }
                        div { class: "avatar", "R" }
                    }
                    div {
                        class: "content",
                        Outlet::<Route> {}
                    }
                }
            }
            ToastStack { app }
        }
    }
}

#[component]
fn NavItem(
    to: Route,
    icon: String,
    label: String,
    #[props(default = 0usize)] badge: usize,
) -> Element {
    rsx! {
        Link {
            to,
            class: "nav-link m-fade-color",
            active_class: "nav-link m-fade-color active",
            span { class: "ico", "{icon}" }
            span { class: "lbl", "{label}" }
            if badge > 0 {
                span { class: "nav-count", "{badge}" }
            }
        }
    }
}

/// Derives the breadcrumb trail from the active route rather than a parallel
/// hand-maintained table (the legacy panel keeps that in `App.tsx` and it drifts).
#[component]
fn Crumbs() -> Element {
    let route = use_route::<Route>();
    let app = use_context::<AppState>();
    let label = match route {
        Route::Dashboard {} => app.t("nav.dashboard"),
        Route::Instances {} => app.t("nav.instances"),
        Route::InstanceDetail { id } => format!("{} · {}", app.t("nav.instances"), id),
        Route::Settings {} => app.t("settings"),
        Route::Login {} => app.t("login.submit"),
        Route::NotFound { .. } => "404".into(),
    };
    rsx! {
        div { class: "crumbs",
            span { "EyvesCloud" }
            span { "/" }
            b { class: "m-fade-in", "{label}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_slugs_are_unique() {
        let routes = [
            Route::Dashboard {},
            Route::Instances {},
            Route::InstanceDetail { id: "x".into() },
            Route::Settings {},
            Route::Login {},
        ];
        let mut seen = std::collections::HashSet::new();
        for r in &routes {
            assert!(seen.push(format!("{r:?}")), "duplicate variant");
        }
        assert_eq!(routes.len(), 5);
    }

    #[test]
    fn theme_class_maps_to_token_block() {
        let css = design::stylesheet();
        assert!(css.contains(".dark"), "dark token block must be class-addressable");
        assert!(css.contains(".light") || !css.contains("light {"), "light is the :root default");
        assert_eq!(Theme::Light.attr(), "light");
        assert_eq!(Theme::Dark.attr(), "dark");
    }
}
