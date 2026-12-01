// crates/tui/src/app.rs
use chrono::{DateTime, NaiveDateTime, Utc};
use uuid::Uuid;

use client::{is_due_within_days, ApiClient, ProjectView, TaskView};

use crate::calendar::CalendarState;
use crate::config::Config;
use crate::text_input::TextInput;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Screen {
    Projects,
    /// Per-project Kanban board.
    Tasks,
    /// Unified board showing every task from every project, tagged with
    /// `[project name]` on each card.
    AllTasks,
}

/// Modal/overlay states. `Normal` means whichever `Screen` is active is
/// taking input directly; every other variant is a popup drawn on top of
/// the screen underneath (see `ui::draw`), which keeps rendering as-is
/// while the popup has focus.
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum InputMode {
    Normal,
    NewProjectName,
    NewProjectDescription,
    TaskForm,
    TaskFormCalendar,
    ConfirmDelete,
    TaskDetail,
    TaskPicker,
    TaskSearch,
    Help,
}

#[derive(Default)]
pub struct NewProjectForm {
    pub name: TextInput,
    pub description: TextInput,
}

/// The priority picker shown in the task form — Trello calls these
/// "labels"; we render them the same way (colored chips).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PriorityChoice {
    Low,
    Medium,
    High,
    Urgent,
}

impl Default for PriorityChoice {
    fn default() -> Self {
        PriorityChoice::Medium
    }
}

impl PriorityChoice {
    pub fn as_str(&self) -> &'static str {
        match self {
            PriorityChoice::Low => "low",
            PriorityChoice::Medium => "medium",
            PriorityChoice::High => "high",
            PriorityChoice::Urgent => "urgent",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            PriorityChoice::Low => "Low",
            PriorityChoice::Medium => "Medium",
            PriorityChoice::High => "High",
            PriorityChoice::Urgent => "Urgent",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "low" => PriorityChoice::Low,
            "high" => PriorityChoice::High,
            "urgent" => PriorityChoice::Urgent,
            _ => PriorityChoice::Medium,
        }
    }

    pub fn next(&self) -> Self {
        match self {
            PriorityChoice::Low => PriorityChoice::Medium,
            PriorityChoice::Medium => PriorityChoice::High,
            PriorityChoice::High => PriorityChoice::Urgent,
            PriorityChoice::Urgent => PriorityChoice::Low,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            PriorityChoice::Low => PriorityChoice::Urgent,
            PriorityChoice::Medium => PriorityChoice::Low,
            PriorityChoice::High => PriorityChoice::Medium,
            PriorityChoice::Urgent => PriorityChoice::High,
        }
    }

    pub fn all() -> [PriorityChoice; 4] {
        [
            PriorityChoice::Low,
            PriorityChoice::Medium,
            PriorityChoice::High,
            PriorityChoice::Urgent,
        ]
    }
}

/// Shared state for both the "new task" and "edit task" forms.
#[derive(Default)]
pub struct TaskForm {
    pub title: TextInput,
    pub description: TextInput,
    pub priority: PriorityChoice,
    /// Raw digits typed for the time-limit field; parsed to hours on submit.
    pub time_limit_input: TextInput,
    pub start_date: Option<NaiveDateTime>,
    pub end_date: Option<NaiveDateTime>,
}

/// Which field in `TaskForm` currently has keyboard focus. Tab/Shift+Tab
/// cycle through these in order.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaskFormField {
    Title,
    Description,
    Priority,
    TimeLimit,
    StartDate,
    EndDate,
}

impl TaskFormField {
    pub fn next(&self) -> Self {
        use TaskFormField::*;
        match self {
            Title => Description,
            Description => Priority,
            Priority => TimeLimit,
            TimeLimit => StartDate,
            StartDate => EndDate,
            EndDate => Title,
        }
    }

    pub fn prev(&self) -> Self {
        use TaskFormField::*;
        match self {
            Title => EndDate,
            Description => Title,
            Priority => Description,
            TimeLimit => Priority,
            StartDate => TimeLimit,
            EndDate => StartDate,
        }
    }
}

