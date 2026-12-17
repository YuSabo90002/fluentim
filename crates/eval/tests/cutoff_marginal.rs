//! INTENT E5 and E6 (held-out): the per-segment marginal confidence of the
//! cut-off prototype (`fluentim_eval::cutoff::match_marginals`).

use fluentim_eval::cutoff::{self, Confidence};
use fluentim_eval::mitsume::{Converted, DagEdge, MitsumeSegment};
use fluentim_eval::mitsume_judge::{Converter, MitsumeConfidence};
use fluentim_rule::{Judge, Request};

fn seg(start: usize, end: usize, surface: &str) -> MitsumeSegment {
    MitsumeSegment {
        start,
        end,
        surface: surface.to_string(),
        alternatives: vec![(surface.to_string(), -1.0), ("x".to_string(), -9.0)],
        unknown: None,
    }
}

fn edge(start: usize, end: usize, surface: &str, attn: f32) -> DagEdge {
    DagEdge { start, end, surface: surface.to_string(), marginal: 0.5, attn_marginal: attn, fused_marginal: None }
}

/// Answers every conversion with `c` (the reading is ignored).
struct Fixed(Converted);

impl Converter for Fixed {
    fn convert(&mut self, _context: &str, _reading: &str, _k: usize) -> anyhow::Result<Converted> {
        Ok(self.0.clone())
    }
}

/// E5: "A segment whose marginal cannot be matched to an edge of the
/// candidate path (no edge with the same start, end and surface) gets
/// confidence 0 (always held) and is counted; the count is printed with the
/// curve".
#[test]
fn e5_unmatched_segment_gets_zero_and_is_counted() {
    let segments = vec![seg(0, 2, "今日"), seg(2, 3, "は"), seg(3, 5, "天気")];
    // Matched: every segment has an edge of equal start, end and surface.
    let dag = vec![edge(0, 2, "今日", 0.9), edge(2, 3, "は", 0.75), edge(3, 5, "天気", 0.5)];
    let (c, u) = cutoff::match_marginals(&segments, &dag);
    assert_eq!(c, vec![0.9f32 as f64, 0.75, 0.5]);
    assert_eq!(u, 0);
    // Case 1: a different surface.
    let dag1 = vec![edge(0, 2, "京", 0.9), edge(2, 3, "は", 0.75), edge(3, 5, "天気", 0.5)];
    let (c, u) = cutoff::match_marginals(&segments, &dag1);
    assert_eq!(c, vec![0.0, 0.75, 0.5]);
    assert_eq!(u, 1);
    // Case 2: a shifted end.
    let dag2 = vec![edge(0, 2, "今日", 0.9), edge(2, 4, "は", 0.75), edge(3, 5, "天気", 0.5)];
    let (c, u) = cutoff::match_marginals(&segments, &dag2);
    assert_eq!(c, vec![0.9f32 as f64, 0.0, 0.5]);
    assert_eq!(u, 1);
    // Case 3: an empty DAG.
    let (c, u) = cutoff::match_marginals(&segments, &[]);
    assert_eq!(c, vec![0.0, 0.0, 0.0]);
    assert_eq!(u, 3);
    // Several matching edges: the first in DAG order.
    let dup = vec![edge(0, 2, "今日", 0.25), edge(0, 2, "今日", 0.9)];
    assert_eq!(cutoff::match_marginals(&segments[..1], &dup), (vec![0.25], 0));

    // In the replay, the unmatched segment's confidence 0 is below every
    // marginal grid threshold, so it is held, and it is counted.
    assert!(cutoff::MARGINAL_GRID.iter().all(|&t| t > 0.0 && t <= 1.0));
    let reading = "きょうはてんき";
    let conv = Converted { candidates: vec![("今日は天気".to_string(), -2.0)], segments: segments.clone(), dag: dag1 };
    let mut fixed = Fixed(conv);
    let mut j = fluentim_eval::mitsume_judge::ConvertJudge::new(&mut fixed, MitsumeConfidence::Marginal);
    let req = Request { left_context: "", reading, fixed: &[], right_context: 3, detect: false, cut: None };
    let resp = j.judge(&req).expect("judge");
    assert_eq!(resp.segments[0].margin, 0.0);
    assert_eq!((j.unmatched, j.segments), (1, 3));
    let mut cfg = fluentim_fcitx5::Settings::default().input;
    for &t in &cutoff::MARGINAL_GRID {
        cfg.rule.threshold_nats = t;
        let reasons = fluentim_rule::hold_reasons(&resp, &cfg.rule, &Default::default(), &Default::default());
        assert!(reasons[0].contains(&fluentim_rule::HoldReason::Threshold), "threshold {t}: the unmatched segment is held");
    }
    // The count is printed with the curve.
    let p = cutoff::CurvePoint {
        confidence: Confidence::Marginal,
        threshold: 0.5,
        totals: Default::default(),
        segments: 3,
        unmatched: 1,
    };
    assert!(cutoff::curve_line(&p).ends_with(", unmatched 1/3"), "{}", cutoff::curve_line(&p));
}

/// E6: "Segment start/end are matched in Unicode scalar values (Rust `char`
/// indices) of the reading, not bytes".
#[test]
fn e6_spans_are_char_indices() {
    // "きょうは": every kana is 3 bytes; the segment "は" is chars 3..4,
    // bytes 9..12.
    let reading = "きょうは";
    assert_eq!(reading.len(), 12);
    let segments = vec![seg(0, 3, "今日"), seg(3, 4, "は")];
    // An edge whose char span equals the segment's matches.
    let by_char = vec![edge(0, 3, "今日", 0.8), edge(3, 4, "は", 0.6)];
    assert_eq!(cutoff::match_marginals(&segments, &by_char), (vec![0.8f32 as f64, 0.6f32 as f64], 0));
    // An edge whose numbers equal the segment's byte offsets does not.
    let by_byte = vec![edge(0, 9, "今日", 0.8), edge(9, 12, "は", 0.6)];
    assert_eq!(cutoff::match_marginals(&segments, &by_byte), (vec![0.0, 0.0], 2));
    // Through the judge: the byte span of the view comes from the char span.
    let conv = Converted { candidates: vec![("今日は".to_string(), -1.0)], segments, dag: by_char };
    let mut fixed = Fixed(conv);
    let mut j = fluentim_eval::mitsume_judge::ConvertJudge::new(&mut fixed, MitsumeConfidence::Marginal);
    let req = Request { left_context: "", reading, fixed: &[], right_context: 3, detect: false, cut: None };
    let resp = j.judge(&req).expect("judge");
    assert_eq!((resp.segments[1].start, resp.segments[1].end), (9, 12));
    assert_eq!(resp.segments[1].margin, 0.6f32 as f64);
    assert_eq!(j.unmatched, 0);
}
