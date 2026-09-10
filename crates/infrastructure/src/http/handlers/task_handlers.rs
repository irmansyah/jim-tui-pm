// crates/infrastructure/src/http/handlers/task_handlers.rs
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{DateTime, Utc};
use domain::{DomainError, NewTask, TaskPriority, TaskStatus, UpdateTask};
use uuid::Uuid;

use crate::http::{dto::*, error::ApiError, state::AppState};

/// Parses an RFC3339 date string from the wire into a UTC timestamp,
/// turning a malformed value into a 400 (via ApiError's DomainError::Validation
/// mapping) rather than silently dropping it or panicking.
fn parse_rfc3339(s: &str, field: &str) -> Result<DateTime<Utc>, ApiError> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|_| ApiError::from(DomainError::Validation(format!("invalid {field}: {s}"))))
}

fn parse_opt_rfc3339(s: &Option<String>, field: &str) -> Result<Option<DateTime<Utc>>, ApiError> {
    match s {
        Some(s) => parse_rfc3339(s, field).map(Some),
        None => Ok(None),
    }
}

pub async fn create_task(
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
    let start_date = parse_opt_rfc3339(&req.start_date, "start_date")?;
    let end_date = parse_opt_rfc3339(&req.end_date, "end_date")?;

    let task = state
        .task_use_cases
        .create_task(NewTask {
            project_id,
            title: req.title,
            description: req.description,
            priority: req.priority.map(|p| TaskPriority::from_str(&p)),
            time_limit_hours: req.time_limit_hours,
            start_date,
            end_date,
        })
        .await?;
    Ok(Json(task.into()))
}

pub async fn list_tasks(
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<Vec<TaskResponse>>, ApiError> {
    let tasks = state.task_use_cases.list_tasks(project_id).await?;
    Ok(Json(tasks.into_iter().map(Into::into).collect()))
}

/// GET /api/tasks — every task across every project, for the unified
/// "all projects" board.
pub async fn list_all_tasks(
    State(state): State<AppState>,
) -> Result<Json<Vec<TaskResponse>>, ApiError> {
    let tasks = state.task_use_cases.list_all_tasks().await?;
    Ok(Json(tasks.into_iter().map(Into::into).collect()))
}

pub async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<TaskResponse>, ApiError> {
    let task = state.task_use_cases.get_task(id).await?;
    Ok(Json(task.into()))
}

pub async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
    // UpdateTask uses Option<Option<DateTime<Utc>>> for start_date/end_date:
    // outer None = "field absent from request, leave unchanged"; outer
    // Some(inner) = "field was present, set to inner" (inner may be None
    // if the request explicitly sent an empty/null value, which we treat
    // as "clear it"). Since UpdateTaskRequest's fields are plain
    // Option<String>, we can't currently tell "field omitted" from "field
    // sent as null" — both deserialize to None — so for now: present +
    // non-empty -> Some(Some(dt)), anything else -> None (no change).
    // This matches how the TUI currently uses this endpoint (it only ever
    // sends a concrete value or omits the field). If you later want an
    // explicit "clear this date" affordance in the TUI, switch
    // UpdateTaskRequest's date fields to `Option<Option<String>>` with
    // `#[serde(default, deserialize_with = "...")]` double-option handling,
    // and thread that through here instead.
    let start_date = match &req.start_date {
        Some(s) => Some(Some(parse_rfc3339(s, "start_date")?)),
        None => None,
    };
    let end_date = match &req.end_date {
        Some(s) => Some(Some(parse_rfc3339(s, "end_date")?)),
        None => None,
    };

    let changes = UpdateTask {
        title: req.title,
        description: req.description,
        status: req.status.map(|s| TaskStatus::from_str(&s)),
        priority: req.priority.map(|p| TaskPriority::from_str(&p)),
        time_limit_hours: req.time_limit_hours,
        start_date,
        end_date,
    };
    let task = state.task_use_cases.update_task(id, changes).await?;
    Ok(Json(task.into()))
}

pub async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, ApiError> {
    state.task_use_cases.delete_task(id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
