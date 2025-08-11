use crate::domain::task::Task;
use crate::infrastructure::task_repository::TaskRepository;
use log::info;
use uuid::Uuid;
use std::sync::Arc;

pub struct TaskService {
    pub repository: Arc<dyn TaskRepository>,
}

impl TaskService {
    pub fn create_task(&self, title: String) -> Task {
        let task = Task::new(title);
        self.repository.save(task.clone());
        task
    }

    pub fn list_tasks(&self) -> Vec<Task> {
        info!("Listando todas as tarefas"); 
        self.repository.find_all()
    }

    pub fn mark_done(&self, id: Uuid) -> Option<Task> {
        self.repository.update_done(id)
    }

    pub fn delete_task(&self, id: Uuid) -> bool {
        self.repository.delete(id)
    }

    pub fn get_by_id(&self, id: Uuid) -> Option<Task> {
    self.repository.get_by_id(id)
}

    pub fn list_open_tasks(&self) -> Vec<Task> {
        self.repository
            .find_all()
            .into_iter()
            .filter(|t| !t.done)
            .collect()
    }

    pub fn list_sorted_by_title(&self) -> Vec<Task> {
        let mut tasks = self.repository.find_all();
        tasks.sort_by_key(|t| t.title.clone());
        tasks
    }

    pub fn list_sorted(&self) -> Vec<Task> {
        let mut tasks: Vec<_> = self.repository
            .find_all()
            .into_iter()
            .collect();
        tasks.sort_by(|a, b| a.title.cmp(&b.title));
        tasks
    }



}
