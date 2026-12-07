//! Charts and spaces as text: what the screen draws, for a reader that has no screen.
//!
//! The text follows the chart's own shape and adds nothing to it. A chart is its title and id,
//! what is said of the whole, its two axes with every band, and its marks, each at its
//! coordinate; what is folded under a band or a mark stands under it, a step further in. Every
//! band and mark that can be asked for is written with its id in brackets, the id a press on
//! the screen asks by, so a reader of the text can ask for the same thing.

use std::fmt::Write as _;

use crate::chart::{Axis, Band, ChartModel, Mark, Place, Said, Tone};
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
    if let Some(mark) = chart.marks.iter().find(|mark| mark.id == id) {
        write_mark(out, chart, mark, 0);
        return true;
    }
    chart.folded().into_iter().any(|under| find(under, id, out))
}

fn bands(chart: &ChartModel) -> impl Iterator<Item = &Band> {
    chart
        .of_whole
        .iter()
        .chain(chart.x.bands())
        .chain(chart.y.bands())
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
    let said = if chart.said.is_empty() {
        String::new()
    } else {
        format!(": {}", pairs(&chart.said, " "))
    };
    let _ = writeln!(out, "{}{} [{}]{said}", pad(depth), chart.title, chart.id);
    for band in &chart.of_whole {
        write_band(out, band, depth + 1);
    }
    for (way, axis) in [("across", &chart.x), ("down", &chart.y)] {
        match axis {
            Axis::Bands(bands) if bands.is_empty() => {}
            Axis::Bands(bands) => {
                let _ = writeln!(out, "{}{way}:", pad(depth + 1));
                for band in bands {
                    write_band(out, band, depth + 2);
                }
            }
            Axis::Real(real) => {
                let ticks = real
                    .ticks
                    .iter()
                    .map(|(at, name)| format!("{name} at {at:.0}%"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = writeln!(
                    out,
                    "{}{way}: {} (an amount){}{ticks}",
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
}

fn write_mark(out: &mut String, chart: &ChartModel, mark: &Mark, depth: usize) {
    let place = |axis: &Axis, place: Place| match (axis, place) {
        (Axis::Bands(bands), Place::Band(at)) => bands.get(at).map_or_else(
            || format!("band {at}"),
            |band| {
                let value = band.value.as_deref().unwrap_or("(no name)");
                match &band.label {
                    Some(label) => format!("{label} = {value}"),
                    None => value.to_owned(),
                }
            },
        ),
        (Axis::Real(real), Place::At(at)) => format!("{} at {at:.1}%", real.name),
        (Axis::Real(real), Place::Span(from, to)) => {
            format!("{} from {from:.1}% to {to:.1}%", real.name)
        }
        (_, place) => format!("{place:?}"),
    };
    let mut line = format!(
        "{}{} {} at ({}, {})",
        pad(depth),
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
    use crate::chart::{RealAxis, Shape, named, said};

    #[test]
    fn chart_text_and_text_of_include_ids_and_folded_subcharts() {
        let detail = ChartModel {
            id: "detail".to_owned(),
            title: "Detail".to_owned(),
            said: Vec::new(),
            of_whole: Vec::new(),
            x: Axis::Real(RealAxis {
                name: "KRW".to_owned(),
                ticks: vec![(0.0, "0".to_owned()), (100.0, "100".to_owned())],
                is_signed: false,
            }),
            y: Axis::Bands(vec![Band {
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
            said: vec![said("Year", "2026")],
            of_whole: Vec::new(),
            x: Axis::Bands(vec![named("Month", "2026-01")]),
            y: Axis::Bands(vec![named("Account", "Assets:Cash")]),
            marks: vec![Mark {
                id: "m-1".to_owned(),
                x: Place::Band(0),
                y: Place::Band(0),
                shape: Shape::Filled,
                tone: Tone::Accent,
                text: Some("ok".to_owned()),
                amount: Some("50".to_owned()),
                needs_attention: false,
                index: Vec::new(),
                card: vec![said("Source", "bank")],
                note: vec![said("Memo", "opening")],
                fold: vec![detail],
            }],
        };
        let spaces = vec![SpaceModel {
            id: "ledger".to_owned(),
            of: Vec::new(),
            is_kept_whole: false,
            charts: vec![chart.clone()],
        }];

        let whole = chart_text(&chart);
        assert!(whole.starts_with("Account \u{d7} Month [balance]: Year 2026\n"));
        assert!(whole.contains("Month 2026-01 [2026-01]"));
        assert!(whole.contains("filled accent at (Month = 2026-01, Account = Assets:Cash) = 50 [m-1] \"ok\"; Source = bank; Memo: opening"));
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
}
