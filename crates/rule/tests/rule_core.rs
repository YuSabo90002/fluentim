//! The rule core without assets (sekkai M001 SC7, E5): the caller passes the number of
//! input segments to the right, the `eng` count leaves out the rightmost segment, and
//! each hold reason applies on its own.

use std::collections::BTreeSet;
use std::time::Duration;

use sekkai_rule::{
    Conditions, Counting, Engine, HoldReason, Response, RuleConfig, SegmentView, flush_count, hold_reasons, is_period,
    right_counts,
};

fn assert_send<T: Send>() {}

#[test]
fn engine_is_send() {
    assert_send::<Engine>();
}

/// A segment that meets every condition: large margin, no strong homophone, agrees
/// with the draft, known word.
fn seg(start: usize, reading: &str) -> SegmentView {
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
    }
}

/// Three segments: か(0..3) き(3..6) く(6..9).
fn resp_with(f: impl Fn(&mut [SegmentView])) -> Response {
    let mut segments = vec![seg(0, "か"), seg(3, "き"), seg(6, "く")];
    f(&mut segments);
    Response {
        segments,
        draft: Vec::new(),
        fallback_used: false,
        surviving_candidates: 0,
        memo: false,
        elapsed: Duration::ZERO,
    }
}

fn set(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn none() -> BTreeSet<String> {
    BTreeSet::new()
}

#[test]
fn defaults_match_tacitype() {
    let c = RuleConfig::default();
    assert_eq!((c.threshold_nats, c.strong_nats, c.hold, c.right_context), (3.0, 1.39, 3, 3));
    assert_eq!(
        c.conditions,
        Conditions { homophones: true, reselected: true, disagreement: true, unknown_word: true }
    );
}

#[test]
fn clean_response_has_no_reasons() {
    let r = hold_reasons(&resp_with(|_| {}), &RuleConfig::default(), &none(), &none());
    assert_eq!(r, vec![Vec::<HoldReason>::new(); 3]);
}

#[test]
fn each_reason_alone() {
    let cfg = RuleConfig::default();
    // Threshold: margin below 3.0 (NaN too).
    let r = hold_reasons(&resp_with(|s| s[0].margin = 2.99), &cfg, &none(), &none());
    assert_eq!(r, vec![vec![HoldReason::Threshold], vec![], vec![]]);
    let r = hold_reasons(&resp_with(|s| s[0].margin = f64::NAN), &cfg, &none(), &none());
    assert_eq!(r[0], vec![HoldReason::Threshold]);
    let r = hold_reasons(&resp_with(|s| s[0].margin = 3.0), &cfg, &none(), &none());
    assert!(r[0].is_empty());
    // Homophones: strong gap and nothing to the right (only the rightmost segment).
    let r = hold_reasons(&resp_with(|s| s[2].homophone_gap = 1.39), &cfg, &none(), &none());
    assert_eq!(r, vec![vec![], vec![], vec![HoldReason::Homophones]]);
    let r = hold_reasons(&resp_with(|s| s[0].homophone_gap = 1.0), &cfg, &none(), &none());
    assert!(r[0].is_empty(), "right context available");
    let r = hold_reasons(&resp_with(|s| s[2].homophone_gap = 1.4), &cfg, &none(), &none());
    assert!(r[2].is_empty(), "gap above strong_nats");
    let no_right = RuleConfig { right_context: 0, ..cfg };
    let r = hold_reasons(&resp_with(|s| s[0].homophone_gap = 1.0), &no_right, &none(), &none());
    assert_eq!(r[0], vec![HoldReason::Homophones]);
    // Reselected reading.
    let r = hold_reasons(&resp_with(|_| {}), &cfg, &set(&["き"]), &none());
    assert_eq!(r, vec![vec![], vec![HoldReason::Reselected], vec![]]);
    // Disagreement with the draft.
    let r = hold_reasons(&resp_with(|s| s[1].agree = false), &cfg, &none(), &none());
    assert_eq!(r, vec![vec![], vec![HoldReason::Disagreement], vec![]]);
    // Unknown word.
    let r = hold_reasons(&resp_with(|s| s[0].unknown = true), &cfg, &none(), &none());
    assert_eq!(r, vec![vec![HoldReason::UnknownWord], vec![], vec![]]);
}

#[test]
fn instant_skips_threshold_and_homophones_only() {
    let cfg = RuleConfig::default();
    let resp = resp_with(|s| {
        s[2].margin = 0.0;
        s[2].homophone_gap = 0.0;
    });
    assert_eq!(
        hold_reasons(&resp, &cfg, &none(), &none())[2],
        vec![HoldReason::Threshold, HoldReason::Homophones]
    );
    assert!(hold_reasons(&resp, &cfg, &none(), &set(&["く"]))[2].is_empty());
    // The other conditions still apply to an instant reading.
    let resp = resp_with(|s| {
        s[2].margin = 0.0;
        s[2].agree = false;
        s[2].unknown = true;
    });
    assert_eq!(
        hold_reasons(&resp, &cfg, &set(&["く"]), &set(&["く"]))[2],
        vec![HoldReason::Reselected, HoldReason::Disagreement, HoldReason::UnknownWord]
    );
}

#[test]
fn conditions_turned_off_give_no_reason() {
    let off = RuleConfig {
        conditions: Conditions { homophones: false, reselected: false, disagreement: false, unknown_word: false },
        ..RuleConfig::default()
    };
    let resp = resp_with(|s| {
        s[2].homophone_gap = 0.0;
        s[2].agree = false;
        s[2].unknown = true;
    });
    assert!(hold_reasons(&resp, &off, &set(&["く"]), &none())[2].is_empty());
    // The threshold has no switch.
    let resp = resp_with(|s| s[2].margin = 0.0);
    assert_eq!(hold_reasons(&resp, &off, &none(), &none())[2], vec![HoldReason::Threshold]);
    // One condition off at a time.
    let all = resp_with(|s| {
        s[2].homophone_gap = 0.0;
        s[2].agree = false;
        s[2].unknown = true;
    });
    let base = RuleConfig::default();
    let only = |c: Conditions| hold_reasons(&all, &RuleConfig { conditions: c, ..base }, &set(&["く"]), &none())[2].clone();
    let d = Conditions::default();
    assert!(!only(Conditions { homophones: false, ..d }).contains(&HoldReason::Homophones));
    assert!(!only(Conditions { reselected: false, ..d }).contains(&HoldReason::Reselected));
    assert!(!only(Conditions { disagreement: false, ..d }).contains(&HoldReason::Disagreement));
    assert!(!only(Conditions { unknown_word: false, ..d }).contains(&HoldReason::UnknownWord));
}

#[test]
fn right_done_comes_from_the_caller() {
    // sekkai M001 SC7, E5: same `ready`, only `right_done` changes.
    let hold = 3;
    let ready = [true, true, true];
    assert_eq!(flush_count(&ready, &[3, 3, 3], hold), 3);
    assert_eq!(flush_count(&ready, &[5, 4, 3], hold), 3);
    // Exactly `hold` flushes; `hold - 1` does not, and nothing to its right flushes.
    assert_eq!(flush_count(&ready, &[3, 2, 3], hold), 1);
    assert_eq!(flush_count(&ready, &[2, 3, 3], hold), 0);
    // A segment that is not ready stops the flush too.
    assert_eq!(flush_count(&[true, false, true], &[3, 3, 3], hold), 1);
    // Different lengths: the shorter one bounds the count.
    assert_eq!(flush_count(&ready, &[3], hold), 1);
    assert_eq!(flush_count(&[true], &[3, 3, 3], hold), 1);
    assert_eq!(flush_count(&[], &[], hold), 0);
}

#[test]
fn eng_leaves_out_the_rightmost_segment() {
    // sekkai M001 E5: `eng` is one less than `engall` everywhere but the rightmost
    // position, where both are 0.
    for n in 1..=8 {
        let eng = right_counts(n, Counting::Eng);
        let all = right_counts(n, Counting::EngAll);
        assert_eq!((eng.len(), all.len()), (n, n));
        for i in 0..n - 1 {
            assert_eq!(eng[i] + 1, all[i], "n {n} i {i}");
        }
        assert_eq!((eng[n - 1], all[n - 1]), (0, 0));
    }
    assert_eq!(right_counts(5, Counting::Eng), vec![3, 2, 1, 0, 0]);
    assert_eq!(right_counts(5, Counting::EngAll), vec![4, 3, 2, 1, 0]);
    assert!(right_counts(0, Counting::Eng).is_empty());

    // A scene where the counts disagree: 4 engine segments, the rightmost still typed.
    // `engall` would flush the first segment (3 to its right); `eng` does not (2).
    let ready = [true; 4];
    assert_eq!(flush_count(&ready, &right_counts(4, Counting::EngAll), 3), 1);
    assert_eq!(flush_count(&ready, &right_counts(4, Counting::Eng), 3), 0);
    // With 5 segments `eng` gives exactly `hold` to the first one and flushes it.
    assert_eq!(flush_count(&[true; 5], &right_counts(5, Counting::Eng), 3), 1);
}

#[test]
fn period_class() {
    for c in ['。', '．', '？', '！', '?', '!'] {
        assert!(is_period(c));
    }
    for c in ['、', '，', ',', 'あ', '.'] {
        assert!(!is_period(c));
    }
}
