# jim-term-pm

```text
// .env
```

```text
// .env.example
```

```text
// .gitignore
```

```text
// Cargo.lock
```

```toml
# Cargo.toml
```

```text
// Dockerfile
```

```markdown
<!-- README.md -->
```

```markdown
<!-- Releasing.md -->
```

```json
// config.json
```

```yaml
# docker-compose.prod.yml
```

```yaml
# docker-compose.yml
```

```toml
# crates/tui/Cargo.toml
```

```rust
// crates/tui/src/app.rs

fn default() -> Self {
}

pub fn as_str(&self) -> &'static str {
}

pub fn label(&self) -> &'static str {
}

pub fn from_str(s: &str) -> Self {
}

pub fn next(&self) -> Self {
}

pub fn prev(&self) -> Self {
}

pub fn new(client: ApiClient, config: Config) -> Self {
}

pub async fn refresh_projects(&mut self) {
}

pub async fn refresh_tasks(&mut self) {
}

pub async fn refresh_all_tasks(&mut self) {
}

pub fn current_project_id(&self) -> Option<Uuid> {
}

pub fn project_name(&self, project_id: Uuid) -> String {
}

pub fn next_status(current: &str) -> &'static str {
}

pub fn begin_new_task(&mut self) {
}

pub fn begin_edit_task(&mut self, task: &TaskView) {
}

pub fn tasks_in_column(&self, column: usize) -> Vec<&TaskView> {
}

pub fn selected_task(&self) -> Option<&TaskView> {
}

pub fn clamp_task_selection(&mut self) {
}

pub fn focus_task(&mut self, id: Uuid) {
}

pub fn move_column_left(&mut self) {
}

pub fn move_column_right(&mut self) {
}

pub fn move_row_up(&mut self) {
}

pub fn move_row_down(&mut self) {
}

pub fn all_tasks_in_column(&self, column: usize) -> Vec<&TaskView> {
}

pub fn selected_all_task(&self) -> Option<&TaskView> {
}

pub fn clamp_all_task_selection(&mut self) {
}

pub fn focus_all_task(&mut self, id: Uuid) {
}

pub fn move_all_column_left(&mut self) {
}

pub fn move_all_column_right(&mut self) {
}

pub fn move_all_row_up(&mut self) {
}

pub fn move_all_row_down(&mut self) {
}
```

```rust
// crates/tui/src/config.rs

pub fn project_status(&self, status: &str) -> Color {
}

pub fn task_status(&self, status: &str) -> Color {
}

pub fn priority(&self, priority: &str) -> Color {
}

fn default() -> Self {
}

fn default() -> Self {
}

fn default() -> Self {
}

fn default() -> Self {
}

fn parse_color(hex: &str) -> Option<Color> {
}

fn from_raw(raw: RawConfig) -> Config {
}

fn load_from(path: &Path) -> anyhow::Result<Config> {
}

pub fn load() -> (Config, Option<PathBuf>) {
}

fn user_config_dir() -> Option<PathBuf> {
}

#[test]
    fn defaults_have_all_four_task_statuses() {
}

#[test]
    fn partial_override_keeps_other_defaults() {
}

#[test]
    fn invalid_hex_is_ignored_falls_back_to_default() {
}

#[test]
    fn card_layout_overrides_apply() {
}
```

```rust
// crates/tui/src/keymap.rs

pub fn matches(&self, action: Action, key: KeyCode) -> bool {
}

pub fn hint(&self, action: Action) -> String {
}

fn key_hint(key: &KeyCode) -> String {
}

fn default() -> Self {
}

fn parse_key(s: &str) -> Option<KeyCode> {
}

fn parse_keys(strs: &[String]) -> Vec<KeyCode> {
}

pub fn from_raw(raw: RawKeymap) -> Keymap {
}

#[test]
    fn default_quit_is_q() {
}

#[test]
    fn remap_quit_to_x_keeps_other_defaults() {
}

#[test]
    fn named_keys_parse() {
}

#[test]
    fn default_view_detail_is_v() {
}

#[test]
    fn remap_view_detail() {
}
```

