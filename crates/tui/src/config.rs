// crates/tui/src/config.rs
//! User-configurable color scheme and card layout for the TUI.
//!
//! Resolution order (first one found wins):
//!   1. `./config.json`                        — dev convenience: run
//!                                                `pm-tui` from the repo
//!                                                root and it picks this
//!                                                up automatically.
//!   2. `~/.config/pm-app/config.json`          — normal installed use
//!                                                (respects $XDG_CONFIG_HOME
//!                                                if set).
//!   3. Built-in defaults (below) if neither file exists or fails to parse.
//!
//! The file is a *partial* overlay: any field you omit falls back to the
//! built-in default, so a config.json only needs to mention what it wants
//! to change. See `./config.json` in the repo root for a fully-annotated
//! example covering every option.

use ratatui::style::Color;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::keymap::{Keymap, RawKeymap};

const APP_NAME: &str = "pm-app";
const CONFIG_FILENAME: &str = "config.json";

// ---------------------------------------------------------------------
// Resolved config — what the rest of the app actually reads.
// ---------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Config {
    pub api_base_url: String,
    pub colors: Colors,
    pub task_statuses: Vec<StatusDef>,
    pub project_card: ProjectCardLayout,
    pub task_card: TaskCardLayout,
    pub board: BoardLayout,
    pub keymap: Keymap,
}

#[derive(Debug, Clone)]
pub struct Colors {
    pub text_primary: Color,
    pub text_muted: Color,
    project_status: HashMap<String, Color>,
    task_status: HashMap<String, Color>,
    priority: HashMap<String, Color>,
    pub time_left_ok: Color,
    pub time_left_warn: Color,
    pub time_left_danger: Color,
}

impl Colors {
    pub fn project_status(&self, status: &str) -> Color {
        self.project_status
            .get(status)
            .copied()
            .unwrap_or(self.text_primary)
    }

    pub fn task_status(&self, status: &str) -> Color {
        self.task_status
            .get(status)
            .copied()
            .unwrap_or(self.text_primary)
    }

    pub fn priority(&self, priority: &str) -> Color {
        self.priority
            .get(priority)
            .copied()
            .unwrap_or(self.text_primary)
    }
}

#[derive(Debug, Clone)]
pub struct StatusDef {
    pub id: String,
    pub label: String,
    /// When true, this status's column is left off the boards until the
    /// user toggles hidden columns on (see `Action::ToggleHiddenColumns`).
    /// Tasks in a hidden status still exist; they're just not shown.
    pub hidden: bool,
}

/// Which fields show up on each project card, and how they're trimmed.
#[derive(Debug, Clone, Copy)]
pub struct ProjectCardLayout {
    pub show_status_badge: bool,
    pub show_description: bool,
    pub show_created_at: bool,
    pub description_max_chars: usize,
}

/// Which fields show up on each task card inside the Kanban board.
#[derive(Debug, Clone, Copy)]
pub struct TaskCardLayout {
    pub show_priority: bool,
    pub show_description: bool,
    pub show_id_suffix: bool,
    pub show_time_limit: bool,
    /// Shows the "Nd left" tag (or short inline bar) on the meta line
    /// derived from the task's `end_date`.
    pub show_time_left: bool,
    /// Shows a full-width "hours left" progress bar on its own row at
    /// the bottom of the card, once under 24h remain. Off by default —
    /// most people are fine with the compact meta-line tag/bar.
    pub show_time_left_bar: bool,
    pub description_max_chars: usize,
}

#[derive(Debug, Clone, Default)]
pub struct BoardLayout {
    pub visible_panels: Option<usize>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_base_url: "http://127.0.0.1:8080".to_string(),
            colors: Colors::default(),
            project_card: ProjectCardLayout::default(),
            task_card: TaskCardLayout::default(),
            board: BoardLayout::default(),
            keymap: Keymap::default(),
            task_statuses: vec![
                StatusDef { id: "todo".into(), label: "TO DO".into(), hidden: false },
                StatusDef { id: "in_progress".into(), label: "IN PROGRESS".into(), hidden: false },
                StatusDef { id: "in_review".into(), label: "IN REVIEW".into(), hidden: false },
                StatusDef { id: "done".into(), label: "DONE".into(), hidden: false },
            ],
        }
    }
}