/// Which of the two date fields the calendar sub-popup is currently
/// editing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaskDateField {
    Start,
    End,
}

/// What's about to be deleted, held while `InputMode::ConfirmDelete` is
/// showing its "are you sure?" modal. Carries just enough to (a) prompt
/// with a human-readable name and (b) perform the actual delete once
/// confirmed.
pub enum PendingDelete {
    Project { id: Uuid, name: String },
    Task { id: Uuid, title: String },
}

/// How the Projects screen orders its cards. `Manual` uses
/// `App::manual_order`, which the user edits directly with the reorder
/// keys; the other two are computed on the fly from `App::projects`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProjectSortMode {
    DateCreated,
    Alphabetical,
    Manual,
}

impl ProjectSortMode {
    pub fn label(&self) -> &'static str {
        match self {
            ProjectSortMode::DateCreated => "Date",
            ProjectSortMode::Alphabetical => "A-Z",
            ProjectSortMode::Manual => "Manual",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            ProjectSortMode::DateCreated => ProjectSortMode::Alphabetical,
            ProjectSortMode::Alphabetical => ProjectSortMode::Manual,
            ProjectSortMode::Manual => ProjectSortMode::DateCreated,
        }
    }
}

pub struct App {
    pub client: ApiClient,
    pub config: Config,
    pub screen: Screen,
    pub input_mode: InputMode,

    pub projects: Vec<ProjectView>,
    pub selected_project: usize,
    pub sort_mode: ProjectSortMode,
    pub sort_reverse: bool,
    /// Custom order used when `sort_mode == Manual`. Kept in sync with
    /// `projects` on every refresh (new ids appended, stale ids dropped)
    /// so switching into Manual mode doesn't lose a project.
    pub manual_order: Vec<Uuid>,

    // Per-project Kanban board state.
    pub tasks: Vec<TaskView>,
    pub selected_column: usize,
    pub selected_row: usize,

    // Unified "all projects" board state — kept separate from the
    // per-project board above so switching between the two doesn't
    // clobber either selection.
    pub all_tasks: Vec<TaskView>,
    pub all_selected_column: usize,
    pub all_selected_row: usize,

    pub new_project_form: NewProjectForm,
    /// `Some(id)` while editing an existing project's name/description;
    /// `None` while creating a new one. Reuses the same two input steps.
    pub editing_project_id: Option<Uuid>,

    pub task_form: TaskForm,
    /// Which `TaskForm` field currently has keyboard focus.
    pub task_form_field: TaskFormField,
    /// `Some(id)` while the task form is editing an existing task;
    /// `None` while it's creating a new one.
    pub editing_task_id: Option<Uuid>,

    pub calendar: CalendarState,
    /// Set while `TaskFormCalendar` is open, so confirming/clearing the
    /// calendar knows which `TaskForm` field to write back to.
    pub calendar_target: Option<TaskDateField>,

    /// Snapshot of tasks shown in the "pick a task to edit" popup, plus
    /// the currently highlighted row.
    pub task_picker: Vec<TaskView>,
    pub task_picker_selected: usize,
    pub search_query: TextInput,
    pub search_include_done: bool,
    /// When on, both boards only show tasks due today (or overdue),
    /// per `client::is_due_within_days(_, 0)`.
    pub due_today_only: bool,


    /// Set right before entering `InputMode::ConfirmDelete`; consumed
    /// (via `.take()`) when the user confirms or cancels.
    pub pending_delete: Option<PendingDelete>,

    /// The task currently shown in the full-detail modal, if any. A
    /// snapshot taken when the modal was opened — not live-updated while
    /// it's showing, which is fine since nothing else can mutate state
    /// while the modal has input focus.
    pub viewing_task: Option<TaskView>,
    pub detail_notice: Option<String>,


    pub status_message: Option<String>,
    pub show_hidden_columns: bool,
    pub should_quit: bool,
}

