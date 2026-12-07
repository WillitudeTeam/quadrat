//! Domain-agnostic UI primitives shared by views built on `quadrat-ui`.

pub mod field;
pub mod frame;
pub mod notice;
pub mod section;
pub mod status;
pub mod verdict;

pub use field::{FIELD_CSS, Field, HostClock, InstantField};
pub use frame::{AppFrame, FRAME_CSS, PANEL_CSS};
pub use notice::{NOTICE_CSS, Notice};
pub use section::SECTION_CSS;
pub use status::{Callout, CompletenessBadge, CompletenessCallout, STATUS_CSS, StaleBanner};
pub use verdict::{VERDICT_CSS, Verdict, VerdictTone};
