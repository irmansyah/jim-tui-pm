// crates/infrastructure/src/persistence/postgres/mod.rs
pub mod project_repo;
pub mod task_repo;

pub use project_repo::PostgresProjectRepository;
pub use task_repo::PostgresTaskRepository;
