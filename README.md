> **Verified:** the full workspace (`domain`, `application`, `infrastructure`, `backend`, `client`, `tui`, `cli`) compiles cleanly with zero warnings, `pm-backend` + `mypm` were run end-to-end against real Postgres/Redis instances (project/task create, list, update, status transitions, cache invalidation, delete, 404 handling, task time limits, and the cross-project `/api/tasks` endpoint all verified — including the new `0002_add_task_time_limit.sql` migration applying cleanly), and both the `config.json` merge logic and the keybinding parser have unit test coverage (`cargo test --workspace`, 7/7 passing). The committed `Cargo.lock` pins a known-good dependency set — just run `cargo build --workspace` as-is.
>
> **Picking this project up in a new session?** Read [`CARRYFORWARD.md`](./CARRYFORWARD.md) first — it has current status, known bugs (text-input cursor movement, missing delete confirmation, missing task detail view), and a backlog, so you don't have to rediscover the project from scratch.

# pm-app — Project Management (Ratatui TUI + Axum/Redis/Sqlx backend + CLI)

A project/task management tool with a **Trello/Notion-style TUI**
(Ratatui), a **command-line client** (`mypm`) for scripting, and a REST
backend (Axum + SQLx/Postgres + Redis) — all organized as a Cargo
workspace using **Clean Architecture**.

## Architecture

```
crates/
  domain/          Entities (Project, Task), value objects (statuses,
                    priority), and repository/cache PORTS (traits only).
                    Zero framework dependencies.

  application/      Use cases (CreateProject, ListTasks, ...) that
                    orchestrate domain ports. No sqlx/redis/axum here —
                    only trait objects (Arc<dyn ProjectRepository>, etc).

  infrastructure/   ADAPTERS implementing the domain ports:
                      - persistence/postgres  -> SQLx repository impls
                      - persistence/cache     -> Redis CachePort impl
                      - http                  -> Axum routes/handlers/DTOs
                    This is the only crate that knows about Postgres,
                    Redis or Axum concretely.

  backend/          Composition root (binary: pm-backend). Reads env
                    config, builds the Postgres pool + Redis client,
                    wires adapters into use cases, and starts the Axum
                    server. Owns SQL migrations.

  client/           Shared REST client (library). Speaks the backend's
                    public JSON contract over HTTP via reqwest — this is
                    what a real external integration would depend on.
                    Used by both `tui` and `cli` so they never duplicate
                    request/response logic. Also owns `due.rs`, the
                    shared "is this task due soon" date math so the
                    TUI's due-today filter and the CLI's `--due-within`
                    flag can never drift out of sync.

  tui/              Ratatui client (binary: pm-tui). A Trello/Notion-
                    style board rendered in the terminal — see below.
                    `config.rs` loads and merges config.json (colors,
                    card layout, keybindings) at startup; `keymap.rs`
                    holds the remappable Normal-mode action bindings;
                    `datetime.rs` computes the "time left" tag/bar shown
                    on task cards; `ui/all_tasks.rs` renders the
                    cross-project board.

  cli/              Scriptable command-line client (binary: mypm),
                    covering every CRUD operation for automation/CI use.
```

Dependency direction is strictly inward:
`infrastructure -> application -> domain`, with `backend`, `client`,
`tui` and `cli` as outermost composition/delivery layers. Note that
`tui`/`cli` depend only on `client` — never on `domain`/`application`/
`infrastructure` — the same as any third-party integration would.

## Running it

### 1. Start Postgres + Redis

```bash
docker compose up -d
```

### 2. Configure environment

```bash
cp .env.example .env
```

### 3. Run the backend

```bash
cargo run -p backend
```

This runs the SQL migrations automatically on startup and serves the API
on `http://localhost:8080` (see `crates/backend/migrations/0001_init.sql`).

### 4a. Run the TUI (Kanban board)

```bash
cargo run -p tui
```

### 4b. Or use the CLI

```bash
cargo run -p cli -- project create --name "Website Revamp"
# or, once built:
./target/debug/mypm project list
```

## The TUI: a Trello/Notion-style board, in your terminal