impl App {
    pub fn new(client: ApiClient, config: Config) -> Self {
        Self {
            client,
            config,
            screen: Screen::Projects,
            input_mode: InputMode::Normal,
            projects: Vec::new(),
            selected_project: 0,
            sort_mode: ProjectSortMode::DateCreated,
            sort_reverse: false,
            manual_order: Vec::new(),
            tasks: Vec::new(),
            selected_column: 0,
            selected_row: 0,
            all_tasks: Vec::new(),
            all_selected_column: 0,
            all_selected_row: 0,
            new_project_form: NewProjectForm::default(),
            editing_project_id: None,
            task_form: TaskForm::default(),
            task_form_field: TaskFormField::Title,
            editing_task_id: None,
            calendar: CalendarState::default(),
            calendar_target: None,
            task_picker: Vec::new(),
            task_picker_selected: 0,
            search_query: TextInput::default(),
            search_include_done: false,
            due_today_only: false,
            pending_delete: None,
            viewing_task: None,
            detail_notice: None,
            status_message: None,
            show_hidden_columns: false,
            should_quit: false,
        }
    }

    pub async fn refresh_projects(&mut self) {
        match self.client.list_projects().await {
            Ok(projects) => {
                self.projects = projects;
                self.sync_manual_order();
                let len = self.display_projects().len();
                if len > 0 && self.selected_project >= len {
                    self.selected_project = len - 1;
                }
            }
            Err(e) => self.status_message = Some(format!("Error loading projects: {e}")),
        }
    }

    pub async fn refresh_tasks(&mut self) {
        if let Some(project_id) = self.current_project_id() {
            match self.client.list_tasks(project_id).await {
                Ok(tasks) => {
                    self.tasks = tasks;
                    self.clamp_task_selection();
                }
                Err(e) => self.status_message = Some(format!("Error loading tasks: {e}")),
            }
        }
    }

    pub async fn refresh_all_tasks(&mut self) {
        match self.client.list_all_tasks().await {
            Ok(tasks) => {
                self.all_tasks = tasks;
                self.clamp_all_task_selection();
            }
            Err(e) => self.status_message = Some(format!("Error loading all tasks: {e}")),
        }
    }

    /// The id of the project at `selected_project`'s position in the
    /// *displayed* (sorted) list — not raw load order.
    pub fn current_project_id(&self) -> Option<Uuid> {
        self.display_projects()
            .get(self.selected_project)
            .map(|p| p.id)
    }

    /// Project name for a given id, for the `[project name]` tag on the
    /// unified board. Falls back to a short id if the project isn't in
    /// the currently loaded list (shouldn't normally happen).
    pub fn project_name(&self, project_id: Uuid) -> String {
        self.projects
            .iter()
            .find(|p| p.id == project_id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| project_id.to_string().chars().take(8).collect())
    }

    // ---------------- Task status columns (config-driven) ----------------

    /// Indices into `config.task_statuses` of the columns currently shown.
    /// If every status is hidden, show them all rather than an empty board.
    pub fn visible_status_indices(&self) -> Vec<usize> {
        let visible: Vec<usize> = self
            .config
            .task_statuses
            .iter()
            .enumerate()
            .filter(|(_, s)| self.show_hidden_columns || !s.hidden)
            .map(|(i, _)| i)
            .collect();
        if visible.is_empty() {
            (0..self.config.task_statuses.len()).collect()
        } else {
            visible
        }
    }

    /// Number of Kanban columns currently shown.
    pub fn column_count(&self) -> usize {
        self.visible_status_indices().len()
    }

    /// The status id backing a given *visible* column index.
    pub fn status_id(&self, column: usize) -> &str {
        let idx = self.visible_status_indices()[column];
        self.config.task_statuses[idx].id.as_str()
    }

    pub fn hidden_column_count(&self) -> usize {
        self.config.task_statuses.iter().filter(|s| s.hidden).count()
    }

    fn column_for_status(&self, id: &str) -> usize {
        (0..self.column_count())
            .find(|&c| self.status_id(c) == id)
            .unwrap_or(0)
    }

