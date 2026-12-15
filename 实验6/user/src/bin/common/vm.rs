use core::ptr::addr_of_mut;
use user_lib::{write, yield_};

static mut TASK_VALUE: usize = 0;

#[repr(align(4096))]
struct Aligned([u8; 8192]);

static mut BUFFER: Aligned = Aligned([0; 8192]);

pub fn run(value: usize) -> i32 {
    let cell = addr_of_mut!(TASK_VALUE);
    let buffer = unsafe { addr_of_mut!(BUFFER.0).cast::<u8>() };
    unsafe {
        assert_eq!(cell.read_volatile(), 0);
        assert_eq!(buffer.add(4096).read_volatile(), 0);
        cell.write_volatile(value);
    }
    user_lib::println!("vm_{}: BSS initially zero, VA={:#x}", value, cell as usize);
    yield_();
    assert_eq!(unsafe { cell.read_volatile() }, value);

    let message = "跨页 UTF-8 write OK\n".as_bytes();
    let crossing = unsafe {
        let start = buffer.add(4095);
        core::ptr::copy_nonoverlapping(message.as_ptr(), start, message.len());
        core::slice::from_raw_parts(start, message.len())
    };
    assert_eq!(write(1, crossing), message.len() as isize);
    user_lib::println!("vm_{}: isolated value retained after yield", value);
    0
}
