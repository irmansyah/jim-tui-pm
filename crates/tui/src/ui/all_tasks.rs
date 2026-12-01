// crates/tui/src/ui/all_tasks.rs

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::app::{App, InputMode};
use crate::keymap::Action;
use crate::ui::tasks::{
    card_height, compute_window, layout_window, render_task_card,
};
use crate::ui::theme::task_status_label;

pub fn render(f: &mut Frame, app: &App) {
    let size = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(3), Constraint::Length(2)])
        .split(size);

    let (win_start, win_count) = compute_window(app, app.all_selected_column);
    let total_columns = app.column_count();

    let mut header_spans = vec![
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
    ];
    if win_count < total_columns {
        header_spans.push(Span::styled(
            format!(
                "  \u{2194} panels {}\u{2013}{} of {}",
                win_start + 1,
                win_start + win_count,
                total_columns
            ),
            Style::default().fg(app.config.colors.text_muted),
        ));
    }
    if !app.search_query.value.is_empty() {
        let match_count: usize = (0..total_columns)
            .map(|i| app.all_tasks_in_column(i).len())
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
    if app.due_today_only {
        let due_count: usize = (0..total_columns)
            .map(|i| app.all_tasks_in_column(i).len())
            .sum();
        header_spans.push(Span::styled(
            format!("  \u{1F4C5} due today ({due_count})"),
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let hidden = app.hidden_column_count();
    if hidden > 0 {
        let text = if app.show_hidden_columns {
            "  showing hidden columns".to_string()
        } else {
            format!(
                "  {hidden} hidden ({} to show)",
                app.config.keymap.hint(Action::ToggleHiddenColumns)
            )
        };
        header_spans.push(Span::styled(
            text,
            Style::default().fg(app.config.colors.text_muted),
        ));
    }

    let header = Paragraph::new(Line::from(header_spans));
    f.render_widget(header, chunks[0]);

    render_board(f, chunks[1], app);

    let footer: Paragraph = if app.input_mode == InputMode::TaskSearch {
        let primary = Style::default().fg(app.config.colors.text_primary);
        let muted = Style::default().fg(app.config.colors.text_muted);
        let done_hint = if app.search_include_done {
            "Tab: exclude done"
        } else {
            "Tab: include done"
        };
        let col = app.search_query.cursor_display_col() as u16;
        #[allow(deprecated)]
        f.set_cursor(chunks[2].x + 9 + col, chunks[2].y); // 9 = width of " Search: "
        Paragraph::new(Line::from(vec![
            Span::styled(" Search: ", primary.add_modifier(Modifier::BOLD)),
            Span::styled(app.search_query.value.clone(), primary),
            Span::styled(format!("   {done_hint}   Enter apply, Esc clear"), muted),
        ]))
    } else {
        let footer_text = app.status_message.clone().unwrap_or_else(|| {
            format!(
                " {} search   {} help \u{2014} full keybinding list",
                app.config.keymap.hint(Action::Search),
                app.config.keymap.hint(Action::Help)
            )
        });
        Paragraph::new(footer_text).style(Style::default().fg(app.config.colors.text_muted))
    };
    f.render_widget(footer, chunks[2]);
}

fn render_board(f: &mut Frame, area: Rect, app: &App) {
    let (start, count) = compute_window(app, app.all_selected_column);
    let rects = layout_window(area, count);

    for (offset, rect) in rects.iter().enumerate() {
        let col_idx = start + offset;
        render_column(f, *rect, app, col_idx, app.status_id(col_idx));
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
            .alignment(ratatui::layout::Alignment::Center)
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
