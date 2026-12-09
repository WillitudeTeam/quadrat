//! Charts and spaces as text: what the screen draws, for a reader that has no screen.
//!
//! The text follows the chart's own shape and adds nothing to it. A chart is its title and id,
//! its two axes (each labelled with its triadic kind: `time`, `space`, or `concept`) with every
//! hierarchical band, and its marks, each at its coordinate with its parameterized output kind.

use std::fmt::Write as _;

use crate::chart::{Axis, Band, ChartModel, Mark, Place, Said, TextBlock, Tone};
use crate::space::SpaceModel;

/// One chart as text, with every chart folded under it.
#[must_use]
pub fn chart_text(chart: &ChartModel) -> String {
    let mut out = String::new();
    write_chart(&mut out, chart, 0);
    out
}

/// What the chart, band or mark of this id says, with what is folded under it. None where
/// nothing has the id.
#[must_use]
pub fn text_of(spaces: &[SpaceModel], id: &str) -> Option<String> {
    let mut out = String::new();
    spaces
        .iter()
        .flat_map(|space| &space.charts)
        .any(|chart| find(chart, id, &mut out))
        .then_some(out)
}

fn find(chart: &ChartModel, id: &str, out: &mut String) -> bool {
    if chart.id == id {
        write_chart(out, chart, 0);
        return true;
    }
    if let Some(band) = bands(chart).find(|band| band.id == id) {
        write_band(out, band, 0);
        return true;
    }
    if let Some(block) = bands(chart)
        .flat_map(|band| &band.blocks)
        .chain(chart.marks.iter().flat_map(|mark| &mark.blocks))
        .find(|block| block.id == id)
    {
        write_block(out, block, 0);
        return true;
    }
    if let Some(mark) = chart.marks.iter().find(|mark| mark.id == id) {
        write_mark(out, chart, mark, 0);
        return true;
    }
    chart.folded().into_iter().any(|under| find(under, id, out))
}

fn bands(chart: &ChartModel) -> impl Iterator<Item = &Band> {
    chart.x.bands().iter().chain(chart.y.bands())
}

fn pad(depth: usize) -> String {
    "  ".repeat(depth)
}

