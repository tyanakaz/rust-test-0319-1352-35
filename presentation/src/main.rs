use std::sync::Arc;

use axum::routing::{delete, get, patch, post};
use axum::Router;
use sqlx::sqlite::SqlitePoolOptions;
use tokio::net::TcpListener;

use infrastructure::sqlite_task_repository::SqliteTaskRepository;
use presentation::handler;
use presentation::state::AppState;

#[tokio::main]
async fn main() {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:tasks.db?mode=rwc".to_string());

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    // Run migration
    sqlx::query(include_str!("../../migrations/001_create_tasks.sql"))
        .execute(&pool)
        .await
        .expect("Failed to run migration");

    let repo = SqliteTaskRepository::new(pool);
    let state = AppState {
        task_repository: Arc::new(repo),
    };

    let app = Router::new()
        .route("/tasks", post(handler::create_task_handler))
        .route("/tasks", get(handler::list_tasks_handler))
        .route("/tasks/{id}", get(handler::get_task_handler))
        .route("/tasks/{id}", patch(handler::update_task_status_handler))
        .route("/tasks/{id}", delete(handler::delete_task_handler))
        .with_state(state);

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}
