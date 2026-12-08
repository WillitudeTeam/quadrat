//! A chart of two axes: the pure data model for tables and plots.
//!
//! An axis is either a list of names ([`Axis::Bands`]: each name has a band of one unit) or an
//! amount ([`Axis::Real`]: a line with a direction). An axis is of one type: the cases of one
//! closed type, or the ids of one kind of thing. A [`Mark`] stands at a place on each axis: in
//! a band, at a point of an amount, or over a stretch of one. A band and a mark each say what
//! they are when asked, and may hold further charts folded under them: the dimensions that two
//! axes cannot show.

use serde::{Deserialize, Serialize};

use crate::scale::LineBar;

/// A label and the value it has, as a card or a chart's head says them.
pub type Said = (String, String);

/// What a mark or a value is drawn in. Hue is the accent's and a verdict's; the rest is ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tone {
    #[default]
    Plain,
    Accent,
    Dim,
    Warn,
    Fail,
}

/// How a mark is drawn. What is decided is filled, what is not is hollow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Shape {
    #[default]
    Filled,
    Hollow,
    /// A thing standing at a place, where the others are records.
    Ring,
    /// A line across the band at one point of an amount.
    Tick,
    /// A 1D attribute value or symbol written directly in the cell without a separate dot.
    Value,
}

impl Tone {
    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Accent => "accent",
            Self::Dim => "dim",
            Self::Warn => "warn",
            Self::Fail => "fail",
        }
    }
}

impl Shape {
    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::Filled => "filled",
            Self::Hollow => "hollow",
            Self::Ring => "ring",
            Self::Tick => "tick",
            Self::Value => "value",
        }
    }
}

/// Where a mark stands on one axis.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Place {
    /// In the band of this index.
    Band(usize),
    /// At this percent of an amount's axis.
    At(f64),
    /// From this percent to that percent of an amount's axis.
    Span(f64, f64),
}

/// What kind of name a band has, by the kind of type the source keeps it in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Naming {
    /// One of the cases of a type: the type says every name there can be, and their order.
    #[default]
    Case,
    /// The id of one thing the source holds: how many there are, only the source says.
    Id,
}

impl Naming {
    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::Case => "case",
            Self::Id => "id",
        }
    }
}

/// One name on an axis of names.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Band {
    /// Names the band among the bands of its axis.
    pub id: String,
    pub naming: Naming,
    /// The domain word for what the value is. Not repeated where the band before has the same.
    pub label: Option<String>,
    /// The band's own name or figure, as its source writes it.
    pub value: Option<String>,
    /// The names it stands under on its axis, the outermost first, each a band with nothing
    /// under it. A band has one such name at each step, so the bands side by side under the
    /// same one are a branch of a tree, and the name is written once over all of them.
    pub under: Vec<Band>,
    /// As a name others stand under: its branch is drawn closed, as one band of its own name
    /// with the marks of all of them, until it is opened. As a band of the axis: it is such a
    /// branch, closed.
    pub closes: bool,
    pub tone: Tone,
    /// The band the thing drawn stands in now.
    pub is_current: bool,
    /// What the band's marks amount to on the other axis, as the source wrote it. It is the
    /// marks' place in words, so it is written where the marks end and not in the axis's head.
    pub figure: Option<String>,
    /// Where the band stands on the dimensions the chart does not draw: each a name and a value.
    pub card: Vec<Said>,
    /// What is said of the band in a sentence, which stands on no dimension.
    pub note: Vec<Said>,
    pub fold: Vec<ChartModel>,
    /// Its fold is drawn in place under the chart's head from the first, and no press opens or
    /// closes it: what the chart's subject is made of, where the subject itself is one thing.
    pub is_unfolded: bool,
}

