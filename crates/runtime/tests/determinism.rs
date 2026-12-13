//! The same calls give bit-identical scores whatever the thread count, kernel
//! (scalar reference or the run-time selected SIMD path) and cache state (warm
//! shared prefix or cold prefill, remembered or freshly computed scores), and
//! on repeated calls, for both activation modes (int8, the default, and f32);
//! the tiled inner products equal one-at-a-time ones bit for bit, and the
//! int8 ones equal the scalar integer reference.

mod support;

use fluentim_runtime::{
    Activations, Family, Kernel, KernelChoice, Runtime, SCORE_MEMO_PROMPTS, Scored, prompt,
    quantize_row,
};

fn scores(s: Scored) -> Vec<f32> {
    match s {
        Scored::Scores(v) => v,
        other => panic!("expected scores, got {other:?}"),
    }
}

/// A fixed sequence of calls as typing makes them: growing readings that share
/// prefixes, a context change, and the homophone family in between.
fn calls() -> Vec<(Family, String, Vec<String>)> {
    let c = |f, p: String, cs: &[&str]| (f, p, support::strings(cs));
    vec![
        c(
            Family::Context,
            prompt("きょうは", "今日の予定"),
            &["今日は", "京は", "教派"],
        ),
        c(
            Family::Context,
            prompt("きょうはいいてんき", "今日の予定"),
            &["今日はいい天気", "今日は良い天気", "京はいい天気"],
        ),
        c(
            Family::Homophone,
            prompt("きしゃ", ""),
            &["記者", "汽車", "帰社", "貴社"],
        ),
        c(
            Family::Context,
            prompt("きょうはいいてんきですね", "今日の予定"),
            &["今日はいい天気ですね", "今日は良い天気ですね"],
        ),
        c(
            Family::Context,
            prompt("かいぎ", "明日の"),
            &["会議", "懐疑", "回議", ""],
        ),
        c(Family::Homophone, prompt("きしゃ", ""), &["記者", "汽車"]),
        c(
            Family::Context,
            prompt("きょうは", "今日の予定"),
            &["今日は", "京は", "教派"],
        ),
    ]
}

/// Runs the calls in order, letting the cache warm up.
fn warm(rt: &mut Runtime) -> Vec<u32> {
    calls()
        .iter()
        .flat_map(|(f, p, cs)| support::bits(&scores(rt.score(*f, p, cs))))
        .collect()
}

/// Runs each call after `clear_cache`: a cold prefill every time.
fn cold(rt: &mut Runtime) -> Vec<u32> {
    calls()
        .iter()
        .flat_map(|(f, p, cs)| {
            rt.clear_cache();
            support::bits(&scores(rt.score(*f, p, cs)))
        })
        .collect()
}

fn check(size: &str) {
    let int8 = check_with(size, Activations::Int8);
    let f32 = check_with(size, Activations::F32);
    assert_ne!(int8, f32, "{size}: int8 activations change the scores");
}

fn check_with(size: &str, activations: Activations) -> Vec<u32> {
    let load = |threads, kernel| support::load_with(size, threads, kernel, activations);
    let size = &format!("{size} {}", activations.label());
    let mut reference = load(1, KernelChoice::Scalar);
    assert_eq!(reference.kernel(), Kernel::Scalar);
    let want = warm(&mut reference);
    assert_eq!(want.len(), 21);
    assert!(
        want.iter().all(|b| f32::from_bits(*b).is_finite()),
        "{size}: finite scores"
    );
    assert_eq!(
        warm(&mut reference),
        want,
        "{size}: repeated calls on a warm cache"
    );
    assert_eq!(
        cold(&mut reference),
        want,
        "{size}: cold prefill vs warm prefix (scalar)"
    );

    let mut scalar8 = load(8, KernelChoice::Scalar);
    assert_eq!(warm(&mut scalar8), want, "{size}: threads 1 vs 8 (scalar)");

    for threads in [1, 8] {
        let mut auto = load(threads, KernelChoice::Auto);
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            assert_eq!(auto.kernel(), Kernel::Avx2);
        }
        let label = auto.kernel().label();
        assert_eq!(
            warm(&mut auto),
            want,
            "{size}: {label} threads {threads} vs scalar threads 1 (warm)"
        );
        assert_eq!(
            cold(&mut auto),
            want,
            "{size}: {label} threads {threads} vs scalar threads 1 (cold)"
        );
    }
    want
}

#[test]
fn xsmall_bits_are_fixed() {
    check("xsmall");
}

