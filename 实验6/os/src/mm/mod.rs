mod address;
mod frame_allocator;
mod heap_allocator;
mod memory_set;
mod page_table;

use address::{PhysAddr, PhysPageNum, VPNRange, VirtAddr, VirtPageNum};
use frame_allocator::{frame_alloc, FrameTracker};
pub use memory_set::{MapPermission, MemorySet, KERNEL_SPACE};
pub use page_table::translated_byte_buffer;

pub fn init() {
    heap_allocator::init_heap();
    heap_allocator::heap_test();
    address::address_test();
    frame_allocator::init_frame_allocator();
    frame_allocator::frame_allocator_test();
    page_table::page_table_test();
    let kernel = KERNEL_SPACE.exclusive_access();
    kernel.activate();
    kernel.remap_test();
}
