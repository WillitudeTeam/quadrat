//! Instants, dates, and periods: formatting UTC timestamps (ISO 8601), parsing them, and expressing ages.

use serde::{Deserialize, Serialize};

pub const SECS_PER_DAY: u64 = 86_400;

/// Days from `1970-01-01` to a proleptic Gregorian date; `None` for a date before the epoch or
/// an impossible month or day.
fn days_from_civil(year: u64, month: u64, day: u64) -> Option<u64> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || year < 1970 {
        return None;
    }
    // March-based year, in 400-year eras of 146 097 days.
    let shifted_year = if month <= 2 { year - 1 } else { year };
    let era = shifted_year / 400;
    let year_of_era = shifted_year - era * 400;
    let month_index = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    (era * 146_097 + day_of_era).checked_sub(719_468)
}

/// The proleptic Gregorian date `days` after `1970-01-01`, as year, month and day.
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// Formats seconds since the Unix epoch in UTC: `YYYY-MM-DDTHH:MM:SSZ`.
#[must_use]
pub fn format_iso8601_utc(epoch_secs: u64) -> String {
    let (year, month, day) = civil_from_days(epoch_secs / SECS_PER_DAY);
    let in_day = epoch_secs % SECS_PER_DAY;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        in_day / 3_600,
        in_day % 3_600 / 60,
        in_day % 60
    )
}

/// Formats nanoseconds since the Unix epoch in UTC, including fractional seconds without
/// trailing zeros when non-zero.
#[must_use]
pub fn format_nanos_utc(epoch_nanos: u64) -> String {
    let written = format_iso8601_utc(epoch_nanos / 1_000_000_000);
    let part = epoch_nanos % 1_000_000_000;
    if part == 0 {
        return written;
    }
    let part = format!("{part:09}");
    format!(
        "{}.{}Z",
        written.trim_end_matches('Z'),
        part.trim_end_matches('0')
    )
}

/// Formats milliseconds since the Unix epoch as ISO 8601 UTC (`YYYY-MM-DDTHH:MM:SS[.mmm]Z`).
#[must_use]
pub fn format_epoch_ms_iso8601(epoch_ms: u64) -> String {
    let secs = epoch_ms / 1_000;
    let ms = epoch_ms % 1_000;
    let base = format_iso8601_utc(secs);
    if ms == 0 {
        base
    } else {
        format!("{}.{:03}Z", base.trim_end_matches('Z'), ms)
    }
}

/// Formats a UTC tick label for `epoch_ms` with precision adapted to the visible `span_ms`.
#[must_use]
pub fn format_epoch_ms_tick(epoch_ms: u64, span_ms: u64) -> String {
    if span_ms < 10_000 {
        let secs = epoch_ms / 1_000;
        let ms = epoch_ms % 1_000;
        let in_day = secs % SECS_PER_DAY;
        let hour = in_day / 3_600;
        let minute = (in_day % 3_600) / 60;
        let second = in_day % 60;
        return format!("{hour:02}:{minute:02}:{second:02}.{ms:03}");
    }
    let rounded_secs = epoch_ms.saturating_add(500) / 1_000;
    let (year, month, day) = civil_from_days(rounded_secs / SECS_PER_DAY);
    let in_day = rounded_secs % SECS_PER_DAY;
    let hour = in_day / 3_600;
    let minute = (in_day % 3_600) / 60;
    let second = in_day % 60;

    if span_ms < 300_000 || second != 0 {
        format!("{hour:02}:{minute:02}:{second:02}")
    } else if span_ms < SECS_PER_DAY * 1_000 {
        format!("{hour:02}:{minute:02}")
    } else if span_ms < SECS_PER_DAY * 1_000 * 30 {
        format!("{month:02}-{day:02} {hour:02}:{minute:02}")
    } else {
        format!("{year:04}-{month:02}-{day:02}")
    }
}

/// Formats a non-negative duration in milliseconds cleanly (`450 ms`, `12.4 s`, `4 min 15 s`, `1 h 12 min`).
#[must_use]
pub fn format_duration_ms(duration_ms: u64) -> String {
    if duration_ms < 1_000 {
        format!("{duration_ms} ms")
    } else if duration_ms < 60_000 {
        let secs = duration_ms / 1_000;
        let tenths = (duration_ms % 1_000) / 100;
        if tenths == 0 {
            format!("{secs} s")
        } else {
            format!("{secs}.{tenths} s")
        }
    } else if duration_ms < 3_600_000 {
        let mins = duration_ms / 60_000;
        let rem_secs = (duration_ms % 60_000) / 1_000;
        if rem_secs == 0 {
            format!("{mins} min")
        } else {
            format!("{mins} min {rem_secs} s")
        }
    } else {
        let hours = duration_ms / 3_600_000;
        let rem_mins = (duration_ms % 3_600_000) / 60_000;
        if rem_mins == 0 {
            format!("{hours} h")
        } else {
            format!("{hours} h {rem_mins} min")
        }
    }
}

