//! Typed application errors.
//!
//! One enum, one `IntoResponse` impl: handlers return `Result<Json<T>,
//! TaskError>` and the framework turns errors into proper HTTP responses.
//! No ad-hoc status-code strings scattered across handlers.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};

#[derive(Debug)]
pub enum TaskError {
    /// 404 — the requested task id does not exist.
    NotFound(u64),
    /// 400 — client sent something invalid (e.g. empty title).
    BadInput(String),
}

impl IntoResponse for TaskError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            TaskError::NotFound(id) => (
                StatusCode::NOT_FOUND,
                format!("task {id} not found"),
            ),
            TaskError::BadInput(msg) => (
                StatusCode::BAD_REQUEST,
                format!("invalid input: {msg}"),
            ),
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_found_maps_to_404() {
        let resp = TaskError::NotFound(7).into_response();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn bad_input_maps_to_400() {
        let resp = TaskError::BadInput("empty title".into()).into_response();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }
}
