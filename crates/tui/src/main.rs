// crates/tui/src/main.rs
mod app;
mod calendar;
mod config;
mod datetime;
mod fuzzy;
mod keymap;
mod models_ext;
mod text_input;
mod ui;

use std::io;
use std::time::Duration;

use chrono::{DateTime, NaiveDateTime, Utc};
use crossterm::{
    cursor::SetCursorStyle,
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use app::{App, InputMode, PendingDelete, PriorityChoice, Screen, TaskFormField};
use client::ApiClient;
use keymap::Action;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (config, config_source) = config::Config::load();
    match &config_source {
        Some(path) => eprintln!("pm-tui: loaded config from {}", path.display()),
        None => eprintln!("pm-tui: no config.json found, using built-in defaults"),
    }

    let base_url = std::env::var("PM_API_URL").unwrap_or_else(|_| config.api_base_url.clone());
    let client = ApiClient::new(base_url);
    let mut app = App::new(client, config);
    app.refresh_projects().await;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture, SetCursorStyle::SteadyBar)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal, &mut app).await;

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
        SetCursorStyle::DefaultUserShape
    )?;
    terminal.show_cursor()?;

    result
}

async fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> anyhow::Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                handle_key(app, key.code).await;
            }
        }

        if app.should_quit {
            break;
        }
    }
    Ok(())
}

async fn handle_key(app: &mut App, key: KeyCode) {
    match app.input_mode {
        InputMode::Normal => handle_normal_key(app, key).await,
        InputMode::NewProjectName => handle_new_project_name_key(app, key).await,
        InputMode::NewProjectDescription => handle_new_project_description_key(app, key).await,
        InputMode::TaskForm => handle_task_form_key(app, key).await,
        InputMode::TaskFormCalendar => handle_task_form_calendar_key(app, key).await,
        InputMode::ConfirmDelete => handle_confirm_delete_key(app, key).await,
        InputMode::TaskDetail => handle_task_detail_key(app, key).await,
        InputMode::TaskPicker => handle_task_picker_key(app, key).await,
        InputMode::TaskSearch => handle_task_search_key(app, key).await,
        InputMode::Help => handle_help_key(app, key).await,
    }
}

async fn handle_normal_key(app: &mut App, key: KeyCode) {
    match app.screen {
        Screen::Projects => handle_projects_normal_key(app, key).await,
        Screen::Tasks => handle_tasks_normal_key(app, key).await,
        Screen::AllTasks => handle_all_tasks_normal_key(app, key).await,
    }
}

async fn handle_projects_normal_key(app: &mut App, key: KeyCode) {
    let km = app.config.keymap.clone();

    if km.matches(Action::Quit, key) {
        app.should_quit = true;
        return;
    }
    if km.matches(Action::Help, key) {
        app.input_mode = InputMode::Help;
        return;
    }
    if km.matches(Action::MoveDown, key) {
        let len = app.display_projects().len();
        if len > 0 {
            app.selected_project = (app.selected_project + 1) % len;
        }
        return;
    }
    if km.matches(Action::MoveUp, key) {
        let len = app.display_projects().len();
        if len > 0 {
            app.selected_project = if app.selected_project == 0 {
                len - 1
            } else {
                app.selected_project - 1
            };
        }
        return;
    }
    if km.matches(Action::ReorderUp, key) {
        app.reorder_selected_project(-1);
        return;
    }
    if km.matches(Action::ReorderDown, key) {
        app.reorder_selected_project(1);
        return;
    }
    if km.matches(Action::CycleSort, key) {
        app.cycle_sort_mode();
        return;
    }
    if km.matches(Action::ToggleSortReverse, key) {
        app.toggle_sort_reverse();
        return;
    }
    if km.matches(Action::Confirm, key) {
        if app.current_project_id().is_some() {
            app.selected_column = 0;
            app.selected_row = 0;
            app.refresh_tasks().await;
            app.screen = Screen::Tasks;
        }
        return;
    }
    if km.matches(Action::AllTasks, key) {
        app.all_selected_column = 0;
        app.all_selected_row = 0;
        app.refresh_all_tasks().await;
        app.screen = Screen::AllTasks;
        return;
    }
    if km.matches(Action::New, key) {
        app.begin_new_project();
        return;
    }
    if km.matches(Action::Edit, key) {
        if let Some(project) = app
            .display_projects()
            .get(app.selected_project)
            .map(|p| (*p).clone())
        {
            app.begin_edit_project(&project);
        }
        return;
    }
    if km.matches(Action::Delete, key) {
        if let Some(project) = app
            .display_projects()
            .get(app.selected_project)
            .map(|p| (*p).clone())
        {
            app.pending_delete = Some(PendingDelete::Project {
                id: project.id,
                name: project.name,
            });
            app.input_mode = InputMode::ConfirmDelete;
        }
        return;
    }
    if km.matches(Action::Refresh, key) {
        app.refresh_projects().await;
    }
}

