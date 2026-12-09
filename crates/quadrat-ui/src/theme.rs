//! Colours, type and geometry as CSS custom properties, in light and dark sets.
//!
//! All shared CSS custom properties and component class names use the short domain-neutral
//! `--w-*` / `.w-*` namespace prefix.
//!
//! Two palette presets share the exact same `--w-*` token names:
//!
//! - [`THEME_CSS`] (`ThemePreset::Default`): neutral surfaces/lines/inks plus one accent hue
//!   and verdict tones.
//! - [`MONOCHROME_THEME_CSS`] (`ThemePreset::Monochrome`): pure black/white/grey wireframe with
//!   zero hue anywhere and `@media print` rules ([`PRINT_CSS`]) that always render light paper.
//!
//! [`KOREAN_FONT_CSS`] layers a system Korean font stack and `word-break: keep-all` onto
//! either preset without modifying [`THEME_CSS`].

/// Which set of tokens the page wears: the system's, or one named outright.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePreference {
    System,
    Light,
    Dark,
}

impl ThemePreference {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

/// Which colour palette preset is loaded for the `--w-*` tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemePreset {
    /// Neutral surfaces and inks with one accent hue and verdict hues.
    #[default]
    Default,
    /// Pure black/white/grey wireframe with zero hue and light-paper `@media print` rules.
    Monochrome,
}

impl ThemePreset {
    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Monochrome => "monochrome",
        }
    }

    #[must_use]
    pub const fn css(self) -> &'static str {
        match self {
            Self::Default => THEME_CSS,
            Self::Monochrome => MONOCHROME_THEME_CSS,
        }
    }
}

/// Dark values, written once: expanded into `:root` (the default) and `[data-theme="dark"]`.
macro_rules! dark_tokens {
    () => {
        r#"  /* Surfaces, lines and inks: greys with no tint */
  --w-bg: #0c0c0c;
  --w-surface-1: #1a1a1a;
  --w-surface-2: #212121;

  --w-border: rgba(255, 255, 255, 0.09);
  --w-border-subtle: rgba(255, 255, 255, 0.06);
  --w-border-strong: rgba(255, 255, 255, 0.20);
  --w-reticle: rgba(255, 255, 255, 0.42);
  /* The shade a floating panel casts on the chart under it */
  --w-hud-reticle-bg:
    linear-gradient(to right, var(--w-reticle) 1px, transparent 1px) 0 0 / 6px 6px no-repeat,
    linear-gradient(to bottom, var(--w-reticle) 1px, transparent 1px) 0 0 / 6px 6px no-repeat,
    linear-gradient(to left, var(--w-reticle) 1px, transparent 1px) 100% 0 / 6px 6px no-repeat,
    linear-gradient(to bottom, var(--w-reticle) 1px, transparent 1px) 100% 0 / 6px 6px no-repeat,
    linear-gradient(to right, var(--w-reticle) 1px, transparent 1px) 0 100% / 6px 6px no-repeat,
    linear-gradient(to top, var(--w-reticle) 1px, transparent 1px) 0 100% / 6px 6px no-repeat,
    linear-gradient(to left, var(--w-reticle) 1px, transparent 1px) 100% 100% / 6px 6px no-repeat,
    linear-gradient(to top, var(--w-reticle) 1px, transparent 1px) 100% 100% / 6px 6px no-repeat,
    var(--w-surface-1);
  --w-accent-border: #7b8af8;
  /* What the accent lays over a value that has changed, and the flash that leads to it */
  --w-accent-wash: rgba(123, 138, 248, 0.22);
  --w-accent-flash: rgba(123, 138, 248, 0.55);

  --w-text-primary: #eeeeee;
  --w-text-strong: #ffffff;
  --w-text-secondary: #c9c9c9;
  --w-text-muted: #898989;
  --w-text-dim: #626262;


  /* No verdict: no hue */
  --w-neutral-dot: #898989;

  /* Marks in the accent's hue */

  /* Verdict tones. Pass: plain ink beside a small green mark */
  --w-pass-dot: #3ecf8e;

  /* Warn */
  --w-warn-text: #ebb45e;
  --w-warn-dot: #e09f3e;
  --w-warn-bg: rgba(224, 159, 62, 0.10);
  --w-warn-border: rgba(224, 159, 62, 0.36);

  /* Inspect */

  /* Fail */
  --w-fail-text: #ee6d7c;
  --w-fail-dot: #e05263;
  --w-fail-bg: rgba(224, 82, 99, 0.11);
  --w-fail-border: rgba(224, 82, 99, 0.44);

  /* The one colour data is drawn in, and the bands a path is read against */
  --w-series: #9aa7ff;
"#
    };
}