**Projects screen** — each project renders as its own rounded card, not
a plain list row: name in the title bar, a colored status badge
(top-right), and a description preview. The card border and badge color
map to project status (planning = lavender, active = green, on hold =
amber, completed = blue, archived = slate). Press `a` here to jump into
the **unified all-projects board** (see below).

**Tasks screen** — a real 4-column Kanban board (`To Do` · `In Progress`
· `In Review` · `Done`), each column color-coded by status. Every task
is its own small card inside its column, with the card border colored
by **priority** (low = green, medium = blue, high = amber, urgent =
red) so you can scan urgency at a glance, Trello-label style. The
focused card gets a bold double border. Cards can also show:

- a **time limit** chip (⏱ 3h) when the task has one set;
- a **time-left tag** on the meta line, derived from the task's due
  date (`end_date`): once there's more than a day of runway it reads
  `Nd left`; under 24h it switches to a short colored countdown
  (green → yellow → red as the deadline approaches), and an overdue
  task shows `⚠ OVERDUE` in red;
- optionally, a full-width **time-left progress bar** on its own row at
  the bottom of the card (off by default — see `task_card.show_time_left_bar`
  in the config section below) for a more prominent countdown once
  under 24h remain.

Press `T` to toggle a **"due today" filter** on the board — narrows both
this screen and the unified board down to tasks due today or already
overdue, with a `📅 due today (N)` count in the header while it's active.

**Unified board (`a` from Projects)** — the same 4-column Kanban layout,
but aggregating every task from every project into one view. Each card
gets a `[project name]` tag on its meta line so you can tell tasks
apart, plus the same time-left tag/bar as above. Editing, advancing
status, and deleting all work here exactly like the per-project board;
creating a new task doesn't (a task always belongs to a specific
project, so `n` only appears on the per-project Tasks screen). The `T`
due-today toggle works here too, independently narrowing this board.

**Creating or editing a task** walks the same 4-step wizard either way
(pre-filled with existing values when editing):
1. Title
2. Description (optional)
3. Priority — a colored chip picker (`1`-`4` or `←/→` + Enter), like
   choosing a Trello label
4. Time limit in hours — type digits, Enter to confirm, leave blank for
   no limit

`Esc` cancels the wizard at any step without saving.

### Configuring the TUI: `config.json`

Colors, which fields appear on each card, and keybindings are all
configurable via a JSON file — no rebuild needed. Resolution order
(first match wins):

1. **`./config.json`** — the current working directory. This is the dev
   path: run `cargo run -p tui` (or `pm-tui`) from the repo root and the
   `config.json` already committed there is picked up automatically.
2. **`~/.config/pm-app/config.json`** (or `$XDG_CONFIG_HOME/pm-app/config.json`
   if set; falls back to `%USERPROFILE%\.config\pm-app\config.json` on
   Windows) — where an installed copy of `pm-tui` should keep its config.
3. Built-in defaults, if neither file exists (or fails to parse — a
   warning is printed to stderr and the app still starts).

The file is a **partial overlay**: omit anything you don't want to
change and it keeps the built-in default. `pm-tui` prints which path it
loaded (or that it fell back to defaults) to stderr on startup.

```json
{
  "api": { "base_url": "http://127.0.0.1:8080" },
  "theme": {
    "text_primary": "#FFFFFF",
    "text_muted": "#8A8A99",
    "project_status": {
      "planning": "#B496FF",
      "active": "#58C78A",
      "on_hold": "#F0B43C",
      "completed": "#60A5FA",
      "archived": "#78788A"
    },
    "task_status": {
      "todo": "#94A3B8",
      "in_progress": "#60A5FA",
      "in_review": "#F0B43C",
      "done": "#58C78A"
    },
    "priority": {
      "low": "#58C78A",
      "medium": "#60A5FA",
      "high": "#F0B43C",
      "urgent": "#FF3B6B"
    },
    "time_left_ok": "#58C78A",
    "time_left_warn": "#F0B43C",
    "time_left_danger": "#FF3B6B"
  },
  "project_card": {
    "show_status_badge": true,
    "show_description": true,
    "show_created_at": true,
    "description_max_chars": 80
  },
  "task_card": {
    "show_priority": true,
    "show_description": true,
    "show_id_suffix": true,
    "show_time_limit": true,
    "show_time_left": true,
    "show_time_left_bar": false,
    "description_max_chars": 60
  },
  "keybindings": {
    "quit": ["q"],
    "move_up": ["up", "k"],
    "move_down": ["down", "j"],
    "move_left": ["left", "h"],
    "move_right": ["right", "l"],
    "confirm": ["enter", "space"],
    "new": ["n"],
    "edit": ["e"],
    "delete": ["d"],
    "refresh": ["r"],
    "back": ["esc", "backspace"],
    "all_tasks": ["a"],
    "toggle_due_today": ["T"]
  }
}
```