async fn handle_tasks_normal_key(app: &mut App, key: KeyCode) {
    let km = app.config.keymap.clone();

    if km.matches(Action::Quit, key) {
        app.should_quit = true;
        return;
    }
    if km.matches(Action::Search, key) {
        app.begin_search();
        return;
    }
    if km.matches(Action::ToggleDueToday, key) {
        app.toggle_due_today();
        return;
    }
    if km.matches(Action::ToggleHiddenColumns, key) {
        app.toggle_hidden_columns();
        return;
    }
    if km.matches(Action::Back, key) {
        // If a search filter is active, Esc clears it first;
        // a second Esc then leaves the board.
        if !app.search_query.value.is_empty() {
            app.clear_search();
            return;
        }
        app.screen = Screen::Projects;
        return;
    }
    if km.matches(Action::MoveLeft, key) {
        app.move_column_left();
        return;
    }
    if km.matches(Action::MoveRight, key) {
        app.move_column_right();
        return;
    }
    if km.matches(Action::MoveUp, key) {
        app.move_row_up();
        return;
    }
    if km.matches(Action::MoveDown, key) {
        app.move_row_down();
        return;
    }
    if km.matches(Action::Confirm, key) {
        if let Some(task) = app.selected_task().cloned() {
            let next_status = app.next_status(&task.status);
            if let Err(e) = app.client.update_task_status(task.id, next_status).await {
                app.status_message = Some(format!("Update failed: {e}"));
            }
            app.refresh_tasks().await;
            app.focus_task(task.id);
        }
        return;
    }
    if km.matches(Action::Regress, key) {
        if let Some(task) = app.selected_task().cloned() {
            let prev_status = app.prev_status(&task.status);
            if let Err(e) = app.client.update_task_status(task.id, prev_status).await {
                app.status_message = Some(format!("Update failed: {e}"));
            }
            app.refresh_tasks().await;
            app.focus_task(task.id);
        }
        return;
    }
    if km.matches(Action::New, key) {
        app.begin_new_task();
        return;
    }
    if km.matches(Action::Edit, key) {
        if let Some(task) = app.selected_task().cloned() {
            app.begin_edit_task(&task);
        }
        return;
    }
    if km.matches(Action::PickTask, key) {
        app.open_task_picker();
        return;
    }
    if km.matches(Action::ViewDetail, key) {
        if let Some(task) = app.selected_task().cloned() {
            app.viewing_task = Some(task);
            app.input_mode = InputMode::TaskDetail;
        }
        return;
    }
    if km.matches(Action::Delete, key) {
        if let Some(task) = app.selected_task() {
            app.pending_delete = Some(PendingDelete::Task {
                id: task.id,
                title: task.title.clone(),
            });
            app.input_mode = InputMode::ConfirmDelete;
        }
        return;
    }
    if km.matches(Action::Refresh, key) {
        app.refresh_tasks().await;
    }
}

