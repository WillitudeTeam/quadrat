//! Stateless primitive (`Verdict`): a verdict said in one word, with a mark of its tone.
//!
//! The word is always there, so a tone is never a colour alone. A verdict that asks for nothing
//! is plain text beside a small mark; one that calls for attention is set in its tone.

use dioxus::prelude::*;
pub use quadrat_core::VerdictTone;

use crate::motion::use_changed;

pub const VERDICT_CSS: &str = r#"
.w-verdict {
  display: inline-flex;
  /* The mark stands on the word's baseline, so the verdict sits on the line of the text it is
     set beside and not a little under it. */
  align-items: baseline;
  gap: 6px;
  font-family: var(--w-font-sans);
  font-size: 11px;
  font-weight: 600;
  padding: 0;
  background: transparent;
  border: none;
  color: var(--w-text-secondary);
  white-space: nowrap;
}

.w-verdict[data-tone="unknown"] {
  color: var(--w-text-muted);
}

.w-verdict[data-tone="warn"] {
  padding: 2px 7px;
  background: var(--w-warn-bg);
  border: 1px solid var(--w-warn-border);
  color: var(--w-warn-text);
}

.w-verdict[data-tone="fail"] {
  padding: 2px 7px;
  background: var(--w-fail-bg);
  border: 1px solid var(--w-fail-border);
  color: var(--w-fail-text);
}

.w-verdict-mark {
  width: 6px;
  height: 6px;
  border-radius: var(--w-r-none);
  background: var(--w-pass-dot);
}

.w-verdict[data-tone="warn"] .w-verdict-mark {
  background: var(--w-warn-dot);
}

.w-verdict[data-tone="fail"] .w-verdict-mark {
  background: var(--w-fail-dot);
}

.w-verdict[data-tone="unknown"] .w-verdict-mark {
  background: transparent;
  border: 1px solid var(--w-neutral-dot);
}
"#;

/// One verdict: its word, the mark of its tone, and what stands behind the word as its title.
#[component]
pub fn Verdict(
    word: String,
    tone: VerdictTone,
    #[props(default)] title: Option<String>,
    /// Set for a verdict that calls for human attention.
    #[props(default)]
    needs_attention: bool,
) -> Element {
    let changed = use_changed(&word);
    rsx! {
        span {
            class: "w-verdict",
            "data-primitive": "verdict",
            "data-needs-attention": needs_attention.then_some("true"),
            "data-tone": "{tone.as_slug()}",
            title,
            "data-changed": changed,
            span { class: "w-verdict-mark", "aria-hidden": "true" }
            span { "{word}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verdict_is_always_a_word_whatever_its_tone() {
        for (tone, slug) in [
            (VerdictTone::Pass, "pass"),
            (VerdictTone::Warn, "warn"),
            (VerdictTone::Fail, "fail"),
            (VerdictTone::Unknown, "unknown"),
        ] {
            let html = dioxus_ssr::render_element(rsx! {
                Verdict { word: "Tied".to_owned(), tone, title: Some("Left 100 vs Right 100".to_owned()) }
            });
            assert!(html.contains(&format!("data-tone=\"{slug}\"")), "{html}");
            assert!(html.contains("<span>Tied</span>"), "{html}");
            assert!(html.contains("title=\"Left 100 vs Right 100\""), "{html}");
        }
        let untitled = dioxus_ssr::render_element(rsx! {
            Verdict { word: "Calm".to_owned(), tone: VerdictTone::Pass }
        });
        assert!(!untitled.contains("title="), "{untitled}");
        assert!(!untitled.contains("data-needs-attention"), "{untitled}");
        let calls = dioxus_ssr::render_element(rsx! {
            Verdict { word: "Act now".to_owned(), tone: VerdictTone::Fail, needs_attention: true }
        });
        assert!(
            calls.contains("data-needs-attention=\"true\" data-tone=\"fail\">"),
            "{calls}"
        );
    }
}
