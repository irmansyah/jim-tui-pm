// crates/tui/src/ui/tasks.rs
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::datetime::{time_left, TimeLeft};
use crate::app::App;
use crate::config::{Colors, TaskCardLayout};
use crate::keymap::Action;
use crate::models_ext::TaskViewExt;
use crate::ui::theme::{priority_label, task_status_label};
use client::TaskView;

pub fn render(f: &mut Frame, app: &App) {
    let size = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(3), Constraint::Length(2)])
        .split(size);

    let project_name = app
        .current_project_id()
        .map(|id| app.project_name(id))
        .unwrap_or_else(|| "Tasks".to_string());

    let has_peek = compute_column_slots(app, app.selected_column)
        .iter()
        .any(|s| matches!(s, ColumnSlot::Peek(_)));

    let mut header_spans = vec![
        Span::styled(
            format!(" \u{1F5C2}\u{fe0f}  {project_name} "),
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("\u{2014} {} tasks", app.tasks.len()),
            Style::default().fg(app.config.colors.text_muted),
        ),
    ];
    if has_peek {
        header_spans.push(Span::styled(
            "  \u{2194} more columns off-screen",
            Style::default().fg(app.config.colors.text_muted),
        ));
    }
    if app.due_today_only {
        let due_count: usize = (0..app.column_count())
            .map(|i| app.tasks_in_column(i).len())
            .sum();
        header_spans.push(Span::styled(
            format!("  \u{1F4C5} due today ({due_count})"),
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ));
    }
    if !app.search_query.value.is_empty() {
        let match_count: usize = (0..app.column_count())
            .map(|i| app.tasks_in_column(i).len())
            .sum();
        let done_note = if app.search_include_done {
            "incl. done"
        } else {
            "excl. done"
        };
        header_spans.push(Span::styled(
            format!(
                "  \u{1F50D} \"{}\" ({match_count}, {done_note})",
                app.search_query.value
            ),
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ));
    }
    let header = Paragraph::new(Line::from(header_spans));
    f.render_widget(header, chunks[0]);

    render_board(f, chunks[1], app);

    let footer: Paragraph = if app.input_mode == InputMode::TaskSearch {
        let mut spans = vec![Span::styled(
            " Search: ".to_string(),
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        )];
        spans.extend(
            cursor_line(
                &app.search_query.value,
                app.search_query.cursor,
                Style::default().fg(app.config.colors.text_primary),
            )
            .spans,
        );
        let done_hint = if app.search_include_done {
            "Tab: exclude done"
        } else {
            "Tab: include done"
        };
        spans.push(Span::styled(
            format!("   {done_hint}   Enter apply, Esc clear"),
            Style::default().fg(app.config.colors.text_muted),
        ));
        Paragraph::new(Line::from(spans))
    } else {
        let footer_text = app.status_message.clone().unwrap_or_else(|| {
            format!(
                " {} search   {} due today   {} help \u{2014} full keybinding list",
                app.config.keymap.hint(Action::Search),
                app.config.keymap.hint(Action::ToggleDueToday),
                app.config.keymap.hint(Action::Help)
            )
        });
        Paragraph::new(footer_text).style(Style::default().fg(app.config.colors.text_muted))
    };
    f.render_widget(footer, chunks[2]);
}

use crate::app::InputMode;

// ---------------- Column collapsing (config.board.hide_panel) ----------------

/// How a Kanban column should render given `config.board.hide_panel`.
/// The board splits into two groups at that status: whichever group the
/// cursor isn't currently in collapses into a single peek slot, so the
/// board's total visible width stays constant regardless of which side
/// is expanded.
pub(crate) enum ColumnSlot {
    Full(usize),
    /// Collapsed group — carries every column index folded into it, so
    /// the peek can show a per-status task count for each hidden column.
    Peek(Vec<usize>),
}

const PEEK_WIDTH: u16 = 11;

