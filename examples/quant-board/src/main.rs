//! Example quant monitoring board proving `quadrat` expresses spatial locus hierarchies,
//! calendar time folding, conceptual taxonomies, parameterized primitive outputs (`State`,
//! `Scalar`, `Meter`, `Badge`, `Temporal`), nested folds, and MCP view shells through one
//! pure 2-axis low-entropy algebra with zero domain crate dependencies.

use dioxus::prelude::*;
use quadrat_core::{
    Axis, AxisKind, AxisSlice, Band, BarScale, ChartModel, Line, Mark, Naming, Output, Place,
    Quantity, RealAxis, RecordedInstant, Shape, SignedDirection, SpaceModel, TextBlock, Tone,
    chart_text, figures_with_kinds, named, said,
};
use quadrat_mcp::{ViewShellConfig, render_view_page};
use quadrat_ui::{
    InteractivePeek, PAGE_CSS, Spaces, ThemePreset, ZOOM_LINES_CSS, ZOOM_LINES_JS,
    quadrat_rules_css_for,
};

fn operations_space() -> SpaceModel {
    // Taxonomy-like Concept axis hierarchy: Risk (expanded) and Compliance (folded)
    let risk = Band::branch("risk", "Group", "Risk");
    let compliance = Band::branch("compliance", "Group", "Compliance");

    let gate_detail = ChartModel {
        id: "gate-detail".to_owned(),
        title: String::new(),
        x: Axis::concept(vec![named("Check", "2026-Q4")]).with_name("Check"),
        y: Axis::concept(vec![
            named("Gate", "TCA slip").with_under(vec![risk.clone()]),
            named("Gate", "Max drawdown").with_under(vec![risk]),
            named("Gate", "Audit log").with_under(vec![compliance]),
        ])
        .with_name("Gate"),
        marks: vec![
            Mark::at("g-tca", Place::Band(0), Place::Band(0))
                .with_output(Output::State)
                .with_shape(Shape::Filled)
                .with_tone(Tone::Pass)
                .with_text("1.8 bps")
                .with_amount("1.8 bps")
                .with_card(vec![said("Limit", "3.0 bps")]),
            Mark::at("g-dd", Place::Band(0), Place::Band(1))
                .with_output(Output::Badge)
                .with_shape(Shape::Hollow)
                .with_tone(Tone::Warn)
                .with_text("Review")
                .with_amount("-4.2%")
                .with_attention(true)
                .with_card(vec![said("Cap", "-5.0%")])
                .with_note(vec![said("Note", "Approaching review band")]),
            Mark::at("g-audit", Place::Band(0), Place::Band(2))
                .with_output(Output::State)
                .with_shape(Shape::Filled)
                .with_tone(Tone::Pass)
                .with_text("Verified"),
        ],
    };

    // Calendar-like Time axis hierarchy: 2026 -> { Q3 (folded), Q4 (expanded: Nov, Dec) }
    let y2026 = Band::branch("2026", "Year", "2026");
    let q3 = Band::branch("2026/Q3", "Quarter", "Q3");
    let q4 = Band::branch("2026/Q4", "Quarter", "Q4");

    // Building/region-like Space axis hierarchy: Asia -> Tokyo -> nodes; Europe (folded)
    let asia = Band::branch("asia", "Region", "Asia");
    let tokyo = Band::branch("asia/tyo", "Venue", "Tokyo");
    let europe = Band::branch("eu", "Region", "Europe");
    let london = Band::branch("eu/lon", "Venue", "London");

    let ret_pos = Quantity::new("+1.42%").with_direction(SignedDirection::Positive);
    let ret_neg = Quantity::new("-0.64%").with_direction(SignedDirection::Negative);

    let matrix = ChartModel {
        id: "locus-calendar".to_owned(),
        title: String::new(),
        x: Axis::time(vec![
            named("Month", "Aug")
                .with_id("2026-08")
                .with_under(vec![y2026.clone(), q3.clone()]),
            named("Month", "Sep")
                .with_id("2026-09")
                .with_under(vec![y2026.clone(), q3]),
            named("Month", "Nov")
                .with_id("2026-11")
                .with_under(vec![y2026.clone(), q4.clone()]),
            named("Month", "Dec")
                .with_id("2026-12")
                .with_current(true)
                .with_under(vec![y2026, q4]),
        ])
        .with_name("Calendar"),
        y: Axis::space(vec![
            named("Node", "mean-rev-v2").with_under(vec![asia.clone(), tokyo.clone()]),
            named("Node", "carry-asia").with_under(vec![asia, tokyo]),
            named("Node", "stat-arb-eu").with_under(vec![europe, london]),
        ])
        .with_name("Locus"),
        marks: vec![
            Mark::at("m-mr-q3", Place::Band(1), Place::Band(0))
                .with_output(Output::State)
                .with_shape(Shape::Filled)
                .with_tone(Tone::Pass)
                .with_text("Pass"),
            Mark::at("m-mr-nov", Place::Band(2), Place::Band(0))
                .with_quantity(&ret_pos)
                .with_tone(Tone::Accent),
            Mark::at("m-mr-dec", Place::Band(3), Place::Band(0))
                .with_output(Output::State)
                .with_shape(Shape::Filled)
                .with_tone(Tone::Warn)
                .with_text("+1.42%")
                .with_amount("+1.42%")
                .with_index(vec![said("Node", "mean-rev-v2")])
                .with_card(vec![said("Sharpe", "1.85"), said("Status", "Live")])
                .with_fold(vec![gate_detail]),
            Mark::at("m-carry-nov", Place::Band(2), Place::Band(1))
                .with_quantity(&ret_neg)
                .with_tone(Tone::Warn),
            Mark::at("m-carry-dec", Place::Band(3), Place::Band(1))
                .with_output(Output::Badge)
                .with_shape(Shape::Hollow)
                .with_tone(Tone::Warn)
                .with_text("Review")
                .with_amount("-0.64%")
                .with_attention(true)
                .with_index(vec![said("Node", "carry-asia")])
                .with_card(vec![said("Sharpe", "0.72"), said("Status", "Review")])
                .with_note(vec![said("Action", "Inspect slippage before ramp")])
                .with_blocks(vec![
                    TextBlock::prose(
                        "blk-carry-note",
                        "Execution Review",
                        "Tokyo morning auctions widened top-of-book spreads by 1.4 bps during the 12:02 UTC rebalance window. Passive limit placement captured queue priority without crossing the mid-quote.\n\nSecondary venue quote latency spiked briefly at 12:03:11 UTC; inventory caps held net exposure inside the -5.0% drawdown guard.",
                    ),
                    TextBlock::code(
                        "blk-carry-spec",
                        "Fill Snapshot",
                        "{\n  \"node\": \"carry-asia\",\n  \"window_utc\": [\"12:01:55Z\", \"12:03:25Z\"],\n  \"fills\": [\n    { \"ts\": \"12:02:04.220Z\", \"qty\": 420, \"slip_bps\": 1.4 },\n    { \"ts\": \"12:02:38.910Z\", \"qty\": 310, \"slip_bps\": 1.9 },\n    { \"ts\": \"12:03:11.040Z\", \"qty\": 185, \"slip_bps\": 2.1 }\n  ],\n  \"net_slip_bps\": 1.8\n}",
                    )
                    .with_format("json"),
                ]),
            Mark::at("m-eu-dec", Place::Band(3), Place::Band(2))
                .with_output(Output::State)
                .with_shape(Shape::Filled)
                .with_tone(Tone::Pass)
                .with_text("Idle"),
        ],
    };

    SpaceModel {
        id: "operations".to_owned(),
        of: vec![said("Book", "demo-live")],
        is_kept_whole: true,
        charts: vec![matrix],
    }
}

