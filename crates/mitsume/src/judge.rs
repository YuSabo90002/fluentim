//! [`MitsumeJudge`]: Mitsume behind the IME's [`Judge`] seam, so that the
//! same typing replay, AJIMEE and Mozc code judges it (INTENT E3).
//!
//! Each `judge`/`judge_spelled` converts `Request.reading` after
//! `Request.left_context` with `k = 10` and returns one [`SegmentView`] per
//! Mitsume segment of candidate 0, in order. Mitsume's char-index spans are
//! mapped to byte offsets of the reading (on char boundaries). The margin is
//! the segment's top-1/top-2 alternative score gap (`f64::INFINITY` with
//! fewer than two alternatives); `agree` is true, `homophone_gap` infinite
//! and `unknown` false, so with the IME's `RuleConfig` only the threshold
//! condition and `hold` can hold a Mitsume segment. English spellings are
//! not used.
//!
//! A request the IME's replay never sends (a non-empty `fixed`, a `cut`
//! other than `None` or `Some(reading.len())`) is an error.
//!
//! Every conversion is added, in call order, to a running 64-bit FNV-1a hash
//! ([`Fnv1a`], the primitive of fluentim-eval's `golden` module): per call the context and reading
//! (u32 LE byte length, UTF-8 bytes), the candidate count and each
//! candidate's text and `f32::to_bits`, the segment count and each segment's
//! start and end (u32 LE), surface, alternative count and each alternative's
//! text and score bits, then the DAG edge count and each edge's start, end,
//! surface and `attn_marginal` bits. Counts are u32 LE. `MitsumeSegment.unknown`
//! is not hashed.
//!
//! [`ConvertJudge`] is the same mapping over any [`Converter`] (for the
//! evaluation's `--curves` replays), with the segment confidence chosen by
//! [`MitsumeConfidence`]: the gap (as [`MitsumeJudge`]) or the segment's
//! matched `attn_marginal` ([`match_marginals`]).
//! It neither counts toward `convert calls` nor hashes.
//!
//! Every [`SegmentView`] built here carries the marginal judgment's
//! statistic in `marginal` ([`match_statistic`]: the matched edge's fused
//! marginal, or its `attn_marginal` when the conversion has no fused
//! marginals, 0.0 unmatched); `fused_marginal` is not hashed.

use std::time::Duration;

use anyhow::{Context, bail};
use fluentim_rule::{Judge, Request, Response, SegmentView, SpanCandidate};

use crate::{Converted, DagEdge, Mitsume, MitsumeSegment};

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// A 64-bit FNV-1a hash state (the same primitive as fluentim-eval's
/// `golden::Fnv1a`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fnv1a(pub u64);

impl Default for Fnv1a {
    fn default() -> Self {
        Fnv1a(FNV_OFFSET_BASIS)
    }
}

impl Fnv1a {
    pub fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 ^= x as u64;
            self.0 = self.0.wrapping_mul(FNV_PRIME);
        }
    }

    pub fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }
}

/// Whole candidates kept per conversion.
pub const K: usize = 10;

/// What converts a reading after a left context: [`Mitsume`] itself, or a
/// layer over it (fluentim-eval's `cutoff::ConvertCache`).
pub trait Converter {
    fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted>;
}

impl Converter for Mitsume {
    fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted> {
        Mitsume::convert(self, context, reading, k)
    }
}

/// The confidence a Mitsume segment's `SegmentView.margin` carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MitsumeConfidence {
    /// The top-1/top-2 alternative score gap (`f64::INFINITY` with fewer
    /// than two alternatives), as [`MitsumeJudge`].
    Gap,
    /// The `attn_marginal` of the first DAG edge with the segment's start,
    /// end and surface, 0 when none matches
    /// ([`match_marginals`]).
    Marginal,
}

/// Mitsume as a [`Judge`], with a convert-call counter and the running
/// `result hash`.
pub struct MitsumeJudge {
    engine: Mitsume,
    calls: u64,
    hash: Fnv1a,
}

impl MitsumeJudge {
    pub fn new(engine: Mitsume) -> MitsumeJudge {
        MitsumeJudge { engine, calls: 0, hash: Fnv1a::default() }
    }

    /// Convert calls since the last take.
    pub fn take_calls(&mut self) -> u64 {
        std::mem::take(&mut self.calls)
    }

    /// The running `result hash` state.
    pub fn hasher(&self) -> u64 {
        self.hash.0
    }

    /// The Mitsume runtime, for the `--curves` replays after the quality
    /// passes (its calls are neither counted nor hashed).
    pub fn engine_mut(&mut self) -> &mut Mitsume {
        &mut self.engine
    }

    /// Converts `reading` after `context`, counting and hashing the call.
    fn convert(&mut self, context: &str, reading: &str) -> anyhow::Result<Converted> {
        let c = self.engine.convert(context, reading, K)?;
        self.calls += 1;
        hash_call(&mut self.hash, context, reading, &c);
        Ok(c)
    }
}

