//! HTTP routes: maps REST endpoints to repository operations.
//!
//! Thin layer — validation and logic live in `repository`, error-to-HTTP
//! conversion lives in `error`. Handlers only orchestrate.

use crate::{SharedRepo};
use crate::error::TaskError;
use crate::model::{NewTask, Task, UpdateTask};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post, put},
    Json, Router,
};

async fn list(State(repo): State<SharedRepo>) -> Json<Vec<Task>> {
    Json(repo.read().unwrap().list())
}

async fn create(
    State(repo): State<SharedRepo>,
    Json(new): Json<NewTask>,
) -> Result<Json<Task>, TaskError> {
    Ok(Json(repo.write().unwrap().create(new)?))
}

async fn get_one(
    State(repo): State<SharedRepo>,
    Path(id): Path<u64>,
) -> Result<Json<Task>, TaskError> {
    Ok(Json(repo.read().unwrap().get(id)?))
}

async fn update(
    State(repo): State<SharedRepo>,
    Path(id): Path<u64>,
    Json(patch): Json<UpdateTask>,
) -> Result<Json<Task>, TaskError> {
    Ok(Json(repo.write().unwrap().update(id, patch)?))
}

async fn delete(
    State(repo): State<SharedRepo>,
    Path(id): Path<u64>,
) -> Result<StatusCode, TaskError> {
    repo.write().unwrap().delete(id)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Builds the application router. Kept as a function so integration
/// tests can construct the same app as `main`.
pub fn router(repo: SharedRepo) -> Router {
    Router::new()
        .route("/tasks", get(list).post(create))
        .route("/tasks/:id", get(get_one).put(update).delete(delete))
        .route("/health", get(|| async { "ok" }))
        .with_state(repo)
}