fn digits(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// Seconds since the Unix epoch for `YYYY-MM-DDTHH:MM:SS[.fraction](Z|±HH:MM)`; a date alone
/// reads as its midnight UTC. Fractions of a second are dropped.
#[must_use]
pub fn parse_iso8601_utc_secs(raw: &str) -> Option<u64> {
    let text = raw.trim();
    let date = text.get(..10)?;
    let mut ymd = date.split('-');
    let days = days_from_civil(
        digits(ymd.next()?)?,
        digits(ymd.next()?)?,
        digits(ymd.next()?)?,
    )?;
    if ymd.next().is_some() {
        return None;
    }
    let rest = text.get(10..)?;
    if rest.is_empty() {
        return Some(days * SECS_PER_DAY);
    }
    let rest = rest.strip_prefix('T').or_else(|| rest.strip_prefix(' '))?;
    let (clock, offset_secs) = if let Some(clock) = rest.strip_suffix('Z') {
        (clock, 0_i64)
    } else if let Some(sign_at) = rest.rfind(['+', '-']) {
        let (clock, offset) = rest.split_at(sign_at);
        let mut hm = offset.get(1..)?.split(':');
        let secs = digits(hm.next()?)? * 3_600 + digits(hm.next().unwrap_or("00"))? * 60;
        let secs = i64::try_from(secs).ok()?;
        (clock, if offset.starts_with('-') { -secs } else { secs })
    } else {
        (rest, 0)
    };
    let whole = clock.split('.').next()?;
    let mut hms = whole.split(':');
    let (hour, minute) = (digits(hms.next()?)?, digits(hms.next()?)?);
    let second = digits(hms.next().unwrap_or("00"))?;
    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let local = i64::try_from(days * SECS_PER_DAY + hour * 3_600 + minute * 60 + second).ok()?;
    u64::try_from(local - offset_secs).ok()
}

/// An instant a record states: in seconds since the Unix epoch, and written out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedInstant {
    pub as_written: String,
    pub epoch_secs: u64,
}

impl RecordedInstant {
    /// Builds a [`RecordedInstant`] from nanoseconds since the Unix epoch.
    #[must_use]
    pub fn from_nanos(epoch_nanos: u64) -> Self {
        Self {
            as_written: format_nanos_utc(epoch_nanos),
            epoch_secs: epoch_nanos / 1_000_000_000,
        }
    }
}

/// A temporal reference attached to a record, table, or statement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TimeSpec {
    Instant(RecordedInstant),
    Date(String),
    Period { start: String, end: String },
}

impl TimeSpec {
    /// Formats the temporal reference as a concise display label.
    #[must_use]
    pub fn display_text(&self) -> String {
        match self {
            Self::Instant(inst) => inst.as_written.clone(),
            Self::Date(date) => date.clone(),
            Self::Period { start, end } => format!("{start}..{end}"),
        }
    }
}

