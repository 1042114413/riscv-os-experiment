mod context;
pub use context::TrapContext;
use core::arch::{asm, global_asm};
use crate::syscall::syscall;
use crate::task::{exit_current_and_run_next, preempt_current_and_run_next};
use crate::timer::set_next_trigger;

const SIE_STIE: usize = 1 << 5;
const SUPERVISOR_TIMER_INTERRUPT: usize = (1 << (usize::BITS - 1)) | 5;

global_asm!(include_str!("trap.S"));

pub fn init() {
    extern "C" { fn __alltraps(); }
    unsafe {
        asm!("csrw stvec, {}", in(reg) __alltraps as *const () as usize);
    }
}

pub fn enable_timer_interrupt() {
    unsafe {
        asm!("csrs sie, {}", in(reg) SIE_STIE);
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
        SUPERVISOR_TIMER_INTERRUPT => {
            set_next_trigger();
            preempt_current_and_run_next();
        }
        8 => {
            cx.sepc += 4;
            cx.x[10] = syscall(cx.x[17], [cx.x[10], cx.x[11], cx.x[12]]) as usize;
        }
        5 | 7 | 13 | 15 => {
            println!("[kernel] PageFault in application, core dumped.");
            exit_current_and_run_next();
        }
        2 => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            exit_current_and_run_next();
        }
        _ => panic!("Unsupported trap {:#x}, stval = {:#x}!", cause, value),
    }
    cx
}
