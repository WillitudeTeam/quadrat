//! Spaces of 2-axis charts and what is fixed in them.
//!
//! A space is a set of things placed on dimensions that vary independently of each other.
//! A chart draws two of a space's dimensions (each classified as `Time`, `Space`, or `Concept`).
//!
//! Pressing a name on an axis fixes that dimension at that value; pressing a mark fixes both
//! of its coordinates. What is fixed narrows every chart that has the dimension, in any space.
//! Opening a branch (`+id`) expands any hierarchical band tree (calendar periods on `Time`,
//! building/zone hierarchies on `Space`, taxonomies on `Concept`) or unfolds a mark's child
//! chart in place without hiding siblings.
//!
//! Nothing here judges: a chart is narrowed by names its own bands and marks carry.

use serde::{Deserialize, Serialize};

use crate::chart::{
    Axis, AxisKind, Band, ChartModel, Mark, Naming, Place, RealAxis, Said, TextBlock,
};

/// A continuous selection applied to a [`RealAxis`] with a native [`crate::chart::RealDomain`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "kebab-case")]
pub enum RealSlice {
    /// Continuous interval `[start, end]`: keeps `At(t)` within `[start, end]` and
    /// `Span(a, b)` overlapping `[start, end]`, clamping visible spans to `[start, end]`.
    Window { start: f64, end: f64 },
    /// Point scrubber cursor at `at` (with optional `tolerance >= 0.0` for nearby `At` marks):
    /// keeps `Span(a, b)` containing `at` and `At(t)` within `tolerance` of `at`.
    Cursor {
        at: f64,
        #[serde(default)]
        tolerance: f64,
    },
}

/// A continuous coordinate slice scoped to a [`RealAxis`] kind and name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AxisSlice {
    pub axis: String,
    pub kind: AxisKind,
    pub slice: RealSlice,
}

impl AxisSlice {
    /// Builds a continuous window slice ordered as `[min(a, b), max(a, b)]`.
    #[must_use]
    pub fn window(kind: AxisKind, axis: impl Into<String>, start: f64, end: f64) -> Self {
        Self {
            axis: axis.into(),
            kind,
            slice: RealSlice::Window {
                start: start.min(end),
                end: start.max(end),
            },
        }
    }

    /// Builds a point scrubber cursor slice at `at` with non-negative `tolerance`.
    #[must_use]
    pub fn cursor(kind: AxisKind, axis: impl Into<String>, at: f64, tolerance: f64) -> Self {
        Self {
            axis: axis.into(),
            kind,
            slice: RealSlice::Cursor {
                at,
                tolerance: tolerance.max(0.0),
            },
        }
    }

    /// Deterministic identifier for referencing or clearing this slice in UI controls.
    #[must_use]
    pub fn id(&self) -> String {
        let mode = match self.slice {
            RealSlice::Window { .. } => "window",
            RealSlice::Cursor { .. } => "cursor",
        };
        format!("slice:{mode}:{}:{}", self.kind.as_slug(), self.axis)
    }

    /// True when this slice targets `real` (which must carry a native continuous domain).
    #[must_use]
    pub fn matches_axis(&self, real: &RealAxis) -> bool {
        real.domain.is_some()
            && real.kind == self.kind
            && (self.axis.is_empty() || real.name.is_empty() || real.name == self.axis)
    }

    /// Tests and (for window slices) clamps a [`Place`] on a matching [`RealAxis`].
    #[must_use]
    pub fn clamp_place(&self, place: Place) -> Option<Place> {
        match (self.slice, place) {
            (_, Place::Band(at)) => Some(Place::Band(at)),
            (RealSlice::Window { start, end }, Place::At(t)) => {
                (t.is_finite() && t >= start && t <= end).then_some(Place::At(t))
            }
            (RealSlice::Window { start, end }, Place::Span(a, b)) => {
                if !a.is_finite() || !b.is_finite() {
                    return None;
                }
                let (lo, hi) = (a.min(b), a.max(b));
                (hi >= start && lo <= end).then(|| Place::Span(lo.max(start), hi.min(end)))
            }
            (RealSlice::Cursor { at, tolerance }, Place::At(t)) => {
                (t.is_finite() && (t - at).abs() <= tolerance).then_some(Place::At(t))
            }
            (RealSlice::Cursor { at, tolerance }, Place::Span(a, b)) => {
                if !a.is_finite() || !b.is_finite() {
                    return None;
                }
                let (lo, hi) = (a.min(b), a.max(b));
                (at >= lo - tolerance && at <= hi + tolerance).then_some(Place::Span(lo, hi))
            }
        }
    }

    /// Human-readable description of the slice using an optional matching [`RealAxis`] for
    /// coordinate formatting.
    #[must_use]
    pub fn written(&self, sample: Option<&RealAxis>) -> String {
        let fallback = RealAxis {
            kind: self.kind,
            name: self.axis.clone(),
            domain: None,
            ticks: Vec::new(),
            is_signed: false,
        };
        let axis = sample.unwrap_or(&fallback);
        let prefix = if self.axis.is_empty() {
            self.kind.as_slug()
        } else {
            self.axis.as_str()
        };
        match self.slice {
            RealSlice::Window { start, end } => {
                format!("{prefix} \u{2208} {}", axis.format_span(start, end))
            }
            RealSlice::Cursor { at, .. } => {
                format!("{prefix} @ {}", axis.format_value(at))
            }
        }
    }
}

/// One space of charts drawn together.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpaceModel {
    pub id: String,
    /// Dimensions that apply to the entire space and do not appear on any chart axis.
    #[serde(default)]
    pub of: Vec<Said>,
    /// Drawn whole regardless of which dimensions are fixed in other spaces.
    #[serde(default)]
    pub is_kept_whole: bool,
    pub charts: Vec<ChartModel>,
}

/// One band or mark that was pressed, as what it fixes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FixedModel {
    /// The band or mark pressed.
    pub id: String,
    /// The dimensions it fixes, each at a value.
    pub at: Vec<Said>,
    /// It written for a reader: its coordinate.
    pub written: String,
    /// The things of other dimensions it states: followed into the spaces that have them.
    pub follows: Vec<Said>,
    /// The dimensions the things beside it lead into and it does not.
    pub lacks: Vec<String>,
    /// What else it states, and what is said of it in sentences.
    pub states: Vec<Said>,
    pub note: Vec<Said>,
}

/// Why a space draws nothing with what is fixed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Nothing {
    /// What is fixed has none of the thing the space is of: the equation that was fixed, and
    /// what the thing is.
    None { fixed: String, name: String },
    /// What is fixed leads to another of the thing than the one the space is of: what the
    /// thing is, the one fixed, and the one here.
    Other {
        name: String,
        fixed: String,
        here: String,
    },
}

/// One space as it is drawn with what is fixed.
#[derive(Debug, Clone, PartialEq)]
pub struct SpaceView {
    pub id: String,
    pub charts: Vec<ChartModel>,
    /// The space has nothing of what is fixed, and why.
    pub nothing_of: Option<Nothing>,
}

/// Metadata for a chart unfolded in place via `opened` (`+id`):
/// `(chart_id, parent_mark_id, cumulative_slice_written)`.
pub type UnfoldedHead = (String, String, String);

