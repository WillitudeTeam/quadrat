//! Domain-agnostic models for 2-axis charts, spaces, scales, status notices, text outlines,
//! and UTC ages.
//!
//! Every type and function here is pure data and carries no domain vocabulary.

pub mod chart;
pub mod clock;
pub mod scale;
pub mod space;
pub mod status;
pub mod text;

pub use chart::{
    Axis, Band, ChartModel, Line, Mark, Naming, Place, RealAxis, Said, Shape, Tone, figures, named,
    product, product_of, said,
};
pub use clock::{
    RecordedInstant, SECS_PER_DAY, TimeSpec, format_age, format_iso8601_utc, format_nanos_utc,
    parse_iso8601_utc_secs,
};
pub use scale::{BarScale, LineBar, Quantity, SignedDirection};
pub use space::{
    FixedModel, Nothing, SpaceModel, SpaceView, SpacesView, UnfoldedHead, select_spaces,
    spaces_view,
};
pub use status::{DataCompleteness, NoticeModel, Staleness, VerdictTone};
pub use text::{chart_text, text_of};
