// crates/tui/src/datetime.rs
//! Shared date/time formatting for anything the API hands back as an
//! RFC3339 string (created_at, updated_at, task start/end dates).

use chrono::DateTime;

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
