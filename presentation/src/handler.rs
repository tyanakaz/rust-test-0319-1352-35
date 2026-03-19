use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use application::usecase::{create_task, delete_task, get_task, list_tasks, update_task_status};
use domain::value_object::{TaskId, TaskStatus};

use crate::error::AppError;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
}

#[derive(Serialize)]
pub struct TaskResponse {
    pub id: String,
    pub title: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct UpdateStatusRequest {
    pub status: String,
}

pub async fn create_task_handler(
    State(state): State<AppState>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<impl IntoResponse, AppError> {
    let input = create_task::CreateTaskInput { title: req.title };
    let output = create_task::execute(state.task_repository, input).await?;

    let response = TaskResponse {
        id: output.id,
        title: output.title,
        status: output.status,
        created_at: output.created_at,
    };

    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn get_task_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|_| AppError::from(domain::error::DomainError::NotFound(id)))?;
    let task_id = TaskId::from_uuid(uuid);

    let output = get_task::execute(state.task_repository, task_id).await?;

    Ok(Json(TaskResponse {
        id: output.id,
        title: output.title,
        status: output.status,
        created_at: output.created_at,
    }))
}

pub async fn list_tasks_handler(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let items = list_tasks::execute(state.task_repository).await?;

    let response: Vec<TaskResponse> = items
        .into_iter()
        .map(|item| TaskResponse {
            id: item.id,
            title: item.title,
            status: item.status,
            created_at: item.created_at,
        })
        .collect();

    Ok(Json(response))
}

pub async fn update_task_status_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateStatusRequest>,
) -> Result<impl IntoResponse, AppError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|_| AppError::from(domain::error::DomainError::NotFound(id)))?;
    let task_id = TaskId::from_uuid(uuid);

    let status = TaskStatus::try_from(req.status.as_str())?;

    let input = update_task_status::UpdateTaskStatusInput {
        id: task_id,
        status,
    };
    let output = update_task_status::execute(state.task_repository, input).await?;

    Ok(Json(TaskResponse {
        id: output.id,
        title: output.title,
        status: output.status,
        created_at: output.created_at,
    }))
}

pub async fn delete_task_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|_| AppError::from(domain::error::DomainError::NotFound(id)))?;
    let task_id = TaskId::from_uuid(uuid);

    delete_task::execute(state.task_repository, task_id).await?;

    Ok(StatusCode::NO_CONTENT)
}