fn len(h: &mut Fnv1a, n: usize) {
    h.u32(u32::try_from(n).expect("a length beyond u32"));
}

fn text(h: &mut Fnv1a, s: &str) {
    len(h, s.len());
    h.bytes(s.as_bytes());
}

/// Adds one conversion to `h` (see the module documentation).
pub fn hash_call(h: &mut Fnv1a, context: &str, reading: &str, c: &Converted) {
    text(h, context);
    text(h, reading);
    len(h, c.candidates.len());
    for (t, s) in &c.candidates {
        text(h, t);
        h.u32(s.to_bits());
    }
    len(h, c.segments.len());
    for seg in &c.segments {
        len(h, seg.start);
        len(h, seg.end);
        text(h, &seg.surface);
        len(h, seg.alternatives.len());
        for (t, s) in &seg.alternatives {
            text(h, t);
            h.u32(s.to_bits());
        }
    }
    len(h, c.dag.len());
    for e in &c.dag {
        len(h, e.start);
        len(h, e.end);
        text(h, &e.surface);
        h.u32(e.attn_marginal.to_bits());
    }
}

/// The byte offset of every char index of `reading`, `reading.len()` last.
fn byte_offsets(reading: &str) -> Vec<usize> {
    reading.char_indices().map(|(b, _)| b).chain(std::iter::once(reading.len())).collect()
}

/// The byte span of the char span `start..end` of `reading`.
fn byte_span(offsets: &[usize], start: usize, end: usize, reading: &str) -> anyhow::Result<(usize, usize)> {
    let (Some(&s), Some(&e)) = (offsets.get(start), offsets.get(end)) else {
        bail!("Mitsume segment {start}..{end} lies outside the {}-char reading {reading:?}", offsets.len() - 1);
    };
    anyhow::ensure!(s < e, "Mitsume segment {start}..{end} of {reading:?} is empty");
    Ok((s, e))
}

/// The segments of candidate 0 of `c` (a conversion of `reading`) as
/// [`SegmentView`]s over byte spans of `reading`, as [`MitsumeJudge`]
/// returns them. A segment span outside the reading or empty is an error.
pub fn segment_views(reading: &str, c: &Converted) -> anyhow::Result<Vec<SegmentView>> {
    Ok(segment_views_by(reading, c, MitsumeConfidence::Gap)?.0)
}

