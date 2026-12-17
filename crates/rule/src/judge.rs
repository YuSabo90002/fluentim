//! The judgment seam shared by the converters: the request a caller passes, the
//! per-segment view and response a judgment returns, and the [`Judge`] trait.
//!
//! Positions are UTF-8 byte offsets into the request's reading.

use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SpanCandidate {
    pub start: usize,
    pub end: usize,
    pub surface: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedSpan {
    pub end: usize,
    pub surface: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub left_context: &'a str,
    pub reading: &'a str,
    pub fixed: &'a [FixedSpan],
    pub right_context: usize,
    pub detect: bool,
    /// Where the reading is cut for the truncated judgment. `None`: each judged segment
    /// `i` is judged on the reading cut at the end of engine segment
    /// `min(i + right_context, n - 1)`. `Some(c)`: `right_context` is unused;
    /// judged segments ending at or before `c` take their surface, margin, agree and
    /// candidates from the judgment of `reading[..c]` (the full judgment when
    /// `c == reading.len()`), the others from the full judgment. `c` must satisfy
    /// `0 < c <= reading.len()` on a character boundary, or the judgment fails.
    pub cut: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SegmentView {
    pub start: usize,
    pub end: usize,
    pub reading: String,
    pub surface: String,
    pub margin: f64,
    pub agree: bool,
    pub homophone_gap: f64,
    pub unknown: bool,
    pub candidates: Vec<SpanCandidate>,
    pub unconstrained_differs: Option<bool>,
    /// The per-segment statistic of the marginal judgment, in [0, 1]: the
    /// matched pruned-DAG edge's fused marginal (or its `attn_marginal` under
    /// the fallback), 0.0 when no edge matches, 1.0 for a decided span or a
    /// non-trailing English spelling, 0.0 for a trailing spelling. Read only
    /// under `Judgment::Marginal`.
    pub marginal: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Response {
    pub segments: Vec<SegmentView>,
    pub draft: Vec<SpanCandidate>,
    pub fallback_used: bool,
    pub surviving_candidates: usize,
    pub memo: bool,
    pub elapsed: Duration,
    /// True when the judgment hit the converter's length bound: the segments
    /// follow the draft conversion and their margins and gaps are not judged.
    pub length_bound: bool,
}

pub trait Judge {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response>;
    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>>;

    /// [`Judge::judge`] with English spellings as candidates of their spans of
    /// `req.reading` (byte ranges on character boundaries, ascending, non-overlapping;
    /// ASCII surfaces as typed). Empty `spellings` means the same as `judge`. The
    /// default ignores `spellings`, so other implementations keep their behavior.
    fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        let _ = spellings;
        self.judge(req)
    }
}
