//! Asset-free checks of the conversion call layer's pure parts: margins, the tie rule,
//! filtering and replacement of decided surfaces, truncation cuts, and the homophone gap.

use sekkai_rule::FixedSpan;
use sekkai_rule::logic::{
    Cand, agree, check_cut, constrain, covers, cut_points, cut_points_at, decided_mask, fixed_layout, group_cuts, hiragana_cand,
    homophone_gap, insertions, margin, overlapping, pick_top, pick_top_cands, replace_decided, span,
    truncate_layout, union_dedup,
};

// Reading used below: きしゃが(0..12) きしゃで(12..24) きしゃした(24..39)
const R: &str = "きしゃがきしゃできしゃした";

fn c(segs: &[(usize, usize, &str)], rank: usize) -> Cand {
    Cand::new(segs.iter().map(|&(a, b, s)| span(a, b, s)).collect(), rank)
}

#[test]
fn margin_is_infinite_without_rival() {
    let cands = vec![c(&[(0, 12, "記者が")], 0)];
    assert_eq!(margin(&cands, &[-3.0], 0, 0), f64::INFINITY);
    // A rival that agrees on the span is not a rival for that span.
    let cands = vec![c(&[(0, 12, "記者が"), (12, 24, "記者で")], 0), c(&[(0, 12, "記者が"), (12, 24, "貴社で")], 1)];
    assert_eq!(margin(&cands, &[-3.0, -4.0], 0, 0), f64::INFINITY);
    assert_eq!(margin(&cands, &[-3.0, -4.0], 0, 1), 1.0);
}

#[test]
fn margin_counts_boundary_differences_and_takes_best_rival() {
    let cands = vec![
        c(&[(0, 12, "記者が"), (12, 24, "記者で")], 0),
        // Same surface overall but split differently: differs on span 0..12.
        c(&[(0, 9, "記者"), (9, 24, "が記者で")], 1),
        c(&[(0, 12, "汽車が"), (12, 24, "記者で")], 2),
    ];
    let scores = [-2.0, -2.5, -4.0];
    assert_eq!(margin(&cands, &scores, 0, 0), 0.5);
    // Span 12..24 differs only in candidate 1 (boundaries).
    assert_eq!(margin(&cands, &scores, 0, 1), 0.5);
    let cands2 = vec![cands[0].clone(), cands[2].clone()];
    assert_eq!(margin(&cands2, &[-2.0, -4.0], 0, 1), f64::INFINITY);
    assert_eq!(margin(&cands2, &[-2.0, -4.0], 0, 0), 2.0);
}

#[test]
fn margin_never_nan() {
    let cands = vec![c(&[(0, 12, "a")], 0), c(&[(0, 12, "b")], 1)];
    let m = margin(&cands, &[f64::NEG_INFINITY, f64::NEG_INFINITY], 0, 0);
    assert_eq!(m, 0.0);
    let m = margin(&cands, &[f64::NAN, -1.0], 1, 0);
    assert!(!m.is_nan());
}

#[test]
fn tie_goes_to_order_then_surface() {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    // Highest score wins regardless of rank.
    assert_eq!(pick_top(&[-2.0, -1.0], &[0, 1], &s(&["b", "a"])), Some(1));
    // Equal scores: lower rank wins even with a larger surface.
    assert_eq!(pick_top(&[-1.0, -1.0], &[1, 0], &s(&["a", "b"])), Some(1));
    // Equal score and rank: lexicographically smaller surface wins.
    assert_eq!(pick_top(&[-1.0, -1.0, -1.0], &[3, 3, 3], &s(&["記者", "汽車", "帰社"])), Some(2));
    assert_eq!(pick_top(&[], &[], &[]), None);
    // NaN never wins.
    assert_eq!(pick_top(&[f64::NAN, -5.0], &[0, 1], &s(&["a", "b"])), Some(1));
}

