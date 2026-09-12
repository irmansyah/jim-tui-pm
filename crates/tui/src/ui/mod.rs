// crates/tui/src/ui/mod.rs
mod all_tasks;
mod modal;
mod projects;
pub mod tasks;
pub mod theme;

use ratatui::Frame;

use crate::app::{App, InputMode, Screen};

pub fn draw(f: &mut Frame, app: &App) {
    match app.screen {
        Screen::Projects => projects::render(f, app),
        Screen::Tasks => tasks::render(f, app),
        Screen::AllTasks => all_tasks::render(f, app),
    }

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
