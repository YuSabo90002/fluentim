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

impl Kernel {
    /// Every inner product of `rows` activation rows with `cols` weight
    /// columns: `put(t, c, dot(x[t], w[c]))`, where row `t` is
    /// `x[t * n..(t + 1) * n]` and column `c` is `w[c * n..(c + 1) * n]`.
    ///
    /// Each value is [`dot`](Self::dot) of its row and column, bit for bit:
    /// the AVX2 path computes several of them at once (a tile of rows times
    /// columns, one eight-lane sum per value, each updated in element order and
    /// folded as in [`dot_scalar`]), which only changes how many independent
    /// sums are in flight, never the operations of any one sum. The other
    /// kernels call [`dot`](Self::dot) per value.
    pub fn dots(
        self,
        x: &[f32],
        rows: usize,
        w: &[i8],
        cols: usize,
        n: usize,
        put: &mut impl FnMut(usize, usize, f32),
    ) {
        assert!(x.len() >= rows * n && w.len() >= cols * n && n.is_multiple_of(LANES));
        #[cfg(target_arch = "x86_64")]
        if self == Kernel::Avx2 {
            // SAFETY: `Kernel::Avx2` is only constructed after run-time
            // detection; the slice lengths are checked above.
            unsafe { dots_avx2(x, rows, w, cols, n, put) };
            return;
        }
        for t in 0..rows {
            let xr = &x[t * n..(t + 1) * n];
            for c in 0..cols {
                put(t, c, self.dot(xr, &w[c * n..(c + 1) * n]));
            }
        }
    }
}

/// [`Kernel::dots`] on AVX2.
///
/// Every value comes from a tile of `R` rows times `C` columns that keeps one
/// eight-lane sum per (row, column) in registers. With at least [`ROWS_WIDE`]
/// rows, the columns are taken in groups whose int8 weights are widened once
/// to f32 (exact) into a per-thread buffer of at most [`WIDE_BYTES`], and every
/// row meets them from there; with fewer rows each tile widens the weights it
/// reads in registers.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn dots_avx2(
    x: &[f32],
    rows: usize,
    w: &[i8],
    cols: usize,
    n: usize,
    put: &mut impl FnMut(usize, usize, f32),
) {
    // SAFETY (all calls below): rows 0..rows of `x` and columns 0..cols of `w`
    // hold n values each, checked by `Kernel::dots`.
    unsafe {
        match rows {
            0 => {}
            1 => sweep_q8_avx2::<1, 8>(x, 0, w, cols, n, put),
            2 => sweep_q8_avx2::<2, 4>(x, 0, w, cols, n, put),
            3 => sweep_q8_avx2::<3, 3>(x, 0, w, cols, n, put),
            4 => sweep_q8_avx2::<4, 2>(x, 0, w, cols, n, put),
            5 => sweep_q8_avx2::<5, 2>(x, 0, w, cols, n, put),
            _ => wide_avx2(x, rows, w, cols, n, put),
        }
    }
}

/// Rows from which [`dots_avx2`] widens weights into a buffer first.
#[cfg(target_arch = "x86_64")]
const ROWS_WIDE: usize = 6;

/// Bytes of widened weights [`dots_avx2`] keeps at once (well inside L2).
#[cfg(target_arch = "x86_64")]
const WIDE_BYTES: usize = 128 * 1024;

/// Columns per tile on widened weights.
#[cfg(target_arch = "x86_64")]
const COLS_WIDE: usize = 2;

#[cfg(target_arch = "x86_64")]
thread_local! {
    /// The widened weights of [`wide_avx2`], kept per thread between calls.
    static WIDE: std::cell::RefCell<Vec<f32>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The many-rows path of [`dots_avx2`].
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn wide_avx2(
    x: &[f32],
    rows: usize,
    w: &[i8],
    cols: usize,
    n: usize,
    put: &mut impl FnMut(usize, usize, f32),
) {
    let group = (WIDE_BYTES / (4 * n)).clamp(1, cols.max(1));
    WIDE.with_borrow_mut(|wide| {
        wide.resize(group * n, 0.0);
        let mut g = 0;
        while g < cols {
            let width = (cols - g).min(group);
            // SAFETY: AVX2 is available (this is the AVX2 path).
            unsafe { widen_avx2(&mut wide[..width * n], &w[g * n..(g + width) * n]) };
            let mut t = 0;
            while t < rows {
                let take = (rows - t).min(ROWS_WIDE);
                // SAFETY: rows t..t + take of `x` and columns 0..width of
                // `wide` hold n values each.
                unsafe {
                    match take {
                        ROWS_WIDE => sweep_wide_avx2::<ROWS_WIDE>(x, t, wide, width, g, n, put),
                        5 => sweep_wide_avx2::<5>(x, t, wide, width, g, n, put),
                        4 => sweep_wide_avx2::<4>(x, t, wide, width, g, n, put),
                        3 => sweep_wide_avx2::<3>(x, t, wide, width, g, n, put),
                        2 => sweep_wide_avx2::<2>(x, t, wide, width, g, n, put),
                        _ => sweep_wide_avx2::<1>(x, t, wide, width, g, n, put),
                    }
                }
                t += take;
            }
            g += width;
        }
    });
}

/// `dst[i] = src[i] as f32` (exact).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn widen_avx2(dst: &mut [f32], src: &[i8]) {
    for (d, s) in dst.iter_mut().zip(src) {
        *d = *s as f32;
    }
}

/// Rows `t0..t0 + R` against the `width` widened columns in `wide`,
/// [`COLS_WIDE`] at a time; `put` receives column indices offset by `c0`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn sweep_wide_avx2<const R: usize>(
    x: &[f32],
    t0: usize,
    wide: &[f32],
    width: usize,
    c0: usize,
    n: usize,
    put: &mut impl FnMut(usize, usize, f32),
) {
    let mut c = 0;
    while c + COLS_WIDE <= width {
        // SAFETY: rows t0..t0 + R and columns c..c + COLS_WIDE are in bounds.
        let out = unsafe { tile_wide_avx2::<R, COLS_WIDE>(x, t0, &wide[c * n..], n) };
        emit(&out, t0, c0 + c, put);
        c += COLS_WIDE;
    }
    while c < width {
        // SAFETY: as above, one column.
        let out = unsafe { tile_wide_avx2::<R, 1>(x, t0, &wide[c * n..], n) };
        emit(&out, t0, c0 + c, put);
        c += 1;
    }
}

