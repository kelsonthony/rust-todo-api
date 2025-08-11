use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use uuid::Uuid;

use crate::domain::task::Task;
use crate::infrastructure::task_repository::TaskRepository;

#[derive(Clone)]
pub struct InMemoryTaskRepository {
    pub store: Arc<Mutex<HashMap<Uuid, Task>>>,
}

impl InMemoryTaskRepository {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl TaskRepository for InMemoryTaskRepository {
    fn save(&self, task: Task) {
        self.store.lock().unwrap().insert(task.id, task);
    }

    fn find_all(&self) -> Vec<Task> {
        self.store.lock().unwrap().values().cloned().collect()
    }

    fn get_by_id(&self, id: Uuid) -> Option<Task> {
        return self.store.lock().unwrap().get(&id).cloned()
    }

    fn update_done(&self, id: Uuid) -> Option<Task> {
        let mut map = self.store.lock().unwrap();
        if let Some(task) = map.get_mut(&id) {
            task.mark_done();
            return Some(task.clone());
        }
        None
    }

    fn delete(&self, id: Uuid) -> bool {
        self.store.lock().unwrap().remove(&id).is_some()
    }
}
