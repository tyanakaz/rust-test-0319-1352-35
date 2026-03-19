use std::sync::Arc;

use domain::entity::Task;
use domain::error::DomainError;
use domain::repository::TaskRepository;
use domain::value_object::TaskTitle;

pub struct CreateTaskInput {
    pub title: String,
}

pub struct CreateTaskOutput {
    pub id: String,
    pub title: String,
    pub status: String,
    pub created_at: String,
}

pub async fn execute(
    repo: Arc<dyn TaskRepository>,
    input: CreateTaskInput,
) -> Result<CreateTaskOutput, DomainError> {
    let title = TaskTitle::try_from(input.title)?;
    let task = Task::new(title);

    repo.save(&task).await?;

    Ok(CreateTaskOutput {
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

    #[tokio::test]
    async fn create_task_success() {
        let repo = Arc::new(MockTaskRepository::new());
        let input = CreateTaskInput {
            title: "テストタスク".to_string(),
        };

        let result = execute(repo.clone(), input).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.title, "テストタスク");
        assert_eq!(output.status, "todo");
        assert_eq!(repo.count().await, 1);
    }

    #[tokio::test]
    async fn create_task_empty_title_rejected() {
        let repo = Arc::new(MockTaskRepository::new());
        let input = CreateTaskInput {
            title: "".to_string(),
        };

        let result = execute(repo, input).await;
        assert!(result.is_err());
    }
}