/// Splits `app.config.task_statuses` at `hide_panel` into group A (before
/// it) and group B (it, and everything after). Whichever group doesn't
/// contain `selected_column` collapses to one `Peek` slot; the other
/// renders each of its columns `Full`. Returns all-`Full` if
/// `hide_panel` is unset, unrecognized, or names the very first column
/// (nothing to split into two non-empty groups).
pub(crate) fn compute_column_slots(app: &App, selected_column: usize) -> Vec<ColumnSlot> {
    let column_count = app.column_count();
    let hide_index = app
        .config
        .board
        .hide_panel
        .as_deref()
        .and_then(|s| app.config.task_statuses.iter().position(|c| c.id == s));

    match hide_index {
        None => (0..column_count).map(ColumnSlot::Full).collect(),
        Some(h) if h == 0 || h >= column_count => {
            (0..column_count).map(ColumnSlot::Full).collect()
        }
        Some(h) => {
            let group_a: Vec<usize> = (0..h).collect();
            let group_b: Vec<usize> = (h..column_count).collect();
            if selected_column < h {
                let mut slots: Vec<ColumnSlot> =
                    group_a.into_iter().map(ColumnSlot::Full).collect();
                slots.push(ColumnSlot::Peek(group_b));
                slots
            } else {
                let mut slots = vec![ColumnSlot::Peek(group_a)];
                slots.extend(group_b.into_iter().map(ColumnSlot::Full));
                slots
            }
        }
    }
}

/// Lays out `slots` left to right: `Peek` slots get a fixed narrow
/// width, `Full` slots evenly split whatever's left.
pub(crate) fn layout_column_slots(area: Rect, slots: &[ColumnSlot]) -> Vec<Rect> {
    let full_count = slots
        .iter()
        .filter(|s| matches!(s, ColumnSlot::Full(_)))
        .count()
        .max(1) as u16;
    let constraints: Vec<Constraint> = slots
        .iter()
        .map(|slot| match slot {
            ColumnSlot::Peek(_) => Constraint::Length(PEEK_WIDTH.min(area.width)),
            ColumnSlot::Full(_) => Constraint::Percentage(100 / full_count),
        })
        .collect();
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(area)
        .iter()
        .copied()
        .collect()
}

/// A collapsed group's placeholder: an arrow pointing toward it (left if
/// it sits to the left of the expanded columns, right otherwise), plus
/// one line per hidden status showing its abbreviated label and task
/// count. `count_fn` is injected so this works for both the per-project
/// board (`tasks_in_column`) and the unified board (`all_tasks_in_column`).
pub(crate) fn render_peek_column(
    f: &mut Frame,
    area: Rect,
    app: &App,
    indices: &[usize],
    arrow: &str,
    count_fn: impl Fn(usize) -> usize,
) {
    let Some(&first_idx) = indices.first() else {
        return;
    };
    let first_status = app.status_id(first_idx).to_string();
    let accent = app.config.colors.task_status(&first_status);

    let block = Block::default()
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(accent));
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let mut lines = vec![Line::from(Span::styled(
        arrow.to_string(),
        Style::default().fg(accent).add_modifier(Modifier::BOLD),
    ))];

    for &idx in indices {
        if lines.len() as u16 >= inner.height {
            break;
        }
        let status = app.status_id(idx).to_string();
        let status_accent = app.config.colors.task_status(&status);
        let count = count_fn(idx);
        let suffix = format!(" ({count})");
        let label_budget = (inner.width as usize).saturating_sub(suffix.len());
        let label: String = task_status_label(&app.config, &status)
            .chars()
            .take(label_budget)
            .collect();
        lines.push(Line::from(Span::styled(
            format!("{label}{suffix}"),
            Style::default().fg(status_accent),
        )));
    }

    f.render_widget(Paragraph::new(lines).alignment(Alignment::Center), inner);
}

