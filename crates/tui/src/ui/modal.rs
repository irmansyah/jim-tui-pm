// crates/tui/src/ui/modal.rs
//! Centered modal overlays: delete confirmation (bug #2) and the
//! full task-detail view (bug #3). Both are drawn on top of whatever
//! screen is active — see `ui::draw`.

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
    Frame,
};

use crate::calendar::month_grid;
use chrono::Datelike;
use crate::app::{InputMode,App, PendingDelete};
use crate::ui::theme::{priority_label, task_status_label};

/// A rect centered within `area`, sized as a percentage of its width and
/// height. Standard ratatui popup-centering pattern.
fn centered_rect(area: Rect, width_pct: u16, height_pct: u16) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - height_pct) / 2),
            Constraint::Percentage(height_pct),
            Constraint::Percentage((100 - height_pct) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - width_pct) / 2),
            Constraint::Percentage(width_pct),
            Constraint::Percentage((100 - width_pct) / 2),
        ])
        .split(vertical[1])[1]
}

const DANGER: Color = Color::Rgb(240, 90, 90);

pub fn render_confirm_delete(f: &mut Frame, app: &App) {
    let Some(pending) = &app.pending_delete else {
        return;
    };
    let (kind, name) = match pending {
        PendingDelete::Project { name, .. } => ("project", name.clone()),
        PendingDelete::Task { title, .. } => ("task", title.clone()),
    };

    let area = centered_rect(f.area(), 56, 30);
    f.render_widget(Clear, area);

    let block = Block::default()
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DANGER))
        .title(Span::styled(
            " Confirm delete ",
            Style::default().fg(DANGER).add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let text = vec![
        Line::from(Span::styled(
            format!("Delete {kind} \"{name}\"?"),
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "This cannot be undone.",
            Style::default().fg(app.config.colors.text_muted),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "[y] ",
                Style::default().fg(DANGER).add_modifier(Modifier::BOLD),
            ),
            Span::raw("confirm    "),
            Span::styled(
                "[n/Esc] ",
                Style::default()
                    .fg(app.config.colors.text_primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("cancel"),
        ]),
    ];
    let para = Paragraph::new(text)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    f.render_widget(para, inner);
}

pub fn render_task_detail(f: &mut Frame, app: &App) {
    let Some(task) = &app.viewing_task else {
        return;
    };

    let area = centered_rect(f.area(), 72, 70);
    f.render_widget(Clear, area);

    let accent = app.config.colors.priority(&task.priority);
    let project_name = app.project_name(task.project_id);

    let block = Block::default()
        .border_type(BorderType::Double)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(accent).add_modifier(Modifier::BOLD))
        .title(Span::styled(
            format!(" {} ", task.title),
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let muted = Style::default().fg(app.config.colors.text_muted);

    let mut lines = vec![
        Line::from(vec![
            Span::styled("Project:     ", muted),
            Span::raw(project_name),
        ]),
        Line::from(vec![
            Span::styled("Status:      ", muted),
            Span::styled(
                task_status_label(&task.status),
                Style::default().fg(app.config.colors.task_status(&task.status)),
            ),
        ]),
        Line::from(vec![
            Span::styled("Priority:    ", muted),
            Span::styled(priority_label(&task.priority), Style::default().fg(accent)),
        ]),
        Line::from(vec![
            Span::styled("Time limit:  ", muted),
            Span::raw(
                task.time_limit_hours
                    .map(|h| format!("{h}h"))
                    .unwrap_or_else(|| "none".to_string()),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled("Description:", muted)),
        Line::from(Span::styled(
            task.description
                .clone()
                .unwrap_or_else(|| "No description".to_string()),
            Style::default().fg(app.config.colors.text_primary),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("Created:     ", muted),
            Span::raw(task.created_at.clone()),
        ]),
        Line::from(vec![
            Span::styled("Updated:     ", muted),
            Span::raw(task.updated_at.clone()),
        ]),
        Line::from(vec![Span::styled("ID:          ", muted), Span::raw(task.id.to_string())]),
        Line::from(vec![
            Span::styled("Start:       ", muted),
            Span::raw(task.start_date.clone().unwrap_or_else(|| "not set".to_string())),
        ]),
        Line::from(vec![
            Span::styled("End:         ", muted),
            Span::raw(task.end_date.clone().unwrap_or_else(|| "not set".to_string())),
        ]),
    ];
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Esc/Backspace/Enter to close",
        muted,
    )));

    let para = Paragraph::new(lines).wrap(Wrap { trim: true });
    f.render_widget(para, inner);
}

/// Renders the day-grid + hour picker for the task wizard's start/end
/// date steps.
pub fn render_calendar(f: &mut Frame, app: &App) {
    let area = centered_rect(f.area(), 46, 55);
    f.render_widget(Clear, area);

    let label = match app.input_mode {
        InputMode::TaskStartDate => "Start date",
        InputMode::TaskEndDate => "End date",
        _ => "Date",
    };

    let block = Block::default()
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(app.config.colors.text_primary))
        .title(Span::styled(
            format!(" {label} \u{2014} \u{2190}\u{2192}\u{2191}\u{2193} navigate, Tab hour, PgUp/PgDn month, c skip "),
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let cal = app.calendar;
    let year = cal.cursor_date.year();
    let month = cal.cursor_date.month();

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // month/year header
            Constraint::Length(1), // weekday header
            Constraint::Min(6),    // day grid
            Constraint::Length(1), // spacer
            Constraint::Length(1), // hour readout
        ])
        .split(inner);

    let month_name = cal.cursor_date.format("%B %Y").to_string();
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            month_name,
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        )))
        .alignment(Alignment::Center),
        sections[0],
    );

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "Mo Tu We Th Fr Sa Su",
            Style::default().fg(app.config.colors.text_muted),
        )))
        .alignment(Alignment::Center),
        sections[1],
    );

    let cells = month_grid(year, month);
    let weeks = cells.chunks(7);
    let mut y = sections[2].y;
    for week in weeks {
        if y >= sections[2].y + sections[2].height {
            break;
        }
        let mut spans = Vec::new();
        for day in week {
            match day {
                Some(d) => {
                    let is_selected = *d == cal.cursor_date.day() && !cal.picking_hour;
                    let style = if is_selected {
                        Style::default()
                            .fg(Color::Black)
                            .bg(app.config.colors.text_primary)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(app.config.colors.text_primary)
                    };
                    spans.push(Span::styled(format!("{:>2} ", d), style));
                }
                None => spans.push(Span::raw("   ")),
            }
        }
        f.render_widget(
            Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
            Rect { x: sections[2].x, y, width: sections[2].width, height: 1 },
        );
        y += 1;
    }

    let hour_style = if cal.picking_hour {
        Style::default()
            .fg(Color::Black)
            .bg(app.config.colors.text_primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(app.config.colors.text_muted)
    };
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("Hour: ", Style::default().fg(app.config.colors.text_muted)),
            Span::styled(format!("{:02}:00", cal.cursor_hour), hour_style),
        ]))
        .alignment(Alignment::Center),
        sections[4],
    );
}

