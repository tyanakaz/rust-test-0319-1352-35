use std::sync::Arc;

use domain::error::DomainError;
use domain::repository::TaskRepository;
use domain::value_object::TaskId;

pub async fn execute(repo: Arc<dyn TaskRepository>, id: TaskId) -> Result<(), DomainError> {
    repo.find_by_id(&id)
        .await?
        .ok_or_else(|| DomainError::NotFound(id.to_string()))?;

    repo.delete(&id).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usecase::tests::MockTaskRepository;
    use domain::entity::Task;
    use domain::value_object::TaskTitle;

    #[tokio::test]
    async fn delete_existing_task() {
        let repo = Arc::new(MockTaskRepository::new());
        let title = TaskTitle::try_from("テスト".to_string()).unwrap();
        let task = Task::new(title);
        let task_id = task.id().clone();
        repo.save(&task).await.unwrap();

        let result = execute(repo.clone(), task_id).await;
        assert!(result.is_ok());
        assert_eq!(repo.count().await, 0);
    }

    #[tokio::test]
    async fn delete_nonexistent_task_returns_not_found() {
        let repo = Arc::new(MockTaskRepository::new());
        let result = execute(repo, TaskId::new()).await;
        assert!(matches!(result, Err(DomainError::NotFound(_))));
    }
}
