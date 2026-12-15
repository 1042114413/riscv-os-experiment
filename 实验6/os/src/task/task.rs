use super::TaskContext;
use crate::config::{kernel_stack_position, TRAP_CONTEXT};
use crate::mm::{MapPermission, MemorySet, KERNEL_SPACE};
use crate::trap::{trap_handler, TrapContext};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Ready,
    Running,
    Exited,
}

pub struct TaskControlBlock {
    pub context: TaskContext,
    pub status: TaskStatus,
    memory: Option<MemorySet>,
}

impl TaskControlBlock {
    pub fn new(elf: &[u8], id: usize) -> Self {
        let (memory, user_sp, entry) = MemorySet::from_elf(elf);
        let (bottom, top) = kernel_stack_position(id);
        let mut kernel = KERNEL_SPACE.exclusive_access();
        kernel.insert_framed_area(bottom, top, MapPermission::R | MapPermission::W);
        let trap = TrapContext::app_init_context(
            entry,
            user_sp,
            kernel.token(),
            top,
            trap_handler as *const () as usize,
        );
        unsafe {
            memory
                .phys_page(TRAP_CONTEXT)
                .as_ptr::<TrapContext>()
                .write(trap)
        };
        println!(
            "[kernel] App {}: entry={:#x}, satp={:#x}",
            id,
            entry,
            memory.token()
        );
        Self {
            context: TaskContext::goto_trap_return(top),
            status: TaskStatus::Ready,
            memory: Some(memory),
        }
    }

    pub fn token(&self) -> usize {
        self.memory.as_ref().unwrap().token()
    }

    pub fn with_trap<R>(&mut self, f: impl FnOnce(&mut TrapContext) -> R) -> R {
        let page = self.memory.as_ref().unwrap().phys_page(TRAP_CONTEXT);
        // The task manager holds an exclusive borrow during access.
        f(unsafe { &mut *page.as_ptr::<TrapContext>() })
    }

    pub fn release_user_space(&mut self) {
        // Trap entry already switched to the kernel page table and stack.
        self.memory.take();
    }
}
