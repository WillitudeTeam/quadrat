//! A chart of two axes: the pure data model for tables and plots.
//!
//! Every axis belongs to one of three universal ontological kinds ([`AxisKind`]):
//! - [`AxisKind::Time`]: instants, calendars, windows, or sequences.
//! - [`AxisKind::Space`]: physical loci, buildings, regions, hosts, or topologies.
//! - [`AxisKind::Concept`]: categories, entities, accounts, metrics, or states.
//!
//! An axis is either a list of hierarchical names ([`Axis::Bands`]: any band tree folds/unfolds
//! uniformly regardless of whether it is a calendar, a building, or a taxonomy) or an amount
//! ([`Axis::Real`]: a line with a direction). A [`Mark`] stands at a place on each axis and
//! selects its primitive cell representation via one parameter ([`Output`]).

use serde::{Deserialize, Serialize};

use crate::clock::{RecordedInstant, TimeSpec, format_age};
use crate::scale::{LineBar, Quantity};

/// A label and the value it has, as a card or conditioning coordinate says them.
pub type Said = (String, String);

/// The three universal ontological kinds of a dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AxisKind {
    /// Instants, calendars, windows, or sequences.
    Time,
    /// Physical loci, buildings, regions, hosts, or topologies.
    Space,
    /// Categories, entities, accounts, metrics, or states.
    #[default]
    Concept,
}

impl AxisKind {
    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::Time => "time",
            Self::Space => "space",
            Self::Concept => "concept",
        }
    }
}

/// What a mark or a band is drawn in. Hue is reserved for accent and state tones; the rest is ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tone {
    #[default]
    Plain,
    Accent,
    Dim,
    Pass,
    Warn,
    Fail,
}

impl Tone {
    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Accent => "accent",
            Self::Dim => "dim",
            Self::Pass => "pass",
            Self::Warn => "warn",
            Self::Fail => "fail",
        }
    }
}

/// Pure geometric form of a mark. What is decided is filled, what is open or pending is hollow.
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
}

impl Shape {
    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::Filled => "filled",
            Self::Hollow => "hollow",
            Self::Ring => "ring",
            Self::Tick => "tick",
        }
    }
}

/// Parameterized primitive cell presentation for a [`Mark`].
///
/// Instead of creating separate widget types per output format, every cell picks its primitive
/// presentation through this single parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Output {
    /// Geometric state glyph ([`Shape`] + [`Tone`]) with optional concise label.
    #[default]
    State,
    /// Verbatim scalar text or formatted [`Quantity`] written directly without a dot.
    Scalar,
    /// Proportional bar or meter along a [`RealAxis`] scale.
    Meter,
    /// Compact tonal emphasis badge rendered inside the cell using the unified tone palette.
    Badge,
    /// Formatted temporal reading (UTC instant, age, or period) in tabular monospace.
    Temporal,
}

impl Output {
    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::State => "state",
            Self::Scalar => "scalar",
            Self::Meter => "meter",
            Self::Badge => "badge",
            Self::Temporal => "temporal",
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
///
/// Any axis (`Time`, `Space`, or `Concept`) forms a foldable hierarchy via `under` + `closes`:
/// parent bands placed in `under` collapse into a single summary band while closed and expand
/// into spanning tree headers when opened.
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
}

impl Band {
    /// Builds a foldable parent branch band (`closes: true`) usable inside any axis's `under`
    /// chain (calendar periods, spatial buildings/zones, or conceptual groups).
    #[must_use]
    pub fn branch(
        id: impl Into<String>,
        label: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: Some(label.into()),
            value: Some(value.into()),
            closes: true,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    #[must_use]
    pub fn with_under(mut self, under: Vec<Band>) -> Self {
        self.under = under;
        self
    }

    #[must_use]
    pub fn with_figure(mut self, figure: impl Into<String>) -> Self {
        self.figure = Some(figure.into());
        self
    }

    #[must_use]
    pub const fn with_tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    #[must_use]
    pub const fn with_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }

