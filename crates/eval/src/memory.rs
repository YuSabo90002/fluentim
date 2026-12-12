//! Peak resident memory of the run (`VmHWM` in `/proc/self/status`, whole
//! MiB), read after the quality passes with the IME's default threading.
//!
//! The peak differs from run to run by a few hundred kB (mapped dictionary
//! and model pages depend on the OS page cache), so it is printed only in the
//! measured `== latency ==` section, never in a compared section (INTENT C1).

use anyhow::Context;

/// `VmHWM` in kB from the text of `/proc/self/status`.
pub fn parse_vm_hwm_kb(status: &str) -> Option<u64> {
    status.lines().find_map(|l| {
        let rest = l.strip_prefix("VmHWM:")?;
        rest.trim().strip_suffix("kB")?.trim().parse().ok()
    })
}

/// Peak resident memory so far, in whole MiB (rounded down).
pub fn peak_resident_mib() -> anyhow::Result<u64> {
    let status = std::fs::read_to_string("/proc/self/status").context("reading /proc/self/status")?;
    let kb = parse_vm_hwm_kb(&status).context("no VmHWM line in /proc/self/status")?;
    Ok(kb / 1024)
}