    /// Shows/hides the columns marked `hidden` in config. Keeps the cursor
    /// on the same status where possible.
    pub fn toggle_hidden_columns(&mut self) {
        let board_status = self.status_id(self.selected_column).to_string();
        let all_status = self.status_id(self.all_selected_column).to_string();

        self.show_hidden_columns = !self.show_hidden_columns;

        self.selected_column = self.column_for_status(&board_status);
        self.all_selected_column = self.column_for_status(&all_status);
        self.clamp_task_selection();
        self.clamp_all_task_selection();
    }

    /// The status that comes after `current` in the configured column
    /// order, wrapping around. Falls back to the first column if
    /// `current` isn't a known status.
    pub fn next_status(&self, current: &str) -> String {
        let statuses = &self.config.task_statuses;
        let idx = statuses.iter().position(|s| s.id == current).unwrap_or(0);
        statuses[(idx + 1) % statuses.len()].id.clone()
    }

    /// The status that comes before `current`, wrapping around.
    pub fn prev_status(&self, current: &str) -> String {
        let statuses = &self.config.task_statuses;
        let idx = statuses.iter().position(|s| s.id == current).unwrap_or(0);
        let prev = if idx == 0 { statuses.len() - 1 } else { idx - 1 };
        statuses[prev].id.clone()
    }

    // ---------------- Project sorting ----------------

    /// Projects in the order they should be rendered/selected, given
    /// `sort_mode` and `sort_reverse`.
    pub fn display_projects(&self) -> Vec<&ProjectView> {
        let mut list: Vec<&ProjectView> = match self.sort_mode {
            ProjectSortMode::DateCreated => {
                let mut v: Vec<&ProjectView> = self.projects.iter().collect();
                v.sort_by(|a, b| a.created_at.cmp(&b.created_at));
                v
            }
            ProjectSortMode::Alphabetical => {
                let mut v: Vec<&ProjectView> = self.projects.iter().collect();
                v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
                v
            }
            ProjectSortMode::Manual => self
                .manual_order
                .iter()
                .filter_map(|id| self.projects.iter().find(|p| p.id == *id))
                .collect(),
        };
        if self.sort_reverse {
            list.reverse();
        }
        list
    }

    /// Keeps `manual_order` in sync with `projects`: drops ids that no
    /// longer exist, appends any new ones at the end so nothing loaded
    /// is ever missing from Manual mode.
    fn sync_manual_order(&mut self) {
        self.manual_order.retain(|id| self.projects.iter().any(|p| p.id == *id));
        for p in &self.projects {
            if !self.manual_order.contains(&p.id) {
                self.manual_order.push(p.id);
            }
        }
    }

    pub fn cycle_sort_mode(&mut self) {
        self.sort_mode = self.sort_mode.next();
    }

    pub fn toggle_sort_reverse(&mut self) {
        self.sort_reverse = !self.sort_reverse;
    }

    /// Moves the currently selected project one slot toward the front
    /// (`direction = -1`) or back (`direction = 1`) of the displayed
    /// list, and persists that as the new manual order. No-op outside
    /// `ProjectSortMode::Manual`.
    pub fn reorder_selected_project(&mut self, direction: i32) {
        if self.sort_mode != ProjectSortMode::Manual {
            return;
        }
        // `ids` here is in *displayed* order (already reversed if
        // sort_reverse is set), so the swap matches what's on screen.
        let mut ids: Vec<Uuid> = self.display_projects().iter().map(|p| p.id).collect();
        let idx = self.selected_project as i32;
        let new_idx = idx + direction;
        if new_idx < 0 || new_idx as usize >= ids.len() {
            return;
        }
        ids.swap(idx as usize, new_idx as usize);
        if self.sort_reverse {
            // manual_order is always stored un-reversed; undo the display
            // reversal before persisting.
            ids.reverse();
        }
        self.manual_order = ids;
        self.selected_project = new_idx as usize;
    }

    // ---------------- Project create/edit ----------------

