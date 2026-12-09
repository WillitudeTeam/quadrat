//! Domain-agnostic models for 2-axis charts, triadic dimensions (`Time`, `Space`, `Concept`),
//! spaces, scales, text outlines, and UTC ages.
//!
//! Every type and function here is pure data and carries no domain vocabulary.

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
