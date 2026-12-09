mod context;
mod switch;
mod task;

use crate::config::MAX_APP_NUM;
use crate::loader::{get_num_app, init_app_cx};
use core::cell::RefCell;
use lazy_static::lazy_static;
use switch::__switch;
use task::{TaskControlBlock, TaskStatus};

pub use context::TaskContext;

struct TaskManager(RefCell<TaskManagerInner>);

// Only one hart runs the kernel, and supervisor interrupts stay masked in traps.
unsafe impl Sync for TaskManager {}

struct TaskManagerInner {
    tasks: [TaskControlBlock; MAX_APP_NUM],
    current: usize,
    num_app: usize,
    preemptions: usize,
}

lazy_static! {
    static ref TASK_MANAGER: TaskManager = {
        let num_app = get_num_app();
        let mut tasks = [TaskControlBlock {
            context_ptr: 0,
            status: TaskStatus::UnInit,
        }; MAX_APP_NUM];
        for (id, task) in tasks[..num_app].iter_mut().enumerate() {
            task.context_ptr = init_app_cx(id);
            task.status = TaskStatus::Ready;
        }
        TaskManager(RefCell::new(TaskManagerInner {
            tasks,
            current: 0,
            num_app,
            preemptions: 0,
        }))
    };
}

pub fn run_first_task() -> ! {
    let next = {
        let mut manager = TASK_MANAGER.0.borrow_mut();
        manager.tasks[0].status = TaskStatus::Running;
        manager.tasks[0].context_ptr
    };
    let mut boot_context = 0;
    unsafe { __switch(&mut boot_context, &next) };
    unreachable!("boot context resumed")
}

fn schedule(status: TaskStatus, from_timer: bool) {
    let (current_context, next_context) = {
        let mut manager = TASK_MANAGER.0.borrow_mut();
        let current = manager.current;
        manager.tasks[current].status = status;
        let next = (1..=manager.num_app)
            .map(|offset| (current + offset) % manager.num_app)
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
        let next_context = manager.tasks[next].context_ptr;
        let current_context = &raw mut manager.tasks[current].context_ptr;
        (current_context, next_context)
    };
    // Release the borrow before resuming a different kernel stack.
    unsafe { __switch(current_context, &next_context) };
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