/// The "choose a task to edit" popup — a flat scrollable list regardless
/// of which board it was opened from.
pub fn render_task_picker(f: &mut Frame, app: &App) {
    let area = centered_rect(f.area(), 60, 60);
    f.render_widget(Clear, area);

    let block = Block::default()
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(app.config.colors.text_primary))
        .title(Span::styled(
            " Edit task \u{2014} choose one (Enter to edit, Esc to cancel) ",
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    if app.task_picker.is_empty() {
        let empty = Paragraph::new("No tasks to edit")
            .alignment(Alignment::Center)
            .style(Style::default().fg(app.config.colors.text_muted));
        f.render_widget(empty, inner);
        return;
    }

    let visible = inner.height as usize;
    let start = if app.task_picker_selected >= visible {
        app.task_picker_selected + 1 - visible
    } else {
        0
    };

    let mut y = inner.y;
    for (i, task) in app
        .task_picker
        .iter()
        .enumerate()
        .skip(start)
        .take(visible)
    {
        let selected = i == app.task_picker_selected;
        let marker = if selected { "\u{25b8} " } else { "  " };
        let style = if selected {
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };
        let accent = app.config.colors.task_status(&task.status);
        let line = Line::from(vec![
            Span::styled(format!("{marker}{}", task.title), style),
            Span::styled(
                format!("  [{}]", task_status_label(&task.status)),
                Style::default().fg(accent),
            ),
        ]);
        f.render_widget(
            Paragraph::new(line),
            Rect { x: inner.x, y, width: inner.width, height: 1 },
        );
        y += 1;
        if y >= inner.y + inner.height {
            break;
        }
    }
}
