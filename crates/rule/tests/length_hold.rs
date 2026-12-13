//! E8 plumbing: a judgment whose scoring passes the token length bound is a
//! hold. `hold_reasons` gives every segment of a `length_bound` response exactly
//! `[HoldReason::LengthBound]`, and an own-backed `Engine` on a reading past 1024
//! tokens returns `length_bound: true` (needs `FLUENTIM_TEST_ASSETS`, the
//! `share/fluentim` directory of `nix build .#fluentim`; fails when unset).

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use fluentim_rule::{
    Engine, EngineOptions, HoldReason, Judge, Request, Response, RuleConfig, ScorerKind, SegmentView, hold_reasons,
};

fn seg(start: usize, end: usize, margin: f64) -> SegmentView {
    SegmentView {
        start,
        end,
        reading: "あ".repeat((end - start) / 3),
        surface: "亜".repeat((end - start) / 3),
        margin,
        agree: true,
        homophone_gap: 10.0,
        unknown: false,
        candidates: Vec::new(),
        unconstrained_differs: None,
    }
}

fn resp(length_bound: bool) -> Response {
    Response {
        segments: vec![seg(0, 3, 9.0), seg(3, 9, 0.5), seg(9, 12, 9.0)],
        draft: Vec::new(),
        fallback_used: false,
        surviving_candidates: 1,
        memo: false,
        elapsed: Duration::ZERO,
        length_bound,
    }
}

#[test]
fn length_bound_holds_every_segment_with_only_length_bound() {
    let none = BTreeSet::new();
    let mut sel = BTreeSet::new();
    sel.insert("ああ".to_string());
    let cfg = RuleConfig::default();
    let r = hold_reasons(&resp(true), &cfg, &sel, &none);
    assert_eq!(r, vec![vec![HoldReason::LengthBound]; 3]);
    // Even an instant reading holds.
    let mut instant = BTreeSet::new();
    instant.insert("あ".to_string());
    assert_eq!(hold_reasons(&resp(true), &cfg, &none, &instant), vec![vec![HoldReason::LengthBound]; 3]);
    // Without the bound the usual conditions apply.
    let r = hold_reasons(&resp(false), &cfg, &none, &none);
    assert_eq!(r, vec![vec![], vec![HoldReason::Threshold], vec![]]);
}

#[test]
fn own_engine_past_the_bound_returns_length_bound() {
    let root = PathBuf::from(std::env::var_os("FLUENTIM_TEST_ASSETS").unwrap_or_else(|| {
        panic!("FLUENTIM_TEST_ASSETS is not set: point it at the share/fluentim directory of `nix build .#fluentim`")
    }));
    let mut engine = Engine::load_with(
        &root.join("system.dict"),
        &root.join("zenz-v3.1-xsmall"),
        EngineOptions::default(),
        ScorerKind::Own,
        fluentim_runtime::Options {
            threads: 4,
            kernel: fluentim_runtime::KernelChoice::Auto,
            activations: fluentim_runtime::Activations::Int8,
        },
    )
    .expect("load");
    engine.set_score_log(true);

    // Within the bound: an ordinary judgment.
    let short = "きょうはいいてんきです";
    let req = Request { left_context: "", reading: short, fixed: &[], right_context: 3, detect: false, cut: None };
    let r = engine.judge(&req).expect("judge");
    assert!(!r.length_bound);
    let reasons = hold_reasons(&r, &RuleConfig::default(), &BTreeSet::new(), &BTreeSet::new());
    assert!(reasons.iter().flatten().all(|h| *h != HoldReason::LengthBound));
    engine.take_score_log();

    // Past it: one katakana is one token, so 1100 characters are past 1024 tokens.
    let long = short.repeat(100);
    assert!(long.chars().count() > 1024);
    let req = Request { left_context: "前の文。", reading: &long, fixed: &[], right_context: 3, detect: true, cut: None };
    let r = engine.judge(&req).expect("judge");
    assert!(r.length_bound);
    assert!(!r.segments.is_empty());
    let mut pos = 0;
    for s in &r.segments {
        assert_eq!(s.start, pos);
        assert_eq!(s.reading, long[s.start..s.end]);
        pos = s.end;
    }
    assert_eq!(pos, long.len(), "the segments cover the reading");
    let reasons = hold_reasons(&r, &RuleConfig::default(), &BTreeSet::new(), &BTreeSet::new());
    assert_eq!(reasons, vec![vec![HoldReason::LengthBound]; r.segments.len()]);
    let log = engine.take_score_log();
    assert!(
        log.iter().any(|c| matches!(c.scored, fluentim_runtime::Scored::TooLong { tokens } if tokens > 1024)),
        "{:?}",
        log.iter().map(|c| &c.scored).collect::<Vec<_>>()
    );

    // The bound is per judgment: the next short reading judges normally again.
    let req = Request { left_context: "", reading: short, fixed: &[], right_context: 3, detect: false, cut: None };
    assert!(!engine.judge(&req).expect("judge").length_bound);
}
