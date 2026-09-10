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

    // Modals overlay whichever screen is underneath — app.screen doesn't
    // change while ConfirmDelete/TaskDetail is up, only app.input_mode
    // does, so the board keeps rendering exactly as it was.
    match app.input_mode {
        InputMode::ConfirmDelete => modal::render_confirm_delete(f, app),
        InputMode::TaskDetail => modal::render_task_detail(f, app),
        _ => {}
    }
}
