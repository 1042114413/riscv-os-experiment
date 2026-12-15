use crate::mm::translated_byte_buffer;
use crate::task::current_user_token;

const FD_STDOUT: usize = 1;

pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    if fd != FD_STDOUT {
        return -1;
    }
    let Some(bytes) = translated_byte_buffer(current_user_token(), buf, len) else {
        return -1;
    };
    for byte in bytes {
        crate::sbi::console_putchar(byte as usize);
    }
    len as isize
}
