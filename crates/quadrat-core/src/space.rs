//! Spaces of 2-axis charts and what is fixed in them.
//!
//! A space is a set of things placed on dimensions that vary independently of each other.
//! A chart draws two of a space's dimensions.
//!
//! Pressing a name on an axis fixes that dimension at that value; pressing a mark fixes both
//! of its coordinates. What is fixed narrows every chart that has the dimension, in any space.
//! Fixing opens no window: the charts folded under what was fixed are drawn after the chart it
//! stands in, as the dimensions that exist only once it is fixed.
//!
//! A value that names a thing of another dimension is where one space leads into another. It is
//! followed: the other space is narrowed to it. Where the things beside what was fixed state
//! such a value and it states none, there is nothing of it in that space, and the space says so.
//!
//! Nothing here judges: a chart is narrowed by names its own bands and marks carry.

use serde::{Deserialize, Serialize};

use crate::chart::{Axis, Band, ChartModel, Mark, Naming, Place, Said};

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
    /// The dimensions it fixes, each at a value. None for what stands at a chart's head: that
    /// is no place on an axis, and pressing it only draws what is folded under it.
    pub at: Vec<Said>,
    /// It written for a reader: its coordinate, or its name at the head.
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

/// Header metadata for a chart unfolded in place via `opened` (`+id`):
/// `(chart_id, parent_mark_id, cumulative_slice_written, prepended_said_count)`.
pub type UnfoldedHead = (String, String, String, usize);

#[derive(Debug, Clone, PartialEq)]
pub struct SpacesView {
    /// What is fixed, in the order it was pressed. A pressed id that names nothing drawn is
    /// left out.
    pub fixed: Vec<FixedModel>,
    /// The points and names whose own tables are drawn opened without fixing the view at them.
    pub unfolded: Vec<String>,
    /// Closeable slice header metadata for each chart unfolded in place via `opened` (`+id`).
    pub unfolded_heads: Vec<UnfoldedHead>,
    pub spaces: Vec<SpaceView>,
}

fn every<'a>(chart: &'a ChartModel, into: &mut Vec<&'a ChartModel>) {
    into.push(chart);
    let bands = chart
        .x
        .bands()
        .iter()
        .chain(chart.y.bands())
        .chain(&chart.of_whole);
    for under in bands
        .flat_map(|band| &band.fold)
        .chain(chart.marks.iter().flat_map(|mark| &mark.fold))
    {
        every(under, into);
    }
}

/// The names of the dimensions whose values are things: an axis of ids, an axis of kinds in a
/// chart whose names on the other axis state their own of it (an account its region, or a yes
/// or a no), what a mark is one of in its cell, and what a whole space is of.
///
/// A case two things state under one word is no such dimension by that alone: two unrelated
/// records may share a status label, and fixing one says nothing of the other. Within one space
/// it is: its charts draw the same things, so a name on the axis of one that the marks of
/// another state is where those marks stand too.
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
    // The charts of one space draw the same things on other dimensions: where a name on the
    // axis of one is what the marks of another state of themselves, the marks are at that name
    // as much as the ones drawn in its band, whether the name is an id or a case.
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
    // What a mark is one of in its cell is a thing where something states it or an axis names
    // it. Which of an amount's readings a mark draws is no thing.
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

/// What a pressed band or mark is, read where it is drawn.
struct Source<'a> {
    at: Vec<Said>,
    written: String,
    card: &'a [Said],
    note: &'a [Said],
    fold: &'a [ChartModel],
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