/// The unified board intentionally has no "new task" binding — creating a
/// task always happens against a specific project, so that stays on the
/// per-project Tasks screen. Editing, advancing status, viewing detail,
/// picking, and deleting all work here the same as on that screen.
async fn handle_all_tasks_normal_key(app: &mut App, key: KeyCode) {
    let km = app.config.keymap.clone();

    if km.matches(Action::Quit, key) {
        app.should_quit = true;
        return;
    }
    if km.matches(Action::ToggleDueToday, key) {
        app.toggle_due_today();
        return;
    }
    if km.matches(Action::ToggleHiddenColumns, key) {
        app.toggle_hidden_columns();
        return;
    }
    if km.matches(Action::Back, key) {
        // If a search filter is active, Esc clears it first;
        // a second Esc then leaves the board.
        if !app.search_query.value.is_empty() {
            app.clear_search();
            return;
        }
        app.screen = Screen::Projects;
        return;
    }
    if km.matches(Action::MoveLeft, key) {
        app.move_all_column_left();
        return;
    }
    if km.matches(Action::MoveRight, key) {
        app.move_all_column_right();
        return;
    }
    if km.matches(Action::MoveUp, key) {
        app.move_all_row_up();
        return;
    }
    if km.matches(Action::MoveDown, key) {
        app.move_all_row_down();
        return;
    }
    if km.matches(Action::Confirm, key) {
        if let Some(task) = app.selected_all_task().cloned() {
            // let next_status = App::next_status(&task.status).to_string();
            let next_status = app.next_status(&task.status);
            if let Err(e) = app.client.update_task_status(task.id, next_status).await {
                app.status_message = Some(format!("Update failed: {e}"));
            }
            app.refresh_all_tasks().await;
            app.focus_all_task(task.id);
        }
        return;
    }
    if km.matches(Action::Regress, key) {
        if let Some(task) = app.selected_all_task().cloned() {
            let prev_status = app.prev_status(&task.status);
            if let Err(e) = app.client.update_task_status(task.id, prev_status).await {
                app.status_message = Some(format!("Update failed: {e}"));
            }
            app.refresh_all_tasks().await;
            app.focus_all_task(task.id);
        }
        return;
    }
    if km.matches(Action::Edit, key) {
        if let Some(task) = app.selected_all_task().cloned() {
            app.begin_edit_task(&task);
        }
        return;
    }
    if km.matches(Action::PickTask, key) {
        app.open_task_picker();
        return;
    }
    if km.matches(Action::ViewDetail, key) {
        if let Some(task) = app.selected_all_task().cloned() {
            app.viewing_task = Some(task);
            app.input_mode = InputMode::TaskDetail;
        }
        return;
    }
    if km.matches(Action::Delete, key) {
        if let Some(task) = app.selected_all_task() {
            app.pending_delete = Some(PendingDelete::Task {
                id: task.id,
                title: task.title.clone(),
            });
            app.input_mode = InputMode::ConfirmDelete;
        }
        return;
    }
    if km.matches(Action::Refresh, key) {
        app.refresh_all_tasks().await;
    }
}

async fn handle_new_project_name_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Enter => app.input_mode = InputMode::NewProjectDescription,
        KeyCode::Esc => {
            app.input_mode = InputMode::Normal;
            app.editing_project_id = None;
        }
        KeyCode::Backspace => app.new_project_form.name.backspace(),
        KeyCode::Delete => app.new_project_form.name.delete_forward(),
        KeyCode::Left => app.new_project_form.name.move_left(),
        KeyCode::Right => app.new_project_form.name.move_right(),
        KeyCode::Home => app.new_project_form.name.move_home(),
        KeyCode::End => app.new_project_form.name.move_end(),
        KeyCode::Char(c) => app.new_project_form.name.insert(c),
        _ => {}
    }
}

async fn handle_new_project_description_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Enter => {
            let name = app.new_project_form.name.value.trim().to_string();
            let description = app.new_project_form.description.value.trim().to_string();
            let description = if description.is_empty() {
                None
            } else {
                Some(description)
            };
            if !name.is_empty() {
                if let Some(project_id) = app.editing_project_id {
                    match app
                        .client
                        .update_project(project_id, Some(name), description, None)
                        .await
                    {
                        Ok(_) => app.status_message = Some("Project updated".to_string()),
                        Err(e) => app.status_message = Some(format!("Update failed: {e}")),
                    }
                } else {
                    match app.client.create_project(name, description).await {
                        Ok(_) => app.status_message = Some("Project created".to_string()),
                        Err(e) => app.status_message = Some(format!("Create failed: {e}")),
                    }
                }
                app.refresh_projects().await;
            }
            app.editing_project_id = None;
            app.input_mode = InputMode::Normal;
        }
        KeyCode::Esc => {
            app.input_mode = InputMode::Normal;
            app.editing_project_id = None;
        }
        KeyCode::Backspace => app.new_project_form.description.backspace(),
        KeyCode::Delete => app.new_project_form.description.delete_forward(),
        KeyCode::Left => app.new_project_form.description.move_left(),
        KeyCode::Right => app.new_project_form.description.move_right(),
        KeyCode::Home => app.new_project_form.description.move_home(),
        KeyCode::End => app.new_project_form.description.move_end(),
        KeyCode::Char(c) => app.new_project_form.description.insert(c),
        _ => {}
    }
}

