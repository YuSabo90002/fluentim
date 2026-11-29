//! Punctuation attached to the preceding segment (sekkai M005 SC7, E9, E10), with mock
//! segments and no assets.

use sekkai_rule::{Attached, Counting, PUNCT, SegmentView, attach_punct, is_punct, right_counts};

/// A segment with surface equal to reading.
fn seg(start: usize, reading: &str) -> SegmentView {
    seg_s(start, reading, reading)
}

fn seg_s(start: usize, reading: &str, surface: &str) -> SegmentView {
    SegmentView {
        start,
        end: start + reading.len(),
        reading: reading.to_string(),
        surface: surface.to_string(),
        margin: 10.0,
        agree: true,
        homophone_gap: f64::INFINITY,
        unknown: false,
        candidates: Vec::new(),
        unconstrained_differs: None,
    }
}

/// Segments laid out left to right from 0 with surface equal to reading.
fn segs(readings: &[&str]) -> Vec<SegmentView> {
    let mut start = 0;
    readings
        .iter()
        .map(|r| {
            let s = seg(start, r);
            start += r.len();
            s
        })
        .collect()
}

fn readings(a: &Attached) -> Vec<&str> {
    a.segments.iter().map(|s| s.reading.as_str()).collect()
}

/// The invariants of `attach_punct` on reading, surface and coordinates.
fn check_invariants(input: &[SegmentView], a: &Attached) {
    let reading: String = input.iter().map(|s| s.reading.as_str()).collect();
    let surface: String = input.iter().map(|s| s.surface.as_str()).collect();
    let head = &reading[..a.lead];
    let out_reading: String = std::iter::once(head).chain(a.segments.iter().map(|s| s.reading.as_str())).collect();
    let out_surface: String = std::iter::once(head).chain(a.segments.iter().map(|s| s.surface.as_str())).collect();
    assert_eq!(out_reading, reading);
    assert_eq!(out_surface, surface);
    let mut pos = a.lead;
    for s in &a.segments {
        assert_eq!(s.start, pos);
        assert_eq!(s.end, s.start + s.reading.len());
        pos = s.end;
    }
    assert_eq!(pos, reading.len());
}

#[test]
fn punct_is_exactly_the_six_characters() {
    assert_eq!(PUNCT, &['、', '。', '，', '．', '？', '！']);
    for c in ['、', '。', '，', '．', '？', '！'] {
        assert!(is_punct(c), "{c}");
    }
    for c in ['・', '…', '‥', '?', '!', ',', '.', 'あ', 'a', ' ', '「', '」'] {
        assert!(!is_punct(c), "{c}");
    }
}

#[test]
fn other_symbols_stay_segments() {
    for input in [
        segs(&["きょうは", "・"]),
        segs(&["きょうは", "…"]),
        segs(&["きょうは", "・てんき"]),
        segs(&["きょうは", "…そう"]),
        segs(&["きょうは", "?"]),
        segs(&["きょうは", "!"]),
        segs(&["きょうは", ","]),
        segs(&["きょうは", ".と"]),
        segs(&["・", "それは"]),
    ] {
        let a = attach_punct(&input);
        assert_eq!(a, Attached { lead: 0, segments: input.clone() });
    }
}

#[test]
fn comma_only_segment_merges_into_previous() {
    let input = segs(&["きょうは", "、"]);
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    assert_eq!(a.lead, 0);
    assert_eq!(readings(&a), ["きょうは、"]);
    assert_eq!(a.segments[0].surface, "きょうは、");
    assert_eq!((a.segments[0].start, a.segments[0].end), (0, "きょうは、".len()));
}

#[test]
fn comma_at_head_moves_to_previous() {
    let input = segs(&["わたしは", "、がっこうへ", "いきます"]);
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    assert_eq!(a.lead, 0);
    assert_eq!(readings(&a), ["わたしは、", "がっこうへ", "いきます"]);
    assert_eq!(a.segments[1].start, "わたしは、".len());
}

#[test]
fn comma_between_segments_merges() {
    let input = segs(&["しかし", "、", "それは"]);
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    assert_eq!(readings(&a), ["しかし、", "それは"]);
}