fn pnl_bars_space() -> SpaceModel {
    let pnl_a = Quantity::new("+$25,400")
        .with_unit("USD")
        .with_direction(SignedDirection::Positive)
        .with_raw_decimal("25400.00");
    let pnl_b = Quantity::new("-$6,200")
        .with_unit("USD")
        .with_direction(SignedDirection::Negative)
        .with_raw_decimal("-6200.00");

    let scale = BarScale::spanning([25_400.0, -6_200.0]);
    let mut chart = figures_with_kinds(
        "pnl-bars",
        "Net PnL (30d)",
        AxisKind::Concept,
        AxisKind::Concept,
        "USD",
        vec![
            Line::new("mean-rev-v2", pnl_a.display_text()).bar(
                scale.map(|s| s.bar(0.0, 25_400.0)),
                Shape::Filled,
                "net",
            ),
            Line::new("carry-asia", pnl_b.display_text())
                .with_tone(Tone::Warn)
                .bar(scale.map(|s| s.bar(-6_200.0, 0.0)), Shape::Hollow, "net")
                .with("Direction", Some(pnl_b.direction.as_slug().to_owned())),
        ],
    );

    chart.y = chart.y.with_name("Node");
    if let (Axis::Real(real), Some(scale)) = (&mut chart.x, scale) {
        real.is_signed = scale.is_signed();
        real.ticks = scale.ticks("-$6,200", "+$25,400");
    }
    if let Some(bands) = chart.y.bands_mut()
        && let Some(first) = bands.first_mut()
    {
        first.under = vec![Band {
            id: "group:alpha".to_owned(),
            label: Some("Sleeve".to_owned()),
            value: Some("Alpha".to_owned()),
            ..Band::default()
        }];
    }

    SpaceModel {
        id: "pnl".to_owned(),
        of: Vec::new(),
        is_kept_whole: false,
        charts: vec![chart],
    }
}

