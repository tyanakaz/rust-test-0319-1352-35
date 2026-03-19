use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::DomainError;

/// TaskId: UUID ベースの識別子。外部から指定不可。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskId(Uuid);

impl Default for TaskId {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl std::fmt::Display for TaskId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// TaskTitle: 1文字以上100文字以下。空白のみは不可。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskTitle(String);

impl TaskTitle {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for TaskTitle {
    type Error = DomainError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(DomainError::InvalidTitle(
                "タイトルは空にできません".to_string(),
            ));
        }
        if value.len() > 100 {
            return Err(DomainError::InvalidTitle(
                "タイトルは100文字以下にしてください".to_string(),
            ));
        }
        Ok(Self(value))
    }
}

/// TaskStatus: Todo → InProgress → Done の状態遷移を管理。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}

impl TaskStatus {
    /// 許可される遷移:
    /// - Todo → InProgress
    /// - InProgress → Done
    /// - InProgress → Todo
    ///
    /// 禁止される遷移:
    /// - Todo → Done（直接完了は不可）
    /// - Done → 任意（完了後は不変）
    pub fn can_transition_to(&self, next: TaskStatus) -> bool {
        matches!(
            (self, next),
            (TaskStatus::Todo, TaskStatus::InProgress)
                | (TaskStatus::InProgress, TaskStatus::Done)
                | (TaskStatus::InProgress, TaskStatus::Todo)
        )
    }
}

impl std::fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskStatus::Todo => write!(f, "todo"),
            TaskStatus::InProgress => write!(f, "in_progress"),
            TaskStatus::Done => write!(f, "done"),
        }
    }
}

impl TryFrom<&str> for TaskStatus {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "todo" => Ok(TaskStatus::Todo),
            "in_progress" => Ok(TaskStatus::InProgress),
            "done" => Ok(TaskStatus::Done),
            _ => Err(DomainError::InvalidStatusTransition {
                from: TaskStatus::Todo,
                to: TaskStatus::Todo,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_title_valid() {
        let title = TaskTitle::try_from("買い物に行く".to_string());
        assert!(title.is_ok());
        assert_eq!(title.unwrap().as_str(), "買い物に行く");
    }

    #[test]
    fn task_title_empty_rejected() {
        let title = TaskTitle::try_from("".to_string());
        assert!(title.is_err());
    }

    #[test]
    fn task_title_whitespace_only_rejected() {
        let title = TaskTitle::try_from("   ".to_string());
        assert!(title.is_err());
    }

    #[test]
    fn task_title_over_100_chars_rejected() {
        let long = "a".repeat(101);
        let title = TaskTitle::try_from(long);
        assert!(title.is_err());
    }

    #[test]
    fn task_title_exactly_100_chars_accepted() {
        let exact = "a".repeat(100);
        let title = TaskTitle::try_from(exact);
        assert!(title.is_ok());
    }

    #[test]
    fn status_transitions() {
        assert!(TaskStatus::Todo.can_transition_to(TaskStatus::InProgress));
        assert!(TaskStatus::InProgress.can_transition_to(TaskStatus::Done));
        assert!(TaskStatus::InProgress.can_transition_to(TaskStatus::Todo));

        // 禁止される遷移
        assert!(!TaskStatus::Todo.can_transition_to(TaskStatus::Done));
        assert!(!TaskStatus::Done.can_transition_to(TaskStatus::Todo));
        assert!(!TaskStatus::Done.can_transition_to(TaskStatus::InProgress));
        assert!(!TaskStatus::Done.can_transition_to(TaskStatus::Done));
    }
}