/// A multiline prose or monospace code/structured text block unfolded in place via `opened` (`+id`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnfoldedBlock {
    /// Identifier of the chart containing `parent_id`.
    pub chart_id: String,
    /// Identifier of the mark or band that owns this unfolded block.
    pub parent_id: String,
    /// Cumulative coordinate slice description up to `parent_id`.
    pub written: String,
    pub block: TextBlock,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpacesView {
    /// What is fixed, in the order it was pressed (plus any explicit continuous axis slices).
    /// A pressed id that names nothing drawn is left out.
    pub fixed: Vec<FixedModel>,
    /// The points and names whose own tables or text blocks are drawn opened without fixing the
    /// view at them.
    pub unfolded: Vec<String>,
    /// Metadata for each chart unfolded in place via `opened` (`+id`).
    pub unfolded_heads: Vec<UnfoldedHead>,
    /// Multiline prose and monospace code/structured text blocks unfolded in place via `opened`.
    pub unfolded_blocks: Vec<UnfoldedBlock>,
    /// Continuous axis slices currently active across spaces (explicit or derived from pressed
    /// marks/bands on continuous axes).
    pub active_slices: Vec<AxisSlice>,
    pub spaces: Vec<SpaceView>,
}

fn every<'a>(chart: &'a ChartModel, into: &mut Vec<&'a ChartModel>) {
    into.push(chart);
    let bands = chart.x.bands().iter().chain(chart.y.bands());
    for under in bands
        .flat_map(|band| &band.fold)
        .chain(chart.marks.iter().flat_map(|mark| &mark.fold))
    {
        every(under, into);
    }
}

/// The names of the dimensions whose values are things: an axis of ids, an axis of kinds in a
/// chart whose names on the other axis state their own of it, what a mark is one of in its cell,
/// and what a whole space is of.
fn thing_dimensions(spaces: &[SpaceModel]) -> Vec<String> {
    let mut charts = Vec::new();
    for chart in spaces.iter().flat_map(|space| &space.charts) {
        every(chart, &mut charts);
    }
    let of_axes = charts.iter().flat_map(|chart| {
        [(&chart.x, &chart.y), (&chart.y, &chart.x)]
            .into_iter()
            .flat_map(|(axis, other)| {
                let stated: Vec<&str> = bands_and_over(other)
                    .into_iter()
                    .flat_map(|band| &band.card)
                    .map(|(name, _)| name.as_str())
                    .collect();
                bands_and_over(axis)
                    .into_iter()
                    .filter(move |band| {
                        band.naming == Naming::Id
                            || band
                                .label
                                .as_deref()
                                .is_some_and(|label| stated.contains(&label))
                    })
                    .filter_map(|band| band.label.clone())
            })
    });
    let of_marks = spaces.iter().flat_map(|space| {
        space.charts.iter().flat_map(|chart| {
            let stated: Vec<&str> = space
                .charts
                .iter()
                .filter(|other| other.id != chart.id)
                .flat_map(|other| &other.marks)
                .flat_map(|mark| &mark.card)
                .map(|(name, _)| name.as_str())
                .collect();
            [&chart.x, &chart.y]
                .into_iter()
                .flat_map(bands_and_over)
                .filter_map(|band| band.label.clone())
                .filter(move |label| stated.contains(&label.as_str()))
        })
    });
    let stated: Vec<&str> = charts
        .iter()
        .flat_map(|chart| {
            let bands = chart.x.bands().iter().chain(chart.y.bands());
            bands
                .flat_map(|band| band.under.iter().chain([band]))
                .flat_map(|band| &band.card)
                .chain(chart.marks.iter().flat_map(|mark| &mark.card))
        })
        .map(|(name, _)| name.as_str())
        .collect();
    let axes: Vec<String> = of_axes.chain(of_marks).collect();
    let of_cells = charts
        .iter()
        .flat_map(|chart| &chart.marks)
        .flat_map(|mark| mark.index.iter().map(|(name, _)| name.clone()))
        .filter(|name| stated.contains(&name.as_str()) || axes.contains(name));
    let of_spaces = spaces
        .iter()
        .flat_map(|space| space.of.iter().map(|(name, _)| name.clone()));
    let mut names: Vec<String> = axes
        .iter()
        .cloned()
        .chain(of_cells)
        .chain(of_spaces)
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// What a pressed or opened band or mark is, read where it is drawn.
struct Source<'a> {
    at: Vec<Said>,
    written: String,
    card: &'a [Said],
    note: &'a [Said],
    fold: &'a [ChartModel],
    blocks: &'a [TextBlock],
    slice: Option<AxisSlice>,
    /// The names the things beside it state: the other bands of its axis, the other marks of
    /// its chart.
    beside: Vec<&'a str>,
}

/// Every name on an axis: a band's own, and the names it stands under.
fn bands_and_over(axis: &Axis) -> Vec<&Band> {
    axis.bands()
        .iter()
        .flat_map(|band| band.under.iter().chain([band]))
        .collect()
}

fn coordinate(band: &Band) -> Option<Said> {
    band.label.clone().zip(band.value.clone())
}

fn band_written(band: &Band) -> String {
    match (&band.label, &band.value) {
        (Some(label), Some(value)) => format!("{label} = {value}"),
        (Some(label), None) => label.clone(),
        (None, Some(value)) => value.clone(),
        (None, None) => band.id.clone(),
    }
}

fn names_of<'a>(cards: impl Iterator<Item = &'a [Said]>) -> Vec<&'a str> {
    cards
        .flat_map(|card| card.iter().map(|(name, _)| name.as_str()))
        .collect()
}

fn slice_from_place(real: &RealAxis, place: Place) -> Option<AxisSlice> {
    let domain = real.domain?;
    match place {
        Place::Band(_) => None,
        Place::Span(a, b) if a.is_finite() && b.is_finite() => {
            if (b - a).abs() > 0.0 {
                Some(AxisSlice::window(real.kind, real.name.clone(), a, b))
            } else {
                Some(AxisSlice::cursor(
                    real.kind,
                    real.name.clone(),
                    a,
                    domain.span() * 0.005,
                ))
            }
        }
        Place::At(t) if t.is_finite() => Some(AxisSlice::cursor(
            real.kind,
            real.name.clone(),
            t,
            domain.span() * 0.005,
        )),
        Place::At(_) | Place::Span(..) => None,
    }
}