fn observation_space() -> SpaceModel {
    let last_read = RecordedInstant::from_nanos(1_796_126_710 * 1_000_000_000);
    let now_secs = last_read.epoch_secs + 4 * 60;

    let chart = ChartModel {
        id: "observation".to_owned(),
        title: String::new(),
        x: Axis::concept(vec![named("State", "Reading")]).with_name("State"),
        y: Axis::concept(vec![
            named("Observation", "Book")
                .with_id("obs:book")
                .with_figure("demo-live"),
            named("Observation", "Last read")
                .with_id("obs:last-read")
                .with_figure(last_read.as_written.clone()),
            named("Observation", "Refresh")
                .with_id("obs:refresh")
                .with_tone(Tone::Warn)
                .with_figure("venue-b snapshot timeout"),
            named("Observation", "Completeness")
                .with_id("obs:completeness")
                .with_tone(Tone::Warn)
                .with_figure("secondary venue feed delayed 45s"),
        ])
        .with_name("Observation"),
        marks: vec![
            Mark::at("m-obs-book", Place::Band(0), Place::Band(0))
                .with_output(Output::Badge)
                .with_shape(Shape::Hollow)
                .with_tone(Tone::Warn)
                .with_text("Review")
                .with_attention(true),
            Mark::at("m-obs-last-read", Place::Band(0), Place::Band(1))
                .with_instant(&last_read, now_secs),
            Mark::at("m-obs-refresh", Place::Band(0), Place::Band(2))
                .with_output(Output::Badge)
                .with_shape(Shape::Hollow)
                .with_tone(Tone::Warn)
                .with_text("Failed")
                .with_attention(true)
                .with_card(vec![said("Feed", "venue-b")])
                .with_note(vec![said("Reason", "venue-b snapshot timeout")]),
            Mark::at("m-obs-completeness", Place::Band(0), Place::Band(3))
                .with_output(Output::State)
                .with_shape(Shape::Hollow)
                .with_tone(Tone::Warn)
                .with_text("Partial")
                .with_card(vec![said("Completeness", "Partial")])
                .with_note(vec![said("Note", "secondary venue feed delayed 45s")]),
        ],
    };

    SpaceModel {
        id: "observation".to_owned(),
        of: Vec::new(),
        is_kept_whole: false,
        charts: vec![chart],
    }
}

const TIMELINE_BASE_MS: f64 = 1_796_126_400_000.0; // 2026-12-01T12:00:00.000Z
const TIMELINE_END_MS: f64 = TIMELINE_BASE_MS + 360_000.0; // +6 minutes

fn stage_band(value: &str) -> Band {
    Band {
        id: format!("Stage:{value}"),
        naming: Naming::Id,
        label: Some("Stage".to_owned()),
        value: Some(value.to_owned()),
        ..Band::default()
    }
}

