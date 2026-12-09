//! Example quant monitoring board proving `quadrat` expresses spatial locus hierarchies,
//! calendar time folding, conceptual taxonomies, parameterized primitive outputs (`State`,
//! `Scalar`, `Meter`, `Badge`, `Temporal`), nested folds, and MCP view shells through one
//! pure 2-axis low-entropy algebra with zero domain crate dependencies.

use dioxus::prelude::*;
use quadrat_core::{
    Axis, AxisKind, Band, BarScale, ChartModel, Line, Mark, Output, Place, Quantity,
    RecordedInstant, Shape, SignedDirection, SpaceModel, Tone, chart_text, figures_with_kinds,
    named, said,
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
                .with_tone(Tone::Accent)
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
                .with_note(vec![said("Action", "Inspect slippage before ramp")]),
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
