#![no_std]
#![no_main]

#[path = "common/power.rs"]
mod power;

#[no_mangle]
fn main() -> i32 {
    power::run(5)
}