    /// Resets the form for creating a new project and switches into the
    /// name-entry step.
    pub fn begin_new_project(&mut self) {
        self.new_project_form = NewProjectForm::default();
        self.editing_project_id = None;
        self.input_mode = InputMode::NewProjectName;
    }

    /// Pre-fills the form with an existing project's values (editing
    /// walks the same two steps as creating, just pre-populated).
    pub fn begin_edit_project(&mut self, project: &ProjectView) {
        self.new_project_form = NewProjectForm {
            name: TextInput::from_string(project.name.clone()),
            description: TextInput::from_string(project.description.clone().unwrap_or_default()),
        };
        self.editing_project_id = Some(project.id);
        self.input_mode = InputMode::NewProjectName;
    }

    // ---------------- Task form (create + edit) ----------------

    /// Resets the form for creating a new task in the current project.
    pub fn begin_new_task(&mut self) {
        self.task_form = TaskForm::default();
        self.editing_task_id = None;
        self.task_form_field = TaskFormField::Title;
        self.input_mode = InputMode::TaskForm;
    }

    /// Pre-fills the form with an existing task's values. Cursor for
    /// each text field starts at the end of the pre-filled value.
    pub fn begin_edit_task(&mut self, task: &TaskView) {
        let start_date = task.start_date.as_deref().and_then(parse_rfc3339_naive);
        let end_date = task.end_date.as_deref().and_then(parse_rfc3339_naive);

        self.task_form = TaskForm {
            title: TextInput::from_string(task.title.clone()),
            description: TextInput::from_string(task.description.clone().unwrap_or_default()),
            priority: PriorityChoice::from_str(&task.priority),
            time_limit_input: TextInput::from_string(
                task.time_limit_hours
                    .map(|h| h.to_string())
                    .unwrap_or_default(),
            ),
            start_date,
            end_date,
        };
        self.editing_task_id = Some(task.id);
        self.task_form_field = TaskFormField::Title;
        self.input_mode = InputMode::TaskForm;
    }

    // ---------------- Calendar sub-popup ----------------

    /// Opens the calendar sub-popup for whichever date field currently
    /// has focus in the form. Seeds the cursor on the existing value if
    /// there is one — falling back to "now" for start date, or the
    /// just-picked start date (else "now") for end date. No-op if focus
    /// isn't on a date field.
    pub fn open_date_picker(&mut self) {
        let target = match self.task_form_field {
            TaskFormField::StartDate => TaskDateField::Start,
            TaskFormField::EndDate => TaskDateField::End,
            _ => return,
        };
        let (existing, fallback) = match target {
            TaskDateField::Start => (self.task_form.start_date, Utc::now().naive_utc()),
            TaskDateField::End => (
                self.task_form.end_date,
                self.task_form.start_date.unwrap_or_else(|| Utc::now().naive_utc()),
            ),
        };
        self.calendar = CalendarState::from_option(existing, fallback);
        self.calendar_target = Some(target);
        self.input_mode = InputMode::TaskFormCalendar;
    }

    /// Writes the calendar's current cursor into whichever field opened
    /// it, then returns to the form.
    pub fn confirm_calendar_date(&mut self) {
        let dt = self.calendar.to_naive_datetime();
        match self.calendar_target {
            Some(TaskDateField::Start) => self.task_form.start_date = Some(dt),
            Some(TaskDateField::End) => self.task_form.end_date = Some(dt),
            None => {}
        }
        self.calendar_target = None;
        self.input_mode = InputMode::TaskForm;
    }

    /// Clears whichever field opened the calendar (from inside the
    /// calendar sub-popup), then returns to the form.
    pub fn clear_calendar_date(&mut self) {
        match self.calendar_target {
            Some(TaskDateField::Start) => self.task_form.start_date = None,
            Some(TaskDateField::End) => self.task_form.end_date = None,
            None => {}
        }
        self.calendar_target = None;
        self.input_mode = InputMode::TaskForm;
    }

