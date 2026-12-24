// SPDX-License-Identifier: Apache-2.0

//! Layer 1 of the frontend architecture: design tokens and the motion system.
//!
//! Order matters — tokens, then base components, then motion recipes, then the
//! reduced-motion override last so it wins the cascade.

pub mod base;
pub mod motion;
pub mod tokens;

/// The whole stylesheet, in cascade order.
pub fn stylesheet() -> String {
    let mut css = String::with_capacity(
        tokens::css_vars().len() + base::CSS.len() + motion::CSS.len() + motion::REDUCED_MOTION.len(),
    );
    css.push_str(&tokens::css_vars());
    css.push_str(base::CSS);
    css.push_str(motion::CSS);
    css.push_str(motion::REDUCED_MOTION);
    css
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cascade_puts_reduced_motion_last() {
        let css = stylesheet();
        let at = css
            .find("prefers-reduced-motion")
            .expect("reduced motion block present");
        let recipe = css.find(".m-fade-up").expect("recipe present");
        assert!(at > recipe, "override must come after the recipes");
    }

    #[test]
    fn stylesheet_has_balanced_braces() {
        let css = stylesheet();
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "unbalanced CSS");
        assert!(css.matches("--").count() > 80, "expected a real token set");
    }

    #[test]
    fn no_hardcoded_fonts_outside_tokens() {
        // Components must inherit; only the token block may name a family. The
        // base layer is allowed exactly four *overrides*, each of which re-declares
        // `var(--font-*)` rather than a literal family:
        //   body (sans) · kbd (mono) · .mono (mono) · .term (mono)
        let families = base::CSS.matches("font-family").count();
        assert_eq!(families, 4, "body/kbd/.mono/.term overrides only");
        // Every one of them must re-declare a token, never a literal family.
        assert_eq!(base::CSS.matches("font-family: var(").count() + base::CSS.matches("font-family:var(").count(), families);
    }
}
