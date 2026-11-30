# rust-tasks-api

A minimal REST task-management API written in **Rust** with **axum** — built as a
focused demonstration of idiomatic backend Rust: shared-state concurrency, typed
errors, clean layering, and unit tests.

Part of my ongoing move into production Rust, grounded in 7+ years of systems C++.

## Stack

- **axum 0.7** — HTTP framework (async, tokio-based)
- **Arc&lt;RwLock&lt;TaskRepository&gt;&gt;** — shared state. Chosen over a plain `Mutex`
  because the workload is read-heavy: `RwLock` allows parallel readers, serializes
  only writers.
- **serde** — JSON (de)serialization
- **typed errors** — one `TaskError` enum with `IntoResponse`; handlers return
  `Result<Json<T>, TaskError>` and status codes are decided in one place

## Endpoints

| Method | Path | Description |
|---|---|---|
| GET | `/tasks` | list all tasks (sorted by id) |
| POST | `/tasks` | create a task (`{"title": "..."}`) |
| GET | `/tasks/:id` | fetch one task |
| PUT | `/tasks/:id` | partial update (`{"title": "...", "done": true}` — fields optional) |
| DELETE | `/tasks/:id` | remove a task |
| GET | `/health` | liveness probe |

Errors are structured: unknown id → `404`, invalid input (empty/whitespace title) → `400`,
both with a JSON body `{"error": "..."}`.

## Run

```bash
cargo run
# listening on http://0.0.0.0:3000

curl http://localhost:3000/tasks
curl -X POST http://localhost:3000/tasks -H 'content-type: application/json' -d '{"title":"first task"}'
curl -X PUT http://localhost:3000/tasks/1 -H 'content-type: application/json' -d '{"done":true}'
curl -X DELETE http://localhost:3000/tasks/1
```

## Test

```bash
cargo test
```

Unit tests cover the repository layer directly (no HTTP needed): sequential id
assignment, empty-title rejection, 404 on unknown id, partial update semantics,
delete-then-get, and list ordering.

## Design notes

- **`NewTask` vs `Task`**: the create payload deliberately omits `id` and `done` —
  the server assigns both. Separating the DTO from the domain type prevents
  mass-assignment bugs at the type level.
- **`Result<Json<T>, TaskError>`**: handlers stay clean; the error-to-HTTP mapping
  lives in exactly one file.
- **Repository pattern**: storage is behind a small trait-like struct so swapping
  the in-memory HashMap for a real database later touches one module.
- **Locking strategy**: the write guard is held only for the duration of the
  mutation; clones are returned so no references to locked data escape.

## Status

Part of my public transition into Rust from 7+ years of systems C++ — see also
[MediaTek-HelioX10-Baseband](https://github.com/Sarvinp/MediaTek-HelioX10-Baseband)
(75+ commits, embedded platform rebuild).