    /// Clears whichever date field currently has focus directly from the
    /// form, skipping the calendar entirely. No-op if focus isn't on a
    /// date field.
    pub fn clear_focused_date(&mut self) {
        match self.task_form_field {
            TaskFormField::StartDate => self.task_form.start_date = None,
            TaskFormField::EndDate => self.task_form.end_date = None,
            _ => {}
        }
    }

    // ---------------- Task picker (edit-in-one-place popup) ----------------

    /// Opens the "choose a task to edit" popup, listing whichever board
    /// is currently visible (per-project board or the unified one).
    /// Selecting an entry there opens the same `TaskForm` as pressing
    /// Edit directly on a card would.
    pub fn open_task_picker(&mut self) {
        self.task_picker = match self.screen {
            Screen::AllTasks => self.all_tasks.clone(),
            _ => self.tasks.clone(),
        };
        self.task_picker_selected = 0;
        self.input_mode = InputMode::TaskPicker;
    }

    // ---------------- Task search ----------------

    /// Whether `task` matches the current search query. Empty query
    /// matches everything. Matches against title + description using a
    /// lightweight fuzzy subsequence match (see `crate::fuzzy`).
    pub fn task_matches_search(&self, task: &TaskView) -> bool {
        let query = self.search_query.value.trim();
        if query.is_empty() {
            return true;
        }
        let haystack = format!(
            "{} {}",
            task.title,
            task.description.as_deref().unwrap_or_default()
        );
        crate::fuzzy::fuzzy_match(&haystack, query).is_some()
    }
    
    pub fn task_visible(&self, task: &TaskView) -> bool {
        let searching = !self.search_query.value.trim().is_empty();
        if searching && !self.search_include_done && task.status == "done" {
            return false;
        }
        if self.due_today_only && !is_due_within_days(&task.end_date, 0) {
            return false;
        }
        self.task_matches_search(task)
    }

    pub fn toggle_search_include_done(&mut self) {
        self.search_include_done = !self.search_include_done;
        self.clamp_task_selection();
        self.clamp_all_task_selection();
    }
    
    /// Toggles the "due today" filter (today's UTC calendar date, or
    /// already overdue) on both boards.
    pub fn toggle_due_today(&mut self) {
        self.due_today_only = !self.due_today_only;
        self.clamp_task_selection();
        self.clamp_all_task_selection();
    }

    /// Opens (or re-opens) the inline search box, placing the cursor at
    /// the end of whatever query is already there so repeated searches
    /// continue naturally rather than starting over each time.
    pub fn begin_search(&mut self) {
        self.search_query.move_end();
        self.input_mode = InputMode::TaskSearch;
    }

    /// Confirms the current query: closes the search box but leaves the
    /// filter active on both boards.
    pub fn confirm_search(&mut self) {
        self.input_mode = InputMode::Normal;
        self.clamp_task_selection();
        self.clamp_all_task_selection();
    }

    /// Clears the query entirely and closes the search box, restoring
    /// both boards to their unfiltered state.
    pub fn clear_search(&mut self) {
        self.search_query.clear();
        self.input_mode = InputMode::Normal;
        self.clamp_task_selection();
        self.clamp_all_task_selection();
    }

    // ---------------- Per-project Kanban board ----------------

    /// Tasks belonging to a given Kanban column, in list order.
    pub fn tasks_in_column(&self, column: usize) -> Vec<&TaskView> {
        let status = self.status_id(column);
        self.tasks
            .iter()
            .filter(|t| t.status == status && self.task_visible(t))
            .collect()
    }

    pub fn selected_task(&self) -> Option<&TaskView> {
        self.tasks_in_column(self.selected_column)
            .get(self.selected_row)
            .copied()
    }

    /// Keeps `selected_row` in bounds after the task list changes shape
    /// (create/delete/status-change all reshuffle column membership).
    pub fn clamp_task_selection(&mut self) {
        let len = self.tasks_in_column(self.selected_column).len();
        if len == 0 {
            self.selected_row = 0;
        } else if self.selected_row >= len {
            self.selected_row = len - 1;
        }
    }