impl Default for Colors {
    fn default() -> Self {
        let map = |pairs: &[(&str, (u8, u8, u8))]| {
            pairs
                .iter()
                .map(|(k, (r, g, b))| (k.to_string(), Color::Rgb(*r, *g, *b)))
                .collect::<HashMap<_, _>>()
        };
        Self {
            text_primary: Color::White,
            text_muted: Color::DarkGray,
            project_status: map(&[
                ("planning", (180, 150, 255)),
                ("active", (88, 199, 138)),
                ("on_hold", (240, 180, 60)),
                ("completed", (96, 165, 250)),
                ("archived", (120, 120, 130)),
            ]),
            task_status: map(&[
                ("todo", (148, 163, 184)),
                ("in_progress", (96, 165, 250)),
                ("in_review", (240, 180, 60)),
                ("done", (88, 199, 138)),
            ]),
            priority: map(&[
                ("low", (88, 199, 138)),
                ("medium", (96, 165, 250)),
                ("high", (240, 180, 60)),
                ("urgent", (240, 90, 90)),
            ]),
            time_left_ok: Color::Rgb(88, 199, 138),
            time_left_warn: Color::Rgb(240, 180, 60),
            time_left_danger: Color::Rgb(240, 90, 90),
        }
    }
}

impl Default for ProjectCardLayout {
    fn default() -> Self {
        Self {
            show_status_badge: true,
            show_description: true,
            show_created_at: false,
            description_max_chars: 80,
        }
    }
}

impl Default for TaskCardLayout {
    fn default() -> Self {
        Self {
            show_priority: true,
            show_description: false,
            show_id_suffix: false,
            show_time_limit: true,
            show_time_left: true,
            show_time_left_bar: false,
            description_max_chars: 60,
        }
    }
}

