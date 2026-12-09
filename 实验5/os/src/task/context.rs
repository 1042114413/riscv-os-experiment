#[repr(C)]
#[derive(Copy, Clone)]
pub struct TaskContext { ra: usize, a0: usize, s: [usize; 12] }
impl TaskContext {
    pub fn goto_restore(trap_cx: usize) -> Self {
        extern "C" { fn __restore(); }
        Self { ra: __restore as *const () as usize, a0: trap_cx, s: [0; 12] }
    }
}
