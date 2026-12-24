# panel-web

The control-panel front end of the EyvesCloud v3.6.37 Rust port (**Apache-2.0**): a Dioxus
rebuild of `frontend/` (React 19.2.8 — 95 files / 66,617 lines, of which `pages/ContainerDetail.tsx`
alone is 7,969). It is the only workspace member under `apps/`, and per **C-85** it is *not* part
of the backend dependency graph: it may depend on crates, no crate may depend on it.

Host dependencies are `eyves-core` + `serde` + `serde_json` only; the renderer stack
(`dioxus` 0.7.10, `wasm-bindgen`, `js-sys`, `web-sys`) is `cfg(target_arch = "wasm32")` because
`dioxus-web` does not compile for non-wasm targets at all. `cargo test -p panel-web` therefore
runs on x86 (**23 tests**) while `cargo build --target wasm32-unknown-unknown` ships the UI.

## What lives here

12 files / 2,774 source lines. Layering is enforced by the module graph, not by convention —
strictly downward: `pages → ui → design/runtime`, `pages → api`, `pages → state`; nothing imports
`pages`, and `design` imports nothing. That is the structure PR-11 asked the React code for and
never got.

| module | lines | layer | note |
|---|---:|---|---|
| `pages.rs` | 778 | pages | wasm-only. Every page mounts identically: skeleton first, then a staggered entrance, and swapping the two must not move a single box |
| `design/tokens.rs` | 316 | design | 10 tables (neutrals 11, brand 7, status 10/5 dark, spacing 10, radii 5, durations 6, easings 5, two font stacks) → `css_vars()` emits **82** distinct custom properties (54 table values + 2 font stacks + 7 type steps + 19 semantic aliases; the dark block overrides the 19 aliases and 5 status inks). `luminance`/`contrast`/`hue` are Rust so contrast is asserted, not eyeballed |
| `design/base.rs` | 256 | design | shell + component CSS, refers to tokens only |
| `state.rs` | 286 | state | session, theme, locale — the three pieces of global state; upstream kept them as module-level mutable singletons (`utils/panelPath.ts`, `utils/i18n.ts`) |
| `api.rs` | 273 | api | view models + `DataSource` trait, `mock` behind a feature |
| `ui.rs` | 239 | ui | wasm-only. Every component *is* or composes a motion recipe; none writes `transition:` inline |
| `app.rs` | 203 | app | wasm-only. Router + shell (sidebar, topbar, breadcrumbs, toast layer): **6** route variants (5 + a `/:..segments` catch-all) against upstream's 56 `path=` and 44 `lazy()` entries in `App.tsx` |
| `runtime.rs` | 152 | runtime | easing + frame clock + number formatting. `FRAME_MS = 16` (~60 fps), `FRAMES_SLOW = 20` (the 320 ms token) |
| `design/motion.rs` | 140 | design | **16** keyframes, **21** `.m-*` recipe classes, **3** `prefers-reduced-motion` blocks |
| `lib.rs` | 68 | — | module table + the wasm cfg boundary + the panic hook |
| `design/mod.rs` | 56 | design | `stylesheet()`: tokens → base → motion → reduced-motion, last so it wins the cascade |
| `main.rs` | 7 | — | `wasm-bindgen(start)` trampoline |

Why Rust-owned CSS instead of upstream's Tailwind 3.4.15: the Dioxus renderer has no JIT class
scanner, so build-time class extraction cannot see classes produced at runtime. A token table
compiled into the binary is smaller *and* checkable.

`state.rs` also drops a behaviour rather than porting it: upstream i18n is a **greedy Chinese
substring replacer** (`translateText` at `utils/i18n.ts:4593`, greedy pass at `:4660-4690`) —
any CJK run inside a rendered string gets swapped, which is why 154 backend error strings exist as
dictionary keys and why `errMessage` (`utils/apiError.ts:10-29`) can leak half-translated Chinese
onto screen. The port does keyed lookup over **56** entries (floor asserted at 40 so a screen
cannot ship an unlocalised label by accident); anything unkeyed renders verbatim instead of being
partly translated.

## Contract surface

No CSV corpus and no Go oracle: this is a rewrite, not a port, so there is no Go function to be
byte-identical to. Evidence is **23 host tests** across `api`(2) `design/mod`(3)
`design/motion`(4) `design/tokens`(6) `runtime`(4) `state`(4) — cascade order, recipe closure,
token contrast, i18n key hygiene (no key maps to itself, zh contains CJK, en is pure ASCII),
formatter output, and the `Theme`/`Role` rules.

The API side is pinned elsewhere: `eyves-http/tests/route_table.csv` holds all **341**
`HandleFunc` registrations, and the **222** v2 routes are in the harness table
`/tmp/eyves-impl/tools/route-table-v2.csv` — that file is also what `GET /api/v2/openapi.json`
(`internal/api/apiv2_openapi.go:457`) is generated from, which is why the view models in `api.rs`
are meant to be *generated*, not hand-written. Until **RT-12** closes (the shipped docs cover 20 of
222 endpoints), `mock` stays the default feature so the shell can be built and screenshotted
without a backend.

## Open items owned here

- **RD-10** — how the bundle reaches the browser is undecided: `eyves-http`'s `spa.rs` is pinned
  for placeholder/nonce injection, not for where the bytes come from.
- **RT-12** — generated OpenAPI → generated view models. Today's `api.rs` types are a hand-written
  subset.
- **RT-9** — panel-side route *matching* for the 47 subtree patterns is RS-08's subject; `app.rs`
  has 6 route variants, not 341, and the mapping between them is not written down yet.
- i18n coverage: 56 keys against upstream's 154 error strings — the screens reach the rest as
  verbatim Chinese on purpose rather than by accident, and that trade is recorded here so nobody
  mistakes it for a finished translator.

## Ground rules for adding to this app

- A raw hex colour or a hand-written `transition:` in a component is a review defect, not a style
  choice: pick a token and a recipe.
- `design` imports nothing; nothing imports `pages`. A new shared component goes in `ui.rs`, a new
  decision about *appearance* goes in `tokens.rs`.
- Keep host-testable logic out of the `cfg(target_arch = "wasm32")` modules — if it can be tested
  without a renderer, it should be.
- Do not reintroduce substring translation (**RD-25**): keyed lookup, verbatim fallback.
- `mock` is a development default, not a data layer. A new screen must go through `DataSource` so
  turning the feature off proves the call path exists.