// ---------------- Task form (single popup, all fields) ----------------
// Used for both "new task" (editing_task_id == None) and "edit task"
// (editing_task_id == Some(id)).

fn cancel_task_form(app: &mut App) {
    app.input_mode = InputMode::Normal;
    app.editing_task_id = None;
}

/// Tab/Shift+Tab move focus between the six fields; Enter either opens
/// the calendar (on a date field) or saves the whole form (everywhere
/// else); Esc discards the form and closes. Each field's own keys
/// (typing, priority left/right/1-4, digits for time limit, 'c' to clear
/// a date) only apply while that field has focus.
async fn handle_task_form_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => cancel_task_form(app),
        KeyCode::Tab => app.task_form_field = app.task_form_field.next(),
        KeyCode::BackTab => app.task_form_field = app.task_form_field.prev(),
        KeyCode::Enter => match app.task_form_field {
            TaskFormField::StartDate | TaskFormField::EndDate => app.open_date_picker(),
            _ => submit_task_form(app).await,
        },
        _ => match app.task_form_field {
            TaskFormField::Title => match key {
                KeyCode::Backspace => app.task_form.title.backspace(),
                KeyCode::Delete => app.task_form.title.delete_forward(),
                KeyCode::Left => app.task_form.title.move_left(),
                KeyCode::Right => app.task_form.title.move_right(),
                KeyCode::Home => app.task_form.title.move_home(),
                KeyCode::End => app.task_form.title.move_end(),
                KeyCode::Char(c) => app.task_form.title.insert(c),
                _ => {}
            },
            TaskFormField::Description => match key {
                KeyCode::Backspace => app.task_form.description.backspace(),
                KeyCode::Delete => app.task_form.description.delete_forward(),
                KeyCode::Left => app.task_form.description.move_left(),
                KeyCode::Right => app.task_form.description.move_right(),
                KeyCode::Home => app.task_form.description.move_home(),
                KeyCode::End => app.task_form.description.move_end(),
                KeyCode::Char(c) => app.task_form.description.insert(c),
                _ => {}
            },
            TaskFormField::Priority => match key {
                KeyCode::Left | KeyCode::Char('h') => {
                    app.task_form.priority = app.task_form.priority.prev();
                }
                KeyCode::Right | KeyCode::Char('l') => {
                    app.task_form.priority = app.task_form.priority.next();
                }
                KeyCode::Char('1') => app.task_form.priority = PriorityChoice::Low,
                KeyCode::Char('2') => app.task_form.priority = PriorityChoice::Medium,
                KeyCode::Char('3') => app.task_form.priority = PriorityChoice::High,
                KeyCode::Char('4') => app.task_form.priority = PriorityChoice::Urgent,
                _ => {}
            },
            TaskFormField::TimeLimit => match key {
                KeyCode::Char(c) if c.is_ascii_digit() => {
                    if app.task_form.time_limit_input.value.chars().count() < 3 {
                        app.task_form.time_limit_input.insert(c);
                    }
                }
                KeyCode::Backspace => app.task_form.time_limit_input.backspace(),
                KeyCode::Delete => app.task_form.time_limit_input.delete_forward(),
                KeyCode::Left => app.task_form.time_limit_input.move_left(),
                KeyCode::Right => app.task_form.time_limit_input.move_right(),
                KeyCode::Home => app.task_form.time_limit_input.move_home(),
                KeyCode::End => app.task_form.time_limit_input.move_end(),
                _ => {}
            },
            TaskFormField::StartDate | TaskFormField::EndDate => {
                if key == KeyCode::Char('c') {
                    app.clear_focused_date();
                }
            }
        },
    }
}

