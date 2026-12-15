use core::cell::{RefCell, RefMut};

pub struct UPSafeCell<T>(RefCell<T>);

unsafe impl<T> Sync for UPSafeCell<T> {}

impl<T> UPSafeCell<T> {
    /// The caller must restrict use to one hart with no concurrent interrupt access.
    pub const unsafe fn new(value: T) -> Self {
        Self(RefCell::new(value))
    }

    pub fn exclusive_access(&self) -> RefMut<'_, T> {
        self.0.borrow_mut()
    }
}
