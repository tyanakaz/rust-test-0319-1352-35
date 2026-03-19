use chrono::{DateTime, Utc};

use crate::error::DomainError;
use crate::value_object::{TaskId, TaskStatus, TaskTitle};

#[derive(Debug, Clone)]
pub struct Task {
    id: TaskId,
    title: TaskTitle,
    status: TaskStatus,
    created_at: DateTime<Utc>,
}

impl Task {
    /// 新規タスクを作成する。ステータスは必ず Todo で初期化。
    pub fn new(title: TaskTitle) -> Self {
        Self {
            id: TaskId::new(),
            title,
            status: TaskStatus::Todo,
            created_at: Utc::now(),
        }
    }

    /// DB からの復元用。バリデーションを経由せずに構築する。
    pub fn reconstruct(
        id: TaskId,
        title: TaskTitle,
        status: TaskStatus,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            title,
            status,
            created_at,
        }
    }

    pub fn id(&self) -> &TaskId {
        &self.id
    }

    pub fn title(&self) -> &TaskTitle {
        &self.title
    }

    pub fn status(&self) -> TaskStatus {
        self.status
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    /// ステータスを遷移させる。不正な遷移は DomainError を返す。
    pub fn transition_status(&mut self, next: TaskStatus) -> Result<(), DomainError> {
        if !self.status.can_transition_to(next) {
            return Err(DomainError::InvalidStatusTransition {
                from: self.status,
                to: next,
            });
        }
        self.status = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_task(title: &str) -> Task {
        let title = TaskTitle::try_from(title.to_string()).unwrap();
        Task::new(title)
    }

    #[test]
    fn new_task_is_todo() {
        let task = create_task("テスト");
        assert_eq!(task.status(), TaskStatus::Todo);
    }

    #[test]
    fn transition_todo_to_in_progress() {
        let mut task = create_task("テスト");
        assert!(task.transition_status(TaskStatus::InProgress).is_ok());
        assert_eq!(task.status(), TaskStatus::InProgress);
    }

    #[test]
    fn transition_in_progress_to_done() {
        let mut task = create_task("テスト");
        task.transition_status(TaskStatus::InProgress).unwrap();
        assert!(task.transition_status(TaskStatus::Done).is_ok());
        assert_eq!(task.status(), TaskStatus::Done);
    }

    #[test]
    fn transition_todo_to_done_rejected() {
        let mut task = create_task("テスト");
        assert!(task.transition_status(TaskStatus::Done).is_err());
    }

    #[test]
    fn transition_done_to_any_rejected() {
        let mut task = create_task("テスト");
        task.transition_status(TaskStatus::InProgress).unwrap();
        task.transition_status(TaskStatus::Done).unwrap();
        assert!(task.transition_status(TaskStatus::Todo).is_err());
        assert!(task.transition_status(TaskStatus::InProgress).is_err());
    }
}
