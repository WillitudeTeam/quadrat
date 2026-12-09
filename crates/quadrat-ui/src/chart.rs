//! The one view: a chart of two axes ([`quadrat_core::ChartModel`]), drawn the same whatever it
//! is a chart of.
//!
//! The two axis lines are solid and meet at the leading top corner. An axis of names has a band
//! of one unit for each name; an axis of an amount is one line with a direction, and a mark
//! stands on it by its percent. No band is fitted to its text: a name is written from where its
//! band begins, and across, where the next name begins where the band ends, it is cut there with
//! an ellipsis.
//!
//! Pressing a band or a mark fixes the desk at it ([`Spaces`]): what is fixed is written in one
//! line above the spaces, every chart that has the dimension is narrowed to it, and the charts
//! folded under it are drawn after the chart it stands in. Nothing floats over a chart, and
//! nothing opens under the pointer alone. A mark with a chart of names folded under it is drawn
//! as that chart made small. The view decides nothing: it places what the model places.

use dioxus::prelude::*;
use quadrat_core::{
    Axis, AxisKind, Band, ChartModel, FixedModel, Mark, Nothing, Output, Place, Said, Shape,
    SpaceModel, SpaceView, spaces_view,
};

use crate::motion::{use_changed, use_under_way};
use crate::touch::{Touch, use_touches};

/// Whether the host attaches interactive popover handlers (pointer + keyboard `Enter`/`Space`)
/// to leaf marks carrying `data-peek`. When absent or `InteractivePeek(false)`, leaf marks omit
/// `role="button"` and `tabindex="0"` so non-popover hosts do not expose dead keyboard tab stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InteractivePeek(pub bool);

pub const CHART_CSS: &str = r#"
/* Two typographic voices shared across every chart head, axis label, and value cell:
   labels in sans muted, data values in tabular monospace verbatim. */
.w-fields {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 4px 22px;
  margin: 0;
  min-width: 0;
}

.w-field {
  display: inline-flex;
  align-items: baseline;
  gap: 7px;
  min-width: 0;
}

.w-label {
  font-family: var(--w-font-sans);
  font-size: 11px;
  font-weight: 400;
  color: var(--w-text-muted);
  white-space: nowrap;
}

