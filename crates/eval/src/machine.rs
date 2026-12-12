//! The machine part of the report header.

/// First `model name` in /proc/cpuinfo, or `unknown`.
pub fn cpu_model() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|text| {
            text.lines().find_map(|l| {
                let (k, v) = l.split_once(':')?;
                (k.trim() == "model name").then(|| v.trim().to_string())
            })
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

/// `x86_64` or `aarch64` (the compile target).
pub fn isa() -> &'static str {
    std::env::consts::ARCH
}

/// The matmul path sweet-zenz takes on this CPU (its reports' `feature
/// path:`): it uses its AVX2+FMA kernel
/// when both features are detected on x86_64 and the generic kernel otherwise
/// (`crates/zenz/src/kernels.rs`). This mirrors the check; it does not call it.
pub fn feature_path() -> &'static str {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
            return "avx2+fma";
        }
    }
    "generic"
}

/// The kernel the own runtime selects for `choice` on this CPU
/// (`fluentim_runtime::Kernel::label`): `avx2`, `neon` or `scalar`. A run
/// prints the loaded runtime's kernel; this is the same selection.
pub fn own_feature_path(choice: fluentim_runtime::KernelChoice) -> &'static str {
    match choice {
        fluentim_runtime::KernelChoice::Auto => fluentim_runtime::Kernel::detect().label(),
        fluentim_runtime::KernelChoice::Scalar => fluentim_runtime::Kernel::Scalar.label(),
    }
}

/// `FLUENTIM_EVAL_EMULATION`, or `none` when unset or empty.
pub fn emulation() -> String {
    std::env::var("FLUENTIM_EVAL_EMULATION")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "none".to_string())
}

/// The flake revision baked in at build time, or `unknown`.
pub fn commit() -> &'static str {
    match option_env!("FLUENTIM_EVAL_COMMIT") {
        Some(s) if !s.is_empty() => s,
        _ => "unknown",
    }
}
