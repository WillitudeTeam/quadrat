//! Domain-agnostic models for 2-axis charts, triadic dimensions (`Time`, `Space`, `Concept`),
//! hierarchical axis folding, continuous real/time slicing, unfolded prose/code text blocks,
//! spaces, bar scales, deterministic text outlines, and UTC clock formatters.
//!
//! Every type and function here is strictly pure and deterministic (no filesystem, network,
//! wall-clock I/O, or non-deterministic hashing) and carries zero domain vocabulary.
//!
//! ## Core Building Blocks
//!
//! - **2-Axis Dimensional Models ([`chart`])**: [`ChartModel`], [`Axis`],
//!   [`AxisKind`] (`Time`, `Space`, `Concept`), [`Band`], [`RealAxis`], [`RealDomain`],
//!   [`Place`], [`Mark`], [`Output`] (`State`, `Scalar`, `Meter`, `Badge`, `Temporal`),
//!   [`Shape`], [`Tone`], [`TextKind`], [`TextBlock`], [`Line`], [`Naming`], [`Said`], plus
//!   table helpers [`figures`], [`figures_with_kinds`], [`named`], [`product`], [`product_of`],
//!   and [`said`].
//! - **Space Narrowing, Folding & Continuous Slicing ([`space`])**: [`SpaceModel`],
//!   [`SpaceView`], [`SpacesView`], [`FixedModel`], [`Nothing`], [`UnfoldedHead`],
//!   [`UnfoldedBlock`], [`RealSlice`], [`AxisSlice`], [`spaces_view`],
//!   [`spaces_view_with_slices`], and [`select_spaces`].
//! - **Scales & Formatted Quantities ([`scale`])**: [`BarScale`], [`LineBar`], [`Quantity`],
//!   and [`SignedDirection`].
//! - **Deterministic Text Outlines ([`text`])**: [`chart_text`] and [`text_of`].
//! - **UTC Instant, Duration & Age Formatting ([`clock`])**: [`RecordedInstant`], [`TimeSpec`],
//!   [`SECS_PER_DAY`], [`format_age`], [`format_duration_ms`], [`format_epoch_ms_iso8601`],
//!   [`format_epoch_ms_tick`], [`format_iso8601_utc`], [`format_nanos_utc`], and
//!   [`parse_iso8601_utc_secs`].

pub mod chart;
pub mod clock;
pub mod scale;
pub mod space;
pub mod text;

pub use chart::{
    Axis, AxisKind, Band, ChartModel, Line, Mark, Naming, Output, Place, RealAxis, RealDomain,
    Said, Shape, TextBlock, TextKind, Tone, figures, figures_with_kinds, named, product,
    product_of, said,
};
pub use clock::{
    RecordedInstant, SECS_PER_DAY, TimeSpec, format_age, format_duration_ms,
    format_epoch_ms_iso8601, format_epoch_ms_tick, format_iso8601_utc, format_nanos_utc,
    parse_iso8601_utc_secs,
};
pub use scale::{BarScale, LineBar, Quantity, SignedDirection};
pub use space::{
    AxisSlice, FixedModel, Nothing, RealSlice, SpaceModel, SpaceView, SpacesView, UnfoldedBlock,
    UnfoldedHead, select_spaces, spaces_view, spaces_view_with_slices,
};
pub use text::{chart_text, text_of};
