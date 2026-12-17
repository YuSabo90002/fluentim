//! INTENT SC1, E5, E7, E12 (M010 T001): the marginal judgment's threshold
//! condition (`marginal_hold_reasons`): the threshold of right-context depth d
//! is `rho[min(d, 3)]`, equality meets it, NaN never does, the last segment
//! never meets it, `instant` readings meet it, `marginal_with_gap` adds the
//! margin, and every other hold condition is as under the margin judgment.

use std::collections::BTreeSet;
use std::time::Duration;

use fluentim_rule::{
    Counting, HoldReason, Judgment, Response, RuleConfig, SegmentView, attach_punct, depth_bucket, hold_reasons,
    marginal_hold_reasons, right_counts,
};

fn seg(start: usize, reading: &str, marginal: f64) -> SegmentView {
    SegmentView {
        start,
        end: start + reading.len(),
        reading: reading.to_string(),
        surface: reading.to_string(),
        margin: 10.0,
        agree: true,
        homophone_gap: f64::INFINITY,
        unknown: false,
        candidates: Vec::new(),
        unconstrained_differs: None,
        marginal,
    }
}

fn resp(segments: Vec<SegmentView>) -> Response {
    Response {
        segments,
        draft: Vec::new(),
        fallback_used: false,
        surviving_candidates: 0,
        memo: false,
        elapsed: Duration::ZERO,
        length_bound: false,
    }
}

/// Six one-char segments あ..か (3 bytes each) with the given statistics.
fn six(m: [f64; 6]) -> Response {
    let r = ["あ", "い", "う", "え", "お", "か"];
    resp((0..6).map(|i| seg(3 * i, r[i], m[i])).collect())
}

fn none() -> BTreeSet<String> {
    BTreeSet::new()
}