/// An axis of an amount: a line from 0 to 100 percent of what it measures.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RealAxis {
    pub name: String,
    /// Places on the line that are named, each a percent and its name.
    pub ticks: Vec<(f64, String)>,
    /// The amount goes below zero too: the line points both ways.
    pub is_signed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Axis {
    Bands(Vec<Band>),
    Real(RealAxis),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    /// Names the mark among the marks of its chart.
    pub id: String,
    pub x: Place,
    pub y: Place,
    #[serde(default)]
    pub shape: Shape,
    #[serde(default)]
    pub tone: Tone,
    /// Written beside the mark.
    #[serde(default)]
    pub text: Option<String>,
    /// Where it stands on an amount in the amount's own figures: what the percent that places
    /// it stands for. It is written at the mark when the mark is asked about. None where the
    /// band's figure at the row's end says it already, or the model has only the place.
    #[serde(default)]
    pub amount: Option<String>,
    /// The source flags this mark as requiring human attention.
    #[serde(default)]
    pub needs_attention: bool,
    /// Which one it is among the marks at its coordinate: the dimension folded into the cell.
    #[serde(default)]
    pub index: Vec<Said>,
    /// What is stated at the mark: each a name and a value.
    #[serde(default)]
    pub card: Vec<Said>,
    /// What is said of the mark in a sentence, which stands on no dimension.
    #[serde(default)]
    pub note: Vec<Said>,
    #[serde(default)]
    pub fold: Vec<ChartModel>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartModel {
    pub id: String,
    pub title: String,
    /// What is true of the whole chart and has no place on its axes.
    #[serde(default)]
    pub said: Vec<Said>,
    /// What is true of the whole chart and holds charts of its own: it is no member of either
    /// axis, so it stands at the chart's head and is pressed there.
    #[serde(default)]
    pub of_whole: Vec<Band>,
    pub x: Axis,
    pub y: Axis,
    #[serde(default)]
    pub marks: Vec<Mark>,
}

impl Mark {
    /// Builds a compact JSON payload for instant 1D leaf peek popovers.
    #[must_use]
    pub fn peek_json(
        &self,
        is_amount: bool,
        row_head: Option<&(Option<String>, String)>,
    ) -> Option<String> {
        if self.shape == Shape::Value {
            return None;
        }
        if !self.fold.is_empty() && !is_amount {
            return None;
        }
        if self.index.is_empty()
            && self.amount.is_none()
            && self.card.is_empty()
            && self.note.is_empty()
        {
            return None;
        }
        let mut out = String::from("{");
        let mut first = true;
        if let Some((label, value)) = self.index.first() {
            out.push_str("\"subtitle\":");
            push_json_str(&mut out, label);
            out.push_str(",\"title\":");
            push_json_str(&mut out, value);
            first = false;
        } else if let Some((label, value)) = row_head {
            if let Some(label) = label {
                out.push_str("\"subtitle\":");
                push_json_str(&mut out, label);
                out.push(',');
            }
            out.push_str("\"title\":");
            push_json_str(&mut out, value);
            first = false;
        }
        if let Some(amount) = &self.amount {
            if !first {
                out.push(',');
            }
            out.push_str("\"badge\":");
            push_json_str(&mut out, amount);
            first = false;
        }
        if !self.card.is_empty() {
            if !first {
                out.push(',');
            }
            out.push_str("\"rows\":");
            push_json_pairs(&mut out, &self.card);
            first = false;
        }
        if !self.note.is_empty() {
            if !first {
                out.push(',');
            }
            out.push_str("\"notes\":");
            push_json_pairs(&mut out, &self.note);
        }
        out.push('}');
        Some(out)
    }
}

fn push_json_str(out: &mut String, raw: &str) {
    out.push('"');
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn push_json_pairs(out: &mut String, pairs: &[Said]) {
    out.push('[');
    for (i, (k, v)) in pairs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('[');
        push_json_str(out, k);
        out.push(',');
        push_json_str(out, v);
        out.push(']');
    }
    out.push(']');
}

impl ChartModel {
    /// Extracts the curried codomain stages (`A × B -> C × D -> ...`) folded inside marks.
    #[must_use]
    pub fn folded_codomain_steps(&self) -> Vec<String> {
        let mut steps = Vec::new();
        let mut current = self;
        while !current.marks.is_empty() {
            let mut titles: Vec<&str> = Vec::new();
            let mut next_chart: Option<&ChartModel> = None;
            for mark in &current.marks {
                for sub in &mark.fold {
                    if !sub.title.is_empty() && !titles.contains(&sub.title.as_str()) {
                        titles.push(sub.title.as_str());
                    }
                    let has_deeper = sub.marks.iter().any(|m| !m.fold.is_empty());
                    if (next_chart.is_none() && !sub.marks.is_empty()) || has_deeper {
                        next_chart = Some(sub);
                    }
                }
            }
            if titles.is_empty() {
                break;
            }
            let step = if titles.len() == 1 {
                titles[0].to_owned()
            } else {
                format!("({})", titles.join(", "))
            };
            steps.push(step);
            match next_chart {
                Some(next) => current = next,
                None => break,
            }
        }
        steps
    }

    /// The charts one step under this one: what is folded under what is true of the whole, then
    /// under its marks, then under its bands.
    #[must_use]
    pub fn folded(&self) -> Vec<&Self> {
        self.of_whole
            .iter()
            .flat_map(|band| &band.fold)
            .chain(self.marks.iter().flat_map(|mark| &mark.fold))
            .chain(
                self.x
                    .bands()
                    .iter()
                    .chain(self.y.bands())
                    .flat_map(|band| &band.fold),
            )
            .collect()
    }

    /// The charts folded under the band or mark of this id, here or in any chart folded under
    /// this one.
    #[must_use]
    pub fn fold_of(&self, id: &str) -> Option<&[ChartModel]> {
        let folds = self
            .x
            .bands()
            .iter()
            .chain(self.y.bands())
            .chain(&self.of_whole)
            .map(|band| (band.id.as_str(), band.fold.as_slice()))
            .chain(
                self.marks
                    .iter()
                    .map(|mark| (mark.id.as_str(), mark.fold.as_slice())),
            )
            .filter(|(_, fold)| !fold.is_empty());
        for (fold_id, fold) in folds {
            if fold_id == id {
                return Some(fold);
            }
            if let Some(found) = fold.iter().find_map(|chart| chart.fold_of(id)) {
                return Some(found);
            }
        }
        None
    }
}

impl Axis {
    /// The axis's bands; none where it is an amount.
    #[must_use]
    pub fn bands(&self) -> &[Band] {
        match self {
            Self::Bands(bands) => bands,
            Self::Real(_) => &[],
        }
    }
}

/// Builds one `(label, value)` pair.
#[must_use]
pub fn said(label: &str, value: impl Into<String>) -> Said {
    (label.to_owned(), value.into())
}

/// What a table is called: the product of its two dimensions, the one down first.
#[must_use]
pub fn product(down: &str, across: &str) -> String {
    format!("{down} \u{d7} {across}")
}

/// The product of the names of two axes of names, read from their bands.
#[must_use]
pub fn product_of(down: &[Band], across: &[Band]) -> String {
    let of = |bands: &[Band]| {
        bands
            .iter()
            .find_map(|band| band.label.clone())
            .unwrap_or_default()
    };
    product(&of(down), &of(across))
}

/// Builds a 0-axis point chart representing a single subject and the dimensions stated of it.
#[must_use]
pub fn point(id: &str, title: &str, head: Vec<Said>) -> ChartModel {
    ChartModel {
        id: id.to_owned(),
        title: title.to_owned(),
        said: head,
        of_whole: Vec::new(),
        x: Axis::Bands(Vec::new()),
        y: Axis::Bands(Vec::new()),
        marks: Vec::new(),
    }
}

/// Builds a simple labelled [`Band`] whose `id` equals `value`.
#[must_use]
pub fn named(label: &str, value: impl Into<String>) -> Band {
    let value = value.into();
    Band {
        id: value.clone(),
        label: Some(label.to_owned()),
        value: Some(value),
        ..Band::default()
    }
}

/// A line of a table of figures: its name and its figure, and its bar on the table's one scale.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub label: String,
    pub value: String,
    pub tone: Tone,
    pub card: Vec<Said>,
    /// Each bar or tick of the line: where, how drawn, and what it is called where the line has
    /// more than one.
    pub drawn: Vec<(Place, Shape, &'static str)>,
}

impl Line {
    #[must_use]
    pub fn new(label: &str, value: impl Into<String>) -> Self {
        Self {
            label: label.to_owned(),
            value: value.into(),
            tone: Tone::Plain,
            card: Vec::new(),
            drawn: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    #[must_use]
    pub fn bar(mut self, bar: Option<LineBar>, shape: Shape, name: &'static str) -> Self {
        if let Some(bar) = bar {
            self.drawn
                .push((Place::Span(bar.start_pct, bar.end_pct), shape, name));
        }
        self
    }

    #[must_use]
    pub fn tick(mut self, at_pct: Option<f64>, name: &'static str) -> Self {
        if let Some(at) = at_pct {
            self.drawn.push((Place::At(at), Shape::Tick, name));
        }
        self
    }

    #[must_use]
    pub fn with(mut self, label: &str, value: Option<String>) -> Self {
        if let Some(value) = value {
            self.card.push(said(label, value));
        }
        self
    }
}

/// A table of figures as a chart: a band for each line, and the figures' one scale across.
#[must_use]
pub fn figures(
    id: &str,
    title: &str,
    scale: &str,
    head: Vec<Said>,
    lines: Vec<Line>,
) -> ChartModel {
    let mut bands = Vec::new();
    let mut marks = Vec::new();
    for (at, line) in lines.into_iter().enumerate() {
        let before = bands
            .iter()
            .filter(|band: &&Band| band.value.as_deref() == Some(line.label.as_str()))
            .count();
        let line_id = if before == 0 {
            format!("{id} / {}", line.label)
        } else {
            format!("{id} / {} {}", line.label, before + 1)
        };
        for (place, shape, name) in line.drawn {
            let mut index = Vec::new();
            if !name.is_empty() {
                index.push(said("Drawn", name));
            }
            marks.push(Mark {
                id: format!("{line_id}:{name}"),
                x: place,
                y: Place::Band(at),
                shape,
                tone: if line.tone == Tone::Plain {
                    Tone::Accent
                } else {
                    line.tone
                },
                text: None,
                amount: None,
                needs_attention: false,
                index,
                card: Vec::new(),
                note: Vec::new(),
                fold: Vec::new(),
            });
        }
        bands.push(Band {
            id: line_id,
            value: Some(line.label),
            figure: Some(line.value),
            tone: line.tone,
            card: line.card,
            ..Band::default()
        });
    }
    ChartModel {
        id: id.to_owned(),
        title: title.to_owned(),
        said: head,
        of_whole: Vec::new(),
        x: Axis::Real(RealAxis {
            name: scale.to_owned(),
            ticks: Vec::new(),
            is_signed: false,
        }),
        y: Axis::Bands(bands),
        marks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scale::BarScale;

    #[test]
    fn figures_builder_disambiguates_duplicate_labels_and_keeps_scale() {
        let Some(scale) = BarScale::spanning([100.0, 40.0]) else {
            panic!("scale should span");
        };
        let chart = figures(
            "summary",
            "Summary",
            "KRW",
            vec![said("Period", "2026")],
            vec![
                Line::new("Item", "100").bar(Some(scale.bar(0.0, 100.0)), Shape::Filled, "total"),
                Line::new("Item", "40")
                    .with_tone(Tone::Warn)
                    .bar(Some(scale.bar(0.0, 40.0)), Shape::Filled, "part")
                    .tick(Some(80.0), "threshold")
                    .with("Note", Some("checked".to_owned())),
            ],
        );
        assert_eq!(chart.y.bands().len(), 2);
        assert_eq!(chart.y.bands()[0].id, "summary / Item");
        assert_eq!(chart.y.bands()[1].id, "summary / Item 2");
        assert_eq!(chart.marks.len(), 3);
        assert_eq!(chart.marks[0].tone, Tone::Accent);
        assert_eq!(chart.marks[1].tone, Tone::Warn);
        assert_eq!(chart.marks[2].shape, Shape::Tick);

        let Ok(json) = serde_json::to_string(&chart) else {
            panic!("chart should serialize");
        };
        let Ok(back) = serde_json::from_str::<ChartModel>(&json) else {
            panic!("chart should deserialize");
        };
        assert_eq!(back, chart);
    }

    #[test]
    fn peek_json_escapes_and_skips_empty_or_value_marks() {
        let mut mark = Mark {
            id: "m1".to_owned(),
            x: Place::Band(0),
            y: Place::Band(0),
            shape: Shape::Filled,
            tone: Tone::Plain,
            text: None,
            amount: Some("10%".to_owned()),
            needs_attention: false,
            index: vec![said("Key", "a\"b\nc")],
            card: vec![said("Check", "yes")],
            note: vec![said("Detail", "line\\1")],
            fold: Vec::new(),
        };
        let Some(raw) = mark.peek_json(false, None) else {
            panic!("leaf mark should produce peek json");
        };
        let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw) else {
            panic!("peek json must be valid JSON: {raw}");
        };
        assert_eq!(parsed["subtitle"], "Key");
        assert_eq!(parsed["title"], "a\"b\nc");
        assert_eq!(parsed["badge"], "10%");
        assert_eq!(parsed["rows"][0][0], "Check");
        assert_eq!(parsed["notes"][0][1], "line\\1");

        mark.shape = Shape::Value;
        assert_eq!(mark.peek_json(false, None), None);
    }

    #[test]
    fn point_builder_creates_zero_axis_subject_chart() {
        let chart = point(
            "subject",
            "Subject",
            vec![said("Scope", "demo"), said("Count", "2")],
        );
        assert_eq!(chart.id, "subject");
        assert_eq!(chart.title, "Subject");
        assert_eq!(chart.said, vec![said("Scope", "demo"), said("Count", "2")]);
        assert!(chart.x.bands().is_empty());
        assert!(chart.y.bands().is_empty());
        assert!(chart.marks.is_empty());
    }

    #[test]
    fn folded_codomain_steps_and_fold_of_traverse_nested_charts() {
        let leaf = ChartModel {
            id: "leaf".to_owned(),
            title: "C \u{d7} D".to_owned(),
            said: Vec::new(),
            of_whole: Vec::new(),
            x: Axis::Bands(vec![named("D", "d1")]),
            y: Axis::Bands(vec![named("C", "c1")]),
            marks: Vec::new(),
        };
        let root = ChartModel {
            id: "root".to_owned(),
            title: "A \u{d7} B".to_owned(),
            said: Vec::new(),
            of_whole: Vec::new(),
            x: Axis::Bands(vec![named("B", "b1")]),
            y: Axis::Bands(vec![named("A", "a1")]),
            marks: vec![Mark {
                id: "m".to_owned(),
                x: Place::Band(0),
                y: Place::Band(0),
                shape: Shape::Filled,
                tone: Tone::Plain,
                text: None,
                amount: None,
                needs_attention: false,
                index: Vec::new(),
                card: Vec::new(),
                note: Vec::new(),
                fold: vec![leaf.clone()],
            }],
        };
        assert_eq!(root.folded_codomain_steps(), vec!["C \u{d7} D"]);
        assert_eq!(root.folded().len(), 1);
        assert_eq!(root.fold_of("m"), Some(std::slice::from_ref(&leaf)));
        assert_eq!(root.fold_of("missing"), None);
    }
}
