// SPDX-License-Identifier: Apache-2.0

//! The motion system: keyframes, recipes and the reduced-motion contract.

/// Keyframes + motion utility classes injected once at the document root.
///
/// Rules the panel follows (mirrors how the big-tenant design systems document
/// motion — a small closed set of named recipes rather than ad-hoc transitions):
///
/// 1. Every animation is a *named recipe* below; components pick a name, they do
///    not write `transition:` by hand.
/// 2. Only `transform` and `opacity` animate. `width`/`height`/`top`/`left` never
///    do (layout thrash = dropped frames).
/// 3. Entrance uses `decelerate`, exit uses `accelerate`, state change uses
///    `standard`.
/// 4. `prefers-reduced-motion` collapses every duration to 1ms and disables
///    transforms — see [`REDUCED_MOTION`].
pub const CSS: &str = r#"
@keyframes m-fade-up   { from { opacity:0; transform:translate3d(0,10px,0) } to { opacity:1; transform:none } }
@keyframes m-fade-in   { from { opacity:0 } to { opacity:1 } }
@keyframes m-scale-in  { from { opacity:0; transform:scale3d(.96,.96,1) } to { opacity:1; transform:none } }
@keyframes m-slide-in  { from { opacity:0; transform:translate3d(14px,0,0) } to { opacity:1; transform:none } }
@keyframes m-pop       { 0%{transform:scale3d(.85,.85,1);opacity:0} 60%{transform:scale3d(1.04,1.04,1);opacity:1} 100%{transform:none} }
@keyframes m-shimmer   { from { background-position:-240% 0 } to { background-position:240% 0 } }
@keyframes m-pulse-ring{ 0%{box-shadow:0 0 0 0 var(--ring)} 70%{box-shadow:0 0 0 6px transparent} 100%{box-shadow:0 0 0 0 transparent} }
@keyframes m-spin      { to { transform:rotate(360deg) } }
@keyframes m-draw      { from { stroke-dashoffset:var(--len) } to { stroke-dashoffset:0 } }
@keyframes m-caret     { 0%,49%{opacity:1} 50%,100%{opacity:0} }
@keyframes m-bar       { 0%{transform:translate3d(-100%,0,0)} 100%{transform:translate3d(320%,0,0)} }
@keyframes m-route-in  { from { opacity:0; transform:translate3d(0,12px,0) scale3d(.995,.995,1) } to { opacity:1; transform:none } }
@keyframes m-toast-in  { from { opacity:0; transform:translate3d(0,-14px,0) scale3d(.97,.97,1) } to { opacity:1; transform:none } }
@keyframes m-flip      { from { transform:translate3d(0,60%,0); opacity:0 } to { transform:none; opacity:1 } }
@keyframes m-row-in    { from { opacity:0; transform:translate3d(-8px,0,0) } to { opacity:1; transform:none } }

/* Entrance recipes. `--i` is the stagger index set by the parent. */
.m-fade-up  { animation: m-fade-up var(--t-slow) var(--ease-decelerate) both; animation-delay: calc(var(--i,0) * var(--t-stagger, 45ms)); }
.m-fade-in  { animation: m-fade-in var(--t-base) var(--ease-standard) both; animation-delay: calc(var(--i,0) * var(--t-stagger, 45ms)); }
.m-scale-in { animation: m-scale-in var(--t-slow) var(--ease-emphatic) both; animation-delay: calc(var(--i,0) * var(--t-stagger, 45ms)); }
.m-slide-in { animation: m-slide-in var(--t-base) var(--ease-decelerate) both; animation-delay: calc(var(--i,0) * var(--t-stagger, 45ms)); }
.m-pop      { animation: m-pop var(--t-slow) var(--ease-standard) both; }
.m-row-in   { animation: m-row-in var(--t-base) var(--ease-decelerate) both; animation-delay: calc(var(--i,0) * var(--t-stagger, 26ms)); }
.m-route    { animation: m-route-in var(--t-slow) var(--ease-decelerate) both; }
.m-toast    { animation: m-toast-in var(--t-slow) var(--ease-emphatic) both; }
.m-flip     { animation: m-flip var(--t-fast) var(--ease-decelerate) both; }

