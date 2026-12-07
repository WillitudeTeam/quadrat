//! Outer frame primitive (`AppFrame`), header layout (`FRAME_CSS`), and panel sizing (`PANEL_CSS`).

use dioxus::prelude::*;
use quadrat_core::Staleness;

use crate::motion::use_under_way;
use crate::primitives::status::StaleBanner;

pub const FRAME_CSS: &str = r#"
.w-frame {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 10px 12px 12px;
  min-width: 0;
  font-family: var(--w-font-sans);
  color: var(--w-text-primary);
  font-variant-numeric: tabular-nums;
}

.w-frame-head {
  display: flex;
  align-items: center;
  gap: 18px;
  padding: 9px 14px;
  border-radius: var(--w-r-none);
  background: var(--w-hud-reticle-bg);
  background-origin: border-box;
  border: 1px solid var(--w-border);
  min-width: 0;
}

.w-frame-brand {
  font-family: var(--w-font-display);
  font-size: 14px;
  font-weight: 400;
  letter-spacing: 0.01em;
  color: var(--w-text-strong);
  padding-right: 16px;
  border-right: 1px solid var(--w-border);
  white-space: nowrap;
}

.w-frame-head .w-fields {
  flex: 1;
}

.w-frame-action {
  flex-shrink: 0;
  border-radius: var(--w-r-none);
  border: 1px solid var(--w-border);
  background: transparent;
  color: var(--w-text-secondary);
  font-family: var(--w-font-sans);
  font-size: 11px;
  font-weight: 600;
  padding: 3px 9px;
  cursor: pointer;
  white-space: nowrap;
}

.w-frame-action:hover {
  background: var(--w-surface-2);
  color: var(--w-text-strong);
}
"#;

/// Sizing rules for a frameless popover panel host: fits content width and draws a 1px hairline.
pub const PANEL_CSS: &str = r#"
.w-frame,
.w-notice {
  width: max-content;
  box-shadow: inset 0 0 0 1px var(--w-border);
}

.w-notice {
  max-width: 560px;
}
"#;

/// Domain-neutral outer application frame with a header bar, optional refresh-activity indicator,
/// optional staleness banner, and body children.
#[component]
pub fn AppFrame(
    brand: String,
    #[props(default)] fields: Option<Element>,
    #[props(default)] action_label: Option<String>,
    #[props(default)] action_title: Option<String>,
    #[props(default)] on_action: Option<EventHandler<()>>,
    #[props(default)] staleness: Option<Staleness>,
    #[props(default)] stale_reason_label: Option<String>,
    children: Element,
) -> Element {
    let under_way = use_under_way();
    let btn_label = action_label.unwrap_or_else(|| "Quit".to_owned());
    rsx! {
        div { class: "w-frame", "data-primitive": "frame",
            header {
                class: "w-frame-head",
                "data-under-way": under_way,
                "aria-busy": under_way,
                span { class: "w-frame-brand", "{brand}" }
                if let Some(meta) = fields {
                    dl { class: "w-fields", {meta} }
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
            if let Some(stale) = staleness {
                StaleBanner {
                    staleness: stale,
                    reason_label: stale_reason_label,
                }
            }
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use quadrat_core::RecordedInstant;

    use super::*;
    use crate::primitives::field::Field;

    #[test]
    fn app_frame_renders_header_fields_and_optional_staleness_banner() {
        let html = dioxus_ssr::render_element(rsx! {
            AppFrame {
                brand: "acme".to_owned(),
                fields: rsx! {
                    Field { label: "Source", value: "local".to_owned() }
                },
                staleness: Some(Staleness {
                    last_read: RecordedInstant::from_nanos(1_796_126_710 * 1_000_000_000),
                    age_when_drawn: Some("5 min ago".to_owned()),
                    reason: "timed out".to_owned(),
                }),
                p { "body" }
            }
        });
        assert!(html.contains("class=\"w-frame\""), "{html}");
        assert!(html.contains("class=\"w-frame-head\""), "{html}");
        assert!(html.contains(">acme</span>"), "{html}");
        assert!(html.contains("class=\"w-stale-banner\""), "{html}");
        assert!(html.contains("<p>body</p>"), "{html}");
    }
}
