// crates/tui/src/keymap.rs
//! User-configurable keybindings for Normal-mode navigation/actions.
//!
//! Scope: only the Normal-mode action keys (move, confirm, new, edit,
//! delete, refresh, back, quit, open-all-tasks, view-detail) are
//! remappable. Text entry (typing a title/description) and the numeric
//! time-limit/priority-picker steps keep fixed Enter/Esc/Backspace/digit
//! handling, since those need literal keys to type into a field. The
//! delete-confirmation modal similarly uses fixed y/n/Enter/Esc keys
//! rather than the remappable Confirm/Back actions, so a person who
//! remaps Confirm to something unusual doesn't lose the familiar y/n
//! confirm prompt.

use crossterm::event::KeyCode;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Quit,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    CopyTitle,
    Confirm,
    Regress,
    New,
    Edit,
    Delete,
    Refresh,
    Back,
    AllTasks,
    ViewDetail,
    CycleSort,
    ToggleSortReverse,
    ReorderUp,
    ReorderDown,
    PickTask,
    Search,
    ToggleDueToday,
    ToggleHiddenColumns,
    Help,
}

#[derive(Debug, Clone)]
pub struct Keymap {
    bindings: HashMap<Action, Vec<KeyCode>>,
}

impl Keymap {
    pub fn matches(&self, action: Action, key: KeyCode) -> bool {
        self.bindings
            .get(&action)
            .map(|keys| keys.contains(&key))
            .unwrap_or(false)
    }