fn slice_for_band_on_chart(chart: &ChartModel, on_x: bool, band_id: &str) -> Option<AxisSlice> {
    let (band_axis, other_axis) = if on_x {
        (&chart.x, &chart.y)
    } else {
        (&chart.y, &chart.x)
    };
    let Axis::Real(real) = other_axis else {
        return None;
    };
    let domain = real.domain?;
    let indices: Vec<usize> = band_axis
        .bands()
        .iter()
        .enumerate()
        .filter(|(_, band)| band.id == band_id || band.under.iter().any(|over| over.id == band_id))
        .map(|(idx, _)| idx)
        .collect();
    if indices.is_empty() {
        return None;
    }
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for mark in &chart.marks {
        let (band_place, real_place) = if on_x {
            (mark.x, mark.y)
        } else {
            (mark.y, mark.x)
        };
        let Place::Band(idx) = band_place else {
            continue;
        };
        if !indices.contains(&idx) {
            continue;
        }
        match real_place {
            Place::At(t) if t.is_finite() => {
                lo = lo.min(t);
                hi = hi.max(t);
            }
            Place::Span(a, b) if a.is_finite() && b.is_finite() => {
                lo = lo.min(a.min(b));
                hi = hi.max(a.max(b));
            }
            Place::Band(_) | Place::At(_) | Place::Span(..) => {}
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        return None;
    }
    if hi > lo {
        Some(AxisSlice::window(real.kind, real.name.clone(), lo, hi))
    } else {
        Some(AxisSlice::cursor(
            real.kind,
            real.name.clone(),
            lo,
            domain.span() * 0.005,
        ))
    }
}

/// The band or mark of this id in a chart that is drawn.
fn source_in<'a>(chart: &'a ChartModel, id: &str) -> Option<Source<'a>> {
    for (on_x, axis) in [(true, &chart.x), (false, &chart.y)] {
        let names = || {
            axis.bands()
                .iter()
                .flat_map(|band| band.under.iter().chain([band]))
        };
        if let Some(band) = names().find(|band| band.id == id) {
            return Some(Source {
                at: coordinate(band).into_iter().collect(),
                written: band_written(band),
                card: &band.card,
                note: &band.note,
                fold: &band.fold,
                blocks: &band.blocks,
                slice: slice_for_band_on_chart(chart, on_x, id),
                beside: names_of(
                    names()
                        .filter(|other| other.id != id && other.label == band.label)
                        .map(|other| other.card.as_slice()),
                ),
            });
        }
    }
    if let Some(mark) = chart.marks.iter().find(|mark| mark.id == id) {
        let on = |place: Place, axis: &'a Axis| match place {
            Place::Band(at) => axis.bands().get(at),
            Place::At(_) | Place::Span(..) => None,
        };
        let stands: Vec<&Band> = [on(mark.y, &chart.y), on(mark.x, &chart.x)]
            .into_iter()
            .flatten()
            .collect();
        let mut at: Vec<Said> = stands.iter().filter_map(|band| coordinate(band)).collect();
        for pair in &mark.index {
            if !at.contains(pair) {
                at.push(pair.clone());
            }
        }
        let mut written = at
            .iter()
            .map(|(name, value)| format!("{name} = {value}"))
            .collect::<Vec<_>>()
            .join(", ");
        let mut slice = None;
        for (place, axis) in [(mark.x, &chart.x), (mark.y, &chart.y)] {
            if let Axis::Real(real) = axis
                && real.domain.is_some()
            {
                if slice.is_none() {
                    slice = slice_from_place(real, place);
                }
                let formatted = match place {
                    Place::At(t) => Some(real.format_value(t)),
                    Place::Span(a, b) => Some(real.format_span(a, b)),
                    Place::Band(_) => None,
                };
                if let Some(text) = formatted {
                    if !written.is_empty() {
                        written.push_str(", ");
                    }
                    written.push_str(&text);
                }
            }
        }
        if let Some(amount) = &mark.amount {
            if !written.is_empty() {
                written.push_str(", ");
            }
            written.push_str(amount);
        }
        if written.is_empty()
            && let Some(text) = &mark.text
        {
            written = text.clone();
        }
        return Some(Source {
            at,
            written,
            card: &mark.card,
            note: &mark.note,
            fold: &mark.fold,
            blocks: &mark.blocks,
            slice,
            beside: names_of(
                chart
                    .marks
                    .iter()
                    .filter(|other| other.id != id)
                    .map(|other| other.card.as_slice()),
            ),
        });
    }
    None
}

/// A point opened and found among what is drawn: the chart it is in, where it stands there
/// (its row, then its column), that chart's space, and the tables/blocks folded under it.
struct Opened<'a> {
    at: usize,
    turn: (usize, usize),
    space: usize,
    id: &'a String,
    fold: Vec<ChartModel>,
    heads: Vec<UnfoldedHead>,
    blocks: Vec<UnfoldedBlock>,
}

/// What is fixed, as the charts are narrowed by it.
#[derive(Default)]
struct Fixing {
    /// Every dimension fixed at a value: by a press, or followed from one.
    at: Vec<Said>,
    /// The dimensions that name things: only these are read in what a band or mark states.
    things: Vec<String>,
    /// The dimensions of things there is nothing of, each with what was fixed that says so.
    none: Vec<(String, String)>,
    /// Active continuous coordinate slices across matching [`RealAxis`] charts.
    slices: Vec<AxisSlice>,
    /// Allowed discrete values for thing dimensions propagated from continuous-axis slices.
    allowed: Vec<(String, Vec<String>)>,
}

impl Fixing {
    fn value_of(&self, name: &str) -> Option<&str> {
        self.at
            .iter()
            .find(|(fixed, _)| fixed == name)
            .map(|(_, value)| value.as_str())
    }

    fn has_none(&self, name: &str) -> Option<&(String, String)> {
        self.none.iter().find(|(none, _)| none == name)
    }

    fn allowed_of(&self, name: &str) -> Option<&[String]> {
        self.allowed
            .iter()
            .find(|(dim, _)| dim == name)
            .map(|(_, vals)| vals.as_slice())
    }

    fn slice_for(&self, axis: &Axis) -> Option<&AxisSlice> {
        let Axis::Real(real) = axis else {
            return None;
        };
        self.slices.iter().find(|slice| slice.matches_axis(real))
    }

    /// What a band or mark states says it is a thing of something else than what is fixed.
    fn excludes(&self, stated: &[Said]) -> bool {
        stated.iter().any(|(name, value)| {
            self.things.contains(name)
                && (self.has_none(name).is_some()
                    || self.value_of(name).is_some_and(|fixed| fixed != value)
                    || self
                        .allowed_of(name)
                        .is_some_and(|allowed| !allowed.iter().any(|ok| ok == value)))
        })
    }

    /// The bands of an axis that stay, by their place before.
    fn kept(&self, axis: &Axis) -> Option<Vec<usize>> {
        let bands = axis.bands();
        let stays = |name: &Band| {
            let label = name.label.as_deref();
            let fixed = label.and_then(|label| self.value_of(label));
            let allowed = label.and_then(|label| self.allowed_of(label));
            let none = label.is_some_and(|label| self.has_none(label).is_some());
            !none
                && fixed.is_none_or(|fixed| name.value.as_deref() == Some(fixed))
                && allowed.is_none_or(|vals| {
                    name.value
                        .as_deref()
                        .is_some_and(|v| vals.iter().any(|ok| ok == v))
                })
                && !self.excludes(&name.card)
        };
        let kept: Vec<usize> = bands
            .iter()
            .enumerate()
            .filter(|(_, band)| band.under.iter().chain([*band]).all(stays))
            .map(|(at, _)| at)
            .collect();
        (kept.len() < bands.len()).then_some(kept)
    }