/// How long ago `at_secs` was at `now_secs`, the way a person reads a time: whole seconds
/// under a minute, then whole minutes, then whole hours up to two days, then whole days. Units
/// are counted down, never rounded up: 59 minutes and 50 seconds is still `"59 min ago"`. An
/// instant after `now` (two clocks that disagree) reads as `"0 s ago"`.
#[must_use]
pub fn format_age(now_secs: u64, at_secs: u64) -> String {
    let secs = now_secs.saturating_sub(at_secs);
    if secs >= 2 * SECS_PER_DAY {
        format!("{} d ago", secs / SECS_PER_DAY)
    } else if secs >= 3_600 {
        format!("{} h ago", secs / 3_600)
    } else if secs >= 60 {
        format!("{} min ago", secs / 60)
    } else {
        format!("{secs} s ago")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_age_counts_whole_units_down() {
        let at = 1_796_000_000;
        assert_eq!(format_age(at, at), "0 s ago");
        assert_eq!(format_age(at + 42, at), "42 s ago");
        assert_eq!(format_age(at + 59, at), "59 s ago");
        assert_eq!(format_age(at + 60, at), "1 min ago");
        assert_eq!(format_age(at + 3_599, at), "59 min ago");
        assert_eq!(format_age(at + 3_600, at), "1 h ago");
        assert_eq!(format_age(at + 47 * 3_600 + 3_599, at), "47 h ago");
        assert_eq!(format_age(at + 2 * SECS_PER_DAY, at), "2 d ago");
        assert_eq!(format_age(at + 4 * SECS_PER_DAY - 1, at), "3 d ago");
        assert_eq!(format_age(at, at + 5), "0 s ago");
    }

    #[test]
    fn an_instant_given_as_a_number_keeps_its_part_of_a_second() {
        let at = |nanos: u64| 1_796_126_710 * 1_000_000_000 + nanos;
        assert_eq!(format_nanos_utc(at(0)), "2026-12-01T12:05:10Z");
        assert_eq!(
            format_nanos_utc(at(301_387_367)),
            "2026-12-01T12:05:10.301387367Z"
        );
        assert_eq!(
            format_nanos_utc(at(798_358_000)),
            "2026-12-01T12:05:10.798358Z"
        );
        assert_eq!(format_nanos_utc(at(5)), "2026-12-01T12:05:10.000000005Z");
        assert_eq!(
            parse_iso8601_utc_secs(&format_nanos_utc(at(301_387_367))),
            Some(1_796_126_710)
        );
        assert_eq!(
            RecordedInstant::from_nanos(at(301_387_367)),
            RecordedInstant {
                as_written: "2026-12-01T12:05:10.301387367Z".to_owned(),
                epoch_secs: 1_796_126_710,
            }
        );
    }

    #[test]
    fn an_instant_is_written_the_way_it_is_read() {
        assert_eq!(format_iso8601_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_iso8601_utc(1_796_126_710), "2026-12-01T12:05:10Z");
        assert_eq!(format_iso8601_utc(1_709_251_199), "2024-02-29T23:59:59Z");
        assert_eq!(format_iso8601_utc(1_709_251_200), "2024-03-01T00:00:00Z");
        for day in (0..146_097_u64).step_by(13) {
            let at = day * SECS_PER_DAY + (day * 7_919) % SECS_PER_DAY;
            assert_eq!(
                parse_iso8601_utc_secs(&format_iso8601_utc(at)),
                Some(at),
                "{at}"
            );
        }
    }

    #[test]
    fn reads_iso8601_forms_and_refuses_invalid_inputs() {
        assert_eq!(parse_iso8601_utc_secs("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            parse_iso8601_utc_secs("2026-12-01T12:05:10Z"),
            Some(1_796_126_710)
        );
        assert_eq!(
            parse_iso8601_utc_secs("2026-12-01T12:05:10.798358Z"),
            Some(1_796_126_710)
        );
        assert_eq!(
            parse_iso8601_utc_secs("2026-12-01T21:05:10+09:00"),
            Some(1_796_126_710)
        );
        assert_eq!(
            parse_iso8601_utc_secs("2026-12-01T07:05:10-05:00"),
            Some(1_796_126_710)
        );
        assert_eq!(parse_iso8601_utc_secs("2024-02-29"), Some(1_709_164_800));
        for unreadable in [
            "",
            "yesterday",
            "2026-13-01T00:00:00Z",
            "2026-12-01T25:00:00Z",
            "1969-12-31",
        ] {
            assert_eq!(parse_iso8601_utc_secs(unreadable), None, "{unreadable}");
        }
    }

    #[test]
    fn time_spec_formats_instants_dates_and_periods() {
        let inst = TimeSpec::Instant(RecordedInstant::from_nanos(1_796_126_710 * 1_000_000_000));
        assert_eq!(inst.display_text(), "2026-12-01T12:05:10Z");
        assert_eq!(
            TimeSpec::Date("2026-03-01".to_owned()).display_text(),
            "2026-03-01"
        );
        assert_eq!(
            TimeSpec::Period {
                start: "2026-01".to_owned(),
                end: "2026-12".to_owned(),
            }
            .display_text(),
            "2026-01..2026-12"
        );
    }

    #[test]
    fn epoch_ms_formatting_adapts_precision_to_span() {
        let base_ms = 1_796_126_400_000_u64; // 2026-12-01T12:00:00Z
        assert_eq!(
            format_epoch_ms_iso8601(base_ms + 250),
            "2026-12-01T12:00:00.250Z"
        );
        assert_eq!(format_epoch_ms_iso8601(base_ms), "2026-12-01T12:00:00Z");
        assert_eq!(format_epoch_ms_tick(base_ms + 250, 5_000), "12:00:00.250");
        assert_eq!(format_epoch_ms_tick(base_ms + 45_000, 120_000), "12:00:45");
        assert_eq!(format_epoch_ms_tick(base_ms + 300_000, 600_000), "12:05");
        assert_eq!(
            format_epoch_ms_tick(base_ms, 3 * SECS_PER_DAY * 1_000),
            "12-01 12:00"
        );
        assert_eq!(format_duration_ms(450), "450 ms");
        assert_eq!(format_duration_ms(12_400), "12.4 s");
        assert_eq!(format_duration_ms(255_000), "4 min 15 s");
        assert_eq!(format_duration_ms(4_320_000), "1 h 12 min");
    }
}