/// [`segment_views`] with each `margin` the segment's `confidence`, and the
/// number of segments without a matching DAG edge (always 0 for
/// [`MitsumeConfidence::Gap`]).
pub fn segment_views_by(
    reading: &str,
    c: &Converted,
    confidence: MitsumeConfidence,
) -> anyhow::Result<(Vec<SegmentView>, usize)> {
    let offsets = byte_offsets(reading);
    let (marginals, unmatched) = match confidence {
        MitsumeConfidence::Gap => (Vec::new(), 0),
        MitsumeConfidence::Marginal => match_marginals(&c.segments, &c.dag),
    };
    let statistic = match_statistic(&c.segments, &c.dag, false);
    let views = c
        .segments
        .iter()
        .enumerate()
        .map(|(i, seg)| {
            let (start, end) = byte_span(&offsets, seg.start, seg.end, reading)?;
            let margin = match confidence {
                MitsumeConfidence::Gap => match seg.alternatives.as_slice() {
                    [a, b, ..] => (a.1 - b.1) as f64,
                    _ => f64::INFINITY,
                },
                MitsumeConfidence::Marginal => marginals[i],
            };
            Ok(SegmentView {
                start,
                end,
                reading: reading[start..end].to_string(),
                surface: seg.surface.clone(),
                margin,
                agree: true,
                homophone_gap: f64::INFINITY,
                unknown: false,
                candidates: seg.alternatives.iter().map(|(t, _)| SpanCandidate { start, end, surface: t.clone() }).collect(),
                unconstrained_differs: None,
                marginal: statistic.values[i],
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok((views, unmatched))
}

/// One segment confidence per segment of `segments` (the segments of
/// candidate 0), in order: the `attn_marginal` of the first edge of `dag` (in
/// DAG order) with the segment's start, end and surface, compared as char
/// indices of the reading; 0.0 when no edge matches. Also returns the number
/// of segments without a matching edge (INTENT E5, E6).
pub fn match_marginals(segments: &[MitsumeSegment], dag: &[DagEdge]) -> (Vec<f64>, usize) {
    let mut unmatched = 0usize;
    let conf = segments
        .iter()
        .map(|s| match dag.iter().find(|e| e.start == s.start && e.end == s.end && e.surface == s.surface) {
            Some(e) => e.attn_marginal as f64,
            None => {
                unmatched += 1;
                0.0
            }
        })
        .collect();
    (conf, unmatched)
}

/// The marginal judgment's per-segment statistic of one conversion
/// ([`match_statistic`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Statistic {
    /// One value per segment of candidate 0, in order.
    pub values: Vec<f64>,
    /// Segments without a matching DAG edge (value 0.0).
    pub unmatched: usize,
    /// Whether the conversion has fused marginals: a non-empty pruned DAG
    /// whose every edge has `fused_marginal`.
    pub fused: bool,
}

/// Whether a conversion's pruned DAG `dag` carries fused marginals: it is
/// non-empty and every edge has `fused_marginal`.
pub fn has_fused(dag: &[DagEdge]) -> bool {
    !dag.is_empty() && dag.iter().all(|e| e.fused_marginal.is_some())
}

/// The marginal judgment's statistic of each segment of `segments` (the
/// segments of candidate 0), matched to the first edge of `dag` (in DAG
/// order) with the segment's start, end and surface, as in
/// [`match_marginals`]: the edge's `fused_marginal` when the conversion has
/// fused marginals ([`Statistic::fused`]) and `attn` is false, its
/// `attn_marginal` otherwise (the recorded fallback, or the attn source);
/// 0.0 for a segment without a matching edge, counted in
/// [`Statistic::unmatched`]. Not part of the `result hash`.
pub fn match_statistic(segments: &[MitsumeSegment], dag: &[DagEdge], attn: bool) -> Statistic {
    let fused = has_fused(dag);
    let use_fused = fused && !attn;
    let mut unmatched = 0usize;
    let values = segments
        .iter()
        .map(|s| match dag.iter().find(|e| e.start == s.start && e.end == s.end && e.surface == s.surface) {
            Some(e) if use_fused => e.fused_marginal.map_or(f64::NAN, f64::from),
            Some(e) => f64::from(e.attn_marginal),
            None => {
                unmatched += 1;
                0.0
            }
        })
        .collect();
    Statistic { values, unmatched, fused }
}

fn spans(views: &[SegmentView]) -> Vec<SpanCandidate> {
    views.iter().map(|v| SpanCandidate { start: v.start, end: v.end, surface: v.surface.clone() }).collect()
}

/// Refuses a request the IME's replay never sends (a non-empty `fixed`, a
/// `cut` other than `None` or `Some(reading.len())`).
fn check_request(req: &Request<'_>) -> anyhow::Result<()> {
    if !req.fixed.is_empty() {
        bail!("Mitsume cannot judge a request with {} fixed span(s)", req.fixed.len());
    }
    if let Some(cut) = req.cut {
        if cut != req.reading.len() {
            bail!("Mitsume cannot judge a request cut at {cut} of a {}-byte reading", req.reading.len());
        }
    }
    Ok(())
}

/// The response to `req` from its conversion `c` with the segment views
/// `segments`.
fn response(c: &Converted, segments: Vec<SegmentView>) -> Response {
    let draft = spans(&segments);
    Response {
        segments,
        draft,
        fallback_used: false,
        surviving_candidates: c.candidates.len(),
        memo: false,
        elapsed: Duration::ZERO,
        length_bound: false,
    }
}

impl Judge for MitsumeJudge {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        check_request(req)?;
        let c = self.convert(req.left_context, req.reading)?;
        let segments = segment_views(req.reading, &c).with_context(|| format!("Mitsume conversion of {:?}", req.reading))?;
        Ok(response(&c, segments))
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        let c = self.convert("", reading)?;
        Ok(spans(&segment_views(reading, &c)?))
    }
}

/// [`MitsumeJudge`]'s mapping over any [`Converter`] with the segment
/// confidence `confidence`, counting the segments it judged and those
/// without a matching DAG edge (marginal only). Not counted toward `convert
/// calls` and not hashed.
pub struct ConvertJudge<'a> {
    pub conv: &'a mut dyn Converter,
    pub confidence: MitsumeConfidence,
    /// Segments of the judgments' responses.
    pub segments: u64,
    /// Of those, segments without a matching DAG edge (confidence 0).
    pub unmatched: u64,
}

impl<'a> ConvertJudge<'a> {
    pub fn new(conv: &'a mut dyn Converter, confidence: MitsumeConfidence) -> ConvertJudge<'a> {
        ConvertJudge { conv, confidence, segments: 0, unmatched: 0 }
    }
}

impl Judge for ConvertJudge<'_> {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        check_request(req)?;
        let c = self.conv.convert(req.left_context, req.reading, K)?;
        let (segments, unmatched) = segment_views_by(req.reading, &c, self.confidence)
            .with_context(|| format!("Mitsume conversion of {:?}", req.reading))?;
        self.segments += segments.len() as u64;
        self.unmatched += unmatched as u64;
        Ok(response(&c, segments))
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        let c = self.conv.convert("", reading, K)?;
        Ok(spans(&segment_views_by(reading, &c, self.confidence)?.0))
    }
}
