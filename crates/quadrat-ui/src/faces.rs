//! Optional bundled Latin typefaces (`latin-faces` feature), carried inside the stylesheet.
//!
//! - **Michroma** names things: titles and headings. It has one weight, so a title stands out
//!   by its size and ink and never by a bolder cut.
//! - **Saira**, at its expanded width, sets labels, notes, state tags, and ages.
//! - **Martian Mono**, at a narrow width, sets quoted values and numeric columns.
//!
//! Each file is as the Google Fonts repository publishes it (`github.com/google/fonts`,
//! `ofl/<family>/`) under the SIL Open Font License, with its licence beside it in `fonts/`.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

const MICHROMA: &[u8] = include_bytes!("../fonts/michroma/Michroma-Regular.ttf");
const SAIRA: &[u8] = include_bytes!("../fonts/saira/Saira[wdth,wght].ttf");
const MARTIAN_MONO: &[u8] = include_bytes!("../fonts/martianmono/MartianMono[wdth,wght].ttf");

/// One `@font-face` rule. `uses` says how much of the file the UI draws with.
fn face(family: &str, uses: &str, file: &[u8]) -> String {
    format!(
        "@font-face {{ font-family: \"{family}\"; font-style: normal; {uses} src: url(data:font/ttf;base64,{}) format(\"truetype\"); }}\n",
        STANDARD.encode(file)
    )
}

/// The `@font-face` rules for the three bundled Latin faces.
#[must_use]
pub fn faces_css() -> String {
    [
        face("Michroma", "font-weight: 400;", MICHROMA),
        face("Saira", "font-weight: 100 900; font-stretch: 125%;", SAIRA),
        // Saira draws "&" as an Et, which reads as an E at the size of a label.
        // That one character is Michroma's. A later rule wins for the characters it names.
        face(
            "Saira",
            "font-weight: 100 900; font-stretch: 125%; unicode-range: U+26;",
            MICHROMA,
        ),
        face(
            "Martian Mono",
            "font-weight: 100 800; font-stretch: 87.5%;",
            MARTIAN_MONO,
        ),
    ]
    .concat()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::THEME_CSS;

    /// The first family a font token names: the face the default theme means to draw with.
    fn first_family(token: &str) -> String {
        let Some(value) = THEME_CSS
            .lines()
            .find_map(|line| line.trim().strip_prefix(&format!("{token}:")))
        else {
            panic!("the theme declares no {token}");
        };
        let Some(family) = value.split(',').next() else {
            panic!("{token} names no family");
        };
        family.trim().trim_matches('"').to_owned()
    }

    #[test]
    fn every_face_the_theme_names_first_is_carried_in_the_stylesheet() {
        let faces = faces_css();
        for token in ["--w-font-display", "--w-font-sans", "--w-font-mono"] {
            let family = first_family(token);
            assert!(
                faces.contains(&format!("font-family: \"{family}\";")),
                "{token} names {family}, which the stylesheet does not carry"
            );
        }
        assert!(!faces.contains("http"));
        assert_eq!(faces.matches("url(data:font/ttf;base64,").count(), 4);
    }

    #[test]
    fn the_ampersand_rule_comes_after_the_face_it_corrects() {
        let faces = faces_css();
        let Some(whole) = faces.find("font-family: \"Saira\";") else {
            panic!("there is no Saira");
        };
        let Some(ampersand) = faces.find("unicode-range: U+26;") else {
            panic!("there is no rule for the ampersand");
        };
        assert!(whole < ampersand);
    }

    #[test]
    fn each_face_is_carried_with_its_licence() {
        let licences = [
            include_str!("../fonts/michroma/OFL.txt"),
            include_str!("../fonts/saira/OFL.txt"),
            include_str!("../fonts/martianmono/OFL.txt"),
        ];
        for licence in licences {
            assert!(licence.starts_with("Copyright "));
            assert!(licence.contains("SIL Open Font License, Version 1.1"));
        }
    }
}
