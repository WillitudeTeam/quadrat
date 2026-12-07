//! Example quant monitoring board proving `quadrat` renders multi-space matrices, signed PnL
//! bars, nested folds, partial completeness callouts, staleness banners, and MCP view shells
//! without any domain crate dependencies.

use dioxus::prelude::*;
use quadrat_core::{
    Axis, Band, BarScale, ChartModel, DataCompleteness, Line, Mark, Place, Quantity,
    RecordedInstant, Shape, SignedDirection, SpaceModel, Staleness, Tone, VerdictTone, chart_text,
    figures, named, said,
};
use quadrat_mcp::{ViewShellConfig, render_view_page};
use quadrat_ui::{
    AppFrame, CompletenessBadge, CompletenessCallout, Field, InteractivePeek, PAGE_CSS, Spaces,
    ThemePreset, Verdict, ZOOM_LINES_CSS, quadrat_rules_css_for,
};

fn strategy_status_space() -> SpaceModel {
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
        said: vec![said("Book", "demo-live")],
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

/// Renders the full standalone HTML page, MCP view shell HTML, and text outline.
#[must_use]
pub fn render_board() -> (String, String, String) {
    let spaces = vec![strategy_status_space(), pnl_bars_space()];
    let completeness = DataCompleteness::Partial {
        notes: vec!["secondary venue feed delayed 45s".to_owned()],
    };
    let staleness = Staleness {
        last_read: RecordedInstant::from_nanos(1_796_126_710 * 1_000_000_000),
        age_when_drawn: Some("4 min ago".to_owned()),
        reason: "venue-b snapshot timeout".to_owned(),
    };
    let outline = spaces
        .iter()
        .flat_map(|s| &s.charts)
        .map(chart_text)
        .collect::<Vec<_>>()
        .join("\n");

    let spaces_for_dom = spaces;
    let body = dioxus_ssr::render_element(rsx! {
        div { class: "w-page",
            AppFrame {
                brand: "quant-board".to_owned(),
                fields: rsx! {
                    Field { label: "Book", value: "demo-live".to_owned() }
                    Field { label: "Strategies", value: "2".to_owned() }
                },
                staleness: Some(staleness),
                CompletenessCallout { completeness: completeness.clone() }
                Spaces {
                    spaces: spaces_for_dom,
                    open: vec!["+m-mr-live".to_owned()],
                    lead: rsx! {
                        Verdict {
                            word: "Review".to_owned(),
                            tone: VerdictTone::Warn,
                            needs_attention: true,
                        }
                        CompletenessBadge { completeness }
                    },
                }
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
        assert!(page_html.contains("class=\"w-frame\""));
        assert!(page_html.contains("class=\"w-stale-banner\""));
        assert!(page_html.contains("data-completeness=\"partial\""));
        assert!(page_html.contains("data-needs-attention=\"true\""));
        assert!(page_html.contains("role=\"table\""));
        assert!(page_html.contains("+$25,400 USD"));
        assert!(!page_html.contains("text-transform"));

        assert!(mcp_html.contains("validateHostHandshake"));
        assert!(mcp_html.contains("quant_board_page"));

        assert!(outline.contains("Strategy \u{d7} Stage [strategy-matrix]"));
        assert!(outline.contains("(needs attention)"));
        assert!(outline.contains("Gate \u{d7} Result [gate-detail]"));
    }
}