```rust
// crates/tui/src/main.rs

#[tokio::main]
async fn main() -> anyhow::Result<()> {
}

async fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> anyhow::Result<()> {
}

async fn handle_key(app: &mut App, key: KeyCode) {
}

async fn handle_normal_key(app: &mut App, key: KeyCode) {
}

async fn handle_projects_normal_key(app: &mut App, key: KeyCode) {
}

async fn handle_tasks_normal_key(app: &mut App, key: KeyCode) {
}

async fn handle_all_tasks_normal_key(app: &mut App, key: KeyCode) {
}

async fn handle_new_project_name_key(app: &mut App, key: KeyCode) {
}

async fn handle_new_project_description_key(app: &mut App, key: KeyCode) {
}

fn cancel_task_wizard(app: &mut App) {
}

async fn handle_task_title_key(app: &mut App, key: KeyCode) {
}

async fn handle_task_description_key(app: &mut App, key: KeyCode) {
}

async fn handle_task_priority_key(app: &mut App, key: KeyCode) {
}

async fn handle_task_time_limit_key(app: &mut App, key: KeyCode) {
}

async fn submit_task_form(app: &mut App) {
}

async fn handle_confirm_delete_key(app: &mut App, key: KeyCode) {
}

async fn handle_task_detail_key(app: &mut App, key: KeyCode) {
}
```

```rust
// crates/tui/src/models_ext.rs

fn short_id(&self) -> String {
}
```

```rust
// crates/tui/src/text_input.rs

pub fn from_string(s: impl Into<String>) -> Self {
}

pub fn insert(&mut self, c: char) {
}

pub fn backspace(&mut self) {
}

pub fn delete_forward(&mut self) {
}

pub fn move_left(&mut self) {
}

pub fn move_right(&mut self) {
}

pub fn move_home(&mut self) {
}

pub fn move_end(&mut self) {
}

pub fn clear(&mut self) {
}

fn byte_index(&self, char_idx: usize) -> usize {
}

#[test]
    fn insert_at_cursor_ascii() {
}

#[test]
    fn backspace_and_delete_forward() {
}

#[test]
    fn move_left_right_clamped() {
}

#[test]
    fn home_and_end() {
}

#[test]
    fn unicode_multibyte_safe() {
}
```

```rust
// crates/tui/src/ui/all_tasks.rs

pub fn render(f: &mut Frame, app: &App) {
}

fn render_board(f: &mut Frame, area: Rect, app: &App) {
}

fn render_column(f: &mut Frame, area: Rect, app: &App, col_idx: usize, status: &str) {
}
```

```rust
// crates/tui/src/ui/mod.rs

pub fn draw(f: &mut Frame, app: &App) {
}
```

```rust
// crates/tui/src/ui/modal.rs

fn centered_rect(area: Rect, width_pct: u16, height_pct: u16) -> Rect {
}

pub fn render_confirm_delete(f: &mut Frame, app: &App) {
}

pub fn render_task_detail(f: &mut Frame, app: &App) {
}
```

```rust
// crates/tui/src/ui/projects.rs

pub fn render(f: &mut Frame, app: &App) {
}

fn input_display(input: &TextInput) -> String {
}

fn card_height(layout: &ProjectCardLayout) -> u16 {
}

fn render_cards(f: &mut Frame, area: Rect, app: &App) {
}

fn truncate(s: &str, max: usize) -> String {
}
```

```rust
// crates/tui/src/ui/tasks.rs

pub fn render(f: &mut Frame, app: &App) {
}

fn render_body_for_mode(f: &mut Frame, area: Rect, app: &App) {
}

fn wizard_title_prefix(app: &App) -> &'static str {
}

fn wizard_footer_text(app: &App) -> Option<String> {
}

fn render_board(f: &mut Frame, area: Rect, app: &App) {
}

fn render_column(f: &mut Frame, area: Rect, app: &App, col_idx: usize, status: &str) {
}

pub fn card_height(layout: &TaskCardLayout) -> u16 {
}

pub fn render_task_card(
    f: &mut Frame,
    area: Rect,
    task: &TaskView,
    selected: bool,
    layout: &TaskCardLayout,
    colors: &Colors,
    project_tag: Option<&str>,
) {
}

fn render_priority_picker(f: &mut Frame, area: Rect, app: &App) {
}

fn cursor_line(value: &str, cursor: usize, base_style: Style) -> Line<'static> {
}

fn render_text_step(f: &mut Frame, area: Rect, app: &App, label: &str, value: &TextInput, required: bool) {
}

fn render_time_limit_step(f: &mut Frame, area: Rect, app: &App) {
}

fn centered_box(area: Rect, width_pct: u16, height: u16) -> Rect {
}

fn truncate(s: &str, max: usize) -> String {
}
```

```rust
// crates/tui/src/ui/theme.rs

pub fn task_status_label(status: &str) -> &'static str {
}

pub fn priority_label(priority: &str) -> &'static str {
}
```

```toml
# crates/backend/Cargo.toml
```

```text
// crates/backend/migrations/0001_init.sql
```

```text
// crates/backend/migrations/0002_add_task_time_limit.sql
```

```rust
// crates/backend/src/main.rs

#[tokio::main]
async fn main() -> anyhow::Result<()> {
}
```

