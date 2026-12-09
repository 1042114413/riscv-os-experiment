#[derive(Copy, Clone, PartialEq, Eq)]
pub enum TaskStatus {
    UnInit,
    Ready,
    Running,
    Exited,
}

#[derive(Copy, Clone)]
pub struct TaskControlBlock {
    pub context_ptr: usize,
    pub status: TaskStatus,
}
