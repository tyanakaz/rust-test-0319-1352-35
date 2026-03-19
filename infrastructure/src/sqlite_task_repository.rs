use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::sqlite::SqlitePool;
use sqlx::Row;
use uuid::Uuid;

use domain::entity::Task;
use domain::error::DomainError;
use domain::repository::TaskRepository;
use domain::value_object::{TaskId, TaskStatus, TaskTitle};

pub struct SqliteTaskRepository {
    pool: SqlitePool,
}

impl SqliteTaskRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TaskRepository for SqliteTaskRepository {
    async fn save(&self, task: &Task) -> Result<(), DomainError> {
        let id = task.id().as_uuid().to_string();
        let title = task.title().as_str();
        let status = task.status().to_string();
        let created_at = task.created_at().to_rfc3339();

        sqlx::query(
            r#"
            INSERT INTO tasks (id, title, status, created_at)
            VALUES (?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                status = excluded.status
            "#,
        )
        .bind(&id)
        .bind(title)
        .bind(&status)
        .bind(&created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::NotFound(format!("DB error: {}", e)))?;

        Ok(())
    }

    async fn find_by_id(&self, id: &TaskId) -> Result<Option<Task>, DomainError> {
        let id_str = id.as_uuid().to_string();

        let row = sqlx::query("SELECT id, title, status, created_at FROM tasks WHERE id = ?")
            .bind(&id_str)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DomainError::NotFound(format!("DB error: {}", e)))?;

        match row {
            Some(row) => {
                let task = row_to_task(&row)?;
                Ok(Some(task))
            }
            None => Ok(None),
        }
    }

    async fn find_all(&self) -> Result<Vec<Task>, DomainError> {
        let rows =
            sqlx::query("SELECT id, title, status, created_at FROM tasks ORDER BY created_at DESC")
                .fetch_all(&self.pool)
                .await
                .map_err(|e| DomainError::NotFound(format!("DB error: {}", e)))?;

        rows.iter().map(row_to_task).collect()
    }

    async fn delete(&self, id: &TaskId) -> Result<(), DomainError> {
        let id_str = id.as_uuid().to_string();

        sqlx::query("DELETE FROM tasks WHERE id = ?")
            .bind(&id_str)
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::NotFound(format!("DB error: {}", e)))?;

        Ok(())
    }
}

fn row_to_task(row: &sqlx::sqlite::SqliteRow) -> Result<Task, DomainError> {
    let id_str: String = row.get("id");
    let title_str: String = row.get("title");
    let status_str: String = row.get("status");
    let created_at_str: String = row.get("created_at");

    let uuid = Uuid::parse_str(&id_str)
        .map_err(|e| DomainError::NotFound(format!("Invalid UUID: {}", e)))?;
    let id = TaskId::from_uuid(uuid);

    let title = TaskTitle::try_from(title_str)?;

    let status = TaskStatus::try_from(status_str.as_str())
        .map_err(|_| DomainError::NotFound(format!("Invalid status: {}", status_str)))?;

    let created_at = DateTime::parse_from_rfc3339(&created_at_str)
        .map_err(|e| DomainError::NotFound(format!("Invalid datetime: {}", e)))?
        .with_timezone(&Utc);

    Ok(Task::reconstruct(id, title, status, created_at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::repository::TaskRepository;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn setup() -> SqliteTaskRepository {
        let pool = SqlitePoolOptions::new()
            .connect("sqlite::memory:")
            .await
            .unwrap();

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY NOT NULL,
                title TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'todo',
                created_at TEXT NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .unwrap();

        SqliteTaskRepository::new(pool)
    }

    #[tokio::test]
    async fn save_and_find_by_id() {
        let repo = setup().await;
        let title = TaskTitle::try_from("統合テスト".to_string()).unwrap();
        let task = Task::new(title);
        let task_id = task.id().clone();

        repo.save(&task).await.unwrap();

        let found = repo.find_by_id(&task_id).await.unwrap();
        assert!(found.is_some());
        let found = found.unwrap();
        assert_eq!(found.title().as_str(), "統合テスト");
        assert_eq!(found.status(), TaskStatus::Todo);
    }

    #[tokio::test]
    async fn find_by_id_not_found() {
        let repo = setup().await;
        let result = repo.find_by_id(&TaskId::new()).await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn save_update_and_find() {
        let repo = setup().await;
        let title = TaskTitle::try_from("更新テスト".to_string()).unwrap();
        let mut task = Task::new(title);
        let task_id = task.id().clone();
        repo.save(&task).await.unwrap();

        task.transition_status(TaskStatus::InProgress).unwrap();
        repo.save(&task).await.unwrap();

        let found = repo.find_by_id(&task_id).await.unwrap().unwrap();
        assert_eq!(found.status(), TaskStatus::InProgress);
    }

    #[tokio::test]
    async fn find_all() {
        let repo = setup().await;

        for name in &["タスクA", "タスクB"] {
            let title = TaskTitle::try_from(name.to_string()).unwrap();
            let task = Task::new(title);
            repo.save(&task).await.unwrap();
        }

        let tasks = repo.find_all().await.unwrap();
        assert_eq!(tasks.len(), 2);
    }

    #[tokio::test]
    async fn delete_task() {
        let repo = setup().await;
        let title = TaskTitle::try_from("削除テスト".to_string()).unwrap();
        let task = Task::new(title);
        let task_id = task.id().clone();
        repo.save(&task).await.unwrap();

        repo.delete(&task_id).await.unwrap();

        let found = repo.find_by_id(&task_id).await.unwrap();
        assert!(found.is_none());
    }
}
