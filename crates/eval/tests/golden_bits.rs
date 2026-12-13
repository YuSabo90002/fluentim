//! E1 (held-out): "The golden hash is computed over the exact f32 bit patterns
//! of every candidate score (not rounded text) in a fixed iteration order;
//! pinned by a runtime test that scores a fixed prompt set on the scalar and
//! SIMD paths and compares bits."
//!
//! Loads the pinned zenz-v3.1-xsmall from `FLUENTIM_TEST_ASSETS` (the
//! `share/fluentim` directory of `nix build .#fluentim`; the test panics when
//! it is unset) and scores a fixed prompt set — conversion-context prompts with
//! and without left context, homophone prompts, several candidates each,
//! prompts sharing a prefix so the cache is reused, then a cold call after
//! `clear_cache()` — with `KernelChoice::Scalar` and `Auto` at 1 and 8 threads,
//! for both activation modes (int8, the default, and f32). Within one mode
//! every score's `f32::to_bits` must agree, and so must the golden hash of the
//! whole set; the two modes give different hashes.

use std::path::PathBuf;

use fluentim_eval::golden::Fnv1a;
use fluentim_runtime::{Activations, Family, Kernel, KernelChoice, Options, Runtime, Scored, prompt};

const ASSETS_VAR: &str = "FLUENTIM_TEST_ASSETS";

fn model_dir() -> PathBuf {
    let root = std::env::var_os(ASSETS_VAR)
        .unwrap_or_else(|| panic!("{ASSETS_VAR} is not set: point it at the share/fluentim directory of `nix build .#fluentim`"));
    let dir = PathBuf::from(root).join("zenz-v3.1-xsmall");
    assert!(dir.join("model.safetensors").is_file(), "{ASSETS_VAR}: no zenz-v3.1-xsmall model in {}", dir.display());
    dir
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// The fixed prompt set, in order.
fn calls() -> Vec<(Family, String, Vec<String>)> {
    vec![
        (Family::Context, prompt("きょうは", "明日の会議は"), strings(&["今日は", "京は", "教派", "きょうは"])),
        (
            Family::Context,
            prompt("きょうはいいてんきです", "明日の会議は"),
            strings(&["今日はいい天気です", "今日は良い天気です", "京はいい天気です"]),
        ),
        (Family::Homophone, prompt("こうえん", ""), strings(&["公園", "講演", "公演", "後援", "好演"])),
        (Family::Context, prompt("はしをわたる", ""), strings(&["橋を渡る", "箸を渡る", "端を渡る"])),
        (Family::Homophone, prompt("かんしん", ""), strings(&["関心", "感心", "歓心", "寒心"])),
        (Family::Context, prompt("きょうはいいてんきですね", "明日の会議は"), strings(&["今日はいい天気ですね", ""])),
    ]
}

/// Scores every call (the cache warms as it goes), then the first call again
/// after `clear_cache()` (a cold prefill); returns the bits of every score in
/// call order.
fn run(threads: usize, kernel: KernelChoice, activations: Activations) -> (Kernel, Vec<u32>, Fnv1a) {
    let mut rt = Runtime::load(&model_dir(), Options { threads, kernel, activations }).expect("load zenz-v3.1-xsmall");
    let mut bits = Vec::new();
    let mut hash = Fnv1a::default();
    let mut all = calls();
    all.push(all[0].clone());
    let n = all.len();
    for (i, (family, p, cands)) in all.iter().enumerate() {
        if i + 1 == n {
            rt.clear_cache();
        }
        let scored = rt.score(*family, p, cands);
        match &scored {
            Scored::Scores(v) => {
                assert_eq!(v.len(), cands.len());
                bits.extend(v.iter().map(|x| x.to_bits()));
            }
            other => panic!("expected scores for {p:?}, got {other:?}"),
        }
        hash.entry(*family, p, cands, &scored);
    }
    (rt.kernel(), bits, hash)
}

#[test]
fn scalar_and_simd_paths_give_the_same_bits_at_any_thread_count() {
    let int8 = same_bits(Activations::Int8);
    let f32 = same_bits(Activations::F32);
    assert_ne!(int8, f32, "int8 activations change the hash");
}

fn same_bits(activations: Activations) -> Fnv1a {
    let a = activations.label();
    let (k, reference, hash) = run(1, KernelChoice::Scalar, activations);
    assert_eq!(k, Kernel::Scalar);
    assert!(reference.iter().all(|b| f32::from_bits(*b).is_finite() && f32::from_bits(*b) < 0.0));
    // The cold call repeats the first: same bits as its warm-up scoring.
    let first = calls()[0].2.len();
    assert_eq!(reference[..first], reference[reference.len() - first..]);
    for (threads, kernel) in [(8, KernelChoice::Scalar), (1, KernelChoice::Auto), (8, KernelChoice::Auto)] {
        let (k, bits, h) = run(threads, kernel, activations);
        if kernel == KernelChoice::Auto {
            assert_eq!(k, Kernel::detect());
        }
        assert_eq!(bits, reference, "{a}: kernel {} at {threads} threads differs from scalar at 1 thread", k.label());
        assert_eq!(h, hash, "{a}");
    }
    hash
}
