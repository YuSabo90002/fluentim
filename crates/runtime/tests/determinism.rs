//! The same calls give bit-identical scores whatever the thread count, kernel
//! (scalar reference or the run-time selected SIMD path) and cache state (warm
//! shared prefix or cold prefill), and on repeated calls.

mod support;

use fluentim_runtime::{Family, Kernel, KernelChoice, Runtime, Scored, prompt};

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
    let mut reference = support::load(size, 1, KernelChoice::Scalar);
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

    let mut scalar8 = support::load(size, 8, KernelChoice::Scalar);
    assert_eq!(warm(&mut scalar8), want, "{size}: threads 1 vs 8 (scalar)");

    for threads in [1, 8] {
        let mut auto = support::load(size, threads, KernelChoice::Auto);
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
