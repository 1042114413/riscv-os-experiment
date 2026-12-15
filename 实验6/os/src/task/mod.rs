mod context;
mod switch;
mod task;

pub use context::TaskContext;

use crate::loader::{get_app_data, get_num_app};
use crate::sync::UPSafeCell;
use crate::trap::TrapContext;
use alloc::vec::Vec;
use lazy_static::lazy_static;
use switch::__switch;
use task::{TaskControlBlock, TaskStatus};

struct TaskManager {
    tasks: Vec<TaskControlBlock>,
    current: usize,
    preemptions: usize,
}

lazy_static! {
    static ref TASK_MANAGER: UPSafeCell<TaskManager> = {
        let tasks = (0..get_num_app())
            .map(|id| TaskControlBlock::new(get_app_data(id), id))
            .collect();
        unsafe {
            UPSafeCell::new(TaskManager {
                tasks,
                current: 0,
                preemptions: 0,
            })
        }
    };
}

pub fn run_first_task() -> ! {
    let next = {
        let mut manager = TASK_MANAGER.exclusive_access();
        manager.tasks[0].status = TaskStatus::Running;
        &raw const manager.tasks[0].context
    };
    let mut boot_context = TaskContext::zero_init();
    unsafe { __switch(&mut boot_context, next) };
    unreachable!("boot context resumed")
}

fn schedule(status: TaskStatus, from_timer: bool) {
    let (current_context, next_context) = {
        let mut manager = TASK_MANAGER.exclusive_access();
        let current = manager.current;
        manager.tasks[current].status = status;
        if status == TaskStatus::Exited {
            manager.tasks[current].release_user_space();
        }
        let count = manager.tasks.len();
        let next = (1..=count)
            .map(|offset| (current + offset) % count)
            .find(|&id| manager.tasks[id].status == TaskStatus::Ready);
        let Some(next) = next else {
            println!("[kernel] Timer preemptions: {}", manager.preemptions);
            println!("[kernel] All applications completed!");
            crate::sbi::shutdown();
        };

        manager.tasks[next].status = TaskStatus::Running;
        if next == current {
            return;
        }
        manager.current = next;
        if from_timer {
            manager.preemptions += 1;
        }
        let next_context = &raw const manager.tasks[next].context;
        let current_context = &raw mut manager.tasks[current].context;
        (current_context, next_context)
    };
    // Release the manager borrow before resuming a different kernel stack.
    unsafe { __switch(current_context, next_context) };
}

pub fn suspend_current_and_run_next() {
    schedule(TaskStatus::Ready, false);
}

pub fn preempt_current_and_run_next() {
    schedule(TaskStatus::Ready, true);
}

pub fn exit_current_and_run_next() -> ! {
    schedule(TaskStatus::Exited, false);
    unreachable!("exited task resumed")
}

pub fn current_user_token() -> usize {
    let manager = TASK_MANAGER.exclusive_access();
    manager.tasks[manager.current].token()
}

pub fn with_current_trap<R>(f: impl FnOnce(&mut TrapContext) -> R) -> R {
    let mut manager = TASK_MANAGER.exclusive_access();
    let current = manager.current;
    manager.tasks[current].with_trap(f)
}
