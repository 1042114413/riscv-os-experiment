use super::{PhysAddr, PhysPageNum};
use crate::{
    config::{MEMORY_END, PAGE_SIZE},
    sync::UPSafeCell,
};
use alloc::vec::Vec;

#[derive(Debug)]
pub struct FrameTracker {
    pub ppn: PhysPageNum,
}

impl Drop for FrameTracker {
    fn drop(&mut self) {
        FRAME_ALLOCATOR.exclusive_access().dealloc(self.ppn);
    }
}

struct StackFrameAllocator {
    start: usize,
    current: usize,
    end: usize,
    recycled: Vec<PhysPageNum>,
}

impl StackFrameAllocator {
    fn alloc(&mut self) -> Option<PhysPageNum> {
        if let Some(ppn) = self.recycled.pop() {
            return Some(ppn);
        }
        if self.current == self.end {
            return None;
        }
        let ppn = PhysPageNum(self.current);
        self.current += 1;
        Some(ppn)
    }

    fn dealloc(&mut self, ppn: PhysPageNum) {
        assert!(
            (self.start..self.current).contains(&ppn.0) && !self.recycled.contains(&ppn),
            "Invalid frame release: {:?}",
            ppn
        );
        self.recycled.push(ppn);
    }
}

static FRAME_ALLOCATOR: UPSafeCell<StackFrameAllocator> = unsafe {
    UPSafeCell::new(StackFrameAllocator {
        start: 0,
        current: 0,
        end: 0,
        recycled: Vec::new(),
    })
};

pub fn init_frame_allocator() {
    extern "C" {
        fn ekernel();
    }
    let start = PhysAddr(ekernel as *const () as usize).ceil().0;
    let end = PhysAddr(MEMORY_END).floor().0;
    assert!(start < end);
    let mut allocator = FRAME_ALLOCATOR.exclusive_access();
    allocator.start = start;
    allocator.current = start;
    allocator.end = end;
    println!(
        "[mm] {} physical frames in [{:#x}, {:#x})",
        end - start,
        PhysAddr::from(PhysPageNum(start)).0,
        MEMORY_END
    );
}

pub fn frame_alloc() -> Option<FrameTracker> {
    let ppn = FRAME_ALLOCATOR.exclusive_access().alloc()?;
    // The frame has no owner until this tracker is created.
    unsafe { ppn.as_ptr::<u8>().write_bytes(0, PAGE_SIZE) };
    Some(FrameTracker { ppn })
}

pub fn frame_allocator_test() {
    let mut frames: Vec<_> = (0..5).map(|_| frame_alloc().unwrap()).collect();
    let original: Vec<_> = frames.iter().map(|frame| frame.ppn).collect();
    assert!(original.windows(2).all(|pair| pair[1].0 == pair[0].0 + 1));
    println!("[mm] allocated: {:?}", original);
    while let Some(frame) = frames.pop() {
        unsafe { frame.ppn.as_ptr::<u8>().write_bytes(0xa5, PAGE_SIZE) };
        drop(frame);
    }
    let reused: Vec<_> = (0..5).map(|_| frame_alloc().unwrap()).collect();
    assert!(reused
        .iter()
        .zip(&original)
        .all(|(frame, ppn)| frame.ppn == *ppn));
    for frame in &reused {
        let bytes = unsafe { core::slice::from_raw_parts(frame.ppn.as_ptr::<u8>(), PAGE_SIZE) };
        assert!(bytes.iter().all(|&byte| byte == 0));
    }
    println!("[mm] frame_allocator_test passed (5 recycled and zeroed frames)");
}
