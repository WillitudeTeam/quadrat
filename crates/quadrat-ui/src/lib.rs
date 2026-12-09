//! Domain-agnostic Dioxus 0.7 components, stylesheets, optical zoom-projection connectors,
//! and theme presets for 2-axis charts and spaces built on [`quadrat_core`].
//!
//! A component decides nothing: it has no arithmetic and no threshold, only markup chosen by
//! what its model says.
//!
//! ## Public Surface
//!
//! - **Components & View Helpers ([`chart`], [`motion`], [`touch`])**: [`Chart`], [`Spaces`],
//!   [`Turned`], [`InteractivePeek`], [`drawn_together`], [`Readings`], [`Touch`], [`Touches`],
//!   [`use_changed`], [`use_readings`], [`use_under_way`], and [`use_touches`].
//! - **Stylesheets & Floating Glass Unfolding ([`chart`], [`motion`], [`page`])**:
//!   [`CHART_CSS`], [`MOTION_CSS`], [`PAGE_CSS`], [`ZOOM_LINES_CSS`], [`ZOOM_LINES_JS`],
//!   [`quadrat_rules_css`], and [`quadrat_rules_css_for`]. Unfolded child charts and multiline
//!   prose/code blocks render in floating translucent frosted-glass `.w-zoom-popover` cards
//!   connected to their stationary source cell's single `1px` reticle via optical zoom-projection
//!   rays, degrading to static non-blurred flow under `@media print`.
//! - **Theme Presets & Print Styles ([`theme`])**: [`ThemePreset`], [`ThemePreference`],
//!   [`THEME_CSS`], [`MONOCHROME_THEME_CSS`], [`PRINT_CSS`], [`KOREAN_FONT_CSS`],
//!   [`DARK_TOKENS`], [`LIGHT_TOKENS`], [`MONOCHROME_DARK_TOKENS`], and
//!   [`MONOCHROME_LIGHT_TOKENS`].
//! - **Optional Features**:
//!   - `ssr` *(default)*: enables [`chart_page`] and [`chart_page_with_css`] via `dioxus-ssr`.
//!   - `latin-faces`: enables bundled `Michroma`, `Saira`, and `Martian Mono` font faces via
//!     [`faces_css`] and [`quadrat_css`].

pub mod chart;
#[cfg(feature = "latin-faces")]
pub mod faces;
pub mod motion;
pub mod page;
pub mod theme;
pub mod touch;

pub use chart::{CHART_CSS, Chart, InteractivePeek, Spaces, drawn_together};
#[cfg(feature = "latin-faces")]
pub use faces::faces_css;
pub use motion::{MOTION_CSS, Readings, Turned, use_changed, use_readings, use_under_way};
pub use page::{PAGE_CSS, ZOOM_LINES_CSS, ZOOM_LINES_JS};
#[cfg(feature = "ssr")]
pub use page::{chart_page, chart_page_with_css};
pub use theme::{
    DARK_TOKENS, KOREAN_FONT_CSS, LIGHT_TOKENS, MONOCHROME_DARK_TOKENS, MONOCHROME_LIGHT_TOKENS,
    MONOCHROME_THEME_CSS, PRINT_CSS, THEME_CSS, ThemePreference, ThemePreset,
};
pub use touch::{Touch, Touches, use_touches};

/// Every stylesheet rule carried by `quadrat-ui` for the default theme, without embedded
/// font faces.
#[must_use]
pub fn quadrat_rules_css() -> String {
    quadrat_rules_css_for(ThemePreset::Default, false)
}

/// Composes the shared stylesheet rules for the chosen [`ThemePreset`], optionally layering
/// [`KOREAN_FONT_CSS`].
#[must_use]
pub fn quadrat_rules_css_for(preset: ThemePreset, korean_fonts: bool) -> String {
    let mut parts = vec![preset.css(), CHART_CSS, MOTION_CSS];
    if korean_fonts {
        parts.insert(1, KOREAN_FONT_CSS);
    }
    parts.join("\n")
}

