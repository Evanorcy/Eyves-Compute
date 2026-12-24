// SPDX-License-Identifier: Apache-2.0

//! EyvesCloud panel — the single source of truth for visual decisions.
//!
//! Every colour, spacing step, radius, shadow and duration lives here and is
//! emitted as CSS custom properties. Components may only reference tokens; a raw
//! hex value in a component is a review defect (gate FE-G4).
//!
//! Why Rust-owned CSS instead of Tailwind (upstream ships tailwind 3.4.15):
//! the Dioxus renderer has no JIT class scanner, so build-time class extraction
//! cannot see classes produced at runtime. A token table compiled into the
//! binary is both smaller and verifiable (`tokens.rs` tests assert contrast).

/// Neutral ramp — tuned so `n-500` sits at ~4.5:1 against `n-0` in light theme.
pub const NEUTRALS: [(&str, &str); 11] = [
    ("n-0", "#ffffff"),
    ("n-50", "#f7f8fa"),
    ("n-100", "#eef0f4"),
    ("n-200", "#dfe3ea"),
    ("n-300", "#c6ccd7"),
    ("n-400", "#9aa3b2"),
    ("n-500", "#6b7383"),
    ("n-600", "#4c5361"),
    ("n-700", "#343a46"),
    ("n-800", "#1f242e"),
    ("n-900", "#12161d"),
];

/// Brand ramp — indigo, matches the existing panel accent closely enough that the
/// rebuild does not read as a rebrand.
pub const BRAND: [(&str, &str); 7] = [
    ("b-50", "#eef1ff"),
    ("b-100", "#dbe1ff"),
    ("b-300", "#a5b2ff"),
    ("b-500", "#5b6cff"),
    ("b-600", "#4553e6"),
    ("b-700", "#3540b8"),
    ("b-900", "#1c2258"),
];

/// Status colours used by instance pills, task rows and alert cards.
///
/// These are the **light** values. `STATUS_DARK` overrides the ink (not the soft
/// fill) in the dark block, because a single mid-tone cannot clear 4.5:1 against
/// both `#ffffff` and `#171c24` — see `status_inks_clear_aa_on_their_own_surface`.
pub const STATUS: [(&str, &str); 10] = [
    ("ok", "#15803d"),
    ("ok-soft", "#dcfce7"),
    ("warn", "#b45309"),
    ("warn-soft", "#fef3c7"),
    ("err", "#b91c1c"),
    ("err-soft", "#fee2e2"),
    ("info", "#0369a1"),
    ("info-soft", "#e0f2fe"),
    ("idle", "#546174"),
    ("idle-soft", "#f1f5f9"),
];

/// Dark-theme status inks. Same hue families, lifted two steps so the pill text
/// clears AA against `--surface` and against its own dark soft fill.
pub const STATUS_DARK: [(&str, &str); 5] = [
    ("ok", "#4ade80"),
    ("warn", "#fbbf24"),
    ("err", "#f87171"),
    ("info", "#38bdf8"),
    ("idle", "#94a3b8"),
];