fn timeline_spaces() -> Vec<SpaceModel> {
    let base = TIMELINE_BASE_MS;
    let spans = ChartModel {
        id: "cycle-spans".to_owned(),
        title: "Cycle Spans".to_owned(),
        x: Axis::Real(RealAxis::time_ms("UTC", base, TIMELINE_END_MS)),
        y: Axis::concept(vec![
            stage_band("ingest"),
            stage_band("rebalance"),
            stage_band("settle"),
        ])
        .with_name("Stage"),
        marks: vec![
            Mark::at(
                "sp-ingest",
                Place::Span(base, base + 130_000.0),
                Place::Band(0),
            )
            .with_output(Output::Meter)
            .with_tone(Tone::Pass)
            .with_text("2m 10s"),
            Mark::at(
                "sp-rebalance",
                Place::Span(base + 105_000.0, base + 255_000.0),
                Place::Band(1),
            )
            .with_output(Output::Meter)
            .with_tone(Tone::Accent)
            .with_text("2m 30s"),
            Mark::at(
                "sp-settle",
                Place::Span(base + 240_000.0, base + 350_000.0),
                Place::Band(2),
            )
            .with_output(Output::Meter)
            .with_tone(Tone::Warn)
            .with_text("1m 50s"),
        ],
    };

    let events = ChartModel {
        id: "cycle-events".to_owned(),
        title: "Tick Events".to_owned(),
        x: Axis::Real(RealAxis::time_ms("UTC", base, TIMELINE_END_MS)),
        y: Axis::concept(vec![
            named("Stream", "quote"),
            named("Stream", "fill"),
            named("Stream", "guard"),
        ])
        .with_name("Stream"),
        marks: vec![
            Mark::at("ev-q1", Place::At(base + 42_150.0), Place::Band(0))
                .with_shape(Shape::Filled)
                .with_tone(Tone::Dim)
                .with_amount("12:00:42.150"),
            Mark::at("ev-f1", Place::At(base + 124_220.0), Place::Band(1))
                .with_shape(Shape::Filled)
                .with_tone(Tone::Accent)
                .with_amount("12:02:04.220"),
            Mark::at("ev-f2", Place::At(base + 158_910.0), Place::Band(1))
                .with_shape(Shape::Filled)
                .with_tone(Tone::Accent)
                .with_amount("12:02:38.910"),
            Mark::at("ev-g1", Place::At(base + 191_040.0), Place::Band(2))
                .with_shape(Shape::Ring)
                .with_tone(Tone::Warn)
                .with_amount("12:03:11.040"),
            Mark::at("ev-q2", Place::At(base + 318_600.0), Place::Band(0))
                .with_shape(Shape::Filled)
                .with_tone(Tone::Pass)
                .with_amount("12:05:18.600"),
        ],
    };

    let stage_summary = ChartModel {
        id: "stage-summary".to_owned(),
        title: "Stage Metrics".to_owned(),
        x: Axis::concept(vec![named("Metric", "Peak"), named("Metric", "Status")])
            .with_name("Metric"),
        y: Axis::concept(vec![
            stage_band("ingest"),
            stage_band("rebalance"),
            stage_band("settle"),
        ])
        .with_name("Stage"),
        marks: vec![
            Mark::at("sm-in-p", Place::Band(0), Place::Band(0))
                .with_output(Output::Scalar)
                .with_text("14.2k/s"),
            Mark::at("sm-in-s", Place::Band(1), Place::Band(0))
                .with_output(Output::Badge)
                .with_tone(Tone::Pass)
                .with_text("Closed"),
            Mark::at("sm-rb-p", Place::Band(0), Place::Band(1))
                .with_output(Output::Scalar)
                .with_tone(Tone::Accent)
                .with_text("915 fills"),
            Mark::at("sm-rb-s", Place::Band(1), Place::Band(1))
                .with_output(Output::Badge)
                .with_tone(Tone::Warn)
                .with_text("Review"),
            Mark::at("sm-st-p", Place::Band(0), Place::Band(2))
                .with_output(Output::Scalar)
                .with_text("0 fails"),
            Mark::at("sm-st-s", Place::Band(1), Place::Band(2))
                .with_output(Output::Badge)
                .with_tone(Tone::Pass)
                .with_text("Settled"),
        ],
    };

    vec![
        SpaceModel {
            id: "cycle-timeline".to_owned(),
            of: Vec::new(),
            is_kept_whole: true,
            charts: vec![spans],
        },
        SpaceModel {
            id: "cycle-events".to_owned(),
            of: Vec::new(),
            is_kept_whole: false,
            charts: vec![events],
        },
        SpaceModel {
            id: "cycle-stage-metrics".to_owned(),
            of: Vec::new(),
            is_kept_whole: false,
            charts: vec![stage_summary],
        },
    ]
}

