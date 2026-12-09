#![no_std]
#![no_main]

use user_lib::{get_time, println, yield_};

const WAIT_MS: isize = 3_000;

#[no_mangle]
fn main() -> i32 {
    let start = get_time();
    let deadline = start + WAIT_MS;
    let mut now = get_time();
    while now < deadline {
        yield_();
        now = get_time();
    }
    println!("Test sleep OK! Elapsed: {} ms", now - start);
    0
}
