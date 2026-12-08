//! Domain-neutral verdict tone model.

use serde::{Deserialize, Serialize};

/// How much attention a verdict asks for. `Unknown` indicates no verdict was given.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdict_tone_slugs_and_json_round_trip() {
        for (tone, slug) in [
            (VerdictTone::Pass, "pass"),
            (VerdictTone::Warn, "warn"),
            (VerdictTone::Fail, "fail"),
            (VerdictTone::Unknown, "unknown"),
        ] {
            assert_eq!(tone.as_slug(), slug);
            let Ok(raw) = serde_json::to_string(&tone) else {
                panic!("verdict tone should serialize");
            };
            assert_eq!(raw, format!("\"{slug}\""));
            let Ok(back) = serde_json::from_str::<VerdictTone>(&raw) else {
                panic!("verdict tone should deserialize");
            };
            assert_eq!(back, tone);
        }
    }
}
