use crate::config::KERNEL_HEAP_SIZE;
use alloc::{boxed::Box, vec::Vec};
use buddy_system_allocator::LockedHeap;

#[global_allocator]
static HEAP_ALLOCATOR: LockedHeap = LockedHeap::empty();
#[repr(C, align(4096))]
struct Heap([u8; KERNEL_HEAP_SIZE]);
static mut HEAP_SPACE: Heap = Heap([0; KERNEL_HEAP_SIZE]);

pub fn init_heap() {
    unsafe {
        HEAP_ALLOCATOR.lock().init(
            core::ptr::addr_of_mut!(HEAP_SPACE) as usize,
            KERNEL_HEAP_SIZE,
        );
    }
}

#[alloc_error_handler]
fn handle_alloc_error(layout: core::alloc::Layout) -> ! {
    panic!("Heap allocation error: {:?}", layout);
}

pub fn heap_test() {
    let start = core::ptr::addr_of!(HEAP_SPACE) as usize;
    let range = start..start + KERNEL_HEAP_SIZE;
    let value = Box::new(5);
    assert_eq!(*value, 5);
    assert!(range.contains(&(&*value as *const i32 as usize)));
    drop(value);
    let mut values = Vec::new();
    for value in 0..500 {
        values.push(value);
    }
    assert!(values.iter().copied().eq(0..500));
    assert!(range.contains(&(values.as_ptr() as usize)));
    drop(values);
    println!("[mm] heap_test passed (Box and 500 Vec entries)");
}
