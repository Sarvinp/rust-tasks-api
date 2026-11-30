//! Repository: in-memory storage + all mutation/query logic.
//!
//! Deliberately framework-free so the business logic is unit-testable
//! without spinning up an HTTP server — routes layer stays thin and
//! this layer owns correctness.

use crate::error::TaskError;
use crate::model::{NewTask, Task, UpdateTask};
use std::collections::HashMap;

#[derive(Default)]
pub struct TaskRepository {
    next_id: u64,
    tasks: HashMap<u64, Task>,
}

impl TaskRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(&mut self, new: NewTask) -> Result<Task, TaskError> {
        let title = new.title.trim().to_string();
        if title.is_empty() {
            return Err(TaskError::BadInput("title must not be empty".into()));
        }
        self.next_id += 1;
        let task = Task {
            id: self.next_id,
            title,
            done: false,
        };
        self.tasks.insert(task.id, task.clone());
        Ok(task)
    }

    pub fn list(&self) -> Vec<Task> {
        let mut v: Vec<Task> = self.tasks.values().cloned().collect();
        v.sort_by_key(|t| t.id);
        v
    }

    pub fn get(&self, id: u64) -> Result<Task, TaskError> {
        self.tasks
            .get(&id)
            .cloned()
            .ok_or(TaskError::NotFound(id))
    }

    /// Applies a partial update. Absent fields keep their current value.
    pub fn update(&mut self, id: u64, patch: UpdateTask) -> Result<Task, TaskError> {
        let task = self
            .tasks
            .get_mut(&id)
            .ok_or(TaskError::NotFound(id))?;

        if let Some(title) = patch.title {
            let title = title.trim().to_string();
            if title.is_empty() {
                return Err(TaskError::BadInput("title must not be empty".into()));
            }
            task.title = title;
        }
        if let Some(done) = patch.done {
            task.done = done;
        }
        Ok(task.clone())
    }

    pub fn delete(&mut self, id: u64) -> Result<(), TaskError> {
        self.tasks
            .remove(&id)
            .map(|_| ())
            .ok_or(TaskError::NotFound(id))
    }

    pub fn count(&self) -> usize {
        self.tasks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> TaskRepository {
        TaskRepository::new()
    }

    fn sample(r: &mut TaskRepository, title: &str) -> Task {
        r.create(NewTask {
            title: title.to_string(),
        })
        .expect("create should succeed")
    }

    #[test]
    fn create_assigns_sequential_ids() {
        let mut r = repo();
        let a = sample(&mut r, "first");
        let b = sample(&mut r, "second");
        assert_eq!(a.id, 1);
        assert_eq!(b.id, 2);
        assert!(!a.done);
    }

    #[test]
    fn create_rejects_empty_title() {
        let mut r = repo();
        let err = r
            .create(NewTask {
                title: "   ".to_string(),
            })
            .unwrap_err();
        assert!(matches!(err, TaskError::BadInput(_)));
    }

    #[test]
    fn get_unknown_returns_not_found() {
        let r = repo();
        assert!(matches!(r.get(999), Err(TaskError::NotFound(999))));
    }

    #[test]
    fn update_toggles_done_and_keeps_title() {
        let mut r = repo();
        let t = sample(&mut r, "ship it");
        let updated = r
            .update(t.id, UpdateTask { title: None, done: Some(true) })
            .expect("update should succeed");
        assert!(updated.done);
        assert_eq!(updated.title, "ship it");
    }

    #[test]
    fn update_unknown_returns_not_found() {
        let mut r = repo();
        let err = r
            .update(42, UpdateTask { title: None, done: Some(true) })
            .unwrap_err();
        assert!(matches!(err, TaskError::NotFound(42)));
    }

    #[test]
    fn delete_removes_and_get_fails_afterwards() {
        let mut r = repo();
        let t = sample(&mut r, "temporary");
        assert_eq!(r.count(), 1);
        r.delete(t.id).expect("delete should succeed");
        assert_eq!(r.count(), 0);
        assert!(r.get(t.id).is_err());
    }

    #[test]
    fn list_is_sorted_by_id() {
        let mut r = repo();
        for name in ["c", "a", "b"] {
            sample(&mut r, name);
        }
        let ids: Vec<u64> = r.list().iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }
}
