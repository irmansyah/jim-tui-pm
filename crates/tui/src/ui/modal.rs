// crates/tui/src/ui/modal.rs
//! Centered modal overlays: delete confirmation, the full task-detail
//! view, the single-screen task create/edit form, its calendar
//! sub-popup, and the task picker list. All are drawn on top of
//! whatever screen is active — see `ui::draw`.

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
    Frame,
};

use chrono::{Datelike, NaiveDate, NaiveDateTime, Utc};
use crate::datetime::{format_dt, format_opt_dt};
use crate::{app::{App, PendingDelete, PriorityChoice, TaskDateField, TaskFormField}};
use crate::calendar::month_grid;
use crate::text_input::TextInput;
use crate::ui::theme::{priority_label, task_status_label};
use crate::keymap::Action;

/// Columns of left padding for form values, so they line up under the
/// label text (which is preceded by a 2-column focus marker).
const FORM_INDENT: u16 = 2;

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

/// Number of rows `text` occupies when greedily word-wrapped to `width`
/// columns (matches `Wrap { trim: true }` closely enough for layout
/// purposes). Honors explicit newlines and hard-breaks words longer than
/// the width. Always returns at least 1.
fn wrapped_height(text: &str, width: u16) -> u16 {
    let width = width.max(1) as usize;
    let mut total: usize = 0;

    for raw_line in text.split('\n') {
        let mut rows: usize = 1;
        let mut col: usize = 0;
        for word in raw_line.split_whitespace() {
            let mut len = word.chars().count();
            if col == 0 {
                // start of a row
            } else if col + 1 + len <= width {
                col += 1; // the space
            } else {
                rows += 1;
                col = 0;
            }
            // Hard-break words longer than a full row.
            while len > width {
                rows += 1;
                len -= width;
            }
            col += len;
        }
        total += rows;
    }

    total.max(1).min(u16::MAX as usize) as u16
}

