//! The one inner product every projection uses: f32 activations against one
//! int8 weight column.
//!
//! The reduction order is fixed here, by the scalar code, and every SIMD
//! variant reproduces it bit for bit:
//!
//! - the length is a multiple of [`LANES`] (8); element `i` goes to lane
//!   `i % 8`;
//! - each lane keeps its own f32 sum, updated as `lane = lane + x[i] * (q[i] as f32)`
//!   with a separate multiply and add (two roundings, never fused);
//! - the eight lane sums are folded as `((l0 + l1) + (l2 + l3)) + ((l4 + l5) + (l6 + l7))`.
//!
//! int8 → f32 is exact and IEEE 754 multiplication and addition are correctly
//! rounded, so an AVX2 register of eight lanes, or two NEON registers of four,
//! produce the same lane sums as the scalar loop.

/// Lanes of the fixed reduction order.
pub const LANES: usize = 8;

/// Which inner-product implementation runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kernel {
    /// Portable Rust; defines the reduction order.
    Scalar,
    /// x86_64 AVX2, selected only when the CPU reports it at run time.
    Avx2,
    /// aarch64 Advanced SIMD (baseline on aarch64).
    Neon,
}

impl Kernel {
    /// `scalar`, `avx2` or `neon`.
    pub fn label(self) -> &'static str {
        match self {
            Kernel::Scalar => "scalar",
            Kernel::Avx2 => "avx2",
            Kernel::Neon => "neon",
        }
    }

    /// The fastest kernel this CPU supports.
    pub fn detect() -> Kernel {
        #[cfg(target_arch = "x86_64")]
        {
            if std::arch::is_x86_feature_detected!("avx2") {
                return Kernel::Avx2;
            }
        }
        #[cfg(target_arch = "aarch64")]
        {
            return Kernel::Neon;
        }
        #[allow(unreachable_code)]
        Kernel::Scalar
    }

    /// `Σ x[i] · q[i]` in the fixed order. `x.len() == q.len()`, a multiple of 8.
    #[inline]
    pub fn dot(self, x: &[f32], q: &[i8]) -> f32 {
        debug_assert_eq!(x.len(), q.len());
        debug_assert_eq!(x.len() % LANES, 0);
        match self {
            Kernel::Scalar => dot_scalar(x, q),
            #[cfg(target_arch = "x86_64")]
            // SAFETY: `Kernel::Avx2` is only constructed after run-time detection.
            Kernel::Avx2 => unsafe { dot_avx2(x, q) },
            #[cfg(target_arch = "aarch64")]
            // SAFETY: Advanced SIMD is part of the aarch64 baseline.
            Kernel::Neon => unsafe { dot_neon(x, q) },
            #[allow(unreachable_patterns)]
            _ => dot_scalar(x, q),
        }
    }
}

#[inline]
fn fold(l: [f32; LANES]) -> f32 {
    ((l[0] + l[1]) + (l[2] + l[3])) + ((l[4] + l[5]) + (l[6] + l[7]))
}

/// The reference order.
pub fn dot_scalar(x: &[f32], q: &[i8]) -> f32 {
    let n = x.len().min(q.len()) / LANES * LANES;
    let mut lane = [0.0f32; LANES];
    let mut i = 0;
    while i < n {
        for (j, l) in lane.iter_mut().enumerate() {
            let p = x[i + j] * (q[i + j] as f32);
            *l = *l + p;
        }
        i += LANES;
    }
    fold(lane)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn dot_avx2(x: &[f32], q: &[i8]) -> f32 {
    use std::arch::x86_64::*;
    let n = x.len().min(q.len()) / LANES * LANES;
    let mut acc = _mm256_setzero_ps();
    let mut i = 0;
    while i < n {
        // SAFETY: i + 8 <= n <= len of both slices.
        let (xv, qv) = unsafe {
            (
                _mm256_loadu_ps(x.as_ptr().add(i)),
                _mm_loadl_epi64(q.as_ptr().add(i) as *const __m128i),
            )
        };
        let wf = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(qv));
        let p = _mm256_mul_ps(xv, wf);
        acc = _mm256_add_ps(acc, p);
        i += LANES;
    }
    let mut lane = [0.0f32; LANES];
    // SAFETY: `lane` holds exactly 8 f32.
    unsafe { _mm256_storeu_ps(lane.as_mut_ptr(), acc) };
    fold(lane)
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn dot_neon(x: &[f32], q: &[i8]) -> f32 {
    use std::arch::aarch64::*;
    let n = x.len().min(q.len()) / LANES * LANES;
    // Lanes 0..4 and 4..8 of the reference order.
    let mut lo = vdupq_n_f32(0.0);
    let mut hi = vdupq_n_f32(0.0);
    let mut i = 0;
    while i < n {
        // SAFETY: i + 8 <= n <= len of both slices.
        let (xl, xh, qv) = unsafe {
            (
                vld1q_f32(x.as_ptr().add(i)),
                vld1q_f32(x.as_ptr().add(i + 4)),
                vld1_s8(q.as_ptr().add(i)),
            )
        };
        let w16 = vmovl_s8(qv);
        let wl = vcvtq_f32_s32(vmovl_s16(vget_low_s16(w16)));
        let wh = vcvtq_f32_s32(vmovl_s16(vget_high_s16(w16)));
        lo = vaddq_f32(lo, vmulq_f32(xl, wl));
        hi = vaddq_f32(hi, vmulq_f32(xh, wh));
        i += LANES;
    }
    let mut lane = [0.0f32; LANES];
    // SAFETY: `lane` holds exactly 8 f32.
    unsafe {
        vst1q_f32(lane.as_mut_ptr(), lo);
        vst1q_f32(lane.as_mut_ptr().add(4), hi);
    }
    fold(lane)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simd_matches_scalar_bits() {
        let k = Kernel::detect();
        let mut seed = 0x1234_5678u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        for n in [8usize, 64, 512, 768, 3072] {
            let x: Vec<f32> = (0..n).map(|_| (next() as i32 as f32) * 1e-9).collect();
            let q: Vec<i8> = (0..n).map(|_| next() as i8).collect();
            assert_eq!(
                k.dot(&x, &q).to_bits(),
                dot_scalar(&x, &q).to_bits(),
                "{} n={n}",
                k.label()
            );
        }
    }
}