#[test]
fn insertion_ranks_tie_within_list_position() {
    let top = c(&[(0, 12, "記者が"), (12, 24, "記者で")], 0);
    let alts = vec![
        vec!["記者が".to_string(), "汽車が".to_string()],
        vec!["貴社で".to_string(), "記者で".to_string(), "帰社で".to_string()],
    ];
    let ins = insertions(&top, &[0, 1], &alts, 10);
    let got: Vec<(String, usize)> = ins.iter().map(|x| (x.surface(), x.rank)).collect();
    assert_eq!(
        got,
        vec![
            ("汽車が記者で".to_string(), 11),
            ("記者が貴社で".to_string(), 10),
            ("記者が帰社で".to_string(), 12),
        ]
    );
    // Insertions keep the top's spans.
    assert!(ins.iter().all(|x| x.segs.iter().map(|s| (s.start, s.end)).eq([(0, 12), (12, 24)])));
    // Union keeps the first candidate of each surface.
    let u = union_dedup(vec![top.clone(), c(&[(0, 12, "汽車が"), (12, 24, "記者で")], 1)], ins);
    assert_eq!(u.len(), 4);
    assert_eq!(u[1].rank, 1);
    // Equal scores among insertions: the lower rank (earlier list position) wins.
    let scores: Vec<f64> = u.iter().map(|x| if x.rank >= 10 { -1.0 } else { -9.0 }).collect();
    let top_i = pick_top_cands(&u, &scores).unwrap();
    assert_eq!(u[top_i].surface(), "記者が貴社で");
}

#[test]
fn fixed_layout_and_validation() {
    let fixed = [
        FixedSpan { end: 12, surface: None },
        FixedSpan { end: 24, surface: Some("記者で".into()) },
    ];
    let (b, d) = fixed_layout(&fixed, R).unwrap();
    assert_eq!(b, vec![12, 24]);
    assert_eq!(d, vec![span(12, 24, "記者で")]);
    assert!(fixed_layout(&[FixedSpan { end: 13, surface: None }], R).is_err());
    assert!(fixed_layout(&[FixedSpan { end: 99, surface: None }], R).is_err());
    assert!(
        fixed_layout(&[FixedSpan { end: 12, surface: None }, FixedSpan { end: 12, surface: None }], R).is_err()
    );
    let (tb, td) = truncate_layout(&b, &d, 12);
    assert_eq!(tb, vec![12]);
    assert!(td.is_empty());
}

#[test]
fn filtering_keeps_only_candidates_with_decided_surface() {
    let decided = vec![span(0, 12, "汽車が")];
    let nbest = vec![
        c(&[(0, 12, "記者が"), (12, 24, "記者で")], 0),
        c(&[(0, 12, "汽車が"), (12, 24, "記者で")], 1),
        c(&[(0, 12, "汽車が"), (12, 24, "貴社で")], 2),
    ];
    let r = constrain(&nbest, &decided, R);
    assert!(!r.fallback_used);
    assert_eq!(r.surviving, 2);
    assert_eq!(r.cands.iter().map(|x| x.rank).collect::<Vec<_>>(), vec![1, 2]);
}

#[test]
fn replacement_path_when_nothing_survives() {
    let decided = vec![span(12, 24, "喜車で")];
    let nbest = vec![
        c(&[(0, 12, "記者が"), (12, 24, "記者で"), (24, 39, "帰社した")], 0),
        c(&[(0, 12, "汽車が"), (12, 24, "貴社で"), (24, 39, "帰社した")], 1),
    ];
    let r = constrain(&nbest, &decided, R);
    assert!(r.fallback_used);
    assert_eq!(r.surviving, 0);
    assert_eq!(r.cands.len(), 1);
    assert_eq!(r.cands[0].surface(), "記者が喜車で帰社した");
    assert!(covers(&r.cands[0].segs, R.len()));

    // A base segment that straddles the decided span keeps its outside part in hiragana.
    let base = c(&[(0, 24, "記者が記者で"), (24, 39, "帰社した")], 0);
    let out = replace_decided(&base, &[span(0, 12, "汽車が")], R);
    assert_eq!(out.surface(), "汽車がきしゃで帰社した");
    assert!(covers(&out.segs, R.len()));
}

#[test]
fn decided_mask_and_agree() {
    let segs = vec![span(0, 12, "汽車が"), span(12, 24, "記者で")];
    assert_eq!(decided_mask(&segs, &[span(0, 12, "汽車が")]), vec![true, false]);
    assert!(agree(&segs, &span(12, 24, "記者で")));
    assert!(!agree(&segs, &span(12, 24, "貴社で")));
    assert!(!agree(&segs, &span(12, 23, "記者で")));
}

