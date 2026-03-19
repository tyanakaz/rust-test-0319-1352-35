use std::sync::Arc;

use domain::error::DomainError;
use domain::repository::TaskRepository;

pub struct TaskListItem {
    pub id: String,
    pub title: String,
    pub status: String,
    pub created_at: String,
}

pub async fn execute(repo: Arc<dyn TaskRepository>) -> Result<Vec<TaskListItem>, DomainError> {
    let tasks = repo.find_all().await?;

    Ok(tasks
        .into_iter()
        .map(|task| TaskListItem {
            id: task.id().to_string(),
            title: task.title().as_str().to_string(),
            status: task.status().to_string(),
            created_at: task.created_at().to_rfc3339(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usecase::tests::MockTaskRepository;
    use domain::entity::Task;
    use domain::value_object::TaskTitle;

    #[tokio::test]
    async fn list_empty() {
        let repo = Arc::new(MockTaskRepository::new());
        let result = execute(repo).await.unwrap();
        assert!(result.is_empty());
    }

    #[tokio::test]
    async fn list_multiple_tasks() {
        let repo = Arc::new(MockTaskRepository::new());

        for name in &["タスク1", "タスク2", "タスク3"] {
            let title = TaskTitle::try_from(name.to_string()).unwrap();
            let task = Task::new(title);
            repo.save(&task).await.unwrap();
        }

        let result = execute(repo).await.unwrap();
        assert_eq!(result.len(), 3);
    }
}
