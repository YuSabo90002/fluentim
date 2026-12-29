//! fluentim-rule: the judgment layer and the core of the implicit-commit rule.
//!
//! - [`judge`] holds the judgment seam: [`Request`], [`FixedSpan`], [`SpanCandidate`],
//!   [`SegmentView`], [`Response`] and the [`Judge`] trait.
//! - [`logic`] holds the pure helpers of the judgment.
//! - [`rule`] is the decision-condition section and the left-to-right flush loop,
//!   plus `PERIODS` and `COMMAS`. [`Judgment`] selects the margin judgment
//!   ([`hold_reasons`]) or the depth-aware marginal judgment
//!   ([`marginal_hold_reasons`], thresholds `RuleConfig::rho`). The number of decided-input segments to the right
//!   is counted by the caller and passed in.
//!
//! Further modules (the existing names and the [`RuleConfig`] defaults do not
//! change):
//!
//! - [`punct`]: the punctuation set [`PUNCT`] and [`attach_punct`],
//!   which attaches punctuation to the preceding segment so it is not counted as a
//!   segment of its own.
//! - [`stable`]: boundary stability K, [`bound`], [`carry_survival`] and
//!   [`stable_counts`]; `stable:1` counts the same as `eng`.
//! - [`values`]: the value checks of the
//!   config.txt settings (hold `1..=4`, K at least 1, `punct`, nats).
//!
//! Also (the existing names and [`Judge::judge`] do not change):
//! [`Judge::judge_spelled`], which judges with English spellings as candidates
//! of their spans. Its default is `judge`; a converter that uses the spellings
//! overrides it (the Mitsume judge of fluentim-mitsume).
//!
//! The judges themselves live in the converters' crates (fluentim-mitsume);
//! the earlier dictionary converter with zenz that this crate held was removed in
//! M008 T012.
//!
//! None of these modules reads or writes files, the network or processes.

pub mod judge;
pub mod logic;
pub mod punct;
pub mod rule;
pub mod stable;
pub mod values;

pub use judge::{Commit, CommitPiece, FixedSpan, Judge, Learned, LearnedFiles, Request, Response, SegmentView, SpanCandidate, UserWord};
pub use rule::{
    COMMAS, Conditions, Counting, HoldReason, Judgment, PERIODS, RHO_BUCKETS, RuleConfig, depth_bucket, flush_count,
    hold_reasons, is_period, marginal_hold_reasons, right_counts,
};
pub use punct::{Attached, PUNCT, Punct, attach_punct, is_punct, parse_punct};
pub use stable::{Bound, bound, carry_survival, stable_counts};
pub use values::{HOLD_MAX, check_hold, check_nats, parse_stable_k};
