//! Per-segment score distributions over the typing judgments: the margin
//! (`SegmentView.margin`) and the homophone gap (`SegmentView.homophone_gap`)
//! of every segment of every judgment of the typing replay, in judgment
//! order.
//!
//! Each is summarised as count, min, p10, p50, p90 and max (nearest rank
//! over the finite values sorted with `f64::total_cmp`) with three decimals;
//! non-finite values (±infinity, NaN) are left out of the summary and counted
//! on their own line.

use fluentim_rule::{Judge, Request, Response, SpanCandidate};

use crate::report::Section;

/// A [`Judge`] that forwards to `inner` and records the margin and homophone
/// gap of every returned segment, and counts the responses held by the
/// length bound (`Response.length_bound`).
pub struct Recording<'a> {
    pub inner: &'a mut dyn Judge,
    pub margins: Vec<f64>,
    pub gaps: Vec<f64>,
    pub length_bound: u64,
}

impl<'a> Recording<'a> {
    pub fn new(inner: &'a mut dyn Judge) -> Self {
        Self { inner, margins: Vec::new(), gaps: Vec::new(), length_bound: 0 }
    }

    fn record(&mut self, resp: &Response) {
        if resp.length_bound {
            self.length_bound += 1;
        }
        for s in &resp.segments {
            self.margins.push(s.margin);
            self.gaps.push(s.homophone_gap);
        }
    }
}

impl Judge for Recording<'_> {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        let resp = self.inner.judge(req)?;
        self.record(&resp);
        Ok(resp)
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        self.inner.draft(reading)
    }

    fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        let resp = self.inner.judge_spelled(req, spellings)?;
        self.record(&resp);
        Ok(resp)
    }
}

/// The summary of one distribution.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    /// Finite values.
    pub count: usize,
    pub min: f64,
    pub p10: f64,
    pub p50: f64,
    pub p90: f64,
    pub max: f64,
    pub pos_inf: usize,
    pub neg_inf: usize,
    pub nan: usize,
}

/// The `p`-th percentile (nearest rank) of sorted, non-empty `v`.
fn rank(v: &[f64], p: usize) -> f64 {
    let r = (p * v.len()).div_ceil(100).max(1);
    v[r - 1]
}

/// Summarises `values` (any order).
pub fn summarize(values: &[f64]) -> Summary {
    let mut v: Vec<f64> = values.iter().copied().filter(|x| x.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    let pos_inf = values.iter().filter(|x| **x == f64::INFINITY).count();
    let neg_inf = values.iter().filter(|x| **x == f64::NEG_INFINITY).count();
    let nan = values.iter().filter(|x| x.is_nan()).count();
    if v.is_empty() {
        return Summary { count: 0, min: 0.0, p10: 0.0, p50: 0.0, p90: 0.0, max: 0.0, pos_inf, neg_inf, nan };
    }
    Summary {
        count: v.len(),
        min: v[0],
        p10: rank(&v, 10),
        p50: rank(&v, 50),
        p90: rank(&v, 90),
        max: v[v.len() - 1],
        pos_inf,
        neg_inf,
        nan,
    }
}

/// `x` with three decimals; `-0.000` prints as `0.000`.
pub fn fixed3(x: f64) -> String {
    let s = format!("{x:.3}");
    if s == "-0.000" { "0.000".to_string() } else { s }
}

fn lines(s: &mut Section, name: &str, d: &Summary) {
    s.line(format!(
        "{name}: count {}, min {}, p10 {}, p50 {}, p90 {}, max {}",
        d.count,
        fixed3(d.min),
        fixed3(d.p10),
        fixed3(d.p50),
        fixed3(d.p90),
        fixed3(d.max)
    ));
    s.line(format!(
        "{name} non-finite: {} (+inf {}, -inf {}, nan {})",
        d.pos_inf + d.neg_inf + d.nan,
        d.pos_inf,
        d.neg_inf,
        d.nan
    ));
}

/// The `== distributions ==` section.
pub fn section(margins: &[f64], gaps: &[f64]) -> Section {
    let mut s = Section::new("distributions");
    s.line(format!("segments: {}", margins.len()));
    lines(&mut s, "margin", &summarize(margins));
    lines(&mut s, "homophone gap", &summarize(gaps));
    s
}
