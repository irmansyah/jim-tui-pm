-- crates/backend/migrations/0002_add_task_time_limit.sql
ALTER TABLE tasks ADD COLUMN IF NOT EXISTS time_limit_hours INTEGER;