    /// After a task moves to a new status, follow it to its new column so
    /// the cursor doesn't jump somewhere unrelated.
    pub fn focus_task(&mut self, id: Uuid) {
        for col in 0..self.column_count() {
            if let Some(row) = self.tasks_in_column(col).iter().position(|t| t.id == id) {
                self.selected_column = col;
                self.selected_row = row;
                return;
            }
        }
        // The task exists but doesn't match the active search filter (or
        // wasn't found) — keep the selection in bounds rather than
        // leaving it pointing at a stale index.
        self.clamp_task_selection();
    }

    pub fn move_column_left(&mut self) {
        if self.selected_column > 0 {
            self.selected_column -= 1;
            self.clamp_task_selection();
        }
    }

    pub fn move_column_right(&mut self) {
        if self.selected_column < self.column_count() - 1 {
            self.selected_column += 1;
            self.clamp_task_selection();
        }
    }

    pub fn move_row_up(&mut self) {
        let len = self.tasks_in_column(self.selected_column).len();
        if len == 0 {
            return;
        }
        self.selected_row = if self.selected_row == 0 {
            len - 1
        } else {
            self.selected_row - 1
        };
    }

    pub fn move_row_down(&mut self) {
        let len = self.tasks_in_column(self.selected_column).len();
        if len == 0 {
            return;
        }
        self.selected_row = (self.selected_row + 1) % len;
    }

    pub fn copy_viewing_task_title(&mut self) {
        let Some(task) = &self.viewing_task else { return };
        let title = task.title.clone();
        self.detail_notice = Some(
            match arboard::Clipboard::new().and_then(|mut cb| cb.set_text(title)) {
                Ok(()) => "Title copied to clipboard".to_string(),
                Err(e) => format!("Copy failed: {e}"),
            },
        );
    }

    // ---------------- Unified "all projects" board ----------------

    pub fn all_tasks_in_column(&self, column: usize) -> Vec<&TaskView> {
        let status = self.status_id(column);
        self.all_tasks
            .iter()
            .filter(|t| t.status == status && self.task_visible(t))
            .collect()
    }


    pub fn selected_all_task(&self) -> Option<&TaskView> {
        self.all_tasks_in_column(self.all_selected_column)
            .get(self.all_selected_row)
            .copied()
    }

    pub fn clamp_all_task_selection(&mut self) {
        let len = self.all_tasks_in_column(self.all_selected_column).len();
        if len == 0 {
            self.all_selected_row = 0;
        } else if self.all_selected_row >= len {
            self.all_selected_row = len - 1;
        }
    }

    pub fn focus_all_task(&mut self, id: Uuid) {
        for col in 0..self.column_count() {
            if let Some(row) = self.all_tasks_in_column(col).iter().position(|t| t.id == id) {
                self.all_selected_column = col;
                self.all_selected_row = row;
                return;
            }
        }
        self.clamp_all_task_selection();
    }

    pub fn move_all_column_left(&mut self) {
        if self.all_selected_column > 0 {
            self.all_selected_column -= 1;
            self.clamp_all_task_selection();
        }
    }

    pub fn move_all_column_right(&mut self) {
        if self.all_selected_column < self.column_count() - 1 {
            self.all_selected_column += 1;
            self.clamp_all_task_selection();
        }
    }

    pub fn move_all_row_up(&mut self) {
        let len = self.all_tasks_in_column(self.all_selected_column).len();
        if len == 0 {
            return;
        }
        self.all_selected_row = if self.all_selected_row == 0 {
            len - 1
        } else {
            self.all_selected_row - 1
        };
    }

    pub fn move_all_row_down(&mut self) {
        let len = self.all_tasks_in_column(self.all_selected_column).len();
        if len == 0 {
            return;
        }
        self.all_selected_row = (self.all_selected_row + 1) % len;
    }
}

fn parse_rfc3339_naive(s: &str) -> Option<NaiveDateTime> {
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Utc).naive_utc())
}