fn render_board(f: &mut Frame, area: Rect, app: &App) {
    let slots = compute_column_slots(app, app.selected_column);
    let rects = layout_column_slots(area, &slots);

    for (i, (rect, slot)) in rects.iter().zip(slots.iter()).enumerate() {
        match slot {
            ColumnSlot::Full(col_idx) => {
                render_column(f, *rect, app, *col_idx, app.status_id(*col_idx));
            }
            ColumnSlot::Peek(indices) => {
                let arrow = if i == 0 { "\u{25c0}" } else { "\u{25b6}" };
                render_peek_column(f, *rect, app, indices, arrow, |idx| {
                    app.tasks_in_column(idx).len()
                });
            }
        }
    }
}

fn render_column(f: &mut Frame, area: Rect, app: &App, col_idx: usize, status: &str) {
    let tasks = app.tasks_in_column(col_idx);
    let accent = app.config.colors.task_status(status);
    let is_focused_column = col_idx == app.selected_column;

    let border_style = if is_focused_column {
        Style::default().fg(accent).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let title = Line::from(vec![
        Span::styled(
            format!(" {} ", task_status_label(&app.config, status)),
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("({}) ", tasks.len()),
            Style::default().fg(app.config.colors.text_muted),
        ),
    ]);

    let block = Block::default()
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(title);

    let inner = block.inner(area);
    f.render_widget(block, area);

    if tasks.is_empty() {
        let empty = Paragraph::new("\u{2014} empty \u{2014}")
            .alignment(Alignment::Center)
            .style(Style::default().fg(app.config.colors.text_muted));
        f.render_widget(
            empty,
            Rect {
                x: inner.x,
                y: inner.y,
                width: inner.width,
                height: 1,
            },
        );
        return;
    }

    let layout = app.config.task_card;
    let height = card_height(&layout);
    let visible = (inner.height / height).max(1) as usize;
    let selected_row = if is_focused_column { app.selected_row } else { usize::MAX };
    let start = if is_focused_column && selected_row >= visible {
        selected_row + 1 - visible
    } else {
        0
    };
    let end = (start + visible).min(tasks.len());

    let mut y = inner.y;
    for (row_idx, task) in tasks.iter().enumerate().skip(start).take(end.saturating_sub(start)) {
        if y + height > inner.y + inner.height {
            break;
        }
        let card_area = Rect {
            x: inner.x,
            y,
            width: inner.width,
            height,
        };
        let selected = is_focused_column && row_idx == selected_row;
        render_task_card(f, card_area, task, selected, &layout, &app.config.colors, None);
        y += height;
    }
}

/// 2 border rows, 1 title row (always shown), plus one row per enabled
/// field group — so a config with everything off renders the leanest
/// possible card (just the title), and one with everything on renders
/// the fullest.
pub fn card_height(layout: &TaskCardLayout) -> u16 {
    let mut h: u16 = 3; // 2 borders + title
    if layout.show_priority || layout.show_id_suffix || layout.show_time_limit || layout.show_time_left {
        h += 1;
    }
    if layout.show_description {
        h += 1;
    }
    if layout.show_time_left_bar {
        h += 1;
    }
    h
}

/// `project_tag`, when set, renders a `[project name]` chip on the meta
/// line — used by the unified all-projects board to disambiguate cards.
///
/// The card's border stays neutral (muted, or bold/double when
/// selected) rather than priority-colored — priority is already called
/// out on the meta line's `●` chip, so coloring the border too would be
/// redundant.
pub fn render_task_card(
    f: &mut Frame,
    area: Rect,
    task: &TaskView,
    selected: bool,
    layout: &TaskCardLayout,
    colors: &Colors,
    project_tag: Option<&str>,
) {
    let accent = colors.priority(&task.priority);

    let border_style = if selected {
        Style::default()
            .fg(colors.text_primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(colors.text_muted)
    };
    let title_style = if selected {
        Style::default()
            .fg(colors.text_primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };

    let marker = if selected { "\u{25b8}" } else { " " };

    let block = Block::default()
        .border_type(if selected {
            BorderType::Double
        } else {
            BorderType::Rounded
        })
        .borders(Borders::ALL)
        .border_style(border_style);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut row = inner.y;

    let title_line = Paragraph::new(Line::from(vec![
        Span::raw(marker),
        Span::styled(truncate(&task.title, inner.width as usize), title_style),
    ]));
    f.render_widget(
        title_line,
        Rect {
            x: inner.x,
            y: row,
            width: inner.width,
            height: 1,
        },
    );
    row += 1;

    let show_meta = layout.show_priority
        || layout.show_id_suffix
        || layout.show_time_limit
        || layout.show_time_left
        || project_tag.is_some();
    if row < inner.y + inner.height && show_meta {
        let mut spans: Vec<Span<'static>> = Vec::new();
        let push_part = |spans: &mut Vec<Span<'static>>, text: String, color: Color| {
            if !spans.is_empty() {
                spans.push(Span::raw("   "));
            }
            spans.push(Span::styled(text, Style::default().fg(color)));
        };

        if let Some(tag) = project_tag {
            push_part(&mut spans, format!("[{tag}]"), accent);
        }
        if layout.show_priority {
            push_part(&mut spans, format!("\u{25cf} {}", priority_label(&task.priority)), accent);
        }
        if layout.show_time_limit {
            if let Some(h) = task.time_limit_hours {
                push_part(&mut spans, format!("\u{23F1} {h}h"), accent);
            }
        }
        if layout.show_time_left {
            if let Some(tl) = time_left(&task.end_date) {
                let (label, color) = time_left_tag(tl, colors);
                push_part(&mut spans, label, color);
            }
        }
        if layout.show_id_suffix {
            push_part(&mut spans, format!("#{}", task.short_id()), accent);
        }

        if !spans.is_empty() {
            let mut line_spans = vec![Span::raw(" ")];
            line_spans.extend(spans);
            let meta_line = Paragraph::new(Line::from(line_spans));
            f.render_widget(
                meta_line,
                Rect {
                    x: inner.x,
                    y: row,
                    width: inner.width,
                    height: 1,
                },
            );
            row += 1;
        }
    }

    if row < inner.y + inner.height && layout.show_description {
        let desc = task
            .description
            .clone()
            .unwrap_or_else(|| "No description".to_string());
        let desc_line = Paragraph::new(Line::from(Span::styled(
            format!(" {}", truncate(&desc, layout.description_max_chars.min(inner.width as usize))),
            Style::default().fg(colors.text_muted),
        )));
        f.render_widget(
            desc_line,
            Rect {
                x: inner.x,
                y: row,
                width: inner.width,
                height: 1,
            },
        );
    }

    if row < inner.y + inner.height && layout.show_time_left_bar {
        render_time_left_row(
            f,
            Rect {
                x: inner.x,
                y: row,
                width: inner.width,
                height: 1,
            },
            task,
            colors,
        );
    }
}

/// Builds a `Line` for `value` with the character at `cursor` rendered in
/// reverse video (a visible block cursor), rather than always appending
/// a `█` at the end regardless of actual cursor position. Shared with
/// the task form modal and the search box for their text fields.
pub(crate) fn cursor_line(value: &str, cursor: usize, base_style: Style) -> Line<'static> {
    let chars: Vec<char> = value.chars().collect();

    if chars.is_empty() {
        return Line::from(Span::styled(
            " ".to_string(),
            base_style.add_modifier(Modifier::REVERSED),
        ));
    }

    let mut spans = Vec::with_capacity(chars.len() + 1);
    for (i, c) in chars.iter().enumerate() {
        let style = if i == cursor {
            base_style.add_modifier(Modifier::REVERSED)
        } else {
            base_style
        };
        spans.push(Span::styled(c.to_string(), style));
    }
    if cursor >= chars.len() {
        spans.push(Span::styled(
            " ".to_string(),
            base_style.add_modifier(Modifier::REVERSED),
        ));
    }
    Line::from(spans)
}

fn truncate(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{truncated}\u{2026}")
    }
}