#[test]
fn small_bits_are_fixed() {
    check("small");
}

#[test]
fn families_keep_their_own_slots() {
    // Homophone prompts in between must not evict the context family's prefix;
    // the scores are the same either way, so this checks only that interleaving
    // families gives the cold results.
    let mut rt = support::load("xsmall", 8, KernelChoice::Auto);
    let ctx = prompt("きょうはいいてんき", "今日の予定");
    let cands = support::strings(&["今日はいい天気", "京はいい天気"]);
    rt.clear_cache();
    let cold = scores(rt.score(Family::Context, &ctx, &cands));
    for reading in ["きしゃ", "かいぎ", "こうえん", "はし"] {
        let _ = rt.score(
            Family::Homophone,
            &prompt(reading, ""),
            &support::strings(&["記者"]),
        );
    }
    assert_eq!(
        support::bits(&scores(rt.score(Family::Context, &ctx, &cands))),
        support::bits(&cold)
    );
    assert_eq!(rt.score(Family::Context, &ctx, &[]), Scored::Scores(vec![]));
}

/// Pseudo-random activations of varied magnitude and int8 weights.
fn data(len: usize, seed: u32) -> (Vec<f32>, Vec<i8>) {
    let mut s = seed | 1;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        s
    };
    let x = (0..len)
        .map(|_| (next() as i32 as f32) * 1e-9 * (1 + next() % 1000) as f32)
        .collect();
    let w = (0..len).map(|_| next() as i8).collect();
    (x, w)
}

/// `Kernel::dots` on every kernel equals the scalar reference `dot` of each
/// (row, column) pair, bit for bit: every tile shape and remainder (rows 1 to
/// 13 cover the in-register and the widened-weight paths, columns cover the
/// tile widths and their leftovers), widths from one lane block to one larger
/// than a widened group, and a column range starting past column 0.
#[test]
fn tiled_inner_products_match_the_reference() {
    let auto = Kernel::detect();
    for n in [8usize, 64, 512, 2048, 40_000] {
        for rows in 1..=13usize {
            for cols in [1usize, 2, 3, 5, 8, 9, 17] {
                if n * rows * cols > 4_000_000 {
                    continue;
                }
                let (x, _) = data(rows * n, (n * 31 + rows * 7 + cols) as u32);
                let (_, w) = data((cols + 1) * n, (n * 17 + rows + cols * 5) as u32);
                // Columns 1..=cols of `w`.
                let w = &w[n..];
                let mut want = vec![0u32; rows * cols];
                for t in 0..rows {
                    for c in 0..cols {
                        want[t * cols + c] = Kernel::Scalar
                            .dot(&x[t * n..(t + 1) * n], &w[c * n..(c + 1) * n])
                            .to_bits();
                    }
                }
                for k in [Kernel::Scalar, auto] {
                    let mut got = vec![u32::MAX; rows * cols];
                    let mut seen = 0;
                    k.dots(&x, rows, w, cols, n, &mut |t, c, v| {
                        got[t * cols + c] = v.to_bits();
                        seen += 1;
                    });
                    assert_eq!(
                        seen,
                        rows * cols,
                        "{} n={n} rows={rows} cols={cols}",
                        k.label()
                    );
                    assert_eq!(got, want, "{} n={n} rows={rows} cols={cols}", k.label());
                }
            }
        }
    }
}

/// Remembered scores equal freshly computed ones: a call whose candidates are
/// partly remembered (from an earlier call with the same prompt), wholly
/// remembered, or remembered under a prompt the memo has since evicted gives
/// the bits of a cold call with nothing remembered; and the other family's
/// identical prompt does not share them.
#[test]
fn remembered_scores_equal_fresh_ones() {
    let mut rt = support::load("xsmall", 8, KernelChoice::Auto);
    let p = prompt("きょうはいいてんき", "今日の予定");
    let first = support::strings(&["今日はいい天気", "京はいい天気"]);
    let later = support::strings(&["京はいい天気", "今日は良い天気", "今日はいい天気", "教派"]);
    let cold = |rt: &mut Runtime, f: Family, cs: &[String]| -> Vec<u32> {
        rt.clear_cache();
        support::bits(&scores(rt.score(f, &p, cs)))
    };
    let want_later = cold(&mut rt, Family::Context, &later);
    let want_homophone = cold(&mut rt, Family::Homophone, &later);

    rt.clear_cache();
    let _ = rt.score(Family::Context, &p, &first);
    // Two of four remembered, then all four.
    for _ in 0..2 {
        assert_eq!(
            support::bits(&scores(rt.score(Family::Context, &p, &later))),
            want_later
        );
    }
    // Same prompt text, other family: its own scores (here the same model
    // arithmetic, so the same bits), computed rather than shared.
    assert_eq!(
        support::bits(&scores(rt.score(Family::Homophone, &p, &later))),
        want_homophone
    );
    // Push the prompt out of the memo, then score it again.
    for i in 0..=SCORE_MEMO_PROMPTS {
        let _ = rt.score(
            Family::Context,
            &prompt(&format!("{}", i % 10), &"あ".repeat(i / 10)),
            &support::strings(&["記者"]),
        );
    }
    assert_eq!(
        support::bits(&scores(rt.score(Family::Context, &p, &later))),
        want_later
    );
}

