use super::{frame_alloc, FrameTracker, PhysPageNum, VirtAddr, VirtPageNum};
use crate::config::PAGE_SIZE;
use alloc::{vec, vec::Vec};
use bitflags::bitflags;

const PPN_MASK: usize = (1 << 44) - 1;

bitflags! {
    pub struct PTEFlags: u8 {
        const V = 1 << 0;
        const R = 1 << 1;
        const W = 1 << 2;
        const X = 1 << 3;
        const U = 1 << 4;
        const G = 1 << 5;
        const A = 1 << 6;
        const D = 1 << 7;
    }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct PageTableEntry(usize);

impl PageTableEntry {
    fn new(ppn: PhysPageNum, flags: PTEFlags) -> Self {
        assert!(ppn.0 <= PPN_MASK);
        Self((ppn.0 << 10) | usize::from(flags.bits()))
    }

    pub fn ppn(self) -> PhysPageNum {
        PhysPageNum((self.0 >> 10) & PPN_MASK)
    }

    pub fn flags(self) -> PTEFlags {
        PTEFlags::from_bits_truncate(self.0 as u8)
    }

    fn is_valid(self) -> bool {
        self.flags().contains(PTEFlags::V)
    }
}

pub struct PageTable {
    root_ppn: PhysPageNum,
    frames: Vec<FrameTracker>,
}

impl PageTable {
    pub fn new() -> Self {
        let frame = frame_alloc().expect("root page table allocation failed");
        Self {
            root_ppn: frame.ppn,
            frames: vec![frame],
        }
    }

    fn from_token(token: usize) -> Self {
        Self {
            root_ppn: PhysPageNum(token & PPN_MASK),
            frames: Vec::new(),
        }
    }

    fn leaf(&self, vpn: VirtPageNum) -> Option<*mut PageTableEntry> {
        let [top, middle, bottom] = vpn.indexes();
        let mut ppn = self.root_ppn;
        for index in [top, middle] {
            let pte = unsafe { ppn.as_ptr::<PageTableEntry>().add(index).read() };
            if !pte.is_valid() {
                return None;
            }
            ppn = pte.ppn();
        }
        Some(unsafe { ppn.as_ptr::<PageTableEntry>().add(bottom) })
    }

    pub fn map(&mut self, vpn: VirtPageNum, target: PhysPageNum, flags: PTEFlags) {
        let [top, middle, bottom] = vpn.indexes();
        let mut ppn = self.root_ppn;
        for index in [top, middle] {
            let slot = unsafe { &mut *ppn.as_ptr::<PageTableEntry>().add(index) };
            if !slot.is_valid() {
                let frame = frame_alloc().expect("intermediate page table allocation failed");
                *slot = PageTableEntry::new(frame.ppn, PTEFlags::V);
                self.frames.push(frame);
            }
            ppn = slot.ppn();
        }
        let slot = unsafe { &mut *ppn.as_ptr::<PageTableEntry>().add(bottom) };
        assert!(!slot.is_valid(), "{:?} is already mapped", vpn);
        let mut flags = flags | PTEFlags::V | PTEFlags::A;
        if flags.contains(PTEFlags::W) {
            flags |= PTEFlags::D;
        }
        *slot = PageTableEntry::new(target, flags);
    }

    pub fn unmap(&mut self, vpn: VirtPageNum) {
        let slot = self.leaf(vpn).expect("unmapped page table path");
        assert!(unsafe { (*slot).is_valid() }, "{:?} is unmapped", vpn);
        unsafe { slot.write(PageTableEntry(0)) };
    }

    pub fn translate(&self, vpn: VirtPageNum) -> Option<PageTableEntry> {
        let pte = unsafe { self.leaf(vpn)?.read() };
        pte.is_valid().then_some(pte)
    }

    pub fn token(&self) -> usize {
        (8usize << 60) | self.root_ppn.0
    }
}

/// Copies a readable user buffer while its address space is owned by the current task.
pub fn translated_byte_buffer(token: usize, ptr: *const u8, len: usize) -> Option<Vec<u8>> {
    let mut start = ptr as usize;
    let end = start.checked_add(len)?;
    if end > 1usize << 38 {
        return None;
    }
    let table = PageTable::from_token(token);
    let mut bytes = Vec::new();
    while start < end {
        let addr = VirtAddr(start);
        let entry = table.translate(addr.floor())?;
        if !entry.flags().contains(PTEFlags::U | PTEFlags::R) {
            return None;
        }
        let offset = addr.page_offset();
        let count = (PAGE_SIZE - offset).min(end - start);
        let chunk =
            unsafe { core::slice::from_raw_parts(entry.ppn().as_ptr::<u8>().add(offset), count) };
        bytes.try_reserve(count).ok()?;
        bytes.extend_from_slice(chunk);
        start += count;
    }
    Some(bytes)
}

pub fn page_table_test() {
    let mut table = PageTable::new();
    let frame = frame_alloc().unwrap();
    let vpn = VirtAddr(0x4020_3000).floor();
    assert!(table.translate(vpn).is_none());
    table.map(vpn, frame.ppn, PTEFlags::R | PTEFlags::W);
    let entry = table.translate(vpn).unwrap();
    assert_eq!(entry.ppn(), frame.ppn);
    assert!(entry
        .flags()
        .contains(PTEFlags::R | PTEFlags::W | PTEFlags::V));
    assert!(!entry.flags().intersects(PTEFlags::X | PTEFlags::U));
    table.unmap(vpn);
    assert!(table.translate(vpn).is_none());
    println!("[mm] page_table_test passed (map, translate, unmap)");
}
