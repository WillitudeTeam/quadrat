//! Purposeful motion rules and host reading-state tracking.
//!
//! Motion is reserved for five meaningful transitions:
//! - A value that changed since the viewer last looked ([`use_changed`]).
//! - A bar smoothly following an updated figure.
//! - An item flagged as needing attention (`data-needs-attention="true"`).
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

/* The host turns the view each time it opens and each time the book's status changes; a turn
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

/* Items needing attention emit three expanding rings on view turn, then rest. */
[data-turn] .w-verdict[data-needs-attention="true"] .w-verdict-mark,
[data-turn] .w-chart-mark[data-needs-attention="true"] {
  position: relative;
}

[data-turn] .w-verdict[data-needs-attention="true"] .w-verdict-mark::after {
  --w-calls-reach: 3.6;
  content: "";
  position: absolute;
  inset: 0;
  background: inherit;
}

[data-turn] .w-chart-mark[data-needs-attention="true"]::after {
  --w-calls-reach: 2.6;
  content: "";
  position: absolute;
  inset: -2px;
  border: 2px solid var(--w-series);
}

[data-turn="a"] .w-verdict[data-needs-attention="true"] .w-verdict-mark::after,
[data-turn="a"] .w-chart-mark[data-needs-attention="true"]::after {
  animation: w-calls-a 1500ms ease-out 3;
}

[data-turn="b"] .w-verdict[data-needs-attention="true"] .w-verdict-mark::after,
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

