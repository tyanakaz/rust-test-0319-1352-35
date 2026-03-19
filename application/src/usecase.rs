pub mod create_task;
pub mod delete_task;
pub mod get_task;
pub mod list_tasks;
pub mod update_task_status;

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;

    use async_trait::async_trait;
    use tokio::sync::Mutex;

    use domain::entity::Task;
    use domain::error::DomainError;
    use domain::repository::TaskRepository;
    use domain::value_object::TaskId;

    pub struct MockTaskRepository {
        store: Arc<Mutex<HashMap<String, Task>>>,
    }

    impl MockTaskRepository {
        pub fn new() -> Self {
            Self {
                store: Arc::new(Mutex::new(HashMap::new())),
            }
        }

        pub async fn count(&self) -> usize {
            self.store.lock().await.len()
        }
    }

    #[async_trait]
    impl TaskRepository for MockTaskRepository {
        async fn save(&self, task: &Task) -> Result<(), DomainError> {
            self.store
                .lock()
                .await
                .insert(task.id().to_string(), task.clone());
            Ok(())
        }

        async fn find_by_id(&self, id: &TaskId) -> Result<Option<Task>, DomainError> {
            Ok(self.store.lock().await.get(&id.to_string()).cloned())
        }

        async fn find_all(&self) -> Result<Vec<Task>, DomainError> {
            Ok(self.store.lock().await.values().cloned().collect())
        }

        async fn delete(&self, id: &TaskId) -> Result<(), DomainError> {
            self.store.lock().await.remove(&id.to_string());
            Ok(())
        }
    }
}
