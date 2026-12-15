use super::page_table::{PTEFlags, PageTable};
use super::{frame_alloc, FrameTracker, PhysAddr, PhysPageNum, VPNRange, VirtAddr};
use crate::{
    config::{MEMORY_END, PAGE_SIZE, TRAMPOLINE, TRAP_CONTEXT, USER_STACK_SIZE},
    sync::UPSafeCell,
};
use alloc::{collections::BTreeMap, vec::Vec};
use bitflags::bitflags;
use core::arch::asm;
use lazy_static::lazy_static;
use xmas_elf::{program::Type, ElfFile};

bitflags! {
    pub struct MapPermission: u8 {
        const R = 1 << 1;
        const W = 1 << 2;
        const X = 1 << 3;
        const U = 1 << 4;
    }
}

#[derive(Clone, Copy)]
enum MapType {
    Identical,
    Framed,
}

struct MapArea {
    pages: VPNRange,
    data_frames: BTreeMap<super::VirtPageNum, FrameTracker>,
    map_type: MapType,
    permission: MapPermission,
}

impl MapArea {
    fn new(start: usize, end: usize, map_type: MapType, permission: MapPermission) -> Self {
        assert!(start < end);
        Self {
            pages: VPNRange::new(VirtAddr(start).floor(), VirtAddr(end).ceil()),
            data_frames: BTreeMap::new(),
            map_type,
            permission,
        }
    }

    fn map(&mut self, table: &mut PageTable) {
        let flags = PTEFlags::from_bits(self.permission.bits()).unwrap();
        for vpn in self.pages.clone() {
            let ppn = match self.map_type {
                MapType::Identical => PhysPageNum(vpn.0),
                MapType::Framed => {
                    let frame = frame_alloc().expect("mapped frame allocation failed");
                    let ppn = frame.ppn;
                    self.data_frames.insert(vpn, frame);
                    ppn
                }
            };
            table.map(vpn, ppn, flags);
        }
    }

    fn copy_data(&mut self, mut address: usize, mut data: &[u8]) {
        while !data.is_empty() {
            let va = VirtAddr(address);
            let offset = va.page_offset();
            let count = (PAGE_SIZE - offset).min(data.len());
            let frame = self.data_frames.get_mut(&va.floor()).unwrap();
            unsafe {
                core::ptr::copy_nonoverlapping(
                    data.as_ptr(),
                    frame.ppn.as_ptr::<u8>().add(offset),
                    count,
                );
            }
            address += count;
            data = &data[count..];
        }
    }
}

pub struct MemorySet {
    page_table: PageTable,
    areas: Vec<MapArea>,
}

extern "C" {
    fn stext();
    fn etext();
    fn srodata();
    fn erodata();
    fn sdata();
    fn edata();
    fn sbss_with_stack();
    fn ebss();
    fn ekernel();
    fn strampoline();
}

lazy_static! {
    pub static ref KERNEL_SPACE: UPSafeCell<MemorySet> =
        unsafe { UPSafeCell::new(MemorySet::new_kernel()) };
}

impl MemorySet {
    fn new_bare() -> Self {
        let mut space = Self {
            page_table: PageTable::new(),
            areas: Vec::new(),
        };
        let ppn = PhysAddr(strampoline as *const () as usize).into();
        space
            .page_table
            .map(VirtAddr(TRAMPOLINE).into(), ppn, PTEFlags::R | PTEFlags::X);
        space
    }

    fn push(&mut self, mut area: MapArea) {
        area.map(&mut self.page_table);
        self.areas.push(area);
    }

    pub fn insert_framed_area(&mut self, start: usize, end: usize, permission: MapPermission) {
        self.push(MapArea::new(start, end, MapType::Framed, permission));
    }

    pub fn token(&self) -> usize {
        self.page_table.token()
    }

    pub fn activate(&self) {
        unsafe { asm!("csrw satp, {}", "sfence.vma", in(reg) self.token(), options(nostack)) };
    }

