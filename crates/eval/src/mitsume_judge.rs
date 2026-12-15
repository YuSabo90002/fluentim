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
//! (the primitive of [`crate::golden`]): per call the context and reading
//! (u32 LE byte length, UTF-8 bytes), the candidate count and each
//! candidate's text and `f32::to_bits`, the segment count and each segment's
//! start and end (u32 LE), surface, alternative count and each alternative's
//! text and score bits, then the DAG edge count and each edge's start, end,
//! surface and `attn_marginal` bits. Counts are u32 LE.

use std::time::Duration;

use anyhow::{Context, bail};
use fluentim_rule::{Judge, Request, Response, SegmentView, SpanCandidate};

use crate::golden::Fnv1a;
use crate::mitsume::{Converted, Mitsume};

/// Whole candidates kept per conversion.
pub const K: usize = 10;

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
    let offsets = byte_offsets(reading);
    c.segments
        .iter()
        .map(|seg| {
            let (start, end) = byte_span(&offsets, seg.start, seg.end, reading)?;
            let margin = match seg.alternatives.as_slice() {
                [a, b, ..] => (a.1 - b.1) as f64,
                _ => f64::INFINITY,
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
            })
        })
        .collect()
}

fn spans(views: &[SegmentView]) -> Vec<SpanCandidate> {
    views.iter().map(|v| SpanCandidate { start: v.start, end: v.end, surface: v.surface.clone() }).collect()
}

impl Judge for MitsumeJudge {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        if !req.fixed.is_empty() {
            bail!("Mitsume cannot judge a request with {} fixed span(s)", req.fixed.len());
        }
        if let Some(cut) = req.cut {
            if cut != req.reading.len() {
                bail!("Mitsume cannot judge a request cut at {cut} of a {}-byte reading", req.reading.len());
            }
        }
        let c = self.convert(req.left_context, req.reading)?;
        let segments = segment_views(req.reading, &c).with_context(|| format!("Mitsume conversion of {:?}", req.reading))?;
        let draft = spans(&segments);
        Ok(Response {
            segments,
            draft,
            fallback_used: false,
            surviving_candidates: c.candidates.len(),
            memo: false,
            elapsed: Duration::ZERO,
            length_bound: false,
        })
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        let c = self.convert("", reading)?;
        Ok(spans(&segment_views(reading, &c)?))
    }
}