    fn narrowed(&self, chart: &ChartModel) -> ChartModel {
        let mut chart = chart.clone();
        let (kept_x, kept_y) = (self.kept(&chart.x), self.kept(&chart.y));
        let slice_x = self.slice_for(&chart.x).cloned();
        let slice_y = self.slice_for(&chart.y).cloned();
        let had_marks = !chart.marks.is_empty();
        let moved = |place: Place, kept: Option<&Vec<usize>>| match (place, kept) {
            (Place::Band(at), Some(kept)) => kept
                .iter()
                .position(|before| *before == at)
                .map(Place::Band),
            (place, _) => Some(place),
        };
        let marks: Vec<Mark> = std::mem::take(&mut chart.marks)
            .into_iter()
            .filter(|mark| !self.excludes(&mark.index) && !self.excludes(&mark.card))
            .filter_map(|mut mark| {
                mark.x = moved(mark.x, kept_x.as_ref())?;
                mark.y = moved(mark.y, kept_y.as_ref())?;
                if let Some(slice) = &slice_x {
                    mark.x = slice.clamp_place(mark.x)?;
                }
                if let Some(slice) = &slice_y {
                    mark.y = slice.clamp_place(mark.y)?;
                }
                Some(mark)
            })
            .collect();
        chart.marks = marks;
        for (axis, kept) in [(&mut chart.x, kept_x), (&mut chart.y, kept_y)] {
            if let (Axis::Bands { bands, .. }, Some(kept)) = (axis, kept) {
                let mut at = 0;
                bands.retain(|_| {
                    at += 1;
                    kept.contains(&(at - 1))
                });
            }
        }
        if let (Some(slice), Axis::Real(real)) = (&slice_x, &mut chart.x)
            && let RealSlice::Window { start, end } = slice.slice
        {
            *real = real.sliced(start, end);
        }
        if let (Some(slice), Axis::Real(real)) = (&slice_y, &mut chart.y)
            && let RealSlice::Window { start, end } = slice.slice
        {
            *real = real.sliced(start, end);
        }
        // When a continuous slice filtered marks on a chart with an orthogonal discrete axis,
        // prune bands left without any surviving marks so narrowed views show only active rows.
        if had_marks && slice_x.is_some() && matches!(chart.y, Axis::Bands { .. }) {
            let mut active: Vec<usize> = chart
                .marks
                .iter()
                .filter_map(|mark| match mark.y {
                    Place::Band(at) => Some(at),
                    Place::At(_) | Place::Span(..) => None,
                })
                .collect();
            active.sort_unstable();
            active.dedup();
            if let Axis::Bands { bands, .. } = &mut chart.y
                && active.len() < bands.len()
            {
                let mut at = 0;
                bands.retain(|_| {
                    at += 1;
                    active.contains(&(at - 1))
                });
                for mark in &mut chart.marks {
                    if let Place::Band(old) = mark.y
                        && let Some(new_idx) = active.iter().position(|&idx| idx == old)
                    {
                        mark.y = Place::Band(new_idx);
                    }
                }
            }
        }
        if had_marks && slice_y.is_some() && matches!(chart.x, Axis::Bands { .. }) {
            let mut active: Vec<usize> = chart
                .marks
                .iter()
                .filter_map(|mark| match mark.x {
                    Place::Band(at) => Some(at),
                    Place::At(_) | Place::Span(..) => None,
                })
                .collect();
            active.sort_unstable();
            active.dedup();
            if let Axis::Bands { bands, .. } = &mut chart.x
                && active.len() < bands.len()
            {
                let mut at = 0;
                bands.retain(|_| {
                    at += 1;
                    active.contains(&(at - 1))
                });
                for mark in &mut chart.marks {
                    if let Place::Band(old) = mark.x
                        && let Some(new_idx) = active.iter().position(|&idx| idx == old)
                    {
                        mark.x = Place::Band(new_idx);
                    }
                }
            }
        }
        let under = |fold: &mut Vec<ChartModel>| {
            for chart in fold.iter_mut() {
                *chart = self.narrowed(chart);
            }
        };
        if let Axis::Bands { bands, .. } = &mut chart.x {
            bands.iter_mut().for_each(|band| under(&mut band.fold));
        }
        if let Axis::Bands { bands, .. } = &mut chart.y {
            bands.iter_mut().for_each(|band| under(&mut band.fold));
        }
        chart
            .marks
            .iter_mut()
            .for_each(|mark| under(&mut mark.fold));
        chart
    }
}

/// An axis with every branch that closes and is not opened drawn as one band of the name the
/// branch stands under.
struct ClosedAxis {
    /// The bands as they are drawn.
    bands: Vec<Band>,
    /// Where each band of before stands now: its place, and the names it had under the closed
    /// one, which its marks now say of themselves.
    moved: Vec<(usize, Vec<Said>)>,
}

/// The axis with its closed branches drawn closed, where it has any.
fn closed_axis<'a>(axis: &'a Axis, opened: &[String]) -> Option<ClosedAxis> {
    let bands = axis.bands();
    let parted = |band: &'a Band| {
        let level = band
            .under
            .iter()
            .position(|over| over.closes && !opened.contains(&over.id))?;
        let (over, inner) = band.under.split_at(level);
        let (branch, under) = inner.split_first()?;
        Some((over, branch, under))
    };
    bands.iter().any(|band| parted(band).is_some()).then(|| {
        let mut drawn: Vec<Band> = Vec::new();
        let mut moved: Vec<(usize, Vec<Said>)> = Vec::with_capacity(bands.len());
        for band in bands {
            let Some((over, branch, under)) = parted(band) else {
                moved.push((drawn.len(), Vec::new()));
                drawn.push(band.clone());
                continue;
            };
            let branch = Band {
                under: over.to_vec(),
                ..branch.clone()
            };
            if drawn.last() != Some(&branch) {
                drawn.push(branch);
            }
            let folded = under.iter().chain([band]).filter_map(coordinate).collect();
            moved.push((drawn.len().saturating_sub(1), folded));
        }
        ClosedAxis {
            bands: drawn,
            moved,
        }
    })
}

/// The chart with its closed branches drawn closed, here and in every chart folded under it.
fn closed(chart: &ChartModel, opened: &[String]) -> ChartModel {
    let mut chart = chart.clone();
    let (x, y) = (closed_axis(&chart.x, opened), closed_axis(&chart.y, opened));
    for mark in &mut chart.marks {
        for (place, moved) in [(&mut mark.x, &x), (&mut mark.y, &y)] {
            if let (Place::Band(at), Some(axis)) = (&mut *place, moved)
                && let Some((now, folded)) = axis.moved.get(*at)
            {
                *at = *now;
                mark.index.extend(folded.iter().cloned());
            }
        }
    }
    if let Some(axis) = x {
        chart.x = Axis::bands_of(chart.x.kind(), axis.bands).with_name(chart.x.name().to_owned());
    }
    if let Some(axis) = y {
        chart.y = Axis::bands_of(chart.y.kind(), axis.bands).with_name(chart.y.name().to_owned());
    }
    let under = |fold: &mut Vec<ChartModel>| {
        for chart in fold.iter_mut() {
            *chart = closed(chart, opened);
        }
    };
    for axis in [&mut chart.x, &mut chart.y] {
        if let Axis::Bands { bands, .. } = axis {
            bands.iter_mut().for_each(|band| under(&mut band.fold));
        }
    }
    chart
        .marks
        .iter_mut()
        .for_each(|mark| under(&mut mark.fold));
    chart
}

/// Computes the narrowed view of `spaces` given the pressed (`fixed`) and opened (`+id`) ids.
/// Opening expands any folded `Time`/`Space`/`Concept` axis branch or unfolds a point's child
/// chart or text blocks in place without hiding siblings; fixing narrows every chart sharing the
/// dimension (including continuous real/time intervals derived from pressed marks or bands).
#[must_use]
pub fn spaces_view(spaces: &[SpaceModel], pressed: &[String], opened: &[String]) -> SpacesView {
    spaces_view_with_slices(spaces, pressed, opened, &[])
}

fn find_sample_axis<'a>(
    drawn: &'a [(usize, ChartModel)],
    slice: &AxisSlice,
) -> Option<&'a RealAxis> {
    drawn.iter().find_map(|(_, chart)| {
        for axis in [&chart.x, &chart.y] {
            if let Axis::Real(real) = axis
                && slice.matches_axis(real)
            {
                return Some(real);
            }
        }
        None
    })
}