#[test]
fn cuts_follow_right_context_and_group() {
    let segs = vec![span(0, 12, "a"), span(12, 24, "b"), span(24, 39, "c")];
    let judged = vec![true, true, true];
    assert_eq!(cut_points(&segs, &judged, 0), vec![Some(12), Some(24), Some(39)]);
    assert_eq!(cut_points(&segs, &judged, 1), vec![Some(24), Some(39), Some(39)]);
    assert_eq!(cut_points(&segs, &judged, 3), vec![Some(39), Some(39), Some(39)]);
    // Decided spans are not judged.
    assert_eq!(cut_points(&segs, &[true, false, true], 1), vec![Some(24), None, Some(39)]);
    assert_eq!(group_cuts(&cut_points(&segs, &judged, 1)), vec![(24, vec![0]), (39, vec![1, 2])]);
    assert_eq!(group_cuts(&[Some(39), None, Some(12), Some(39)]), vec![(12, vec![2]), (39, vec![0, 3])]);
    // One segment: cut is the end of the reading.
    assert_eq!(cut_points(&segs[..1], &[true], 2), vec![Some(12)]);
}

#[test]
fn fixed_cut_splits_segments_at_c() {
    // M003 T001: `Request::cut = Some(c)`.
    let segs = vec![span(0, 12, "a"), span(12, 24, "b"), span(24, 39, "c")];
    let judged = vec![true, true, true];
    // Segments ending at or before c take the cut; the others the full reading.
    assert_eq!(cut_points_at(&segs, &judged, 12), vec![Some(12), Some(39), Some(39)]);
    assert_eq!(cut_points_at(&segs, &judged, 24), vec![Some(24), Some(24), Some(39)]);
    // c inside a segment: only the segments wholly left of it are cut.
    assert_eq!(cut_points_at(&segs, &judged, 18), vec![Some(18), Some(39), Some(39)]);
    // c at the end: every segment is judged on the full reading (no extra judgment).
    assert_eq!(cut_points_at(&segs, &judged, 39), vec![Some(39), Some(39), Some(39)]);
    assert_eq!(group_cuts(&cut_points_at(&segs, &judged, 39)), vec![(39, vec![0, 1, 2])]);
    assert_eq!(group_cuts(&cut_points_at(&segs, &judged, 24)), vec![(24, vec![0, 1]), (39, vec![2])]);
    // Decided spans are not judged; right_context plays no part.
    assert_eq!(cut_points_at(&segs, &[false, true, true], 24), vec![None, Some(24), Some(39)]);
    assert_eq!(cut_points_at(&segs[..1], &[true], 12), vec![Some(12)]);
}

#[test]
fn fixed_cut_is_checked() {
    assert!(check_cut(R, R.len()).is_ok());
    assert!(check_cut(R, 3).is_ok());
    assert!(check_cut(R, 12).is_ok());
    assert!(check_cut(R, 0).is_err());
    assert!(check_cut(R, R.len() + 1).is_err());
    assert!(check_cut(R, R.len() + 3).is_err());
    // Not a character boundary.
    assert!(check_cut(R, 1).is_err());
    assert!(check_cut(R, 13).is_err());
    assert!(check_cut("", 0).is_err());
}

#[test]
fn homophone_gap_definition() {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(homophone_gap(&s(&["記者", "汽車", "帰社"]), &[-1.0, -1.5, -4.0]), 0.5);
    // The top need not be first.
    assert_eq!(homophone_gap(&s(&["記者", "汽車"]), &[-3.0, -1.0]), 2.0);
    assert_eq!(homophone_gap(&s(&["記者"]), &[-1.0]), f64::INFINITY);
    assert_eq!(homophone_gap(&[], &[]), f64::INFINITY);
}

#[test]
fn overlapping_and_hiragana_fallback() {
    let cands = vec![
        c(&[(0, 12, "記者が"), (12, 24, "記者で")], 0),
        c(&[(0, 9, "記者"), (9, 24, "が記者で")], 1),
        c(&[(0, 12, "記者が"), (12, 24, "貴社で")], 2),
    ];
    let o = overlapping(&cands, 0, 12);
    assert_eq!(o, vec![span(0, 12, "記者が"), span(0, 9, "記者"), span(9, 24, "が記者で")]);
    let h = hiragana_cand(R, &[12]);
    assert_eq!(h.segs, vec![span(0, 12, "きしゃが"), span(12, 39, "きしゃできしゃした")]);
    assert!(covers(&h.segs, R.len()));
    assert!(!covers(&h.segs[..1], R.len()));
}
