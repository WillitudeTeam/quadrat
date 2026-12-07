//! Stateless primitive (`Field`): one labelled value.
//!
//! Text has two voices. A label is sans, muted, written the way it reads. A value is data:
//! monospace with tabular figures, shown exactly as its source wrote it. A value is never
//! re-cased, and when it is too long to fit, its full text stays in the title.

use dioxus::prelude::*;
use quadrat_core::clock::format_age;

use crate::motion::use_changed;

pub const FIELD_CSS: &str = r#"
.w-fields {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 4px 22px;
  margin: 0;
  min-width: 0;
}

.w-field {
  display: inline-flex;
  align-items: baseline;
  gap: 7px;
  min-width: 0;
}

.w-label {
  font-family: var(--w-font-sans);
  font-size: 11px;
  font-weight: 400;
  color: var(--w-text-muted);
  white-space: nowrap;
}

.w-value {
  margin: 0;
  min-width: 0;
  font-family: var(--w-font-mono);
  font-size: 11px;
  font-weight: 400;
  font-variant-numeric: tabular-nums lining-nums;
  /* An equal-width face gives a space a whole letter's room, which sets the words of one value
     as far apart as two values. A quoted phrase is kept together as one. */
  word-spacing: -0.3em;
  color: var(--w-text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  /* Room below the baseline, so a link's underline is not clipped with the overflow. */
  line-height: 1.6;
}

/* A reading is an account of what the source wrote (an instant read as an age).
   It is not a quotation, so it is set in the sans voice and keeps the value's ink. */
.w-value.w-reading {
  font-family: var(--w-font-sans);
  font-size: 11.5px;
  font-weight: 500;
  word-spacing: normal;
}

/* A value that links to where it was read keeps the value's look; the underline says it opens. */
.w-value-link {
  color: inherit;
  text-decoration: underline;
  text-decoration-color: var(--w-text-muted);
  text-decoration-thickness: 1px;
  text-underline-offset: 2px;
  cursor: pointer;
}

.w-value-link:hover {
  color: var(--w-text-strong);
  text-decoration-color: var(--w-accent-border);
}

/* A second reading of the same value (a time's "18 h ago"), in the sans voice, kept with it. */
.w-value-note {
  margin-left: 7px;
  font-family: var(--w-font-sans);
  font-size: 11px;
  font-weight: 400;
  word-spacing: normal;
  color: var(--w-text-muted);
}

.w-value[data-tone="warn"] {
  color: var(--w-warn-text);
}

.w-value[data-tone="fail"] {
  color: var(--w-fail-text);
}
"#;

/// One labelled value inside a `dl.w-fields` list. `tone` is for a verdict about the value
/// (`"warn"`, `"fail"`), never for its sign.
#[component]
pub fn Field(
    #[props(into)] label: String,
    value: String,
    #[props(default)] tone: Option<&'static str>,
    /// Where the value was read; the value then opens that address.
    #[props(default)]
    href: Option<String>,
    /// The same value read another way (`"18 h ago"` beside a timestamp). One value, one field.
    #[props(default)]
    note: Option<String>,
    /// The text the value is a reading of, when the value is an account of what the source
    /// wrote (the written instant behind `"28 min ago"`). It becomes the hover title.
    #[props(default)]
    reading_of: Option<String>,
) -> Element {
    let tone = tone.unwrap_or("plain");
    let class = if reading_of.is_some() {
        "w-value w-reading"
    } else {
        "w-value"
    };
    let title = reading_of.unwrap_or_else(|| value.clone());
    // What the source wrote is what can change between two readings. An age grows by the
    // clock alone, and that is no change.
    let changed = use_changed(&title);
    rsx! {
        div { class: "w-field", "data-primitive": "field",
            dt { class: "w-label", "{label}" }
            dd {
                class: "{class}",
                "data-tone": "{tone}",
                title: "{title}",
                "data-changed": changed,
                if let Some(url) = href {
                    a {
                        class: "w-value-link",
                        href: "{url}",
                        target: "_blank",
                        rel: "noreferrer",
                        "{value}"
                    }
                } else {
                    "{value}"
                }
                if let Some(reading) = note {
                    span { class: "w-value-note", "{reading}" }
                }
            }
        }
    }
}

/// The host's clock: seconds since the Unix epoch, in a signal the host moves. A host that
/// provides one as context makes every instant read as how long ago it was and keeps that
/// current. A host that draws once and is done provides none, and an instant is then shown as
/// its source wrote it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostClock(pub Signal<u64>);

/// One labelled instant. With a host clock ([`HostClock`]) it reads as how long ago it was and
/// stays current; the instant as its source wrote it is the field's title, one hover away.
/// Without a clock, or when the text cannot be read as an instant, the written text is the
/// value and the age it had when drawn is its note.
#[component]
pub fn InstantField(
    #[props(into)] label: String,
    /// The instant exactly as its source wrote it.
    as_written: String,
    /// The same instant in seconds since the Unix epoch, when the text could be read.
    #[props(default)]
    epoch_secs: Option<u64>,
    /// How long ago that was when the model was made (`"24 h ago"`), for a host with no clock.
    #[props(default)]
    age_when_drawn: Option<String>,
    #[props(default)] tone: Option<&'static str>,
    #[props(default)] href: Option<String>,
) -> Element {
    let live_age = match (epoch_secs, try_consume_context::<HostClock>()) {
        (Some(at), Some(clock)) => Some(format_age((clock.0)(), at)),
        _ => None,
    };
    match live_age {
        Some(age) => rsx! {
            Field {
                label,
                value: age,
                reading_of: Some(as_written),
                tone,
                href,
            }
        },
        None => rsx! {
            Field {
                label,
                value: as_written,
                tone,
                href,
                note: age_when_drawn,
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_instant_reads_as_its_age_when_the_host_has_a_clock() {
        const WRITTEN: &str = "2026-11-29T23:51:53.000Z";
        const AT: u64 = 1_795_996_313;
        fn on_a_live_host() -> Element {
            let now = use_signal(|| AT + 3 * 86_400 + 2 * 3_600);
            use_context_provider(|| HostClock(now));
            rsx! {
                dl { class: "w-fields",
                    InstantField { label: "As of", as_written: WRITTEN.to_owned(), epoch_secs: Some(AT) }
                    InstantField { label: "Recorded", as_written: "soon".to_owned() }
                }
            }
        }
        let mut dom = VirtualDom::new(on_a_live_host);
        dom.rebuild_in_place();
        let live = dioxus_ssr::render(&dom);
        assert!(live.contains(&format!(
            "<dd class=\"w-value w-reading\" data-tone=\"plain\" title=\"{WRITTEN}\">3 d ago</dd>"
        )));
        assert!(
            live.contains("<dd class=\"w-value\" data-tone=\"plain\" title=\"soon\">soon</dd>")
        );

        let drawn_once = dioxus_ssr::render_element(rsx! {
            InstantField {
                label: "As of",
                as_written: WRITTEN.to_owned(),
                epoch_secs: Some(AT),
                age_when_drawn: Some("3 d ago".to_owned()),
            }
        });
        assert!(drawn_once.contains(&format!(
            "title=\"{WRITTEN}\">{WRITTEN}<span class=\"w-value-note\">3 d ago</span></dd>"
        )));
    }

    #[test]
    fn a_value_is_rendered_exactly_as_written_with_its_label() {
        let html = dioxus_ssr::render_element(rsx! {
            dl { class: "w-fields",
                Field { label: "Repository", value: "acme/Mixed-Case_repo".to_owned() }
                Field {
                    label: "Updated",
                    value: "2026-12-01T12:05:10Z".to_owned(),
                    tone: Some("warn"),
                    note: Some("3 d ago".to_owned()),
                }
            }
        });
        assert!(html.contains("<dt class=\"w-label\">Repository</dt>"));
        assert!(html.contains(">acme/Mixed-Case_repo</dd>"));
        assert!(html.contains("title=\"acme/Mixed-Case_repo\""));
        assert!(html.contains("data-tone=\"warn\""));
        assert!(
            html.contains("2026-12-01T12:05:10Z<span class=\"w-value-note\">3 d ago</span></dd>")
        );
        assert_eq!(html.matches("<dt").count(), 2);
        assert!(!FIELD_CSS.contains("text-transform"));

        let linked = dioxus_ssr::render_element(rsx! {
            Field {
                label: "Commit",
                value: "15e4e24".to_owned(),
                href: Some("https://github.com/acme/repo/commit/15e4e24f".to_owned()),
            }
        });
        assert!(linked.contains("href=\"https://github.com/acme/repo/commit/15e4e24f\""));
        assert!(linked.contains(">15e4e24</a></dd>"));
    }
}