/// Renders an interactive multi-cadence continuous UTC timeline view with an active window slice
/// (`12:01:55..12:03:25`) narrowing aligned millisecond `At` events and linked discrete stages.
#[must_use]
pub fn render_timeline_window_page() -> String {
    let spaces = timeline_spaces();
    let window = AxisSlice::window(
        AxisKind::Time,
        "UTC",
        TIMELINE_BASE_MS + 115_000.0,
        TIMELINE_BASE_MS + 205_000.0,
    );
    let body = dioxus_ssr::render_element(rsx! {
        div { class: "w-page",
            Spaces {
                title: Some("continuous-timeline".to_owned()),
                spaces,
                initial_slices: vec![window],
            }
        }
    });
    let css = [
        quadrat_rules_css_for(ThemePreset::Default, false).as_str(),
        PAGE_CSS,
        ZOOM_LINES_CSS,
    ]
    .join("\n");
    format!(
        "<!doctype html>\n<html lang=\"en\" data-theme=\"dark\">\n<head>\n<meta charset=\"utf-8\">\n<title>Continuous Timeline Window Slicing</title>\n<style>{css}</style>\n</head>\n<body>\n{body}\n<script>{ZOOM_LINES_JS}</script>\n</body>\n</html>\n"
    )
}

/// Renders the unfolded multiline prose & monospace structured JSON detail view on `carry-asia`.
#[must_use]
pub fn render_unfold_prose_code_page() -> String {
    let spaces = vec![operations_space(), pnl_bars_space(), observation_space()];
    let body = dioxus_ssr::render_element(rsx! {
        div { class: "w-page",
            Spaces {
                title: Some("quant-board".to_owned()),
                spaces,
                open: vec![
                    "+2026".to_owned(),
                    "+2026/Q4".to_owned(),
                    "+asia".to_owned(),
                    "+asia/tyo".to_owned(),
                    "+m-carry-dec".to_owned(),
                ],
            }
        }
    });
    let css = [
        quadrat_rules_css_for(ThemePreset::Default, false).as_str(),
        PAGE_CSS,
        ZOOM_LINES_CSS,
    ]
    .join("\n");
    format!(
        "<!doctype html>\n<html lang=\"en\" data-theme=\"dark\">\n<head>\n<meta charset=\"utf-8\">\n<title>Unfolded Multiline Prose &amp; Monospace Code</title>\n<style>{css}</style>\n</head>\n<body>\n{body}\n<script>{ZOOM_LINES_JS}</script>\n</body>\n</html>\n"
    )
}

/// Renders the full standalone HTML page, MCP view shell HTML, and text outline.
#[must_use]
pub fn render_board() -> (String, String, String) {
    let spaces = vec![operations_space(), pnl_bars_space(), observation_space()];
    let outline = spaces
        .iter()
        .flat_map(|s| &s.charts)
        .map(chart_text)
        .collect::<Vec<_>>()
        .join("\n");

    let body = dioxus_ssr::render_element(rsx! {
        div { class: "w-page",
            Spaces {
                title: Some("quant-board".to_owned()),
                spaces,
                open: vec![
                    "+2026".to_owned(),
                    "+2026/Q4".to_owned(),
                    "+asia".to_owned(),
                    "+asia/tyo".to_owned(),
                    "+m-mr-dec".to_owned(),
                    "+risk".to_owned(),
                ],
            }
        }
    });

    let css = [
        quadrat_rules_css_for(ThemePreset::Default, false).as_str(),
        PAGE_CSS,
        ZOOM_LINES_CSS,
    ]
    .join("\n");
    let page_html = format!(
        "<!doctype html>\n<html lang=\"en\" data-theme=\"dark\">\n<head>\n<meta charset=\"utf-8\">\n<title>Quant Board Example</title>\n<style>{css}</style>\n</head>\n<body>\n{body}\n<script>{ZOOM_LINES_JS}</script>\n</body>\n</html>\n"
    );
    let mcp_html = render_view_page(&ViewShellConfig {
        title: "Quant Board MCP View",
        lang: "en",
        app_name: "quant-board-example",
        app_version: "0.1.0",
        page_tool: "quant_board_page",
        css: &css,
        waiting_text: "Loading quant board\u{2026}",
    });

    let _ = InteractivePeek(true);

    (page_html, mcp_html, outline)
}

