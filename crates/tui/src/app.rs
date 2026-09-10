// crates/tui/src/app.rs
use uuid::Uuid;

use client::{ApiClient, ProjectView, TaskView};

use crate::config::Config;
use crate::text_input::TextInput;

/// Kanban column order — index into this array is the "column" the rest
/// of the app refers to.
pub const TASK_COLUMNS: [&str; 4] = ["todo", "in_progress", "in_review", "done"];

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Screen {
    Projects,
    /// Per-project Kanban board.
    Tasks,
    /// Unified board showing every task from every project, tagged with
    /// `[project name]` on each card.
    AllTasks,
}

/// Steps of the task create/edit wizard. The same steps are reused for
/// both flows — `App::editing_task_id` distinguishes them (Some = edit,
/// None = create).
///
/// `ConfirmDelete` and `TaskDetail` are modal overlays rather than wizard
/// steps — they're entered from Normal mode on any of the three screens
/// and always return to Normal. The screen underneath keeps rendering its
/// board while the modal is up (see `ui::draw`).
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum InputMode {
    Normal,
    NewProjectName,
    NewProjectDescription,
    TaskTitle,
    TaskDescription,
    TaskPriority,
    TaskTimeLimit,
    /// A delete is pending confirmation — see `App::pending_delete`.
    ConfirmDelete,
    /// Viewing a task's full, untruncated detail — see `App::viewing_task`.
    TaskDetail,
}

#[derive(Default)]
pub struct NewProjectForm {
    pub name: TextInput,
    pub description: TextInput,
}

/// The priority picker shown in the task wizard — Trello calls these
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

/// Shared state for both the "new task" and "edit task" wizards.
#[derive(Default)]
pub struct TaskForm {
    pub title: TextInput,
    pub description: TextInput,
    pub priority: PriorityChoice,
    /// Raw digits typed for the time-limit step; parsed to hours on submit.
    pub time_limit_input: TextInput,
}

/// What's about to be deleted, held while `InputMode::ConfirmDelete` is
/// showing its "are you sure?" modal. Carries just enough to (a) prompt
/// with a human-readable name and (b) perform the actual delete once
/// confirmed.
pub enum PendingDelete {
    Project { id: Uuid, name: String },
    Task { id: Uuid, title: String },
}

pub struct App {
    pub client: ApiClient,
    pub config: Config,
    pub screen: Screen,
    pub input_mode: InputMode,

    pub projects: Vec<ProjectView>,
    pub selected_project: usize,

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
    pub task_form: TaskForm,
    /// `Some(id)` while the task wizard is editing an existing task;
    /// `None` while it's creating a new one.
    pub editing_task_id: Option<Uuid>,

    /// Set right before entering `InputMode::ConfirmDelete`; consumed
    /// (via `.take()`) when the user confirms or cancels.
    pub pending_delete: Option<PendingDelete>,

    /// The task currently shown in the full-detail modal, if any. A
    /// snapshot taken when the modal was opened — not live-updated while
    /// it's showing, which is fine since nothing else can mutate state
    /// while the modal has input focus.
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
            tasks: Vec::new(),
            selected_column: 0,
            selected_row: 0,
            all_tasks: Vec::new(),
            all_selected_column: 0,
            all_selected_row: 0,
            new_project_form: NewProjectForm::default(),
            task_form: TaskForm::default(),
            editing_task_id: None,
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
                if !self.projects.is_empty() && self.selected_project >= self.projects.len() {
                    self.selected_project = self.projects.len() - 1;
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

    pub fn current_project_id(&self) -> Option<Uuid> {
        self.projects.get(self.selected_project).map(|p| p.id)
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

    pub fn next_status(current: &str) -> &'static str {
        match current {
            "todo" => "in_progress",
            "in_progress" => "in_review",
            "in_review" => "done",
            _ => "todo",
        }
    }

    // ---------------- Task wizard (create + edit) ----------------

    /// Resets the wizard for creating a new task in the current project
    /// and switches into the title-entry step.
    pub fn begin_new_task(&mut self) {
        self.task_form = TaskForm::default();
        self.editing_task_id = None;
        self.input_mode = InputMode::TaskTitle;
    }

    /// Pre-fills the wizard with an existing task's values and switches
    /// into the title-entry step (editing walks the same steps as
    /// creating, just pre-populated). Cursor for each text field starts
    /// at the end of the pre-filled value.
    pub fn begin_edit_task(&mut self, task: &TaskView) {
        self.task_form = TaskForm {
            title: TextInput::from_string(task.title.clone()),
            description: TextInput::from_string(task.description.clone().unwrap_or_default()),
            priority: PriorityChoice::from_str(&task.priority),
            time_limit_input: TextInput::from_string(
                task.time_limit_hours
                    .map(|h| h.to_string())
                    .unwrap_or_default(),
            ),
        };
        self.editing_task_id = Some(task.id);
        self.input_mode = InputMode::TaskTitle;
    }

    // ---------------- Per-project Kanban board ----------------

    /// Tasks belonging to a given Kanban column, in list order.
    pub fn tasks_in_column(&self, column: usize) -> Vec<&TaskView> {
        let status = TASK_COLUMNS[column];
        self.tasks.iter().filter(|t| t.status == status).collect()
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