/// Emit the `:root` / `[data-theme=dark],.app.dark` custom property blocks.
pub fn css_vars() -> String {
    let mut out = String::with_capacity(4096);
    out.push_str(":root {\n color-scheme: light;\n");
    for (k, v) in NEUTRALS.iter().chain(BRAND.iter()) {
        out.push_str(&format!("  --{k}: {v};\n"));
    }
    for (k, v) in STATUS {
        out.push_str(&format!("  --s-{k}: {v};\n"));
    }
    for (space, px) in SPACING {
        out.push_str(&format!("  --sp-{space}: {px};\n"));
    }
    for (r, px) in RADII {
        out.push_str(&format!("  --r-{r}: {px};\n"));
    }
    for (d, ms) in DURATIONS {
        out.push_str(&format!("  --t-{d}: {ms};\n"));
    }
    for (e, curve) in EASINGS {
        out.push_str(&format!("  --ease-{e}: {curve};\n"));
    }
    out.push_str(&format!(
        "  --font-sans: {FONT_SANS};\n  --font-mono: {FONT_MONO};\n  --fs-100: 12px;\n  --fs-200: 13px;\n  \
         --fs-300: 14px;\n  --fs-400: 16px;\n  --fs-500: 20px;\n  --fs-600: 26px;\n  --fs-700: 34px;\n"
    ));
    // Semantic aliases (light).
    out.push_str(
        "  --surface: var(--n-0);\n  --canvas: var(--n-50);\n  --raised: var(--n-0);\n  \
         --sunken: var(--n-100);\n  --text-1: var(--n-900);\n  --text-2: var(--n-500);\n  \
         --text-3: var(--n-400);\n  --text-inv: var(--n-0);\n  --line: var(--n-200);\n  \
         --line-strong: var(--n-300);\n  --accent: var(--b-500);\n  --accent-soft: var(--b-50);\n  \
         --accent-ink: var(--b-700);\n  --focus: var(--b-500);\n  \
         --shadow-1: 0 1px 2px rgba(18,22,29,.06), 0 1px 3px rgba(18,22,29,.05);\n  \
         --shadow-2: 0 2px 6px rgba(18,22,29,.07), 0 8px 20px rgba(18,22,29,.06);\n  \
         --shadow-3: 0 6px 16px rgba(18,22,29,.10), 0 16px 40px rgba(18,22,29,.10);\n  \
         --sidebar: var(--n-900);\n  --sidebar-ink: #cbd2de;\n}\n",
    );
    out.push_str(
        "[data-theme=dark],.app.dark {\n  color-scheme: dark;\n  --surface: #171c24;\n  --canvas: #0f1319;\n  \
         --raised: #1c222b;\n  --sunken: #12161d;\n  --text-1: #eef1f6;\n  --text-2: #9aa5b5;\n  \
         --text-3: #6b7686;\n  --text-inv: #0f1319;\n  --line: #262d38;\n  --line-strong: #333c4a;\n  \
         --accent: #7b8bff;\n  --accent-soft: #1d2340;\n  --accent-ink: #c3cbff;\n  --focus: #7b8bff;\n  \
         --sidebar: #0b0e13;\n  --sidebar-ink: #98a3b5;\n  \
         --shadow-1: 0 1px 2px rgba(0,0,0,.4), 0 1px 3px rgba(0,0,0,.3);\n  \
         --shadow-2: 0 2px 8px rgba(0,0,0,.45), 0 10px 24px rgba(0,0,0,.35);\n  \
         --shadow-3: 0 8px 20px rgba(0,0,0,.55), 0 20px 48px rgba(0,0,0,.45);\n  \
         --s-ok-soft: #10301c; --s-warn-soft: #32250c; --s-err-soft: #351518; \
         --s-info-soft: #0d2839; --s-idle-soft: #1b212b;\n",
    );
    // Dark status inks, emitted from the same table the contrast tests read.
    for (k, v) in STATUS_DARK {
        out.push_str(&format!("  --s-{k}: {v};\n"));
    }
    out.push_str("}\n");
    out
}

/// 4px base-4 scale. `--sp-0` exists so "no gap" is expressible as a token.
pub const SPACING: [(&str, &str); 10] = [
    ("0", "0px"),
    ("1", "4px"),
    ("2", "8px"),
    ("3", "12px"),
    ("4", "16px"),
    ("5", "24px"),
    ("6", "32px"),
    ("7", "48px"),
    ("8", "64px"),
    ("9", "96px"),
];

pub const RADII: [(&str, &str); 5] = [
    ("sm", "6px"),
    ("md", "10px"),
    ("lg", "14px"),
    ("xl", "20px"),
    ("full", "9999px"),
];

/// Motion durations. Anything above `deliberate` needs a product reason.
pub const DURATIONS: [(&str, &str); 6] = [
    ("instant", "60ms"),
    ("fast", "120ms"),
    ("base", "200ms"),
    ("slow", "320ms"),
    ("deliberate", "480ms"),
    ("long", "900ms"),
];

/// Named curves. `spring` is a cubic-bezier approximation with ~4% overshoot —
/// cheap on the compositor and indistinguishable from a real spring at these
/// durations.
pub const EASINGS: [(&str, &str); 5] = [
    ("standard", "cubic-bezier(.2,.0,.0,1)"),
    ("decelerate", "cubic-bezier(.05,.7,.1,1)"),
    ("accelerate", "cubic-bezier(.3,0,.8,.15)"),
    ("emphatic", "cubic-bezier(.3,1.4,.4,1)"),
    ("linear", "linear"),
];

pub const FONT_SANS: &str =
    "system-ui,-apple-system,'Segoe UI',Roboto,'PingFang SC','Microsoft YaHei',sans-serif";
pub const FONT_MONO: &str = "ui-monospace,SFMono-Regular,Menlo,Consolas,'Liberation Mono',monospace";