fn main() {
    let (page_html, mcp_html, outline) = render_board();
    println!(
        "quant-board ok: page_html={}B mcp_html={}B outline={}B",
        page_html.len(),
        mcp_html.len(),
        outline.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quant_board_renders_valid_html_mcp_shell_and_text_outline() {
        let (page_html, mcp_html, outline) = render_board();
        assert!(page_html.starts_with("<!doctype html>"));
        assert!(page_html.contains("<h1 class=\"w-universe-title\">quant-board</h1>"));
        assert!(page_html.contains("data-axis-kind=\"time\""));
        assert!(page_html.contains("data-axis-kind=\"space\""));
        assert!(page_html.contains("data-axis-kind=\"concept\""));
        assert!(page_html.contains("data-opens=\"2026/Q3\""));
        assert!(page_html.contains("data-opens=\"eu\""));
        assert!(page_html.contains("data-output=\"badge\""));
        assert!(page_html.contains("data-output=\"scalar\""));
        assert!(page_html.contains("data-output=\"temporal\""));
        assert!(page_html.contains("data-output=\"meter\""));
        assert!(page_html.contains("class=\"w-chart-x-spine\""));
        assert!(page_html.contains("class=\"w-chart-y-spine\""));
        assert!(page_html.contains("data-vertical=\"rotated\""));
        assert!(page_html.contains(
            "<div class=\"w-chart-caption\" title=\"Net PnL (30d)\">Net PnL (30d)</div>"
        ));
        assert!(page_html.contains(">USD<"));
        assert!(!page_html.contains("Net PnL (30d) \u{b7} USD"));
        assert!(page_html.contains("class=\"w-chart-fold-label\""));
        assert!(page_html.contains(">Gate \u{d7} Check<"));
        assert!(!page_html.contains("w-chart-codomain"));
        assert!(page_html.contains("class=\"w-chart-zero-line\""));
        assert!(page_html.contains("data-zero=\"true\""));
        assert!(page_html.contains("__quadratDrawZoomLines"));
        assert!(page_html.contains("+$25,400 USD"));
        assert!(page_html.contains("2026-12-01T12:05:10Z"));
        assert!(!page_html.contains("text-transform"));

        let prose_code_html = render_unfold_prose_code_page();
        assert!(prose_code_html.contains("class=\"w-chart w-text-block\""));
        assert!(prose_code_html.contains("data-text-kind=\"prose\""));
        assert!(prose_code_html.contains("data-text-kind=\"code\""));
        assert!(prose_code_html.contains("Execution Review"));
        assert!(prose_code_html.contains("Fill Snapshot"));
        assert!(!prose_code_html.contains("Node = carry-asia, Month = Dec, Node = carry-asia"));

        let timeline_html = render_timeline_window_page();
        assert!(timeline_html.contains("data-continuous=\"true\""));
        assert!(timeline_html.contains("class=\"w-chart-window-band\""));
        assert!(timeline_html.contains("data-sliced=\"window\""));
        assert!(timeline_html.contains("data-press=\"ev-f1\""));
        assert!(timeline_html.contains("data-press=\"ev-g1\""));
        assert!(!timeline_html.contains("data-press=\"ev-q1\""));
        assert!(!timeline_html.contains("data-press=\"ev-q2\""));
        assert!(timeline_html.contains("915 fills"));
        assert!(!timeline_html.contains("0 fails"));

        assert!(mcp_html.contains("validateHostHandshake"));
        assert!(mcp_html.contains("quant_board_page"));

        assert!(outline.contains("Locus \u{d7} Calendar [locus-calendar]"));
        assert!(outline.contains("across (time, Calendar):"));
        assert!(outline.contains("down (space, Locus):"));
        assert!(outline.contains("Gate \u{d7} Check [gate-detail]"));
        assert!(outline.contains("Observation \u{d7} State [observation]"));
        assert!(outline.contains("secondary venue feed delayed 45s"));
    }
}
