use crate::domain::task::Task;
use uuid::Uuid;

pub trait TaskRepository: Send + Sync {
    fn save(&self, task: Task);
    fn find_all(&self) -> Vec<Task>;
    fn update_done(&self, id: Uuid) -> Option<Task>;
    fn get_by_id(&self, id: Uuid) -> Option<Task>;
    fn delete(&self, id: Uuid) -> bool;
}
