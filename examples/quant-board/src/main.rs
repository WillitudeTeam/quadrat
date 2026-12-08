//! Example quant monitoring board proving `quadrat` expresses subject context, freshness,
//! completeness, multi-space matrices, signed PnL bars, nested folds, and MCP view shells
//! through one unified low-entropy dimensional model with zero domain crate dependencies.

use dioxus::prelude::*;
use quadrat_core::{
    Axis, Band, BarScale, ChartModel, Line, Mark, Place, Quantity, RecordedInstant, Shape,
    SignedDirection, SpaceModel, Tone, VerdictTone, chart_text, figures, format_age, named, point,
    said,
};
use quadrat_mcp::{ViewShellConfig, render_view_page};
use quadrat_ui::{
    InteractivePeek, PAGE_CSS, Spaces, ThemePreset, Verdict, ZOOM_LINES_CSS, quadrat_rules_css_for,
};

fn strategy_status_space() -> SpaceModel {
    let subject = point(
        "quant-board",
        "quant-board",
        vec![said("Book", "demo-live"), said("Strategies", "2")],
    );

    let gate_detail = ChartModel {
        id: "gate-detail".to_owned(),
        title: "Gate \u{d7} Result".to_owned(),
        said: vec![said("Window", "2026-Q4")],
        of_whole: Vec::new(),
        x: Axis::Bands(vec![named("Result", "Check")]),
        y: Axis::Bands(vec![
            named("Gate", "TCA slip"),
            named("Gate", "Max drawdown"),
        ]),
        marks: vec![
            Mark {
                id: "g-tca".to_owned(),
                x: Place::Band(0),
                y: Place::Band(0),
                shape: Shape::Filled,
                tone: Tone::Accent,
                text: Some("1.8 bps".to_owned()),
                amount: Some("1.8 bps".to_owned()),
                needs_attention: false,
                index: Vec::new(),
                card: vec![said("Limit", "3.0 bps")],
                note: Vec::new(),
                fold: Vec::new(),
            },
            Mark {
                id: "g-dd".to_owned(),
                x: Place::Band(0),
                y: Place::Band(1),
                shape: Shape::Hollow,
                tone: Tone::Warn,
                text: Some("Review".to_owned()),
                amount: Some("-4.2%".to_owned()),
                needs_attention: true,
                index: Vec::new(),
                card: vec![said("Cap", "-5.0%")],
                note: vec![said("Note", "Approaching review band")],
                fold: Vec::new(),
            },
        ],
    };

    let matrix = ChartModel {
        id: "strategy-matrix".to_owned(),
        title: "Strategy \u{d7} Stage".to_owned(),
        said: Vec::new(),
        of_whole: Vec::new(),
        x: Axis::Bands(vec![
            named("Stage", "Research"),
            named("Stage", "Probe"),
            named("Stage", "Live"),
        ]),
        y: Axis::Bands(vec![
            named("Strategy", "mean-rev-v2"),
            named("Strategy", "carry-asia"),
        ]),
        marks: vec![
            Mark {
                id: "m-mr-live".to_owned(),
                x: Place::Band(2),
                y: Place::Band(0),
                shape: Shape::Filled,
                tone: Tone::Accent,
                text: None,
                amount: Some("+1.42%".to_owned()),
                needs_attention: false,
                index: vec![said("Strategy", "mean-rev-v2")],
                card: vec![said("Sharpe", "1.85"), said("Status", "Active")],
                note: Vec::new(),
                fold: vec![gate_detail],
            },
            Mark {
                id: "m-carry-probe".to_owned(),
                x: Place::Band(1),
                y: Place::Band(1),
                shape: Shape::Hollow,
                tone: Tone::Warn,
                text: None,
                amount: Some("-0.64%".to_owned()),
                needs_attention: true,
                index: vec![said("Strategy", "carry-asia")],
                card: vec![said("Sharpe", "0.72"), said("Status", "Review")],
                note: vec![said("Action", "Inspect slippage before ramp")],
                fold: Vec::new(),
            },
        ],
    };

    SpaceModel {
        id: "status".to_owned(),
        of: vec![said("Desk", "quant-demo")],
        is_kept_whole: true,
        charts: vec![subject, matrix],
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
    let chart = figures(
        "pnl-bars",
        "Strategy Net PnL",
        "USD",
        vec![said("Window", "30d")],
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

    let mut chart = chart;
    if let Axis::Bands(bands) = &mut chart.y
        && let Some(first) = bands.first_mut()
    {
        first.under = vec![Band {
            id: "desk:alpha".to_owned(),
            label: Some("Desk".to_owned()),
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
    let age = format_age(last_read.epoch_secs + 4 * 60, last_read.epoch_secs);

    let chart = ChartModel {
        id: "observation".to_owned(),
        title: "Observation \u{d7} State".to_owned(),
        said: vec![said("Feed", "venue-b")],
        of_whole: Vec::new(),
        x: Axis::Bands(vec![named("State", "Reading")]),
        y: Axis::Bands(vec![
            Band {
                id: "obs:last-read".to_owned(),
                label: Some("Observation".to_owned()),
                value: Some("Last read".to_owned()),
                figure: Some(last_read.as_written.clone()),
                ..Band::default()
            },
            Band {
                id: "obs:refresh".to_owned(),
                label: Some("Observation".to_owned()),
                value: Some("Refresh".to_owned()),
                tone: Tone::Warn,
                figure: Some("venue-b snapshot timeout".to_owned()),
                ..Band::default()
            },
            Band {
                id: "obs:completeness".to_owned(),
                label: Some("Observation".to_owned()),
                value: Some("Completeness".to_owned()),
                tone: Tone::Warn,
                figure: Some("secondary venue feed delayed 45s".to_owned()),
                ..Band::default()
            },
        ]),
        marks: vec![
            Mark {
                id: "m-obs-last-read".to_owned(),
                x: Place::Band(0),
                y: Place::Band(0),
                shape: Shape::Filled,
                tone: Tone::Dim,
                text: Some(age.clone()),
                amount: None,
                needs_attention: false,
                index: Vec::new(),
                card: vec![said("Recorded", last_read.as_written), said("Age", age)],
                note: Vec::new(),
                fold: Vec::new(),
            },
            Mark {
                id: "m-obs-refresh".to_owned(),
                x: Place::Band(0),
                y: Place::Band(1),
                shape: Shape::Hollow,
                tone: Tone::Warn,
                text: Some("Failed".to_owned()),
                amount: None,
                needs_attention: true,
                index: Vec::new(),
                card: vec![said("Status", "Stale")],
                note: vec![said("Reason", "venue-b snapshot timeout")],
                fold: Vec::new(),
            },
            Mark {
                id: "m-obs-completeness".to_owned(),
                x: Place::Band(0),
                y: Place::Band(2),
                shape: Shape::Hollow,
                tone: Tone::Warn,
                text: Some("Partial".to_owned()),
                amount: None,
                needs_attention: false,
                index: Vec::new(),
                card: vec![said("Completeness", "Partial")],
                note: vec![said("Note", "secondary venue feed delayed 45s")],
                fold: Vec::new(),
            },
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
    let spaces = vec![
        strategy_status_space(),
        pnl_bars_space(),
        observation_space(),
    ];
    let outline = spaces
        .iter()
        .flat_map(|s| &s.charts)
        .map(chart_text)
        .collect::<Vec<_>>()
        .join("\n");

    let body = dioxus_ssr::render_element(rsx! {
        div { class: "w-page",
            Spaces {
                spaces,
                open: vec!["+m-mr-live".to_owned()],
                lead: rsx! {
                    Verdict {
                        word: "Review".to_owned(),
                        tone: VerdictTone::Warn,
                        needs_attention: true,
                    }
                },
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
        "<!doctype html>\n<html lang=\"en\" data-theme=\"dark\">\n<head>\n<meta charset=\"utf-8\">\n<title>Quant Board Example</title>\n<style>{css}</style>\n</head>\n<body>\n{body}\n</body>\n</html>\n"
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

    // Verify InteractivePeek context compiles and renders cleanly alongside the board.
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
        assert!(page_html.contains("class=\"w-spaces\""));
        assert!(page_html.contains("data-point=\"true\""));
        assert!(page_html.contains("data-space=\"observation\""));
        assert!(page_html.contains("data-needs-attention=\"true\""));
        assert!(page_html.contains("role=\"table\""));
        assert!(page_html.contains("+$25,400 USD"));
        assert!(page_html.contains("2026-12-01T12:05:10Z"));
        assert!(page_html.contains("secondary venue feed delayed 45s"));
        assert!(!page_html.contains("text-transform"));

        assert!(mcp_html.contains("validateHostHandshake"));
        assert!(mcp_html.contains("quant_board_page"));

        assert!(outline.contains("quant-board [quant-board]: Book demo-live, Strategies 2"));
        assert!(outline.contains("Strategy \u{d7} Stage [strategy-matrix]"));
        assert!(outline.contains("(needs attention)"));
        assert!(outline.contains("Gate \u{d7} Result [gate-detail]"));
        assert!(outline.contains("Observation \u{d7} State [observation]"));
        assert!(outline.contains("secondary venue feed delayed 45s"));
    }
}