#[test]
fn consecutive_punctuation_all_attaches() {
    let input = segs(&["きょうは", "、", "、"]);
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    assert_eq!(readings(&a), ["きょうは、、"]);

    let input = segs(&["きょうは", "、。"]);
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    assert_eq!(readings(&a), ["きょうは、。"]);

    let input = segs(&["きょうは", "、", "。てんき"]);
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    assert_eq!(readings(&a), ["きょうは、。", "てんき"]);
}

#[test]
fn leading_punctuation_becomes_lead() {
    let input = segs(&["、", "それは"]);
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    assert_eq!(a.lead, "、".len());
    assert_eq!(readings(&a), ["それは"]);

    let input = segs(&["、てんき"]);
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    assert_eq!(a.lead, "、".len());
    assert_eq!(readings(&a), ["てんき"]);
    assert_eq!(a.segments[0].surface, "てんき");
}

#[test]
fn punctuation_only_reading_is_all_lead() {
    for r in ["。", "？", "、、", "、。"] {
        let input = segs(&[r]);
        let a = attach_punct(&input);
        check_invariants(&input, &a);
        assert_eq!(a.lead, r.len());
        assert!(a.segments.is_empty());
    }
    let input = segs(&["、", "。"]);
    let a = attach_punct(&input);
    assert_eq!(a.lead, "、。".len());
    assert!(a.segments.is_empty());
}

#[test]
fn receiving_segment_keeps_its_values() {
    let mut input = vec![seg_s(0, "きょうは", "今日は"), seg_s("きょうは".len(), "、", "、")];
    input[0].margin = 1.25;
    input[0].agree = false;
    input[0].homophone_gap = 0.5;
    input[0].unknown = true;
    input[0].unconstrained_differs = Some(true);
    input[0].candidates = vec![sekkai_rule::SpanCandidate { start: 0, end: 12, surface: "京は".to_string() }];
    input[1].margin = 99.0;
    input[1].agree = true;
    input[1].unknown = false;
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    assert_eq!(a.segments.len(), 1);
    let s = &a.segments[0];
    assert_eq!(s.surface, "今日は、");
    assert_eq!(s.margin, 1.25);
    assert!(!s.agree);
    assert_eq!(s.homophone_gap, 0.5);
    assert!(s.unknown);
    assert_eq!(s.unconstrained_differs, Some(true));
    assert_eq!(s.candidates, input[0].candidates);

    // A segment that gives its head comma away keeps its own values too.
    let mut input = vec![seg_s(0, "わたしは", "私は"), seg_s(12, "、がっこうへ", "、学校へ")];
    input[1].margin = 0.75;
    input[1].agree = false;
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    assert_eq!(a.segments[0].surface, "私は、");
    assert_eq!(a.segments[0].margin, 10.0);
    assert_eq!(a.segments[1].surface, "学校へ");
    assert_eq!(a.segments[1].margin, 0.75);
    assert!(!a.segments[1].agree);
}

#[test]
fn surface_not_starting_with_the_run_does_not_move() {
    let input = vec![seg(0, "きょうは"), seg_s(12, "、てんき", "天気")];
    let a = attach_punct(&input);
    assert_eq!(a, Attached { lead: 0, segments: input.clone() });

    let input = vec![seg(0, "きょうは"), seg_s(12, "、", ",")];
    let a = attach_punct(&input);
    assert_eq!(a, Attached { lead: 0, segments: input.clone() });
}

#[test]
fn comma_segment_is_not_counted_to_the_right() {
    // [きょうは][、][てんき][が]: the lone comma would count as one input segment.
    let input = segs(&["きょうは", "、", "てんき", "が"]);
    let raw = right_counts(input.len(), Counting::Eng);
    let a = attach_punct(&input);
    check_invariants(&input, &a);
    let attached = right_counts(a.segments.len(), Counting::Eng);
    assert_eq!(raw[0], 2);
    assert_eq!(attached[0], 1);
    assert_eq!(attached[0] + 1, raw[0]);
}