    /// Human-readable key hints for an action, joined for footer text,
    /// e.g. "\u{2191}/k" for MoveUp with the default bindings.
    pub fn hint(&self, action: Action) -> String {
        self.bindings
            .get(&action)
            .map(|keys| {
                keys.iter()
                    .map(key_hint)
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .unwrap_or_default()
    }
}

fn key_hint(key: &KeyCode) -> String {
    match key {
        KeyCode::Up => "\u{2191}".to_string(),
        KeyCode::Down => "\u{2193}".to_string(),
        KeyCode::Left => "\u{2190}".to_string(),
        KeyCode::Right => "\u{2192}".to_string(),
        KeyCode::Enter => "Enter".to_string(),
        KeyCode::Esc => "Esc".to_string(),
        KeyCode::Backspace => "Backspace".to_string(),
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::BackTab => "Shift+Tab".to_string(),
        KeyCode::Char(' ') => "Space".to_string(),
        KeyCode::Char(c) => c.to_string(),
        _ => "?".to_string(),
    }
}

impl Default for Keymap {
    fn default() -> Self {
        let mut bindings = HashMap::new();
        bindings.insert(Action::Quit, vec![KeyCode::Char('q')]);
        bindings.insert(Action::MoveUp, vec![KeyCode::Up, KeyCode::Char('k')]);
        bindings.insert(Action::MoveDown, vec![KeyCode::Down, KeyCode::Char('j')]);
        bindings.insert(Action::MoveLeft, vec![KeyCode::Left, KeyCode::Char('h')]);
        bindings.insert(Action::MoveRight, vec![KeyCode::Right, KeyCode::Char('l')]);
        bindings.insert(Action::CopyTitle, vec![KeyCode::Char('y')]);
        bindings.insert(Action::Confirm, vec![KeyCode::Enter, KeyCode::Tab, KeyCode::Char(' ')]);
        bindings.insert(Action::Regress, vec![KeyCode::BackTab]);
        bindings.insert(Action::New, vec![KeyCode::Char('n')]);
        bindings.insert(Action::Edit, vec![KeyCode::Char('e')]);
        bindings.insert(Action::Delete, vec![KeyCode::Char('d')]);
        bindings.insert(Action::Refresh, vec![KeyCode::Char('r')]);
        bindings.insert(Action::Back, vec![KeyCode::Esc, KeyCode::Backspace]);
        bindings.insert(Action::AllTasks, vec![KeyCode::Char('a')]);
        bindings.insert(Action::ViewDetail, vec![KeyCode::Char('v')]);
        bindings.insert(Action::CycleSort, vec![KeyCode::Char('s')]);
        bindings.insert(Action::ToggleSortReverse, vec![KeyCode::Char('R')]);
        bindings.insert(Action::ReorderUp, vec![KeyCode::Char('K')]);
        bindings.insert(Action::ReorderDown, vec![KeyCode::Char('J')]);
        bindings.insert(Action::PickTask, vec![KeyCode::Char('p')]);
        bindings.insert(Action::Search, vec![KeyCode::Char('/')]);
        bindings.insert(Action::ToggleDueToday, vec![KeyCode::Char('T')]);
        bindings.insert(Action::ToggleHiddenColumns, vec![KeyCode::Char('H')]);
        bindings.insert(Action::Help, vec![KeyCode::Char('?')]);
        Self { bindings }
    }
}

/// Parses a single key name from config.json into a KeyCode. Accepts
/// named keys ("up", "down", "left", "right", "enter"/"return",
/// "esc"/"escape", "space", "backspace", "tab") case-insensitively, or a
/// single character for anything else (e.g. "n", "q", "1").
fn parse_key(s: &str) -> Option<KeyCode> {
    let s = s.trim();
    match s.to_lowercase().as_str() {
        "up" => return Some(KeyCode::Up),
        "down" => return Some(KeyCode::Down),
        "left" => return Some(KeyCode::Left),
        "right" => return Some(KeyCode::Right),
        "enter" | "return" => return Some(KeyCode::Enter),
        "esc" | "escape" => return Some(KeyCode::Esc),
        "space" => return Some(KeyCode::Char(' ')),
        "backspace" => return Some(KeyCode::Backspace),
        "tab" => return Some(KeyCode::Tab),
        "shift+tab" | "backtab" | "shift-tab" => return Some(KeyCode::BackTab),
        _ => {}
    }
    let mut chars = s.chars();
    let c = chars.next()?;
    if chars.next().is_none() {
        Some(KeyCode::Char(c))
    } else {
        None
    }
}

fn parse_keys(strs: &[String]) -> Vec<KeyCode> {
    strs.iter().filter_map(|s| parse_key(s)).collect()
}

// ---------------------------------------------------------------------
// Raw JSON shape for the "keybindings" section of config.json.
// ---------------------------------------------------------------------

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawKeymap {
    quit: Option<Vec<String>>,
    move_up: Option<Vec<String>>,
    move_down: Option<Vec<String>>,
    move_left: Option<Vec<String>>,
    move_right: Option<Vec<String>>,
    copy_title: Option<Vec<String>>,
    confirm: Option<Vec<String>>,
    regress: Option<Vec<String>>,
    new: Option<Vec<String>>,
    edit: Option<Vec<String>>,
    delete: Option<Vec<String>>,
    refresh: Option<Vec<String>>,
    back: Option<Vec<String>>,
    all_tasks: Option<Vec<String>>,
    view_detail: Option<Vec<String>>,
    cycle_sort: Option<Vec<String>>,
    toggle_sort_reverse: Option<Vec<String>>,
    reorder_up: Option<Vec<String>>,
    reorder_down: Option<Vec<String>>,
    pick_task: Option<Vec<String>>,
    search: Option<Vec<String>>,
    toggle_due_today: Option<Vec<String>>,
    toggle_hidden: Option<Vec<String>>,
    help: Option<Vec<String>>,
}

impl Keymap {
    /// Overlays `raw` on top of the default bindings. An action's list of
    /// keys is only replaced if the config supplies at least one key that
    /// parses successfully; otherwise the default for that action is kept.
    pub fn from_raw(raw: RawKeymap) -> Keymap {
        let mut km = Keymap::default();

        let mut apply = |action: Action, raw_keys: Option<Vec<String>>| {
            if let Some(strs) = raw_keys {
                let parsed = parse_keys(&strs);
                if !parsed.is_empty() {
                    km.bindings.insert(action, parsed);
                }
            }
        };

        apply(Action::Quit, raw.quit);
        apply(Action::MoveUp, raw.move_up);
        apply(Action::MoveDown, raw.move_down);
        apply(Action::MoveLeft, raw.move_left);
        apply(Action::MoveRight, raw.move_right);
        apply(Action::CopyTitle, raw.copy_title);
        apply(Action::Confirm, raw.confirm);
        apply(Action::Regress, raw.regress);
        apply(Action::New, raw.new);
        apply(Action::Edit, raw.edit);
        apply(Action::Delete, raw.delete);
        apply(Action::Refresh, raw.refresh);
        apply(Action::Back, raw.back);
        apply(Action::AllTasks, raw.all_tasks);
        apply(Action::ViewDetail, raw.view_detail);
        apply(Action::CycleSort, raw.cycle_sort);
        apply(Action::ToggleSortReverse, raw.toggle_sort_reverse);
        apply(Action::ReorderUp, raw.reorder_up);
        apply(Action::ReorderDown, raw.reorder_down);
        apply(Action::PickTask, raw.pick_task);
        apply(Action::Search, raw.search);
        apply(Action::ToggleDueToday, raw.toggle_due_today);
        apply(Action::ToggleHiddenColumns, raw.toggle_hidden);
        apply(Action::Help, raw.help);

        km
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_quit_is_q() {
        let km = Keymap::default();
        assert!(km.matches(Action::Quit, KeyCode::Char('q')));
        assert!(!km.matches(Action::Quit, KeyCode::Char('x')));
    }

    #[test]
    fn remap_quit_to_x_keeps_other_defaults() {
        let raw = RawKeymap {
            quit: Some(vec!["x".to_string()]),
            ..Default::default()
        };
        let km = Keymap::from_raw(raw);
        assert!(km.matches(Action::Quit, KeyCode::Char('x')));
        assert!(!km.matches(Action::Quit, KeyCode::Char('q')));
        // untouched action still has its default
        assert!(km.matches(Action::MoveDown, KeyCode::Down));
        assert!(km.matches(Action::MoveDown, KeyCode::Char('j')));
    }

    #[test]
    fn named_keys_parse() {
        assert_eq!(parse_key("Up"), Some(KeyCode::Up));
        assert_eq!(parse_key("ESCAPE"), Some(KeyCode::Esc));
        assert_eq!(parse_key("space"), Some(KeyCode::Char(' ')));
        assert_eq!(parse_key("q"), Some(KeyCode::Char('q')));
        assert_eq!(parse_key("toolong"), None);
    }

    #[test]
    fn default_view_detail_is_v() {
        let km = Keymap::default();
        assert!(km.matches(Action::ViewDetail, KeyCode::Char('v')));
    }

    #[test]
    fn remap_view_detail() {
        let raw = RawKeymap {
            view_detail: Some(vec!["i".to_string()]),
            ..Default::default()
        };
        let km = Keymap::from_raw(raw);
        assert!(km.matches(Action::ViewDetail, KeyCode::Char('i')));
        assert!(!km.matches(Action::ViewDetail, KeyCode::Char('v')));
    }
}
