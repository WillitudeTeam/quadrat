//! Domain-neutral status, completeness, staleness, and notice models.

use serde::{Deserialize, Serialize};

use crate::chart::Said;
use crate::clock::RecordedInstant;

/// How much attention a verdict or callout asks for. `Unknown` indicates no verdict was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VerdictTone {
    Pass,
    Warn,
    Fail,
    #[default]
    Unknown,
}

impl VerdictTone {
    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Warn => "warn",
            Self::Fail => "fail",
            Self::Unknown => "unknown",
        }
    }
}

/// Overall completeness of a fetched or assembled view payload.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DataCompleteness {
    #[default]
    Complete,
    Partial {
        notes: Vec<String>,
    },
    Unavailable {
        reason: String,
    },
}

impl DataCompleteness {
    #[must_use]
    pub const fn as_slug(&self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Partial { .. } => "partial",
            Self::Unavailable { .. } => "unavailable",
        }
    }

    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Complete => "Complete",
            Self::Partial { .. } => "Partial",
            Self::Unavailable { .. } => "Unavailable",
        }
    }

    #[must_use]
    pub const fn is_complete(&self) -> bool {
        matches!(self, Self::Complete)
    }

    /// Maps completeness to a [`VerdictTone`] for badges and callouts.
    #[must_use]
    pub const fn tone(&self) -> VerdictTone {
        match self {
            Self::Complete => VerdictTone::Pass,
            Self::Partial { .. } => VerdictTone::Warn,
            Self::Unavailable { .. } => VerdictTone::Fail,
        }
    }

    /// Human-readable explanation when data is partial or unavailable.
    #[must_use]
    pub fn summary_text(&self) -> Option<String> {
        match self {
            Self::Complete => None,
            Self::Partial { notes } => (!notes.is_empty()).then(|| notes.join("; ")),
            Self::Unavailable { reason } => (!reason.is_empty()).then(|| reason.clone()),
        }
    }
}

/// Describes why displayed data has not been refreshed since `last_read`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Staleness {
    pub last_read: RecordedInstant,
    #[serde(default)]
    pub age_when_drawn: Option<String>,
    pub reason: String,
}

/// Full-panel notice shown when a view has no primary data to display.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoticeModel {
    /// One-sentence summary of what is wrong or missing.
    pub headline: String,
    /// Upstream error message verbatim, when available.
    #[serde(default)]
    pub reason: Option<String>,
    /// Visual and ARIA severity of the notice.
    #[serde(default)]
    pub severity: VerdictTone,
    /// Optional explanatory paragraph guiding the reader on what to check next.
    #[serde(default)]
    pub explanation: Option<String>,
    /// Key-value detail fields (such as file paths or identifiers).
    #[serde(default)]
    pub details: Vec<Said>,
    /// Optional preformatted snippet (such as an example configuration block).
    #[serde(default)]
    pub code_block: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::said;

    #[test]
    fn completeness_slugs_tones_and_summaries_match_state() {
        assert_eq!(DataCompleteness::Complete.as_slug(), "complete");
        assert_eq!(DataCompleteness::Complete.tone(), VerdictTone::Pass);
        assert!(DataCompleteness::Complete.is_complete());
        assert_eq!(DataCompleteness::Complete.summary_text(), None);

        let partial = DataCompleteness::Partial {
            notes: vec!["source A timed out".to_owned(), "using cache".to_owned()],
        };
        assert_eq!(partial.as_slug(), "partial");
        assert_eq!(partial.label(), "Partial");
        assert_eq!(partial.tone(), VerdictTone::Warn);
        assert!(!partial.is_complete());
        assert_eq!(
            partial.summary_text().as_deref(),
            Some("source A timed out; using cache")
        );

        let unavailable = DataCompleteness::Unavailable {
            reason: "connection refused".to_owned(),
        };
        assert_eq!(unavailable.as_slug(), "unavailable");
        assert_eq!(unavailable.tone(), VerdictTone::Fail);
        assert_eq!(
            unavailable.summary_text().as_deref(),
            Some("connection refused")
        );
    }

    #[test]
    fn staleness_and_notice_round_trip_via_json() {
        let staleness = Staleness {
            last_read: RecordedInstant::from_nanos(1_796_126_710 * 1_000_000_000),
            age_when_drawn: Some("12 min ago".to_owned()),
            reason: "upstream timeout".to_owned(),
        };
        let Ok(raw) = serde_json::to_string(&staleness) else {
            panic!("staleness should serialize");
        };
        let Ok(back) = serde_json::from_str::<Staleness>(&raw) else {
            panic!("staleness should deserialize");
        };
        assert_eq!(back, staleness);

        let notice = NoticeModel {
            headline: "Data source unreadable.".to_owned(),
            reason: Some("permission denied".to_owned()),
            severity: VerdictTone::Fail,
            explanation: Some("Check the configured path.".to_owned()),
            details: vec![said("Path", "/tmp/data.toml")],
            code_block: Some("source = \"/tmp/data\"".to_owned()),
        };
        let Ok(raw) = serde_json::to_string(&notice) else {
            panic!("notice should serialize");
        };
        let Ok(back) = serde_json::from_str::<NoticeModel>(&raw) else {
            panic!("notice should deserialize");
        };
        assert_eq!(back, notice);
    }
}