/// Relative luminance of a `#rrggbb` colour (WCAG 2.1).
pub fn luminance(hex: &str) -> f64 {
    let (r, g, b) = channel_triple(hex);
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

/// WCAG contrast ratio between two colours.
pub fn contrast(a: &str, b: &str) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Perceptual hue angle of a `#rrggbb` colour in degrees (HSL).
pub fn hue(hex: &str) -> f64 {
    let (r, g, b) = channel_triple(hex);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    if d == 0.0 {
        return 0.0;
    }
    let h = if mx == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if mx == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h * 60.0
}

/// Shortest arc between two hue angles, 0..=180.
pub fn hue_distance(a: &str, b: &str) -> f64 {
    let d = (hue(a) - hue(b)).abs();
    d.min(360.0 - d)
}

/// HSL-style chroma: distance between the widest and narrowest channel. A "dead /
/// neutral" state must keep this near zero so it never competes with a signal colour.
pub fn saturation(hex: &str) -> f64 {
    let (r, g, b) = channel_triple(hex);
    r.max(g).max(b) - r.min(g).min(b)
}

fn channel_triple(hex: &str) -> (f64, f64, f64) {
    let h = hex.trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).unwrap_or(0);
    (
        ((v >> 16) & 0xff) as f64 / 255.0,
        ((v >> 8) & 0xff) as f64 / 255.0,
        (v & 0xff) as f64 / 255.0,
    )
}

fn lin(c: f64) -> f64 {
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_text_passes_aa_on_both_surfaces() {
        assert!(contrast("#12161d", "#ffffff") > 7.0, "light must be AAA");
        assert!(contrast("#eef1f6", "#171c24") > 7.0, "dark must be AAA");
    }

    #[test]
    fn secondary_text_still_passes_aa() {
        assert!(contrast("#6b7383", "#ffffff") >= 4.5);
        assert!(contrast("#9aa5b5", "#171c24") >= 4.5);
    }

    #[test]
    fn status_inks_clear_aa_on_their_own_surface() {
        // Light ink vs white surface and vs its own soft fill; dark ink vs the dark
        // surface and its dark soft fill. Pills render text, so 4.5:1 is the floor.
        let dark_soft = [
            ("ok", "#10301c"),
            ("warn", "#32250c"),
            ("err", "#351518"),
            ("info", "#0d2839"),
            ("idle", "#1b212b"),
        ];
        for (name, ink) in STATUS {
            if !name.ends_with("-soft") {
                let soft = STATUS
                    .iter()
                    .find(|(k, _)| k == &format!("{name}-soft"))
                    .map(|(_, v)| *v)
                    .unwrap();
                assert!(contrast(ink, "#ffffff") >= 4.5, "light {name} {ink} on white");
                assert!(contrast(ink, soft) >= 4.5, "light {name} {ink} on {soft}");
            }
        }
        for (name, ink) in STATUS_DARK {
            let soft = dark_soft.iter().find(|(n, _)| *n == name).unwrap().1;
            assert!(contrast(ink, "#171c24") >= 4.5, "dark {name} {ink} on surface");
            assert!(contrast(ink, soft) >= 4.5, "dark {name} {ink} on {soft}");
        }
    }

    #[test]
    fn status_hues_are_separated_and_the_dead_state_is_neutral() {
        // Red/green alone would fail deuteranopia, so the palette leans on hue angle
        // *and* every pill ships a text label plus a shaped dot (WCAG 1.4.1).
        let signal = [("ok", "#15803d"), ("warn", "#b45309"), ("err", "#b91c1c"), ("info", "#0369a1")];
        for (i, (a_name, a)) in signal.iter().enumerate() {
            for (b_name, b) in &signal[i + 1..] {
                let d = hue_distance(a, b);
                assert!(d >= 25.0, "{a_name} vs {b_name} only {d:.0}° apart");
            }
        }
        // The brand accent must not read as "info" either.
        assert!(hue_distance("#0369a1", "#5b6cff") >= 25.0, "info collides with accent");
        // "idle" carries no meaning of its own, so it is deliberately desaturated
        // rather than given another hue to fight over.
        assert!(saturation("#546174") < 0.14, "light idle must stay near-neutral");
        assert!(saturation("#94a3b8") < 0.16, "dark idle must stay near-neutral");
    }

    #[test]
    fn accent_on_its_soft_background_is_legible_at_large_size() {
        assert!(contrast("#3540b8", "#eef1ff") >= 4.5);
    }

    #[test]
    fn emitted_css_declares_every_token() {
        let css = css_vars();
        for (k, _) in NEUTRALS.iter().chain(BRAND.iter()) {
            assert!(css.contains(&format!("--{k}:")), "missing {k}");
        }
        for (d, _) in DURATIONS {
            assert!(css.contains(&format!("--t-{d}:")), "missing duration {d}");
        }
        assert!(css.contains("[data-theme=dark],.app.dark"));
    }
}
