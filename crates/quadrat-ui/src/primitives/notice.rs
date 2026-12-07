//! Stateless primitive (`Notice`): full-panel empty or unavailable notice shown when primary
//! data cannot be rendered.

use dioxus::prelude::*;
use quadrat_core::{NoticeModel, VerdictTone};

use crate::primitives::field::Field;

pub const NOTICE_CSS: &str = r#"
.w-notice {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 14px 16px 16px;
  border-radius: var(--w-r-none);
  font-family: var(--w-font-sans);
  font-size: 13px;
  line-height: 1.45;
  color: var(--w-text-primary);
}

.w-notice-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.w-notice .w-frame-brand {
  border-right: none;
  padding-right: 0;
}

.w-notice-headline {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--w-text-strong);
}

.w-notice[data-tone="warn"] .w-notice-headline {
  color: var(--w-warn-text);
}

.w-notice[data-tone="fail"] .w-notice-headline {
  color: var(--w-fail-text);
}

.w-notice-reason,
.w-notice-text {
  margin: 0;
  color: var(--w-text-secondary);
  overflow-wrap: anywhere;
}

.w-notice .w-field {
  display: flex;
}

.w-notice .w-value {
  white-space: normal;
  overflow: visible;
  overflow-wrap: anywhere;
}

.w-notice-lines {
  margin: 0;
  padding: 8px 10px;
  border-radius: var(--w-r-none);
  border: 1px solid var(--w-border);
  font-family: var(--w-font-mono);
  font-size: 11px;
  color: var(--w-text-primary);
  white-space: pre;
}
"#;

/// Full-panel notice describing why a view has no primary data to show.
#[component]
pub fn Notice(
    model: NoticeModel,
    /// Optional wordmark shown in the notice header.
    #[props(default)]
    brand: Option<String>,
    /// Optional action button label (for example `"Quit"` in a frameless panel).
    #[props(default)]
    action_label: Option<String>,
    /// Accessible title for the optional action button.
    #[props(default)]
    action_title: Option<String>,
    /// Callback invoked when the optional action button is pressed.
    #[props(default)]
    on_action: Option<EventHandler<()>>,
) -> Element {
    let role = if model.severity == VerdictTone::Fail {
        "alert"
    } else {
        "status"
    };
    let show_head = brand.is_some() || on_action.is_some();
    let btn_label = action_label.unwrap_or_else(|| "Close".to_owned());
    rsx! {
        section {
            class: "w-notice",
            role: "{role}",
            "data-primitive": "notice",
            "data-tone": "{model.severity.as_slug()}",
            if show_head {
                header { class: "w-notice-head",
                    if let Some(wordmark) = brand {
                        span { class: "w-frame-brand", "{wordmark}" }
                    }
                    if let Some(action) = on_action {
                        button {
                            r#type: "button",
                            class: "w-frame-action",
                            title: action_title.as_deref(),
                            onclick: move |_| action.call(()),
                            "{btn_label}"
                        }
                    }
                }
            }
            p { class: "w-notice-headline", "{model.headline}" }
            if let Some(reason) = model.reason {
                p { class: "w-notice-reason", "{reason}" }
            }
            if let Some(explanation) = model.explanation {
                p { class: "w-notice-text", "{explanation}" }
            }
            if !model.details.is_empty() {
                dl { class: "w-fields",
                    for (label, value) in model.details {
                        Field { label, value }
                    }
                }
            }
            if let Some(code) = model.code_block {
                pre { class: "w-notice-lines", "{code}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use quadrat_core::said;

    use super::*;

    #[test]
    fn notice_renders_headline_reason_details_and_code_block() {
        let html = dioxus_ssr::render_element(rsx! {
            Notice {
                model: NoticeModel {
                    headline: "Source file missing.".to_owned(),
                    reason: Some("open failed: ENOENT".to_owned()),
                    severity: VerdictTone::Fail,
                    explanation: Some("Create the configuration file and reload.".to_owned()),
                    details: vec![said("Config path", "/etc/example/config.toml")],
                    code_block: Some("line1 = 1\nline2 = 2".to_owned()),
                },
                brand: Some("example".to_owned()),
            }
        });
        assert!(html.contains("role=\"alert\""), "{html}");
        assert!(html.contains("data-tone=\"fail\""), "{html}");
        assert!(html.contains(">example</span>"), "{html}");
        assert!(html.contains(">Source file missing.</p>"), "{html}");
        assert!(html.contains(">open failed: ENOENT</p>"), "{html}");
        assert!(
            html.contains("<dt class=\"w-label\">Config path</dt>"),
            "{html}"
        );
        assert!(
            html.contains("<pre class=\"w-notice-lines\">line1 = 1\nline2 = 2</pre>"),
            "{html}"
        );
        assert!(!html.contains("<button"), "{html}");
    }
}