/// Default stylesheet including the optional bundled Latin font faces (`latin-faces` feature).
#[cfg(feature = "latin-faces")]
#[must_use]
pub fn quadrat_css() -> String {
    faces_css() + &quadrat_rules_css()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_stylesheet() -> Vec<(&'static str, String)> {
        vec![
            ("quadrat_rules_css(Default)", quadrat_rules_css()),
            (
                "quadrat_rules_css_for(Monochrome, true)",
                quadrat_rules_css_for(ThemePreset::Monochrome, true),
            ),
            ("PRINT_CSS", PRINT_CSS.to_owned()),
            ("KOREAN_FONT_CSS", KOREAN_FONT_CSS.to_owned()),
            ("PAGE_CSS", PAGE_CSS.to_owned()),
            ("ZOOM_LINES_CSS", ZOOM_LINES_CSS.to_owned()),
        ]
    }

    #[test]
    fn no_stylesheet_recases_text() {
        for (name, css) in every_stylesheet() {
            assert!(
                !css.contains("text-transform"),
                "{name} re-cases its text via text-transform"
            );
        }
    }

    #[test]
    fn signed_amounts_never_take_a_hue_from_their_sign() {
        for (name, css) in every_stylesheet() {
            for sign in ["positive", "negative"] {
                let selector = format!("[data-dir=\"{sign}\"]");
                assert!(
                    !css.contains(&selector),
                    "{name} styles an amount by its sign ({selector})"
                );
            }
        }
    }

    #[test]
    fn every_corner_radius_is_a_token() {
        for (name, css) in every_stylesheet() {
            for line in css.lines() {
                if let Some(rest) = line.trim().strip_prefix("border-radius:") {
                    let value = rest.trim().trim_end_matches(';').trim();
                    assert!(
                        value == "50%" || (value.starts_with("var(--w-r-") && value.ends_with(')')),
                        "{name} has a corner radius that is not a token: '{value}'"
                    );
                }
            }
        }
    }

    #[test]
    fn every_theme_token_is_used_by_some_stylesheet() {
        let mut all = quadrat_rules_css();
        all.push_str(PAGE_CSS);
        all.push_str(ZOOM_LINES_CSS);

        for (label, theme_css) in [
            ("THEME_CSS", THEME_CSS),
            ("MONOCHROME_THEME_CSS", MONOCHROME_THEME_CSS),
        ] {
            let mut declared = 0;
            for line in theme_css.lines() {
                let Some(name) = line
                    .trim()
                    .strip_prefix("--")
                    .and_then(|rest| rest.split(':').next())
                else {
                    continue;
                };
                declared += 1;
                let used = format!("var(--{name})");
                assert!(all.contains(&used), "{label}: no stylesheet uses --{name}");
            }
            assert!(declared > 0, "{label} declares no token");
        }
    }

    #[test]
    fn stylesheets_carry_no_domain_vocabulary() {
        const BANNED_CSS_TOKENS: [&str; 21] = [
            "desk",
            "willitude",
            "book-id",
            "capital-ramp",
            "holdout",
            "strategy",
            "backtest",
            "owner",
            "tca",
            "pnl",
            "drawdown",
            "sharpe",
            "willy",
            "beancount",
            "real-estate",
            "building-register",
            "lease-deposit",
            "jeonse",
            "rent",
            "depreciation",
            "journal-entry",
        ];

        for (name, css) in every_stylesheet() {
            let mut rest = css.as_str();
            while let Some(at) = rest.find(".w-") {
                let after = &rest[at..];
                let end = after[1..]
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                    .map_or(after.len(), |idx| idx + 1);
                let selector = &after[..end];
                let body = selector.trim_start_matches(".w-");
                let parts: Vec<&str> = body.split(['-', '_']).collect();
                for banned in BANNED_CSS_TOKENS {
                    let matched = if banned.contains('-') {
                        body.contains(banned)
                    } else {
                        parts.contains(&banned)
                    };
                    assert!(
                        !matched,
                        "{name} contains forbidden domain selector `{selector}` (term `{banned}`)"
                    );
                }
                rest = &after[end..];
            }
        }
    }
}