/// The band or mark of this id in a chart that is drawn: the chart itself, or one that stands
/// open under its head from the first.
fn source_in<'a>(chart: &'a ChartModel, id: &str) -> Option<Source<'a>> {
    for axis in [&chart.x, &chart.y] {
        // Every name on the axis: a band's own, and the names it stands under.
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
                // The names beside it are those of the same kind: what it lacks is read
                // against what they state.
                beside: names_of(
                    names()
                        .filter(|other| other.id != id && other.label == band.label)
                        .map(|other| other.card.as_slice()),
                ),
            });
        }
    }
    if let Some(band) = chart.of_whole.iter().find(|band| band.id == id) {
        return Some(Source {
            at: Vec::new(),
            written: band_written(band),
            card: &band.card,
            note: &band.note,
            fold: if band.is_unfolded { &[] } else { &band.fold },
            beside: Vec::new(),
        });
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
        let at: Vec<Said> = stands
            .iter()
            .filter_map(|band| coordinate(band))
            .chain(mark.index.iter().cloned())
            .collect();
        // Each fixed dimension keeps its label beside its own value (`Name = value`), in the
        // table's `Y × X` order; where a mark stands on an amount follows after.
        let mut written = at
            .iter()
            .map(|(name, value)| format!("{name} = {value}"))
            .collect::<Vec<_>>()
            .join(", ");
        if let Some(amount) = &mark.amount {
            if !written.is_empty() {
                written.push_str(", ");
            }
            written.push_str(amount);
        }
        return Some(Source {
            at,
            written,
            card: &mark.card,
            note: &mark.note,
            fold: &mark.fold,
            beside: names_of(
                chart
                    .marks
                    .iter()
                    .filter(|other| other.id != id)
                    .map(|other| other.card.as_slice()),
            ),
        });
    }
    chart
        .of_whole
        .iter()
        .filter(|band| band.is_unfolded)
        .flat_map(|band| &band.fold)
        .find_map(|under| source_in(under, id))
}

/// A point opened and found among what is drawn: the chart it is in, where it stands there
/// (its row, then its column), that chart's space, and the tables folded under it.
struct Opened<'a> {
    at: usize,
    turn: (usize, usize),
    space: usize,
    id: &'a String,
    fold: Vec<ChartModel>,
    heads: Vec<UnfoldedHead>,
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

    /// What a band or mark states says it is a thing of something else than what is fixed.
    fn excludes(&self, stated: &[Said]) -> bool {
        stated.iter().any(|(name, value)| {
            self.things.contains(name)
                && (self.has_none(name).is_some()
                    || self.value_of(name).is_some_and(|fixed| fixed != value))
        })
    }

    /// The bands of an axis that stay, by their place before.
    fn kept(&self, axis: &Axis) -> Option<Vec<usize>> {
        let bands = axis.bands();
        // A band stands at its own name and at every name it stands under: it stays where
        // none of them is fixed at another value, is of a thing there is none of, or states
        // that it is a thing of something else.
        let stays = |name: &Band| {
            let label = name.label.as_deref();
            let fixed = label.and_then(|label| self.value_of(label));
            let none = label.is_some_and(|label| self.has_none(label).is_some());
            !none
                && fixed.is_none_or(|fixed| name.value.as_deref() == Some(fixed))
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
                Some(mark)
            })
            .collect();
        chart.marks = marks;
        for (axis, kept) in [(&mut chart.x, kept_x), (&mut chart.y, kept_y)] {
            if let (Axis::Bands(bands), Some(kept)) = (axis, kept) {
                let mut at = 0;
                bands.retain(|_| {
                    at += 1;
                    kept.contains(&(at - 1))
                });
            }
        }
        let under = |fold: &mut Vec<ChartModel>| {
            for chart in fold.iter_mut() {
                *chart = self.narrowed(chart);
            }
        };
        if let Axis::Bands(bands) = &mut chart.x {
            bands.iter_mut().for_each(|band| under(&mut band.fold));
        }
        if let Axis::Bands(bands) = &mut chart.y {
            bands.iter_mut().for_each(|band| under(&mut band.fold));
        }
        chart
            .of_whole
            .iter_mut()
            .for_each(|band| under(&mut band.fold));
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
    // The names a band stands under, parted at the outermost one that is closed: those over
    // it, the closed one, and those under it.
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
        chart.x = Axis::Bands(axis.bands);
    }
    if let Some(axis) = y {
        chart.y = Axis::Bands(axis.bands);
    }
    let under = |fold: &mut Vec<ChartModel>| {
        for chart in fold.iter_mut() {
            *chart = closed(chart, opened);
        }
    };
    for axis in [&mut chart.x, &mut chart.y] {
        if let Axis::Bands(bands) = axis {
            bands.iter_mut().for_each(|band| under(&mut band.fold));
        }
    }
    chart
        .of_whole
        .iter_mut()
        .for_each(|band| under(&mut band.fold));
    chart
        .marks
        .iter_mut()
        .for_each(|mark| under(&mut mark.fold));
    chart
}

