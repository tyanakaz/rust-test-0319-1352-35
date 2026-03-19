use std::sync::Arc;

use domain::error::DomainError;
use domain::repository::TaskRepository;
use domain::value_object::TaskId;

pub struct GetTaskOutput {
    pub id: String,
    pub title: String,
    pub status: String,
    pub created_at: String,
}

pub async fn execute(
    repo: Arc<dyn TaskRepository>,
    id: TaskId,
) -> Result<GetTaskOutput, DomainError> {
    let task = repo
        .find_by_id(&id)
        .await?
        .ok_or_else(|| DomainError::NotFound(id.to_string()))?;

    Ok(GetTaskOutput {
        id: task.id().to_string(),
        title: task.title().as_str().to_string(),
        status: task.status().to_string(),
        created_at: task.created_at().to_rfc3339(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usecase::tests::MockTaskRepository;
    use domain::entity::Task;
    use domain::value_object::TaskTitle;

    #[tokio::test]
    async fn get_existing_task() {
        let repo = Arc::new(MockTaskRepository::new());
        let title = TaskTitle::try_from("テスト".to_string()).unwrap();
        let task = Task::new(title);
        let task_id = task.id().clone();
        repo.save(&task).await.unwrap();

        let result = execute(repo, task_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().title, "テスト");
    }

    #[tokio::test]
    async fn get_nonexistent_task_returns_not_found() {
        let repo = Arc::new(MockTaskRepository::new());
        let result = execute(repo, TaskId::new()).await;
        assert!(matches!(result, Err(DomainError::NotFound(_))));
    }
}