fn propagate_slice_dimensions(drawn: &[(usize, ChartModel)], fixing: &mut Fixing) {
    if fixing.slices.is_empty() {
        return;
    }
    let mut constraints: Vec<(String, Vec<String>)> = Vec::new();
    for (_, chart) in drawn {
        if fixing.slice_for(&chart.x).is_none() && fixing.slice_for(&chart.y).is_none() {
            continue;
        }
        if chart.marks.is_empty() {
            continue;
        }
        let narrowed = fixing.narrowed(chart);
        // Collect thing dimensions defined on this chart's discrete band axes.
        let mut chart_dims: Vec<String> = Vec::new();
        for axis in [&chart.x, &chart.y] {
            for band in bands_and_over(axis) {
                if let Some(label) = &band.label
                    && fixing.things.contains(label)
                    && !chart_dims.contains(label)
                {
                    chart_dims.push(label.clone());
                }
            }
        }
        if chart_dims.is_empty() {
            continue;
        }
        for dim in chart_dims {
            let mut vals: Vec<String> = Vec::new();
            for axis in [&narrowed.x, &narrowed.y] {
                for band in bands_and_over(axis) {
                    if band.label.as_deref() == Some(dim.as_str())
                        && let Some(val) = &band.value
                        && !vals.contains(val)
                    {
                        vals.push(val.clone());
                    }
                    for (name, val) in &band.card {
                        if name == &dim && !vals.contains(val) {
                            vals.push(val.clone());
                        }
                    }
                }
            }
            for mark in &narrowed.marks {
                for (name, val) in mark.index.iter().chain(&mark.card) {
                    if name == &dim && !vals.contains(val) {
                        vals.push(val.clone());
                    }
                }
            }
            if let Some((_, existing)) = constraints.iter_mut().find(|(d, _)| d == &dim) {
                existing.retain(|v| vals.contains(v));
            } else {
                constraints.push((dim, vals));
            }
        }
    }
    fixing.allowed = constraints;
}

/// Computes the narrowed view of `spaces` given pressed ids (`fixed`), opened ids (`+id`), and
/// explicit continuous [`AxisSlice`]s (windows or point cursors on [`RealAxis`] domains).
///
/// `opened` and `pressed` compose cleanly and independently:
/// - `opened` expands folded axis branches and unfolds child charts / multiline text blocks in
///   place without hiding siblings (even when the same id is also in `pressed`).
/// - `pressed` fixes discrete coordinates, follows linked thing dimensions, and derives continuous
///   axis slices from pressed marks or bands on continuous real axes.
#[must_use]
pub fn spaces_view_with_slices(
    spaces: &[SpaceModel],
    pressed: &[String],
    opened: &[String],
    slices: &[AxisSlice],
) -> SpacesView {
    let things = thing_dimensions(spaces);
    let mut drawn: Vec<(usize, ChartModel)> = spaces
        .iter()
        .enumerate()
        .flat_map(|(space, model)| {
            model
                .charts
                .iter()
                .map(move |chart| (space, closed(chart, opened)))
        })
        .collect();

    // 1. Unfold opened charts and multiline prose/code blocks first so pressing inside an unfolded
    //    child chart works and pressing + opening the same id compose without swallowing each other.
    let mut unfolded: Vec<String> = Vec::new();
    let mut unfolded_heads: Vec<UnfoldedHead> = Vec::new();
    let mut unfolded_blocks: Vec<UnfoldedBlock> = Vec::new();
    loop {
        let mut found: Vec<Opened<'_>> = opened
            .iter()
            .filter(|id| !unfolded.contains(id))
            .filter_map(|id| {
                drawn.iter().enumerate().find_map(|(at, (space, chart))| {
                    let source = source_in(chart, id)?;
                    let parent_written = unfolded_heads
                        .iter()
                        .find(|(cid, ..)| *cid == chart.id)
                        .map(|(_, _, w)| w.as_str());
                    let cumulative = match parent_written {
                        Some(prev) if !prev.is_empty() && !source.written.is_empty() => {
                            format!("{prev}, {}", source.written)
                        }
                        Some(prev) if !prev.is_empty() => prev.to_owned(),
                        _ => source.written.clone(),
                    };
                    let mut heads = Vec::new();
                    let fold: Vec<ChartModel> = source
                        .fold
                        .iter()
                        .cloned()
                        .inspect(|under| {
                            heads.push((under.id.clone(), id.clone(), cumulative.clone()));
                        })
                        .collect();
                    let blocks: Vec<UnfoldedBlock> = source
                        .blocks
                        .iter()
                        .cloned()
                        .map(|block| UnfoldedBlock {
                            chart_id: chart.id.clone(),
                            parent_id: id.clone(),
                            written: cumulative.clone(),
                            block,
                        })
                        .collect();
                    let band = |place: Place| match place {
                        Place::Band(at) => at,
                        Place::At(_) | Place::Span(..) => 0,
                    };
                    let turn = chart
                        .marks
                        .iter()
                        .find(|mark| mark.id == *id)
                        .map_or((0, 0), |mark| (band(mark.y), band(mark.x)));
                    (!fold.is_empty() || !blocks.is_empty()).then_some(Opened {
                        at,
                        turn,
                        space: *space,
                        id,
                        fold,
                        heads,
                        blocks,
                    })
                })
            })
            .collect();
        if found.is_empty() {
            break;
        }
        found.sort_by_key(|opened| std::cmp::Reverse((opened.at, opened.turn)));
        for Opened {
            at,
            space,
            id,
            fold,
            heads,
            blocks,
            ..
        } in found
        {
            if unfolded.contains(id) {
                continue;
            }
            for (step, chart) in fold.into_iter().enumerate() {
                drawn.insert(at + 1 + step, (space, chart));
            }
            unfolded_heads.extend(heads);
            unfolded_blocks.extend(blocks);
            unfolded.push(id.clone());
        }
    }

    // 2. Collect pressed fixings across all drawn charts (including unfolded child charts) and
    //    derive continuous axis slices from pressed marks/bands on continuous real axes.
    let mut fixed: Vec<FixedModel> = Vec::new();
    let mut derived_slices: Vec<AxisSlice> = Vec::new();
    for id in pressed {
        if fixed.iter().any(|before| before.id == *id) {
            continue;
        }
        let Some((model, maybe_slice)) = drawn.iter().find_map(|(_, chart)| {
            let source = source_in(chart, id)?;
            let (follows, states): (Vec<Said>, Vec<Said>) = source
                .card
                .iter()
                .cloned()
                .partition(|(name, _)| things.contains(name));
            let mut lacks: Vec<String> = source
                .beside
                .iter()
                .filter(|name| things.iter().any(|thing| thing == *name))
                .filter(|name| !follows.iter().any(|(stated, _)| stated == *name))
                .filter(|name| !source.at.iter().any(|(fixed, _)| fixed == *name))
                .map(|name| (*name).to_owned())
                .collect();
            lacks.sort_unstable();
            lacks.dedup();
            let model = FixedModel {
                id: id.clone(),
                at: source.at,
                written: source.written,
                follows,
                lacks,
                states,
                note: source.note.to_vec(),
            };
            Some((model, source.slice))
        }) else {
            continue;
        };
        if let Some(slice) = maybe_slice {
            derived_slices.push(slice);
        }
        fixed.push(model);
    }

    // 3. Merge explicit continuous slices (precedence per kind/axis) with derived slices, and
    //    surface explicit slices in `fixed` so UI controls can display and clear them.
    let mut active_slices: Vec<AxisSlice> = Vec::new();
    for slice in slices {
        let same_target =
            |existing: &AxisSlice| existing.kind == slice.kind && existing.axis == slice.axis;
        if let Some(pos) = active_slices.iter().position(same_target) {
            active_slices[pos] = slice.clone();
        } else {
            active_slices.push(slice.clone());
        }
        let slice_id = slice.id();
        if !fixed.iter().any(|f| f.id == slice_id) {
            let sample = find_sample_axis(&drawn, slice);
            fixed.push(FixedModel {
                id: slice_id,
                at: Vec::new(),
                written: slice.written(sample),
                follows: Vec::new(),
                lacks: Vec::new(),
                states: Vec::new(),
                note: Vec::new(),
            });
        }
    }
    for slice in derived_slices {
        let covered = active_slices
            .iter()
            .any(|existing| existing.kind == slice.kind && existing.axis == slice.axis);
        if !covered {
            active_slices.push(slice);
        }
    }

    let mut fixing = Fixing {
        things,
        slices: active_slices.clone(),
        ..Fixing::default()
    };
    for model in &fixed {
        for (name, value) in model.at.iter().chain(&model.follows) {
            if fixing.value_of(name).is_none() {
                fixing.at.push((name.clone(), value.clone()));
            }
        }
        for name in &model.lacks {
            if fixing.has_none(name).is_none() {
                fixing.none.push((name.clone(), model.written.clone()));
            }
        }
    }
    propagate_slice_dimensions(&drawn, &mut fixing);

    let spaces = spaces
        .iter()
        .enumerate()
        .map(|(at, space)| {
            let charts = drawn
                .iter()
                .filter(|(of, _)| *of == at)
                .map(|(_, chart)| chart);
            if space.is_kept_whole {
                return SpaceView {
                    id: space.id.clone(),
                    charts: charts.cloned().collect(),
                    nothing_of: None,
                };
            }
            let nothing_of = space.of.iter().find_map(|(name, value)| {
                if let Some((name, fixed)) = fixing.has_none(name) {
                    return Some(Nothing::None {
                        fixed: fixed.clone(),
                        name: name.clone(),
                    });
                }
                if let Some(fixed) = fixing.value_of(name).filter(|fixed| *fixed != value) {
                    return Some(Nothing::Other {
                        name: name.clone(),
                        fixed: fixed.to_owned(),
                        here: value.clone(),
                    });
                }
                if let Some(allowed) = fixing.allowed_of(name)
                    && !allowed.iter().any(|ok| ok == value)
                {
                    let slice_written = active_slices
                        .first()
                        .map(|s| s.written(find_sample_axis(&drawn, s)))
                        .unwrap_or_default();
                    return Some(Nothing::None {
                        fixed: slice_written,
                        name: name.clone(),
                    });
                }
                None
            });
            SpaceView {
                id: space.id.clone(),
                charts: if nothing_of.is_some() {
                    Vec::new()
                } else {
                    charts.map(|chart| fixing.narrowed(chart)).collect()
                },
                nothing_of,
            }
        })
        .collect();
    SpacesView {
        fixed,
        unfolded,
        unfolded_heads,
        unfolded_blocks,
        active_slices,
        spaces,
    }
}