    #[must_use]
    pub fn with_card(mut self, card: Vec<Said>) -> Self {
        self.card = card;
        self
    }
}

/// An axis of an amount: a line from 0 to 100 percent of what it measures.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RealAxis {
    pub kind: AxisKind,
    pub name: String,
    /// Places on the line that are named, each a percent and its name.
    pub ticks: Vec<(f64, String)>,
    /// The amount goes below zero too: the line points both ways.
    pub is_signed: bool,
}

impl RealAxis {
    /// Returns the percent coordinate of the `"0"` tick when present on this scale.
    #[must_use]
    pub fn zero_pct(&self) -> Option<f64> {
        self.ticks
            .iter()
            .find(|(_, label)| label.trim() == "0")
            .map(|(at, _)| *at)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Axis {
    Bands {
        #[serde(default)]
        kind: AxisKind,
        #[serde(default)]
        name: String,
        bands: Vec<Band>,
    },
    Real(RealAxis),
}

impl Axis {
    /// Builds a discrete axis with an explicit [`AxisKind`].
    #[must_use]
    pub const fn bands_of(kind: AxisKind, bands: Vec<Band>) -> Self {
        Self::Bands {
            kind,
            name: String::new(),
            bands,
        }
    }

    /// Builds a discrete [`AxisKind::Time`] axis.
    #[must_use]
    pub const fn time(bands: Vec<Band>) -> Self {
        Self::Bands {
            kind: AxisKind::Time,
            name: String::new(),
            bands,
        }
    }

    /// Builds a discrete [`AxisKind::Space`] axis.
    #[must_use]
    pub const fn space(bands: Vec<Band>) -> Self {
        Self::Bands {
            kind: AxisKind::Space,
            name: String::new(),
            bands,
        }
    }

    /// Builds a discrete [`AxisKind::Concept`] axis.
    #[must_use]
    pub const fn concept(bands: Vec<Band>) -> Self {
        Self::Bands {
            kind: AxisKind::Concept,
            name: String::new(),
            bands,
        }
    }

    /// Attaches an explicit coordinate name to this axis (discrete or continuous).
    #[must_use]
    pub fn with_name(mut self, axis_name: impl Into<String>) -> Self {
        let axis_name = axis_name.into();
        match &mut self {
            Self::Bands { name, .. } => *name = axis_name,
            Self::Real(real) => real.name = axis_name,
        }
        self
    }

    /// Returns the explicit coordinate name of this axis, if set.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Bands { name, .. } => name.as_str(),
            Self::Real(real) => real.name.as_str(),
        }
    }

