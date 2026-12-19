//! Every COM entry point runs under [`guarded`]: a panic becomes
//! `E_UNEXPECTED` instead of unwinding into the application, and the
//! floating-point control register (MXCSR) is what the application had.

use std::panic::{AssertUnwindSafe, catch_unwind};

use windows::Win32::Foundation::E_UNEXPECTED;
use windows_core::Result;

#[allow(deprecated)]
fn mxcsr() -> u32 {
    // SAFETY: reading MXCSR has no side effects (SSE is always present on x86_64).
    unsafe { std::arch::x86_64::_mm_getcsr() }
}

#[allow(deprecated)]
fn set_mxcsr(v: u32) {
    // SAFETY: restores the value read on entry.
    unsafe { std::arch::x86_64::_mm_setcsr(v) }
}

pub fn guarded<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    let csr = mxcsr();
    let r = catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err(E_UNEXPECTED.into()));
    set_mxcsr(csr);
    r
}