/// Places the real terminal cursor at (x, y). The terminal's cursor
/// style (set to a bar in `main.rs`) then draws the thin caret.
///
/// ratatui 0.28 exposes this as `Frame::set_cursor`; on newer versions
/// replace the body with `f.set_cursor_position((x, y))`.
#[allow(deprecated)]
fn place_cursor(f: &mut Frame, x: u16, y: u16) {
    f.set_cursor(x, y);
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

    // The task title lives inside the modal body (below the top border)
    // so it can wrap across multiple lines; the border only carries a
    // short static label.
    let block = Block::default()
        .border_type(BorderType::Double)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(accent).add_modifier(Modifier::BOLD))
        .title(Span::styled(
            " Task ",
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    // Horizontal padding so text doesn't touch the border.
    let inner = Rect {
        x: inner.x.saturating_add(1),
        y: inner.y,
        width: inner.width.saturating_sub(2),
        height: inner.height,
    };

    // Title height: wrapped rows, capped so the details always stay
    // visible (at most half of the modal's inner height).
    let max_title_h = (inner.height / 2).max(1);
    let title_h = wrapped_height(&task.title, inner.width).min(max_title_h);

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(title_h), // title (wrapped)
            Constraint::Length(1),       // separator
            Constraint::Min(1),          // details
        ])
        .split(inner);

    let title_para = Paragraph::new(Line::from(Span::styled(
        task.title.clone(),
        Style::default()
            .fg(app.config.colors.text_primary)
            .add_modifier(Modifier::BOLD),
    )))
    .wrap(Wrap { trim: true });
    f.render_widget(title_para, sections[0]);

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "\u{2500}".repeat(sections[1].width as usize),
            Style::default().fg(accent),
        ))),
        sections[1],
    );

    let muted = Style::default().fg(app.config.colors.text_muted);
    let km = &app.config.keymap;

    let mut lines = vec![
        Line::from(vec![
            Span::styled("Project:     ", muted),
            Span::raw(project_name),
        ]),
        Line::from(vec![
            Span::styled("Status:      ", muted),
            Span::styled(
                task_status_label(&app.config, &task.status),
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
        Line::from(vec![
            Span::styled("Start:       ", muted),
            Span::raw(format_opt_dt(&task.start_date)),
        ]),
        Line::from(vec![
            Span::styled("End:         ", muted),
            Span::raw(format_opt_dt(&task.end_date)),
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
            Span::raw(format_dt(&task.created_at)),
        ]),
        Line::from(vec![
            Span::styled("Updated:     ", muted),
            Span::raw(format_dt(&task.updated_at)),
        ]),
        Line::from(vec![Span::styled("ID:          ", muted), Span::raw(task.id.to_string())]),
    ];
    lines.push(Line::from(""));
    if let Some(notice) = &app.detail_notice {
        lines.push(Line::from(Span::styled(
            notice.clone(),
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )));
    }
    lines.push(Line::from(Span::styled(
        format!(
            "{} copy title   {} edit   {}/Enter/{} close",
            km.hint(Action::CopyTitle),
            km.hint(Action::Edit),
            km.hint(Action::Back),
            km.hint(Action::ViewDetail),
        ),
        muted,
    )));

    let para = Paragraph::new(lines).wrap(Wrap { trim: true });
    f.render_widget(para, sections[2]);
}

/// Single-screen task form — every field visible and editable at once,
/// with Tab/Shift+Tab moving focus between them. Used for both create
/// and edit; `app.editing_task_id` picks the title prefix.
pub fn render_task_form(f: &mut Frame, app: &App) {
    let area = centered_rect(f.area(), 70, 60);
    f.render_widget(Clear, area);

    let title_prefix = if app.editing_task_id.is_some() {
        "Edit task"
    } else {
        "New task"
    };

    let block = Block::default()
        .border_type(BorderType::Double)
        .borders(Borders::ALL)
        .border_style(
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        )
        .title(Span::styled(
            format!(" {title_prefix} "),
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // title (label + up to 2 lines of text)
            Constraint::Length(5), // description (label + up to 4 lines of text)
            Constraint::Length(2), // priority
            Constraint::Length(2), // time limit
            Constraint::Length(1), // start date
            Constraint::Length(1), // end date
            Constraint::Min(1),    // spacer
            Constraint::Length(1), // hint
        ])
        .split(inner);

    render_form_label(f, rows[0], app, "Title", app.task_form_field == TaskFormField::Title);
    render_form_text(
        f,
        Rect { x: rows[0].x, y: rows[0].y + 1, width: rows[0].width, height: rows[0].height - 1 },
        app,
        &app.task_form.title,
        app.task_form_field == TaskFormField::Title,
    );

    render_form_label(
        f,
        rows[1],
        app,
        "Description",
        app.task_form_field == TaskFormField::Description,
    );
    render_form_text(
        f,
        Rect { x: rows[1].x, y: rows[1].y + 1, width: rows[1].width, height: rows[1].height - 1 },
        app,
        &app.task_form.description,
        app.task_form_field == TaskFormField::Description,
    );

    render_form_label(f, rows[2], app, "Priority", app.task_form_field == TaskFormField::Priority);
    render_priority_row(
        f,
        Rect { x: rows[2].x, y: rows[2].y + 1, width: rows[2].width, height: 1 },
        app,
    );

    render_form_label(
        f,
        rows[3],
        app,
        "Time limit (hours)",
        app.task_form_field == TaskFormField::TimeLimit,
    );
    render_time_limit_row(
        f,
        Rect { x: rows[3].x, y: rows[3].y + 1, width: rows[3].width, height: 1 },
        app,
    );

    render_date_row(
        f,
        rows[4],
        app,
        "Start date",
        app.task_form.start_date,
        app.task_form_field == TaskFormField::StartDate,
    );
    render_date_row(
        f,
        rows[5],
        app,
        "End date",
        app.task_form.end_date,
        app.task_form_field == TaskFormField::EndDate,
    );

    let muted = Style::default().fg(app.config.colors.text_muted);
    let hint = Paragraph::new(Line::from(Span::styled(
        "Tab/Shift+Tab field   Enter save (opens calendar on a date field)   c clear date   Esc cancel",
        muted,
    )));
    f.render_widget(hint, rows[7]);
}

fn render_form_label(f: &mut Frame, area: Rect, app: &App, label: &str, focused: bool) {
    let marker = if focused { "\u{25b8} " } else { "  " };
    let style = if focused {
        Style::default()
            .fg(app.config.colors.text_primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(app.config.colors.text_muted)
    };
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(format!("{marker}{label}"), style))),
        Rect { x: area.x, y: area.y, width: area.width, height: 1 },
    );
}

/// Renders a (possibly multi-row) text field. The text is hard-wrapped
/// by `TextInput::wrap` so the real terminal cursor can be placed at the
/// exact cell; when focused and the text is taller than `area`, the view
/// scrolls so the cursor row stays visible.
fn render_form_text(f: &mut Frame, area: Rect, app: &App, input: &TextInput, focused: bool) {
    if area.width <= FORM_INDENT || area.height == 0 {
        return;
    }
    let primary = Style::default().fg(app.config.colors.text_primary);
    let muted = Style::default().fg(app.config.colors.text_muted);
    let indent = " ".repeat(FORM_INDENT as usize);

    if !focused && input.value.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(format!("{indent}(empty)"), muted))),
            area,
        );
        return;
    }

    let wrapped = input.wrap((area.width - FORM_INDENT) as usize);
    let height = area.height as usize;
    let first = if focused {
        (wrapped.cursor_row + 1).saturating_sub(height)
    } else {
        0
    };

    let lines: Vec<Line> = wrapped
        .rows
        .iter()
        .skip(first)
        .take(height)
        .map(|r| Line::from(Span::styled(format!("{indent}{r}"), primary)))
        .collect();
    f.render_widget(Paragraph::new(lines), area);

    if focused {
        place_cursor(
            f,
            area.x + FORM_INDENT + wrapped.cursor_col as u16,
            area.y + (wrapped.cursor_row - first) as u16,
        );
    }
}