    /// Returns the explicit name if non-empty, otherwise infers a label from discrete bands.
    #[must_use]
    pub fn inferred_name(&self) -> Option<String> {
        let explicit = self.name();
        if !explicit.is_empty() {
            return Some(explicit.to_owned());
        }
        match self {
            Self::Bands { bands, .. } => bands.iter().find_map(|band| {
                band.label
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        band.under
                            .first()
                            .and_then(|b| b.label.as_deref())
                            .filter(|s| !s.is_empty())
                    })
                    .map(str::to_owned)
            }),
            Self::Real(_) => None,
        }
    }

    /// Returns the triadic ontological kind of this axis.
    #[must_use]
    pub const fn kind(&self) -> AxisKind {
        match self {
            Self::Bands { kind, .. } => *kind,
            Self::Real(real) => real.kind,
        }
    }

    /// The axis's bands; none where it is an amount.
    #[must_use]
    pub fn bands(&self) -> &[Band] {
        match self {
            Self::Bands { bands, .. } => bands,
            Self::Real(_) => &[],
        }
    }

    /// Mutable access to the axis's bands when discrete.
    #[must_use]
    pub fn bands_mut(&mut self) -> Option<&mut Vec<Band>> {
        match self {
            Self::Bands { bands, .. } => Some(bands),
            Self::Real(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    /// Names the mark among the marks of its chart.
    pub id: String,
    pub x: Place,
    pub y: Place,
    #[serde(default)]
    pub output: Output,
    #[serde(default)]
    pub shape: Shape,
    #[serde(default)]
    pub tone: Tone,
    /// Written beside the mark (or as the cell's scalar/badge/temporal value).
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

impl Mark {
    /// Creates a minimal mark at `(x, y)` with default [`Output::State`], [`Shape::Filled`],
    /// and [`Tone::Plain`].
    #[must_use]
    pub fn at(id: impl Into<String>, x: Place, y: Place) -> Self {
        Self {
            id: id.into(),
            x,
            y,
            output: Output::State,
            shape: Shape::Filled,
            tone: Tone::Plain,
            text: None,
            amount: None,
            needs_attention: false,
            index: Vec::new(),
            card: Vec::new(),
            note: Vec::new(),
            fold: Vec::new(),
        }
    }

    #[must_use]
    pub const fn with_output(mut self, output: Output) -> Self {
        self.output = output;
        self
    }

    #[must_use]
    pub const fn with_shape(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self
    }

    #[must_use]
    pub const fn with_tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    #[must_use]
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    #[must_use]
    pub fn with_amount(mut self, amount: impl Into<String>) -> Self {
        self.amount = Some(amount.into());
        self
    }

    #[must_use]
    pub const fn with_attention(mut self, needs_attention: bool) -> Self {
        self.needs_attention = needs_attention;
        self
    }

    /// Formats a [`Quantity`] as a [`Output::Scalar`] primitive cell value.
    #[must_use]
    pub fn with_quantity(mut self, quantity: &Quantity) -> Self {
        let display = quantity.display_text();
        self.output = Output::Scalar;
        self.text = Some(display.clone());
        self.amount = Some(display);
        self
    }

    /// Formats a [`TimeSpec`] as a [`Output::Temporal`] primitive cell value.
    #[must_use]
    pub fn with_time(mut self, spec: &TimeSpec) -> Self {
        self.output = Output::Temporal;
        self.text = Some(spec.display_text());
        self
    }

    /// Formats a [`RecordedInstant`] relative to `now_secs` as a [`Output::Temporal`] cell value,
    /// recording the exact ISO 8601 UTC string on the mark's amount & card.
    #[must_use]
    pub fn with_instant(mut self, instant: &RecordedInstant, now_secs: u64) -> Self {
        let age = format_age(now_secs, instant.epoch_secs);
        self.output = Output::Temporal;
        self.text = Some(age.clone());
        self.amount = Some(instant.as_written.clone());
        self.card.push(said("UTC", instant.as_written.clone()));
        self.card.push(said("Age", age));
        self
    }

    #[must_use]
    pub fn with_index(mut self, index: Vec<Said>) -> Self {
        self.index = index;
        self
    }

    #[must_use]
    pub fn with_card(mut self, card: Vec<Said>) -> Self {
        self.card = card;
        self
    }

    #[must_use]
    pub fn with_note(mut self, note: Vec<Said>) -> Self {
        self.note = note;
        self
    }

    #[must_use]
    pub fn with_fold(mut self, fold: Vec<ChartModel>) -> Self {
        self.fold = fold;
        self
    }

    /// Builds a compact JSON payload for instant 1D leaf peek popovers.
    #[must_use]
    pub fn peek_json(
        &self,
        is_amount: bool,
        row_head: Option<&(Option<String>, String)>,
    ) -> Option<String> {
        if self.output == Output::Scalar && self.card.is_empty() && self.note.is_empty() {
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

/// Pure 2-axis chart model: strictly `{ id, title, x, y, marks }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartModel {
    pub id: String,
    pub title: String,
    pub x: Axis,
    pub y: Axis,
    #[serde(default)]
    pub marks: Vec<Mark>,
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
    /// Resolves `(y_name, x_name)` from explicit axis names, falling back to `title` split on
    /// `" × "` or discrete band labels.
    #[must_use]
    pub fn axis_names(&self) -> (String, String) {
        let title_parts = self.title.split_once(" \u{d7} ");
        let y_name = if !self.y.name().is_empty() {
            self.y.name().to_owned()
        } else if let Some((down, _)) = title_parts {
            down.to_owned()
        } else {
            self.y.inferred_name().unwrap_or_default()
        };
        let x_name = if !self.x.name().is_empty() {
            self.x.name().to_owned()
        } else if let Some((_, across)) = title_parts {
            across.to_owned()
        } else {
            self.x.inferred_name().unwrap_or_default()
        };
        (y_name, x_name)
    }

    /// Returns the chart's display title, synthesizing `Y × X` from its axes when `title` is empty.
    #[must_use]
    pub fn display_title(&self) -> String {
        if !self.title.is_empty() {
            return self.title.clone();
        }
        let (y_name, x_name) = self.axis_names();
        match (y_name.is_empty(), x_name.is_empty()) {
            (false, false) => product(&y_name, &x_name),
            (false, true) => y_name,
            (true, false) => x_name,
            (true, true) => self.id.clone(),
        }
    }

    /// Returns `Some(title)` only when `title` is a non-empty semantic caption distinct from a
    /// `Y × X` axis product formula.
    #[must_use]
    pub fn distinct_title(&self) -> Option<&str> {
        let title = self.title.trim();
        if title.is_empty() || title.contains(" \u{d7} ") {
            None
        } else {
            Some(title)
        }
    }

    /// Extracts the curried codomain stages (`A × B -> C × D -> ...`) folded inside marks.
    #[must_use]
    pub fn folded_codomain_steps(&self) -> Vec<String> {
        let mut steps = Vec::new();
        let mut current = self;
        while !current.marks.is_empty() {
            let mut titles: Vec<String> = Vec::new();
            let mut next_chart: Option<&ChartModel> = None;
            for mark in &current.marks {
                for sub in &mark.fold {
                    let sub_title = sub.display_title();
                    if !sub_title.is_empty() && !titles.contains(&sub_title) {
                        titles.push(sub_title);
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
                titles.remove(0)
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

    /// The charts one step under this one: what is folded under its marks, then under its bands.
    #[must_use]
    pub fn folded(&self) -> Vec<&Self> {
        self.marks
            .iter()
            .flat_map(|mark| &mark.fold)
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

/// A table of figures as a chart with explicit triadic axis kinds (`y_kind`, `x_kind`).
#[must_use]
pub fn figures_with_kinds(
    id: &str,
    title: &str,
    y_kind: AxisKind,
    x_kind: AxisKind,
    scale: &str,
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
            marks.push(
                Mark::at(format!("{line_id}:{name}"), place, Place::Band(at))
                    .with_output(Output::Meter)
                    .with_shape(shape)
                    .with_tone(if line.tone == Tone::Plain {
                        Tone::Accent
                    } else {
                        line.tone
                    })
                    .with_index(index),
            );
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
        x: Axis::Real(RealAxis {
            kind: x_kind,
            name: scale.to_owned(),
            ticks: Vec::new(),
            is_signed: false,
        }),
        y: Axis::bands_of(y_kind, bands),
        marks,
    }
}

/// A table of figures as a chart: a conceptual band for each line, and one scale across.
#[must_use]
pub fn figures(id: &str, title: &str, scale: &str, lines: Vec<Line>) -> ChartModel {
    figures_with_kinds(
        id,
        title,
        AxisKind::Concept,
        AxisKind::Concept,
        scale,
        lines,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scale::BarScale;

    #[test]
    fn figures_builder_disambiguates_duplicate_labels_and_sets_meter_output() {
        let Some(scale) = BarScale::spanning([100.0, 40.0]) else {
            panic!("scale should span");
        };
        let chart = figures(
            "summary",
            "Summary",
            "KRW",
            vec![
                Line::new("Item", "100").bar(Some(scale.bar(0.0, 100.0)), Shape::Filled, "total"),
                Line::new("Item", "40")
                    .with_tone(Tone::Warn)
                    .bar(Some(scale.bar(0.0, 40.0)), Shape::Filled, "part")
                    .tick(Some(80.0), "threshold")
                    .with("Note", Some("checked".to_owned())),
            ],
        );
        assert_eq!(chart.y.kind(), AxisKind::Concept);
        assert_eq!(chart.y.bands().len(), 2);
        assert_eq!(chart.y.bands()[0].id, "summary / Item");
        assert_eq!(chart.y.bands()[1].id, "summary / Item 2");
        assert_eq!(chart.marks.len(), 3);
        assert_eq!(chart.marks[0].output, Output::Meter);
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
    fn mark_output_parameter_covers_state_scalar_meter_badge_and_temporal() {
        let qty = Quantity::new("84.95").with_unit("m\u{b2}");
        let scalar = Mark::at("m-q", Place::Band(0), Place::Band(0)).with_quantity(&qty);
        assert_eq!(scalar.output, Output::Scalar);
        assert_eq!(scalar.text.as_deref(), Some("84.95 m\u{b2}"));

        let inst = RecordedInstant::from_nanos(1_796_126_710 * 1_000_000_000);
        let temporal = Mark::at("m-t", Place::Band(0), Place::Band(0))
            .with_instant(&inst, inst.epoch_secs + 180);
        assert_eq!(temporal.output, Output::Temporal);
        assert_eq!(temporal.text.as_deref(), Some("3 min ago"));
        assert_eq!(temporal.amount.as_deref(), Some("2026-12-01T12:05:10Z"));

        let badge = Mark::at("m-b", Place::Band(0), Place::Band(0))
            .with_output(Output::Badge)
            .with_tone(Tone::Pass)
            .with_text("OK");
        assert_eq!(badge.output, Output::Badge);
        assert_eq!(badge.tone, Tone::Pass);

        for (kind, slug) in [
            (AxisKind::Time, "time"),
            (AxisKind::Space, "space"),
            (AxisKind::Concept, "concept"),
        ] {
            assert_eq!(kind.as_slug(), slug);
        }
    }

    #[test]
    fn peek_json_escapes_and_skips_plain_scalar_marks() {
        let mut mark = Mark::at("m1", Place::Band(0), Place::Band(0))
            .with_amount("10%")
            .with_index(vec![said("Key", "a\"b\nc")])
            .with_card(vec![said("Check", "yes")])
            .with_note(vec![said("Detail", "line\\1")]);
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

        mark.output = Output::Scalar;
        mark.card.clear();
        mark.note.clear();
        assert_eq!(mark.peek_json(false, None), None);
    }

    #[test]
    fn folded_codomain_steps_and_fold_of_traverse_nested_charts() {
        let leaf = ChartModel {
            id: "leaf".to_owned(),
            title: "C \u{d7} D".to_owned(),
            x: Axis::concept(vec![named("D", "d1")]),
            y: Axis::concept(vec![named("C", "c1")]),
            marks: Vec::new(),
        };
        let root = ChartModel {
            id: "root".to_owned(),
            title: "A \u{d7} B".to_owned(),
            x: Axis::time(vec![named("B", "b1")]),
            y: Axis::space(vec![named("A", "a1")]),
            marks: vec![
                Mark::at("m", Place::Band(0), Place::Band(0)).with_fold(vec![leaf.clone()]),
            ],
        };
        assert_eq!(root.x.kind(), AxisKind::Time);
        assert_eq!(root.y.kind(), AxisKind::Space);
        assert_eq!(root.folded_codomain_steps(), vec!["C \u{d7} D"]);
        assert_eq!(root.folded().len(), 1);
        assert_eq!(root.fold_of("m"), Some(std::slice::from_ref(&leaf)));
        assert_eq!(root.fold_of("missing"), None);
    }
}
