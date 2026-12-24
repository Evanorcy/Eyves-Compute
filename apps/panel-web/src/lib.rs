// SPDX-License-Identifier: Apache-2.0
//
// EyvesCloud control panel — Rust + Dioxus rebuild of `frontend/` (React 19.2.8,
// 95 files / 66,617 lines). Provenance and licence notes: see NOTICE.

//! # Architecture
//!
//! ```text
//!   pages      route targets, own their loading / empty / error state
//!   ui         component library — every component is or composes a motion recipe
//!   app        router + shell (sidebar, topbar, breadcrumbs, toast layer)
//!   state      session, theme, locale   (replaces panelPath.ts / i18n.ts globals)
//!   api        view models + data source (mock today, /api/v2 tomorrow)
//!   design     tokens → base CSS → motion recipes → reduced-motion floor
//!   runtime    easing, frame clock, number formatting
//! ```
//!
//! Dependency direction is strictly downward: `pages → ui → design/runtime`,
//! `pages → api`, `pages → state`. Nothing imports `pages`. `design` imports
//! nothing. This mirrors the layering the manual's PR-11 asked of the React code
//! but which `pages/ContainerDetail.tsx` (7,969 lines) never had.

pub mod api;
pub mod design;
pub mod runtime;
pub mod state;

// The renderer stack is wasm-only: `dioxus-web` 0.7.10 does not compile for the
// host (its web-sys feature requests are target-gated, so `Window::location` is
// missing on x86_64). Keeping the component tree behind cfg means `cargo test -p
// panel-web` still runs the token / i18n / formatter / view-model suites on the
// host while `cargo build --target wasm32-unknown-unknown` ships the UI.
#[cfg(target_arch = "wasm32")]
pub mod app;
#[cfg(target_arch = "wasm32")]
pub mod pages;
#[cfg(target_arch = "wasm32")]
pub mod ui;

#[cfg(target_arch = "wasm32")]
pub use app::{App, Route};

/// wasm-bindgen entry point: the generated JS shim calls this on module start.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    install_panic_hook();
    dioxus::launch(App);
}

/// Routes a Rust panic to the devtools console.
///
/// Without this a wasm build fails as a bare `RuntimeError: unreachable` and the
/// actual message — plus the `file:line` — never reaches the page, which is the
/// single most annoying thing about debugging a wasm front end. Costs one hook and
/// `js_sys::console`, no extra crate.
#[cfg(target_arch = "wasm32")]
fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let where_ = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "<unknown>".into());
        let _ = web_sys::console::log_1(
            &wasm_bindgen::JsValue::from_str(&format!("panel-web panic at {where_}: {info}")),
        );
    }));
}