/// Rows `t0..t0 + R` against every int8 column of `q`, `C` at a time, then
/// the leftover columns one at a time.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn sweep_q8_avx2<const R: usize, const C: usize>(
    x: &[f32],
    t0: usize,
    q: &[i8],
    cols: usize,
    n: usize,
    put: &mut impl FnMut(usize, usize, f32),
) {
    let mut c = 0;
    while c + C <= cols {
        // SAFETY: rows t0..t0 + R and columns c..c + C are in bounds.
        let out = unsafe { tile_q8_avx2::<R, C>(x, t0, &q[c * n..], n) };
        emit(&out, t0, c, put);
        c += C;
    }
    while c < cols {
        // SAFETY: as above, one column.
        let out = unsafe { tile_q8_avx2::<R, 1>(x, t0, &q[c * n..], n) };
        emit(&out, t0, c, put);
        c += 1;
    }
}

/// Hands a tile's values to `put`.
#[inline]
fn emit<const R: usize, const C: usize>(
    out: &[[f32; C]; R],
    t0: usize,
    c0: usize,
    put: &mut impl FnMut(usize, usize, f32),
) {
    for (r, row) in out.iter().enumerate() {
        for (k, v) in row.iter().enumerate() {
            put(t0 + r, c0 + k, *v);
        }
    }
}

/// `R × C` dot products, each exactly as [`dot_avx2`] computes it: one
/// accumulator of eight lanes, `acc = acc + x · w` per block of eight elements
/// in element order (multiply, then add; never fused), then [`fold`]. Column
/// `k` is `wide[k * n..(k + 1) * n]`: int8 weights already widened to f32,
/// the values `dot_avx2` converts them to.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn tile_wide_avx2<const R: usize, const C: usize>(
    x: &[f32],
    t0: usize,
    wide: &[f32],
    n: usize,
) -> [[f32; C]; R] {
    use std::arch::x86_64::*;
    debug_assert!((t0 + R) * n <= x.len() && C * n <= wide.len());
    let xp = x.as_ptr();
    let wp = wide.as_ptr();
    let mut acc = [[_mm256_setzero_ps(); C]; R];
    let mut i = 0;
    while i < n {
        let mut wv = [_mm256_setzero_ps(); C];
        for (k, v) in wv.iter_mut().enumerate() {
            // SAFETY: column k has n elements and i + 8 <= n.
            *v = unsafe { _mm256_loadu_ps(wp.add(k * n + i)) };
        }
        for (r, a) in acc.iter_mut().enumerate() {
            // SAFETY: row t0 + r has n elements and i + 8 <= n.
            let xv = unsafe { _mm256_loadu_ps(xp.add((t0 + r) * n + i)) };
            for (s, wk) in a.iter_mut().zip(&wv) {
                *s = _mm256_add_ps(*s, _mm256_mul_ps(xv, *wk));
            }
        }
        i += LANES;
    }
    let mut out = [[0.0f32; C]; R];
    for (o, a) in out.iter_mut().zip(&acc) {
        for (v, s) in o.iter_mut().zip(a) {
            let mut lane = [0.0f32; LANES];
            // SAFETY: `lane` holds exactly 8 f32.
            unsafe { _mm256_storeu_ps(lane.as_mut_ptr(), *s) };
            *v = fold(lane);
        }
    }
    out
}

/// As [`tile_wide_avx2`], reading column `k` as int8 from
/// `q[k * n..(k + 1) * n]` and widening it in registers, as [`dot_avx2`] does.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn tile_q8_avx2<const R: usize, const C: usize>(
    x: &[f32],
    t0: usize,
    q: &[i8],
    n: usize,
) -> [[f32; C]; R] {
    use std::arch::x86_64::*;
    debug_assert!((t0 + R) * n <= x.len() && C * n <= q.len());
    let xp = x.as_ptr();
    let qp = q.as_ptr();
    let mut acc = [[_mm256_setzero_ps(); C]; R];
    let mut i = 0;
    while i < n {
        let mut wv = [_mm256_setzero_ps(); C];
        for (k, v) in wv.iter_mut().enumerate() {
            // SAFETY: column k has n elements and i + 8 <= n.
            let b = unsafe { _mm_loadl_epi64(qp.add(k * n + i) as *const __m128i) };
            *v = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(b));
        }
        for (r, a) in acc.iter_mut().enumerate() {
            // SAFETY: row t0 + r has n elements and i + 8 <= n.
            let xv = unsafe { _mm256_loadu_ps(xp.add((t0 + r) * n + i)) };
            for (s, wk) in a.iter_mut().zip(&wv) {
                *s = _mm256_add_ps(*s, _mm256_mul_ps(xv, *wk));
            }
        }
        i += LANES;
    }
    let mut out = [[0.0f32; C]; R];
    for (o, a) in out.iter_mut().zip(&acc) {
        for (v, s) in o.iter_mut().zip(a) {
            let mut lane = [0.0f32; LANES];
            // SAFETY: `lane` holds exactly 8 f32.
            unsafe { _mm256_storeu_ps(lane.as_mut_ptr(), *s) };
            *v = fold(lane);
        }
    }
    out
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

/// Bytes per block of the int8 AVX2 paths (one 256-bit register).
#[cfg(target_arch = "x86_64")]
const I8_BLOCK: usize = 32;

impl Kernel {
    /// `Σ x[i] · q[i]` over int8 values with int32 accumulation. Exact (the
    /// values are in −127..=127 and `n` is far below 2^31 / 127²), so every
    /// summation order gives the same integer; every kernel uses
    /// [`dot_i8_scalar`] here.
    #[inline]
    pub fn dot_i8(self, x: &[i8], q: &[i8]) -> i32 {
        debug_assert_eq!(x.len(), q.len());
        dot_i8_scalar(x, q)
    }

