//! `--score-delta` (own runtime only; removed with sweet-zenz): the
//! `== score delta ==` section, the distribution of own − sweet-zenz over
//! every scored candidate of the quality sections' score log.
//!
//! The sweet-zenz scores come from [`fluentim_rule::sweet_zenz_scores`], which
//! re-scores the logged calls on the old scorer after the run; the own
//! results, the replay and the golden hash are not touched. `TooLong` entries
//! are skipped.

use fluentim_rule::ScoreCall;
use fluentim_runtime::Scored;

use crate::report::Section;
use crate::stats::fixed3;

/// The `p`-th percentile (nearest rank) of sorted, non-empty `v`.
fn rank(v: &[f64], p: usize) -> f64 {
    let r = (p * v.len()).div_ceil(100).max(1);
    v[r - 1]
}

/// own − sweet-zenz per candidate of each `Scores` entry of `calls`, in
/// call order; `old[i]` is the sweet-zenz result of `calls[i]` (`None` for a
/// `TooLong` entry).
pub fn deltas(calls: &[ScoreCall], old: &[Option<Vec<f32>>]) -> Vec<f64> {
    assert_eq!(calls.len(), old.len());
    let mut out = Vec::new();
    for (c, o) in calls.iter().zip(old) {
        if let (Scored::Scores(own), Some(old)) = (&c.scored, o) {
            assert_eq!(own.len(), old.len());
            out.extend(own.iter().zip(old).map(|(&a, &b)| f64::from(a) - f64::from(b)));
        }
    }
    out
}

/// The `== score delta ==` section of `deltas`.
pub fn section(deltas: &[f64]) -> Section {
    let mut s = Section::new("score delta");
    s.line(format!("scored candidates: {}", deltas.len()));
    s.line(format!("nonzero deltas: {}", deltas.iter().filter(|d| **d != 0.0).count()));
    let mut v: Vec<f64> = deltas.to_vec();
    v.sort_by(f64::total_cmp);
    let mut a: Vec<f64> = deltas.iter().map(|d| d.abs()).collect();
    a.sort_by(f64::total_cmp);
    if v.is_empty() {
        v.push(0.0);
        a.push(0.0);
    }
    s.line(format!(
        "delta (own - sweet-zenz): min {}, p10 {}, p50 {}, p90 {}, max {}",
        fixed3(v[0]),
        fixed3(rank(&v, 10)),
        fixed3(rank(&v, 50)),
        fixed3(rank(&v, 90)),
        fixed3(v[v.len() - 1])
    ));
    s.line(format!(
        "abs delta: p50 {}, p95 {}, max {}",
        fixed3(rank(&a, 50)),
        fixed3(rank(&a, 95)),
        fixed3(a[a.len() - 1])
    ));
    s
}