/// The calendar sub-popup opened from a date field. Esc here only backs
/// out to the form — it does not discard the rest of the task form.
async fn handle_task_form_calendar_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Tab => app.calendar.picking_hour = !app.calendar.picking_hour,
        KeyCode::PageUp => app.calendar.shift_month(-1),
        KeyCode::PageDown => app.calendar.shift_month(1),
        KeyCode::Left if app.calendar.picking_hour => app.calendar.shift_hour(-1),
        KeyCode::Right if app.calendar.picking_hour => app.calendar.shift_hour(1),
        KeyCode::Up if app.calendar.picking_hour => app.calendar.shift_hour(-6),
        KeyCode::Down if app.calendar.picking_hour => app.calendar.shift_hour(6),
        KeyCode::Left => app.calendar.shift_day(-1),
        KeyCode::Right => app.calendar.shift_day(1),
        KeyCode::Up => app.calendar.shift_day(-7),
        KeyCode::Down => app.calendar.shift_day(7),
        KeyCode::Char('c') => app.clear_calendar_date(),
        KeyCode::Enter => app.confirm_calendar_date(),
        KeyCode::Esc => {
            app.calendar_target = None;
            app.input_mode = InputMode::TaskForm;
        }
        _ => {}
    }
}

fn to_rfc3339(ndt: Option<NaiveDateTime>) -> Option<String> {
    ndt.map(|d| DateTime::<Utc>::from_naive_utc_and_offset(d, Utc).to_rfc3339())
}

async fn submit_task_form(app: &mut App) {
    let title = app.task_form.title.value.trim().to_string();
    if title.is_empty() {
        app.status_message = Some("Task title cannot be empty".to_string());
        return;
    }
    let description = {
        let d = app.task_form.description.value.trim().to_string();
        if d.is_empty() {
            None
        } else {
            Some(d)
        }
    };
    let priority = Some(app.task_form.priority.as_str().to_string());
    let time_limit_hours = {
        let raw = app.task_form.time_limit_input.value.trim();
        if raw.is_empty() {
            None
        } else {
            raw.parse::<i32>().ok().filter(|h| *h > 0)
        }
    };
    let start_date = to_rfc3339(app.task_form.start_date);
    let end_date = to_rfc3339(app.task_form.end_date);

    if let Some(task_id) = app.editing_task_id {
        match app
            .client
            .update_task(
                task_id,
                Some(title),
                description,
                None,
                priority,
                time_limit_hours,
                start_date,
                end_date,
            )
            .await
        {
            Ok(task) => {
                app.status_message = Some("Task updated".to_string());
                match app.screen {
                    Screen::AllTasks => {
                        app.refresh_all_tasks().await;
                        app.focus_all_task(task.id);
                    }
                    _ => {
                        app.refresh_tasks().await;
                        app.focus_task(task.id);
                    }
                }
            }
            Err(e) => app.status_message = Some(format!("Update failed: {e}")),
        }
    } else if let Some(project_id) = app.current_project_id() {
        match app
            .client
            .create_task(
                project_id,
                title,
                description,
                priority,
                time_limit_hours,
                start_date,
                end_date,
            )
            .await
        {
            Ok(task) => {
                app.status_message = Some("Task created".to_string());
                app.refresh_tasks().await;
                app.focus_task(task.id);
            }
            Err(e) => app.status_message = Some(format!("Create failed: {e}")),
        }
    }

    app.editing_task_id = None;
    app.input_mode = InputMode::Normal;
}

// ---------------- Delete confirmation modal ----------------
// Fixed keys (not remappable): y/Enter confirms, n/Esc cancels.
// `app.pending_delete` was populated by whichever *_normal_key handler
// triggered this instead of deleting immediately.

