// crates/tui/src/ui/all_tasks.rs

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::app::{App, TASK_COLUMNS};
use crate::keymap::Action;
use crate::ui::tasks::{card_height, render_task_card};
use crate::ui::theme::task_status_label;

pub fn render(f: &mut Frame, app: &App) {
    let size = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(3), Constraint::Length(2)])
        .split(size);

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            " \u{1F4CA} All Projects \u{2014} Tasks ",
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("({} total)", app.all_tasks.len()),
            Style::default().fg(app.config.colors.text_muted),
        ),
    ]));
    f.render_widget(header, chunks[0]);

    render_board(f, chunks[1], app);

    let footer_text = app.status_message.clone().unwrap_or_else(|| {
        format!(
            " {}/{} column   {}/{} card   {} advance   {} edit   {} view   {} delete   {} back to projects   {} quit",
            app.config.keymap.hint(Action::MoveLeft),
            app.config.keymap.hint(Action::MoveRight),
            app.config.keymap.hint(Action::MoveUp),
            app.config.keymap.hint(Action::MoveDown),
            app.config.keymap.hint(Action::Confirm),
            app.config.keymap.hint(Action::Edit),
            app.config.keymap.hint(Action::ViewDetail),
            app.config.keymap.hint(Action::Delete),
            app.config.keymap.hint(Action::Back),
            app.config.keymap.hint(Action::Quit),
        )
    });
    let footer =
        Paragraph::new(footer_text).style(Style::default().fg(app.config.colors.text_muted));
    f.render_widget(footer, chunks[2]);
}

fn render_board(f: &mut Frame, area: Rect, app: &App) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(25); 4])
        .split(area);

    for (col_idx, status) in TASK_COLUMNS.iter().enumerate() {
        render_column(f, columns[col_idx], app, col_idx, status);
    }
}

fn render_column(f: &mut Frame, area: Rect, app: &App, col_idx: usize, status: &str) {
    let tasks = app.all_tasks_in_column(col_idx);
    let accent = app.config.colors.task_status(status);
    let is_focused_column = col_idx == app.all_selected_column;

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
    let selected_row = if is_focused_column {
        app.all_selected_row
    } else {
        usize::MAX
    };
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
        let project_tag = app.project_name(task.project_id);
        render_task_card(
            f,
            card_area,
            task,
            selected,
            &layout,
            &app.config.colors,
            Some(&project_tag),
        );
        y += height;
    }
}
