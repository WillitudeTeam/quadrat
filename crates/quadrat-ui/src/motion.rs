//! Purposeful motion rules and host reading-state tracking.
//!
//! Motion is reserved for five meaningful transitions:
//! - A value that changed since the viewer last looked ([`use_changed`]).
//! - A bar smoothly following an updated figure.
//! - A mark flagged as needing attention (`data-needs-attention="true"`).
//! - An in-flight refresh while the view is visible ([`Readings::under_way`]).
//! - A newly pinned filter line entering after a press.
//!
//! Nothing animates on static single-shot renders, and `prefers-reduced-motion: reduce` disables
//! all animation and transition rules.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

pub const MOTION_CSS: &str = r#"
/* The host's turn of the view is no box of its own: what it holds lies as if it were not there. */
.w-turned {
  display: contents;
}

/* A value that is not what it was when the owner last looked. */
[data-changed="true"] {
  background-color: var(--w-accent-wash);
  box-shadow: 0 0 0 2px var(--w-accent-wash);
}

/* A mark of a chart is small: its wash reaches further, so that it is found among the marks. */
.w-chart-mark[data-changed="true"] {
  box-shadow: 0 0 0 4px var(--w-accent-wash);
}

/* The host turns the view each time it opens and each time the state changes; a turn
   starts the movements over. */
[data-turn="a"] [data-changed="true"] {
  animation: w-changed-a 1600ms ease-out 1;
}

[data-turn="b"] [data-changed="true"] {
  animation: w-changed-b 1600ms ease-out 1;
}

@keyframes w-changed-a {
  from {
    background-color: var(--w-accent-flash);
    box-shadow: 0 0 0 2px var(--w-accent-flash);
  }
}

@keyframes w-changed-b {
  from {
    background-color: var(--w-accent-flash);
    box-shadow: 0 0 0 2px var(--w-accent-flash);
  }
}

/* A bar follows its figure. */
.w-chart-at {
  transition: left 600ms cubic-bezier(0.2, 0, 0, 1), width 600ms cubic-bezier(0.2, 0, 0, 1);
}

/* Marks needing attention emit three expanding rings on view turn, then rest. */
[data-turn] .w-chart-mark[data-needs-attention="true"] {
  position: relative;
}

[data-turn] .w-chart-mark[data-needs-attention="true"]::after {
  --w-calls-reach: 2.6;
  content: "";
  position: absolute;
  inset: -2px;
  border: 2px solid var(--w-series);
}

[data-turn="a"] .w-chart-mark[data-needs-attention="true"]::after {
  animation: w-calls-a 1500ms ease-out 3;
}

[data-turn="b"] .w-chart-mark[data-needs-attention="true"]::after {
  animation: w-calls-b 1500ms ease-out 3;
}

@keyframes w-calls-a {
  from {
    transform: scale(1);
    opacity: 0.8;
  }
  to {
    transform: scale(var(--w-calls-reach));
    opacity: 0;
  }
}

@keyframes w-calls-b {
  from {
    transform: scale(1);
    opacity: 0.8;
  }
  to {
    transform: scale(var(--w-calls-reach));
    opacity: 0;
  }
}

/* What the viewer fixed: the line that says what a pressed band or mark fixed comes in, once.
   It is one rule under either turn, so a turn of the view does not start it over. */
[data-turn] .w-fixed-line[data-shown-on-press="true"] {
  animation: w-shown 260ms ease-out 1;
}

@keyframes w-shown {
  from {
    opacity: 0;
    transform: translateY(4px);
  }
}

/* In-flight refresh indicator on the spaces container's top edge. */
[data-turn] .w-spaces {
  position: relative;
}

[data-turn] .w-spaces::after {
  content: "";
  position: absolute;
  top: 0;
  right: 0;
  left: 0;
  height: 2px;
  background-color: transparent;
  pointer-events: none;
}

[data-turn] .w-spaces[data-under-way="true"]::after {
  background-color: var(--w-series);
  opacity: 0.8;
  transition: background-color 150ms ease-out;
  animation: w-under-way 2400ms ease-in-out infinite;
}

@keyframes w-under-way {
  50% {
    opacity: 0.3;
  }
}

/* A reader who has asked for less motion gets none. */
@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    animation: none !important;
    transition: none !important;
  }
}
"#;

