use async_trait::async_trait;

use crate::entity::Task;
use crate::error::DomainError;
use crate::value_object::TaskId;

#[async_trait]
pub trait TaskRepository: Send + Sync {
    async fn save(&self, task: &Task) -> Result<(), DomainError>;
    async fn find_by_id(&self, id: &TaskId) -> Result<Option<Task>, DomainError>;
    async fn find_all(&self) -> Result<Vec<Task>, DomainError>;
    async fn delete(&self, id: &TaskId) -> Result<(), DomainError>;
}
