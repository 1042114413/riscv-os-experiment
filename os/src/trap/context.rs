use core::arch::asm;

#[repr(C)]
pub struct TrapContext {
    pub x: [usize; 32],
    pub sstatus: usize,
    pub sepc: usize,
}

impl TrapContext {
    pub fn app_init_context(entry: usize, sp: usize) -> Self {
        let mut sstatus: usize;
        unsafe { asm!("csrr {}, sstatus", out(reg) sstatus); }
        // SPP=0 (U-mode), SIE=0, SPIE=0: no interrupt scheduling in this lab.
        sstatus &= !((1 << 8) | (1 << 1) | (1 << 5));
        let mut cx = Self { x: [0; 32], sstatus, sepc: entry };
        cx.x[2] = sp;
        cx
    }
}