/// The host's count of the readings it has shown. A host that reads again while it runs
/// provides one as context ([`use_readings`]), and a value that changes between two readings
/// is then marked until the viewer has looked. A host that draws once provides none, and
/// nothing is marked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Readings {
    /// The number of the reading currently shown.
    pub shown: Signal<u64>,
    /// The number of the reading that was shown when the viewer last looked.
    pub seen: Signal<u64>,
    /// The host is reading again at this moment, with the view in sight.
    pub under_way: Signal<bool>,
    /// The number of the reading shown when the view last came into sight.
    in_sight_since: Signal<u64>,
}

/// The number no reading has: the viewer has not looked yet.
const NEVER: u64 = u64::MAX;

impl Readings {
    /// A new reading has arrived.
    pub fn take_a_reading(mut self, in_sight: bool) {
        let was = *self.shown.peek();
        if in_sight && was > *self.in_sight_since.peek() {
            self.seen.set(was);
        }
        self.shown.set(was + 1);
    }

    /// The view comes into sight.
    pub fn come_into_sight(mut self) {
        let shown = *self.shown.peek();
        if *self.seen.peek() == NEVER {
            self.seen.set(shown);
        }
        self.in_sight_since.set(shown);
    }

    /// The view goes out of sight: the viewer has seen what is on it.
    pub fn go_out_of_sight(mut self) {
        let shown = *self.shown.peek();
        self.seen.set(shown);
        self.say_under_way(false, false);
    }

    /// Reports whether the host is currently reading again while in sight.
    pub fn say_under_way(mut self, is_under_way: bool, in_sight: bool) {
        let says = is_under_way && in_sight;
        if *self.under_way.peek() != says {
            self.under_way.set(says);
        }
    }
}

/// Provides [`Readings`] context to every element in a live-updating host.
pub fn use_readings(in_sight: bool) -> Readings {
    let shown = use_signal(|| 1_u64);
    let seen = use_signal(|| if in_sight { 1 } else { NEVER });
    let under_way = use_signal(|| false);
    let in_sight_since = use_signal(|| 0_u64);
    use_context_provider(|| Readings {
        shown,
        seen,
        under_way,
        in_sight_since,
    })
}

/// For the `data-under-way` attribute of [`crate::Spaces`]: `Some("true")` while the host is
/// reading again.
pub fn use_under_way() -> Option<&'static str> {
    let readings = use_hook(try_consume_context::<Readings>)?;
    (readings.under_way)().then_some("true")
}

/// Wraps a live-updating host view so each turn restarts one-shot change/attention animations.
#[component]
pub fn Turned(turn: u64, children: Element) -> Element {
    let twin = if turn.is_multiple_of(2) { "a" } else { "b" };
    rsx! {
        div { class: "w-turned", "data-turn": twin, {children} }
    }
}

struct Remembered {
    drawn: String,
    since: u64,
    seen: String,
}

/// For the `data-changed` attribute of an element showing `value`: `Some("true")` when the
/// value differs from what was shown when the viewer last looked.
pub fn use_changed(value: &str) -> Option<&'static str> {
    let memory = use_hook(|| {
        Rc::new(RefCell::new(Remembered {
            drawn: value.to_owned(),
            since: 0,
            seen: value.to_owned(),
        }))
    });
    let readings = use_hook(try_consume_context::<Readings>)?;
    let (shown, seen) = ((readings.shown)(), (readings.seen)());
    let mut memory = memory.borrow_mut();
    let memory = &mut *memory;
    if memory.since <= seen {
        memory.seen.clone_from(&memory.drawn);
    }
    if memory.drawn != value {
        value.clone_into(&mut memory.drawn);
        memory.since = shown;
    }
    (memory.since > seen && memory.seen != value).then_some("true")
}

#[cfg(test)]
mod tests {
    use dioxus::core::NoOpMutations;
    use quadrat_core::{Axis, ChartModel, Mark, Output, Place, Tone, named};

    use super::*;
    use crate::chart::Spaces;

    #[component]
    fn ObservedValue(value: String) -> Element {
        let changed = use_changed(&value);
        rsx! {
            dd { class: "w-value", title: "{value}", "data-changed": changed, "{value}" }
        }
    }