    /// Every int8 inner product of `rows` activation rows with `cols` weight
    /// columns: `out[t * cols + c] = dot_i8(x[t], w[c])`, where row `t` is
    /// `x[t * n..(t + 1) * n]` and column `c` is `w[c * n..(c + 1) * n]`.
    /// `xu` holds the same rows offset to unsigned bytes (`x + 128`, see
    /// [`offset_i8`]) and `wsum[c]` is `Σ w[c][i]`: the VNNI paths multiply
    /// `x + 128` by `w` and take `128 · wsum[c]` back off.
    ///
    /// Every value in `x` and `w` must lie in −127..=127. The integer sums are
    /// exact, so each value equals [`dot_i8_scalar`] whatever path computes
    /// it: AVX-512 VNNI (512-bit `vpdpbusd`) or AVX-VNNI (256-bit) when the
    /// CPU reports it at run time, else AVX2 `vpmaddubsw` + `vpmaddwd` (the
    /// ±127 bound keeps every pair sum inside i16), else (scalar and NEON
    /// kernels) [`dot_i8_scalar`] per value.
    #[allow(clippy::too_many_arguments)]
    pub fn dots_i8(
        self,
        x: &[i8],
        xu: &[u8],
        rows: usize,
        w: &[i8],
        wsum: &[i32],
        cols: usize,
        n: usize,
        out: &mut [i32],
    ) {
        self.dots_i8_part(x, xu, rows, w, wsum, cols, n, 0, n, out);
    }

    /// [`Kernel::dots_i8`] over the elements `start..start + len` of every
    /// row and column only: `out[t * cols + c] = dot_i8(x[t][start..start +
    /// len], w[c][start..start + len])`, where row `t` starts at `t * stride`
    /// in `x` and `xu` and column `c` at `c * stride` in `w`, and `wsum[c]` is
    /// the sum of that part of column `c`. Each value is exact, so it equals
    /// [`dot_i8_scalar`] of the two parts whatever path computes it: AVX-512
    /// VNNI when the CPU reports it and `len` is a multiple of 64 (or the CPU
    /// has no AVX-VNNI), else AVX-VNNI, else AVX2 `vpmaddubsw`, else (scalar
    /// and NEON kernels) [`dot_i8_scalar`] per value.
    #[allow(clippy::too_many_arguments)]
    pub fn dots_i8_part(
        self,
        x: &[i8],
        xu: &[u8],
        rows: usize,
        w: &[i8],
        wsum: &[i32],
        cols: usize,
        stride: usize,
        start: usize,
        len: usize,
        out: &mut [i32],
    ) {
        if rows == 0 || cols == 0 {
            return;
        }
        assert!(
            start + len <= stride
                && x.len() >= rows * stride
                && xu.len() >= rows * stride
                && w.len() >= cols * stride
                && wsum.len() >= cols
                && out.len() >= rows * cols
        );
        let (x, xu, w) = (&x[start..], &xu[start..], &w[start..]);
        #[cfg(target_arch = "x86_64")]
        if self == Kernel::Avx2 {
            let vnni512 = std::arch::is_x86_feature_detected!("avx512f")
                && std::arch::is_x86_feature_detected!("avx512vnni");
            let vnni = std::arch::is_x86_feature_detected!("avxvnni");
            if vnni512 && (len.is_multiple_of(64) || !vnni) {
                // SAFETY: AVX-512F and AVX-512 VNNI were detected; every row
                // and column part lies inside the slices (checked above).
                unsafe { dots_i8_vnni512(xu, rows, w, wsum, cols, stride, len, out) };
            } else if vnni {
                // SAFETY: AVX2 and AVX-VNNI were detected; bounds as above.
                unsafe { dots_i8_vnni(xu, rows, w, wsum, cols, stride, len, out) };
            } else {
                // SAFETY: `Kernel::Avx2` is only constructed after run-time
                // detection; bounds as above.
                unsafe { dots_i8_avx2(x, rows, w, cols, stride, len, out) };
            }
            return;
        }
        let _ = xu;
        for t in 0..rows {
            let xr = &x[t * stride..t * stride + len];
            for c in 0..cols {
                out[t * cols + c] = dot_i8_scalar(xr, &w[c * stride..c * stride + len]);
            }
        }
    }
}

/// Columns per block of the packed int8 weights ([`pack_i8`]).
pub const PACK_COLS: usize = 16;

/// Packs `cols` columns of `n` int8 weights (column `c` is `w[c * n..(c +
/// 1) * n]`; `cols` a multiple of [`PACK_COLS`], `n` a multiple of 4) for
/// [`Kernel::groups_i8`]: for each block of 16 columns and each run of four
/// inputs `4 · k..4 · k + 4`, the 16 columns' four bytes side by side, so one
/// 512-bit `vpdpbusd` updates 16 outputs.
pub fn pack_i8(w: &[i8], cols: usize, n: usize) -> Vec<i8> {
    assert!(cols.is_multiple_of(PACK_COLS) && n.is_multiple_of(4) && w.len() >= cols * n);
    let quads = n / 4;
    let mut out = vec![0i8; cols * n];
    for b in 0..cols / PACK_COLS {
        for k in 0..quads {
            for j in 0..PACK_COLS {
                let c = b * PACK_COLS + j;
                let at = ((b * quads + k) * PACK_COLS + j) * 4;
                out[at..at + 4].copy_from_slice(&w[c * n + 4 * k..c * n + 4 * k + 4]);
            }
        }
    }
    out
}

/// The per-group int8 projection of one column range, with every value
/// computed by the same operations as the reference in the model: for row `t`
/// and column `c`, with `a[g]` the exact int32 sum of group `g` (inputs
/// `g · size..(g + 1) · size`), `p[g] = (a[g] as f32) · xs[t · groups + g]`,
/// `s = p[0]`, then `s = s + p[g]` for each later group in order, and the
/// value `s · scale[c] + bias[c]`.
pub struct Groups<'a> {
    /// Offset activations (`x + 128`), `rows` rows of `n`.
    pub xu: &'a [u8],
    /// One scale per (row, group) at `t * groups + g`.
    pub xs: &'a [f32],
    pub rows: usize,
    pub n: usize,
    pub size: usize,
    /// [`pack_i8`] of the range's columns.
    pub packed: &'a [i8],
    /// `−128 · Σ w` of group `g` of the range's column `c` at
    /// `g * gstride + c` (the `x + 128` offset taken back off).
    pub goff: &'a [i32],
    pub gstride: usize,
    pub scale: &'a [f32],
    pub bias: &'a [f32],
    /// Columns in the range (a multiple of [`PACK_COLS`]).
    pub cols: usize,
}