/// Computes the narrowed view of `spaces` given the pressed (`fixed`) and opened (`+id`) ids.
/// Opening expands a branch or unfolds a point's child chart in place without hiding siblings;
/// fixing narrows every chart that shares the dimension across all spaces.
#[must_use]
pub fn spaces_view(spaces: &[SpaceModel], pressed: &[String], opened: &[String]) -> SpacesView {
    let things = thing_dimensions(spaces);
    // The charts that are drawn, each with its space: a space's own, then what is folded under
    // what was fixed in it, after the chart that was pressed.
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
    let mut fixed: Vec<FixedModel> = Vec::new();
    for id in pressed {
        if fixed.iter().any(|before| before.id == *id) {
            continue;
        }
        let Some((at, space, found)) = drawn.iter().enumerate().find_map(|(at, (space, chart))| {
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
            Some((at, *space, (model, source.fold.to_vec())))
        }) else {
            continue;
        };
        let (model, fold) = found;
        for (step, chart) in fold.into_iter().enumerate() {
            drawn.insert(at + 1 + step, (space, chart));
        }
        fixed.push(model);
    }

    // A table folded under a point is that point's own: one of as many as its table has
    // points. Opened, it is drawn after the table the point is in, and nothing is narrowed.
    // Nothing above it says which point it is of, so it says that first at its own head.
    // Several opened in one table stand in the order of their points there, whichever was
    // opened first: each pass takes what can be found in what is drawn, the last point first,
    // so that an earlier point's table comes to stand before it.
    let mut unfolded: Vec<String> = Vec::new();
    let mut unfolded_heads: Vec<UnfoldedHead> = Vec::new();
    loop {
        let mut found: Vec<Opened<'_>> = opened
            .iter()
            .filter(|id| !unfolded.contains(id) && !fixed.iter().any(|before| before.id == **id))
            .filter_map(|id| {
                drawn.iter().enumerate().find_map(|(at, (space, chart))| {
                    let source = source_in(chart, id)?;
                    let parent_written = unfolded_heads
                        .iter()
                        .find(|(cid, ..)| *cid == chart.id)
                        .map(|(_, _, w, _)| w.as_str());
                    let cumulative = match parent_written {
                        Some(prev) if !prev.is_empty() && !source.written.is_empty() => {
                            format!("{prev}, {}", source.written)
                        }
                        Some(prev) if !prev.is_empty() => prev.to_owned(),
                        _ => source.written.clone(),
                    };
                    let prepended = source.at.len();
                    let mut heads = Vec::new();
                    let fold: Vec<ChartModel> = source
                        .fold
                        .iter()
                        .cloned()
                        .map(|mut under| {
                            heads.push((
                                under.id.clone(),
                                id.clone(),
                                cumulative.clone(),
                                prepended,
                            ));
                            under.said.splice(0..0, source.at.iter().cloned());
                            under
                        })
                        .collect();
                    // Where the point stands in its table: its row, then its column.
                    let band = |place: Place| match place {
                        Place::Band(at) => at,
                        Place::At(_) | Place::Span(..) => 0,
                    };
                    let turn = chart
                        .marks
                        .iter()
                        .find(|mark| mark.id == *id)
                        .map_or((0, 0), |mark| (band(mark.y), band(mark.x)));
                    (!fold.is_empty()).then_some(Opened {
                        at,
                        turn,
                        space: *space,
                        id,
                        fold,
                        heads,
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
            unfolded.push(id.clone());
        }
    }

    let mut fixing = Fixing {
        things,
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
                let fixed = fixing.value_of(name).filter(|fixed| *fixed != value)?;
                Some(Nothing::Other {
                    name: name.clone(),
                    fixed: fixed.to_owned(),
                    here: value.clone(),
                })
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
        spaces,
    }
}

/// Returns only the spaces and charts requested in `only`, promoting folded `of_whole`
/// sections into standalone charts when named directly.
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

        let mut charts = Vec::new();
        for chart in space.charts {
            if wanted.contains(&chart.id.as_str()) {
                charts.push(chart);
                continue;
            }
            let mut promoted = Vec::new();
            let mut keep_parent = false;
            for band in &chart.of_whole {
                let band_wanted = wanted.contains(&band.id.as_str());
                if band_wanted && !band.fold.is_empty() {
                    promoted.extend(band.fold.iter().cloned());
                } else if band_wanted {
                    keep_parent = true;
                } else {
                    for sub in &band.fold {
                        if wanted.contains(&sub.id.as_str()) {
                            promoted.push(sub.clone());
                        }
                    }
                }
            }
            if keep_parent {
                charts.push(chart);
            } else {
                charts.extend(promoted);
            }
        }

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
    use crate::chart::{Shape, Tone, named, said};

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
                said: Vec::new(),
                of_whole: Vec::new(),
                x: Axis::Bands(vec![named("Kind", "Asset"), named("Kind", "Liability")]),
                y: Axis::Bands(vec![
                    id_band("Account", "cash", vec![said("Owner", "alice")]),
                    id_band("Account", "loan", vec![]),
                ]),
                marks: vec![
                    Mark {
                        id: "m-cash".to_owned(),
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
                        fold: Vec::new(),
                    },
                    Mark {
                        id: "m-loan".to_owned(),
                        x: Place::Band(1),
                        y: Place::Band(1),
                        shape: Shape::Filled,
                        tone: Tone::Plain,
                        text: None,
                        amount: None,
                        needs_attention: false,
                        index: Vec::new(),
                        card: Vec::new(),
                        note: Vec::new(),
                        fold: Vec::new(),
                    },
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
                said: Vec::new(),
                of_whole: Vec::new(),
                x: Axis::Bands(vec![named("Item", "x")]),
                y: Axis::Bands(vec![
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
    fn opening_a_mark_unfolds_its_child_chart_in_place() {
        let child = ChartModel {
            id: "detail".to_owned(),
            title: "Detail".to_owned(),
            said: Vec::new(),
            of_whole: Vec::new(),
            x: Axis::Bands(vec![named("Col", "c1")]),
            y: Axis::Bands(vec![named("Row", "r1")]),
            marks: Vec::new(),
        };
        let parent = ChartModel {
            id: "parent".to_owned(),
            title: "Parent".to_owned(),
            said: Vec::new(),
            of_whole: Vec::new(),
            x: Axis::Bands(vec![named("X", "x1")]),
            y: Axis::Bands(vec![named("Y", "y1")]),
            marks: vec![Mark {
                id: "m1".to_owned(),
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
                fold: vec![child],
            }],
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
    fn select_spaces_filters_by_space_chart_and_of_whole_folds() {
        let sub = ChartModel {
            id: "sub".to_owned(),
            title: "Sub".to_owned(),
            said: Vec::new(),
            of_whole: Vec::new(),
            x: Axis::Bands(Vec::new()),
            y: Axis::Bands(Vec::new()),
            marks: Vec::new(),
        };
        let main = ChartModel {
            id: "main".to_owned(),
            title: "Main".to_owned(),
            said: Vec::new(),
            of_whole: vec![Band {
                id: "whole".to_owned(),
                fold: vec![sub.clone()],
                ..Band::default()
            }],
            x: Axis::Bands(Vec::new()),
            y: Axis::Bands(Vec::new()),
            marks: Vec::new(),
        };
        let spaces = vec![SpaceModel {
            id: "s1".to_owned(),
            of: Vec::new(),
            is_kept_whole: false,
            charts: vec![main],
        }];

        assert_eq!(select_spaces(spaces.clone(), &[]).len(), 1);
        assert_eq!(select_spaces(spaces.clone(), &["all".to_owned()]).len(), 1);
        assert_eq!(
            select_spaces(spaces.clone(), &["s1:all".to_owned()]).len(),
            1
        );

        let promoted = select_spaces(spaces.clone(), &["whole".to_owned()]);
        assert_eq!(promoted.len(), 1);
        assert_eq!(promoted[0].charts, vec![sub.clone()]);

        let direct_sub = select_spaces(spaces, &["sub".to_owned()]);
        assert_eq!(direct_sub.len(), 1);
        assert_eq!(direct_sub[0].charts, vec![sub]);
    }
}
