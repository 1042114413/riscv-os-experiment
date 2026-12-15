use crate::config::{PAGE_SIZE, PAGE_SIZE_BITS};
use core::fmt;

macro_rules! address_type {
    ($name:ident, $label:literal) => {
        #[repr(transparent)]
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name(pub usize);

        impl From<usize> for $name {
            fn from(value: usize) -> Self {
                Self(value)
            }
        }

        impl From<$name> for usize {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, concat!($label, ":{:#x}"), self.0)
            }
        }
    };
}

address_type!(PhysAddr, "PA");
address_type!(VirtAddr, "VA");
address_type!(PhysPageNum, "PPN");
address_type!(VirtPageNum, "VPN");

macro_rules! page_conversions {
    ($addr:ident, $page:ident) => {
        impl $addr {
            pub fn floor(self) -> $page {
                $page(self.0 / PAGE_SIZE)
            }
            pub fn ceil(self) -> $page {
                $page(self.0.div_ceil(PAGE_SIZE))
            }
            pub fn page_offset(self) -> usize {
                self.0 & (PAGE_SIZE - 1)
            }
            pub fn aligned(self) -> bool {
                self.page_offset() == 0
            }
        }

        impl From<$addr> for $page {
            fn from(addr: $addr) -> Self {
                assert!(addr.aligned());
                addr.floor()
            }
        }

        impl From<$page> for $addr {
            fn from(page: $page) -> Self {
                Self(page.0 << PAGE_SIZE_BITS)
            }
        }
    };
}

page_conversions!(PhysAddr, PhysPageNum);
page_conversions!(VirtAddr, VirtPageNum);

impl VirtPageNum {
    pub fn indexes(self) -> [usize; 3] {
        [(self.0 >> 18) & 511, (self.0 >> 9) & 511, self.0 & 511]
    }
}

impl PhysPageNum {
    pub fn as_ptr<T>(self) -> *mut T {
        PhysAddr::from(self).0 as *mut T
    }
}

#[derive(Clone)]
pub struct VPNRange(core::ops::Range<usize>);

impl VPNRange {
    pub fn new(start: VirtPageNum, end: VirtPageNum) -> Self {
        assert!(start <= end);
        Self(start.0..end.0)
    }
}

impl IntoIterator for VPNRange {
    type Item = VirtPageNum;
    type IntoIter = core::iter::Map<core::ops::Range<usize>, fn(usize) -> VirtPageNum>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.map(VirtPageNum)
    }
}

pub fn address_test() {
    let addr = VirtAddr(0x4020_3123);
    assert_eq!(addr.floor().indexes(), [1, 1, 3]);
    assert_eq!(addr.page_offset(), 0x123);
    assert_eq!(VirtAddr::from(addr.ceil()), VirtAddr(0x4020_4000));
    assert_eq!(PhysAddr(0).ceil(), PhysPageNum(0));
    assert_eq!(
        PhysAddr::from(PhysAddr(0x8080_0000).floor()),
        PhysAddr(0x8080_0000)
    );
    assert_eq!(
        VPNRange::new(addr.floor(), addr.ceil()).into_iter().count(),
        1
    );
    println!("[mm] address_test passed (4 KiB, VPN indexes [1, 1, 3])");
}