/// A short block-bar showing fraction of the last 24h remaining, e.g.
/// "▰▰▰▱▱". Only meaningful for `TimeLeft::Hours`.
fn time_left_bar(hours: f64) -> String {
    const WIDTH: usize = 5;
    let frac = (hours / 24.0).clamp(0.0, 1.0);
    let filled = (frac * WIDTH as f64).round() as usize;
    format!(
        "{}{}",
        "\u{25B0}".repeat(filled),
        "\u{25B1}".repeat(WIDTH - filled)
    )
}

/// Renders a `TimeLeft` as (label, color): a plain "Nd left" tag once
/// there's more than a day of runway, otherwise a countdown bar colored
/// green/yellow/red by urgency.
fn time_left_tag(tl: TimeLeft, colors: &Colors) -> (String, Color) {
    match tl {
        TimeLeft::Days(d) => (format!("{d}d left"), colors.text_muted),
        TimeLeft::Hours(h) if h < 4.0 => {
            (format!("{} {}h left", time_left_bar(h), h.round() as i64), colors.time_left_danger)
        }
        TimeLeft::Hours(h) if h < 12.0 => {
            (format!("{} {}h left", time_left_bar(h), h.round() as i64), colors.time_left_warn)
        }
        TimeLeft::Hours(h) => {
            (format!("{} {}h left", time_left_bar(h), h.round() as i64), colors.time_left_ok)
        }
        TimeLeft::Overdue => ("\u{26A0} OVERDUE".to_string(), colors.time_left_danger),
    }
}