impl Kernel {
    /// Whether [`Kernel::groups_i8`] can run here (the AVX2 kernel on a CPU
    /// with AVX-512F and AVX-512 VNNI).
    pub fn has_groups_i8(self) -> bool {
        #[cfg(target_arch = "x86_64")]
        if self == Kernel::Avx2 {
            return std::arch::is_x86_feature_detected!("avx512f")
                && std::arch::is_x86_feature_detected!("avx512vnni");
        }
        false
    }

    /// The values of [`Groups`] into `out` (`rows × cols`, row-major), with
    /// 512-bit `vpdpbusd` on the packed weights: each lane accumulates one
    /// column's exact group sum, so no horizontal sum is needed; the
    /// dequantization runs 16 columns at a time with separate multiplies and
    /// adds in the reference order. Panics unless [`Kernel::has_groups_i8`].
    pub fn groups_i8(self, g: &Groups<'_>, out: &mut [f32]) {
        assert!(self.has_groups_i8(), "no AVX-512 VNNI");
        let groups = g.n / g.size;
        assert!(
            g.size.is_multiple_of(4)
                && g.n.is_multiple_of(g.size)
                && g.cols.is_multiple_of(PACK_COLS)
                && g.xu.len() >= g.rows * g.n
                && g.xs.len() >= g.rows * groups
                && g.packed.len() >= g.cols * g.n
                && g.goff.len() >= (groups - 1) * g.gstride + g.cols
                && g.scale.len() >= g.cols
                && g.bias.len() >= g.cols
                && out.len() >= g.rows * g.cols
        );
        #[cfg(target_arch = "x86_64")]
        // SAFETY: AVX-512F and AVX-512 VNNI were detected; bounds checked.
        unsafe {
            groups_vnni512(g, out)
        };
        #[cfg(not(target_arch = "x86_64"))]
        let _ = out;
    }
}

/// [`Kernel::groups_i8`]: tiles of up to 4 rows × 2 blocks of 16 columns.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avx512f,avx512vnni")]
unsafe fn groups_vnni512(g: &Groups<'_>, out: &mut [f32]) {
    let blocks = g.cols / PACK_COLS;
    let mut b = 0;
    while b < blocks {
        let take = (blocks - b).min(2);
        let mut t = 0;
        while t < g.rows {
            let rows = (g.rows - t).min(4);
            // SAFETY: rows t..t + rows and blocks b..b + take are in bounds.
            unsafe {
                match (rows, take) {
                    (4, 2) => group_tile_512::<4, 2>(g, t, b, out),
                    (3, 2) => group_tile_512::<3, 2>(g, t, b, out),
                    (2, 2) => group_tile_512::<2, 2>(g, t, b, out),
                    (1, 2) => group_tile_512::<1, 2>(g, t, b, out),
                    (4, _) => group_tile_512::<4, 1>(g, t, b, out),
                    (3, _) => group_tile_512::<3, 1>(g, t, b, out),
                    (2, _) => group_tile_512::<2, 1>(g, t, b, out),
                    _ => group_tile_512::<1, 1>(g, t, b, out),
                }
            }
            t += rows;
        }
        b += take;
    }
}

/// Rows `t0..t0 + R`, column blocks `b0..b0 + B` of [`groups_vnni512`].
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avx512f,avx512vnni")]
#[inline]
unsafe fn group_tile_512<const R: usize, const B: usize>(
    g: &Groups<'_>,
    t0: usize,
    b0: usize,
    out: &mut [f32],
) {
    use std::arch::x86_64::*;
    let (n, size) = (g.n, g.size);
    let groups = n / size;
    let quads = n / 4;
    let xp = g.xu.as_ptr();
    let wp = g.packed.as_ptr();
    let mut f = [[_mm512_setzero_ps(); B]; R];
    for k in 0..groups {
        // Each sum starts at −128 · Σ w of its group, so it ends exact.
        let mut off = [_mm512_setzero_si512(); B];
        for (j, o) in off.iter_mut().enumerate() {
            let c = (b0 + j) * PACK_COLS;
            // SAFETY: 16 offsets of group k from column c are inside `goff`.
            *o = unsafe {
                _mm512_loadu_si512(g.goff.as_ptr().add(k * g.gstride + c) as *const __m512i)
            };
        }
        let mut a = [off; R];
        for q in k * size / 4..(k + 1) * size / 4 {
            let mut wv = [_mm512_setzero_si512(); B];
            for (j, v) in wv.iter_mut().enumerate() {
                // SAFETY: block b0 + j, quad q lies inside `packed`.
                *v = unsafe {
                    _mm512_loadu_si512(
                        wp.add(((b0 + j) * quads + q) * PACK_COLS * 4) as *const __m512i
                    )
                };
            }
            for (r, ar) in a.iter_mut().enumerate() {
                // SAFETY: row t0 + r has n bytes and 4q + 4 <= n.
                let four =
                    unsafe { std::ptr::read_unaligned(xp.add((t0 + r) * n + 4 * q) as *const i32) };
                let xb = _mm512_set1_epi32(four);
                for (s, w) in ar.iter_mut().zip(&wv) {
                    *s = _mm512_dpbusd_epi32(*s, xb, *w);
                }
            }
        }
        for (r, (ar, fr)) in a.iter().zip(f.iter_mut()).enumerate() {
            let rs = _mm512_set1_ps(g.xs[(t0 + r) * groups + k]);
            for (s, acc) in ar.iter().zip(fr.iter_mut()) {
                let p = _mm512_mul_ps(_mm512_cvtepi32_ps(*s), rs);
                *acc = if k == 0 { p } else { _mm512_add_ps(*acc, p) };
            }
        }
    }
    for (r, fr) in f.iter().enumerate() {
        for (j, acc) in fr.iter().enumerate() {
            let c = (b0 + j) * PACK_COLS;
            // SAFETY: columns c..c + 16 are inside `scale`, `bias` and row
            // t0 + r of `out`.
            unsafe {
                let cs = _mm512_loadu_ps(g.scale.as_ptr().add(c));
                let bs = _mm512_loadu_ps(g.bias.as_ptr().add(c));
                let v = _mm512_add_ps(_mm512_mul_ps(*acc, cs), bs);
                _mm512_storeu_ps(out.as_mut_ptr().add((t0 + r) * g.cols + c), v);
            }
        }
    }
}

