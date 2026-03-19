use std::sync::Arc;

use domain::error::DomainError;
use domain::repository::TaskRepository;
use domain::value_object::{TaskId, TaskStatus};

pub struct UpdateTaskStatusInput {
    pub id: TaskId,
    pub status: TaskStatus,
}

pub struct UpdateTaskStatusOutput {
    pub id: String,
    pub title: String,
    pub status: String,
    pub created_at: String,
}

pub async fn execute(
    repo: Arc<dyn TaskRepository>,
    input: UpdateTaskStatusInput,
) -> Result<UpdateTaskStatusOutput, DomainError> {
    let mut task = repo
        .find_by_id(&input.id)
        .await?
        .ok_or_else(|| DomainError::NotFound(input.id.to_string()))?;

    task.transition_status(input.status)?;
    repo.save(&task).await?;

    Ok(UpdateTaskStatusOutput {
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
    async fn update_status_todo_to_in_progress() {
        let repo = Arc::new(MockTaskRepository::new());
        let title = TaskTitle::try_from("テスト".to_string()).unwrap();
        let task = Task::new(title);
        let task_id = task.id().clone();
        repo.save(&task).await.unwrap();

        let input = UpdateTaskStatusInput {
            id: task_id,
            status: TaskStatus::InProgress,
        };
        let result = execute(repo, input).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().status, "in_progress");
    }

    #[tokio::test]
    async fn update_status_invalid_transition_rejected() {
        let repo = Arc::new(MockTaskRepository::new());
        let title = TaskTitle::try_from("テスト".to_string()).unwrap();
        let task = Task::new(title);
        let task_id = task.id().clone();
        repo.save(&task).await.unwrap();

        let input = UpdateTaskStatusInput {
            id: task_id,
            status: TaskStatus::Done,
        };
        let result = execute(repo, input).await;
        assert!(matches!(
            result,
            Err(DomainError::InvalidStatusTransition { .. })
        ));
    }
}