fn pairs(said: &[Said], between: &str) -> String {
    said.iter()
        .map(|(label, value)| format!("{label}{between}{value}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn write_chart(out: &mut String, chart: &ChartModel, depth: usize) {
    let title = chart.display_title();
    let _ = writeln!(out, "{}{title} [{}]", pad(depth), chart.id);
    for (way, axis) in [("across", &chart.x), ("down", &chart.y)] {
        let kind = axis.kind().as_slug();
        match axis {
            Axis::Bands { bands, .. } if bands.is_empty() => {}
            Axis::Bands { name, bands, .. } => {
                if name.is_empty() {
                    let _ = writeln!(out, "{}{way} ({kind}):", pad(depth + 1));
                } else {
                    let _ = writeln!(out, "{}{way} ({kind}, {name}):", pad(depth + 1));
                }
                for band in bands {
                    write_band(out, band, depth + 2);
                }
            }
            Axis::Real(real) => {
                let resolved = real.resolved_ticks();
                let ticks = resolved
                    .iter()
                    .map(|(at, name)| format!("{name} at {at:.0}%"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let range = real
                    .domain
                    .map(|dom| {
                        format!(
                            " [{}..{}]",
                            real.format_value(dom.start),
                            real.format_value(dom.end)
                        )
                    })
                    .unwrap_or_default();
                let _ = writeln!(
                    out,
                    "{}{way} ({kind}): {}{range} (an amount){}{ticks}",
                    pad(depth + 1),
                    real.name,
                    if ticks.is_empty() { "" } else { ": " }
                );
            }
        }
    }
    if !chart.marks.is_empty() {
        let _ = writeln!(out, "{}marks:", pad(depth + 1));
        for mark in &chart.marks {
            write_mark(out, chart, mark, depth + 2);
        }
    }
}

fn write_band(out: &mut String, band: &Band, depth: usize) {
    let mut line = pad(depth);
    for over in &band.under {
        if let Some(label) = &over.label {
            let _ = write!(line, "{label} ");
        }
        let _ = write!(line, "{} > ", over.value.as_deref().unwrap_or_default());
    }
    if let Some(label) = &band.label {
        let _ = write!(line, "{label} ");
    }
    line.push_str(band.value.as_deref().unwrap_or("(no name)"));
    if let Some(figure) = &band.figure {
        let _ = write!(line, " = {figure}");
    }
    let _ = write!(line, " [{}]", band.id);
    if band.closes {
        line.push_str(" (folded)");
    }
    if band.is_current {
        line.push_str(" (current)");
    }
    if band.tone != Tone::Plain {
        let _ = write!(line, " ({})", band.tone.as_slug());
    }
    write_said(&mut line, &band.card, &band.note);
    let _ = writeln!(out, "{line}");
    for chart in &band.fold {
        write_chart(out, chart, depth + 1);
    }
    for block in &band.blocks {
        write_block(out, block, depth + 1);
    }
}

fn write_block(out: &mut String, block: &TextBlock, depth: usize) {
    let title = block.display_title();
    let kind = block.kind.as_slug();
    if let Some(fmt) = &block.format
        && !fmt.is_empty()
    {
        let _ = writeln!(out, "{}{title} ({kind}, {fmt}) [{}]:", pad(depth), block.id);
    } else {
        let _ = writeln!(out, "{}{title} ({kind}) [{}]:", pad(depth), block.id);
    }
    let body_pad = pad(depth + 1);
    for line in block.body.lines() {
        if line.is_empty() {
            let _ = writeln!(out);
        } else {
            let _ = writeln!(out, "{body_pad}{line}");
        }
    }
}

fn write_mark(out: &mut String, chart: &ChartModel, mark: &Mark, depth: usize) {
    let place = |axis: &Axis, place: Place| match (axis, place) {
        (Axis::Bands { bands, .. }, Place::Band(at)) => bands.get(at).map_or_else(
            || format!("band {at}"),
            |band| {
                let value = band.value.as_deref().unwrap_or("(no name)");
                match &band.label {
                    Some(label) => format!("{label} = {value}"),
                    None => value.to_owned(),
                }
            },
        ),
        (Axis::Real(real), Place::At(at)) => {
            if real.domain.is_some() {
                format!("{} at {}", real.name, real.format_value(at))
            } else {
                format!("{} at {at:.1}%", real.name)
            }
        }
        (Axis::Real(real), Place::Span(from, to)) => {
            if real.domain.is_some() {
                format!("{} {}", real.name, real.format_span(from, to))
            } else {
                format!("{} from {from:.1}% to {to:.1}%", real.name)
            }
        }
        (_, place) => format!("{place:?}"),
    };
    let mut line = format!(
        "{}{} {} {} at ({}, {})",
        pad(depth),
        mark.output.as_slug(),
        mark.shape.as_slug(),
        mark.tone.as_slug(),
        place(&chart.x, mark.x),
        place(&chart.y, mark.y)
    );
    if let Some(amount) = &mark.amount {
        let _ = write!(line, " = {amount}");
    }
    let _ = write!(line, " [{}]", mark.id);
    if let Some(text) = &mark.text {
        let _ = write!(line, " \"{text}\"");
    }
    if mark.needs_attention {
        line.push_str(" (needs attention)");
    }
    if !mark.index.is_empty() {
        let _ = write!(line, "; {}", pairs(&mark.index, " "));
    }
    write_said(&mut line, &mark.card, &mark.note);
    let _ = writeln!(out, "{line}");
    for chart in &mark.fold {
        write_chart(out, chart, depth + 1);
    }
    for block in &mark.blocks {
        write_block(out, block, depth + 1);
    }
}

/// What a band or a mark states: each value it goes to, then its sentences.
fn write_said(line: &mut String, card: &[Said], note: &[Said]) {
    if !card.is_empty() {
        let _ = write!(line, "; {}", pairs(card, " = "));
    }
    if !note.is_empty() {
        let _ = write!(line, "; {}", pairs(note, ": "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::{AxisKind, Output, RealAxis, Shape, named, said};

    #[test]
    fn chart_text_and_text_of_include_triadic_kinds_ids_and_folded_subcharts() {
        let detail = ChartModel {
            id: "detail".to_owned(),
            title: "Detail".to_owned(),
            x: Axis::Real(RealAxis {
                kind: AxisKind::Concept,
                name: "KRW".to_owned(),
                domain: None,
                ticks: vec![(0.0, "0".to_owned()), (100.0, "100".to_owned())],
                is_signed: false,
            }),
            y: Axis::concept(vec![Band {
                id: "row-1".to_owned(),
                value: Some("Cash".to_owned()),
                figure: Some("50".to_owned()),
                ..Band::default()
            }]),
            marks: Vec::new(),
        };
        let chart = ChartModel {
            id: "balance".to_owned(),
            title: "Account \u{d7} Month".to_owned(),
            x: Axis::time(vec![named("Month", "2026-01")]),
            y: Axis::space(vec![named("Locus", "HQ:Vault")]),
            marks: vec![
                Mark::at("m-1", Place::Band(0), Place::Band(0))
                    .with_output(Output::Badge)
                    .with_shape(Shape::Filled)
                    .with_tone(Tone::Accent)
                    .with_text("ok")
                    .with_amount("50")
                    .with_card(vec![said("Source", "bank")])
                    .with_note(vec![said("Memo", "opening")])
                    .with_fold(vec![detail]),
            ],
        };
        let spaces = vec![SpaceModel {
            id: "ledger".to_owned(),
            of: Vec::new(),
            is_kept_whole: false,
            charts: vec![chart.clone()],
        }];

        let whole = chart_text(&chart);
        assert!(whole.starts_with("Account \u{d7} Month [balance]\n"));
        assert!(whole.contains("across (time):"));
        assert!(whole.contains("down (space):"));
        assert!(whole.contains("Month 2026-01 [2026-01]"));
        assert!(whole.contains("badge filled accent at (Month = 2026-01, Locus = HQ:Vault) = 50 [m-1] \"ok\"; Source = bank; Memo: opening"));
        assert!(whole.contains("Detail [detail]"));

        assert_eq!(text_of(&spaces, "balance"), Some(whole));
        let Some(mark_text) = text_of(&spaces, "m-1") else {
            panic!("mark id should resolve");
        };
        assert!(mark_text.contains("[m-1]") && mark_text.contains("Detail [detail]"));
        let Some(sub_text) = text_of(&spaces, "row-1") else {
            panic!("nested band id should resolve");
        };
        assert!(sub_text.contains("Cash = 50 [row-1]"));
        assert_eq!(text_of(&spaces, "absent"), None);
    }

    #[test]
    fn chart_text_and_text_of_format_text_blocks_and_continuous_time_domains() {
        let base_ms = 1_796_126_400_000.0;
        let chart = ChartModel {
            id: "timeline".to_owned(),
            title: "Stage \u{d7} UTC".to_owned(),
            x: Axis::Real(RealAxis::time_ms("UTC", base_ms, base_ms + 60_000.0)),
            y: Axis::concept(vec![named("Stage", "build")]),
            marks: vec![
                Mark::at(
                    "m-span",
                    Place::Span(base_ms, base_ms + 30_000.0),
                    Place::Band(0),
                )
                .with_blocks(vec![
                    TextBlock::prose(
                        "blk-prose",
                        "Overview",
                        "First paragraph.\n\nSecond paragraph.",
                    ),
                    TextBlock::code("blk-code", "Spec", "{\n  \"step\": 1\n}").with_format("json"),
                ]),
                Mark::at("m-at", Place::At(base_ms + 12_345.0), Place::Band(0)),
            ],
        };
        let spaces = vec![SpaceModel {
            id: "s".to_owned(),
            of: Vec::new(),
            is_kept_whole: false,
            charts: vec![chart.clone()],
        }];

        let text = chart_text(&chart);
        assert!(
            text.contains("UTC [2026-12-01T12:00:00Z..2026-12-01T12:01:00Z]"),
            "{text}"
        );
        assert!(text.contains("UTC 12:00:00..12:00:30 (30 s)"), "{text}");
        assert!(text.contains("UTC at 2026-12-01T12:00:12.345Z"), "{text}");
        assert!(text.contains("Overview (prose) [blk-prose]:"));
        assert!(text.contains("First paragraph."));
        assert!(text.contains("Spec (code, json) [blk-code]:"));
        assert!(text.contains("\"step\": 1"));

        let Some(blk) = text_of(&spaces, "blk-code") else {
            panic!("block id should resolve in text_of");
        };
        assert!(blk.contains("Spec (code, json) [blk-code]:") && blk.contains("\"step\": 1"));
    }
}
