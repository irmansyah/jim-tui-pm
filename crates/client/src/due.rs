//! Shared "is this task due soon" logic used by both the TUI and the
//! CLI, so the TUI's due-today toggle and the CLI's `--due-within`
//! filter can never drift out of sync.

use chrono::{DateTime, Duration, Utc};

/// True when `end_date` is set, parses as RFC3339, and its calendar date
/// (UTC) falls on or before `days` days from today.
///
/// `days = 0` means "due today or already overdue" — deliberately
/// inclusive of overdue tasks, since those need at least as much
/// attention as ones due today. `days = 2` means "due today, tomorrow,
/// or the day after."
pub fn is_due_within_days(end_date: &Option<String>, days: i64) -> bool {
    let Some(raw) = end_date.as_deref() else {
        return false;
    };
    let Ok(end) = DateTime::parse_from_rfc3339(raw) else {
        return false;
    };
    let end_day = end.with_timezone(&Utc).date_naive();
    let cutoff = Utc::now().date_naive() + Duration::days(days.max(0));
    end_day <= cutoff
}

/// Convenience alias for the common case (`is_due_within_days(_, 0)`).
pub fn is_due_today(end_date: &Option<String>) -> bool {
    is_due_within_days(end_date, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration as ChronoDuration;

    fn end_in_days(days: i64) -> Option<String> {
        Some((Utc::now() + ChronoDuration::days(days)).to_rfc3339())
    }

    #[test]
    fn none_when_unset() {
        assert!(!is_due_within_days(&None, 0));
    }

    #[test]
    fn due_today_matches_today() {
        assert!(is_due_within_days(&end_in_days(0), 0));
    }

    #[test]
    fn due_today_excludes_tomorrow() {
        assert!(!is_due_within_days(&end_in_days(1), 0));
    }

    #[test]
    fn due_today_includes_overdue() {
        assert!(is_due_within_days(&end_in_days(-3), 0));
    }

    #[test]
    fn due_within_two_days_boundary() {
        assert!(is_due_within_days(&end_in_days(1), 2));
        assert!(is_due_within_days(&end_in_days(2), 2));
        assert!(!is_due_within_days(&end_in_days(3), 2));
    }
}