/* What the owner fixed: the line that says what a pressed band or mark fixed comes in, once.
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

/// The host's count of the readings it has shown. A host that reads its book again while it
/// runs provides one as context ([`use_readings`]), and a value that changes between two
/// readings is then marked until the owner has looked. A host that draws once provides none,
/// and nothing is marked.
///
/// The host says what it knows of the owner's looking: that a reading has arrived, with the
/// desk in sight or not, and that the desk has come into sight or gone out of it. It also says
/// what it is doing itself: that it is reading the book at this moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Readings {
    /// The number of the reading on the desk.
    pub shown: Signal<u64>,
    /// The number of the reading that was on the desk when the owner last looked.
    pub seen: Signal<u64>,
    /// The host is reading its book at this moment, with the desk in sight. This is the one
    /// thing the desk knows to be under way without being told by a record: it is its own
    /// doing.
    pub under_way: Signal<bool>,
    /// The number of the reading that was on the desk when it last came into sight.
    in_sight_since: Signal<u64>,
}

/// The number no reading has: the owner has not looked yet.
const NEVER: u64 = u64::MAX;

impl Readings {
    /// A new reading is on the desk. With the desk in sight, the owner has seen the reading
    /// before it, if that one arrived in sight too: a mark then lasts from one reading to the
    /// next. A reading that was on the desk when the owner came to look keeps its marks one
    /// reading longer, so that none goes the moment they arrive.
    pub fn take_a_reading(mut self, in_sight: bool) {
        let was = *self.shown.peek();
        if in_sight && was > *self.in_sight_since.peek() {
            self.seen.set(was);
        }
        self.shown.set(was + 1);
    }

    /// The desk comes into sight. The first time, there is nothing the owner saw before it,
    /// and nothing reads as changed.
    pub fn come_into_sight(mut self) {
        let shown = *self.shown.peek();
        if *self.seen.peek() == NEVER {
            self.seen.set(shown);
        }
        self.in_sight_since.set(shown);
    }

    /// The desk goes out of sight: the owner has seen what is on it. Whatever the host is
    /// doing, nothing is said to be under way on a desk nobody sees.
    pub fn go_out_of_sight(mut self) {
        let shown = *self.shown.peek();
        self.seen.set(shown);
        self.say_under_way(false, false);
    }

    /// The host is reading its book at this moment or is not, and the desk is in sight or is
    /// not. Out of sight, nothing is said to be under way: a page nobody sees may take in
    /// nothing more until it is looked at again, and would then still say so, however long the
    /// reading is over. A reading that still goes on when the owner comes to look is said then.
    pub fn say_under_way(mut self, is_under_way: bool, in_sight: bool) {
        let says = is_under_way && in_sight;
        if *self.under_way.peek() != says {
            self.under_way.set(says);
        }
    }
}

/// The readings of a host that keeps reading its book, provided to every place on the desk.
/// `in_sight` says whether the owner can see the desk from the start (a window), or only once
/// it is opened (a panel).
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
/// reading again. A host that draws once reads once, before anything is drawn, and says nothing.
pub fn use_under_way() -> Option<&'static str> {
    let readings = use_hook(try_consume_context::<Readings>)?;
    (readings.under_way)().then_some("true")
}

/// What a host that keeps running draws its desk in. The host counts a turn each time the view
/// opens and each time the book's status changes, and each turn starts the movements over: a
/// change is flashed again for an owner who has just come to look, and what calls for them
/// beats again. A page drawn once is not turned, and is still.
#[component]
pub fn Turned(turn: u64, children: Element) -> Element {
    // A movement that has run does not run again for the same name, so there are two names
    // and the turn goes from one to the other.
    let twin = if turn.is_multiple_of(2) { "a" } else { "b" };
    rsx! {
        div { class: "w-turned", "data-turn": twin, {children} }
    }
}

/// What one place on the desk remembers from one drawing to the next.
struct Remembered {
    /// What the place showed when it was last drawn.
    drawn: String,
    /// The number of the reading that brought `drawn`.
    since: u64,
    /// What the owner last saw here.
    seen: String,
}

/// For the `data-changed` attribute of the element that shows `value`: `Some("true")` when the
/// value is not what this place showed when the owner last looked.
///
/// The place remembers what it showed, which reading brought that, and what the owner last saw
/// here. It tells by the readings' numbers and not by moments, so it comes out the same
/// however late the page is drawn, and whether or not a reading nobody saw was drawn: a value
/// that left and came back while the owner was away is what they last saw, and is not marked.
/// A place that has just appeared has nothing it differs from, and is not marked either.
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
    // What stood here at a reading the owner has looked at is what they saw here.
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

    use super::*;
    use crate::chart::Spaces;
    use crate::verdict::{Verdict, VerdictTone};

    #[component]
    fn ObservedValue(value: String) -> Element {
        let changed = use_changed(&value);
        rsx! {
            dd { class: "w-value", title: "{value}", "data-changed": changed, "{value}" }
        }
    }

    /// What a host that reads again draws: three places that show one value, and one that
    /// shows another.
    fn places(value: Signal<String>) -> Element {
        rsx! {
            dl {
                ObservedValue { value: value() }
            }
            Verdict { word: value(), tone: VerdictTone::Pass }
            dl {
                ObservedValue { value: value() }
                // What does not change is never marked, whatever else does.
                ObservedValue { value: "200".to_owned() }
            }
        }
    }

    /// A panel: out of sight until it is opened.
    fn panel() -> Element {
        use_readings(false);
        let value = use_signal(|| "calm".to_owned());
        use_context_provider(|| value);
        places(value)
    }

    /// A window: in sight from the start.
    fn window() -> Element {
        use_readings(true);
        let value = use_signal(|| "calm".to_owned());
        use_context_provider(|| value);
        places(value)
    }

    /// The host's readings and its value, and how many places are marked when it is drawn.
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
    fn a_value_is_marked_when_it_is_not_what_the_owner_last_saw_there() {
        let (mut dom, readings, mut value) = hosted(panel);
        // A reading that arrives with a new value, the desk in sight or not.
        let mut reads = |dom: &mut VirtualDom, new: &str, in_sight: bool| {
            dom.in_scope(ScopeId::APP, || {
                readings.take_a_reading(in_sight);
                value.set(new.to_owned());
            });
        };
        // As first drawn, nothing differs from anything.
        assert_eq!(marks(&mut dom), 0);

        // Before the owner has ever looked, a change is a change from nothing they saw: it
        // is not marked, and neither is anything when they first come to look.
        reads(&mut dom, "warn", false);
        assert_eq!(marks(&mut dom), 0);
        dom.in_scope(ScopeId::APP, || readings.come_into_sight());
        assert_eq!(marks(&mut dom), 0);

        // A reading changes the value in sight: the three places that show it are marked,
        // the one that shows another value is not.
        reads(&mut dom, "breach", true);
        assert_eq!(marks(&mut dom), 3);
        let html = dioxus_ssr::render(&dom);
        assert!(
            html.contains("title=\"breach\" data-changed=\"true\">breach</dd>"),
            "{html}"
        );
        assert!(html.contains("title=\"200\">200</dd>"), "{html}");
        // The mark lasts until the next reading, which the owner has watched arrive.
        reads(&mut dom, "breach", true);
        assert_eq!(marks(&mut dom), 0);

        // The desk goes out of sight, and readings arrive undrawn. They are told from what
        // was last seen, not from one another: the value changed in the first of them.
        dom.in_scope(ScopeId::APP, || readings.go_out_of_sight());
        reads(&mut dom, "halted", false);
        reads(&mut dom, "halted", false);
        assert_eq!(marks(&mut dom), 3);
        // The owner comes to look, and a reading arrives the moment after: the marks they
        // came for are still there. The reading after that takes them.
        dom.in_scope(ScopeId::APP, || readings.come_into_sight());
        reads(&mut dom, "halted", true);
        assert_eq!(marks(&mut dom), 3);
        reads(&mut dom, "halted", true);
        assert_eq!(marks(&mut dom), 0);

        // Out of sight again, the value leaves and comes back in two undrawn readings: it is
        // what the owner last saw there, and is not marked.
        dom.in_scope(ScopeId::APP, || readings.go_out_of_sight());
        reads(&mut dom, "calm", false);
        reads(&mut dom, "halted", false);
        assert_eq!(marks(&mut dom), 0);
        // Nor is it when the reading it left in was drawn, which a reading that arrives out
        // of sight may be.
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

    /// What [`Spaces`] says of the host's own reading.
    fn spaces_host() -> Element {
        rsx! {
            Spaces { spaces: Vec::new() }
        }
    }

    #[test]
    fn a_reading_is_said_to_be_under_way_while_it_is_and_the_desk_is_in_sight() {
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
        // Before the host has said anything, nothing is under way.
        assert_eq!(after(&|_| {}), dark);
        // It lasts while the reading does, and is gone when the host says the reading is over.
        assert_eq!(after(&|readings| readings.say_under_way(true, true)), lit);
        assert_eq!(after(&|readings| readings.say_under_way(true, true)), lit);
        assert_eq!(after(&|readings| readings.say_under_way(false, true)), dark);

        // A reading that begins with the desk out of sight is not said: the page could still
        // say it when it is next looked at, with the reading long over. The owner comes to look
        // while it still goes on, and it is said then.
        assert_eq!(after(&|readings| readings.say_under_way(true, false)), dark);
        assert_eq!(after(&|readings| readings.say_under_way(true, true)), lit);
        // The desk goes out of sight while the reading goes on: it is unsaid by the going
        // itself, and stays unsaid for as long as nobody looks.
        assert_eq!(after(&|readings| readings.go_out_of_sight()), dark);
        assert_eq!(after(&|readings| readings.say_under_way(true, false)), dark);

        // A host that draws once has read before it drew: nothing is under way on its page.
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
                Verdict { word: value(), tone: VerdictTone::Pass }
            }
        }
        let mut dom = VirtualDom::new(drawn_once);
        dom.rebuild_in_place();
        let mut value = dom.in_scope(ScopeId::APP, consume_context::<Signal<String>>);
        dom.in_scope(ScopeId::APP, || value.set("warn".to_owned()));
        dom.render_immediate(&mut NoOpMutations);
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("<span>warn</span>"), "{html}");
        assert!(!html.contains("data-changed"), "{html}");
    }

    /// The rules of a stylesheet as selector and body. A `@media` block's rules are read with
    /// the block's condition in front of each selector; a `@keyframes` block is one rule.
    fn rules(css: &str) -> Vec<(String, String)> {
        // Comments say nothing a browser reads.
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
        let drawn = |turn: u64| {
            dioxus_ssr::render_element(rsx! {
                Turned { turn,
                    Verdict { word: "Review".to_owned(), tone: VerdictTone::Warn, needs_attention: true }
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

    /// Every stylesheet there is but this one, by name.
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

    /// How long one round of a movement takes, in milliseconds, as its rule states it.
    fn round_ms(body: &str) -> Option<u64> {
        let stated = body.split("animation:").nth(1)?.split(';').next()?;
        stated
            .split_whitespace()
            .find_map(|word| word.strip_suffix("ms")?.parse().ok())
    }

    /// Movement is spent on a change, on a figure's bar, on what calls for the owner, on what
    /// the owner pressed to see and on what is being done at this moment. No stylesheet moves anything else, and nothing moves
    /// on a page drawn once. A movement runs a stated number of times, but for the one that
    /// stands for something being done: that one is stated only for what is under way, is slow,
    /// and is eased in but never out. All of it stops for a reader who asked for less motion.
    #[test]
    fn nothing_moves_but_a_change_a_bar_what_calls_for_the_owner_and_what_is_being_done() {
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
            // A rule is held to for each thing it selects.
            let selects: Vec<&str> = selector.split(',').map(str::trim).collect();
            let is_lasting = body.contains("infinite");
            if body.contains("animation:") && !is_lasting {
                // It moves for a change or for what calls for the owner, only under a host that
                // turns the view, and a stated number of times.
                for one in &selects {
                    if one.contains("[data-shown-on-press=\"true\"]") {
                        // What a press shows comes in once, and a turn does not start it over.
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
                // What goes on moving is stated only for what is under way, under a host that
                // keeps running: when the thing is over the rule no longer holds, and the
                // movement stops with it.
                for one in &selects {
                    assert!(one.starts_with("[data-turn]"), "{one}");
                    assert!(
                        one.contains("[data-under-way=\"true\"]"),
                        "`{one}` moves for something that is not under way"
                    );
                }
                // One round of it takes two seconds or more, without a jump: it is no blink.
                assert!(!body.contains("steps("), "`{selector}` jumps");
                assert!(
                    round_ms(&body).is_some_and(|ms| ms >= 2000),
                    "`{selector}` is fast"
                );
                // It comes on softly: this is the one rule besides a bar's that eases a change
                // in. Nothing eases it out, since no rule that holds without it eases anything
                // but a bar: the light is gone the moment the thing is over.
                assert!(body.contains("transition:"), "{selector}");
                lasting += 1;
            }
            if body.contains("transition:") && !is_lasting {
                assert!(selector.starts_with(".w-chart-at"), "{selector}");
                followed += 1;
            }
        }
        assert_eq!((animated, followed, lasting, stopped), (5, 1, 1, 1));
        // Nothing is kept running at rest to be woken later: what is not stated does not move.
        assert!(!MOTION_CSS.contains("animation-play-state"));
        // Each movement that starts over has a twin under the other turn, so that a turn starts
        // it over. The one that lasts has none: it does not start over, it goes on.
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

    /// Attention rings use one unified rule for both verdicts and chart marks.
    #[test]
    fn a_verdict_and_a_mark_needing_attention_ring_by_one_rule() {
        for turn in ["a", "b"] {
            let rule = format!(
                "[data-turn=\"{turn}\"] .w-verdict[data-needs-attention=\"true\"] .w-verdict-mark::after,\n[data-turn=\"{turn}\"] .w-chart-mark[data-needs-attention=\"true\"]::after {{\n  animation: w-calls-{turn} 1500ms ease-out 3;\n}}"
            );
            assert!(MOTION_CSS.contains(&rule), "{rule}");
        }
    }
}
