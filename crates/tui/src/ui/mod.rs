// crates/tui/src/ui/mod.rs
mod all_tasks;
mod modal;
mod projects;
pub mod tasks;
pub mod theme;

use ratatui::{
    layout::{Alignment, Rect},
    style::Style,
    widgets::Paragraph,
    Frame,
};

use crate::app::{App, InputMode, Screen};
use crate::datetime::clock_string;

pub fn draw(f: &mut Frame, app: &App) {
    match app.screen {
        Screen::Projects => projects::render(f, app),
        Screen::Tasks => tasks::render(f, app),
        Screen::AllTasks => all_tasks::render(f, app),
    }

    render_clock(f, app);

    match app.input_mode {
        InputMode::ConfirmDelete => modal::render_confirm_delete(f, app),
        InputMode::TaskDetail => modal::render_task_detail(f, app),
        InputMode::TaskForm => modal::render_task_form(f, app),
        InputMode::TaskFormCalendar => modal::render_calendar(f, app),
        InputMode::TaskPicker => modal::render_task_picker(f, app),
        InputMode::Help => modal::render_help(f, app),
        _ => {}
    }
}

/// Small clock badge pinned to the top-right corner, drawn over whatever
/// screen is active. `run_app`'s ~200ms redraw loop keeps it ticking
/// without needing its own timer.
fn render_clock(f: &mut Frame, app: &App) {
    let area = f.area();
    if area.width == 0 || area.height == 0 {
        return;
    }
    let text = format!("{} ", clock_string());
    let width = (text.chars().count() as u16).min(area.width);
    let rect = Rect {
        x: area.width - width,
        y: 0,
        width,
        height: 1,
    };
    let clock = Paragraph::new(text)
        .alignment(Alignment::Right)
        .style(Style::default().fg(app.config.colors.text_muted));
    f.render_widget(clock, rect);
}