fn set(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn marginal(rho: [f64; 4]) -> RuleConfig {
    RuleConfig { judgment: Judgment::Marginal, rho, ..RuleConfig::default() }
}

fn met(r: &[Vec<HoldReason>]) -> Vec<bool> {
    r.iter().map(|x| x.is_empty()).collect()
}

#[test]
fn defaults() {
    let c = RuleConfig::default();
    assert_eq!(c.judgment, Judgment::Margin);
    assert_eq!(c.rho, [1.0; 4]);
    assert!(!c.marginal_with_gap);
}

/// E7: the bucket of depth d is min(d, 3).
#[test]
fn e7_bucket_index_is_min_d_3() {
    assert_eq!((0..8).map(depth_bucket).collect::<Vec<_>>(), vec![0, 1, 2, 3, 3, 3, 3, 3]);
    // Six segments, `eng` depths 4, 3, 2, 1, 0, 0; each bucket's threshold
    // sits just above or at its segment's statistic.
    let r = six([0.5, 0.6, 0.7, 0.8, 0.9, 1.0]);
    let depth = right_counts(6, Counting::Eng);
    assert_eq!(depth, vec![4, 3, 2, 1, 0, 0]);
    // Bucket 3 (depths 4 and 3) at 0.55: segment 0 (0.5) fails, segment 1 (0.6) meets.
    // Bucket 2 (depth 2) at 0.75: segment 2 (0.7) fails. Bucket 1 (depth 1) at 0.8:
    // segment 3 meets. Bucket 0 at 0.95: segment 4 (0.9) fails.
    let cfg = marginal([0.95, 0.8, 0.75, 0.55]);
    let m = met(&marginal_hold_reasons(&r, &cfg, &none(), &none(), &depth));
    assert_eq!(m, vec![false, true, false, true, false, false]);
    // A depth past the last bucket uses bucket 3.
    let deep = vec![100, 100, 100, 100, 100, 100];
    let m = met(&marginal_hold_reasons(&r, &marginal([2.0, 2.0, 2.0, 0.5]), &none(), &none(), &deep));
    assert_eq!(m, vec![true, true, true, true, true, false]);
}

/// E5 (zero tolerance): a statistic equal to the threshold meets it; just
/// below does not. A threshold above 1.0 never meets.
#[test]
fn e5_equality_meets() {
    let x = 0.7f64;
    let below = f64::from_bits(x.to_bits() - 1);
    let r = six([x, below, x, x, x, x]);
    let depth = vec![0; 6];
    let m = met(&marginal_hold_reasons(&r, &marginal([x; 4]), &none(), &none(), &depth));
    assert_eq!(m, vec![true, false, true, true, true, false]);
    let all_one = six([1.0; 6]);
    let m = met(&marginal_hold_reasons(&all_one, &marginal([1.0 + 1e-9; 4]), &none(), &none(), &depth));
    assert_eq!(m, vec![false; 6]);
}

/// A NaN statistic never meets a threshold, not even 0.
#[test]
fn nan_never_meets() {
    let r = six([f64::NAN, 0.0, f64::NAN, 0.0, 0.0, 0.0]);
    let m = met(&marginal_hold_reasons(&r, &marginal([0.0; 4]), &none(), &none(), &[0; 6]));
    assert_eq!(m, vec![false, true, false, true, true, false]);
}

/// The last segment of the response never meets the condition, even
/// `instant`; a segment without a depth entry does not meet it either.
#[test]
fn last_segment_and_missing_depth() {
    let r = six([1.0; 6]);
    let reasons = marginal_hold_reasons(&r, &marginal([0.0; 4]), &none(), &set(&["か"]), &[9; 6]);
    assert_eq!(reasons[5], vec![HoldReason::Threshold]);
    assert!(reasons[..5].iter().all(Vec::is_empty));
    let m = met(&marginal_hold_reasons(&r, &marginal([0.0; 4]), &none(), &none(), &[9, 9]));
    assert_eq!(m, vec![true, true, false, false, false, false]);
    let one = resp(vec![seg(0, "あ", 1.0)]);
    assert_eq!(marginal_hold_reasons(&one, &marginal([0.0; 4]), &none(), &none(), &[0]), vec![vec![HoldReason::Threshold]]);
}

/// An `instant` reading meets the threshold condition whatever its statistic.
#[test]
fn instant_meets() {
    let r = six([0.0; 6]);
    let m = met(&marginal_hold_reasons(&r, &marginal([0.5; 4]), &none(), &set(&["い"]), &[3; 6]));
    assert_eq!(m, vec![false, true, false, false, false, false]);
}

/// `marginal_with_gap` also needs `margin >= threshold_nats`.
#[test]
fn with_gap_needs_the_margin() {
    let mut r = six([0.9; 6]);
    r.segments[0].margin = 1.0;
    r.segments[1].margin = 3.0;
    let cfg = RuleConfig { threshold_nats: 3.0, marginal_with_gap: true, ..marginal([0.5; 4]) };
    let m = met(&marginal_hold_reasons(&r, &cfg, &none(), &none(), &[3; 6]));
    assert_eq!(m, vec![false, true, true, true, true, false]);
    // Without it the margin is not read.
    let cfg = RuleConfig { threshold_nats: 3.0, ..marginal([0.5; 4]) };
    let m = met(&marginal_hold_reasons(&r, &cfg, &none(), &none(), &[3; 6]));
    assert_eq!(m, vec![true, true, true, true, true, false]);
}

/// E12: the homophone, reselected, disagreement, unknown-word and
/// length-bound holds are exactly as under the margin judgment.
#[test]
fn e12_other_holds_unchanged() {
    let mut r = six([1.0; 6]);
    r.segments[0].unknown = true;
    r.segments[1].agree = false;
    r.segments[5].homophone_gap = 0.1;
    let cfg = marginal([0.0; 4]);
    let depth = [3; 6];
    let reasons = marginal_hold_reasons(&r, &cfg, &set(&["う"]), &none(), &depth);
    assert_eq!(reasons[0], vec![HoldReason::UnknownWord]);
    assert_eq!(reasons[1], vec![HoldReason::Disagreement]);
    assert_eq!(reasons[2], vec![HoldReason::Reselected]);
    assert!(reasons[3].is_empty() && reasons[4].is_empty());
    assert_eq!(reasons[5], vec![HoldReason::Threshold, HoldReason::Homophones]);
    // The same non-threshold reasons as the margin judgment gives.
    let margin = hold_reasons(&r, &RuleConfig { threshold_nats: 0.0, ..cfg }, &set(&["う"]), &none());
    let strip = |v: &[Vec<HoldReason>]| -> Vec<Vec<HoldReason>> {
        v.iter().map(|x| x.iter().copied().filter(|&h| h != HoldReason::Threshold).collect()).collect()
    };
    assert_eq!(strip(&reasons), strip(&margin));
    // Length bound: every segment gets exactly LengthBound.
    let bound = Response { length_bound: true, ..r };
    let reasons = marginal_hold_reasons(&bound, &cfg, &none(), &none(), &depth);
    assert!(reasons.iter().all(|x| *x == vec![HoldReason::LengthBound]));
}

/// The margin judgment's `hold_reasons` ignores the statistic.
#[test]
fn margin_ignores_the_statistic() {
    let a = six([0.0; 6]);
    let b = six([1.0, f64::NAN, 0.5, 0.0, 1.0, 1.0]);
    let cfg = RuleConfig::default();
    assert_eq!(hold_reasons(&a, &cfg, &none(), &none()), hold_reasons(&b, &cfg, &none(), &none()));
}

/// `attach_punct` rule 5: the receiving segment keeps its own statistic; a
/// merged punctuation-only segment's is dropped.
#[test]
fn attach_punct_keeps_the_receiving_statistic() {
    let segs = vec![seg(0, "ねこ", 0.25), seg(6, "、", 0.9), seg(9, "、いぬ", 0.75)];
    let a = attach_punct(&segs);
    assert_eq!(a.segments.len(), 2);
    assert_eq!(a.segments[0].reading, "ねこ、、");
    assert_eq!(a.segments[0].marginal, 0.25);
    assert_eq!(a.segments[1].reading, "いぬ");
    assert_eq!(a.segments[1].marginal, 0.75);
}