/// The int8 reference: `Σ x[i] · q[i]` in i32, element order.
pub fn dot_i8_scalar(x: &[i8], q: &[i8]) -> i32 {
    let mut s = 0i32;
    for (a, b) in x.iter().zip(q) {
        s = s + (*a as i32) * (*b as i32);
    }
    s
}

/// `x + 128` per value as an unsigned byte (the `xu` of [`Kernel::dots_i8`]).
pub fn offset_i8(x: &[i8], xu: &mut [u8]) {
    for (u, v) in xu.iter_mut().zip(x) {
        *u = (*v as u8) ^ 0x80;
    }
}

/// Rows per tile of the many-rows int8 paths.
#[cfg(target_arch = "x86_64")]
const ROWS_I8: usize = 4;

/// [`Kernel::dots_i8`] with AVX-VNNI: `vpdpbusd` multiplies unsigned by signed
/// bytes, so the activations go in as `x + 128` (1..=255) and `128 · wsum[c]`
/// comes off each sum.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avxvnni")]
#[allow(clippy::too_many_arguments)]
unsafe fn dots_i8_vnni(
    xu: &[u8],
    rows: usize,
    w: &[i8],
    wsum: &[i32],
    cols: usize,
    stride: usize,
    len: usize,
    out: &mut [i32],
) {
    {
        // SAFETY (all calls): rows of `xu` and columns of `w` hold n values
        // each, `out` holds rows × cols.
        unsafe {
            match rows {
                0 => {}
                1 => sweep_i8_vnni::<1, 8>(xu, 0, w, cols, stride, len, out, cols),
                2 => sweep_i8_vnni::<2, 4>(xu, 0, w, cols, stride, len, out, cols),
                3 => sweep_i8_vnni::<3, 2>(xu, 0, w, cols, stride, len, out, cols),
                _ => {
                    // Columns in pairs (kept in L1), every row against each pair.
                    let mut c = 0;
                    while c < cols {
                        let width = (cols - c).min(2);
                        let wc = &w[c * stride..];
                        let oc = &mut out[c..];
                        let mut t = 0;
                        while t < rows {
                            let take = (rows - t).min(ROWS_I8);
                            match (take, width) {
                                (4, 2) => {
                                    sweep_i8_vnni::<4, 2>(xu, t, wc, 2, stride, len, oc, cols)
                                }
                                (3, 2) => {
                                    sweep_i8_vnni::<3, 2>(xu, t, wc, 2, stride, len, oc, cols)
                                }
                                (2, 2) => {
                                    sweep_i8_vnni::<2, 2>(xu, t, wc, 2, stride, len, oc, cols)
                                }
                                (1, 2) => {
                                    sweep_i8_vnni::<1, 2>(xu, t, wc, 2, stride, len, oc, cols)
                                }
                                (4, _) => {
                                    sweep_i8_vnni::<4, 1>(xu, t, wc, 1, stride, len, oc, cols)
                                }
                                (3, _) => {
                                    sweep_i8_vnni::<3, 1>(xu, t, wc, 1, stride, len, oc, cols)
                                }
                                (2, _) => {
                                    sweep_i8_vnni::<2, 1>(xu, t, wc, 1, stride, len, oc, cols)
                                }
                                _ => sweep_i8_vnni::<1, 1>(xu, t, wc, 1, stride, len, oc, cols),
                            }
                            t += take;
                        }
                        c += width;
                    }
                }
            }
        }
    }
    for t in 0..rows {
        for (o, s) in out[t * cols..(t + 1) * cols].iter_mut().zip(wsum) {
            *o = *o - 128 * *s;
        }
    }
}

/// [`Kernel::dots_i8`] with AVX-512 VNNI: as [`dots_i8_vnni`] with 64-byte
/// blocks; tiles of up to 4 rows × 4 columns (16 accumulators of the 32
/// registers).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avx512f,avx512vnni")]
#[allow(clippy::too_many_arguments)]
unsafe fn dots_i8_vnni512(
    xu: &[u8],
    rows: usize,
    w: &[i8],
    wsum: &[i32],
    cols: usize,
    stride: usize,
    len: usize,
    out: &mut [i32],
) {
    // SAFETY (all calls): rows of `xu` and columns of `w` hold n values each,
    // `out` holds rows × cols.
    unsafe {
        match rows {
            0 => {}
            1 => sweep_i8_512::<1, 8>(xu, 0, w, cols, stride, len, out, cols),
            2 => sweep_i8_512::<2, 8>(xu, 0, w, cols, stride, len, out, cols),
            3 => sweep_i8_512::<3, 4>(xu, 0, w, cols, stride, len, out, cols),
            _ => {
                // Columns four at a time (kept in L1), every row against them.
                let mut c = 0;
                while c < cols {
                    let width = (cols - c).min(4);
                    let wc = &w[c * stride..];
                    let oc = &mut out[c..];
                    let mut t = 0;
                    while t < rows {
                        let take = (rows - t).min(ROWS_I8);
                        match take {
                            4 => sweep_i8_512::<4, 4>(xu, t, wc, width, stride, len, oc, cols),
                            3 => sweep_i8_512::<3, 4>(xu, t, wc, width, stride, len, oc, cols),
                            2 => sweep_i8_512::<2, 4>(xu, t, wc, width, stride, len, oc, cols),
                            _ => sweep_i8_512::<1, 4>(xu, t, wc, width, stride, len, oc, cols),
                        }
                        t += take;
                    }
                    c += width;
                }
            }
        }
    }
    for t in 0..rows {
        for (o, s) in out[t * cols..(t + 1) * cols].iter_mut().zip(wsum) {
            *o = *o - 128 * *s;
        }
    }
}