fn render_priority_row(f: &mut Frame, area: Rect, app: &App) {
    let chips = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(25); 4])
        .split(area);
    for (i, choice) in PriorityChoice::all().iter().enumerate() {
        let accent = app.config.colors.priority(choice.as_str());
        let selected = *choice == app.task_form.priority;
        let style = if selected {
            Style::default()
                .fg(Color::Black)
                .bg(accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(accent)
        };
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(format!(" {} ", choice.label()), style)))
                .alignment(Alignment::Center),
            chips[i],
        );
    }
}

fn render_time_limit_row(f: &mut Frame, area: Rect, app: &App) {
    let input = &app.task_form.time_limit_input;
    let primary = Style::default().fg(app.config.colors.text_primary);
    let muted = Style::default().fg(app.config.colors.text_muted);
    let focused = app.task_form_field == TaskFormField::TimeLimit;
    let indent = " ".repeat(FORM_INDENT as usize);

    let mut spans = vec![Span::raw(indent)];
    if input.value.is_empty() {
        spans.push(Span::styled("not set", muted));
    } else {
        spans.push(Span::styled(input.value.clone(), primary));
        spans.push(Span::styled(" hour(s)", muted));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);

    if focused {
        place_cursor(
            f,
            area.x + FORM_INDENT + input.cursor_display_col() as u16,
            area.y,
        );
    }
}

fn render_date_row(
    f: &mut Frame,
    area: Rect,
    app: &App,
    label: &str,
    value: Option<NaiveDateTime>,
    focused: bool,
) {
    let marker = if focused { "\u{25b8} " } else { "  " };
    let label_style = if focused {
        Style::default()
            .fg(app.config.colors.text_primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(app.config.colors.text_muted)
    };
    let value_text = value
        .map(|d| d.format("%Y-%m-%d %H:00").to_string())
        .unwrap_or_else(|| "not set".to_string());
    let value_style = if focused {
        Style::default()
            .fg(Color::Black)
            .bg(app.config.colors.text_primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(app.config.colors.text_primary)
    };
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(format!("{marker}{label}: "), label_style),
            Span::styled(value_text, value_style),
        ])),
        area,
    );
}