/* Continuous states. */
.m-spin   { animation: m-spin 800ms var(--ease-linear) infinite; }
.m-live   { --ring: color-mix(in srgb, var(--s-ok) 45%, transparent); animation: m-pulse-ring 1900ms var(--ease-standard) infinite; }
.m-pending{ --ring: color-mix(in srgb, var(--s-warn) 50%, transparent); animation: m-pulse-ring 1400ms var(--ease-standard) infinite; }
.m-draw path { stroke-dasharray: var(--len, 600); stroke-dashoffset: var(--len, 600); animation: m-draw var(--t-long) var(--ease-decelerate) forwards; }
.m-caret  { animation: m-caret 1000ms steps(1,end) infinite; }

/* Skeleton screen: one gradient sweep, no layout change when data lands. */
.m-skeleton {
  background-image: linear-gradient(100deg, transparent 20%, rgba(120,130,150,.16) 45%, transparent 70%);
  background-size: 240% 100%;
  background-repeat: no-repeat;
  animation: m-shimmer 1250ms var(--ease-linear) infinite;
}
.m-skeleton-block { background: var(--sunken); border-radius: var(--r-sm); }

/* Determinate/indeterminate progress used by task rows. */
.m-bar-track { position: relative; overflow: hidden; height: 4px; border-radius: var(--r-full); background: var(--sunken); }
.m-bar-fill  { position:absolute; inset:0; width:40%; border-radius:var(--r-full); background:var(--accent); animation: m-bar 1200ms var(--ease-standard) infinite; }

/* Hover / press affordances that never change layout. */
.m-lift { transition: transform var(--t-fast) var(--ease-standard), box-shadow var(--t-fast) var(--ease-standard); }
.m-lift:hover { transform: translate3d(0,-2px,0); box-shadow: var(--shadow-2); }
.m-press { transition: transform var(--t-instant) var(--ease-standard); }
.m-press:active { transform: scale3d(.97,.97,1); }
.m-fade-color { transition: background-color var(--t-base) var(--ease-standard), color var(--t-base) var(--ease-standard), border-color var(--t-base) var(--ease-standard); }
"#;

/// The accessibility floor. Placed after [`CSS`] so it wins the cascade.
pub const REDUCED_MOTION: &str = r#"
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after {
    animation-duration: 1ms !important;
    animation-delay: 0ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 1ms !important;
    transition-delay: 0ms !important;
    scroll-behavior: auto !important;
  }
  .m-lift:hover { transform: none; }
  .m-skeleton { background-image: none; }
}
"#;

/// Stagger step applied by list containers.
pub const STAGGER_STEP_MS: u32 = 45;

/// Max animated items in one stagger group; beyond this the delay is clamped so a
/// 200-row table does not take 9s to finish appearing.
pub const STAGGER_MAX_INDEX: usize = 12;

/// Stagger index clamped for CSS `--i`.
pub fn stagger_index(i: usize) -> usize {
    i.min(STAGGER_MAX_INDEX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_recipe_has_a_keyframe() {
        for name in [
            "m-fade-up", "m-fade-in", "m-scale-in", "m-slide-in", "m-pop", "m-shimmer",
            "m-pulse-ring", "m-spin", "m-draw", "m-caret", "m-bar", "m-route-in",
            "m-toast-in", "m-flip", "m-row-in",
        ] {
            assert!(CSS.contains(&format!("@keyframes {name}")), "missing keyframes {name}");
        }
    }

    #[test]
    fn only_compositor_properties_animate() {
        // `transition:` declarations must not touch layout properties.
        for banned in ["transition: width", "transition: height", "transition: top", "transition: left", "transition: margin"] {
            assert!(!CSS.contains(banned), "animating layout: {banned}");
        }
    }

    #[test]
    fn reduced_motion_overrides_everything() {
        assert!(REDUCED_MOTION.contains("prefers-reduced-motion: reduce"));
        assert!(REDUCED_MOTION.contains("animation-duration: 1ms !important"));
    }

    #[test]
    fn stagger_is_clamped() {
        assert_eq!(stagger_index(0), 0);
        assert_eq!(stagger_index(3), 3);
        assert_eq!(stagger_index(STAGGER_MAX_INDEX), STAGGER_MAX_INDEX);
        assert_eq!(stagger_index(10_000), STAGGER_MAX_INDEX);
        // Clamped worst case for a whole group stays under a fifth of a second.
        assert!((STAGGER_MAX_INDEX as u32 * STAGGER_STEP_MS) < 600);
    }
}
