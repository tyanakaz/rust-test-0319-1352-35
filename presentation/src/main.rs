use std::sync::Arc;

use axum::routing::{delete, get, patch, post};
use axum::Router;
use sqlx::sqlite::SqlitePoolOptions;
use tokio::net::TcpListener;

use infrastructure::sqlite_task_repository::SqliteTaskRepository;
use presentation::handler;
use presentation::state::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:tasks.db?mode=rwc".to_string());

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .map_err(|e| {
            eprintln!("データベース接続に失敗しました: {}", e);
            e
        })?;

    sqlx::query(include_str!("../../migrations/001_create_tasks.sql"))
        .execute(&pool)
        .await
        .map_err(|e| {
            eprintln!("マイグレーション実行に失敗しました: {}", e);
            e
        })?;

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

    let addr = "0.0.0.0:3000";
    let listener = TcpListener::bind(addr).await.map_err(|e| {
        eprintln!("ポート {} のバインドに失敗しました: {}", addr, e);
        e
    })?;

    println!("Server running on http://{}", addr);
    axum::serve(listener, app).await.map_err(|e| {
        eprintln!("サーバーエラー: {}", e);
        e
    })?;

    Ok(())
}