/// Renders the day-grid + hour picker sub-popup, opened from the task
/// form's Start/End date field.
pub fn render_calendar(f: &mut Frame, app: &App) {
    let area = centered_rect(f.area(), 46, 55);
    f.render_widget(Clear, area);

    let label = match app.calendar_target {
        Some(TaskDateField::Start) => "Start date",
        Some(TaskDateField::End) => "End date",
        None => "Date",
    };

    let block = Block::default()
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(app.config.colors.text_primary))
        .title(Span::styled(
            format!(" {label} \u{2014} \u{2190}\u{2192}\u{2191}\u{2193} navigate, Tab hour, PgUp/PgDn month, c clear "),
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
    let today = Utc::now().date_naive();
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
                    let is_past = NaiveDate::from_ymd_opt(year, month, *d)
                        .map(|date| date < today)
                        .unwrap_or(false);
                    let style = if is_selected {
                        Style::default()
                            .fg(Color::Black)
                            .bg(app.config.colors.text_primary)
                            .add_modifier(Modifier::BOLD)
                    } else if is_past {
                        Style::default()
                            .fg(app.config.colors.text_muted)
                            .add_modifier(Modifier::DIM)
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
/// of which board it was opened from. Selecting an entry opens the same
/// `render_task_form` that pressing Edit directly would.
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
                format!("  [{}]", task_status_label(&app.config, &task.status)),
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

/// Global keybinding reference, opened with `?` from any board. Two
/// columns: left covers navigation/boards, right covers the popups.
/// Static content — no scrolling — since it's meant to be skimmable at a
/// glance, not exhaustive documentation.
pub fn render_help(f: &mut Frame, app: &App) {
    let area = centered_rect(f.area(), 82, 82);
    f.render_widget(Clear, area);

    let km = &app.config.keymap;

    let block = Block::default()
        .border_type(BorderType::Double)
        .borders(Borders::ALL)
        .border_style(
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        )
        .title(Span::styled(
            " Keybindings \u{2014} press ? or Esc to close ",
            Style::default()
                .fg(app.config.colors.text_primary)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner);

    let muted = Style::default().fg(app.config.colors.text_muted);
    let heading = Style::default()
        .fg(app.config.colors.text_primary)
        .add_modifier(Modifier::BOLD);

    let row = |label: &str, keys: String| -> Line<'static> {
        Line::from(vec![
            Span::styled(format!("  {keys:<10}"), Style::default().fg(app.config.colors.text_primary)),
            Span::styled(label.to_string(), muted),
        ])
    };
    let fixed = |keys: &str, label: &str| -> Line<'static> {
        Line::from(vec![
            Span::styled(format!("  {keys:<10}"), Style::default().fg(app.config.colors.text_primary)),
            Span::styled(label.to_string(), muted),
        ])
    };

    let mut left = vec![
        Line::from(Span::styled("GLOBAL", heading)),
        row("Show/hide this help", km.hint(Action::Help)),
        row("Quit", km.hint(Action::Quit)),
        row("Search tasks", km.hint(Action::Search)),
        Line::from(""),
        Line::from(Span::styled("PROJECTS", heading)),
        row("Move selection", format!("{}/{}", km.hint(Action::MoveUp), km.hint(Action::MoveDown))),
        row("Open project", km.hint(Action::Confirm)),
        row("Open all-tasks board", km.hint(Action::AllTasks)),
        row("New project", km.hint(Action::New)),
        row("Edit project", km.hint(Action::Edit)),
        row("Delete project", km.hint(Action::Delete)),
        row("Cycle sort mode", km.hint(Action::CycleSort)),
        row("Reverse sort", km.hint(Action::ToggleSortReverse)),
        row("Reorder (Manual sort)", format!("{}/{}", km.hint(Action::ReorderUp), km.hint(Action::ReorderDown))),
        row("Refresh", km.hint(Action::Refresh)),
        Line::from(""),
        Line::from(Span::styled("TASK BOARDS", heading)),
        row("Move column", format!("{}/{}", km.hint(Action::MoveLeft), km.hint(Action::MoveRight))),
        row("Move card", format!("{}/{}", km.hint(Action::MoveUp), km.hint(Action::MoveDown))),
        row("Advance status", km.hint(Action::Confirm)),
        row("New task (project board)", km.hint(Action::New)),
        row("Edit selected task", km.hint(Action::Edit)),
        row("Pick a task to edit", km.hint(Action::PickTask)),
        row("View full detail", km.hint(Action::ViewDetail)),
        row("Delete task", km.hint(Action::Delete)),
        row("Back / refresh", format!("{}  {}", km.hint(Action::Back), km.hint(Action::Refresh))),
    ];

    let right = vec![
        Line::from(Span::styled("TASK FORM POPUP", heading)),
        fixed("Tab/Shift+Tab", "Move between fields"),
        fixed("Enter", "Open calendar (on a date) / Save"),
        fixed("\u{2190}/\u{2192} or h/l", "Change priority"),
        fixed("1-4", "Quick-pick priority"),
        fixed("c", "Clear a focused date field"),
        fixed("Esc", "Discard and close"),
        Line::from(""),
        Line::from(Span::styled("CALENDAR POPUP", heading)),
        fixed("\u{2190}\u{2192}\u{2191}\u{2193}", "Move day / hour"),
        fixed("Tab", "Toggle day \u{2194} hour picking"),
        fixed("PgUp/PgDn", "Change month"),
        fixed("c", "Clear this date"),
        fixed("Enter", "Confirm, return to form"),
        fixed("Esc", "Back to form (keeps other fields)"),
        Line::from(""),
        Line::from(Span::styled("TASK PICKER POPUP", heading)),
        fixed("\u{2191}/\u{2193}", "Move selection"),
        fixed("Enter", "Open in task form"),
        fixed("Esc", "Cancel"),
        Line::from(""),
        Line::from(Span::styled("DELETE CONFIRMATION", heading)),
        fixed("y / Enter", "Confirm delete"),
        fixed("n / Esc", "Cancel"),
        Line::from(""),
        Line::from(Span::styled("SEARCH BOX", heading)),
        fixed("Type", "Filter as you type (fuzzy)"),
        fixed("Enter", "Apply and keep filter active"),
        fixed("Esc", "Clear filter and close"),
        fixed("Tab", "Toggle include/exclude \"done\""),
        Line::from(""),
        Line::from(Span::styled("TASK DETAIL POPUP", heading)),
        fixed(&km.hint(Action::CopyTitle), "Copy title to clipboard"),
        fixed(&km.hint(Action::Edit), "Edit this task"),
        fixed(&format!("Esc/Enter/{}", km.hint(Action::ViewDetail)), "Close"),
    ];

    f.render_widget(Paragraph::new(left.drain(..).collect::<Vec<_>>()).wrap(Wrap { trim: false }), cols[0]);
    f.render_widget(Paragraph::new(right).wrap(Wrap { trim: false }), cols[1]);
}