```toml
# crates/cli/Cargo.toml
```

```rust
// crates/cli/src/main.rs

#[tokio::main]
async fn main() -> Result<()> {
}

async fn run_project_action(client: &ApiClient, action: ProjectAction, json: bool) -> Result<()> {
}

async fn run_task_action(client: &ApiClient, action: TaskAction, json: bool) -> Result<()> {
}
```

```rust
// crates/cli/src/output.rs

pub fn print_projects(projects: &[ProjectView], json: bool) {
}

pub fn print_project(p: &ProjectView, json: bool) {
}

pub fn print_tasks(tasks: &[TaskView], json: bool) {
}

pub fn print_task(t: &TaskView, json: bool) {
}

fn truncate(s: &str, max: usize) -> String {
}
```

```toml
# crates/application/Cargo.toml
```

```rust
// crates/application/src/lib.rs
```

```rust
// crates/application/src/use_cases/mod.rs
```

```rust
// crates/application/src/use_cases/project_use_cases.rs

pub fn new(repo: Arc<dyn ProjectRepository>, cache: Arc<dyn CachePort>) -> Self {
}

pub async fn create_project(&self, input: NewProject) -> DomainResult<Project> {
}

pub async fn get_project(&self, id: Uuid) -> DomainResult<Project> {
}

pub async fn list_projects(&self) -> DomainResult<Vec<Project>> {
}

pub async fn update_project(&self, id: Uuid, changes: UpdateProject) -> DomainResult<Project> {
}

pub async fn delete_project(&self, id: Uuid) -> DomainResult<()> {
}
```

```rust
// crates/application/src/use_cases/task_use_cases.rs

fn tasks_cache_key(project_id: Uuid) -> String {
}

pub fn new(repo: Arc<dyn TaskRepository>, cache: Arc<dyn CachePort>) -> Self {
}

pub async fn create_task(&self, input: NewTask) -> DomainResult<Task> {
}

pub async fn get_task(&self, id: Uuid) -> DomainResult<Task> {
}

pub async fn list_tasks(&self, project_id: Uuid) -> DomainResult<Vec<Task>> {
}

pub async fn list_all_tasks(&self) -> DomainResult<Vec<Task>> {
}

pub async fn update_task(&self, id: Uuid, changes: UpdateTask) -> DomainResult<Task> {
}

pub async fn delete_task(&self, id: Uuid) -> DomainResult<()> {
}
```

```toml
# crates/infrastructure/Cargo.toml
```

```rust
// crates/infrastructure/src/lib.rs
```

```rust
// crates/infrastructure/src/http/dto.rs

fn from(p: Project) -> Self {
}

fn from(t: Task) -> Self {
}
```

```rust
// crates/infrastructure/src/http/error.rs

fn from(e: DomainError) -> Self {
}

fn into_response(self) -> Response {
}
```

```rust
// crates/infrastructure/src/http/mod.rs
```

```rust
// crates/infrastructure/src/http/routes.rs

pub fn build_router(state: AppState) -> Router {
}
```

```rust
// crates/infrastructure/src/http/state.rs
```

```rust
// crates/infrastructure/src/http/handlers/mod.rs
```

```rust
// crates/infrastructure/src/http/handlers/project_handlers.rs

pub async fn create_project(
    State(state): State<AppState>,
    Json(req): Json<CreateProjectRequest>,
) -> Result<Json<ProjectResponse>, ApiError> {
}

pub async fn list_projects(
    State(state): State<AppState>,
) -> Result<Json<Vec<ProjectResponse>>, ApiError> {
}

pub async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ProjectResponse>, ApiError> {
}

pub async fn update_project(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateProjectRequest>,
) -> Result<Json<ProjectResponse>, ApiError> {
}

pub async fn delete_project(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, ApiError> {
}
```

```rust
// crates/infrastructure/src/http/handlers/task_handlers.rs

pub async fn create_task(
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
}

pub async fn list_tasks(
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<Vec<TaskResponse>>, ApiError> {
}

pub async fn list_all_tasks(
    State(state): State<AppState>,
) -> Result<Json<Vec<TaskResponse>>, ApiError> {
}

pub async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<TaskResponse>, ApiError> {
}

pub async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
}

pub async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, ApiError> {
}
```

```rust
// crates/infrastructure/src/persistence/mod.rs
```

```rust
// crates/infrastructure/src/persistence/cache/mod.rs
```

```rust
// crates/infrastructure/src/persistence/cache/redis_cache.rs

pub fn new(client: Client) -> Self {
}

async fn get(&self, key: &str) -> Option<String> {
}

async fn set(&self, key: &str, value: &str, ttl_seconds: usize) {
}

async fn invalidate(&self, key: &str) {
}
```

