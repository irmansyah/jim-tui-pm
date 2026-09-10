// crates/tui/src/ui/theme.rs
//! Pure display-label helpers. Actual colors are user-configurable — see
//! `crate::config::Colors` — so this module only maps status/priority
//! strings to the short text shown on badges and chips.

pub fn task_status_label(status: &str) -> &'static str {
    match status {
        "todo" => "TO DO",
        "in_progress" => "IN PROGRESS",
        "in_review" => "IN REVIEW",
        "done" => "DONE",
        _ => "?",
    }
}

pub fn priority_label(priority: &str) -> &'static str {
    match priority {
        "low" => "LOW",
        "medium" => "MED",
        "high" => "HIGH",
        "urgent" => "URGENT",
        _ => "?",
    }
}