    pub fn phys_page(&self, address: usize) -> PhysPageNum {
        self.page_table
            .translate(VirtAddr(address).floor())
            .unwrap()
            .ppn()
    }

    fn new_kernel() -> Self {
        let mut space = Self::new_bare();
        let sections: [(
            unsafe extern "C" fn(),
            unsafe extern "C" fn(),
            MapPermission,
        ); 4] = [
            (stext, etext, MapPermission::R | MapPermission::X),
            (srodata, erodata, MapPermission::R),
            (sdata, edata, MapPermission::R | MapPermission::W),
            (sbss_with_stack, ebss, MapPermission::R | MapPermission::W),
        ];
        for (start, end, perm) in sections {
            let start = start as *const () as usize;
            let end = end as *const () as usize;
            if start != end {
                space.push(MapArea::new(start, end, MapType::Identical, perm));
            }
        }
        space.push(MapArea::new(
            ekernel as *const () as usize,
            MEMORY_END,
            MapType::Identical,
            MapPermission::R | MapPermission::W,
        ));
        space
    }

    pub fn from_elf(data: &[u8]) -> (Self, usize, usize) {
        let elf = ElfFile::new(data).expect("invalid application ELF");
        let mut space = Self::new_bare();
        let mut top = 0;
        for header in elf.program_iter() {
            if header.get_type().unwrap() != Type::Load || header.mem_size() == 0 {
                continue;
            }
            let start = header.virtual_addr() as usize;
            let end = start.checked_add(header.mem_size() as usize).unwrap();
            assert!(end <= (1usize << 38) - PAGE_SIZE - USER_STACK_SIZE);
            let offset = header.offset() as usize;
            let size = header.file_size() as usize;
            assert!(size <= header.mem_size() as usize);
            let flags = header.flags();
            let mut perm = MapPermission::U;
            if flags.is_read() {
                perm |= MapPermission::R;
            }
            if flags.is_write() {
                perm |= MapPermission::W;
            }
            if flags.is_execute() {
                perm |= MapPermission::X;
            }
            space.insert_framed_area(start, end, perm);
            space
                .areas
                .last_mut()
                .unwrap()
                .copy_data(start, &data[offset..offset + size]);
            top = top.max(end.next_multiple_of(PAGE_SIZE));
        }
        let entry = elf.header.pt2.entry_point() as usize;
        let pte = space
            .page_table
            .translate(VirtAddr(entry).floor())
            .expect("unmapped ELF entry");
        assert!(pte.flags().contains(PTEFlags::X | PTEFlags::U));
        let stack_bottom = top + PAGE_SIZE;
        let stack_top = stack_bottom + USER_STACK_SIZE;
        space.insert_framed_area(
            stack_bottom,
            stack_top,
            MapPermission::R | MapPermission::W | MapPermission::U,
        );
        space.insert_framed_area(
            TRAP_CONTEXT,
            TRAMPOLINE,
            MapPermission::R | MapPermission::W,
        );
        assert!(space.page_table.translate(VirtAddr(top).floor()).is_none());
        (space, stack_top, entry)
    }

    pub fn remap_test(&self) {
        let mut satp: usize;
        unsafe { asm!("csrr {}, satp", out(reg) satp, options(nostack)) };
        assert_eq!(satp, self.token());
        let sections: [(unsafe extern "C" fn(), PTEFlags); 4] = [
            (stext, PTEFlags::R | PTEFlags::X),
            (srodata, PTEFlags::R),
            (sdata, PTEFlags::R | PTEFlags::W),
            (sbss_with_stack, PTEFlags::R | PTEFlags::W),
        ];
        for (address, expected) in sections {
            let va = VirtAddr(address as *const () as usize);
            let pte = self.page_table.translate(va.floor()).unwrap();
            assert_eq!(pte.ppn().0, va.floor().0);
            assert_eq!(
                pte.flags() & (PTEFlags::R | PTEFlags::W | PTEFlags::X | PTEFlags::U),
                expected
            );
        }
        println!(
            "[mm] remap_test passed (satp={:#x}, section permissions)",
            satp
        );
    }
}