    fn places(value: Signal<String>) -> Element {
        rsx! {
            dl {
                ObservedValue { value: value() }
            }
            dl {
                ObservedValue { value: value() }
                ObservedValue { value: value() }
                ObservedValue { value: "200".to_owned() }
            }
        }
    }

    fn panel() -> Element {
        use_readings(false);
        let value = use_signal(|| "calm".to_owned());
        use_context_provider(|| value);
        places(value)
    }

    fn window() -> Element {
        use_readings(true);
        let value = use_signal(|| "calm".to_owned());
        use_context_provider(|| value);
        places(value)
    }

    fn hosted(host: fn() -> Element) -> (VirtualDom, Readings, Signal<String>) {
        let mut dom = VirtualDom::new(host);
        dom.rebuild_in_place();
        let (readings, value) = dom.in_scope(ScopeId::APP, || {
            (
                consume_context::<Readings>(),
                consume_context::<Signal<String>>(),
            )
        });
        (dom, readings, value)
    }

    fn marks(dom: &mut VirtualDom) -> usize {
        dom.render_immediate(&mut NoOpMutations);
        dioxus_ssr::render(dom)
            .matches("data-changed=\"true\"")
            .count()
    }

    #[test]
    fn a_value_is_marked_when_it_is_not_what_the_viewer_last_saw_there() {
        let (mut dom, readings, mut value) = hosted(panel);
        let mut reads = |dom: &mut VirtualDom, new: &str, in_sight: bool| {
            dom.in_scope(ScopeId::APP, || {
                readings.take_a_reading(in_sight);
                value.set(new.to_owned());
            });
        };
        assert_eq!(marks(&mut dom), 0);

        reads(&mut dom, "warn", false);
        assert_eq!(marks(&mut dom), 0);
        dom.in_scope(ScopeId::APP, || readings.come_into_sight());
        assert_eq!(marks(&mut dom), 0);

        reads(&mut dom, "breach", true);
        assert_eq!(marks(&mut dom), 3);
        let html = dioxus_ssr::render(&dom);
        assert!(
            html.contains("title=\"breach\" data-changed=\"true\">breach</dd>"),
            "{html}"
        );
        assert!(html.contains("title=\"200\">200</dd>"), "{html}");
        reads(&mut dom, "breach", true);
        assert_eq!(marks(&mut dom), 0);

        dom.in_scope(ScopeId::APP, || readings.go_out_of_sight());
        reads(&mut dom, "halted", false);
        reads(&mut dom, "halted", false);
        assert_eq!(marks(&mut dom), 3);
        dom.in_scope(ScopeId::APP, || readings.come_into_sight());
        reads(&mut dom, "halted", true);
        assert_eq!(marks(&mut dom), 3);
        reads(&mut dom, "halted", true);
        assert_eq!(marks(&mut dom), 0);

        dom.in_scope(ScopeId::APP, || readings.go_out_of_sight());
        reads(&mut dom, "calm", false);
        reads(&mut dom, "halted", false);
        assert_eq!(marks(&mut dom), 0);
        reads(&mut dom, "calm", false);
        assert_eq!(marks(&mut dom), 3);
        reads(&mut dom, "halted", false);
        assert_eq!(marks(&mut dom), 0);
    }

    #[test]
    fn in_a_window_a_mark_lasts_from_the_reading_that_made_it_to_the_next() {
        let (mut dom, readings, mut value) = hosted(window);
        assert_eq!(marks(&mut dom), 0);
        dom.in_scope(ScopeId::APP, || {
            readings.take_a_reading(true);
            value.set("warn".to_owned());
        });
        assert_eq!(marks(&mut dom), 3);
        dom.in_scope(ScopeId::APP, || readings.take_a_reading(true));
        assert_eq!(marks(&mut dom), 0);
    }

    fn spaces_host() -> Element {
        rsx! {
            Spaces { spaces: Vec::new() }
        }
    }