/// Light values, written once: expanded into the OS-light media query and `[data-theme="light"]`.
macro_rules! light_tokens {
    () => {
        r#"  /* Surfaces, lines and inks: greys with no tint */
  --w-bg: #eeeeee;
  --w-surface-1: #ffffff;
  --w-surface-2: #ffffff;

  --w-border: rgba(17, 17, 17, 0.11);
  --w-border-subtle: rgba(17, 17, 17, 0.065);
  --w-border-strong: rgba(17, 17, 17, 0.24);
  --w-reticle: rgba(17, 17, 17, 0.36);
  --w-hud-reticle-bg:
    linear-gradient(to right, var(--w-reticle) 1px, transparent 1px) 0 0 / 6px 6px no-repeat,
    linear-gradient(to bottom, var(--w-reticle) 1px, transparent 1px) 0 0 / 6px 6px no-repeat,
    linear-gradient(to left, var(--w-reticle) 1px, transparent 1px) 100% 0 / 6px 6px no-repeat,
    linear-gradient(to bottom, var(--w-reticle) 1px, transparent 1px) 100% 0 / 6px 6px no-repeat,
    linear-gradient(to right, var(--w-reticle) 1px, transparent 1px) 0 100% / 6px 6px no-repeat,
    linear-gradient(to top, var(--w-reticle) 1px, transparent 1px) 0 100% / 6px 6px no-repeat,
    linear-gradient(to left, var(--w-reticle) 1px, transparent 1px) 100% 100% / 6px 6px no-repeat,
    linear-gradient(to top, var(--w-reticle) 1px, transparent 1px) 100% 100% / 6px 6px no-repeat,
    var(--w-surface-1);
  --w-accent-border: #2b5ec9;
  /* What the accent lays over a value that has changed, and the flash that leads to it */
  --w-accent-wash: rgba(43, 94, 201, 0.14);
  --w-accent-flash: rgba(43, 94, 201, 0.38);

  --w-text-primary: #121212;
  --w-text-strong: #090909;
  --w-text-secondary: #404040;
  --w-text-muted: #727272;
  --w-text-dim: #9b9b9b;


  /* No verdict: no hue */
  --w-neutral-dot: #727272;

  /* Marks in the accent's hue */

  /* Verdict tones. Pass: plain ink beside a small green mark */
  --w-pass-dot: #16a34a;

  /* Warn */
  --w-warn-text: #a16207;
  --w-warn-dot: #d97706;
  --w-warn-bg: rgba(217, 119, 6, 0.08);
  --w-warn-border: rgba(217, 119, 6, 0.38);

  /* Inspect */

  /* Fail */
  --w-fail-text: #b91c1c;
  --w-fail-dot: #dc2626;
  --w-fail-bg: rgba(220, 38, 38, 0.08);
  --w-fail-border: rgba(220, 38, 38, 0.42);

  /* The one colour data is drawn in, and the bands a path is read against */
  --w-series: #2b5ec9;
"#
    };
}

