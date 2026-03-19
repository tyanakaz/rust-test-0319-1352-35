use thiserror::Error;

use crate::value_object::TaskStatus;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("タスクが見つかりません: {0}")]
    NotFound(String),

    #[error("無効なタイトル: {0}")]
    InvalidTitle(String),

    #[error("無効なステータス遷移: {from:?} → {to:?}")]
    InvalidStatusTransition { from: TaskStatus, to: TaskStatus },

    #[error("無効なステータス値: {0}")]
    InvalidStatus(String),

    #[error("インフラエラー: {0}")]
    InfrastructureError(String),
}