.w-value {
  margin: 0;
  min-width: 0;
  font-family: var(--w-font-mono);
  font-size: 11px;
  font-weight: 400;
  font-variant-numeric: tabular-nums lining-nums;
  word-spacing: -0.3em;
  color: var(--w-text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  line-height: 1.6;
}

.w-value[data-tone="warn"] {
  color: var(--w-warn-text);
}

.w-value[data-tone="fail"] {
  color: var(--w-fail-text);
}

/* The desk's spaces. The status is as wide as the desk, and so is the line that says what is
   fixed, and so is a space of more than one table, whether the others are further axes beside
   its chart or tables of their own under it; the others stand two abreast, each as wide as its
   charts. */
.w-spaces {
  display: grid;
  grid-template-columns: auto auto;
  justify-content: start;
  align-items: stretch;
  gap: 14px;
  min-width: 0;
}

/* Optional plain universe title: only the symbol naming the space system, zero chrome boxes. */
.w-universe-title {
  grid-column: 1 / -1;
  margin: 0;
  font-family: var(--w-font-display);
  font-size: 14px;
  font-weight: 400;
  letter-spacing: 0.015em;
  color: var(--w-text-strong);
  line-height: 1.3;
}

/* A space is one thing and the next is another: every space wears the same reticle frame and
   1px hairline border, with zero exception boxes outside the grid. Two abreast are as tall as
   each other, and their lines meet the same rows. */
.w-space {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 18px;
  width: fit-content;
  max-width: 100%;
  justify-self: start;
  min-width: 0;
  box-sizing: border-box;
  padding: 12px 14px 14px;
  border-radius: var(--w-r-none);
  background: var(--w-hud-reticle-bg);
  background-origin: border-box;
  border: 1px solid var(--w-border);
}

/* Simultaneous zoomed child windows unfolded from a parent cell mark (`+id`).
   Top margin reserves clean air for the blue optical zoom-projection rays. */
.w-zoom-row {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 12px;
  margin-top: 22px;
  min-width: 0;
}

.w-zoom-row[data-multi="true"] {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
  gap: 12px;
  align-items: stretch;
}

/* Recursive `.w-space` HUD corner-reticle frame on every unfolded target chart so a codomain
   sub-chart nested inside a cell is visually self-similar to a root space across every theme. */
.w-chart[data-unfolded-child="true"] {
  position: relative;
  width: fit-content;
  max-width: 100%;
  box-sizing: border-box;
  padding: 10px 12px 12px;
  border-radius: var(--w-r-none);
  background: var(--w-hud-reticle-bg);
  background-origin: border-box;
  border: 1px solid var(--w-border);
}

.w-chart[data-unfolded-child="true"][data-compact="true"] {
  width: 100%;
  padding: 8px 10px 10px;
}

.w-chart[data-compact="true"] .w-chart-y .w-label {
  white-space: normal;
  line-height: 1.2;
  max-width: 104px;
}

.w-chart-at[data-unfolded="true"] .w-chart-mark {
  outline: 1.5px solid var(--w-accent-border);
  outline-offset: 2px;
}

.w-space[data-kept-whole="true"],
.w-space[data-wide="true"],
.w-fixed {
  grid-column: 1 / -1;
}

/* What is fixed, in the notation of what it is: an equation for each thing pressed, in the
   order it was pressed. The equation says the dimension and the value it is fixed at (a point
   fixes several at once, written as a tuple), and is pressed again to release it. After `⇒`
   stand the equations that follow from it in the other spaces, which narrow them too; `∅`
   says there is none. Under it, what else the thing states, which fixes nothing. */
.w-fixed {
  display: flex;
  flex-direction: column;
  /* It asks no width of the desk: its lines go onto more lines where the desk is narrower. */
  width: 0;
  min-width: 100%;
  box-sizing: border-box;
  padding: 12px 14px;
  border-radius: var(--w-r-none);
  background: var(--w-hud-reticle-bg);
  background-origin: border-box;
  border: 1px solid var(--w-border);
}

.w-fixed-line {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 9px 0;
  border-top: 1px solid var(--w-border-subtle);
}

.w-fixed-line:first-child {
  padding-top: 0;
  border-top: none;
}

.w-fixed-line:last-child {
  padding-bottom: 0;
}

.w-fixed-says {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 5px 12px;
}

/* What it states besides begins inside the equation's left edge: it is of it. */
.w-fixed-line > .w-fields {
  padding-left: 7px;
}

/* A sign of the notation and the equation after it stay on one line together. */
.w-fixed-unit {
  display: inline-flex;
  align-items: baseline;
  gap: 8px;
  white-space: nowrap;
}

/* A sign of the notation, in a face of the system that draws it at its full size: the desk's
   own faces draw these small or not at all. */
.w-sign {
  font-family: "STIX Two Math", "Apple Symbols", serif;
  font-size: 15px;
  line-height: 1;
  color: var(--w-text-secondary);
}

.w-fixed-at {
  display: inline-flex;
  align-items: baseline;
  gap: 10px;
  padding: 1px 6px;
  border: 1px solid var(--w-accent-border);
  background: none;
  color: var(--w-series);
  font-family: var(--w-font-mono);
  font-size: 12px;
  text-align: left;
  cursor: pointer;
}

.w-fixed-at:hover {
  background: var(--w-surface-2);
}

.w-fixed-at:focus-visible {
  outline: 2px solid var(--w-accent-border);
  outline-offset: 2px;
}

/* The word that says what a press on it does stands apart from what is fixed, past a line. */
.w-fixed-release {
  padding-left: 10px;
  border-left: 1px solid var(--w-accent-border);
  font-family: var(--w-font-sans);
  font-size: 10.5px;
  color: var(--w-text-muted);
}

.w-fixed-follows {
  font-family: var(--w-font-mono);
  font-size: 12px;
  color: var(--w-text-secondary);
  white-space: nowrap;
}

.w-fixed .w-fields {
  flex-wrap: wrap;
  row-gap: 4px;
}

.w-chart {
  --w-chart-unit: 30px;
  --w-chart-step: 76px;
  --w-chart-real: 150px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
}

/* A chart under another: set apart from the chart before it. */
.w-chart > .w-chart {
  margin-top: 14px;
}

.w-chart-title {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-family: var(--w-font-sans);
  font-size: 12px;
  font-weight: 600;
  color: var(--w-text-strong);
  white-space: nowrap;
}

/* Three universal axis ontology glyphs (Time, Space, Concept): hairline geometric SVG strokes
   matching the reticle grammar across every palette and print mode. */
.w-axis-glyph {
  flex: none;
  display: inline-block;
  width: 11px;
  height: 11px;
  color: var(--w-text-muted);
  vertical-align: middle;
}

.w-axis-real-head {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.w-chart-title-sep {
  color: var(--w-text-muted);
  font-weight: 400;
}

/* Quiet 1-line semantic caption above the plot when a chart carries a distinct mapping title
   beyond its Y x X axis product (e.g. a named measure or relation). */
.w-chart-caption {
  font-family: var(--w-font-sans);
  font-size: 12px;
  font-weight: 600;
  line-height: 1.25;
  color: var(--w-text-strong);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  min-width: 0;
}

.w-chart-plot {
  display: grid;
  align-items: stretch;
  width: fit-content;
  max-width: 100%;
}

/* Exact X <-> Y transpose-symmetric orthogonal axis spines:
   - Top horizontal X-axis spine (28px tall) spans ONLY the X domain columns.
   - Left vertical Y-axis spine (28px wide) spans ONLY the Y domain rows.
   - Top-left corner stays quiet and empty, bounded by the 2px horizontal and 2px vertical
     reticle rails meeting at a crisp 90-degree crosshair. */
.w-chart-corner {
  border-right: 2px solid var(--w-reticle);
  border-bottom: 2px solid var(--w-reticle);
}

.w-chart-x-spine {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 28px;
  padding: 4px 8px;
  border-bottom: 1px solid var(--w-border-subtle);
  white-space: nowrap;
}

.w-chart-x-spine[data-kind="band"] {
  border-right: 1px solid var(--w-border-subtle);
}

.w-chart-x-spine[data-joined="true"] {
  border-right: 0;
}

.w-chart-y-spine {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 4px 0;
  border-right: 1px solid var(--w-border-subtle);
  border-bottom: 1px solid var(--w-border-subtle);
  white-space: nowrap;
}

.w-chart-spine-label {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-family: var(--w-font-sans);
  font-size: 11px;
  font-weight: 600;
  line-height: 1.15;
  color: var(--w-text-strong);
}

/* Latin Y-spine reads bottom-to-top like a standard Cartesian chart axis; CJK/Hangul stays
   upright top-to-bottom so syllables never tilt sideways or invert. */
.w-chart-y-spine[data-vertical="rotated"] > .w-chart-spine-label {
  writing-mode: vertical-rl;
  transform: rotate(180deg);
}

.w-chart-y-spine[data-vertical="upright"] > .w-chart-spine-label {
  writing-mode: vertical-rl;
  text-orientation: upright;
  font-size: 10.5px;
  line-height: 1.05;
  letter-spacing: 0;
  gap: 3px;
}

/* An axis of names has a head of each band's name. The axis is one solid line between the names
   and the plot. */
.w-chart-x {
  border-bottom: 2px solid var(--w-reticle);
}

/* A table beside another carries its title over its own columns in row 1. */
.w-chart-table-title {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  min-height: 28px;
  padding: 4px 8px;
  border-bottom: 1px solid var(--w-border-subtle);
  white-space: nowrap;
}

/* A name that bands stand under is that parent: it is written once beside all of its bands, a
   step out from the axis, as a table's merged head is. The axis line stays the bands' own. */
.w-chart-over {
  display: flex;
  align-items: center;
  padding: 0 8px;
  white-space: nowrap;
  border-right: 1px solid var(--w-border-subtle);
  border-bottom: 1px solid var(--w-border-subtle);
}

.w-chart-over[data-of="across"] {
  justify-content: center;
  padding: 6px 8px;
}

.w-chart-over .w-value {
  overflow: visible;
}

/* A name that is a branch of a tree has a mark before it: a wedge that points at the name
   while the branch is closed and down at what is under it once it is open. Pressing the mark
   opens or closes the branch in place and fixes nothing; pressing the name fixes. */
.w-chart-branch {
  flex: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 14px;
  height: 14px;
  margin: 0 4px 0 -4px;
  padding: 0;
  border: none;
  background: none;
  color: var(--w-text-secondary);
  cursor: pointer;
}

/* Another axis across for the same names down: a table of its own, drawn at the same rows. It
   begins at a line, as the plot does at the axis down. The tables stand against each other,
   and that line is the one line between two of them: the one before draws none of its own
   there. */
.w-chart-table-title[data-beside="first"],
.w-chart-over[data-beside="first"],
.w-chart-x[data-beside="first"],
.w-chart-cell[data-beside="first"] {
  border-left: 2px solid var(--w-reticle);
}

.w-chart-cell[data-x][data-joined="true"] {
  border-right: 0;
}

/* A cell beside stands at every row of its name: an account's, over all its schedules. */
.w-chart-cell[data-beside] {
  height: auto;
  min-height: var(--w-chart-unit);
}

/* A name with nothing under it, beside names that are branches, begins where theirs do. */
.w-chart-branch-gap {
  flex: none;
  width: 14px;
  margin-right: 0;
}

.w-chart-branch:hover {
  color: var(--w-text-strong);
}

.w-chart-branch:focus-visible {
  outline: 2px solid var(--w-accent-border);
  outline-offset: 1px;
}

.w-chart-branch-sign {
  width: 0;
  height: 0;
  border-top: 4px solid transparent;
  border-bottom: 4px solid transparent;
  border-left: 6px solid currentColor;
}

.w-chart-branch[aria-expanded="true"] .w-chart-branch-sign {
  transform: rotate(90deg);
}

.w-chart-x {
  position: relative;
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  gap: 1px;
  padding: 6px 8px;
  white-space: nowrap;
}

.w-chart-x[data-kind="band"] {
  flex-direction: row;
  align-items: center;
  justify-content: flex-start;
  gap: 2px;
}

/* Orthogonal coordinate tick notches along the X-axis band boundaries and Y-axis row spine. */
.w-chart-x[data-kind="band"]::after {
  content: "";
  position: absolute;
  right: -1px;
  bottom: -2px;
  width: 1px;
  height: 5px;
  background: var(--w-reticle);
  pointer-events: none;
}

/* The axis down: one solid line beside the names of its bands. */
.w-chart-y {
  border-right: 2px solid var(--w-reticle);
}

.w-chart-y {
  position: relative;
  display: flex;
  align-items: center;
  height: var(--w-chart-unit);
  padding: 0 8px;
  white-space: nowrap;
}

.w-chart-y[data-kind="band"]::after {
  content: "";
  position: absolute;
  right: -2px;
  bottom: -1px;
  width: 5px;
  height: 1px;
  background: var(--w-reticle);
  pointer-events: none;
}

/* What a band's marks amount to, written where the marks end: after the plot, never in the
   axis's head, and read down with the figures ending at one place. */
.w-chart-figure {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  height: var(--w-chart-unit);
  padding-left: 12px;
  border-bottom: 1px solid var(--w-border-subtle);
  white-space: nowrap;
}

/* A band is a region that ends at a rule, across as down: the same rule after every band, none
   on the axis line, one closing the last. */
.w-chart-x[data-kind="band"],
.w-chart-cell[data-x="band"] {
  border-right: 1px solid var(--w-border-subtle);
}

.w-chart-y,
.w-chart-cell {
  border-bottom: 1px solid var(--w-border-subtle);
}

.w-chart-y > .w-label {
  margin-right: 8px;
}

/* On an axis that is a tree the rule after a name is of the step at which the name parts
   from the next: the lightest between two names under one parent at the innermost step, a
   step heavier for each step further out. */
.w-chart-plot [data-rule-down="2"] {
  border-bottom-width: 2px;
}

.w-chart-plot [data-rule-down="3"] {
  border-bottom-width: 3px;
}

.w-chart-plot [data-rule-across="2"] {
  border-right-width: 2px;
}

.w-chart-plot [data-rule-across="3"] {
  border-right-width: 3px;
}

/* The band the thing stands in now. */
.w-chart-x[data-current="true"] {
  border-bottom-color: var(--w-series);
}

.w-chart-x[data-current="true"] .w-value {
  color: var(--w-text-strong);
}

/* An amount's axis: graduated coordinate scale ruler directly inside thead with domain endpoints,
   a 0-origin tick notch, and arrowheads showing growth direction. */
.w-chart-x[data-kind="real"] {
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  align-items: stretch;
  gap: 3px;
  padding: 5px 0 0;
}

.w-chart-real-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 8px;
  font-family: var(--w-font-sans);
  font-size: 11px;
  font-weight: 600;
  color: var(--w-text-strong);
}

.w-chart-x[data-kind="real"]::after,
.w-chart-x[data-signed="true"]::before {
  content: "";
  position: absolute;
  bottom: -5px;
  border-top: 4px solid transparent;
  border-bottom: 4px solid transparent;
}

.w-chart-x[data-kind="real"]::after {
  right: -1px;
  border-left: 7px solid var(--w-reticle);
}

.w-chart-x[data-signed="true"]::before {
  left: -1px;
  border-right: 7px solid var(--w-reticle);
}

/* Against another chart the amount's head ends inside its own: the arrow stops short of the
   line between them and the amount's name stands clear of it. */
.w-chart-x[data-kind="real"][data-joined="true"]::after {
  right: 2px;
}

.w-chart-x[data-kind="real"][data-joined="true"] > .w-chart-real-head {
  padding-right: 12px;
}

.w-chart-ticks {
  position: relative;
  align-self: stretch;
  height: 19px;
}

.w-chart-tick {
  position: absolute;
  bottom: 0;
  padding-bottom: 6px;
  font-family: var(--w-font-mono);
  font-size: 10px;
  line-height: 1;
  font-variant-numeric: tabular-nums;
  color: var(--w-text-muted);
  transform: translateX(-50%);
  white-space: nowrap;
}

.w-chart-tick::before {
  content: "";
  position: absolute;
  bottom: -1px;
  left: 50%;
  width: 1px;
  height: 5px;
  background: var(--w-reticle);
}

.w-chart-tick[data-edge="start"] {
  transform: none;
  padding-left: 4px;
}

.w-chart-tick[data-edge="start"]::before {
  left: 0;
}

.w-chart-tick[data-edge="end"] {
  transform: translateX(-100%);
  padding-right: 8px;
}

.w-chart-tick[data-edge="end"]::before {
  left: auto;
  right: 0;
}

.w-chart-tick[data-zero="true"] {
  color: var(--w-text-strong);
  font-weight: 500;
}

.w-chart-tick[data-zero="true"]::before {
  height: 7px;
}

/* Continuous 1px vertical 0-origin hairline dropping from the scale ruler through meter rows. */
.w-chart-zero-line {
  position: absolute;
  top: 0;
  bottom: -1px;
  width: 1px;
  background: var(--w-reticle);
  opacity: 0.55;
  pointer-events: none;
  z-index: 0;
}

.w-chart-cell[data-x="real"] > .w-chart-at {
  z-index: 1;
}

/* An amount down the chart: one tall band, the line's head at its top. */
.w-chart-y[data-kind="real"],
.w-chart-cell[data-y="real"] {
  height: var(--w-chart-real);
}

.w-chart-y[data-kind="real"] {
  align-items: flex-start;
}

.w-chart-y[data-kind="real"]::after {
  content: "";
  position: absolute;
  top: -1px;
  right: -5px;
  border-right: 4px solid transparent;
  border-bottom: 7px solid var(--w-reticle);
  border-left: 4px solid transparent;
}

/* A cell is one unit tall whatever stands in it: its marks stand on one line and give way to
   each other where they are many. */
.w-chart-cell {
  position: relative;
  box-sizing: border-box;
  display: flex;
  flex-wrap: nowrap;
  align-items: center;
  gap: 2px;
  min-width: 0;
  height: var(--w-chart-unit);
  padding: 0 8px;
}

/* Band cells contribute intrinsic width inside compact `fit-content` grids while truncating
   cleanly when constrained; Concept axes cap runaway prose columns at 240px. */
.w-chart-cell[data-x="band"] {
  min-width: 0;
  overflow: hidden;
}

.w-chart[data-x-kind="concept"] .w-chart-cell[data-x="band"],
.w-chart[data-x-kind="concept"] .w-chart-x[data-kind="band"] {
  max-width: 240px;
}

.w-chart-cell[data-x="real"] {
  padding: 0;
}

/* A mark. In a band it takes its turn; on an amount it stands at its percent. */
.w-chart-at {
  position: relative;
  flex: 0 1 9px;
  display: inline-flex;
  align-items: center;
  min-width: 3px;
}

.w-chart-at[data-name="true"] {
  flex: none;
}

.w-chart-at[data-name="true"] + .w-chart-at {
  margin-left: 8px;
}

.w-chart-at[data-texted="true"] {
  flex: 0 1 auto;
  min-width: 0;
}

.w-chart-at[data-texted="true"] > .w-chart-press,
.w-chart-at[data-texted="true"] > .w-chart-hold {
  min-width: 0;
}

/* A mark with a table of its own folded under it: the mark of a branch stands before it, and
   keeps its room where the mark's text gives way. */
.w-chart-at[data-branch="true"] {
  flex: 0 1 auto;
  min-width: 0;
}

.w-chart-at[data-branch="true"] > .w-chart-branch {
  margin: 0 2px 0 -4px;
}

.w-chart-at[data-branch="true"] > .w-chart-press {
  min-width: 0;
}

.w-chart-at[data-on="amount"] {
  position: absolute;
  top: 0;
  bottom: 0;
  min-width: 0;
}

.w-chart-press,
.w-chart-hold {
  all: unset;
  box-sizing: border-box;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  width: 100%;
  min-height: 16px;
}

.w-chart-press {
  cursor: pointer;
}

.w-chart-hold[data-peek-leaf="true"] {
  cursor: pointer;
}

.w-chart-hold[data-peek-leaf="true"]:hover .w-chart-mark,
.w-chart-hold[data-peek-leaf="true"]:focus-visible .w-chart-mark {
  outline: 1px solid var(--w-accent-border);
  outline-offset: 2px;
}

.w-chart-at[data-on="amount"] > .w-chart-press,
.w-chart-at[data-on="amount"] > .w-chart-hold {
  height: 100%;
}

.w-chart-press:focus-visible {
  outline: 2px solid var(--w-accent-border);
  outline-offset: 1px;
}

/* A name with charts folded under it says so: it is underlined as what opens is. */
.w-chart-press[data-folds="true"] .w-value {
  text-decoration: underline;
  text-decoration-color: var(--w-text-muted);
  text-decoration-thickness: 1px;
  text-underline-offset: 2px;
}

/* A name is written whole where its band has the room. */
.w-chart-name .w-value {
  overflow: visible;
}

/* Across, a name runs along its axis, so a name longer than its band would run into the next
   name: it is cut where its band ends and says so with an ellipsis. The whole name is in the
   pointer's own note, and in its panel where it has one. */
.w-chart-x[data-kind="band"] {
  min-width: 0;
}

.w-chart-x[data-kind="band"] > .w-chart-name,
.w-chart-x[data-kind="band"] .w-chart-press {
  min-width: 0;
  max-width: 100%;
}

.w-chart-x[data-kind="band"] .w-value {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* An id names one thing the source holds; a case is one of a type's. The id is written smaller,
   so that the two kinds of axis are told apart at sight. */
.w-chart-name .w-value[data-naming="id"] {
  font-size: 9.5px;
  letter-spacing: 0.01em;
}

.w-chart-name .w-value[data-tone="dim"] {
  color: var(--w-text-dim);
}

/* Hue is the accent's and a verdict's. What is decided is filled; what is not is a frame. */
.w-chart-mark {
  --w-mark: var(--w-neutral-dot);
  box-sizing: border-box;
  flex: none;
  display: inline-block;
  width: 8px;
  max-width: 100%;
  height: 8px;
}

.w-chart-mark[data-tone="accent"] {
  --w-mark: var(--w-series);
}

.w-chart-mark[data-tone="dim"] {
  --w-mark: var(--w-text-dim);
}

.w-chart-mark[data-tone="pass"] {
  --w-mark: var(--w-pass-dot);
}

.w-chart-mark[data-tone="warn"] {
  --w-mark: var(--w-warn-dot);
}

.w-chart-mark[data-tone="fail"] {
  --w-mark: var(--w-fail-dot);
}

.w-chart-mark[data-shape="filled"] {
  background: var(--w-mark);
}

.w-chart-mark[data-shape="hollow"] {
  border: 2px solid var(--w-mark);
}

.w-chart-mark[data-shape="hollow"][data-tone="dim"] {
  border-width: 1px;
}

.w-chart-mark[data-shape="ring"] {
  width: 11px;
  max-width: none;
  height: 11px;
  border: 2px solid var(--w-mark);
  border-radius: 50%;
  outline: 2px solid var(--w-mark);
  outline-offset: -5px;
}

/* A mark with a chart of names folded under it is that chart made small: one pixel for each of
   the chart's marks, at the mark's place, filled or open as the mark is. */
.w-chart-mark[data-shape="chart"] {
  --w-chart-pixel: 3px;
  display: inline-grid;
  width: auto;
  max-width: none;
  height: auto;
  padding: 2px;
  border: 1px solid var(--w-mark);
}

.w-chart-pixel {
  --w-pixel: var(--w-neutral-dot);
  box-sizing: border-box;
  display: block;
}

.w-chart-pixel[data-tone="accent"] {
  --w-pixel: var(--w-series);
}

.w-chart-pixel[data-tone="dim"] {
  --w-pixel: var(--w-text-dim);
}

.w-chart-pixel[data-tone="pass"] {
  --w-pixel: var(--w-pass-dot);
}

.w-chart-pixel[data-tone="warn"] {
  --w-pixel: var(--w-warn-dot);
}

.w-chart-pixel[data-tone="fail"] {
  --w-pixel: var(--w-fail-dot);
}

.w-chart-pixel[data-shape="filled"],
.w-chart-pixel[data-shape="ring"] {
  background: var(--w-pixel);
}

.w-chart-pixel[data-shape="hollow"] {
  border: 1px solid var(--w-pixel);
}

/* An open mark that is not the accent's is the quietest thing on the chart, and at this size a
   field of outlines would run together: it is one dot in the middle of its place. */
.w-chart-pixel[data-shape="hollow"]:not([data-tone="accent"]) {
  border-color: transparent;
  background: var(--w-pixel);
  background-clip: padding-box;
}

/* On an amount a mark is as long as its stretch. On the other axis it stands in a band, and a
   band is a region with no place inside it: the mark is the whole of the band there, and a tick
   is a line across the whole of it. */
.w-chart-at[data-on="amount"] .w-chart-mark {
  width: 100%;
  max-width: none;
  height: 100%;
}

.w-chart-at[data-on="amount"] .w-chart-mark[data-shape="tick"] {
  width: 0;
  border-left: 2px solid var(--w-text-secondary);
}

/* At one point of an amount a mark keeps its own size. */
.w-chart-at[data-point="true"] .w-chart-mark[data-shape="filled"],
.w-chart-at[data-point="true"] .w-chart-mark[data-shape="hollow"] {
  width: 8px;
  height: 8px;
}

.w-chart-at[data-point="true"] .w-chart-mark[data-shape="ring"] {
  width: 11px;
  height: 11px;
}

.w-chart-at[data-point="true"] {
  width: 0;
  justify-content: center;
}

.w-chart-at[data-point="true"] > .w-chart-press,
.w-chart-at[data-point="true"] > .w-chart-hold {
  justify-content: center;
  width: 12px;
  flex: none;
}

.w-chart-text {
  font-family: var(--w-font-mono);
  font-size: 10.5px;
  color: var(--w-text-muted);
  white-space: nowrap;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* Cell-local identity of a nested chart owned by `mark.fold`: rendered beside the mark so
   drilldown targets stay strictly attached to the cell that owns them. */
.w-chart-fold-label {
  font-family: var(--w-font-sans);
  font-size: 10.5px;
  font-weight: 500;
  color: var(--w-text-secondary);
  white-space: nowrap;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.w-chart-fold-label[data-paired="true"] {
  color: var(--w-text-muted);
  font-weight: 400;
}

.w-chart-fold-label[data-paired="true"]::before {
  content: "\00b7\00a0";
  color: var(--w-text-dim);
}

.w-chart-at[data-unfolded="true"] .w-chart-fold-label {
  color: var(--w-series);
}

.w-chart-text[data-output="scalar"] {
  font-size: 11px;
  color: var(--w-text-primary);
}

.w-chart-text[data-output="scalar"][data-tone="accent"] {
  color: var(--w-series);
  font-weight: 600;
}

.w-chart-text[data-output="scalar"][data-tone="dim"] {
  color: var(--w-text-dim);
}

.w-chart-text[data-output="scalar"][data-tone="pass"] {
  color: var(--w-pass-dot);
}

.w-chart-text[data-output="scalar"][data-tone="warn"] {
  color: var(--w-warn-text);
}

.w-chart-text[data-output="scalar"][data-tone="fail"] {
  color: var(--w-fail-text);
}

/* Parameterized Output::Badge inside any cell: uses the unified tone palette with zero
   bespoke chrome widgets outside the grid. */
.w-chart-badge {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 1px 6px;
  border-radius: var(--w-r-none);
  border: 1px solid var(--w-border);
  background: transparent;
  font-family: var(--w-font-sans);
  font-size: 10.5px;
  font-weight: 600;
  color: var(--w-text-secondary);
  white-space: nowrap;
  line-height: 1.4;
}

.w-chart-badge .w-chart-mark {
  width: 6px;
  height: 6px;
}

.w-chart-badge[data-tone="accent"] {
  background: var(--w-accent-wash);
  border-color: var(--w-accent-border);
  color: var(--w-series);
}

.w-chart-badge[data-tone="pass"] {
  color: var(--w-text-primary);
}

.w-chart-badge[data-tone="warn"] {
  background: var(--w-warn-bg);
  border-color: var(--w-warn-border);
  color: var(--w-warn-text);
}

.w-chart-badge[data-tone="fail"] {
  background: var(--w-fail-bg);
  border-color: var(--w-fail-border);
  color: var(--w-fail-text);
}

/* Parameterized Output::Temporal inside any cell: crisp tabular UTC instant, age, or period. */
.w-chart-temporal {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-family: var(--w-font-mono);
  font-size: 10.5px;
  font-variant-numeric: tabular-nums lining-nums;
  color: var(--w-text-secondary);
  white-space: nowrap;
  min-width: 0;
}

.w-chart-temporal[data-tone="warn"] {
  color: var(--w-warn-text);
}

.w-chart-temporal[data-tone="fail"] {
  color: var(--w-fail-text);
}

/* The cell of a point the desk is fixed at or unfolded from is marked. */
.w-chart-cell:has(> .w-chart-at[data-open="true"]),
.w-chart-cell:has(> .w-chart-at[data-unfolded="true"]) {
  box-shadow: inset 0 0 0 1px var(--w-border-strong);
}

/* The point the desk is fixed at is marked for as long as it is. Unfolded points highlight
   their small mark square directly so the optical zoom rays leave cleanly from the square. */
.w-chart-at[data-open="true"] > .w-chart-press {
  outline: 1px solid var(--w-accent-border);
  outline-offset: 3px;
}

/* A point's coordinate is read on the axes, for as long as the desk is fixed at it.
   On an axis of names the name of its band is marked where it is written. On an amount the
   axis writes only some places, so the point's own is written on the axis, at that place, over
   whatever tick stands there. */
.w-chart-at-amount {
  position: absolute;
  z-index: 6;
  bottom: 1px;
  display: flex;
  justify-content: center;
  width: 0;
  pointer-events: none;
}

.w-chart-amount {
  flex: none;
  padding: 1px 5px;
  background: var(--w-bg);
  border: 1px solid var(--w-accent-border);
  font-size: 11px;
  line-height: 1.3;
  white-space: nowrap;
}

.w-chart-x[data-at="true"] .w-value,
.w-chart-y[data-at="true"] .w-value {
  color: var(--w-series);
}

/* A name across is cut where its band ends, but not the name a point asked about stands under:
   that name is the point's value and is read nowhere else, so it is written whole, onto more
   lines where its band is narrow. */
.w-chart-x[data-kind="band"][data-at="true"] .w-value {
  overflow: visible;
  white-space: normal;
  overflow-wrap: anywhere;
}
"#;

/// What a chart's head says: each a label and its value.
#[component]
fn SaidList(said: Vec<Said>) -> Element {
    rsx! {
        dl { class: "w-fields",
            for (label, value) in said {
                div { class: "w-field",
                    dt { class: "w-label", "{label}" }
                    dd { class: "w-value", title: "{value}", "{value}" }
                }
            }
        }
    }
}

/// A chart of names made small: its grid, and a pixel for each of its marks at the mark's
/// place, filled or open as the mark is.
fn small_of(chart: &ChartModel) -> (String, Vec<(String, &'static str, &'static str)>) {
    let grid = format!(
        "grid-template-columns: repeat({}, var(--w-chart-pixel)); grid-template-rows: repeat({}, var(--w-chart-pixel));",
        chart.x.bands().len(),
        chart.y.bands().len()
    );
    let pixels = chart
        .marks
        .iter()
        .filter_map(|pixel| {
            let (Place::Band(x), Place::Band(y)) = (pixel.x, pixel.y) else {
                return None;
            };
            Some((
                format!("grid-column: {}; grid-row: {};", x + 1, y + 1),
                pixel.shape.as_slug(),
                pixel.tone.as_slug(),
            ))
        })
        .collect();
    (grid, pixels)
}

/// A band's name: static on every axis, and interactive only where a whole-chart pill (`of_whole`)
/// holds tables folded under it.
#[component]
fn BandName(
    band: Band,
    /// The desk is fixed at or unfolded from it.
    #[props(default)]
    is_open: bool,
    /// Only whole-chart section pills (`of_whole`) with folded charts can be pressed; axis headers
    /// are pure coordinate labels.
    #[props(default)]
    interactive: bool,
    on_press: EventHandler<()>,
) -> Element {
    let value = band.value.unwrap_or_default();
    // What is folded under it and already stands open under the head is not opened again.
    let folds = !band.fold.is_empty();
    let is_pressed = interactive && folds;
    let folds = folds.then_some("true");
    rsx! {
        span {
            class: "w-chart-at w-chart-name",
            "data-name": "true",
            "data-open": is_open.then_some("true"),
            if is_pressed {
                button {
                    class: "w-chart-press",
                    r#type: "button",
                    "data-press": "{band.id}",
                    "data-folds": folds,
                    "aria-expanded": "{is_open}",
                    onclick: move |pressed| {
                        pressed.stop_propagation();
                        on_press.call(());
                    },
                    span {
                        class: "w-value",
                        title: "{value}",
                        "data-tone": band.tone.as_slug(),
                        "data-naming": band.naming.as_slug(),
                        "{value}"
                    }
                }
            } else {
                span {
                    class: "w-value",
                    title: "{value}",
                    "data-tone": band.tone.as_slug(),
                    "data-naming": band.naming.as_slug(),
                    "{value}"
                }
            }
        }
    }
}

const fn track(place: Place) -> usize {
    match place {
        Place::Band(at) => at,
        Place::At(_) | Place::Span(..) => 0,
    }
}

/// Where a mark stands on an amount, as the style that puts it there.
fn along(place: Place, from: &str, size: &str) -> String {
    match place {
        Place::Band(_) => String::new(),
        Place::At(at) => format!("{from}: {at:.2}%;"),
        Place::Span(start, end) => {
            let (start, end) = (start.min(end), start.max(end));
            format!("{from}: {start:.2}%; {size}: {:.2}%;", end - start)
        }
    }
}

/// Strictly three geometric hairline glyphs for the universal triadic axis ontology
/// (`Time`, `Space`, `Concept`), rendered identically across default and monochrome/print themes.
#[component]
fn AxisGlyph(kind: AxisKind) -> Element {
    rsx! {
        svg {
            class: "w-axis-glyph",
            "data-axis-kind": "{kind.as_slug()}",
            width: "11",
            height: "11",
            view_box: "0 0 12 12",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.2",
            stroke_linecap: "square",
            "aria-hidden": "true",
            match kind {
                AxisKind::Time => rsx! {
                    circle { cx: "6", cy: "6", r: "4.5" }
                    path { d: "M6 3.2V6L8.2 7.4" }
                },
                AxisKind::Space => rsx! {
                    rect { x: "1.5", y: "1.5", width: "9", height: "9" }
                    rect { x: "4.2", y: "4.2", width: "3.6", height: "3.6" }
                },
                AxisKind::Concept => rsx! {
                    polygon { points: "6,1.3 10.7,6 6,10.7 1.3,6" }
                    circle { cx: "6", cy: "6", r: "1", fill: "currentColor", stroke: "none" }
                },
            }
        }
    }
}

/* Returns true when `text` contains Hangul or CJK characters that should stand upright along a
vertical Y-axis spine rather than rotating sideways. */
fn has_cjk(text: &str) -> bool {
    text.chars().any(|ch| {
        matches!(
            ch as u32,
            0x1100..=0x11FF
                | 0x3040..=0x30FF
                | 0x3130..=0x318F
                | 0x3400..=0x4DBF
                | 0x4E00..=0x9FFF
                | 0xAC00..=0xD7AF
        )
    })
}

/// Renders a secondary joined table's title annotated with its triadic glyph.
#[component]
fn AxisTitle(title: String, y_kind: AxisKind, x_kind: Option<AxisKind>) -> Element {
    if let (Some(xk), Some((down_part, across_part))) = (x_kind, title.split_once(" \u{d7} ")) {
        rsx! {
            span { class: "w-chart-title",
                AxisGlyph { kind: y_kind }
                span { "{down_part}" }
                span { class: "w-chart-title-sep", "\u{d7}" }
                AxisGlyph { kind: xk }
                span { "{across_part}" }
            }
        }
    } else {
        rsx! {
            span { class: "w-chart-title",
                AxisGlyph { kind: y_kind }
                span { "{title}" }
            }
        }
    }
}

/// One mark: pressed, the view is fixed at it. A mark with a table of its own folded under it
/// has the mark of a branch before it: that opens the table after the one the mark is in, and
/// fixes nothing. Its primitive cell representation is selected by [`Mark::output`].
#[component]
fn MarkAt(
    mark: Mark,
    /// The desk is fixed at it.
    #[props(default)]
    is_open: bool,
    /// Its own table is drawn, opened or because the desk is fixed at it.
    #[props(default)]
    is_unfolded: bool,
    /// Fallback `(label, value)` of the Y band when `mark.index` is empty.
    #[props(default)]
    row_head: Option<(Option<String>, String)>,
    on_press: EventHandler<()>,
    #[props(default)] on_branch: EventHandler<()>,
) -> Element {
    let on = match (mark.x, mark.y) {
        (Place::Band(_), Place::Band(_)) => "band",
        (Place::At(_), Place::Band(_) | Place::At(_)) | (Place::Band(_), Place::At(_)) => "point",
        _ => "amount",
    };
    let on = if on == "point" && mark.shape == Shape::Tick {
        "amount"
    } else {
        on
    };
    let style = along(mark.x, "left", "width") + &along(mark.y, "bottom", "height");
    let band = |place: Place| match place {
        Place::Band(at) => Some(at),
        Place::At(_) | Place::Span(..) => None,
    };
    let stands = format!(
        "{:?} {:?} {:?} {:?} {:?}",
        mark.output,
        mark.shape,
        mark.tone,
        band(mark.x),
        band(mark.y)
    );
    let changed = use_changed(&stands);
    let is_texted = mark.text.is_some();
    let small = (on == "band")
        .then(|| {
            mark.fold
                .iter()
                .find(|chart| is_of_names(chart))
                .map(small_of)
        })
        .flatten();
    let is_small = small.is_some();
    let (small_grid, pixels) =
        small.map_or((None, Vec::new()), |(grid, pixels)| (Some(grid), pixels));
    let shape = if is_small {
        "chart"
    } else {
        mark.shape.as_slug()
    };
    let mut says = mark
        .card
        .iter()
        .map(|(label, value)| format!("{label} {value}"))
        .collect::<Vec<_>>()
        .join(", ");
    if let Some(amount) = &mark.amount {
        says = if says.is_empty() {
            amount.clone()
        } else {
            format!("{amount} \u{b7} {says}")
        };
    }
    let fold_label = (on == "band" && !mark.fold.is_empty())
        .then(|| {
            mark.fold
                .iter()
                .map(ChartModel::display_title)
                .filter(|title| !title.is_empty())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|label| !label.is_empty());
    if says.is_empty()
        && let Some(label) = &fold_label
    {
        says = label.clone();
    } else if says.is_empty() && !mark.fold.is_empty() {
        says = mark
            .fold
            .iter()
            .map(ChartModel::display_title)
            .collect::<Vec<_>>()
            .join(", ");
    }
    let is_pressed = !mark.fold.is_empty();
    let peek = mark.peek_json(on == "amount", row_head.as_ref());
    let has_peek = peek.is_some();
    let interactive_peek = try_consume_context::<InteractivePeek>().is_some_and(|p| p.0);
    let interactive_leaf = has_peek && interactive_peek;
    let output = if is_small { Output::State } else { mark.output };
    let tone_slug = mark.tone.as_slug();
    let output_slug = output.as_slug();
    let body = match output {
        Output::Scalar => rsx! {
            if let Some(text) = mark.text {
                span {
                    class: "w-chart-text",
                    "data-output": "scalar",
                    "data-tone": tone_slug,
                    "data-changed": changed,
                    title: "{text}",
                    "{text}"
                }
            }
        },
        Output::Badge => rsx! {
            span {
                class: "w-chart-badge",
                "data-output": "badge",
                "data-tone": tone_slug,
                "data-changed": changed,
                span {
                    class: "w-chart-mark",
                    "data-shape": shape,
                    "data-tone": tone_slug,
                    "data-needs-attention": mark.needs_attention.then_some("true"),
                    "aria-hidden": "true",
                }
                if let Some(text) = mark.text {
                    span { title: "{text}", "{text}" }
                }
            }
        },
        Output::Temporal => {
            let tip = mark
                .amount
                .clone()
                .or_else(|| mark.text.clone())
                .unwrap_or_default();
            rsx! {
                span {
                    class: "w-chart-temporal",
                    "data-output": "temporal",
                    "data-tone": tone_slug,
                    "data-changed": changed,
                    title: "{tip}",
                    AxisGlyph { kind: AxisKind::Time }
                    if let Some(text) = mark.text {
                        span { "{text}" }
                    }
                }
            }
        }
        Output::State | Output::Meter => rsx! {
            span {
                class: "w-chart-mark",
                style: small_grid,
                "data-output": output_slug,
                "data-shape": shape,
                "data-tone": tone_slug,
                "data-changed": changed,
                "data-needs-attention": mark.needs_attention.then_some("true"),
                "aria-hidden": "true",
                for (place, shape, tone) in pixels {
                    i {
                        class: "w-chart-pixel",
                        style: "{place}",
                        "data-shape": shape,
                        "data-tone": tone,
                    }
                }
            }
            if let Some(text) = mark.text {
                span {
                    class: "w-chart-text",
                    "data-output": output_slug,
                    title: "{text}",
                    "{text}"
                }
            }
        },
    };
    rsx! {
        span {
            class: "w-chart-at",
            style: "{style}",
            "data-on": if on == "band" { "band" } else { "amount" },
            "data-point": (on == "point").then_some("true"),
            "data-texted": is_texted.then_some("true"),
            "data-open": is_open.then_some("true"),
            "data-unfolded": is_unfolded.then_some("true"),
            "data-branch": (on == "band" && !mark.fold.is_empty()).then_some("true"),
            if on == "band" && !mark.fold.is_empty() {
                Branch {
                    id: mark.id.clone(),
                    name: says.clone(),
                    is_open: is_unfolded,
                    on_press: move |()| on_branch.call(()),
                }
            }
            if is_pressed {
                button {
                    class: "w-chart-press",
                    r#type: "button",
                    "data-press": "{mark.id}",
                    "data-folds": (!mark.fold.is_empty()).then_some("true"),
                    "data-peek": peek.as_deref(),
                    "aria-expanded": "{is_open}",
                    "aria-label": "{says}",
                    title: (!has_peek && !says.is_empty()).then_some(says.as_str()),
                    onclick: move |pressed| {
                        pressed.stop_propagation();
                        on_press.call(());
                    },
                    {body}
                    if let Some(label) = fold_label {
                        span {
                            class: "w-chart-fold-label",
                            "data-paired": is_texted.then_some("true"),
                            title: "{label}",
                            "{label}"
                        }
                    }
                }
            } else {
                span {
                    class: "w-chart-hold",
                    "data-peek": peek.as_deref(),
                    "data-peek-leaf": has_peek.then_some("true"),
                    role: interactive_leaf.then_some("button"),
                    tabindex: interactive_leaf.then_some("0"),
                    "aria-label": (interactive_leaf && !says.is_empty()).then_some(says.as_str()),
                    {body}
                }
            }
        }
    }
}

/// A chart with names on both axes: one that can be drawn small, a pixel for a mark.
fn is_of_names(chart: &ChartModel) -> bool {
    !chart.x.bands().is_empty() && !chart.y.bands().is_empty()
}

/// One name that bands stand under: the step out it is at, counted from the outermost, the
/// bands it runs over, and the name itself.
struct Over {
    level: usize,
    start: usize,
    len: usize,
    name: Band,
}

/// The heads of an axis that is a tree: what the names of each step are of, the outermost
/// first and the bands' own last, and at each step out the runs of bands side by side under
/// one name.
fn overs(bands: &[Band]) -> (Vec<String>, Vec<Over>) {
    let levels = bands.iter().map(|band| band.under.len()).max().unwrap_or(0);
    // What the names of a step are of: read from any band that has a name at that step, its
    // own or one it stands under. A band under fewer names has its own name at a step out.
    let labels = (0..=levels)
        .filter_map(|step| {
            bands
                .iter()
                .find_map(|band| band.under.iter().chain([band]).nth(step))
                .map(|name| name.label.clone().unwrap_or_default())
        })
        .collect();
    let mut runs = Vec::new();
    for level in 0..levels {
        let mut at = 0;
        while let Some(band) = bands.get(at) {
            // A band is under the same name as the one before only where every name further
            // out is the same too.
            let (Some(path), Some(name)) = (band.under.get(..=level), band.under.get(level)) else {
                at += 1;
                continue;
            };
            let len = bands
                .iter()
                .skip(at)
                .take_while(|other| other.under.get(..=level) == Some(path))
                .count();
            runs.push(Over {
                level,
                start: at,
                len,
                name: name.clone(),
            });
            at += len;
        }
    }
    (labels, runs)
}

/// How heavy a rule is where it is heavier than the lightest: a step for each step of the tree
/// further out than the innermost.
type Rule = Option<&'static str>;

/// The rule after each band of an axis. Two bands side by side part at some step of their
/// tree, and the rule between them is that step's: the lightest between two names under one
/// parent at the innermost step, a step heavier for each step further out. A branch that is
/// closed has its step all the same, so a rule keeps its weight when a branch opens. The rule
/// after the last band closes the axis and is the lightest.
fn rules_after(bands: &[Band]) -> Vec<Rule> {
    let path = |band: &Band| -> Vec<String> {
        band.under
            .iter()
            .chain([band])
            .map(|name| name.id.clone())
            .collect()
    };
    let steps = bands
        .iter()
        .map(|band| band.under.len() + 1 + usize::from(band.closes))
        .max()
        .unwrap_or(1);
    bands
        .iter()
        .zip(bands.iter().skip(1))
        .map(|(band, next)| {
            let same = path(band)
                .iter()
                .zip(path(next))
                .take_while(|(name, other)| *name == other)
                .count();
            match steps.saturating_sub(same) {
                0 | 1 => None,
                2 => Some("2"),
                _ => Some("3"),
            }
        })
        .chain([None])
        .collect()
}

/// The mark before a name that is a branch of a tree: pressed, the branch opens in place or
/// closes. It fixes nothing.
#[component]
fn Branch(id: String, name: String, is_open: bool, on_press: EventHandler<()>) -> Element {
    let does = if is_open { "Close" } else { "Open" };
    rsx! {
        button {
            class: "w-chart-branch",
            r#type: "button",
            "aria-expanded": "{is_open}",
            // What it opens, for a host whose page is drawn elsewhere and is told of a press.
            "data-opens": "{id}",
            "aria-label": "{does} {name}",
            onclick: move |pressed| {
                pressed.stop_propagation();
                on_press.call(());
            },
            i { class: "w-chart-branch-sign", "aria-hidden": "true" }
        }
    }
}

/// A chart drawn beside another as one more axis across: the heads of the names its bands
/// stand under, its bands' own heads, and its cells with their marks, each at the rows its
/// name has in the other chart.
struct Beside {
    /// Each head: its place, whether it is in the chart's first column, the rule after it, and
    /// the name.
    overs: Vec<(String, &'static str, Rule, Band)>,
    heads: Vec<(String, &'static str, Rule, Band)>,
    cells: Vec<BesideCell>,
}

/// A cell of a chart drawn beside: its place, whether it is in the chart's first column,
/// whether another chart stands against it, the rules after it down and across, and its marks.
struct BesideCell {
    place: String,
    nth: &'static str,
    is_joined: bool,
    down: Rule,
    across: Rule,
    marks: Vec<Mark>,
}

/// One chart. `on_open` is told the band or mark that was pressed.
#[component]
pub fn Chart(
    model: ChartModel,
    on_open: EventHandler<String>,
    /// Told the branch of a tree that is to open or close.
    #[props(default)]
    on_branch: EventHandler<String>,
    /// The bands and marks the view is fixed at.
    #[props(default)]
    open: Vec<String>,
    /// The marks whose own tables are opened and that the view is not fixed at.
    #[props(default)]
    unfolded_marks: Vec<String>,
    /// When this chart was unfolded in place from a parent mark (`+id`), carries
    /// `(parent_mark_id, cumulative_slice_written)`.
    #[props(default)]
    opened_head: Option<(String, String)>,
    /// Compact layout for sibling leaf charts expanding simultaneously side-by-side.
    #[props(default)]
    compact: bool,
    /// Charts of the same things down, each with names of its own across: drawn beside this
    /// one as further axes, at the rows of the names they share with it.
    #[props(default)]
    beside: Vec<ChartModel>,
) -> Element {
    let touches = use_touches();
    let press = move |id: String| {
        touches.call(Touch::Press);
        on_open.call(id);
    };
    let branch = move |id: String| {
        touches.call(Touch::Press);
        on_branch.call(id);
    };

    let x_axis_kind = model.x.kind();
    let y_axis_kind = model.y.kind();
    let display_title = model.display_title();
    let distinct_title = model.distinct_title().map(str::to_owned);
    let (y_axis_name, x_axis_name) = model.axis_names();
    let real_zero_pct = match &model.x {
        Axis::Real(axis) => axis.zero_pct().filter(|&z| z > 0.0 && z < 100.0),
        Axis::Bands { .. } => None,
    };
    let x_bands = model.x.bands().to_vec();
    let y_bands = model.y.bands().to_vec();
    let (x_kind, x_tracks, columns) = match &model.x {
        Axis::Bands { bands, .. } if bands.is_empty() => ("band", 0, String::new()),
        Axis::Bands {
            kind: AxisKind::Time | AxisKind::Space,
            bands,
            ..
        } => (
            "band",
            bands.len(),
            format!("repeat({}, minmax(var(--w-chart-step), 1fr))", bands.len()),
        ),
        Axis::Bands {
            kind: AxisKind::Concept,
            bands,
            ..
        } => (
            "band",
            bands.len(),
            format!(
                "repeat({}, minmax(var(--w-chart-step), max-content))",
                bands.len()
            ),
        ),
        Axis::Real(_) => (
            "real",
            1,
            if compact {
                "minmax(140px, 1fr)".to_owned()
            } else {
                "minmax(280px, 340px)".to_owned()
            },
        ),
    };
    let (y_kind, y_tracks) = match &model.y {
        Axis::Bands { bands, .. } => ("band", bands.len()),
        Axis::Real(_) => ("real", 1),
    };
    // The plot is a table: the heads of the names bands stand under, then the bands' own, then
    // the cells. Each is put at its place by row and column, a head over all the bands it is
    // the name over.
    let (mut x_labels, x_overs) = overs(&x_bands);
    let (mut y_labels, y_overs) = overs(&y_bands);
    // The steps of each tree at which some name is a branch: a name at such a step that is
    // none leaves the mark's room empty.
    let branch_steps = |bands: &[Band], overs: &[Over]| -> Vec<usize> {
        bands
            .iter()
            .filter(|band| band.closes)
            .map(|band| band.under.len())
            .chain(
                overs
                    .iter()
                    .filter(|over| over.name.closes)
                    .map(|over| over.level),
            )
            .collect()
    };
    let x_branches = branch_steps(&x_bands, &x_overs);
    let y_branches = branch_steps(&y_bands, &y_overs);
    let x_rules = rules_after(&x_bands);
    let y_rules = rules_after(&y_bands);
    let rule_after = |rules: &[Rule], at: usize| rules.get(at).copied().flatten();
    x_labels.pop();
    y_labels.pop();
    let beside: Vec<ChartModel> = beside
        .into_iter()
        .filter(|chart| !chart.x.bands().is_empty())
        .collect();
    let steps_of = |chart: &ChartModel| {
        let bands = chart.x.bands();
        1 + bands.iter().map(|band| band.under.len()).max().unwrap_or(0)
    };
    let is_joined = !beside.is_empty();
    let x_spine_label = match &model.x {
        Axis::Real(real) => real.name.clone(),
        Axis::Bands { .. } => x_axis_name,
    };
    let x_band_repeats_spine = matches!(
        &model.x,
        Axis::Bands { bands, .. }
            if bands.len() == 1
                && bands[0].under.is_empty()
                && !bands[0].closes
                && !x_spine_label.is_empty()
                && bands[0].value.as_deref().map(str::trim) == Some(x_spine_label.trim())
    );
    let has_x_spine =
        x_tracks > 0 && (is_joined || (!x_band_repeats_spine && !x_spine_label.is_empty()));
    let has_y_spine = y_tracks > 0 && !y_axis_name.is_empty();
    let x_spine_rows = usize::from(has_x_spine);
    let y_spine_cols = usize::from(has_y_spine);
    let top = x_spine_rows + 1;
    let left = y_spine_cols + 1;
    let own_rows = x_labels.len() + 1;
    let tree_rows = beside.iter().map(steps_of).fold(own_rows, usize::max);
    let head_rows = x_spine_rows + tree_rows;
    let y_depth = y_labels.len() + 1;
    let head_columns = y_spine_cols + y_depth;
    let (first_row, first_column) = (head_rows + 1, head_columns + 1);
    let corner_place = format!("grid-row: 1 / {first_row}; grid-column: 1 / {first_column};");
    let x_spine_place = format!("grid-row: 1; grid-column: {first_column} / span {x_tracks};");
    let y_spine_place = format!("grid-column: 1; grid-row: {first_row} / span {y_tracks};");
    let y_spine_vertical = if has_cjk(&y_axis_name) {
        "upright"
    } else {
        "rotated"
    };
    let head_col_template = if has_y_spine {
        format!("28px repeat({y_depth}, max-content)")
    } else {
        format!("repeat({y_depth}, max-content)")
    };
    let row_across = |step: usize| top + step;
    let x_over_heads: Vec<(String, Rule, Band)> = x_overs
        .into_iter()
        .map(|over| {
            (
                format!(
                    "grid-row: {} / {}; grid-column: {} / span {};",
                    row_across(over.level),
                    top + over.level + 1,
                    first_column + over.start,
                    over.len
                ),
                rule_after(&x_rules, over.start + over.len - 1),
                over.name,
            )
        })
        .collect();
    let y_over_heads: Vec<(String, Rule, Band)> = y_overs
        .into_iter()
        .map(|over| {
            (
                format!(
                    "grid-column: {}; grid-row: {} / span {};",
                    left + over.level,
                    first_row + over.start,
                    over.len
                ),
                rule_after(&y_rules, over.start + over.len - 1),
                over.name,
            )
        })
        .collect();
    // A band's own name begins after the names it stands under and ends at the plot.
    let x_place = |at: usize| {
        let under = x_bands.get(at).map_or(0, |band| band.under.len());
        format!(
            "grid-column: {}; grid-row: {} / {first_row};",
            first_column + at,
            row_across(under)
        )
    };
    let x_places: Vec<String> = (0..x_tracks).map(x_place).collect();
    let y_place = |row: usize| {
        let under = y_bands.get(row).map_or(0, |band| band.under.len());
        format!(
            "grid-row: {}; grid-column: {} / {first_column};",
            first_row + row,
            left + under
        )
    };
    let y_places: Vec<String> = (0..y_tracks).map(y_place).collect();
    let cell_place = move |row: usize, column: usize| {
        format!(
            "grid-row: {}; grid-column: {};",
            first_row + row,
            first_column + column
        )
    };
    let figure_place =
        move |row: usize| format!("grid-row: {}; grid-column: -2 / -1;", first_row + row);
    // The bands the points whose panels are open stand in: their names are the points'
    // coordinates, and are marked where they are written, on the axes.
    let asked: Vec<&Mark> = model
        .marks
        .iter()
        .filter(|mark| open.contains(&mark.id) || unfolded_marks.contains(&mark.id))
        .collect();
    let band_of = |place: Place| match place {
        Place::Band(at) => Some(at),
        Place::At(_) | Place::Span(..) => None,
    };
    let at_x: Vec<usize> = asked.iter().filter_map(|mark| band_of(mark.x)).collect();
    let at_y: Vec<usize> = asked.iter().filter_map(|mark| band_of(mark.y)).collect();
    // Their places on the amount across, in the amount's own figures: written on that axis.
    let at_amounts: Vec<(String, String)> = asked
        .iter()
        .filter_map(|mark| Some((along(mark.x, "left", "width"), mark.amount.clone()?)))
        .collect();
    // A column after the plot for what the bands' marks amount to, where any band says it.
    let has_figures = y_bands.iter().any(|band| band.figure.is_some());
    let figures = if has_figures { " max-content" } else { "" };
    // The axes beside: each against the chart before it, its kinds a column each. A name of
    // its down axis stands at every row that is the name's own or under it in this chart.
    let rows_of = |id: &str| {
        let mut rows = y_bands
            .iter()
            .enumerate()
            .filter(|(_, band)| band.id == id || band.under.iter().any(|over| over.id == id))
            .map(|(row, _)| row);
        let start = rows.next()?;
        Some((start, 1 + rows.count()))
    };
    let mut beside_columns = String::new();
    let mut next_column = first_column + x_tracks;
    let mut besides: Vec<Beside> = Vec::new();
    // Secondary tables standing beside this chart announce their axis over their own columns.
    struct TableTitle {
        place: String,
        nth: &'static str,
        title: String,
        y_kind: AxisKind,
        x_kind: Option<AxisKind>,
    }
    let mut titles: Vec<TableTitle> = Vec::new();
    for (nth_chart, chart) in beside.iter().enumerate() {
        let kinds = chart.x.bands();
        let from = next_column;
        next_column = from + kinds.len();
        let is_followed = nth_chart + 1 < beside.len();
        beside_columns.push_str(&format!(" repeat({}, max-content)", kinds.len()));
        let nth = |at: usize| if at == 0 { "first" } else { "next" };
        // A shorter tree stands at the bottom of the heads, its outermost names reaching up
        // to the top.
        let spare = tree_rows - steps_of(chart);
        let row_of = |step: usize| if step == 0 { top } else { top + spare + step };
        let kind_rules = rules_after(kinds);
        let over_heads = overs(kinds)
            .1
            .into_iter()
            .map(|over| {
                (
                    format!(
                        "grid-row: {} / {}; grid-column: {} / span {};",
                        row_of(over.level),
                        top + spare + over.level + 1,
                        from + over.start,
                        over.len
                    ),
                    nth(over.start),
                    rule_after(&kind_rules, over.start + over.len - 1),
                    over.name,
                )
            })
            .collect();
        let heads = kinds
            .iter()
            .cloned()
            .enumerate()
            .map(|(at, kind)| {
                (
                    format!(
                        "grid-row: {} / {first_row}; grid-column: {};",
                        row_of(kind.under.len()),
                        from + at
                    ),
                    nth(at),
                    rule_after(&kind_rules, at),
                    kind,
                )
            })
            .collect();
        let mut cells = Vec::new();
        for (row, name) in chart.y.bands().iter().enumerate() {
            let Some((start, len)) = rows_of(&name.id) else {
                continue;
            };
            for at in 0..kinds.len() {
                let marks = chart
                    .marks
                    .iter()
                    .filter(|mark| track(mark.x) == at && track(mark.y) == row)
                    .cloned()
                    .collect();
                cells.push(BesideCell {
                    place: format!(
                        "grid-row: {} / span {len}; grid-column: {};",
                        first_row + start,
                        from + at
                    ),
                    nth: nth(at),
                    is_joined: is_followed && at + 1 == kinds.len(),
                    down: rule_after(&y_rules, start + len - 1),
                    across: rule_after(&kind_rules, at),
                    marks,
                });
            }
        }
        titles.push(TableTitle {
            place: format!("grid-row: 1; grid-column: {from} / span {};", kinds.len()),
            nth: "first",
            title: if chart.title.is_empty() {
                chart
                    .x
                    .inferred_name()
                    .unwrap_or_else(|| chart.display_title())
            } else {
                chart.title.clone()
            },
            y_kind: chart.x.kind(),
            x_kind: None,
        });
        besides.push(Beside {
            overs: over_heads,
            heads,
            cells,
        });
    }

    let parent_mark_id = opened_head.as_ref().map(|(pid, _)| pid.as_str());

    rsx! {
               section {
                   class: "w-chart",
                   "aria-label": "{display_title}",
                   "data-chart": "{model.id}",
                   "data-x": x_kind,
                   "data-x-kind": "{x_axis_kind.as_slug()}",
                   "data-y-kind": "{y_axis_kind.as_slug()}",
                   "data-parent-mark": parent_mark_id,
                   "data-unfolded-child": parent_mark_id.is_some().then_some("true"),
                   "data-compact": compact.then_some("true"),
                   if let Some(caption) = distinct_title {
                       div {
                           class: "w-chart-caption",
                           title: "{caption}",
                           "{caption}"
                       }
                   }
                   div {
                       class: "w-chart-plot",
                       role: "table",
                       "aria-label": "{display_title}",
                       style: "grid-template-columns: {head_col_template} {columns}{beside_columns}{figures};",
                       if has_figures {
                           div { style: "grid-column: -2 / -1; grid-row: 1 / span {head_rows};" }
                       }
                       div {
                           class: "w-chart-corner",
                           style: "{corner_place}",
                           "aria-hidden": "true",
                       }
                       if has_x_spine {
                           div {
                               class: "w-chart-x-spine",
                               style: "{x_spine_place}",
                               "data-kind": x_kind,
                               "data-axis-kind": "{x_axis_kind.as_slug()}",
                               "data-joined": is_joined.then_some("true"),
                               if !x_spine_label.is_empty() {
                                   span { class: "w-chart-spine-label",
                                       AxisGlyph { kind: x_axis_kind }
                                       span { "{x_spine_label}" }
                                   }
                               }
                           }
                       }
                       if has_y_spine {
                           div {
                               class: "w-chart-y-spine",
                               style: "{y_spine_place}",
                               "data-axis-kind": "{y_axis_kind.as_slug()}",
                               "data-vertical": y_spine_vertical,
                               span { class: "w-chart-spine-label",
                                   AxisGlyph { kind: y_axis_kind }
                                   span { "{y_axis_name}" }
                               }
                           }
                       }
                       for (way, heads) in [("down", y_over_heads), ("across", x_over_heads)] {
                           for (place, rule, name) in heads {
                               div {
                                   key: "{place}",
                                   class: "w-chart-over",
                                   "data-of": way,
                                   "data-rule-down": if way == "down" { rule } else { None },
                                   "data-rule-across": if way == "across" { rule } else { None },
                                   style: "{place}",
                                   // A name with its branch drawn under it is open.
                                   if name.closes {
                                       Branch {
                                           id: name.id.clone(),
                                           name: name.value.clone().unwrap_or_default(),
                                           is_open: true,
                                           on_press: {
                                               let id = name.id.clone();
                                               move |()| branch(id.clone())
                                           },
                                       }
                                   }
                                   BandName {
                                       is_open: open.contains(&name.id),
                                       on_press: {
                                           let id = name.id.clone();
                                           move |()| press(id.clone())
                                       },
                                       band: name.clone(),
                                   }
                               }
                           }
                       }
                       match &model.x {
                           Axis::Bands { bands, .. } => rsx! {
                               for (at, band) in bands.iter().cloned().enumerate() {
                                   div {
                                       key: "{band.id}",
                                       class: "w-chart-x",
                                       role: "columnheader",
                                       style: x_places.get(at).cloned(),
                                       "data-kind": "band",
                                       "data-axis-kind": "{x_axis_kind.as_slug()}",
                                       "data-rule-across": rule_after(&x_rules, at),
                                       "data-current": band.is_current.then_some("true"),
                                       "data-at": (at_x.contains(&at) || unfolded_marks.contains(&band.id)).then_some("true"),
                                       if x_band_repeats_spine {
                                           AxisGlyph { kind: x_axis_kind }
                                       }
                                       if band.closes {
                                           Branch {
                                               id: band.id.clone(),
                                               name: band.value.clone().unwrap_or_default(),
                                               is_open: false,
                                               on_press: {
                                                   let id = band.id.clone();
                                                   move |()| branch(id.clone())
                                               },
                                           }
                                       } else if x_branches.contains(&band.under.len()) {
                                           i { class: "w-chart-branch-gap", "aria-hidden": "true" }
                                       }
                                       BandName {
        is_open: open.contains(&band.id) || unfolded_marks.contains(&band.id),
                                           on_press: {
                                               let id = band.id.clone();
                                               move |()| press(id.clone())
                                           },
                                           band: band.clone(),
                                       }
                                   }
                               }
                           },
                           Axis::Real(axis) => rsx! {
                               div {
                                   class: "w-chart-x",
                                   role: "columnheader",
                                   style: x_places.first().cloned(),
                                   "data-kind": "real",
                                   "data-axis-kind": "{axis.kind.as_slug()}",
                                   "data-signed": axis.is_signed.then_some("true"),
                                   "data-joined": is_joined.then_some("true"),
                                   if !has_x_spine && !axis.name.is_empty() {
                                       div { class: "w-chart-real-head",
                                           span { class: "w-axis-real-head",
                                               AxisGlyph { kind: axis.kind }
                                               span { class: "w-label", "{axis.name}" }
                                           }
                                       }
                                   }
                                   if !axis.ticks.is_empty() {
                                       span { class: "w-chart-ticks",
                                           for (at, name) in axis.ticks.iter().cloned() {
                                               span {
                                                   class: "w-chart-tick",
                                                   style: "left: {at:.4}%;",
                                                   "data-edge": if at <= 0.0 {
                                                       Some("start")
                                                   } else if at >= 100.0 {
                                                       Some("end")
                                                   } else {
                                                       None
                                                   },
                                                   "data-zero": (name.trim() == "0").then_some("true"),
                                                   "{name}"
                                               }
                                           }
                                       }
                                   }
                                   for (place, amount) in at_amounts {
                                       span { class: "w-chart-at-amount", style: "{place}",
                                           span { class: "w-chart-amount w-value", "{amount}" }
                                       }
                                   }
                               }
                           },
                       }
                       for row in 0..y_tracks {
                           if let Some(band) = y_bands.get(row).cloned() {
                                   div {
                                       class: "w-chart-y",
                                       role: "rowheader",
                                       style: y_places.get(row).cloned(),
                                       "data-kind": "band",
                                       "data-axis-kind": "{y_axis_kind.as_slug()}",
                                       "data-rule-down": rule_after(&y_rules, row),
                                       "data-at": (at_y.contains(&row) || unfolded_marks.contains(&band.id)).then_some("true"),
                                       if band.closes {
                                           Branch {
                                               id: band.id.clone(),
                                               name: band.value.clone().unwrap_or_default(),
                                               is_open: false,
                                               on_press: {
                                                   let id = band.id.clone();
                                                   move |()| branch(id.clone())
                                               },
                                           }
                                       } else if y_branches.contains(&band.under.len()) {
                                           i { class: "w-chart-branch-gap", "aria-hidden": "true" }
                                       }
                                       BandName {
        is_open: open.contains(&band.id) || unfolded_marks.contains(&band.id),
                                           on_press: {
                                               let id = band.id.clone();
                                               move |()| press(id.clone())
                                           },
                                           band: band.clone(),
                                       }
                                   }
                           } else if let Axis::Real(axis) = &model.y {
                               div {
                                   class: "w-chart-y",
                                   role: "rowheader",
                                   style: y_places.get(row).cloned(),
                                   "data-kind": "real",
                                   "data-axis-kind": "{axis.kind.as_slug()}",
                                   span { class: "w-axis-real-head",
                                       AxisGlyph { kind: axis.kind }
                                       span { class: "w-label", "{axis.name}" }
                                   }
                               }
                           }
                           for column in 0..x_tracks {
                               div {
                                   class: "w-chart-cell",
                                   role: "cell",
                                   style: cell_place(row, column),
                                   "data-x": x_kind,
                                   "data-y": y_kind,
                                   "data-rule-down": rule_after(&y_rules, row),
                                   "data-rule-across": rule_after(&x_rules, column),
                                   "data-joined": (is_joined && column + 1 == x_tracks).then_some("true"),
                                   if x_kind == "real" {
                                       if let Some(zero) = real_zero_pct {
                                           i {
                                               class: "w-chart-zero-line",
                                               style: "left: {zero:.4}%;",
                                               "aria-hidden": "true",
                                           }
                                       }
                                   }
                                   for mark in model
                                       .marks
                                       .iter()
                                       .filter(|mark| track(mark.x) == column && track(mark.y) == row)
                                       .cloned()
                                   {
                                       MarkAt {
                                           key: "{mark.id}",
                                           is_open: open.contains(&mark.id),
                                           is_unfolded: open.contains(&mark.id) || unfolded_marks.contains(&mark.id),
                                           row_head: y_bands.get(row).and_then(|b| b.value.clone().map(|v| (b.label.clone(), v))),
                                           on_press: {
                                               let id = mark.id.clone();
                                               move |()| press(id.clone())
                                           },
                                           on_branch: {
                                               let id = mark.id.clone();
                                               move |()| branch(id.clone())
                                           },
                                           mark,
                                       }
                                   }
                               }
                           }
                           if has_figures {
                               div {
                                   class: "w-chart-figure",
                                   style: figure_place(row),
                                   "data-rule-down": rule_after(&y_rules, row),
                                   if let Some(band) = y_bands.get(row) {
                                       if let Some(figure) = &band.figure {
                                           span { class: "w-value", "data-tone": band.tone.as_slug(), "{figure}" }
                                       }
                                   }
                               }
                           }
                       }
                       for TableTitle { place, nth, title, y_kind: yk, x_kind: xk } in titles {
                           div {
                               key: "{place}",
                               class: "w-chart-table-title",
                               style: "{place}",
                               "data-beside": (nth == "first").then_some(nth),
                               "data-corner": (nth == "corner").then_some("true"),
                               AxisTitle { title, y_kind: yk, x_kind: xk }
                           }
                       }
                       for axis in besides {
                           for (place, nth, rule, name) in axis.overs {
                               div {
                                   key: "{place}",
                                   class: "w-chart-over",
                                   style: "{place}",
                                   "data-of": "across",
                                   "data-beside": nth,
                                   "data-rule-across": rule,
    BandName {
                                       is_open: open.contains(&name.id),
                                       on_press: {
                                           let id = name.id.clone();
                                           move |()| press(id.clone())
                                       },
                                       band: name.clone(),
                                   }
                               }
                           }
                           for (place, nth, rule, kind) in axis.heads {
                               div {
                                   key: "{kind.id}",
                                   class: "w-chart-x",
                                   role: "columnheader",
                                   style: "{place}",
                                   "data-kind": "band",
                                   "data-beside": nth,
                                   "data-rule-across": rule,
    BandName {
                                       is_open: open.contains(&kind.id),
                                       on_press: {
                                           let id = kind.id.clone();
                                           move |()| press(id.clone())
                                       },
                                       band: kind.clone(),
                                   }
                               }
                           }
                           for cell in axis.cells {
                               div {
                                   class: "w-chart-cell",
                                   role: "cell",
                                   style: "{cell.place}",
                                   "data-x": "band",
                                   "data-y": "band",
                                   "data-beside": cell.nth,
                                   "data-rule-down": cell.down,
                                   "data-rule-across": cell.across,
                                   "data-joined": cell.is_joined.then_some("true"),
                                   for mark in cell.marks {
                                       MarkAt {
                                           key: "{mark.id}",
                                           is_open: open.contains(&mark.id),
                                           is_unfolded: open.contains(&mark.id) || unfolded_marks.contains(&mark.id),
                                           on_press: {
                                               let id = mark.id.clone();
                                               move |()| press(id.clone())
                                           },
                                           on_branch: {
                                               let id = mark.id.clone();
                                               move |()| branch(id.clone())
                                           },
                                           mark,
                                       }
                                   }
                               }
                           }
                       }
                   }
               }
           }
}

/// A space's charts as they are drawn: each with the charts after it that have names across
/// and, down, only names of its own down axis. Those are the same things on one more axis, so
/// they are drawn beside it at its rows and not as charts of their own.
#[must_use]
pub fn drawn_together(charts: Vec<ChartModel>) -> Vec<(ChartModel, Vec<ChartModel>)> {
    let shares_down = |main: &ChartModel, chart: &ChartModel| {
        let down = chart.y.bands();
        let of_main = |name: &Band| {
            main.y
                .bands()
                .iter()
                .any(|band| band.id == name.id || band.under.iter().any(|over| over.id == name.id))
        };
        matches!(chart.x, Axis::Bands { .. })
            && ((main.y.bands().is_empty() && down.is_empty())
                || (!down.is_empty() && down.iter().all(of_main)))
    };
    let mut drawn: Vec<(ChartModel, Vec<ChartModel>)> = Vec::new();
    for chart in charts {
        match drawn.last_mut() {
            Some((main, beside)) if shares_down(main, &chart) => beside.push(chart),
            _ => drawn.push((chart, Vec::new())),
        }
    }
    drawn
}

/// A space as it is drawn.
struct DrawnSpace {
    id: String,
    nothing_of: Option<Nothing>,
    /// Each chart with the charts drawn beside it.
    charts: Vec<(ChartModel, Vec<ChartModel>)>,
    /// It has more than one table, beside its chart or under it: it takes the desk's width.
    is_wide: bool,
}

/// One thing that is fixed: its equation, the equations that follow from it, and under them
/// what else the thing states.
#[component]
fn FixedLine(fixed: FixedModel, on_release: EventHandler<String>) -> Element {
    let touches = use_touches();
    let FixedModel {
        id,
        written,
        follows,
        lacks,
        states,
        note,
        ..
    } = fixed;
    // What follows from it: each an equation, its value `∅` where there is none of the thing.
    let follows: Vec<(String, Option<String>)> = follows
        .into_iter()
        .map(|(name, value)| (name, Some(value)))
        .chain(lacks.into_iter().map(|name| (name, None)))
        .collect();
    rsx! {
        div {
            class: "w-fixed-line",
            role: "group",
            "data-fixed": "{id}",
            "data-shown-on-press": "true",
            div { class: "w-fixed-says",
                button {
                    class: "w-fixed-at",
                    r#type: "button",
                    "data-press": "{id}",
                    "aria-label": "Clear {written}",
                    onclick: move |_| {
                        touches.call(Touch::Press);
                        on_release.call(id.clone());
                    },
                    span { "{written}" }
                    span { class: "w-fixed-release", "aria-hidden": "true", "\u{00d7}" }
                }
                for (at, (name, value)) in follows.into_iter().enumerate() {
                    span { key: "{name}", class: "w-fixed-unit",
                        span { class: "w-sign",
                            if at == 0 { "\u{21D2}" } else { "\u{2227}" }
                        }
                        if let Some(value) = value {
                            span { class: "w-fixed-follows", "{name} = {value}" }
                        } else {
                            span { class: "w-fixed-follows", "{name} =" }
                            span { class: "w-sign", "\u{2205}" }
                        }
                    }
                }
            }
            if !states.is_empty() || !note.is_empty() {
                SaidList { said: states.into_iter().chain(note).collect::<Vec<_>>() }
            }
        }
    }
}

/// The view's spaces with what is fixed in them. Pressing a band or a mark fixes the view at
/// it; pressing it again, or its line among what is fixed, releases it. `open` names what is
/// fixed or expanded (`+id`) when first drawn. `title`, if supplied, renders only a plain
/// universe heading above the spaces grid with zero chrome boxes or badges.
#[component]
pub fn Spaces(
    spaces: Vec<SpaceModel>,
    #[props(default)] open: Vec<String>,
    #[props(default)] title: Option<String>,
) -> Element {
    let (first_opened, first_fixed): (Vec<String>, Vec<String>) =
        open.into_iter().partition(|id| id.starts_with('+'));
    let mut pressed = use_signal(|| first_fixed);
    let mut opened = use_signal(|| {
        first_opened
            .iter()
            .map(|id| id.trim_start_matches('+').to_owned())
            .collect::<Vec<_>>()
    });
    let flip = |among: &mut Vec<String>, id: String| match among.iter().position(|one| *one == id) {
        Some(at) => {
            among.remove(at);
        }
        None => among.push(id),
    };
    let toggle = use_callback(move |id: String| flip(&mut pressed.write(), id));
    let branch = use_callback(move |id: String| {
        let mut list = opened.write();
        if list.contains(&id) {
            let prefix = format!("{id}/");
            list.retain(|one| *one != id && !one.starts_with(&prefix));
        } else {
            list.push(id);
        }
    });
    let view = spaces_view(&spaces, &pressed(), &opened());
    let open: Vec<String> = view.fixed.iter().map(|fixed| fixed.id.clone()).collect();
    let unfolded = view.unfolded.clone();
    let unfolded_heads = view.unfolded_heads;
    let head_of = |chart_id: &str| -> Option<(String, String)> {
        unfolded_heads
            .iter()
            .find(|(cid, ..)| cid == chart_id)
            .map(|(_, pid, written)| (pid.clone(), written.clone()))
    };
    let kept_whole = |id: &str| {
        spaces
            .iter()
            .any(|space| space.id == id && space.is_kept_whole)
    };
    let (whole, rest): (Vec<SpaceView>, Vec<SpaceView>) = view
        .spaces
        .into_iter()
        .partition(|space| kept_whole(&space.id));
    let to_drawn = |space: SpaceView| {
        let charts = drawn_together(space.charts);
        DrawnSpace {
            id: space.id,
            nothing_of: space.nothing_of,
            is_wide: charts.len() > 1 || charts.iter().any(|(_, beside)| !beside.is_empty()),
            charts,
        }
    };
    type DrawnChart = (ChartModel, Vec<ChartModel>);
    struct ZoomGroup {
        parent_id: Option<String>,
        is_multi: bool,
        items: Vec<DrawnChart>,
    }
    let group_by_parent = |charts: Vec<DrawnChart>| -> Vec<ZoomGroup> {
        let mut groups: Vec<ZoomGroup> = Vec::new();
        for item in charts {
            let parent = head_of(&item.0.id).map(|(pid, _)| pid);
            match (groups.last_mut(), parent) {
                (Some(prev), Some(pid)) if prev.parent_id.as_deref() == Some(pid.as_str()) => {
                    prev.items.push(item);
                    prev.is_multi = prev.items.len() > 1;
                }
                (_, parent_id) => {
                    groups.push(ZoomGroup {
                        parent_id,
                        is_multi: false,
                        items: vec![item],
                    });
                }
            }
        }
        groups
    };
    let whole: Vec<DrawnSpace> = whole.into_iter().map(to_drawn).collect();
    let rest: Vec<DrawnSpace> = rest.into_iter().map(to_drawn).collect();
    let under_way = use_under_way();
    rsx! {
        div {
            class: "w-spaces",
            "data-under-way": under_way,
            "aria-busy": under_way,
            if let Some(title) = title {
                h1 { class: "w-universe-title", "{title}" }
            }
            for space in whole {
                section {
                    key: "{space.id}",
                    class: "w-space",
                    "data-space": "{space.id}",
                    "data-kept-whole": "true",
                    "data-wide": space.is_wide.then_some("true"),
                    for (group_idx, ZoomGroup { parent_id, is_multi, items }) in group_by_parent(space.charts).into_iter().enumerate() {
                        if let Some(pid) = parent_id {
                            div {
                                key: "zoom-{group_idx}-{pid}",
                                class: "w-zoom-row",
                                "data-parent-mark": "{pid}",
                                "data-multi": is_multi.then_some("true"),
                                for (chart, beside) in items {
                                    Chart {
                                        key: "{chart.id}",
                                        opened_head: head_of(&chart.id),
                                        compact: is_multi,
                                        model: chart,
                                        beside,
                                        open: open.clone(),
                                        unfolded_marks: unfolded.clone(),
                                        on_open: move |id| toggle.call(id),
                                        on_branch: move |id| branch.call(id),
                                    }
                                }
                            }
                        } else {
                            for (chart, beside) in items {
                                Chart {
                                    key: "{chart.id}",
                                    opened_head: head_of(&chart.id),
                                    model: chart,
                                    beside,
                                    open: open.clone(),
                                    unfolded_marks: unfolded.clone(),
                                    on_open: move |id| toggle.call(id),
                                    on_branch: move |id| branch.call(id),
                                }
                            }
                        }
                    }
                }
            }
            if !view.fixed.is_empty() {
                section { class: "w-fixed", "aria-label": "Fixed",
                    for fixed in view.fixed {
                        FixedLine {
                            key: "{fixed.id}",
                            fixed,
                            on_release: move |id| toggle.call(id),
                        }
                    }
                }
            }
            for space in rest {
                section {
                    key: "{space.id}",
                    class: "w-space",
                    "data-space": "{space.id}",
                    "data-wide": space.is_wide.then_some("true"),
                    // Why the space is empty, in the notation of what is fixed.
                    match space.nothing_of {
                        Some(Nothing::None { fixed, name }) => rsx! {
                            p { class: "w-fixed-unit", role: "note",
                                span { class: "w-fixed-follows", "{fixed}" }
                                span { class: "w-sign", "\u{21D2}" }
                                span { class: "w-fixed-follows", "{name} =" }
                                span { class: "w-sign", "\u{2205}" }
                            }
                        },
                        Some(Nothing::Other { name, fixed, here }) => rsx! {
                            p { class: "w-fixed-unit", role: "note",
                                span { class: "w-fixed-follows", "{name} = {fixed}" }
                                span { class: "w-sign", "\u{2260}" }
                                span { class: "w-fixed-follows", "{here}" }
                            }
                        },
                        None => rsx! {},
                    }
                    for (group_idx, ZoomGroup { parent_id, is_multi, items }) in group_by_parent(space.charts).into_iter().enumerate() {
                        if let Some(pid) = parent_id {
                            div {
                                key: "zoom-{group_idx}-{pid}",
                                class: "w-zoom-row",
                                "data-parent-mark": "{pid}",
                                "data-multi": is_multi.then_some("true"),
                                for (chart, beside) in items {
                                    Chart {
                                        key: "{chart.id}",
                                        opened_head: head_of(&chart.id),
                                        compact: is_multi,
                                        model: chart,
                                        beside,
                                        open: open.clone(),
                                        unfolded_marks: unfolded.clone(),
                                        on_open: move |id| toggle.call(id),
                                        on_branch: move |id| branch.call(id),
                                    }
                                }
                            }
                        } else {
                            for (chart, beside) in items {
                                Chart {
                                    key: "{chart.id}",
                                    opened_head: head_of(&chart.id),
                                    model: chart,
                                    beside,
                                    open: open.clone(),
                                    unfolded_marks: unfolded.clone(),
                                    on_open: move |id| toggle.call(id),
                                    on_branch: move |id| branch.call(id),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn band(label: &str, value: &str, under: &[(&str, &str)]) -> Band {
        Band {
            id: value.to_owned(),
            label: Some(label.to_owned()),
            value: Some(value.to_owned()),
            under: under
                .iter()
                .map(|(label, value)| band(label, value, &[]))
                .collect(),
            ..Band::default()
        }
    }

    /// The chart by itself, with nothing listening to a press.
    #[component]
    fn Alone(
        model: ChartModel,
        #[props(default)] beside: Vec<ChartModel>,
        #[props(default)] unfolded_marks: Vec<String>,
        #[props(default)] compact: bool,
    ) -> Element {
        rsx! {
            Chart { model, beside, unfolded_marks, compact, on_open: move |_: String| {} }
        }
    }

    fn mark(id: &str, x: usize, y: usize) -> Mark {
        Mark::at(id, Place::Band(x), Place::Band(y))
    }

    fn chart(id: &str, x: Vec<Band>, y: Vec<Band>, marks: Vec<Mark>) -> ChartModel {
        ChartModel {
            id: id.to_owned(),
            title: id.to_owned(),
            x: Axis::concept(x),
            y: Axis::concept(y),
            marks,
        }
    }

    /// A chart of the same things down is one more axis across for them: it is drawn against
    /// the chart it is beside, one line between them, its own tree of heads over its kinds, and a thing's cell stands at every row the thing
    /// has in the chart it is beside: its own, or all of those under it. A chart of other
    /// things is a chart of its own.
    #[test]
    fn a_chart_of_the_same_things_down_is_drawn_beside_as_one_more_axis() {
        let main = chart(
            "main",
            vec![band("Across", "a", &[])],
            vec![
                band("Inner", "d", &[("Outer", "r")]),
                band("Inner", "e", &[("Outer", "r")]),
                band("Outer", "f", &[]),
            ],
            Vec::new(),
        );
        let kinds = chart(
            "Kind",
            vec![
                band("Kind", "k1", &[("Of", "p")]),
                band("Kind", "k2", &[("Of", "p")]),
            ],
            vec![band("Outer", "r", &[]), band("Outer", "f", &[])],
            vec![mark("r-is", 1, 0), mark("f-is", 0, 1)],
        );
        let other = chart(
            "other",
            vec![band("Kind", "k3", &[])],
            vec![band("Outer", "z", &[])],
            Vec::new(),
        );
        let together = drawn_together(vec![main.clone(), kinds.clone(), other.clone()]);
        assert_eq!(
            together,
            vec![(main.clone(), vec![kinds.clone()]), (other, Vec::new())]
        );

        let html = dioxus_ssr::render_element(rsx! {
            Alone { model: main, beside: vec![kinds] }
        });
        assert_eq!(html.matches("<section class=\"w-chart\"").count(), 1);
        let cell = |place: &str| {
            let Some((_, after)) = html.split_once(&format!("style=\"{place}\"")) else {
                panic!("nothing is put at {place}: {html}");
            };
            after.split("</div>").next().unwrap_or_default().to_owned()
        };
        // Col 1 is the Y-axis spine (28px), cols 2..4 are the 2 Y hierarchy levels, col 4 is the
        // main chart's X column, and cols 5..7 are the joined beside chart's columns.
        // Row 1 holds each chart's X-axis spine over its own columns, with a quiet corner at 1..4.
        assert!(cell("grid-row: 1; grid-column: 4 / span 1;").contains(">Across<"));
        assert!(cell("grid-column: 1; grid-row: 4 / span 3;").contains(">Inner<"));
        assert!(cell("grid-row: 1; grid-column: 5 / span 2;").contains(">Kind<"));
        assert_eq!(html.matches("class=\"w-chart-title\"").count(), 1);
        assert!(cell("grid-row: 2 / 3; grid-column: 5 / span 2;").contains(">p<"));
        assert!(cell("grid-row: 3 / 4; grid-column: 5;").contains(">k1<"));
        assert!(cell("grid-row: 3 / 4; grid-column: 6;").contains(">k2<"));
        // r is over d and e: its cells stand at both rows, and its mark at the kind it has.
        assert!(!cell("grid-row: 4 / span 2; grid-column: 5;").contains("w-chart-mark"));
        assert!(cell("grid-row: 4 / span 2; grid-column: 6;").contains("w-chart-mark"));
        assert!(cell("grid-row: 6 / span 1; grid-column: 5;").contains("w-chart-mark"));
        assert!(!cell("grid-row: 6 / span 1; grid-column: 6;").contains("w-chart-mark"));
        // The one line between two charts is the later one's: the chart before, whose last
        // column this is, draws none there (on its X-spine and 3 row cells).
        assert_eq!(html.matches("data-joined=\"true\"").count(), 4, "{html}");
        assert!(
            CHART_CSS.contains(".w-chart-cell[data-x][data-joined=\"true\"] {\n  border-right: 0;")
        );
        // The rule under e, where r ends and f begins, is a step heavier, and it runs on
        // through the chart beside: e's own name, r's, e's cell and r's two cells beside.
        assert_eq!(html.matches("data-rule-down=\"2\"").count(), 5, "{html}");
        assert!(!html.contains("data-rule-across"));
    }

    /// A mark with a table of its own folded under it has the mark of a branch before it, and
    /// a mark with none has not. The branch says whether the table is drawn.
    #[test]
    fn a_mark_with_a_table_of_its_own_has_a_branch_that_opens_it() {
        let own = chart(
            "own",
            vec![band("Across", "k", &[])],
            vec![band("Down", "g", &[])],
            Vec::new(),
        );
        let mut with_table = mark("with", 0, 0);
        with_table.fold = vec![own];
        let model = chart(
            "main",
            vec![band("Across", "a", &[]), band("Across", "b", &[])],
            vec![band("Down", "d", &[])],
            vec![with_table, mark("without", 1, 0)],
        );
        let closed = dioxus_ssr::render_element(rsx! { Alone { model: model.clone() } });
        assert_eq!(closed.matches("class=\"w-chart-branch\"").count(), 1);
        assert_eq!(closed.matches("data-branch=\"true\"").count(), 1);
        assert!(
            closed.contains("class=\"w-chart-branch\" type=\"button\" aria-expanded=\"false\"")
        );
        let opened = dioxus_ssr::render_element(rsx! {
            Alone { model, unfolded_marks: vec!["with".to_owned()] }
        });
        assert!(opened.contains("class=\"w-chart-branch\" type=\"button\" aria-expanded=\"true\""));
        // Only marks with folded sub-charts (`!mark.fold.is_empty()`) are pressable; terminal
        // marks render as static indicators (`w-chart-hold`).
        assert!(closed.contains("data-opens=\"with\""));
        assert!(
            closed.contains("data-press=\"with\"")
                && !closed.contains("data-press=\"without\"")
                && closed.contains("class=\"w-chart-hold\"")
        );
    }

    /// A table places its X-axis spine directly over the X columns and its Y-axis spine directly
    /// beside the Y rows (`Chart(X, Y)^T = Chart(Y, X)`), leaving a clean quiet 90-degree
    /// crosshair in the top-left corner with zero diagonal slash or prose header bar.
    #[test]
    fn a_table_says_what_it_is_in_its_corner() {
        let model = chart(
            "Down \u{d7} Across",
            vec![band("Across", "a", &[]), band("Across", "b", &[])],
            vec![band("Down", "d", &[]), band("Down", "e", &[])],
            Vec::new(),
        );
        let html = dioxus_ssr::render_element(rsx! { Alone { model } });
        assert!(
            html.contains(
                "class=\"w-chart-corner\" style=\"grid-row: 1 / 3; grid-column: 1 / 3;\""
            ),
            "{html}"
        );
        assert!(
            html.contains(
                "class=\"w-chart-x-spine\" style=\"grid-row: 1; grid-column: 3 / span 2;\""
            ),
            "{html}"
        );
        assert!(
            html.contains(
                "class=\"w-chart-y-spine\" style=\"grid-column: 1; grid-row: 3 / span 2;\""
            ),
            "{html}"
        );
        assert!(html.contains(">Across<"), "{html}");
        assert!(html.contains(">Down<"), "{html}");
        assert!(html.contains("data-vertical=\"rotated\""), "{html}");
        assert!(!html.contains("w-chart-origin"), "{html}");
        assert!(!html.contains("class=\"w-label\""), "{html}");
        assert!(!html.contains("w-chart-head"), "{html}");
        assert!(!html.contains("data-rule-"), "{html}");
        assert!(!CHART_CSS.contains("linear-gradient"));
    }

    /// A name that bands stand under is their parent in a tree: it is drawn once, a step out
    /// from the axis, over all the bands under it and over no other. X and Y trees are exact
    /// 90-degree transposes: X-spine in row 1 over X columns, Y-spine in col 1 beside Y rows,
    /// quiet 90-degree corner intersection, and heavier rules where branches part further out.
    #[test]
    fn a_name_bands_stand_under_is_drawn_once_over_all_of_them_on_either_axis() {
        let model = ChartModel {
            id: "tree".to_owned(),
            title: String::new(),
            x: Axis::concept(vec![
                band("Inner across", "a", &[("Outer across", "p")]),
                band("Inner across", "b", &[("Outer across", "p")]),
                band("Inner across", "c", &[("Outer across", "q")]),
            ])
            .with_name("Across"),
            y: Axis::concept(vec![
                band("Inner down", "d", &[("Outer down", "r")]),
                band("Inner down", "e", &[("Outer down", "r")]),
                band("Inner down", "f", &[]),
            ])
            .with_name("Down"),
            marks: Vec::new(),
        };
        let html = dioxus_ssr::render_element(rsx! { Alone { model } });

        assert!(html.contains("grid-template-columns: 28px repeat(2, max-content)"));
        assert_eq!(html.matches("class=\"w-chart-over\"").count(), 3);
        let drawn = |place: &str, text: &str| {
            let Some((_, after)) = html.split_once(&format!("style=\"{place}\"")) else {
                panic!("nothing is put at {place}: {html}");
            };
            let cell = after.split("</div>").next().unwrap_or_default();
            assert!(cell.contains(text), "{place} holds {cell}, not {text}");
        };
        // X-spine in row 1 over X cols (4..7); Y-spine in col 1 beside Y rows (4..7).
        drawn("grid-row: 1; grid-column: 4 / span 3;", ">Across<");
        drawn("grid-column: 1; grid-row: 4 / span 3;", ">Down<");
        // Across: p over a and b, q over c, each band's own name in the row under them.
        drawn("grid-row: 2 / 3; grid-column: 4 / span 2;", ">p<");
        drawn("grid-row: 2 / 3; grid-column: 6 / span 1;", ">q<");
        drawn("grid-column: 4; grid-row: 3 / 4;", ">a<");
        // Down: r beside d and e; f, under no name, begins at col 2 (right of Y-spine).
        drawn("grid-column: 2; grid-row: 4 / span 2;", ">r<");
        drawn("grid-row: 4; grid-column: 3 / 4;", ">d<");
        drawn("grid-row: 6; grid-column: 2 / 4;", ">f<");
        // Quiet corner intersection: zero orphaned depth labels on either axis.
        assert!(!html.contains("Outer across") && !html.contains("Inner across"));
        assert!(!html.contains("Outer down") && !html.contains("Inner down"));
        // b parts from c, and e from f, at the outer step: the rule after each is a step
        // heavier, on the band's own name, on the name it stands under, and on its cells.
        assert_eq!(html.matches("data-rule-across=\"2\"").count(), 5, "{html}");
        assert_eq!(html.matches("data-rule-down=\"2\"").count(), 5, "{html}");
        assert!(!html.contains("data-rule-down=\"3\"") && !html.contains("data-rule-across=\"3\""));
    }

    /// The rule after a name is of the step at which it parts from the next: three steps make
    /// three weights, a branch that is closed counts the step it would open, and the rule
    /// after the last name is the lightest.
    #[test]
    fn the_rule_after_a_name_is_as_heavy_as_the_step_it_parts_at_is_far_out() {
        let mut closed = band("Middle", "n", &[("Outer", "q")]);
        closed.closes = true;
        let bands = vec![
            band("Inner", "a", &[("Outer", "p"), ("Middle", "m")]),
            band("Inner", "b", &[("Outer", "p"), ("Middle", "m")]),
            band("Middle", "c", &[("Outer", "p")]),
            closed.clone(),
        ];
        assert_eq!(rules_after(&bands), vec![None, Some("2"), Some("3"), None]);
        // With every branch closed the weights are what they are with one open.
        let all_closed = vec![band("Middle", "c", &[("Outer", "p")]), closed];
        assert_eq!(rules_after(&all_closed), vec![Some("3"), None]);
        let flat = vec![band("Name", "x", &[]), band("Name", "y", &[])];
        assert_eq!(rules_after(&flat), vec![None, None]);
    }

    #[test]
    fn simultaneous_unfolded_children_are_grouped_in_multi_zoom_row() {
        let meter = |id: &str| {
            let mut m = chart(
                id,
                vec![band("Col", id, &[])],
                vec![band("Metric", id, &[])],
                vec![mark(&format!("{id}:m"), 0, 0)],
            );
            m.x = Axis::Real(quadrat_core::RealAxis {
                kind: AxisKind::Concept,
                name: id.to_owned(),
                ticks: vec![(0.0, "0".to_owned()), (100.0, "30".to_owned())],
                is_signed: false,
            });
            m.marks[0].x = Place::Span(0.0, 23.0);
            m
        };

        let mut probe = mark("m-probe", 0, 0);
        probe.fold = vec![meter("Alpha"), meter("Beta"), meter("Gamma")];

        let parent = chart(
            "Parent",
            vec![band("Col", "probe", &[])],
            vec![band("Row", "item", &[])],
            vec![probe],
        );

        let spaces = vec![SpaceModel {
            id: "s".to_owned(),
            of: Vec::new(),
            charts: vec![parent],
            is_kept_whole: false,
        }];
        let html = dioxus_ssr::render_element(rsx! {
            Spaces {
                spaces,
                open: vec!["+m-probe".to_owned()],
            }
        });
        assert!(html.contains("class=\"w-zoom-row\""), "{html}");
        assert!(html.contains("data-parent-mark=\"m-probe\""), "{html}");
        assert!(html.contains("data-multi=\"true\""), "{html}");
        assert_eq!(html.matches("data-unfolded-child=\"true\"").count(), 3);
        assert_eq!(html.matches("data-compact=\"true\"").count(), 3);
    }

    #[test]
    fn chart_exposes_aria_table_semantics_and_section_label() {
        let model = chart(
            "Metrics \u{d7} Region",
            vec![band("Region", "us", &[])],
            vec![band("Metric", "rev", &[])],
            vec![mark("m1", 0, 0)],
        );
        let html = dioxus_ssr::render_element(rsx! { Alone { model } });
        assert!(
            html.contains("class=\"w-chart\" aria-label=\"Metrics \u{d7} Region\""),
            "{html}"
        );
        assert!(
            html.contains("class=\"w-chart-plot\" role=\"table\""),
            "{html}"
        );
        assert!(
            html.contains("class=\"w-chart-x\" role=\"columnheader\""),
            "{html}"
        );
        assert!(
            html.contains("class=\"w-chart-y\" role=\"rowheader\""),
            "{html}"
        );
        assert!(
            html.contains("class=\"w-chart-cell\" role=\"cell\""),
            "{html}"
        );
    }

    #[test]
    fn peek_leaf_omits_button_role_and_tabindex_without_interactive_peek_host() {
        let mut leaf = mark("leaf", 0, 0);
        leaf.card.push(("Detail".to_owned(), "42".to_owned()));
        let model = chart(
            "Peekable",
            vec![band("Col", "c1", &[])],
            vec![band("Row", "r1", &[])],
            vec![leaf],
        );
        let static_html = dioxus_ssr::render_element(rsx! { Alone { model } });
        assert!(
            static_html.contains("data-peek-leaf=\"true\""),
            "{static_html}"
        );
        assert!(
            !static_html.contains("role=\"button\"") && !static_html.contains("tabindex=\"0\""),
            "static/desktop render must not emit dead button tab stops: {static_html}"
        );
    }

    #[test]
    fn peek_leaf_emits_button_role_and_tabindex_when_interactive_peek_enabled() {
        #[component]
        fn HostedPeek() -> Element {
            use_context_provider(|| InteractivePeek(true));
            let mut leaf = mark("leaf", 0, 0);
            leaf.card.push(("Detail".to_owned(), "42".to_owned()));
            let model = chart(
                "Peekable",
                vec![band("Col", "c1", &[])],
                vec![band("Row", "r1", &[])],
                vec![leaf],
            );
            rsx! { Alone { model } }
        }
        let mut dom = VirtualDom::new(HostedPeek);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("data-peek-leaf=\"true\""), "{html}");
        assert!(html.contains("role=\"button\""), "{html}");
        assert!(html.contains("tabindex=\"0\""), "{html}");
    }

    #[test]
    fn triadic_axis_glyphs_folding_and_parameterized_outputs_render_uniformly() {
        use quadrat_core::{Quantity, RecordedInstant, Tone};

        let y2026 = Band::branch("2026", "Year", "2026");
        let building = Band::branch("hq", "Building", "HQ");
        let inst = RecordedInstant::from_nanos(1_796_126_710 * 1_000_000_000);
        let qty = Quantity::new("84.95").with_unit("m\u{b2}");

        let model = ChartModel {
            id: "triadic".to_owned(),
            title: "Locus \u{d7} Calendar".to_owned(),
            x: Axis::time(vec![
                Band::default().with_id("2026-12").with_under(vec![y2026]),
            ]),
            y: Axis::space(vec![
                Band::default().with_id("hq-lab").with_under(vec![building]),
            ]),
            marks: vec![
                Mark::at("m-badge", Place::Band(0), Place::Band(0))
                    .with_output(Output::Badge)
                    .with_tone(Tone::Warn)
                    .with_text("Review"),
                Mark::at("m-scalar", Place::Band(0), Place::Band(0)).with_quantity(&qty),
                Mark::at("m-time", Place::Band(0), Place::Band(0))
                    .with_instant(&inst, inst.epoch_secs + 120),
            ],
        };
        let spaces = vec![SpaceModel {
            id: "main".to_owned(),
            of: Vec::new(),
            is_kept_whole: true,
            charts: vec![model],
        }];
        let html = dioxus_ssr::render_element(rsx! {
            Spaces {
                title: Some("universe".to_owned()),
                spaces,
                open: vec!["+hq".to_owned()],
            }
        });
        assert!(
            html.contains("<h1 class=\"w-universe-title\">universe</h1>"),
            "{html}"
        );
        assert!(html.contains("data-axis-kind=\"time\""), "{html}");
        assert!(html.contains("data-axis-kind=\"space\""), "{html}");
        assert!(html.contains("data-opens=\"2026\""), "{html}");
        assert!(html.contains("data-opens=\"hq\""), "{html}");
        assert!(html.contains("data-output=\"badge\""), "{html}");
        assert!(html.contains("data-output=\"scalar\""), "{html}");
        assert!(html.contains("data-output=\"temporal\""), "{html}");
        assert!(html.contains("2 min ago"), "{html}");
        assert!(html.contains("84.95 m\u{b2}"), "{html}");
    }

    #[test]
    fn real_axis_renders_graduated_scale_ruler_and_zero_origin_hairline() {
        use quadrat_core::{BarScale, Line, figures_with_kinds};

        let Some(scale) = BarScale::spanning([-50.0, 150.0]) else {
            panic!("scale should span [-50, 150]");
        };
        let mut model = figures_with_kinds(
            "measure",
            "Net Delta",
            AxisKind::Concept,
            AxisKind::Concept,
            "USD",
            vec![
                Line::new("Alpha", "+150").bar(Some(scale.bar(0.0, 150.0)), Shape::Filled, "net"),
                Line::new("Beta", "-50").bar(Some(scale.bar(-50.0, 0.0)), Shape::Hollow, "net"),
            ],
        );
        model.y = model.y.with_name("Sleeve");
        if let Axis::Real(real) = &mut model.x {
            real.is_signed = scale.is_signed();
            real.ticks = scale.ticks("-50", "+150");
        }
        let html = dioxus_ssr::render_element(rsx! { Alone { model } });
        assert!(
            html.contains("<div class=\"w-chart-caption\" title=\"Net Delta\">Net Delta</div>"),
            "{html}"
        );
        assert!(html.contains("class=\"w-chart-x-spine\""), "{html}");
        assert!(html.contains("class=\"w-chart-y-spine\""), "{html}");
        assert!(
            html.contains(">Sleeve<")
                && html.contains(">USD<")
                && !html.contains("Net Delta \u{b7} USD"),
            "{html}"
        );
        assert!(html.contains("data-edge=\"start\""), "{html}");
        assert!(html.contains("data-zero=\"true\""), "{html}");
        assert!(html.contains("data-edge=\"end\""), "{html}");
        assert_eq!(html.matches("class=\"w-chart-zero-line\"").count(), 2);
        assert!(html.contains("left: 25.0000%;"), "{html}");
    }

    #[test]
    fn cjk_y_spine_renders_upright_and_duplicate_single_x_band_collapses_spine() {
        let model = ChartModel {
            id: "ko-flat".to_owned(),
            title: String::new(),
            x: Axis::concept(vec![band("상태", "상태", &[])]).with_name("상태"),
            y: Axis::space(vec![band("호실", "101호", &[])]).with_name("공간·계정"),
            marks: Vec::new(),
        };
        let html = dioxus_ssr::render_element(rsx! { Alone { model } });
        assert!(html.contains("data-vertical=\"upright\""), "{html}");
        assert!(html.contains(">공간·계정<"), "{html}");
        assert!(
            !html.contains("class=\"w-chart-x-spine\""),
            "single band repeating X-axis name should not render a duplicate spine row: {html}"
        );
        assert_eq!(html.matches(">상태<").count(), 1, "{html}");
        assert!(!html.contains("class=\"w-chart-caption\""), "{html}");
    }

    #[test]
    fn cell_local_fold_label_and_semantic_bands_caption_keep_spines_pure() {
        let nested = ChartModel {
            id: "nested".to_owned(),
            title: String::new(),
            x: Axis::concept(vec![band("Check", "Q4", &[])]).with_name("Check"),
            y: Axis::concept(vec![band("Gate", "Risk", &[])]).with_name("Gate"),
            marks: Vec::new(),
        };
        let mut textless_fold = mark("m-fold", 0, 0);
        textless_fold.fold = vec![nested.clone()];
        let mut paired_fold = mark("m-paired", 1, 0).with_text("+1.42%");
        paired_fold.fold = vec![nested];

        let named_bands = ChartModel {
            id: "named".to_owned(),
            title: "Portfolio Matrix".to_owned(),
            x: Axis::time(vec![band("Month", "Nov", &[]), band("Month", "Dec", &[])])
                .with_name("Calendar"),
            y: Axis::space(vec![band("Node", "alpha", &[])]).with_name("Locus"),
            marks: vec![textless_fold, paired_fold],
        };
        let html = dioxus_ssr::render_element(rsx! {
            Alone { model: named_bands, unfolded_marks: vec!["m-fold".to_owned()] }
        });

        assert!(
            html.contains(
                "<div class=\"w-chart-caption\" title=\"Portfolio Matrix\">Portfolio Matrix</div>"
            ),
            "{html}"
        );
        // Caption sits above `.w-chart-plot` and never leaks into `.w-chart-corner` or X-spine.
        assert!(
            html.find("class=\"w-chart-caption\"") < html.find("class=\"w-chart-plot\""),
            "{html}"
        );
        assert!(!html.contains("w-chart-codomain"), "{html}");
        assert!(
            html.contains("class=\"w-chart-corner\" style=\"grid-row: 1 / 3; grid-column: 1 / 3;\" aria-hidden=\"true\"></div>"),
            "corner must stay completely empty: {html}"
        );
        assert!(
            html.contains("<span class=\"w-chart-fold-label\" title=\"Gate \u{d7} Check\">Gate \u{d7} Check</span>"),
            "textless foldable mark must show cell-local nested chart identity: {html}"
        );
        assert!(
            html.contains(
                "<span class=\"w-chart-fold-label\" data-paired=\"true\" title=\"Gate \u{d7} Check\">Gate \u{d7} Check</span>"
            ),
            "texted foldable mark must pair primary text with nested chart identity: {html}"
        );

        // Plain Y x X product title renders no caption above `.w-chart-plot`.
        let product_titled = ChartModel {
            id: "plain".to_owned(),
            title: "Locus \u{d7} Calendar".to_owned(),
            x: Axis::time(vec![band("Month", "Dec", &[])]).with_name("Calendar"),
            y: Axis::space(vec![band("Node", "alpha", &[])]).with_name("Locus"),
            marks: Vec::new(),
        };
        let plain_html = dioxus_ssr::render_element(rsx! { Alone { model: product_titled } });
        assert!(
            !plain_html.contains("class=\"w-chart-caption\""),
            "{plain_html}"
        );
    }

    #[test]
    fn compact_track_sizing_is_driven_by_axis_and_axis_kind() {
        let time_chart = ChartModel {
            id: "time".to_owned(),
            title: String::new(),
            x: Axis::time(vec![band("M", "Nov", &[]), band("M", "Dec", &[])]).with_name("Time"),
            y: Axis::space(vec![band("S", "A", &[])]).with_name("Space"),
            marks: Vec::new(),
        };
        let space_chart = ChartModel {
            id: "space".to_owned(),
            title: String::new(),
            x: Axis::space(vec![band("S", "East", &[]), band("S", "West", &[])]).with_name("Zone"),
            y: Axis::concept(vec![band("C", "X", &[])]).with_name("Item"),
            marks: Vec::new(),
        };
        let concept_chart = ChartModel {
            id: "concept".to_owned(),
            title: String::new(),
            x: Axis::concept(vec![band("C", "State", &[]), band("C", "Note", &[])])
                .with_name("Field"),
            y: Axis::concept(vec![band("R", "r1", &[])]).with_name("Row"),
            marks: Vec::new(),
        };
        let real_chart = ChartModel {
            id: "real".to_owned(),
            title: "Delta".to_owned(),
            x: Axis::Real(quadrat_core::RealAxis {
                kind: AxisKind::Concept,
                name: "USD".to_owned(),
                ticks: vec![(0.0, "0".to_owned()), (100.0, "100".to_owned())],
                is_signed: false,
            }),
            y: Axis::concept(vec![band("R", "r1", &[])]).with_name("Row"),
            marks: Vec::new(),
        };

        let time_html = dioxus_ssr::render_element(rsx! { Alone { model: time_chart } });
        let space_html = dioxus_ssr::render_element(rsx! { Alone { model: space_chart } });
        let concept_html = dioxus_ssr::render_element(rsx! { Alone { model: concept_chart } });
        let real_html = dioxus_ssr::render_element(rsx! { Alone { model: real_chart.clone() } });
        let compact_real_html = dioxus_ssr::render_element(rsx! {
            Alone { model: real_chart, compact: true }
        });

        assert!(
            time_html.contains("repeat(2, minmax(var(--w-chart-step), 1fr))"),
            "{time_html}"
        );
        assert!(
            space_html.contains("repeat(2, minmax(var(--w-chart-step), 1fr))"),
            "{space_html}"
        );
        assert!(
            concept_html.contains("repeat(2, minmax(var(--w-chart-step), max-content))"),
            "{concept_html}"
        );
        assert!(real_html.contains("minmax(280px, 340px)"), "{real_html}");
        assert!(
            compact_real_html.contains("minmax(140px, 1fr)"),
            "{compact_real_html}"
        );

        assert!(CHART_CSS.contains("--w-chart-step: 76px;"));
        assert!(CHART_CSS.contains("justify-self: start;"));
        assert!(CHART_CSS.contains("align-items: flex-start;"));
        assert!(CHART_CSS.contains("max-width: 240px;"));
        assert!(!CHART_CSS.contains("min(max-content"));
        assert!(
            !CHART_CSS.contains(".w-chart-cell[data-x=\"band\"] {\n  width: 0;"),
            "band cells must contribute intrinsic width inside fit-content grids"
        );
        let unfolded_css = CHART_CSS
            .split(".w-chart[data-unfolded-child=\"true\"] {")
            .nth(1)
            .and_then(|s| s.split('}').next())
            .unwrap_or_default();
        assert!(
            unfolded_css.contains("background: var(--w-hud-reticle-bg);")
                && unfolded_css.contains("background-origin: border-box;")
                && unfolded_css.contains("border: 1px solid var(--w-border);"),
            "unfolded child charts must reuse the recursive .w-space corner reticle frame: {unfolded_css}"
        );
    }
}
