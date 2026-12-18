//! fluentim-parity: the conversion-parity probe. It opens a Mitsume bundle
//! at 1 ggml thread with a fixed floating-point state, converts every
//! [`fluentim_mitsume::PROBE_READINGS`] entry with k = 5 and renders the
//! candidate surfaces in engine order. The Linux build (`.#parity-probe`)
//! and the Windows build (`.#parity-probe-windows`) come from the same
//! engine and bundle derivations; their outputs are compared byte for byte
//! from the line [`COMPARED`] on.
//!
//! Output (UTF-8, `\n` line endings, no BOM, no score anywhere):
//!
//! ```text
//! tool: fluentim-parity-probe
//! cpu features: <cpu_features() joined by +>
//! backend: <Mitsume::backend()>
//! threads: 1
//! k: 5
//! == compared ==
//! reading <n>: context <context:?> reading <reading:?>
//!   candidate <i>: <surface>
//! ```
//!
//! The header may differ between machines (CPU features, backend); nothing
//! after `== compared ==` does.

use std::fmt::Write as _;
use std::path::Path;

use fluentim_mitsume::{Mitsume, PROBE_READINGS, cpu_features};

/// The tool name on the first line.
pub const TOOL: &str = "fluentim-parity-probe";

/// The ggml thread count (the same on both systems).
pub const THREADS: usize = 1;

/// Candidates kept per reading.
pub const K: usize = 5;

/// The line that starts the compared section.
pub const COMPARED: &str = "== compared ==";

/// MXCSR with round-to-nearest, no flush-to-zero, no denormals-are-zero and
/// every exception masked (the x86-64 default on Linux and Windows).
pub const MXCSR: u32 = 0x1F80;

/// Sets this thread's MXCSR to [`MXCSR`], so that both builds convert in the
/// same SSE floating-point state. New threads start from this same default.
pub fn set_fp_state() {
    #[cfg(target_arch = "x86_64")]
    {
        let csr: u32 = MXCSR;
        // SAFETY: ldmxcsr reads 4 bytes from a valid, aligned u32; 0x1F80
        // sets no reserved bit.
        unsafe {
            std::arch::asm!("ldmxcsr dword ptr [{0}]", in(reg) &csr, options(nostack, readonly, preserves_flags));
        }
    }
}

/// Reads this thread's MXCSR (`None` off x86-64).
pub fn fp_state() -> Option<u32> {
    #[cfg(target_arch = "x86_64")]
    {
        let mut csr: u32 = 0;
        // SAFETY: stmxcsr writes 4 bytes to a valid, aligned u32.
        unsafe {
            std::arch::asm!("stmxcsr dword ptr [{0}]", in(reg) &mut csr, options(nostack, preserves_flags));
        }
        Some(csr)
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        None
    }
}

/// Sets the floating-point state, opens the bundle in `bundle` at
/// [`THREADS`] ggml threads and returns the whole probe output.
pub fn render(bundle: &Path) -> anyhow::Result<String> {
    set_fp_state();
    let mut m = Mitsume::open(bundle, THREADS)?;
    let mut out = String::new();
    writeln!(out, "tool: {TOOL}")?;
    writeln!(out, "cpu features: {}", cpu_features().join("+"))?;
    writeln!(out, "backend: {}", m.backend())?;
    writeln!(out, "threads: {THREADS}")?;
    writeln!(out, "k: {K}")?;
    writeln!(out, "{COMPARED}")?;
    for (n, (context, reading)) in PROBE_READINGS.iter().enumerate() {
        let c = m.convert(context, reading, K)?;
        writeln!(out, "reading {n}: context {context:?} reading {reading:?}")?;
        for (i, (surface, _score)) in c.candidates.iter().enumerate() {
            writeln!(out, "  candidate {i}: {surface}")?;
        }
    }
    Ok(out)
}
