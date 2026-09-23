// crates/tui/src/datetime.rs
//! Shared date/time formatting for anything the API hands back as an
//! RFC3339 string (created_at, updated_at, task start/end dates).

use chrono::{DateTime, Local, Utc};

/// Formats an RFC3339 timestamp string as a human-readable date and
/// time, e.g. "Sep 11, 2026 14:30 UTC". Falls back to the raw string
/// unchanged if it doesn't parse — better to show something than panic
/// or blank the field out.
pub fn format_dt(s: &str) -> String {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.format("%b %d, %Y %H:%M UTC").to_string())
        .unwrap_or_else(|_| s.to_string())
}

/// Same as `format_dt`, but for an `Option<String>` field (task start/end
/// dates, which may be unset). Returns `"not set"` for `None`.
pub fn format_opt_dt(s: &Option<String>) -> String {
    match s {
        Some(s) => format_dt(s),
        None => "not set".to_string(),
    }
}

/// How much time remains before a task's `end_date` deadline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimeLeft {
    /// More than 24h remain (whole days, floored).
    Days(i64),
    /// 24h or less remain.
    Hours(f64),
    /// `end_date` has already passed.
    Overdue,
}

/// Computes time remaining until `end_date`, if it's set and parses as
/// RFC3339. Returns `None` when there's no deadline to track (unset, or
/// unparsable — same "fail soft" philosophy as `format_dt`).
pub fn time_left(end_date: &Option<String>) -> Option<TimeLeft> {
    let raw = end_date.as_deref()?;
    let end = DateTime::parse_from_rfc3339(raw).ok()?.with_timezone(&Utc);
    let hours = (end - Utc::now()).num_seconds() as f64 / 3600.0;

    Some(if hours < 0.0 {
        TimeLeft::Overdue
    } else if hours > 24.0 {
        TimeLeft::Days((hours / 24.0).floor() as i64)
    } else {
        TimeLeft::Hours(hours)
    })
}

/// Current time for the top-of-screen clock: local system time plus its
/// UTC offset, e.g. "14:32:05 (UTC+02:00)" — reads correctly no matter
/// what timezone the terminal is actually running in.
pub fn clock_string() -> String {
    let now = Local::now();
    format!("{} (UTC{})", now.format("%H:%M"), now.format("%:z"))
}

#[cfg(test)]
mod time_left_tests {
    use super::*;
    use chrono::Duration;

    fn rfc3339_in(hours: i64) -> String {
        (Utc::now() + Duration::hours(hours)).to_rfc3339()
    }

    #[test]
    fn none_when_unset() {
        assert_eq!(time_left(&None), None);
    }

    #[test]
    fn days_when_over_24h() {
        assert_eq!(time_left(&Some(rfc3339_in(73))), Some(TimeLeft::Days(3)));
    }

    #[test]
    fn hours_when_under_24h() {
        match time_left(&Some(rfc3339_in(5))) {
            Some(TimeLeft::Hours(h)) => assert!((4.9..=5.1).contains(&h)),
            other => panic!("expected Hours, got {other:?}"),
        }
    }

    #[test]
    fn overdue_when_in_past() {
        assert_eq!(time_left(&Some(rfc3339_in(-2))), Some(TimeLeft::Overdue));
    }
}
