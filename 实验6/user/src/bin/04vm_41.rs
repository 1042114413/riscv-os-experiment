#![no_std]
#![no_main]

#[path = "common/vm.rs"]
mod vm;

#[no_mangle]
fn main() -> i32 {
    vm::run(41)
}