/// Full-width "hours left" progress bar for the bottom row of a task
/// card. Only draws anything once under 24h remain (over a day out, the
/// "Nd left" tag on the meta line already covers it) — otherwise the row
/// is simply left blank, so enabling this never adds noise to far-off
/// tasks.
fn render_time_left_row(f: &mut Frame, area: Rect, task: &TaskView, colors: &Colors) {
    let width = area.width as usize;
    if width == 0 {
        return;
    }

    let (fill_frac, color, suffix) = match time_left(&task.end_date) {
        Some(TimeLeft::Hours(h)) if h < 4.0 => (h / 24.0, colors.time_left_danger, format!(" {}h left", h.round() as i64)),
        Some(TimeLeft::Hours(h)) if h < 12.0 => (h / 24.0, colors.time_left_warn, format!(" {}h left", h.round() as i64)),
        Some(TimeLeft::Hours(h)) => (h / 24.0, colors.time_left_ok, format!(" {}h left", h.round() as i64)),
        Some(TimeLeft::Overdue) => (0.0, colors.time_left_danger, " OVERDUE".to_string()),
        // Days out, or no end_date at all: nothing to draw on this row.
        Some(TimeLeft::Days(_)) | None => return,
    };

    let suffix: String = if suffix.chars().count() >= width {
        suffix.chars().take(width).collect()
    } else {
        suffix
    };
    let bar_width = width.saturating_sub(suffix.chars().count());
    let filled = ((fill_frac.clamp(0.0, 1.0)) * bar_width as f64).round() as usize;
    let filled = filled.min(bar_width);

    let mut spans = Vec::new();
    if filled > 0 {
        spans.push(Span::styled("\u{2588}".repeat(filled), Style::default().fg(color)));
    }
    if bar_width > filled {
        spans.push(Span::styled(
            "\u{2591}".repeat(bar_width - filled),
            Style::default().fg(Color::DarkGray),
        ));
    }
    spans.push(Span::styled(suffix, Style::default().fg(color)));

    f.render_widget(Paragraph::new(Line::from(spans)), area);
}
