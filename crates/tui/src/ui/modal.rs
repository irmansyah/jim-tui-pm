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

use crate::app::{App, PendingDelete};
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
    ];
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Esc/Backspace/Enter to close",
        muted,
    )));

    let para = Paragraph::new(lines).wrap(Wrap { trim: true });
    f.render_widget(para, inner);
}