- **`theme.*`** — any 6-digit hex color (`"#RRGGBB"`). Unknown/invalid
  values are ignored and fall back to the default for that key.
  `time_left_ok`/`time_left_warn`/`time_left_danger` color the
  countdown tag/bar as a task's deadline approaches (green → yellow →
  red).
- **`project_card.*`** — toggles the status badge, description line, and
  a created-at line on each project card, plus a max length for the
  truncated description. Card height adapts automatically: turning
  everything off renders a minimal 2-row card (just the title/badge
  border); turning everything on renders the fullest card.
- **`task_card.*`** — same idea for Kanban task cards: toggle the
  priority chip, description line, time-limit chip, and a short `#id`
  suffix, all sharing one meta row (plus a description row when
  enabled). `show_time_left` (default `true`) controls the compact
  `Nd left` tag / inline countdown on that same meta row;
  `show_time_left_bar` (default `false`) additionally reserves a whole
  extra row at the bottom of the card for a full-width countdown bar,
  which only draws once a task is under 24h from its deadline.
- **`api.base_url`** — default backend URL; still overridable per-run
  via the `PM_API_URL` environment variable, which takes precedence
  over the config file.
- **`keybindings.*`** — remap any Normal-mode action to one or more
  keys (checked in order, first match wins per action). Accepts named
  keys (`up`, `down`, `left`, `right`, `enter`/`return`,
  `esc`/`escape`, `space`, `backspace`, `tab`) case-insensitively, or a
  single character (`"n"`, `"q"`, `"1"`, ...). Omit an action to keep
  its default. **Scope:** only Normal-mode navigation/actions are
  remappable (move, confirm, new, edit, delete, refresh, back, quit,
  all-tasks, toggle-due-today). Typing into a title/description field
  or the numeric time-limit step always accepts literal keys and isn't
  affected by this section.

## TUI keybindings

These are the **defaults** — every one of them can be remapped via
`keybindings` in config.json (see above).

**Projects screen:** `↑/k ↓/j` move between cards · `Enter` open board ·
`a` open the unified all-projects board · `n` new project · `d` delete ·
`r` refresh · `q` quit

**Tasks screen (per-project Kanban board):** `←/h →/l` move between
columns · `↑/k ↓/j` move between cards in a column · `Enter`/`Space`
advance a task to the next status · `n` new task (opens the 4-step
wizard) · `e` edit the selected task (same wizard, pre-filled) · `d`
delete · `T` toggle the due-today filter · `Esc`/`Backspace` back to
projects · `q` quit