/// Pseudo-random int8 values in −127..=127 (never −128).
fn data_i8(len: usize, seed: u32) -> Vec<i8> {
    let mut s = seed | 1;
    (0..len)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            ((s % 255) as i32 - 127) as i8
        })
        .collect()
}

/// `Kernel::dots_i8` on every kernel (on x86_64 the run-time selected AVX2
/// path: AVX-512 VNNI, AVX-VNNI or `vpmaddubsw`) equals the scalar integer
/// reference of each (row, column) pair: rows 1 to 13 (every tile height and
/// leftovers), columns covering the tile widths and leftovers, widths with and
/// without a tail shorter than one 32- or 64-byte block, up to the widest
/// matrix (2048 and small's 3072 inputs), extreme values ±127 included, and a
/// column range starting past column 0.
#[test]
fn int8_inner_products_match_the_reference() {
    let auto = Kernel::detect();
    for n in [8usize, 24, 32, 40, 64, 72, 512, 2048, 3072] {
        for rows in 1..=13usize {
            for cols in [1usize, 2, 3, 5, 6, 8, 9, 17] {
                let mut x = data_i8(rows * n, (n * 31 + rows * 7 + cols) as u32);
                let w_all = data_i8((cols + 1) * n, (n * 17 + rows + cols * 5) as u32);
                // Extremes in the first row.
                for (i, v) in x[..n].iter_mut().enumerate() {
                    *v = if i % 2 == 0 { 127 } else { -127 };
                }
                let w = &w_all[n..];
                let mut xu = vec![0u8; x.len()];
                fluentim_runtime::offset_i8(&x, &mut xu);
                let wsum: Vec<i32> = w
                    .chunks_exact(n)
                    .map(|c| c.iter().map(|v| *v as i32).sum())
                    .collect();
                let mut want = vec![0i32; rows * cols];
                for t in 0..rows {
                    for c in 0..cols {
                        let mut s = 0i32;
                        for i in 0..n {
                            s += x[t * n + i] as i32 * w[c * n + i] as i32;
                        }
                        want[t * cols + c] = s;
                        assert_eq!(
                            Kernel::Scalar.dot_i8(&x[t * n..(t + 1) * n], &w[c * n..(c + 1) * n]),
                            s
                        );
                    }
                }
                for k in [Kernel::Scalar, auto] {
                    let mut got = vec![i32::MIN; rows * cols];
                    k.dots_i8(&x, &xu, rows, w, &wsum, cols, n, &mut got);
                    assert_eq!(got, want, "{} n={n} rows={rows} cols={cols}", k.label());
                }
            }
        }
    }
}

/// The per-row quantization: scale from the row's largest magnitude alone,
/// values in −127..=127 (never −128), halves rounded away from zero, an
/// all-zero row gives scale 0, and a row's result does not depend on any
/// other row.
#[test]
fn rows_quantize_on_their_own() {
    let x = [
        1.0f32,
        -1.0,
        0.5,
        -0.25,
        0.0,
        127.0 / 254.0,
        -3.0 / 254.0 * 1.0,
    ];
    let mut q = [0i8; 7];
    let peak = 1.0f32;
    let s = quantize_row(&x, &mut q);
    assert_eq!(s.to_bits(), (peak / 127.0).to_bits());
    assert_eq!(q[0], 127);
    assert_eq!(q[1], -127);
    assert_eq!(q[4], 0);
    for (v, d) in x.iter().zip(q) {
        let y = v / s;
        let t = y.trunc();
        let r = if y - t >= 0.5 {
            t + 1.0
        } else if y - t <= -0.5 {
            t - 1.0
        } else {
            t
        };
        assert_eq!(d as f32, r, "{v}");
    }
    // Exactly half: 0.5 · scale rounds away from zero.
    let half = [127.0f32, 0.5 * (127.0 / 127.0), -0.5];
    let mut q = [0i8; 3];
    assert_eq!(quantize_row(&half, &mut q), 1.0);
    assert_eq!(q, [127, 1, -1]);
    // All zero.
    let mut q = [5i8; 4];
    assert_eq!(quantize_row(&[0.0; 4], &mut q), 0.0);
    assert_eq!(q, [0; 4]);
    // Never −128, whatever the magnitudes.
    let wide: Vec<f32> = (0..4096).map(|i| ((i as f32) - 2048.0) * 0.731).collect();
    let mut q = vec![0i8; wide.len()];
    quantize_row(&wide, &mut q);
    assert!(q.iter().all(|v| *v >= -127));
    assert_eq!(q[0], -127);
}