    #[test]
    fn a_reading_is_said_to_be_under_way_while_it_is_and_the_view_is_in_sight() {
        fn reading_again() -> Element {
            use_readings(true);
            spaces_host()
        }
        let mut dom = VirtualDom::new(reading_again);
        dom.rebuild_in_place();
        let readings = dom.in_scope(ScopeId::APP, consume_context::<Readings>);
        let mut after = |host_says: &dyn Fn(Readings)| {
            dom.in_scope(ScopeId::APP, || host_says(readings));
            dom.render_immediate(&mut NoOpMutations);
            dioxus_ssr::render(&dom)
        };
        let lit = "<div class=\"w-spaces\" data-under-way=\"true\" aria-busy=\"true\"></div>";
        let dark = "<div class=\"w-spaces\"></div>";
        assert_eq!(after(&|_| {}), dark);
        assert_eq!(after(&|readings| readings.say_under_way(true, true)), lit);
        assert_eq!(after(&|readings| readings.say_under_way(true, true)), lit);
        assert_eq!(after(&|readings| readings.say_under_way(false, true)), dark);

        assert_eq!(after(&|readings| readings.say_under_way(true, false)), dark);
        assert_eq!(after(&|readings| readings.say_under_way(true, true)), lit);
        assert_eq!(after(&|readings| readings.go_out_of_sight()), dark);
        assert_eq!(after(&|readings| readings.say_under_way(true, false)), dark);

        let mut dom = VirtualDom::new(spaces_host);
        dom.rebuild_in_place();
        assert_eq!(dioxus_ssr::render(&dom), dark);
    }

