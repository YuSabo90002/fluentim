//! Core of the implicit-commit rule: the decision conditions of one judgment
//! ([`hold_reasons`]) and the left-to-right flush ([`flush_count`]).
//!
//! The number of input segments to the right of a segment ("right_done") is counted by
//! the caller and passed in; this crate never counts it from gold boundaries. The IME
//! passes [`Counting::Eng`]. Period-class forcing, the commit log and
//! the preedit state belong to the state machine, not here.

use std::collections::BTreeSet;

use crate::judge::{Response, SegmentView};

/// Period-class characters.
pub const PERIODS: &[char] = &['。', '．', '？', '！', '?', '!'];
/// Comma characters.
pub const COMMAS: &[char] = &['、', '，', ','];

/// True when `c` is in [`PERIODS`].
pub fn is_period(c: char) -> bool {
    PERIODS.contains(&c)
}

/// Which hold conditions are on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conditions {
    pub homophones: bool,
    pub reselected: bool,
    pub disagreement: bool,
    pub unknown_word: bool,
}

impl Default for Conditions {
    /// All four conditions on.
    fn default() -> Self {
        Conditions { homophones: true, reselected: true, disagreement: true, unknown_word: true }
    }
}

/// Which cut-off judgment decides the implicit flush.
///
/// [`Judgment::Margin`]: a segment meets the threshold condition when its
/// `margin` reaches `threshold_nats`, and the leading met run flushes while
/// each segment has `hold` input segments to its right ([`hold_reasons`],
/// [`flush_count`]). [`Judgment::Marginal`]: a segment meets the threshold
/// condition when its per-segment statistic `marginal` reaches the threshold
/// of its right-context depth, `rho[min(d, 3)]`, and the leading met run
/// flushes with no `hold` requirement; the last segment of the response never
/// meets it ([`marginal_hold_reasons`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judgment {
    Margin,
    Marginal,
}

/// The number of right-context depth buckets of [`RuleConfig::rho`]: depths
/// 0, 1, 2 and 3 or more.
pub const RHO_BUCKETS: usize = 4;

/// The [`RuleConfig::rho`] index of right-context depth `d`: `min(d, 3)`.
pub fn depth_bucket(d: usize) -> usize {
    d.min(RHO_BUCKETS - 1)
}

/// Rule parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuleConfig {
    /// Confidence threshold on the segment margin (nats).
    pub threshold_nats: f64,
    /// A homophone gap at or below this is a strong homophone (nats).
    pub strong_nats: f64,
    /// Input segments needed to the right of a segment before it flushes.
    pub hold: usize,
    /// Right context used by the homophone condition.
    pub right_context: usize,
    pub conditions: Conditions,
    /// The cut-off judgment ([`Judgment`]).
    pub judgment: Judgment,
    /// Under [`Judgment::Marginal`], the raw-statistic threshold of each
    /// right-context depth bucket 0, 1, 2 and 3 or more, indexed by
    /// [`depth_bucket`]; a value above 1.0 means "never at that depth".
    /// Unused under [`Judgment::Margin`].
    pub rho: [f64; 4],
    /// Under [`Judgment::Marginal`], also require `margin >= threshold_nats`.
    pub marginal_with_gap: bool,
}

impl Default for RuleConfig {
    /// Threshold 3.0, strong 1.39, hold 3, right context 3, all conditions on,
    /// the margin judgment, rho 1.0 at every depth, no gap under the marginal
    /// judgment.
    fn default() -> Self {
        RuleConfig {
            threshold_nats: 3.0,
            strong_nats: 1.39,
            hold: 3,
            right_context: 3,
            conditions: Conditions::default(),
            judgment: Judgment::Margin,
            rho: [1.0; 4],
            marginal_with_gap: false,
        }
    }
}

/// Why a segment does not meet the decision conditions in one judgment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HoldReason {
    Threshold,
    Homophones,
    Reselected,
    Disagreement,
    UnknownWord,
    /// The prompt passed the scorer's length bound ([`Response::length_bound`]); the
    /// segment was not judged.
    LengthBound,
}

/// The hold reasons of each segment of `resp`, in segment order (same length as
/// `resp.segments`). An empty list means the segment meets the decision conditions in
/// this judgment. `reselected` and `instant` are looked up by segment reading; an
/// `instant` reading skips the threshold and the homophone conditions. Every segment of
/// a [`Response::length_bound`] response gets exactly `[HoldReason::LengthBound]`.
pub fn hold_reasons(
    resp: &Response,
    cfg: &RuleConfig,
    reselected: &BTreeSet<String>,
    instant: &BTreeSet<String>,
) -> Vec<Vec<HoldReason>> {
    reasons_by(resp, cfg, reselected, instant, |_, v, instant| instant || v.margin >= cfg.threshold_nats)
}