/// Returns only the spaces and charts requested in `only`.
/// When `only` is empty, every space is returned unchanged.
#[must_use]
pub fn select_spaces(spaces: Vec<SpaceModel>, only: &[String]) -> Vec<SpaceModel> {
    let wanted: Vec<&str> = only
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if wanted.is_empty() {
        return spaces;
    }

    let mut selected = Vec::new();
    for space in spaces {
        let whole_space_alias = format!("{}:all", space.id);
        if wanted
            .iter()
            .any(|id| *id == whole_space_alias.as_str() || *id == "all")
        {
            selected.push(space);
            continue;
        }

        let charts: Vec<ChartModel> = space
            .charts
            .into_iter()
            .filter(|chart| wanted.contains(&chart.id.as_str()))
            .collect();

        if !charts.is_empty() {
            selected.push(SpaceModel {
                id: space.id,
                of: space.of,
                is_kept_whole: space.is_kept_whole,
                charts,
            });
        }
    }
    selected
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::{AxisKind, named, said};

    fn id_band(label: &str, value: &str, card: Vec<Said>) -> Band {
        Band {
            id: format!("{label}:{value}"),
            naming: Naming::Id,
            label: Some(label.to_owned()),
            value: Some(value.to_owned()),
            card,
            ..Band::default()
        }
    }

    #[test]
    fn fixing_a_band_narrows_its_chart_and_follows_into_another_space() {
        let primary = SpaceModel {
            id: "accounts".to_owned(),
            of: Vec::new(),
            is_kept_whole: false,
            charts: vec![ChartModel {
                id: "by-kind".to_owned(),
                title: "Account \u{d7} Kind".to_owned(),
                x: Axis::concept(vec![named("Kind", "Asset"), named("Kind", "Liability")]),
                y: Axis::concept(vec![
                    id_band("Account", "cash", vec![said("Owner", "alice")]),
                    id_band("Account", "loan", vec![]),
                ]),
                marks: vec![
                    Mark::at("m-cash", Place::Band(0), Place::Band(0)),
                    Mark::at("m-loan", Place::Band(1), Place::Band(1)),
                ],
            }],
        };
        let secondary = SpaceModel {
            id: "owners".to_owned(),
            of: vec![said("Owner", "alice")],
            is_kept_whole: false,
            charts: vec![ChartModel {
                id: "owner-items".to_owned(),
                title: "Owner \u{d7} Item".to_owned(),
                x: Axis::concept(vec![named("Item", "x")]),
                y: Axis::concept(vec![
                    id_band("Owner", "alice", vec![]),
                    id_band("Owner", "bob", vec![]),
                ]),
                marks: Vec::new(),
            }],
        };

        let spaces = vec![primary, secondary];

        let view_cash = spaces_view(&spaces, &["Account:cash".to_owned()], &[]);
        assert_eq!(view_cash.fixed.len(), 1);
        assert_eq!(view_cash.fixed[0].follows, vec![said("Owner", "alice")]);
        assert_eq!(view_cash.spaces[0].charts[0].y.bands().len(), 1);
        assert_eq!(view_cash.spaces[1].nothing_of, None);
        assert_eq!(view_cash.spaces[1].charts[0].y.bands().len(), 1);

        let view_loan = spaces_view(&spaces, &["Account:loan".to_owned()], &[]);
        assert_eq!(view_loan.fixed[0].lacks, vec!["Owner".to_owned()]);
        assert!(matches!(
            view_loan.spaces[1].nothing_of,
            Some(Nothing::None { ref name, .. }) if name == "Owner"
        ));
        assert!(view_loan.spaces[1].charts.is_empty());
    }

    #[test]
    fn hierarchical_time_and_space_axes_fold_and_unfold_uniformly() {
        let y2026 = Band::branch("2026", "Year", "2026");
        let q4 = Band::branch("2026/Q4", "Quarter", "Q4");
        let building = Band::branch("hq", "Building", "HQ");
        let floor3 = Band::branch("hq/3f", "Floor", "3F");

        let chart = ChartModel {
            id: "locus-calendar".to_owned(),
            title: String::new(),
            x: Axis::time(vec![
                named("Month", "Oct").with_under(vec![y2026.clone(), q4.clone()]),
                named("Month", "Nov").with_under(vec![y2026.clone(), q4.clone()]),
                named("Month", "Dec").with_under(vec![y2026, q4]),
            ])
            .with_name("Calendar"),
            y: Axis::space(vec![
                named("Room", "Lab A").with_under(vec![building.clone(), floor3.clone()]),
                named("Room", "Lab B").with_under(vec![building, floor3]),
            ])
            .with_name("Locus"),
            marks: vec![Mark::at("m1", Place::Band(2), Place::Band(0))],
        };
        let spaces = vec![SpaceModel {
            id: "s".to_owned(),
            of: Vec::new(),
            is_kept_whole: false,
            charts: vec![chart],
        }];

        // Fully folded: 2026 collapses all 3 months and HQ collapses both rooms while preserving
        // both AxisKind and explicit axis names.
        let folded = spaces_view(&spaces, &[], &[]);
        let drawn = &folded.spaces[0].charts[0];
        assert_eq!(drawn.x.kind(), AxisKind::Time);
        assert_eq!(drawn.y.kind(), AxisKind::Space);
        assert_eq!(drawn.x.name(), "Calendar");
        assert_eq!(drawn.y.name(), "Locus");
        assert_eq!(drawn.x.bands().len(), 1);
        assert_eq!(drawn.x.bands()[0].id, "2026");
        assert_eq!(drawn.y.bands().len(), 1);
        assert_eq!(drawn.y.bands()[0].id, "hq");

        // Partially opened: 2026 open reveals Q4 (still folded); hq + hq/3f open reveals both rooms.
        let partial = spaces_view(
            &spaces,
            &[],
            &["2026".to_owned(), "hq".to_owned(), "hq/3f".to_owned()],
        );
        let drawn = &partial.spaces[0].charts[0];
        assert_eq!(drawn.x.bands().len(), 1);
        assert_eq!(drawn.x.bands()[0].id, "2026/Q4");
        assert_eq!(drawn.y.bands().len(), 2);

        // Fully opened: all 3 months and both rooms visible.
        let open_all = spaces_view(
            &spaces,
            &[],
            &[
                "2026".to_owned(),
                "2026/Q4".to_owned(),
                "hq".to_owned(),
                "hq/3f".to_owned(),
            ],
        );
        let drawn = &open_all.spaces[0].charts[0];
        assert_eq!(drawn.x.bands().len(), 3);
        assert_eq!(drawn.y.bands().len(), 2);
    }

    #[test]
    fn opening_a_mark_unfolds_its_child_chart_in_place() {
        let child = ChartModel {
            id: "detail".to_owned(),
            title: "Detail".to_owned(),
            x: Axis::concept(vec![named("Col", "c1")]),
            y: Axis::concept(vec![named("Row", "r1")]),
            marks: Vec::new(),
        };
        let parent = ChartModel {
            id: "parent".to_owned(),
            title: "Parent".to_owned(),
            x: Axis::concept(vec![named("X", "x1")]),
            y: Axis::concept(vec![named("Y", "y1")]),
            marks: vec![Mark::at("m1", Place::Band(0), Place::Band(0)).with_fold(vec![child])],
        };
        let spaces = vec![SpaceModel {
            id: "s".to_owned(),
            of: Vec::new(),
            is_kept_whole: false,
            charts: vec![parent],
        }];

        let view = spaces_view(&spaces, &[], &["m1".to_owned()]);
        assert!(view.fixed.is_empty());
        assert_eq!(view.unfolded, vec!["m1".to_owned()]);
        assert_eq!(view.spaces[0].charts.len(), 2);
        assert_eq!(view.unfolded_heads.len(), 1);
        assert_eq!(view.unfolded_heads[0].0, "detail");
        assert_eq!(view.unfolded_heads[0].1, "m1");
    }

    #[test]
    fn select_spaces_filters_by_space_and_chart_id() {
        let a = ChartModel {
            id: "a".to_owned(),
            title: "A".to_owned(),
            x: Axis::concept(Vec::new()),
            y: Axis::concept(Vec::new()),
            marks: Vec::new(),
        };
        let b = ChartModel {
            id: "b".to_owned(),
            title: "B".to_owned(),
            x: Axis::concept(Vec::new()),
            y: Axis::concept(Vec::new()),
            marks: Vec::new(),
        };
        let spaces = vec![SpaceModel {
            id: "s1".to_owned(),
            of: Vec::new(),
            is_kept_whole: false,
            charts: vec![a.clone(), b],
        }];

        assert_eq!(select_spaces(spaces.clone(), &[]).len(), 1);
        assert_eq!(select_spaces(spaces.clone(), &["all".to_owned()]).len(), 1);
        assert_eq!(
            select_spaces(spaces.clone(), &["s1:all".to_owned()]).len(),
            1
        );

        let only_a = select_spaces(spaces, &["a".to_owned()]);
        assert_eq!(only_a.len(), 1);
        assert_eq!(only_a[0].charts, vec![a]);
    }

    #[test]
    fn pressed_and_opened_compose_without_swallowing_each_other() {
        let child = ChartModel {
            id: "detail".to_owned(),
            title: "Detail".to_owned(),
            x: Axis::concept(vec![named("Col", "c1"), named("Col", "c2")]),
            y: Axis::concept(vec![
                id_band("Sub", "s1", vec![]),
                id_band("Sub", "s2", vec![]),
            ]),
            marks: vec![Mark::at("sub-mark", Place::Band(0), Place::Band(0))],
        };
        let parent = ChartModel {
            id: "parent".to_owned(),
            title: "Parent".to_owned(),
            x: Axis::concept(vec![named("Phase", "p1"), named("Phase", "p2")]),
            y: Axis::concept(vec![
                id_band("Stage", "alpha", vec![]),
                id_band("Stage", "beta", vec![]),
            ]),
            marks: vec![
                Mark::at("m-alpha", Place::Band(0), Place::Band(0))
                    .with_fold(vec![child])
                    .with_blocks(vec![
                        TextBlock::prose("b-prose", "Notes", "Line one.\n\nLine two."),
                        TextBlock::code("b-code", "Config", "{\n  \"mode\": \"fast\"\n}")
                            .with_format("json"),
                    ]),
                Mark::at("m-beta", Place::Band(1), Place::Band(1)),
            ],
        };
        let linked = ChartModel {
            id: "linked".to_owned(),
            title: "Linked".to_owned(),
            x: Axis::concept(vec![named("Metric", "m")]),
            y: Axis::concept(vec![
                id_band("Stage", "alpha", vec![]),
                id_band("Stage", "beta", vec![]),
            ]),
            marks: vec![
                Mark::at("l-a", Place::Band(0), Place::Band(0)),
                Mark::at("l-b", Place::Band(0), Place::Band(1)),
            ],
        };
        let spaces = vec![
            SpaceModel {
                id: "primary".to_owned(),
                of: Vec::new(),
                is_kept_whole: false,
                charts: vec![parent],
            },
            SpaceModel {
                id: "secondary".to_owned(),
                of: Vec::new(),
                is_kept_whole: false,
                charts: vec![linked],
            },
        ];

        // 1. Both pressed AND opened on m-alpha: narrows linked space AND keeps unfolded chart + blocks.
        let both = spaces_view(&spaces, &["m-alpha".to_owned()], &["m-alpha".to_owned()]);
        assert_eq!(both.fixed.len(), 1);
        assert_eq!(both.fixed[0].id, "m-alpha");
        assert_eq!(both.unfolded, vec!["m-alpha".to_owned()]);
        assert_eq!(both.unfolded_heads.len(), 1);
        assert_eq!(both.unfolded_heads[0].0, "detail");
        assert_eq!(both.unfolded_blocks.len(), 2);
        assert_eq!(both.unfolded_blocks[0].parent_id, "m-alpha");
        assert_eq!(both.unfolded_blocks[0].chart_id, "parent");
        assert_eq!(both.spaces[1].charts[0].y.bands().len(), 1);
        assert_eq!(
            both.spaces[1].charts[0].y.bands()[0].value.as_deref(),
            Some("alpha")
        );

        // 2. Pressing a mark inside an opened child chart succeeds (opened runs before pressed).
        let inner = spaces_view(&spaces, &["sub-mark".to_owned()], &["m-alpha".to_owned()]);
        assert_eq!(inner.fixed.len(), 1);
        assert_eq!(inner.fixed[0].id, "sub-mark");
        assert_eq!(inner.spaces[0].charts[1].y.bands().len(), 1);
    }

    #[test]
    fn continuous_window_cursor_and_bidirectional_band_slicing_align_spaces() {
        let base_ms = 1_796_126_400_000.0; // 2026-12-01T12:00:00.000Z
        let end_ms = base_ms + 360_000.0; // +6 minutes

        // Space 1 (kept whole overview): multi-minute Span intervals by Stage
        let spans_chart = ChartModel {
            id: "spans".to_owned(),
            title: "Stages \u{d7} UTC".to_owned(),
            x: Axis::Real(RealAxis::time_ms("UTC", base_ms, end_ms)),
            y: Axis::concept(vec![
                id_band("Stage", "compile", vec![]),
                id_band("Stage", "link", vec![]),
                id_band("Stage", "verify", vec![]),
            ]),
            marks: vec![
                Mark::at(
                    "sp-compile",
                    Place::Span(base_ms, base_ms + 120_000.0),
                    Place::Band(0),
                ),
                Mark::at(
                    "sp-link",
                    Place::Span(base_ms + 120_000.0, base_ms + 240_000.0),
                    Place::Band(1),
                ),
                Mark::at(
                    "sp-verify",
                    Place::Span(base_ms + 240_000.0, base_ms + 360_000.0),
                    Place::Band(2),
                ),
            ],
        };

        // Space 2: fine-grained millisecond/second At events on the same UTC domain
        let events_chart = ChartModel {
            id: "events".to_owned(),
            title: "Events \u{d7} UTC".to_owned(),
            x: Axis::Real(RealAxis::time_ms("UTC", base_ms, end_ms)),
            y: Axis::concept(vec![
                named("Stream", "info"),
                named("Stream", "warn"),
                named("Stream", "alert"),
            ]),
            marks: vec![
                Mark::at("ev-1", Place::At(base_ms + 30_000.0), Place::Band(0)),
                Mark::at("ev-2", Place::At(base_ms + 135_000.0), Place::Band(1)),
                Mark::at("ev-3", Place::At(base_ms + 135_400.0), Place::Band(1)),
                Mark::at("ev-4", Place::At(base_ms + 310_000.0), Place::Band(2)),
            ],
        };

        // Space 3: discrete Bands x Bands summary sharing Stage
        let summary_chart = ChartModel {
            id: "summary".to_owned(),
            title: "Stage \u{d7} Metric".to_owned(),
            x: Axis::concept(vec![named("Metric", "cost")]),
            y: Axis::concept(vec![
                id_band("Stage", "compile", vec![]),
                id_band("Stage", "link", vec![]),
                id_band("Stage", "verify", vec![]),
            ]),
            marks: vec![
                Mark::at("sum-c", Place::Band(0), Place::Band(0)),
                Mark::at("sum-l", Place::Band(0), Place::Band(1)),
                Mark::at("sum-v", Place::Band(0), Place::Band(2)),
            ],
        };

        let spaces = vec![
            SpaceModel {
                id: "timeline".to_owned(),
                of: Vec::new(),
                is_kept_whole: true,
                charts: vec![spans_chart],
            },
            SpaceModel {
                id: "stream".to_owned(),
                of: Vec::new(),
                is_kept_whole: false,
                charts: vec![events_chart],
            },
            SpaceModel {
                id: "metrics".to_owned(),
                of: Vec::new(),
                is_kept_whole: false,
                charts: vec![summary_chart],
            },
        ];

        // 1. Explicit Window slice [12:01:30, 12:03:00]:
        //    - overview kept whole with active_slices
        //    - events zooms to [12:01:30, 12:03:00] and keeps only ev-2 & ev-3 (warn stream only)
        //    - summary narrows to compile + link (both overlap [12:01:30, 12:03:00])
        let win = AxisSlice::window(
            AxisKind::Time,
            "UTC",
            base_ms + 90_000.0,
            base_ms + 180_000.0,
        );
        let view_win = spaces_view_with_slices(&spaces, &[], &[], &[win]);
        assert_eq!(view_win.active_slices.len(), 1);
        assert_eq!(view_win.spaces[0].charts[0].marks.len(), 3);
        let narrowed_events = &view_win.spaces[1].charts[0];
        assert_eq!(narrowed_events.marks.len(), 2);
        assert_eq!(narrowed_events.y.bands().len(), 1);
        assert_eq!(narrowed_events.y.bands()[0].value.as_deref(), Some("warn"));
        if let Axis::Real(real) = &narrowed_events.x {
            let Some(dom) = real.domain else {
                panic!("zoomed real axis must retain domain");
            };
            assert!((dom.start - (base_ms + 90_000.0)).abs() < 1e-6);
            assert!((dom.end - (base_ms + 180_000.0)).abs() < 1e-6);
        } else {
            panic!("events x axis must be Real");
        }
        assert_eq!(view_win.spaces[2].charts[0].y.bands().len(), 2);

        // 2. Explicit Cursor slice at 12:02:15.200 with 500ms tolerance:
        //    - spans matching cursor: only link -> summary narrows to link only
        //    - events keeps ev-2 (135_000) and ev-3 (135_400), preserving full UTC domain
        let cur = AxisSlice::cursor(AxisKind::Time, "UTC", base_ms + 135_200.0, 500.0);
        let view_cur = spaces_view_with_slices(&spaces, &[], &[], &[cur]);
        assert_eq!(view_cur.spaces[1].charts[0].marks.len(), 2);
        assert_eq!(view_cur.spaces[2].charts[0].y.bands().len(), 1);
        assert_eq!(
            view_cur.spaces[2].charts[0].y.bands()[0].value.as_deref(),
            Some("link")
        );

        // 3. Pressing discrete Band Stage:link derives continuous UTC window [12:02, 12:04]
        //    and narrows BOTH the summary space AND the unlinked events stream!
        let view_band = spaces_view(&spaces, &["Stage:link".to_owned()], &[]);
        assert_eq!(view_band.active_slices.len(), 1);
        assert_eq!(view_band.spaces[1].charts[0].marks.len(), 2);
        assert_eq!(view_band.spaces[2].charts[0].y.bands().len(), 1);

        // 4. Pressing Span mark sp-verify narrows events to ev-4 only and summary to verify only!
        let view_span = spaces_view(&spaces, &["sp-verify".to_owned()], &[]);
        assert_eq!(view_span.spaces[1].charts[0].marks.len(), 1);
        assert_eq!(view_span.spaces[1].charts[0].marks[0].id, "ev-4");
        assert_eq!(view_span.spaces[2].charts[0].y.bands().len(), 1);
        assert_eq!(
            view_span.spaces[2].charts[0].y.bands()[0].value.as_deref(),
            Some("verify")
        );
    }
}
