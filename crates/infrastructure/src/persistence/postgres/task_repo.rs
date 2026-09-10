// crates/infrastructure/src/persistence/postgres/task_repo.rs
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::{DomainError, DomainResult, Task, TaskPriority, TaskRepository, TaskStatus, UpdateTask};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

pub struct PostgresTaskRepository {
    pool: PgPool,
}

impl PostgresTaskRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct TaskRow {
    id: Uuid,
    project_id: Uuid,
    title: String,
    description: Option<String>,
    status: String,
    priority: String,
    time_limit_hours: Option<i32>,
    start_date: Option<DateTime<Utc>>,
    end_date: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<TaskRow> for Task {
    fn from(row: TaskRow) -> Self {
        Task {
            id: row.id,
            project_id: row.project_id,
            title: row.title,
            description: row.description,
            status: TaskStatus::from_str(&row.status),
            priority: TaskPriority::from_str(&row.priority),
            time_limit_hours: row.time_limit_hours,
            start_date: row.start_date,
            end_date: row.end_date,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const SELECT_COLUMNS: &str = "id, project_id, title, description, status, priority, time_limit_hours, start_date, end_date, created_at, updated_at";

#[async_trait]
impl TaskRepository for PostgresTaskRepository {
    async fn create(&self, task: &Task) -> DomainResult<Task> {
        let query = format!(
            r#"INSERT INTO tasks (id, project_id, title, description, status, priority, time_limit_hours, start_date, end_date, created_at, updated_at)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
               RETURNING {SELECT_COLUMNS}"#
        );
        let row = sqlx::query_as::<_, TaskRow>(&query)
            .bind(task.id)
            .bind(task.project_id)
            .bind(&task.title)
            .bind(&task.description)
            .bind(task.status.as_str())
            .bind(task.priority.as_str())
            .bind(task.time_limit_hours)
            .bind(task.start_date)
            .bind(task.end_date)
            .bind(task.created_at)
            .bind(task.updated_at)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(row.into())
    }

    async fn get_by_id(&self, id: Uuid) -> DomainResult<Option<Task>> {
        let query = format!("SELECT {SELECT_COLUMNS} FROM tasks WHERE id = $1");
        let row = sqlx::query_as::<_, TaskRow>(&query)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(row.map(Into::into))
    }

    async fn list_by_project(&self, project_id: Uuid) -> DomainResult<Vec<Task>> {
        let query =
            format!("SELECT {SELECT_COLUMNS} FROM tasks WHERE project_id = $1 ORDER BY created_at DESC");
        let rows = sqlx::query_as::<_, TaskRow>(&query)
            .bind(project_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn list_all(&self) -> DomainResult<Vec<Task>> {
        let query = format!("SELECT {SELECT_COLUMNS} FROM tasks ORDER BY created_at DESC");
        let rows = sqlx::query_as::<_, TaskRow>(&query)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, id: Uuid, changes: UpdateTask) -> DomainResult<Task> {
        let existing = self.get_by_id(id).await?.ok_or(DomainError::NotFound)?;
        let title = changes.title.unwrap_or(existing.title);
        let description = changes.description.or(existing.description);
        let status = changes.status.unwrap_or(existing.status);
        let priority = changes.priority.unwrap_or(existing.priority);
        let time_limit_hours = changes.time_limit_hours.or(existing.time_limit_hours);
        // Option<Option<_>>: outer None = "leave unchanged", Some(x) = "set to x" (x may itself be None to clear).
        let start_date = changes.start_date.unwrap_or(existing.start_date);
        let end_date = changes.end_date.unwrap_or(existing.end_date);
        let now = Utc::now();

        let query = format!(
            r#"UPDATE tasks SET title = $1, description = $2, status = $3, priority = $4, time_limit_hours = $5, start_date = $6, end_date = $7, updated_at = $8
               WHERE id = $9
               RETURNING {SELECT_COLUMNS}"#
        );
        let row = sqlx::query_as::<_, TaskRow>(&query)
            .bind(title)
            .bind(description)
            .bind(status.as_str())
            .bind(priority.as_str())
            .bind(time_limit_hours)
            .bind(start_date)
            .bind(end_date)
            .bind(now)
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(row.into())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM tasks WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(())
    }
}