/// [`hold_reasons`] under [`Judgment::Marginal`], whatever `cfg.judgment`
/// says: segment `i` meets the threshold condition when its reading is
/// `instant`, or when `marginal >= cfg.rho[depth_bucket(depth[i])]` (and,
/// with `cfg.marginal_with_gap`, also `margin >= cfg.threshold_nats`). The
/// last segment of `resp` never meets it, and neither does a segment without
/// a `depth` entry. A NaN `marginal` never reaches a threshold. Every other
/// condition (homophones, reselected, disagreement, unknown word, length
/// bound) is exactly as in [`hold_reasons`].
///
/// `depth[i]` is the caller's right-context count of segment `i`
/// ([`right_counts`] with [`Counting::Eng`], or [`crate::stable_counts`]).
pub fn marginal_hold_reasons(
    resp: &Response,
    cfg: &RuleConfig,
    reselected: &BTreeSet<String>,
    instant: &BTreeSet<String>,
    depth: &[usize],
) -> Vec<Vec<HoldReason>> {
    let n = resp.segments.len();
    reasons_by(resp, cfg, reselected, instant, |i, v, instant| {
        if i + 1 >= n {
            return false;
        }
        if instant {
            return true;
        }
        let Some(&d) = depth.get(i) else {
            return false;
        };
        v.marginal >= cfg.rho[depth_bucket(d)] && (!cfg.marginal_with_gap || v.margin >= cfg.threshold_nats)
    })
}

/// The hold reasons of each segment of `resp`, with `met(i, segment,
/// instant)` deciding the threshold condition.
fn reasons_by(
    resp: &Response,
    cfg: &RuleConfig,
    reselected: &BTreeSet<String>,
    instant: &BTreeSet<String>,
    met: impl Fn(usize, &SegmentView, bool) -> bool,
) -> Vec<Vec<HoldReason>> {
    if resp.length_bound {
        return resp.segments.iter().map(|_| vec![HoldReason::LengthBound]).collect();
    }
    let c = cfg.conditions;
    let n = resp.segments.len();
    resp.segments
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let instant = instant.contains(&v.reading);
            let mut reasons = Vec::new();
            if !met(i, v, instant) {
                reasons.push(HoldReason::Threshold);
            }
            let right_available = cfg.right_context.min(n - 1 - i);
            if c.homophones && !instant && v.homophone_gap <= cfg.strong_nats && right_available < 1 {
                reasons.push(HoldReason::Homophones);
            }
            if c.reselected && reselected.contains(&v.reading) {
                reasons.push(HoldReason::Reselected);
            }
            if c.disagreement && !v.agree {
                reasons.push(HoldReason::Disagreement);
            }
            if c.unknown_word && v.unknown {
                reasons.push(HoldReason::UnknownWord);
            }
            reasons
        })
        .collect()
}

/// How the caller counts the input segments to the right of each engine segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counting {
    /// Engine segments to the right, excluding the rightmost one (still being typed).
    Eng,
    /// Every engine segment to the right, the rightmost included.
    EngAll,
}

/// For each of `n_segments` engine segments, the number of input segments to its right.
///
/// [`Counting::Eng`] (what the IME passes) does not count the rightmost
/// engine segment, which is still being typed: position `i` gets
/// `n_segments.saturating_sub(i + 2)`. Counting the rightmost segment as input
/// ([`Counting::EngAll`], `n_segments - 1 - i`) is one more everywhere but the
/// rightmost position (evidence-pitfalls: counted that way, 96 % of flushes lack three
/// completed segments to the right).
pub fn right_counts(n_segments: usize, counting: Counting) -> Vec<usize> {
    (0..n_segments)
        .map(|i| match counting {
            Counting::Eng => n_segments.saturating_sub(i + 2),
            Counting::EngAll => n_segments - 1 - i,
        })
        .collect()
}

/// Number of leading segments that flush: from the left, while `ready[i]` and
/// `right_done[i] >= hold`. Stops at the first segment that fails; nothing to its right
/// flushes. `right_done` is counted by the caller. With slices of
/// different lengths, only the shorter length is considered.
pub fn flush_count(ready: &[bool], right_done: &[usize], hold: usize) -> usize {
    ready.iter().zip(right_done).take_while(|&(&ok, &r)| ok && r >= hold).count()
}
