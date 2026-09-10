// crates/tui/src/app.rs
use chrono::{DateTime, NaiveDateTime, Utc};
use uuid::Uuid;

use client::{ApiClient, ProjectView, TaskView};

use crate::calendar::CalendarState;
use crate::config::Config;
use crate::text_input::TextInput;

pub const TASK_COLUMNS: [&str; 4] = ["todo", "in_progress", "in_review", "done"];

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Screen {
    Projects,
    Tasks,
    AllTasks,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum InputMode {
    Normal,
    NewProjectName,
    NewProjectDescription,
    TaskTitle,
    TaskDescription,
    TaskPriority,
    TaskTimeLimit,
    /// Calendar step for the task's start date/hour.
    TaskStartDate,
    /// Calendar step for the task's end date/hour.
    TaskEndDate,
    ConfirmDelete,
    TaskDetail,
    /// Popup list of tasks to choose which one to edit — see
    /// `App::open_task_picker`.
    TaskPicker,
}

#[derive(Default)]
pub struct NewProjectForm {
    pub name: TextInput,
    pub description: TextInput,
}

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

#[derive(Default)]
pub struct TaskForm {
    pub title: TextInput,
    pub description: TextInput,
    pub priority: PriorityChoice,
    pub time_limit_input: TextInput,
    pub start_date: Option<NaiveDateTime>,
    pub end_date: Option<NaiveDateTime>,
}

pub enum PendingDelete {
    Project { id: Uuid, name: String },
    Task { id: Uuid, title: String },
}

/// How the Projects screen orders its cards. `Manual` uses `App::manual_order`,
/// which the user edits directly with the reorder keys.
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

    pub tasks: Vec<TaskView>,
    pub selected_column: usize,
    pub selected_row: usize,

    pub all_tasks: Vec<TaskView>,
    pub all_selected_column: usize,
    pub all_selected_row: usize,

    pub new_project_form: NewProjectForm,
    /// `Some(id)` while editing an existing project's name/description;
    /// `None` while creating a new one. Reuses the same two input steps.
    pub editing_project_id: Option<Uuid>,

    pub task_form: TaskForm,
    pub editing_task_id: Option<Uuid>,
    pub calendar: CalendarState,

    /// Snapshot of tasks shown in the "pick a task to edit" popup, plus
    /// the currently highlighted row.
    pub task_picker: Vec<TaskView>,
    pub task_picker_selected: usize,

    pub pending_delete: Option<PendingDelete>,
    pub viewing_task: Option<TaskView>,

    pub status_message: Option<String>,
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
            editing_task_id: None,
            calendar: CalendarState::default(),
            task_picker: Vec::new(),
            task_picker_selected: 0,
            pending_delete: None,
            viewing_task: None,
            status_message: None,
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
        if let Some(project) = self.projects.get(self.selected_project) {
            match self.client.list_tasks(project.id).await {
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

    pub fn project_name(&self, project_id: Uuid) -> String {
        self.projects
            .iter()
            .find(|p| p.id == project_id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| project_id.to_string().chars().take(8).collect())
    }

    pub fn next_status(current: &str) -> &'static str {
        match current {
            "todo" => "in_progress",
            "in_progress" => "in_review",
            "in_review" => "done",
            _ => "todo",
        }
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
        let mut ids: Vec<Uuid> = self.display_projects().iter().map(|p| p.id).collect();
        let idx = self.selected_project as i32;
        let new_idx = idx + direction;
        if new_idx < 0 || new_idx as usize >= ids.len() {
            return;
        }
        ids.swap(idx as usize, new_idx as usize);
        if self.sort_reverse {
            // `ids` is currently in displayed (possibly reversed) order;
            // manual_order is always stored un-reversed.
            ids.reverse();
        }
        self.manual_order = ids;
        self.selected_project = new_idx as usize;
    }

    // ---------------- Project edit ----------------

    pub fn begin_new_project(&mut self) {
        self.new_project_form = NewProjectForm::default();
        self.editing_project_id = None;
        self.input_mode = InputMode::NewProjectName;
    }

    pub fn begin_edit_project(&mut self, project: &ProjectView) {
        self.new_project_form = NewProjectForm {
            name: TextInput::from_string(project.name.clone()),
            description: TextInput::from_string(project.description.clone().unwrap_or_default()),
        };
        self.editing_project_id = Some(project.id);
        self.input_mode = InputMode::NewProjectName;
    }

    // ---------------- Task wizard (create + edit) ----------------

    pub fn begin_new_task(&mut self) {
        self.task_form = TaskForm::default();
        self.editing_task_id = None;
        self.input_mode = InputMode::TaskTitle;
    }

    pub fn begin_edit_task(&mut self, task: &TaskView) {
        let start_date = task
            .start_date
            .as_deref()
            .and_then(parse_rfc3339_naive);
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
        self.input_mode = InputMode::TaskTitle;
    }

    /// Enters the start-date calendar step, seeding the cursor on the
    /// existing start date if there is one, otherwise "now".
    pub fn enter_start_date_step(&mut self) {
        self.calendar = CalendarState::from_option(self.task_form.start_date, Utc::now().naive_utc());
        self.input_mode = InputMode::TaskStartDate;
    }

    /// Enters the end-date calendar step, seeding on the existing end
    /// date, else the just-picked start date, else "now".
    pub fn enter_end_date_step(&mut self) {
        let fallback = self.task_form.start_date.unwrap_or_else(|| Utc::now().naive_utc());
        self.calendar = CalendarState::from_option(self.task_form.end_date, fallback);
        self.input_mode = InputMode::TaskEndDate;
    }

    // ---------------- Task picker (edit-in-one-place popup) ----------------

    /// Opens the "choose a task to edit" popup, listing whichever board
    /// is currently visible (per-project board or the unified one).
    pub fn open_task_picker(&mut self) {
        self.task_picker = match self.screen {
            Screen::AllTasks => self.all_tasks.clone(),
            _ => self.tasks.clone(),
        };
        self.task_picker_selected = 0;
        self.input_mode = InputMode::TaskPicker;
    }

    // ---------------- Per-project Kanban board ----------------

    pub fn tasks_in_column(&self, column: usize) -> Vec<&TaskView> {
        let status = TASK_COLUMNS[column];
        self.tasks.iter().filter(|t| t.status == status).collect()
    }

    pub fn selected_task(&self) -> Option<&TaskView> {
        self.tasks_in_column(self.selected_column)
            .get(self.selected_row)
            .copied()
    }

    pub fn clamp_task_selection(&mut self) {
        let len = self.tasks_in_column(self.selected_column).len();
        if len == 0 {
            self.selected_row = 0;
        } else if self.selected_row >= len {
            self.selected_row = len - 1;
        }
    }

    pub fn focus_task(&mut self, id: Uuid) {
        for (col, status) in TASK_COLUMNS.iter().enumerate() {
            if let Some(row) = self
                .tasks
                .iter()
                .filter(|t| t.status == *status)
                .position(|t| t.id == id)
            {
                self.selected_column = col;
                self.selected_row = row;
                return;
            }
        }
    }

    pub fn move_column_left(&mut self) {
        if self.selected_column > 0 {
            self.selected_column -= 1;
            self.clamp_task_selection();
        }
    }

    pub fn move_column_right(&mut self) {
        if self.selected_column < TASK_COLUMNS.len() - 1 {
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

    // ---------------- Unified "all projects" board ----------------

    pub fn all_tasks_in_column(&self, column: usize) -> Vec<&TaskView> {
        let status = TASK_COLUMNS[column];
        self.all_tasks
            .iter()
            .filter(|t| t.status == status)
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
        for (col, status) in TASK_COLUMNS.iter().enumerate() {
            if let Some(row) = self
                .all_tasks
                .iter()
                .filter(|t| t.status == *status)
                .position(|t| t.id == id)
            {
                self.all_selected_column = col;
                self.all_selected_row = row;
                return;
            }
        }
    }

    pub fn move_all_column_left(&mut self) {
        if self.all_selected_column > 0 {
            self.all_selected_column -= 1;
            self.clamp_all_task_selection();
        }
    }

    pub fn move_all_column_right(&mut self) {
        if self.all_selected_column < TASK_COLUMNS.len() - 1 {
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