/// Pure black/white/grey wireframe dark tokens: zero hue anywhere.
macro_rules! monochrome_dark_tokens {
    () => {
        r#"  /* Surfaces, lines and inks: strictly achromatic */
  --w-bg: #0c0c0c;
  --w-surface-1: #161616;
  --w-surface-2: #202020;

  --w-border: rgba(255, 255, 255, 0.14);
  --w-border-subtle: rgba(255, 255, 255, 0.08);
  --w-border-strong: rgba(255, 255, 255, 0.32);
  --w-reticle: rgba(255, 255, 255, 0.46);
  --w-hud-reticle-bg:
    linear-gradient(to right, var(--w-reticle) 1px, transparent 1px) 0 0 / 6px 6px no-repeat,
    linear-gradient(to bottom, var(--w-reticle) 1px, transparent 1px) 0 0 / 6px 6px no-repeat,
    linear-gradient(to left, var(--w-reticle) 1px, transparent 1px) 100% 0 / 6px 6px no-repeat,
    linear-gradient(to bottom, var(--w-reticle) 1px, transparent 1px) 100% 0 / 6px 6px no-repeat,
    linear-gradient(to right, var(--w-reticle) 1px, transparent 1px) 0 100% / 6px 6px no-repeat,
    linear-gradient(to top, var(--w-reticle) 1px, transparent 1px) 0 100% / 6px 6px no-repeat,
    linear-gradient(to left, var(--w-reticle) 1px, transparent 1px) 100% 100% / 6px 6px no-repeat,
    linear-gradient(to top, var(--w-reticle) 1px, transparent 1px) 100% 100% / 6px 6px no-repeat,
    var(--w-surface-1);
  --w-accent-border: #d4d4d4;
  --w-accent-wash: rgba(255, 255, 255, 0.14);
  --w-accent-flash: rgba(255, 255, 255, 0.34);

  --w-text-primary: #eeeeee;
  --w-text-strong: #ffffff;
  --w-text-secondary: #c9c9c9;
  --w-text-muted: #8f8f8f;
  --w-text-dim: #666666;

  --w-neutral-dot: #8f8f8f;
  --w-pass-dot: #b5b5b5;

  --w-warn-text: #d9d9d9;
  --w-warn-dot: #d9d9d9;
  --w-warn-bg: rgba(255, 255, 255, 0.08);
  --w-warn-border: rgba(255, 255, 255, 0.36);

  --w-fail-text: #ffffff;
  --w-fail-dot: #ffffff;
  --w-fail-bg: rgba(255, 255, 255, 0.15);
  --w-fail-border: rgba(255, 255, 255, 0.72);

  --w-series: #e5e5e5;
"#
    };
}

/// Pure black/white/grey wireframe light tokens: zero hue anywhere.
macro_rules! monochrome_light_tokens {
    () => {
        r#"  /* Surfaces, lines and inks: strictly achromatic */
  --w-bg: #ffffff;
  --w-surface-1: #ffffff;
  --w-surface-2: #f5f5f5;

  --w-border: rgba(17, 17, 17, 0.16);
  --w-border-subtle: rgba(17, 17, 17, 0.09);
  --w-border-strong: rgba(17, 17, 17, 0.36);
  --w-reticle: rgba(17, 17, 17, 0.45);
  --w-hud-reticle-bg:
    linear-gradient(to right, var(--w-reticle) 1px, transparent 1px) 0 0 / 6px 6px no-repeat,
    linear-gradient(to bottom, var(--w-reticle) 1px, transparent 1px) 0 0 / 6px 6px no-repeat,
    linear-gradient(to left, var(--w-reticle) 1px, transparent 1px) 100% 0 / 6px 6px no-repeat,
    linear-gradient(to bottom, var(--w-reticle) 1px, transparent 1px) 100% 0 / 6px 6px no-repeat,
    linear-gradient(to right, var(--w-reticle) 1px, transparent 1px) 0 100% / 6px 6px no-repeat,
    linear-gradient(to top, var(--w-reticle) 1px, transparent 1px) 0 100% / 6px 6px no-repeat,
    linear-gradient(to left, var(--w-reticle) 1px, transparent 1px) 100% 100% / 6px 6px no-repeat,
    linear-gradient(to top, var(--w-reticle) 1px, transparent 1px) 100% 100% / 6px 6px no-repeat,
    var(--w-surface-1);
  --w-accent-border: #1a1a1a;
  --w-accent-wash: rgba(0, 0, 0, 0.09);
  --w-accent-flash: rgba(0, 0, 0, 0.22);

  --w-text-primary: #121212;
  --w-text-strong: #000000;
  --w-text-secondary: #3d3d3d;
  --w-text-muted: #6e6e6e;
  --w-text-dim: #969696;

  --w-neutral-dot: #6e6e6e;
  --w-pass-dot: #525252;

  --w-warn-text: #262626;
  --w-warn-dot: #404040;
  --w-warn-bg: rgba(0, 0, 0, 0.05);
  --w-warn-border: rgba(0, 0, 0, 0.34);

  --w-fail-text: #000000;
  --w-fail-dot: #000000;
  --w-fail-bg: rgba(0, 0, 0, 0.10);
  --w-fail-border: rgba(0, 0, 0, 0.72);

  --w-series: #1f1f1f;
"#
    };
}