// ---------------------------------------------------------------------
// Raw JSON shape — every field optional so a config.json only needs to
// mention what it wants to override.
// ---------------------------------------------------------------------

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawConfig {
    api: RawApi,
    theme: RawTheme,
    project_card: RawProjectCard,
    task_card: RawTaskCard,
    board: RawBoard,
    keybindings: RawKeymap,
    task_statuses: Vec<RawStatusDef>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct RawStatusDef {
    id: String,
    label: Option<String>,
    hidden: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawApi {
    base_url: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawTheme {
    text_primary: Option<String>,
    text_muted: Option<String>,
    project_status: HashMap<String, String>,
    task_status: HashMap<String, String>,
    priority: HashMap<String, String>,
    time_left_ok: Option<String>,
    time_left_warn: Option<String>,
    time_left_danger: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawProjectCard {
    show_status_badge: Option<bool>,
    show_description: Option<bool>,
    show_created_at: Option<bool>,
    description_max_chars: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawTaskCard {
    show_priority: Option<bool>,
    show_description: Option<bool>,
    show_id_suffix: Option<bool>,
    show_time_limit: Option<bool>,
    show_time_left: Option<bool>,
    show_time_left_bar: Option<bool>,
    description_max_chars: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawBoard {
    visible_panels: Option<usize>,
}

fn parse_color(hex: &str) -> Option<Color> {
    let hex = hex.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color::Rgb(r, g, b))
}

impl Config {
    fn from_raw(raw: RawConfig) -> Config {
        let mut cfg = Config::default();

        if let Some(url) = raw.api.base_url {
            if !url.trim().is_empty() {
                cfg.api_base_url = url;
            }
        }

        if let Some(c) = raw.theme.text_primary.as_deref().and_then(parse_color) {
            cfg.colors.text_primary = c;
        }
        if let Some(c) = raw.theme.text_muted.as_deref().and_then(parse_color) {
            cfg.colors.text_muted = c;
        }
        for (k, v) in raw.theme.project_status {
            if let Some(c) = parse_color(&v) {
                cfg.colors.project_status.insert(k, c);
            }
        }
        for (k, v) in raw.theme.task_status {
            if let Some(c) = parse_color(&v) {
                cfg.colors.task_status.insert(k, c);
            }
        }
        for (k, v) in raw.theme.priority {
            if let Some(c) = parse_color(&v) {
                cfg.colors.priority.insert(k, c);
            }
        }
        if let Some(c) = raw.theme.time_left_ok.as_deref().and_then(parse_color) {
            cfg.colors.time_left_ok = c;
        }
        if let Some(c) = raw.theme.time_left_warn.as_deref().and_then(parse_color) {
            cfg.colors.time_left_warn = c;
        }
        if let Some(c) = raw.theme.time_left_danger.as_deref().and_then(parse_color) {
            cfg.colors.time_left_danger = c;
        }

        if !raw.task_statuses.is_empty() {
            let statuses: Vec<StatusDef> = raw
                .task_statuses
                .into_iter()
                .filter(|s| !s.id.trim().is_empty())
                .map(|s| {
                    let label = s
                        .label
                        .unwrap_or_else(|| s.id.to_uppercase().replace('_', " "));
                    StatusDef {
                        id: s.id,
                        label,
                        hidden: s.hidden.unwrap_or(false),
                    }
                })
                .collect();
            if !statuses.is_empty() {
                cfg.task_statuses = statuses;
            }
        }

        if let Some(v) = raw.project_card.show_status_badge {
            cfg.project_card.show_status_badge = v;
        }
        if let Some(v) = raw.project_card.show_description {
            cfg.project_card.show_description = v;
        }
        if let Some(v) = raw.project_card.show_created_at {
            cfg.project_card.show_created_at = v;
        }
        if let Some(v) = raw.project_card.description_max_chars {
            cfg.project_card.description_max_chars = v;
        }

        if let Some(v) = raw.task_card.show_priority {
            cfg.task_card.show_priority = v;
        }
        if let Some(v) = raw.task_card.show_description {
            cfg.task_card.show_description = v;
        }
        if let Some(v) = raw.task_card.show_id_suffix {
            cfg.task_card.show_id_suffix = v;
        }
        if let Some(v) = raw.task_card.show_time_limit {
            cfg.task_card.show_time_limit = v;
        }
        if let Some(v) = raw.task_card.show_time_left {
            cfg.task_card.show_time_left = v;
        }
        if let Some(v) = raw.task_card.show_time_left_bar {
            cfg.task_card.show_time_left_bar = v;
        }
        if let Some(v) = raw.task_card.description_max_chars {
            cfg.task_card.description_max_chars = v;
        }

        if let Some(v) = raw.board.visible_panels {
            if v > 0 {
                cfg.board.visible_panels = Some(v);
            }
        }

        cfg.keymap = Keymap::from_raw(raw.keybindings);

        cfg
    }

    pub fn status_label(&self, id: &str) -> String {
        self.task_statuses
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.label.clone())
            .unwrap_or_else(|| id.to_string())
    }

    fn load_from(path: &Path) -> anyhow::Result<Config> {
        let text = std::fs::read_to_string(path)?;
        let raw: RawConfig = serde_json::from_str(&text)?;
        Ok(Config::from_raw(raw))
    }

    /// Loads config.json following the resolution order documented at the
    /// top of this file. Returns the resolved config plus the path it was
    /// actually loaded from (`None` means built-in defaults were used).
    pub fn load() -> (Config, Option<PathBuf>) {
        let dev_path = PathBuf::from(CONFIG_FILENAME);
        if dev_path.is_file() {
            match Self::load_from(&dev_path) {
                Ok(cfg) => return (cfg, Some(dev_path)),
                Err(err) => eprintln!(
                    "Warning: failed to parse {}: {err} — trying user config next.",
                    dev_path.display()
                ),
            }
        }

        if let Some(dir) = user_config_dir() {
            let path = dir.join(CONFIG_FILENAME);
            if path.is_file() {
                match Self::load_from(&path) {
                    Ok(cfg) => return (cfg, Some(path)),
                    Err(err) => eprintln!(
                        "Warning: failed to parse {}: {err} — using built-in defaults.",
                        path.display()
                    ),
                }
            }
        }

        (Config::default(), None)
    }
}

/// `~/.config/pm-app` (or `$XDG_CONFIG_HOME/pm-app`), with a Windows
/// fallback via `%USERPROFILE%`.
fn user_config_dir() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Some(PathBuf::from(xdg).join(APP_NAME));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return Some(PathBuf::from(home).join(".config").join(APP_NAME));
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        if !profile.trim().is_empty() {
            return Some(PathBuf::from(profile).join(".config").join(APP_NAME));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_have_all_four_task_statuses() {
        let colors = Colors::default();
        for s in ["todo", "in_progress", "in_review", "done"] {
            assert_ne!(colors.task_status(s), Color::White, "missing color for {s}");
        }
    }

    #[test]
    fn partial_override_keeps_other_defaults() {
        let raw: RawConfig = serde_json::from_str(r##"{"theme":{"priority":{"urgent":"#FF3B6B"}}}"##).unwrap();
        let cfg = Config::from_raw(raw);
        assert_eq!(cfg.colors.priority("urgent"), Color::Rgb(0xFF, 0x3B, 0x6B));
        // untouched defaults still present
        assert_eq!(cfg.colors.priority("low"), Color::Rgb(88, 199, 138));
        assert_eq!(cfg.api_base_url, "http://127.0.0.1:8080");
    }

    #[test]
    fn invalid_hex_is_ignored_falls_back_to_default() {
        let raw: RawConfig = serde_json::from_str(r#"{"theme":{"priority":{"urgent":"not-a-color"}}}"#).unwrap();
        let cfg = Config::from_raw(raw);
        assert_eq!(cfg.colors.priority("urgent"), Color::Rgb(240, 90, 90));
    }

    #[test]
    fn card_layout_overrides_apply() {
        let raw: RawConfig = serde_json::from_str(
            r#"{"task_card":{"show_description":true,"show_id_suffix":true}}"#,
        )
        .unwrap();
        let cfg = Config::from_raw(raw);
        assert!(cfg.task_card.show_description);
        assert!(cfg.task_card.show_id_suffix);
        assert!(cfg.task_card.show_priority); // untouched default
    }

    #[test]
    fn time_left_colors_have_defaults() {
        let colors = Colors::default();
        assert_eq!(colors.time_left_ok, Color::Rgb(88, 199, 138));
        assert_eq!(colors.time_left_warn, Color::Rgb(240, 180, 60));
        assert_eq!(colors.time_left_danger, Color::Rgb(240, 90, 90));
    }

    #[test]
    fn time_left_color_override_applies() {
        let raw: RawConfig =
            serde_json::from_str(r##"{"theme":{"time_left_danger":"#111111"}}"##).unwrap();
        let cfg = Config::from_raw(raw);
        assert_eq!(cfg.colors.time_left_danger, Color::Rgb(0x11, 0x11, 0x11));
        assert_eq!(cfg.colors.time_left_ok, Color::Rgb(88, 199, 138));
    }

    #[test]
    fn show_time_left_defaults_true_and_can_be_disabled() {
        assert!(TaskCardLayout::default().show_time_left);
        let raw: RawConfig =
            serde_json::from_str(r#"{"task_card":{"show_time_left":false}}"#).unwrap();
        let cfg = Config::from_raw(raw);
        assert!(!cfg.task_card.show_time_left);
    }

    #[test]
    fn show_time_left_bar_defaults_false_and_can_be_enabled() {
        assert!(!TaskCardLayout::default().show_time_left_bar);
        let raw: RawConfig =
            serde_json::from_str(r#"{"task_card":{"show_time_left_bar":true}}"#).unwrap();
        let cfg = Config::from_raw(raw);
        assert!(cfg.task_card.show_time_left_bar);
    }

    #[test]
    fn hidden_status_flag_parses_and_defaults_to_false() {
        let raw: RawConfig = serde_json::from_str(
            r#"{"task_statuses":[
                {"id":"idea","label":"IDEA","hidden":true},
                {"id":"todo"},
                {"id":"done","hidden":true}
            ]}"#,
        )
        .unwrap();
        let cfg = Config::from_raw(raw);
        assert_eq!(cfg.task_statuses.len(), 3);
        assert!(cfg.task_statuses[0].hidden);
        assert!(!cfg.task_statuses[1].hidden); // omitted -> visible
        assert_eq!(cfg.task_statuses[1].label, "TODO"); // derived label
        assert!(cfg.task_statuses[2].hidden);
    }

    #[test]
    fn default_statuses_are_all_visible() {
        let cfg = Config::default();
        assert!(cfg.task_statuses.iter().all(|s| !s.hidden));
    }
}
