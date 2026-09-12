// crates/tui/src/ui/tasks.rs
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::app::{App, TASK_COLUMNS};
use crate::config::{Colors, TaskCardLayout};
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

    let header = Paragraph::new(Line::from(vec![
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
    ]));
    f.render_widget(header, chunks[0]);

    render_board(f, chunks[1], app);

    let footer_text = app.status_message.clone().unwrap_or_else(|| {
        format!(
            " {}/{} column   {}/{} card   {} advance   {} new   {} edit   {} task list   {} view   {} delete   {} back   {} quit",
            app.config.keymap.hint(crate::keymap::Action::MoveLeft),
            app.config.keymap.hint(crate::keymap::Action::MoveRight),
            app.config.keymap.hint(crate::keymap::Action::MoveUp),
            app.config.keymap.hint(crate::keymap::Action::MoveDown),
            app.config.keymap.hint(crate::keymap::Action::Confirm),
            app.config.keymap.hint(crate::keymap::Action::New),
            app.config.keymap.hint(crate::keymap::Action::Edit),
            app.config.keymap.hint(crate::keymap::Action::PickTask),
            app.config.keymap.hint(crate::keymap::Action::ViewDetail),
            app.config.keymap.hint(crate::keymap::Action::Delete),
            app.config.keymap.hint(crate::keymap::Action::Back),
            app.config.keymap.hint(crate::keymap::Action::Quit),
        )
    });
    let footer =
        Paragraph::new(footer_text).style(Style::default().fg(app.config.colors.text_muted));
    f.render_widget(footer, chunks[2]);
}

fn render_board(f: &mut Frame, area: Rect, app: &App) {
    let col_constraints = [
        Constraint::Percentage(25),
        Constraint::Percentage(25),
        Constraint::Percentage(25),
        Constraint::Percentage(25),
    ];
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(col_constraints)
        .split(area);

    for (col_idx, status) in TASK_COLUMNS.iter().enumerate() {
        render_column(f, columns[col_idx], app, col_idx, status);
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
            format!(" {} ", task_status_label(status)),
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

pub fn card_height(layout: &TaskCardLayout) -> u16 {
    let mut h: u16 = 3; // 2 borders + title
    if layout.show_priority || layout.show_id_suffix || layout.show_time_limit {
        h += 1;
    }
    if layout.show_description {
        h += 1;
    }
    h
}

/// `project_tag`, when set, renders a `[project name]` chip on the meta
/// line — used by the unified all-projects board to disambiguate cards.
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
        Style::default().fg(accent).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(accent)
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

    let show_meta = layout.show_priority || layout.show_id_suffix || layout.show_time_limit || project_tag.is_some();
    if row < inner.y + inner.height && show_meta {
        let mut parts = Vec::new();
        if let Some(tag) = project_tag {
            parts.push(format!("[{tag}]"));
        }
        if layout.show_priority {
            parts.push(format!("\u{25cf} {}", priority_label(&task.priority)));
        }
        if layout.show_time_limit {
            if let Some(h) = task.time_limit_hours {
                parts.push(format!("\u{23F1} {h}h"));
            }
        }
        if layout.show_id_suffix {
            parts.push(format!("#{}", task.short_id()));
        }
        if !parts.is_empty() {
            let meta_line = Paragraph::new(Line::from(Span::styled(
                format!(" {}", truncate(&parts.join("   "), inner.width as usize)),
                Style::default().fg(accent),
            )));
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
}

/// Builds a `Line` for `value` with the character at `cursor` rendered in
/// reverse video. Shared with the task form modal for its text fields.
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
