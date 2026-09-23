// crates/tui/src/ui/theme.rs
//! Pure display-label helpers. Colors are user-configurable — see
//! `crate::config::Colors` — and task status labels are now
//! user-configurable too, via `crate::config::Config::task_statuses`.
//! This module only maps priority strings (still a fixed set) to their
//! short display text, plus a thin wrapper for status labels that reads
//! from config instead of a hardcoded match.

use crate::config::Config;

/// Display label for a task status id, e.g. "in_progress" -> "IN
/// PROGRESS", drawn from `config.task_statuses`. Falls back to the raw
/// id (uppercased implicitly via `Config::status_label`'s own fallback)
/// if the status isn't one of the configured ones — this can happen for
/// data created under a different config.json than the one currently
/// loaded.
pub fn task_status_label(config: &Config, status: &str) -> String {
    config.status_label(status)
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
