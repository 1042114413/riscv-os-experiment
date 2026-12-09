use crate::{config::*, task::TaskContext, trap::TrapContext};
use core::{arch::asm, cell::UnsafeCell, mem::size_of, slice};

#[repr(align(4096))]
struct Stack<const N: usize>(UnsafeCell<[u8; N]>);

// Each stack belongs to one task and only one hart executes tasks.
unsafe impl<const N: usize> Sync for Stack<N> {}

static KERNEL_STACKS: [Stack<KERNEL_STACK_SIZE>; MAX_APP_NUM] =
    [const { Stack(UnsafeCell::new([0; KERNEL_STACK_SIZE])) }; MAX_APP_NUM];
static USER_STACKS: [Stack<USER_STACK_SIZE>; MAX_APP_NUM] =
    [const { Stack(UnsafeCell::new([0; USER_STACK_SIZE])) }; MAX_APP_NUM];

extern "C" {
    fn _num_app();
}

fn app_metadata() -> *const usize {
    _num_app as *const () as *const usize
}

pub fn get_num_app() -> usize {
    unsafe { app_metadata().read_volatile() }
}

fn base(id: usize) -> usize {
    APP_BASE_ADDRESS + id * APP_SIZE_LIMIT
}

pub fn load_apps() {
    let count = get_num_app();
    assert!((1..=MAX_APP_NUM).contains(&count));
    let boundaries = unsafe { slice::from_raw_parts(app_metadata().add(1), count + 1) };
    for (id, app) in boundaries.windows(2).enumerate() {
        let length = app[1] - app[0];
        assert!(length <= APP_SIZE_LIMIT);
        unsafe {
            let source = slice::from_raw_parts(app[0] as *const u8, length);
            let destination = slice::from_raw_parts_mut(base(id) as *mut u8, length);
            destination.copy_from_slice(source);
        }
    }
    unsafe { asm!("fence.i", options(nostack)) };
}

pub fn init_app_cx(id: usize) -> usize {
    let kernel_top = KERNEL_STACKS[id].0.get() as usize + KERNEL_STACK_SIZE;
    let user_top = USER_STACKS[id].0.get() as usize + USER_STACK_SIZE;
    let trap = (kernel_top - size_of::<TrapContext>()) as *mut TrapContext;
    let task = (trap as usize - size_of::<TaskContext>()) as *mut TaskContext;
    unsafe {
        trap.write(TrapContext::app_init_context(base(id), user_top));
        task.write(TaskContext::goto_restore(trap as usize));
    }
    task as usize
}