/// int8 activations: a candidate scored alone (cold) equals the same
/// candidate inside a larger trie, on scalar threads 1 and auto threads 8, so
/// the per-row quantization does not depend on how many rows share a call.
#[test]
fn int8_row_alone_equals_row_in_a_trie() {
    let p = prompt("きしゃのきしゃ", "");
    let cands = support::strings(&["記者の汽車", "記者の記者", "汽車の記者", "記者", ""]);
    let mut want: Option<Vec<u32>> = None;
    for (threads, kernel) in [(1, KernelChoice::Scalar), (8, KernelChoice::Auto)] {
        let mut rt = support::load_with("xsmall", threads, kernel, Activations::Int8);
        rt.clear_cache();
        let together = support::bits(&scores(rt.score(Family::Context, &p, &cands)));
        for (i, c) in cands.iter().enumerate() {
            rt.clear_cache();
            let alone = support::bits(&scores(rt.score(
                Family::Context,
                &p,
                std::slice::from_ref(c),
            )));
            assert_eq!(alone[0], together[i], "{c:?} threads {threads}");
        }
        match &want {
            None => want = Some(together),
            Some(w) => assert_eq!(&together, w, "threads {threads} {}", rt.kernel().label()),
        }
    }
}

/// `Kernel::dots_i8_part` (the per-group int8 products) on every kernel
/// equals the scalar integer reference of each (row, column) part: groups of
/// 32, 64 and 128 values at every group position of rows of 512, 2048 and
/// small's 3072 inputs, odd part lengths with tails, rows 1 to 9 (every tile
/// height and leftovers) and columns covering the tile widths and leftovers.
#[test]
fn int8_group_products_match_the_reference() {
    let auto = Kernel::detect();
    for (stride, len) in [
        (512usize, 32usize),
        (512, 64),
        (512, 128),
        (2048, 64),
        (3072, 128),
        (72, 24),
        (200, 40),
    ] {
        for rows in [1usize, 2, 3, 4, 5, 9] {
            for cols in [1usize, 3, 4, 5, 8, 9] {
                let x = data_i8(
                    rows * stride,
                    (stride * 13 + len * 7 + rows * 3 + cols) as u32,
                );
                let w = data_i8(cols * stride, (stride * 5 + len + rows + cols * 11) as u32);
                let mut xu = vec![0u8; x.len()];
                fluentim_runtime::offset_i8(&x, &mut xu);
                let mut start = 0;
                while start + len <= stride {
                    let wsum: Vec<i32> = (0..cols)
                        .map(|c| {
                            w[c * stride + start..c * stride + start + len]
                                .iter()
                                .map(|v| *v as i32)
                                .sum()
                        })
                        .collect();
                    let mut want = vec![0i32; rows * cols];
                    for t in 0..rows {
                        for c in 0..cols {
                            let mut s = 0i32;
                            for i in start..start + len {
                                s += x[t * stride + i] as i32 * w[c * stride + i] as i32;
                            }
                            want[t * cols + c] = s;
                        }
                    }
                    for k in [Kernel::Scalar, auto] {
                        let mut got = vec![i32::MIN; rows * cols];
                        k.dots_i8_part(
                            &x, &xu, rows, &w, &wsum, cols, stride, start, len, &mut got,
                        );
                        assert_eq!(
                            got,
                            want,
                            "{} stride={stride} start={start} len={len} rows={rows} cols={cols}",
                            k.label()
                        );
                    }
                    start += len;
                }
            }
        }
    }
}