async fn handle_confirm_delete_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
            if let Some(pending) = app.pending_delete.take() {
                match pending {
                    PendingDelete::Project { id, .. } => {
                        match app.client.delete_project(id).await {
                            Ok(()) => app.status_message = Some("Project deleted".to_string()),
                            Err(e) => app.status_message = Some(format!("Delete failed: {e}")),
                        }
                        app.refresh_projects().await;
                    }
                    PendingDelete::Task { id, .. } => {
                        match app.client.delete_task(id).await {
                            Ok(()) => app.status_message = Some("Task deleted".to_string()),
                            Err(e) => app.status_message = Some(format!("Delete failed: {e}")),
                        }
                        match app.screen {
                            Screen::AllTasks => app.refresh_all_tasks().await,
                            _ => app.refresh_tasks().await,
                        }
                    }
                }
            }
            app.input_mode = InputMode::Normal;
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            app.pending_delete = None;
            app.input_mode = InputMode::Normal;
        }
        _ => {}
    }
}

// ---------------- Task detail modal ----------------
// Uses the remappable Back binding (default Esc/Backspace) plus Enter,
// consistent with how Back is used to leave boards elsewhere.

async fn handle_task_detail_key(app: &mut App, key: KeyCode) {
    let km = app.config.keymap.clone();

    if km.matches(Action::CopyTitle, key) {
        app.copy_viewing_task_title();
        return;
    }

    // Jump straight into the edit form without closing the popup first.
    if km.matches(Action::Edit, key) {
        if let Some(task) = app.viewing_task.take() {
            app.detail_notice = None;
            app.begin_edit_task(&task); // switches input_mode to TaskForm
        }
        return;
    }

    // `v` toggles: same key that opened the popup closes it.
    if km.matches(Action::Back, key)
        || km.matches(Action::ViewDetail, key)
        || key == KeyCode::Enter
    {
        app.viewing_task = None;
        app.detail_notice = None;
        app.input_mode = InputMode::Normal;
    }
}

// ---------------- Task picker popup ----------------
// A lightweight "which task do I mean" list, opened on its own key
// (separate from Edit) so choosing a target and editing it are two
// distinct, undoable steps. Selecting an entry opens the same TaskForm
// that Edit would.

async fn handle_task_picker_key(app: &mut App, key: KeyCode) {
    let km = app.config.keymap.clone();

    if km.matches(Action::MoveUp, key) {
        if !app.task_picker.is_empty() {
            app.task_picker_selected = if app.task_picker_selected == 0 {
                app.task_picker.len() - 1
            } else {
                app.task_picker_selected - 1
            };
        }
        return;
    }
    if km.matches(Action::MoveDown, key) {
        if !app.task_picker.is_empty() {
            app.task_picker_selected = (app.task_picker_selected + 1) % app.task_picker.len();
        }
        return;
    }
    if km.matches(Action::Confirm, key) || key == KeyCode::Enter {
        if let Some(task) = app.task_picker.get(app.task_picker_selected).cloned() {
            app.begin_edit_task(&task);
        }
        return;
    }
    if km.matches(Action::Back, key) {
        app.input_mode = InputMode::Normal;
    }
}

// ---------------- Task search box ----------------
// Typing filters both boards live; Enter confirms and keeps the filter
// active on returning to Normal; Esc clears the query entirely.

async fn handle_task_search_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Enter => app.confirm_search(),
        KeyCode::Esc => app.clear_search(),
        KeyCode::Tab => app.toggle_search_include_done(),
        KeyCode::Backspace => {
            app.search_query.backspace();
            app.clamp_task_selection();
            app.clamp_all_task_selection();
        }
        KeyCode::Delete => {
            app.search_query.delete_forward();
            app.clamp_task_selection();
            app.clamp_all_task_selection();
        }
        KeyCode::Left => app.search_query.move_left(),
        KeyCode::Right => app.search_query.move_right(),
        KeyCode::Home => app.search_query.move_home(),
        KeyCode::End => app.search_query.move_end(),
        KeyCode::Char(c) => {
            app.search_query.insert(c);
            app.clamp_task_selection();
            app.clamp_all_task_selection();
        }
        _ => {}
    }
}

/// Global help popup: `?` or the remappable Back binding both close it.
async fn handle_help_key(app: &mut App, key: KeyCode) {
    let km = app.config.keymap.clone();
    if km.matches(Action::Help, key) || km.matches(Action::Back, key) {
        app.input_mode = InputMode::Normal;
    }
}