/// As [`sweep_i8_vnni`] with [`tile_i8_512`].
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avx512f,avx512vnni")]
#[allow(clippy::too_many_arguments)]
unsafe fn sweep_i8_512<const R: usize, const C: usize>(
    x: &[u8],
    t0: usize,
    q: &[i8],
    cols: usize,
    stride: usize,
    len: usize,
    out: &mut [i32],
    out_stride: usize,
) {
    let mut c = 0;
    while c + C <= cols {
        // SAFETY: rows t0..t0 + R and columns c..c + C are in bounds.
        let v = unsafe { tile_i8_512::<R, C>(x, t0, &q[c * stride..], stride, len) };
        put_tile(&v, t0, c, out, out_stride);
        c += C;
    }
    while c < cols {
        // SAFETY: as above, one column.
        let v = unsafe { tile_i8_512::<R, 1>(x, t0, &q[c * stride..], stride, len) };
        put_tile(&v, t0, c, out, out_stride);
        c += 1;
    }
}

/// As [`tile_i8_vnni`] with 512-bit `vpdpbusd` on blocks of 64 bytes; each
/// accumulator's two 256-bit halves are added (exact) before [`sums`].
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avx512f,avx512vnni")]
#[inline]
unsafe fn tile_i8_512<const R: usize, const C: usize>(
    x: &[u8],
    t0: usize,
    q: &[i8],
    stride: usize,
    len: usize,
) -> [[i32; C]; R] {
    use std::arch::x86_64::*;
    debug_assert!((t0 + R - 1) * stride + len <= x.len() && (C - 1) * stride + len <= q.len());
    let xp = x.as_ptr();
    let qp = q.as_ptr();
    let blocks = len / 64 * 64;
    let mut acc = [[_mm512_setzero_si512(); C]; R];
    let mut i = 0;
    while i < blocks {
        let mut wv = [_mm512_setzero_si512(); C];
        for (k, v) in wv.iter_mut().enumerate() {
            // SAFETY: column k has n bytes and i + 64 <= n.
            *v = unsafe { _mm512_loadu_si512(qp.add(k * stride + i) as *const __m512i) };
        }
        for (r, a) in acc.iter_mut().enumerate() {
            // SAFETY: row t0 + r has n bytes and i + 64 <= n.
            let xv = unsafe { _mm512_loadu_si512(xp.add((t0 + r) * stride + i) as *const __m512i) };
            for (s, wk) in a.iter_mut().zip(&wv) {
                *s = _mm512_dpbusd_epi32(*s, xv, *wk);
            }
        }
        i += 64;
    }
    let halves: [[__m256i; C]; R] = std::array::from_fn(|r| {
        std::array::from_fn(|k| {
            let a = acc[r][k];
            _mm256_add_epi32(_mm512_castsi512_si256(a), _mm512_extracti64x4_epi64::<1>(a))
        })
    });
    let mut v = sums(&halves);
    if blocks < len {
        for (r, o) in v.iter_mut().enumerate() {
            for (k, s) in o.iter_mut().enumerate() {
                for j in blocks..len {
                    *s = *s + (x[(t0 + r) * stride + j] as i32) * (q[k * stride + j] as i32);
                }
            }
        }
    }
    v
}

/// [`Kernel::dots_i8`] on AVX2 without VNNI: `vpmaddubsw(|x|, sign(w, x))`
/// gives `x · w` pair sums in i16 (at most 2 · 127² = 32258), `vpmaddwd`
/// widens them to i32.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn dots_i8_avx2(
    x: &[i8],
    rows: usize,
    w: &[i8],
    cols: usize,
    stride: usize,
    len: usize,
    out: &mut [i32],
) {
    let mut t = 0;
    while t < rows {
        let take = (rows - t).min(ROWS_I8);
        // SAFETY: rows of `x` and columns of `w` hold n values each, `out`
        // holds rows × cols.
        unsafe {
            match take {
                4 => sweep_i8_avx2::<4, 2>(x, t, w, cols, stride, len, out, cols),
                3 => sweep_i8_avx2::<3, 2>(x, t, w, cols, stride, len, out, cols),
                2 => sweep_i8_avx2::<2, 2>(x, t, w, cols, stride, len, out, cols),
                _ => sweep_i8_avx2::<1, 2>(x, t, w, cols, stride, len, out, cols),
            }
        }
        t += take;
    }
}

/// Rows `t0..t0 + R` of the offset bytes `x` against the first `cols`
/// columns of `q`, `C` at a time, then the leftover columns one at a time,
/// with [`tile_i8_vnni`]; the sum of row `t`, column `c` goes to
/// `out[t * out_stride + c]`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avxvnni")]
#[allow(clippy::too_many_arguments)]
unsafe fn sweep_i8_vnni<const R: usize, const C: usize>(
    x: &[u8],
    t0: usize,
    q: &[i8],
    cols: usize,
    stride: usize,
    len: usize,
    out: &mut [i32],
    out_stride: usize,
) {
    let mut c = 0;
    while c + C <= cols {
        // SAFETY: rows t0..t0 + R and columns c..c + C are in bounds.
        let v = unsafe { tile_i8_vnni::<R, C>(x, t0, &q[c * stride..], stride, len) };
        put_tile(&v, t0, c, out, out_stride);
        c += C;
    }
    while c < cols {
        // SAFETY: as above, one column.
        let v = unsafe { tile_i8_vnni::<R, 1>(x, t0, &q[c * stride..], stride, len) };
        put_tile(&v, t0, c, out, out_stride);
        c += 1;
    }
}

/// As [`sweep_i8_vnni`] on the raw i8 rows `x`, with [`tile_i8_avx2`].
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(clippy::too_many_arguments)]
unsafe fn sweep_i8_avx2<const R: usize, const C: usize>(
    x: &[i8],
    t0: usize,
    q: &[i8],
    cols: usize,
    stride: usize,
    len: usize,
    out: &mut [i32],
    out_stride: usize,
) {
    let mut c = 0;
    while c + C <= cols {
        // SAFETY: rows t0..t0 + R and columns c..c + C are in bounds.
        let v = unsafe { tile_i8_avx2::<R, C>(x, t0, &q[c * stride..], stride, len) };
        put_tile(&v, t0, c, out, out_stride);
        c += C;
    }
    while c < cols {
        // SAFETY: as above, one column.
        let v = unsafe { tile_i8_avx2::<R, 1>(x, t0, &q[c * stride..], stride, len) };
        put_tile(&v, t0, c, out, out_stride);
        c += 1;
    }
}

