//! Domain model.

use serde::{Deserialize, Serialize};

/// A single task in the system.
///
/// `id` is assigned by the repository on creation, so it is not part of
/// the incoming payload (`NewTask`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

/// Incoming payload for `POST /tasks`.
///
/// Separate type from `Task` so clients cannot set `id` or forge `done`
/// at creation time — the server decides both. (Avoids an entire class
/// of mass-assignment bugs by construction.)
#[derive(Debug, Deserialize)]
pub struct NewTask {
    pub title: String,
}

/// Patch payload for `PUT /tasks/:id` — all fields optional.
#[derive(Debug, Deserialize, Default)]
pub struct UpdateTask {
    pub title: Option<String>,
    pub done: Option<bool>,
}