```rust
// crates/infrastructure/src/persistence/postgres/mod.rs
```

```rust
// crates/infrastructure/src/persistence/postgres/project_repo.rs

pub fn new(pool: PgPool) -> Self {
}

fn from(row: ProjectRow) -> Self {
}

async fn create(&self, project: &Project) -> DomainResult<Project> {
}

async fn get_by_id(&self, id: Uuid) -> DomainResult<Option<Project>> {
}

async fn list(&self) -> DomainResult<Vec<Project>> {
}

async fn update(&self, id: Uuid, changes: UpdateProject) -> DomainResult<Project> {
}

async fn delete(&self, id: Uuid) -> DomainResult<()> {
}
```

```rust
// crates/infrastructure/src/persistence/postgres/task_repo.rs

pub fn new(pool: PgPool) -> Self {
}

fn from(row: TaskRow) -> Self {
}

async fn create(&self, task: &Task) -> DomainResult<Task> {
}

async fn get_by_id(&self, id: Uuid) -> DomainResult<Option<Task>> {
}

async fn list_by_project(&self, project_id: Uuid) -> DomainResult<Vec<Task>> {
}

async fn list_all(&self) -> DomainResult<Vec<Task>> {
}

async fn update(&self, id: Uuid, changes: UpdateTask) -> DomainResult<Task> {
}

async fn delete(&self, id: Uuid) -> DomainResult<()> {
}
```

```toml
# crates/domain/Cargo.toml
```

```rust
// crates/domain/src/errors.rs
```

```rust
// crates/domain/src/lib.rs
```

```rust
// crates/domain/src/repositories/cache_port.rs
```

```rust
// crates/domain/src/repositories/mod.rs
```

```rust
// crates/domain/src/repositories/project_repository.rs
```

```rust
// crates/domain/src/repositories/task_repository.rs
```

```rust
// crates/domain/src/entities/mod.rs
```

```rust
// crates/domain/src/entities/project.rs

fn default() -> Self {
}

pub fn as_str(&self) -> &'static str {
}

pub fn from_str(s: &str) -> Self {
}

pub fn new(name: String, description: Option<String>) -> Self {
}
```

```rust
// crates/domain/src/entities/task.rs

fn default() -> Self {
}

pub fn as_str(&self) -> &'static str {
}

pub fn from_str(s: &str) -> Self {
}

fn default() -> Self {
}

pub fn as_str(&self) -> &'static str {
}

pub fn from_str(s: &str) -> Self {
}

pub fn new(
        project_id: Uuid,
        title: String,
        description: Option<String>,
        priority: TaskPriority,
        time_limit_hours: Option<i32>,
    ) -> Self {
}
```

```toml
# crates/client/Cargo.toml
```

```rust
// crates/client/src/api_client.rs

pub fn new(base_url: impl Into<String>) -> Self {
}

pub async fn health(&self) -> Result<String> {
}

pub async fn list_projects(&self) -> Result<Vec<ProjectView>> {
}

pub async fn get_project(&self, id: Uuid) -> Result<ProjectView> {
}

pub async fn create_project(&self, name: String, description: Option<String>) -> Result<ProjectView> {
}

pub async fn update_project(
        &self,
        id: Uuid,
        name: Option<String>,
        description: Option<String>,
        status: Option<String>,
    ) -> Result<ProjectView> {
}

pub async fn delete_project(&self, id: Uuid) -> Result<()> {
}

pub async fn list_tasks(&self, project_id: Uuid) -> Result<Vec<TaskView>> {
}

pub async fn list_all_tasks(&self) -> Result<Vec<TaskView>> {
}

pub async fn get_task(&self, id: Uuid) -> Result<TaskView> {
}

pub async fn create_task(
        &self,
        project_id: Uuid,
        title: String,
        description: Option<String>,
        priority: Option<String>,
        time_limit_hours: Option<i32>,
    ) -> Result<TaskView> {
}

pub async fn update_task(
        &self,
        id: Uuid,
        title: Option<String>,
        description: Option<String>,
        status: Option<String>,
        priority: Option<String>,
        time_limit_hours: Option<i32>,
    ) -> Result<TaskView> {
}

pub async fn update_task_status(&self, id: Uuid, status: String) -> Result<TaskView> {
}

pub async fn delete_task(&self, id: Uuid) -> Result<()> {
}
```

```rust
// crates/client/src/lib.rs
```

```rust
// crates/client/src/models.rs
```

```bash
# scripts/db-export.sh
```

```bash
# scripts/db-import.sh
```

```bash
# scripts/migrate-volumes.sh
```

```text
// scripts/pm_app_backup.sql
```
