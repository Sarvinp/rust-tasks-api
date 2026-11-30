//! Task-management REST API.
//!
//! Demonstrates idiomatic Rust backend patterns:
//! - axum web framework with async handlers
//! - shared state via `Arc<RwLock<...>>` (why: many concurrent readers, rare writers —
//!   a plain `Mutex` would serialize reads that don't need to be serialized)
//! - typed application errors (`TaskError`) converted to HTTP responses via `IntoResponse`
//! - separation of model / repository / routes
//! - unit tests for the repository logic (no HTTP required)

pub mod error;
pub mod model;
pub mod repository;
pub mod routes;

use std::net::SocketAddr;
use std::sync::{Arc, RwLock};

use crate::repository::TaskRepository;

/// Application state shared across all request handlers.
///
/// `RwLock` instead of `Mutex`: our workload is read-heavy (list/get)
/// with occasional writes (create/update/delete). `RwLock` lets readers
/// proceed in parallel and only serializes writers.
pub type SharedRepo = Arc<RwLock<TaskRepository>>;

#[tokio::main]
async fn main() {
    let repo = SharedRepo::new(RwLock::new(TaskRepository::new()));

    let app = routes::router(repo);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