#[inline(always)]
fn put_tile<const R: usize, const C: usize>(
    v: &[[i32; C]; R],
    t0: usize,
    c0: usize,
    out: &mut [i32],
    out_stride: usize,
) {
    for (r, row) in v.iter().enumerate() {
        out[(t0 + r) * out_stride + c0..(t0 + r) * out_stride + c0 + C].copy_from_slice(row);
    }
}

/// `R × C` sums `Σ (x + 128) · w` with `vpdpbusd`: row bytes are the offset
/// activations, column `k` is `q[k * n..(k + 1) * n]`. Blocks of 32 bytes go
/// through SIMD, the rest (fewer than 32) through scalar code; integer sums
/// are exact, so the split and the lane order do not matter.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avxvnni")]
#[inline]
unsafe fn tile_i8_vnni<const R: usize, const C: usize>(
    x: &[u8],
    t0: usize,
    q: &[i8],
    stride: usize,
    len: usize,
) -> [[i32; C]; R] {
    use std::arch::x86_64::*;
    debug_assert!((t0 + R - 1) * stride + len <= x.len() && (C - 1) * stride + len <= q.len());
    let xp = x.as_ptr();
    let qp = q.as_ptr();
    let blocks = len / I8_BLOCK * I8_BLOCK;
    let mut acc = [[_mm256_setzero_si256(); C]; R];
    let mut i = 0;
    while i < blocks {
        let mut wv = [_mm256_setzero_si256(); C];
        for (k, v) in wv.iter_mut().enumerate() {
            // SAFETY: column k has n bytes and i + 32 <= n.
            *v = unsafe { _mm256_loadu_si256(qp.add(k * stride + i) as *const __m256i) };
        }
        for (r, a) in acc.iter_mut().enumerate() {
            // SAFETY: row t0 + r has n bytes and i + 32 <= n.
            let xv = unsafe { _mm256_loadu_si256(xp.add((t0 + r) * stride + i) as *const __m256i) };
            for (s, wk) in a.iter_mut().zip(&wv) {
                *s = _mm256_dpbusd_avx_epi32(*s, xv, *wk);
            }
        }
        i += I8_BLOCK;
    }
    let mut v = sums(&acc);
    if blocks < len {
        for (r, o) in v.iter_mut().enumerate() {
            for (k, s) in o.iter_mut().enumerate() {
                for j in blocks..len {
                    *s = *s + (x[(t0 + r) * stride + j] as i32) * (q[k * stride + j] as i32);
                }
            }
        }
    }
    v
}

/// `R × C` sums `Σ x · w` with `vpmaddubsw(|x|, sign(w, x))` (pair sums of at
/// most 2 · 127² in i16) and `vpmaddwd` by ones (to i32); the tail as in
/// [`tile_i8_vnni`].
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn tile_i8_avx2<const R: usize, const C: usize>(
    x: &[i8],
    t0: usize,
    q: &[i8],
    stride: usize,
    len: usize,
) -> [[i32; C]; R] {
    use std::arch::x86_64::*;
    debug_assert!((t0 + R - 1) * stride + len <= x.len() && (C - 1) * stride + len <= q.len());
    let xp = x.as_ptr();
    let qp = q.as_ptr();
    let blocks = len / I8_BLOCK * I8_BLOCK;
    let ones = _mm256_set1_epi16(1);
    let mut acc = [[_mm256_setzero_si256(); C]; R];
    let mut i = 0;
    while i < blocks {
        let mut wv = [_mm256_setzero_si256(); C];
        for (k, v) in wv.iter_mut().enumerate() {
            // SAFETY: column k has n bytes and i + 32 <= n.
            *v = unsafe { _mm256_loadu_si256(qp.add(k * stride + i) as *const __m256i) };
        }
        for (r, a) in acc.iter_mut().enumerate() {
            // SAFETY: row t0 + r has n bytes and i + 32 <= n.
            let xv = unsafe { _mm256_loadu_si256(xp.add((t0 + r) * stride + i) as *const __m256i) };
            let ax = _mm256_abs_epi8(xv);
            for (s, wk) in a.iter_mut().zip(&wv) {
                let pairs = _mm256_maddubs_epi16(ax, _mm256_sign_epi8(*wk, xv));
                *s = _mm256_add_epi32(*s, _mm256_madd_epi16(pairs, ones));
            }
        }
        i += I8_BLOCK;
    }
    let mut v = sums(&acc);
    if blocks < len {
        for (r, o) in v.iter_mut().enumerate() {
            for (k, s) in o.iter_mut().enumerate() {
                for j in blocks..len {
                    *s = *s + (x[(t0 + r) * stride + j] as i32) * (q[k * stride + j] as i32);
                }
            }
        }
    }
    v
}

/// The lane sums of every accumulator (exact). Eight accumulators at a time
/// are reduced together (three rounds of pairwise adds and one cross-half
/// add); the rest one by one.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn sums<const R: usize, const C: usize>(
    acc: &[[std::arch::x86_64::__m256i; C]; R],
) -> [[i32; C]; R] {
    use std::arch::x86_64::*;
    let mut out = [[0i32; C]; R];
    let flat: [__m256i; 32] = std::array::from_fn(|i| {
        if i < R * C {
            acc[i / C][i % C]
        } else {
            _mm256_setzero_si256()
        }
    });
    let mut vals = [0i32; 32];
    let mut done = 0;
    while done + 8 <= R * C {
        let a = &flat[done..done + 8];
        let h01 = _mm256_hadd_epi32(a[0], a[1]);
        let h23 = _mm256_hadd_epi32(a[2], a[3]);
        let h45 = _mm256_hadd_epi32(a[4], a[5]);
        let h67 = _mm256_hadd_epi32(a[6], a[7]);
        let h0123 = _mm256_hadd_epi32(h01, h23);
        let h4567 = _mm256_hadd_epi32(h45, h67);
        // Low halves hold lanes 0..4 of accumulators 0..8, high halves lanes 4..8.
        let lo = _mm256_permute2x128_si256::<0x20>(h0123, h4567);
        let hi = _mm256_permute2x128_si256::<0x31>(h0123, h4567);
        let s = _mm256_add_epi32(lo, hi);
        // SAFETY: `vals[done..done + 8]` holds 8 i32.
        unsafe { _mm256_storeu_si256(vals.as_mut_ptr().add(done) as *mut __m256i, s) };
        done += 8;
    }
    while done < R * C {
        vals[done] = hsum_i32(flat[done]);
        done += 1;
    }
    for (i, o) in out.iter_mut().flatten().enumerate() {
        *o = vals[i];
    }
    out
}

