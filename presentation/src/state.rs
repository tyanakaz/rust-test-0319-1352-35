use std::sync::Arc;

use domain::repository::TaskRepository;

#[derive(Clone)]
pub struct AppState {
    pub task_repository: Arc<dyn TaskRepository>,
}
