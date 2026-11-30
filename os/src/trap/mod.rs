mod context;
pub use context::TrapContext;
use core::arch::{asm, global_asm};
use crate::{batch::run_next_app, syscall::syscall};

global_asm!(include_str!("trap.S"));

pub fn init() {
    extern "C" { fn __alltraps(); }
    unsafe {
        asm!("csrw stvec, {}", in(reg) __alltraps as *const () as usize);
    }
}

#[no_mangle]
pub extern "C" fn trap_handler(cx: &mut TrapContext) -> &mut TrapContext {
    let cause: usize;
    let value: usize;
    unsafe {
        asm!("csrr {}, scause", out(reg) cause);
        asm!("csrr {}, stval", out(reg) value);
    }
    match cause {
        8 => {
            cx.sepc += 4;
            cx.x[10] = syscall(cx.x[17], [cx.x[10], cx.x[11], cx.x[12]]) as usize;
        }
        7 | 15 => {
            println!("[kernel] PageFault in application, core dumped.");
            run_next_app();
        }
        2 => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            run_next_app();
        }
        _ => panic!("Unsupported trap {:#x}, stval = {:#x}!", cause, value),
    }
    cx
}