/// Every default dark token declaration, for the parity test.
pub const DARK_TOKENS: &str = dark_tokens!();
/// Every default light token declaration, for the parity test.
pub const LIGHT_TOKENS: &str = light_tokens!();
/// Every monochrome wireframe dark token declaration, for the parity test.
pub const MONOCHROME_DARK_TOKENS: &str = monochrome_dark_tokens!();
/// Every monochrome wireframe light token declaration, for the parity test.
pub const MONOCHROME_LIGHT_TOKENS: &str = monochrome_light_tokens!();

/// Shared CSS custom properties following OS appearance (`prefers-color-scheme`) by default,
/// with optional `[data-theme="light"]` / `[data-theme="dark"]` overrides.
pub const THEME_CSS: &str = concat!(
    r#"
:root {
  color-scheme: light dark;

  /* Three type roles (enable the optional `latin-faces` feature to embed the Latin TTFs).
     Display: titles and headings. */
  --w-font-display: "Michroma", "Saira", system-ui, sans-serif;
  /* Sans: labels, notes, verdicts, and ages. */
  --w-font-sans: "Saira", system-ui, sans-serif;
  /* Monospace: quoted source values and tabular figures. */
  --w-font-mono: "Martian Mono", ui-monospace, monospace;
  font-family: var(--w-font-sans);
  line-height: 1.3;
  /* Text is drawn as it was cut and as it was written: no bold is made up for a face that
     has none, and no two characters are joined into one. */
  font-synthesis: none;
  font-variant-ligatures: none;

  /* Corners are square: the one radius a rule may name */
  --w-r-none: 0px;

"#,
    dark_tokens!(),
    r#"}

@media (prefers-color-scheme: light) {
  :root {
"#,
    light_tokens!(),
    r#"  }
}

[data-theme="dark"] {
  color-scheme: dark;
"#,
    dark_tokens!(),
    r#"}

[data-theme="light"] {
  color-scheme: light;
"#,
    light_tokens!(),
    r#"}

* { box-sizing: border-box; }
html, body {
  margin: 0;
  background: var(--w-bg);
  color: var(--w-text-primary);
}
"#
);

/// Shared `@media print` rules forcing a crisp white background and dark monochrome ink.
macro_rules! print_css {
    () => {
        concat!(
            r#"
@media print {
  :root,
  [data-theme="dark"],
  [data-theme="light"] {
    color-scheme: light;
"#,
            monochrome_light_tokens!(),
            r#"  }

  html, body {
    background: #ffffff;
    color: #000000;
    -webkit-print-color-adjust: exact;
    print-color-adjust: exact;
  }

  .w-space,
  .w-chart {
    break-inside: avoid;
    page-break-inside: avoid;
  }

  .w-zoom-popover {
    position: static;
    inset: auto;
    left: auto;
    top: auto;
    margin-top: 12px;
    width: auto;
    max-width: 100%;
    z-index: auto;
  }

  :root .w-chart[data-unfolded-child="true"],
  [data-theme] .w-chart[data-unfolded-child="true"] {
    background: var(--w-hud-reticle-bg);
    background-color: var(--w-surface-1);
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
    box-shadow: none;
  }

  .w-zoom-overlay {
    display: none;
  }
}
"#
        )
    };
}

/// Print stylesheet that always prints with a crisp white background and dark monochrome ink,
/// regardless of whether the screen is in light or dark mode.
pub const PRINT_CSS: &str = print_css!();

/// Pure black/white/grey wireframe theme preset using the exact same `--w-*` token names as
/// [`THEME_CSS`], bundled with [`PRINT_CSS`] so printed output is always light on white paper.
pub const MONOCHROME_THEME_CSS: &str = concat!(
    r#"
:root {
  color-scheme: light dark;

  --w-font-display: system-ui, sans-serif;
  --w-font-sans: system-ui, sans-serif;
  --w-font-mono: ui-monospace, monospace;
  font-family: var(--w-font-sans);
  line-height: 1.3;
  font-synthesis: none;
  font-variant-ligatures: none;

  --w-r-none: 0px;

"#,
    monochrome_dark_tokens!(),
    r#"}

@media (prefers-color-scheme: light) {
  :root {
"#,
    monochrome_light_tokens!(),
    r#"  }
}

[data-theme="dark"] {
  color-scheme: dark;
"#,
    monochrome_dark_tokens!(),
    r#"}

[data-theme="light"] {
  color-scheme: light;
"#,
    monochrome_light_tokens!(),
    r#"}

* { box-sizing: border-box; }
html, body {
  margin: 0;
  background: var(--w-bg);
  color: var(--w-text-primary);
}
"#,
    print_css!()
);

/// System Korean font stack override with `word-break: keep-all` so Korean labels, account
/// names, and descriptions wrap on word boundaries rather than mid-syllable.
pub const KOREAN_FONT_CSS: &str = r#"
:root {
  --w-font-display: "Pretendard", "Apple SD Gothic Neo", "Noto Sans KR", system-ui, sans-serif;
  --w-font-sans: "Pretendard", "Apple SD Gothic Neo", "Noto Sans KR", system-ui, sans-serif;
  --w-font-mono: "D2Coding", "SF Mono", ui-monospace, "Apple SD Gothic Neo", "Noto Sans KR", monospace;
  word-break: keep-all;
  overflow-wrap: break-word;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    /// Each token a block declares, without its `--w-` prefix, and its value. A declaration
    /// opens a line; a `var(--w-…)` inside a value does not.
    fn declarations(block: &str) -> Vec<(&str, &str)> {
        block
            .split(';')
            .filter_map(|chunk| {
                let (at, _) = chunk.match_indices("--w-").find(|(at, _)| {
                    chunk[..*at]
                        .rsplit('\n')
                        .next()
                        .is_some_and(|before| before.trim().is_empty())
                })?;
                let (name, value) = chunk[at + "--w-".len()..].split_once(':')?;
                Some((name.trim(), value))
            })
            .collect()
    }

    fn assert_achromatic(theme: &str, name: &str, value: &str) {
        for hex in value.split('#').skip(1) {
            let digits: String = hex.chars().take(6).collect();
            if digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit()) {
                assert!(
                    digits[0..2] == digits[2..4] && digits[2..4] == digits[4..6],
                    "{theme}: --w-{name} is tinted (#{digits})"
                );
            }
        }
        for rgba in value.split("rgba(").skip(1) {
            let channels: Vec<&str> = rgba.split(',').take(3).map(str::trim).collect();
            assert!(
                channels.len() == 3 && channels[0] == channels[1] && channels[1] == channels[2],
                "{theme}: --w-{name} is tinted (rgba({rgba})"
            );
        }
    }

    fn token_names(block: &str) -> Vec<&str> {
        let mut names: Vec<&str> = declarations(block)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        names.sort_unstable();
        names
    }

    /// The tokens that may hold a hue in the default palette: the accent, the colour data is
    /// drawn in, and the verdict tones.
    fn may_hold_hue(name: &str) -> bool {
        const GREY_ALL_THE_SAME: [&str; 3] = ["pass-text", "pass-text-soft", "warn-tick"];
        const HUED: [&str; 8] = [
            "accent-",
            "info-",
            "pass-",
            "warn-",
            "inspect-",
            "fail-",
            "series",
            "stage-band-",
        ];
        !GREY_ALL_THE_SAME.contains(&name) && HUED.iter().any(|family| name.starts_with(family))
    }

    #[test]
    fn surfaces_lines_and_inks_carry_no_tint() {
        for (theme, block) in [("dark", DARK_TOKENS), ("light", LIGHT_TOKENS)] {
            let greys: Vec<(&str, &str)> = declarations(block)
                .into_iter()
                .filter(|(name, _)| !may_hold_hue(name))
                .collect();
            assert!(!greys.is_empty(), "{theme}: no grey token was read");
            for (name, value) in greys {
                assert_achromatic(theme, name, value);
            }
        }
    }

    #[test]
    fn dark_and_light_define_exactly_the_same_tokens() {
        let dark = token_names(DARK_TOKENS);
        let light = token_names(LIGHT_TOKENS);
        assert!(!dark.is_empty(), "no token was read from the dark set");
        assert_eq!(dark, light);
        let mut unique = dark.clone();
        unique.dedup();
        assert_eq!(unique.len(), dark.len(), "a token is declared twice");
    }

    #[test]
    fn monochrome_tokens_carry_zero_hue_anywhere() {
        for (theme, block) in [
            ("monochrome-dark", MONOCHROME_DARK_TOKENS),
            ("monochrome-light", MONOCHROME_LIGHT_TOKENS),
        ] {
            let all = declarations(block);
            assert!(!all.is_empty(), "{theme}: no token was read");
            for (name, value) in all {
                assert_achromatic(theme, name, value);
            }
        }
    }

    #[test]
    fn monochrome_dark_and_light_match_default_token_set() {
        let default_dark = token_names(DARK_TOKENS);
        let mono_dark = token_names(MONOCHROME_DARK_TOKENS);
        let mono_light = token_names(MONOCHROME_LIGHT_TOKENS);
        assert_eq!(mono_dark, default_dark);
        assert_eq!(mono_light, default_dark);
        let mut unique = mono_dark.clone();
        unique.dedup();
        assert_eq!(
            unique.len(),
            mono_dark.len(),
            "a monochrome token is declared twice"
        );
    }

    #[test]
    fn print_css_forces_light_paper_ground_and_dark_ink_for_all_themes() {
        assert!(PRINT_CSS.contains("@media print"));
        assert!(PRINT_CSS.contains("[data-theme=\"dark\"]"));
        assert!(PRINT_CSS.contains("color-scheme: light;"));
        assert!(PRINT_CSS.contains("background: #ffffff;"));
        assert!(PRINT_CSS.contains("color: #000000;"));
        assert!(MONOCHROME_THEME_CSS.contains("@media print"));
    }

    #[test]
    fn korean_font_css_sets_keep_all_and_korean_fallback_stack() {
        assert!(KOREAN_FONT_CSS.contains("Pretendard"));
        assert!(KOREAN_FONT_CSS.contains("Apple SD Gothic Neo"));
        assert!(KOREAN_FONT_CSS.contains("Noto Sans KR"));
        assert!(KOREAN_FONT_CSS.contains("word-break: keep-all;"));
        assert!(!KOREAN_FONT_CSS.contains("text-transform"));
    }
}