**All-projects board:** same as the Tasks screen, minus `n` (task
creation always happens on a specific project's board); `T` toggles the
due-today filter here too.

## The CLI: `mypm`

Full CRUD for both projects and tasks, for scripting or CI, sharing the
exact same HTTP client as the TUI.

```bash
# Base URL resolution: --api-url flag > $PM_API_URL > http://127.0.0.1:8080

# Projects
mypm project list [--json]
mypm project get <id>
mypm project create --name "Website Revamp" [--description "..."]
mypm project update <id> [--name ...] [--description ...] [--status planning|active|on_hold|completed|archived]
mypm project delete <id>

# Tasks
mypm task list <project_id> [--json] [--due-within <days>]
mypm task list-all [--json] [--due-within <days>]        # every task, every project
mypm task get <id>
mypm task create <project_id> --title "Design homepage" [--description ...] [--priority low|medium|high|urgent] [--time-limit <hours>]
mypm task update <id> [--title ...] [--description ...] [--status todo|in_progress|in_review|done] [--priority ...] [--time-limit <hours>]
mypm task delete <id>

# Health check
mypm health
```

`--due-within <days>` filters the list down to tasks whose due date
(`end_date`) falls within that many days from today — `0` means "due
today or already overdue," `1` means "today or tomorrow," and so on.
It's the same date logic the TUI's `T` filter uses, so the two always
agree:

```bash
mypm task list-all --due-within 0     # due today or overdue
mypm task list-all --due-within 2     # due today, tomorrow, or the day after
mypm task list <project_id> --due-within 1 --json
```

The plain-text table also grew a `DUE` column (and `mypm task get`
prints a `Due:` line) showing each task's `end_date`, or `-`/`(none)`
if it isn't set.

Every subcommand supports `--json` for machine-readable output (handy
for piping into `jq` or other scripts):

```bash
PROJECT_ID=$(mypm project create --name "Launch" --json | jq -r .id)
mypm task create "$PROJECT_ID" --title "Write announcement" --priority high --time-limit 3 --json
```

Run `mypm --help`, `mypm project --help`, or `mypm task create --help`
for full argument reference at any time.

## API

| Method | Path                              | Description               |
|--------|-----------------------------------|----------------------------|
| GET    | /health                           | Liveness check              |
| GET    | /api/projects                     | List projects (cached)    |
| POST   | /api/projects                     | Create project             |
| GET    | /api/projects/:id                 | Get project                 |
| PATCH  | /api/projects/:id                 | Update project              |
| DELETE | /api/projects/:id                 | Delete project              |
| GET    | /api/projects/:project_id/tasks   | List tasks in project (cached) |
| POST   | /api/projects/:project_id/tasks   | Create task                 |
| GET    | /api/tasks                        | List every task, all projects (cached) — powers the unified board |
| GET    | /api/tasks/:id                    | Get task                     |
| PATCH  | /api/tasks/:id                    | Update task (title/description/status/priority/time_limit_hours) |
| DELETE | /api/tasks/:id                    | Delete task                  |

Project/task list reads use a Redis cache-aside pattern (30s TTL);
writes invalidate the relevant cache key. Due-date filtering
(`--due-within` in the CLI, the `T` toggle in the TUI) happens
**client-side** in the shared `client` crate after fetching — there's no
corresponding backend query parameter, so it works uniformly against
both the per-project and cross-project endpoints without any API
changes.

## Known issues

The TUI has three known gaps being tracked for the next work session —
see [`CARRYFORWARD.md`](./CARRYFORWARD.md) for full detail on each:

- **Text input cursor can't move left/right.** Every text-entry step
  (project name/description, task title/description, time-limit digits)
  only supports typing at the end and Backspace — no cursor
  positioning, no Home/End, no inserting mid-string.
- **No delete confirmation.** The Delete keybinding (`d` by default)
  removes a project or task immediately, with no "are you sure" prompt.
- **No full task detail view.** Cards truncate descriptions and don't
  show every field; there's no screen to see a task's complete,
  untruncated information at once.

## Extending

- Add auth: introduce a `User` entity in `domain`, a JWT middleware in
  `infrastructure::http`, and thread `user_id` through use cases. Both
  `client` (add an auth header/token) and `cli` (a `--token`/config
  file) would need a small follow-up change.
- Swap Postgres for another store: implement `ProjectRepository`/
  `TaskRepository` in a new `infrastructure::persistence::*` module —
  `application` and `domain` don't change.
- Add project members or comments: extend the `Task`/`Project`
  entities, migrations, DTOs, `client` models, and use cases following
  the same pattern used for `start_date`/`end_date` and time limits.
- Push due-date filtering server-side: today `--due-within`/`T` filter
  client-side after fetching the full list; adding a query parameter to
  `GET /api/tasks` and `GET /api/projects/:id/tasks` (plus the matching
  repository method) would let it scale past a full in-memory filter for
  very large task lists.
- Add a new delivery mechanism (e.g. a web UI): depend on `client` the
  same way `tui`/`cli` do — no backend changes needed.
