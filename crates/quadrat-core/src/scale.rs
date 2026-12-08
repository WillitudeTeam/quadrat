//! Common bar scales and formatted quantities for tables of figures.
//!
//! Every bar in one statement or table is placed on one shared scale, so equal figures end at
//! the same position and any difference appears as a visible gap.

use serde::{Deserialize, Serialize};

/// The sign of a signed amount. It picks a bar's geometry, never a hue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SignedDirection {
    Positive,
    Negative,
    #[default]
    Flat,
    Unobserved,
}

impl SignedDirection {
    #[must_use]
    pub const fn as_slug(self) -> &'static str {
        match self {
            Self::Positive => "positive",
            Self::Negative => "negative",
            Self::Flat => "flat",
            Self::Unobserved => "unobserved",
        }
    }
}

/// A formatted numeric figure preserving exact source representation alongside an optional unit
/// and sign direction. Display components never compute arithmetic on [`Quantity`]; consumers
/// format exact domain values before constructing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quantity {
    pub formatted: String,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub direction: SignedDirection,
    #[serde(default)]
    pub raw_decimal: Option<String>,
}

impl Quantity {
    #[must_use]
    pub fn new(formatted: impl Into<String>) -> Self {
        Self {
            formatted: formatted.into(),
            unit: None,
            direction: SignedDirection::Flat,
            raw_decimal: None,
        }
    }

    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    #[must_use]
    pub const fn with_direction(mut self, direction: SignedDirection) -> Self {
        self.direction = direction;
        self
    }

    #[must_use]
    pub fn with_raw_decimal(mut self, raw: impl Into<String>) -> Self {
        self.raw_decimal = Some(raw.into());
        self
    }

    /// Returns the display string, appending `unit` when present and not already included.
    #[must_use]
    pub fn display_text(&self) -> String {
        match &self.unit {
            Some(unit) if !unit.is_empty() && !self.formatted.contains(unit.as_str()) => {
                format!("{} {unit}", self.formatted)
            }
            _ => self.formatted.clone(),
        }
    }
}

/// Where a line's bar lies on a table's common scale, in percent of the scale's width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineBar {
    pub start_pct: f64,
    pub end_pct: f64,
}

/// One scale for all the bars of a table: from the smallest of zero and every figure on it
/// to the largest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarScale {
    lo: f64,
    hi: f64,
}

impl BarScale {
    /// The scale spanning zero and `points`; `None` when there is nothing but zero to draw.
    #[must_use]
    pub fn spanning(points: impl IntoIterator<Item = f64>) -> Option<Self> {
        let (lo, hi) = points
            .into_iter()
            .filter(|point| point.is_finite())
            .fold((0.0_f64, 0.0_f64), |(lo, hi), point| {
                (lo.min(point), hi.max(point))
            });
        (hi - lo > 0.0).then_some(Self { lo, hi })
    }

    #[must_use]
    pub const fn lo(self) -> f64 {
        self.lo
    }

    #[must_use]
    pub const fn hi(self) -> f64 {
        self.hi
    }

    #[must_use]
    pub fn pct(self, value: f64) -> f64 {
        ((value - self.lo) / (self.hi - self.lo) * 100.0).clamp(0.0, 100.0)
    }

    /// The exact percent position of `0.0` along this scale.
    #[must_use]
    pub fn zero_pct(self) -> f64 {
        self.pct(0.0)
    }

    /// True when the scale spans both negative and positive values around `0.0`.
    #[must_use]
    pub const fn is_signed(self) -> bool {
        self.lo < 0.0 && self.hi > 0.0
    }

    /// Builds graduated scale ticks (`min`, optional interior `0`, `max`) aligned to this scale.
    #[must_use]
    pub fn ticks(
        self,
        lo_label: impl Into<String>,
        hi_label: impl Into<String>,
    ) -> Vec<(f64, String)> {
        let mut ticks = vec![(0.0, lo_label.into())];
        if self.is_signed() {
            ticks.push((self.zero_pct(), "0".to_owned()));
        }
        ticks.push((100.0, hi_label.into()));
        ticks
    }

    /// The bar between two figures, whichever is the larger.
    #[must_use]
    pub fn bar(self, from: f64, to: f64) -> LineBar {
        LineBar {
            start_pct: self.pct(from.min(to)),
            end_pct: self.pct(from.max(to)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spanning_requires_non_zero_extent_and_ignores_non_finite_values() {
        assert_eq!(BarScale::spanning([]), None);
        assert_eq!(BarScale::spanning([0.0, f64::NAN, f64::INFINITY]), None);

        let Some(scale) = BarScale::spanning([100.0, -50.0, f64::NEG_INFINITY]) else {
            panic!("scale should span [-50, 100]");
        };
        assert_eq!(scale.lo(), -50.0);
        assert_eq!(scale.hi(), 100.0);
        assert!(scale.is_signed());
        assert!((scale.zero_pct() - (100.0 / 3.0)).abs() < 1e-9);
        let ticks = scale.ticks("-50", "+100");
        assert_eq!(ticks.len(), 3);
        assert_eq!(ticks[0].1, "-50");
        assert_eq!(ticks[1].1, "0");
        assert_eq!(ticks[2].1, "+100");
        assert!((scale.pct(-50.0) - 0.0).abs() < 1e-9);
        assert!((scale.pct(0.0) - (100.0 / 3.0)).abs() < 1e-9);
        assert!((scale.pct(100.0) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn bar_orders_endpoints_regardless_of_direction() {
        let Some(scale) = BarScale::spanning([200.0]) else {
            panic!("scale should span [0, 200]");
        };
        assert_eq!(
            scale.bar(0.0, 100.0),
            LineBar {
                start_pct: 0.0,
                end_pct: 50.0,
            }
        );
        assert_eq!(
            scale.bar(150.0, 50.0),
            LineBar {
                start_pct: 25.0,
                end_pct: 75.0,
            }
        );
    }

    #[test]
    fn signed_direction_slugs_are_stable() {
        assert_eq!(SignedDirection::Positive.as_slug(), "positive");
        assert_eq!(SignedDirection::Negative.as_slug(), "negative");
        assert_eq!(SignedDirection::Flat.as_slug(), "flat");
        assert_eq!(SignedDirection::Unobserved.as_slug(), "unobserved");
    }

    #[test]
    fn quantity_preserves_exact_formatted_text_and_optional_unit() {
        let area = Quantity::new("84.95")
            .with_unit("m\u{b2}")
            .with_direction(SignedDirection::Positive)
            .with_raw_decimal("84.95");
        assert_eq!(area.display_text(), "84.95 m\u{b2}");
        assert_eq!(area.raw_decimal.as_deref(), Some("84.95"));

        let krw = Quantity::new("\u{20a9}120,000,000")
            .with_unit("KRW")
            .with_raw_decimal("120000000");
        assert_eq!(krw.display_text(), "\u{20a9}120,000,000 KRW");

        let already_suffixed = Quantity::new("100 USD").with_unit("USD");
        assert_eq!(already_suffixed.display_text(), "100 USD");
    }
}
