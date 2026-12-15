mod context;
pub use context::TrapContext;

use crate::config::{TRAMPOLINE, TRAP_CONTEXT};
use crate::syscall::syscall;
use crate::task::{
    current_user_token, exit_current_and_run_next, preempt_current_and_run_next, with_current_trap,
};
use crate::timer::set_next_trigger;
use core::arch::{asm, global_asm};

const SIE_STIE: usize = 1 << 5;
const SUPERVISOR_TIMER_INTERRUPT: usize = (1 << (usize::BITS - 1)) | 5;

global_asm!(include_str!("trap.S"));

extern "C" {
    fn __alltraps();
    fn __restore();
    fn __kernel_trap_entry();
}

global_asm!(
    ".section .text",
    ".balign 4",
    ".global __kernel_trap_entry",
    "__kernel_trap_entry:",
    "tail {handler}",
    handler = sym trap_from_kernel,
);

fn set_trap_entry(address: usize) {
    unsafe { asm!("csrw stvec, {}", in(reg) address, options(nostack)) };
}

pub fn init() {
    set_trap_entry(__kernel_trap_entry as *const () as usize);
}

pub fn enable_timer_interrupt() {
    unsafe { asm!("csrs sie, {}", in(reg) SIE_STIE, options(nostack)) };
}

fn trap_registers() -> (usize, usize) {
    let cause: usize;
    let value: usize;
    unsafe {
        asm!("csrr {}, scause", out(reg) cause, options(nostack));
        asm!("csrr {}, stval", out(reg) value, options(nostack));
    }
    (cause, value)
}

pub extern "C" fn trap_handler() -> ! {
    init();
    let (cause, value) = trap_registers();
    match cause {
        SUPERVISOR_TIMER_INTERRUPT => {
            set_next_trigger();
            preempt_current_and_run_next();
        }
        8 => {
            let (id, args) = with_current_trap(|cx| {
                cx.sepc += 4;
                (cx.x[17], [cx.x[10], cx.x[11], cx.x[12]])
            });
            let result = syscall(id, args);
            with_current_trap(|cx| cx.x[10] = result as usize);
        }
        1 | 2 | 5 | 7 | 12 | 13 | 15 => {
            let pc = with_current_trap(|cx| cx.sepc);
            println!(
                "[kernel] User fault: cause={}, stval={:#x}, sepc={:#x}",
                cause, value, pc
            );
            exit_current_and_run_next();
        }
        _ => panic!("Unsupported trap {:#x}, stval={:#x}", cause, value),
    }
    trap_return();
}

pub extern "C" fn trap_return() -> ! {
    let token = current_user_token();
    let restore_offset = __restore as *const () as usize - __alltraps as *const () as usize;
    let restore = TRAMPOLINE + restore_offset;
    set_trap_entry(TRAMPOLINE);
    unsafe {
        asm!("fence.i", "jr {restore}", restore = in(reg) restore,
            in("a0") TRAP_CONTEXT, in("a1") token, options(noreturn));
    }
}

extern "C" fn trap_from_kernel() -> ! {
    let (cause, value) = trap_registers();
    panic!("Kernel trap: scause={:#x}, stval={:#x}", cause, value);
}