/// The sum of eight i32 lanes (exact).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn hsum_i32(s: std::arch::x86_64::__m256i) -> i32 {
    use std::arch::x86_64::*;
    let mut lane = [0i32; LANES];
    // SAFETY: `lane` holds exactly 8 i32.
    unsafe { _mm256_storeu_si256(lane.as_mut_ptr() as *mut __m256i, s) };
    lane.iter().fold(0i32, |m, l| m + *l)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both AVX2 int8 paths (VNNI when present, and the `vpmaddubsw` one that
    /// CPUs without VNNI take) equal the scalar integer reference.
    #[cfg(target_arch = "x86_64")]
    #[test]
    fn int8_avx2_paths_match_scalar() {
        if !std::arch::is_x86_feature_detected!("avx2") {
            return;
        }
        let mut seed = 0x9e37_79b9u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            ((seed % 255) as i32 - 127) as i8
        };
        for n in [8usize, 40, 72, 512, 2048] {
            for rows in [1usize, 2, 3, 4, 5, 6, 7, 13] {
                let cols = 11;
                let x: Vec<i8> = (0..rows * n).map(|_| next()).collect();
                let w: Vec<i8> = (0..cols * n).map(|_| next()).collect();
                let wsum: Vec<i32> = w
                    .chunks_exact(n)
                    .map(|c| c.iter().map(|v| *v as i32).sum())
                    .collect();
                let mut xu = vec![0u8; x.len()];
                offset_i8(&x, &mut xu);
                let mut want = vec![0i32; rows * cols];
                for t in 0..rows {
                    for c in 0..cols {
                        want[t * cols + c] =
                            dot_i8_scalar(&x[t * n..(t + 1) * n], &w[c * n..(c + 1) * n]);
                    }
                }
                let mut got = vec![i32::MIN; rows * cols];
                // SAFETY: AVX2 detected above; lengths match.
                unsafe { dots_i8_avx2(&x, rows, &w, cols, n, n, &mut got) };
                assert_eq!(got, want, "maddubs n={n} rows={rows}");
                if std::arch::is_x86_feature_detected!("avxvnni") {
                    let mut got = vec![i32::MIN; rows * cols];
                    // SAFETY: AVX2 and AVX-VNNI detected; lengths match.
                    unsafe { dots_i8_vnni(&xu, rows, &w, &wsum, cols, n, n, &mut got) };
                    assert_eq!(got, want, "vnni n={n} rows={rows}");
                }
                if std::arch::is_x86_feature_detected!("avx512f")
                    && std::arch::is_x86_feature_detected!("avx512vnni")
                {
                    let mut got = vec![i32::MIN; rows * cols];
                    // SAFETY: AVX-512F and AVX-512 VNNI detected; lengths match.
                    unsafe { dots_i8_vnni512(&xu, rows, &w, &wsum, cols, n, n, &mut got) };
                    assert_eq!(got, want, "vnni512 n={n} rows={rows}");
                }
            }
        }
    }

    /// Every AVX2 int8 path on parts of rows (`stride` apart, `len` values
    /// from `start`) equals the scalar integer reference.
    #[cfg(target_arch = "x86_64")]
    #[test]
    fn int8_avx2_paths_match_scalar_on_parts() {
        if !std::arch::is_x86_feature_detected!("avx2") {
            return;
        }
        let mut seed = 0x51ed_270bu32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            ((seed % 255) as i32 - 127) as i8
        };
        for (stride, len) in [(512usize, 32usize), (512, 64), (2048, 128), (200, 40)] {
            for rows in [1usize, 2, 3, 4, 5, 9] {
                let cols = 9;
                let x: Vec<i8> = (0..rows * stride).map(|_| next()).collect();
                let w: Vec<i8> = (0..cols * stride).map(|_| next()).collect();
                let mut xu = vec![0u8; x.len()];
                offset_i8(&x, &mut xu);
                let mut start = 0;
                while start + len <= stride {
                    let part = |v: &[i8], i: usize| -> Vec<i8> {
                        v[i * stride + start..i * stride + start + len].to_vec()
                    };
                    let wsum: Vec<i32> = (0..cols)
                        .map(|c| part(&w, c).iter().map(|v| *v as i32).sum())
                        .collect();
                    let mut want = vec![0i32; rows * cols];
                    for t in 0..rows {
                        for c in 0..cols {
                            want[t * cols + c] = dot_i8_scalar(&part(&x, t), &part(&w, c));
                        }
                    }
                    let (xs, xus, ws) = (&x[start..], &xu[start..], &w[start..]);
                    let mut got = vec![i32::MIN; rows * cols];
                    // SAFETY: AVX2 detected above; every part is in bounds.
                    unsafe { dots_i8_avx2(xs, rows, ws, cols, stride, len, &mut got) };
                    assert_eq!(
                        got, want,
                        "maddubs stride={stride} start={start} rows={rows}"
                    );
                    if std::arch::is_x86_feature_detected!("avxvnni") {
                        let mut got = vec![i32::MIN; rows * cols];
                        // SAFETY: AVX2 and AVX-VNNI detected; parts in bounds.
                        unsafe { dots_i8_vnni(xus, rows, ws, &wsum, cols, stride, len, &mut got) };
                        assert_eq!(got, want, "vnni stride={stride} start={start} rows={rows}");
                    }
                    if std::arch::is_x86_feature_detected!("avx512f")
                        && std::arch::is_x86_feature_detected!("avx512vnni")
                    {
                        let mut got = vec![i32::MIN; rows * cols];
                        // SAFETY: AVX-512F and AVX-512 VNNI detected; parts in bounds.
                        unsafe {
                            dots_i8_vnni512(xus, rows, ws, &wsum, cols, stride, len, &mut got)
                        };
                        assert_eq!(
                            got, want,
                            "vnni512 stride={stride} start={start} rows={rows}"
                        );
                    }
                    start += len;
                }
            }
        }
    }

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