    #[test]
    fn a_host_that_draws_once_marks_nothing() {
        fn drawn_once() -> Element {
            let value = use_signal(|| "calm".to_owned());
            use_context_provider(|| value);
            rsx! {
                ObservedValue { value: value() }
            }
        }
        let mut dom = VirtualDom::new(drawn_once);
        dom.rebuild_in_place();
        let mut value = dom.in_scope(ScopeId::APP, consume_context::<Signal<String>>);
        dom.in_scope(ScopeId::APP, || value.set("warn".to_owned()));
        dom.render_immediate(&mut NoOpMutations);
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(">warn</dd>"), "{html}");
        assert!(!html.contains("data-changed"), "{html}");
    }

    fn rules(css: &str) -> Vec<(String, String)> {
        let mut text = String::new();
        let mut rest = css;
        while let Some(at) = rest.find("/*") {
            text.push_str(&rest[..at]);
            rest = rest[at..].split_once("*/").map_or("", |(_, after)| after);
        }
        text.push_str(rest);

        let mut found = Vec::new();
        let mut rest = text.as_str();
        while let Some(open) = rest.find('{') {
            let selector = rest[..open].trim().to_owned();
            let mut depth = 0_usize;
            let mut close = open;
            for (at, letter) in rest[open..].char_indices() {
                match letter {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    close = open + at;
                    break;
                }
            }
            let body = &rest[open + 1..close];
            if selector.starts_with("@media") {
                for (inner, body) in rules(body) {
                    found.push((format!("{selector} {inner}"), body));
                }
            } else {
                found.push((selector, body.trim().to_owned()));
            }
            rest = &rest[close + 1..];
        }
        found
    }

    #[test]
    fn each_turn_of_the_view_goes_to_the_other_name() {
        let spaces = vec![quadrat_core::SpaceModel {
            id: "s".to_owned(),
            of: Vec::new(),
            is_kept_whole: true,
            charts: vec![ChartModel {
                id: "attn".to_owned(),
                title: "Row \u{d7} Col".to_owned(),
                x: Axis::concept(vec![named("Col", "c1")]),
                y: Axis::concept(vec![named("Row", "r1")]),
                marks: vec![
                    Mark::at("m1", Place::Band(0), Place::Band(0))
                        .with_output(Output::Badge)
                        .with_tone(Tone::Warn)
                        .with_text("Review")
                        .with_attention(true),
                ],
            }],
        }];
        let drawn = |turn: u64| {
            let spaces = spaces.clone();
            dioxus_ssr::render_element(rsx! {
                Turned { turn,
                    Spaces { spaces }
                }
            })
        };
        for (turn, twin) in [(0, "a"), (1, "b"), (2, "a"), (7, "b")] {
            let html = drawn(turn);
            assert!(
                html.starts_with(&format!("<div class=\"w-turned\" data-turn=\"{twin}\">")),
                "{html}"
            );
            assert!(html.contains("data-needs-attention=\"true\""), "{html}");
        }
    }

    fn every_other_stylesheet() -> Vec<(&'static str, String)> {
        vec![
            (
                "quadrat_rules_css()",
                crate::quadrat_rules_css().replace(MOTION_CSS, ""),
            ),
            (
                "MONOCHROME_THEME_CSS",
                crate::MONOCHROME_THEME_CSS.to_owned(),
            ),
            ("PRINT_CSS", crate::PRINT_CSS.to_owned()),
            ("KOREAN_FONT_CSS", crate::KOREAN_FONT_CSS.to_owned()),
            ("ZOOM_LINES_CSS", crate::ZOOM_LINES_CSS.to_owned()),
        ]
    }

    fn round_ms(body: &str) -> Option<u64> {
        let stated = body.split("animation:").nth(1)?.split(';').next()?;
        stated
            .split_whitespace()
            .find_map(|word| word.strip_suffix("ms")?.parse().ok())
    }

    #[test]
    fn nothing_moves_but_a_change_a_bar_what_calls_for_attention_and_what_is_under_way() {
        assert!(crate::quadrat_rules_css().contains(MOTION_CSS));
        for (name, css) in every_other_stylesheet() {
            for moving in ["animation", "transition", "@keyframes"] {
                assert!(!css.contains(moving), "{name} has a rule with `{moving}`");
            }
        }

        let (mut animated, mut followed, mut lasting, mut stopped) = (0, 0, 0, 0);
        for (selector, body) in rules(MOTION_CSS) {
            if selector.starts_with("@keyframes") {
                continue;
            }
            if selector.starts_with("@media (prefers-reduced-motion: reduce)") {
                assert!(body.contains("animation: none !important"), "{selector}");
                assert!(body.contains("transition: none !important"), "{selector}");
                stopped += 1;
                continue;
            }
            let selects: Vec<&str> = selector.split(',').map(str::trim).collect();
            let is_lasting = body.contains("infinite");
            if body.contains("animation:") && !is_lasting {
                for one in &selects {
                    if one.contains("[data-shown-on-press=\"true\"]") {
                        assert!(one.starts_with("[data-turn] "), "{one}");
                        assert!(round_ms(&body).is_some_and(|ms| ms <= 400), "{one}");
                        continue;
                    }
                    assert!(
                        one.contains("[data-changed=\"true\"]")
                            || one.contains("[data-needs-attention=\"true\"]"),
                        "`{one}` moves for something else"
                    );
                    assert!(one.starts_with("[data-turn=\""), "{one}");
                }
                animated += 1;
            }
            if is_lasting {
                for one in &selects {
                    assert!(one.starts_with("[data-turn]"), "{one}");
                    assert!(
                        one.contains("[data-under-way=\"true\"]"),
                        "`{one}` moves for something that is not under way"
                    );
                }
                assert!(!body.contains("steps("), "`{selector}` jumps");
                assert!(
                    round_ms(&body).is_some_and(|ms| ms >= 2000),
                    "`{selector}` is fast"
                );
                assert!(body.contains("transition:"), "{selector}");
                lasting += 1;
            }
            if body.contains("transition:") && !is_lasting {
                assert!(selector.starts_with(".w-chart-at"), "{selector}");
                followed += 1;
            }
        }
        assert_eq!((animated, followed, lasting, stopped), (5, 1, 1, 1));
        assert!(!MOTION_CSS.contains("animation-play-state"));
        for name in ["w-changed", "w-calls"] {
            for turn in ["a", "b"] {
                assert!(
                    MOTION_CSS.contains(&format!("@keyframes {name}-{turn} {{")),
                    "{name}-{turn}"
                );
            }
        }
        assert_eq!(MOTION_CSS.matches("@keyframes w-under-way {").count(), 1);
        assert_eq!(MOTION_CSS.matches("@keyframes w-shown {").count(), 1);
        assert_eq!(MOTION_CSS.matches("@keyframes ").count(), 6);
    }

    #[test]
    fn attention_rings_use_one_unified_mark_rule() {
        for turn in ["a", "b"] {
            let rule = format!(
                "[data-turn=\"{turn}\"] .w-chart-mark[data-needs-attention=\"true\"]::after {{\n  animation: w-calls-{turn} 1500ms ease-out 3;\n}}"
            );
            assert!(MOTION_CSS.contains(&rule), "{rule}");
        }
    }
}
