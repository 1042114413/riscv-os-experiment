use crate::{config::CLOCK_FREQ, sbi::set_timer};
use core::arch::asm;

const TICKS_PER_SEC: usize = 100;
const MSEC_PER_SEC: usize = 1_000;

fn get_time() -> usize {
    let ticks;
    unsafe { asm!("rdtime {}", out(reg) ticks, options(nomem, nostack)) };
    ticks
}

pub fn set_next_trigger() {
    set_timer(get_time().wrapping_add(CLOCK_FREQ / TICKS_PER_SEC));
}

pub fn get_time_ms() -> usize {
    get_time() / (CLOCK_FREQ / MSEC_PER_SEC)
}
