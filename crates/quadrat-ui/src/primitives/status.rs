//! Stateless status primitives: [`CompletenessBadge`], [`Callout`], [`CompletenessCallout`],
//! and [`StaleBanner`].
//!
//! These surface partial fetches, unavailable sources, and stale readings directly through shared
//! `--w-warn-*` and `--w-fail-*` tokens with accessible `role="status"` / `role="alert"` landmarks.

use dioxus::prelude::*;
use quadrat_core::{DataCompleteness, Staleness, VerdictTone};

use crate::primitives::field::{Field, InstantField};

pub const STATUS_CSS: &str = r#"
.w-completeness-badge {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 2px 7px;
  border-radius: var(--w-r-none);
  border: 1px solid var(--w-border);
  background: var(--w-surface-1);
  font-family: var(--w-font-sans);
  font-size: 11px;
  font-weight: 600;
  color: var(--w-text-secondary);
  white-space: nowrap;
}

.w-completeness-badge[data-completeness="partial"] {
  background: var(--w-warn-bg);
  border-color: var(--w-warn-border);
  color: var(--w-warn-text);
}

.w-completeness-badge[data-completeness="unavailable"] {
  background: var(--w-fail-bg);
  border-color: var(--w-fail-border);
  color: var(--w-fail-text);
}

.w-callout {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px 12px;
  border-radius: var(--w-r-none);
  border: 1px solid var(--w-border);
  background: var(--w-surface-1);
  font-family: var(--w-font-sans);
  font-size: 12px;
  line-height: 1.45;
  color: var(--w-text-primary);
}

.w-callout[data-tone="warn"] {
  background: var(--w-warn-bg);
  border-color: var(--w-warn-border);
  color: var(--w-warn-text);
}

.w-callout[data-tone="fail"] {
  background: var(--w-fail-bg);
  border-color: var(--w-fail-border);
  color: var(--w-fail-text);
}

.w-callout-title {
  font-weight: 600;
}

.w-callout-message {
  margin: 0;
  overflow-wrap: anywhere;
}

.w-stale-banner {
  box-sizing: border-box;
  width: 0;
  min-width: 100%;
  padding: 7px 14px;
  border-radius: var(--w-r-none);
  background: var(--w-hud-reticle-bg);
  background-origin: border-box;
  border: 1px solid var(--w-border);
}

.w-stale-banner .w-field:last-child {
  display: flex;
  flex: 1 1 100%;
}

.w-stale-banner .w-field:last-child .w-value {
  white-space: normal;
  overflow: visible;
  overflow-wrap: anywhere;
}
"#;

/// Compact badge stating whether the view's data is `Complete`, `Partial`, or `Unavailable`.
#[component]
pub fn CompletenessBadge(completeness: DataCompleteness) -> Element {
    let slug = completeness.as_slug();
    let label = completeness.label();
    rsx! {
        span {
            class: "w-completeness-badge",
            "data-primitive": "completeness-badge",
            "data-completeness": "{slug}",
            "{label}"
        }
    }
}

/// Inline status or alert callout carrying a tone, optional heading, and body message.
#[component]
pub fn Callout(
    tone: VerdictTone,
    message: String,
    #[props(default)] title: Option<String>,
    #[props(default)] completeness: Option<&'static str>,
) -> Element {
    let role = if tone == VerdictTone::Fail {
        "alert"
    } else {
        "status"
    };
    rsx! {
        div {
            class: "w-callout",
            role: "{role}",
            "data-primitive": "callout",
            "data-tone": "{tone.as_slug()}",
            "data-completeness": completeness,
            p { class: "w-callout-message",
                if let Some(heading) = title {
                    strong { class: "w-callout-title", "{heading} " }
                }
                "{message}"
            }
        }
    }
}

/// Renders a [`Callout`] whenever `completeness` is `Partial` or `Unavailable`; renders nothing
/// when `Complete`.
#[component]
pub fn CompletenessCallout(completeness: DataCompleteness) -> Element {
    let Some(message) = completeness.summary_text() else {
        return rsx! {};
    };
    let title = match &completeness {
        DataCompleteness::Complete => None,
        DataCompleteness::Partial { .. } => Some("Partial data:".to_owned()),
        DataCompleteness::Unavailable { .. } => Some("Data unavailable:".to_owned()),
    };
    rsx! {
        Callout {
            tone: completeness.tone(),
            title,
            message,
            completeness: Some(completeness.as_slug()),
        }
    }
}

/// Banner reporting when the currently displayed reading was last refreshed and why the latest
/// refresh attempt failed.
#[component]
pub fn StaleBanner(
    staleness: Staleness,
    #[props(default)] last_read_label: Option<String>,
    #[props(default)] reason_label: Option<String>,
) -> Element {
    let last_label = last_read_label.unwrap_or_else(|| "Last read".to_owned());
    let fail_label = reason_label.unwrap_or_else(|| "Refresh failed".to_owned());
    rsx! {
        div {
            class: "w-stale-banner",
            role: "status",
            "data-primitive": "stale-banner",
            dl { class: "w-fields",
                InstantField {
                    label: last_label,
                    as_written: staleness.last_read.as_written,
                    epoch_secs: Some(staleness.last_read.epoch_secs),
                    age_when_drawn: staleness.age_when_drawn,
                }
                Field {
                    label: fail_label,
                    value: staleness.reason,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use quadrat_core::RecordedInstant;

    use super::*;

    #[test]
    fn completeness_badge_and_callout_reflect_partial_and_unavailable_states() {
        let partial = DataCompleteness::Partial {
            notes: vec!["secondary feed timed out".to_owned()],
        };
        let html = dioxus_ssr::render_element(rsx! {
            CompletenessBadge { completeness: partial.clone() }
            CompletenessCallout { completeness: partial }
        });
        assert!(html.contains("data-completeness=\"partial\""), "{html}");
        assert!(html.contains("role=\"status\""), "{html}");
        assert!(html.contains("secondary feed timed out"), "{html}");

        let unavailable = DataCompleteness::Unavailable {
            reason: "upstream 503".to_owned(),
        };
        let err_html = dioxus_ssr::render_element(rsx! {
            CompletenessCallout { completeness: unavailable }
        });
        assert!(
            err_html.contains("data-completeness=\"unavailable\""),
            "{err_html}"
        );
        assert!(err_html.contains("role=\"alert\""), "{err_html}");
        assert!(err_html.contains("upstream 503"), "{err_html}");

        let complete_html = dioxus_ssr::render_element(rsx! {
            CompletenessCallout { completeness: DataCompleteness::Complete }
        });
        assert!(complete_html.is_empty(), "{complete_html}");
    }

    #[test]
    fn stale_banner_renders_last_read_and_reason() {
        let staleness = Staleness {
            last_read: RecordedInstant::from_nanos(1_796_126_710 * 1_000_000_000),
            age_when_drawn: Some("18 min ago".to_owned()),
            reason: "network unreachable".to_owned(),
        };
        let html = dioxus_ssr::render_element(rsx! {
            StaleBanner {
                staleness,
                reason_label: Some("Reading again failed".to_owned()),
            }
        });
        assert!(html.contains("class=\"w-stale-banner\""), "{html}");
        assert!(html.contains("role=\"status\""), "{html}");
        assert!(html.contains(">Last read</dt>"), "{html}");
        assert!(html.contains(">Reading again failed</dt>"), "{html}");
        assert!(html.contains("network unreachable"), "{html}");
        assert!(html.contains("18 min ago"), "{html}");
    }
}
