//! fluentim-rule: the judgment layer and the core of the implicit-commit rule.
//!
//! - [`engine`] judges a reading with the system dictionary and the zenz model
//!   ([`Engine::load`] takes the dictionary and model paths; [`Engine::load_with`]
//!   also takes the own runtime's options).
//! - [`judge`] holds the judgment seam: [`Request`], [`FixedSpan`], [`SpanCandidate`],
//!   [`SegmentView`], [`Response`] and the [`Judge`] trait.
//! - [`logic`] holds the pure helpers of the judgment.
//! - [`rule`] is the decision-condition section and the left-to-right flush loop,
//!   plus `PERIODS` and `COMMAS`. The number of decided-input segments to the right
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
//! Also (the existing names, [`Engine::load`] and [`Judge::judge`] do
//! not change): [`Judge::judge_spelled`], which judges with English spellings as
//! candidates of their spans. Its default is `judge`; only [`Engine`]
//! uses the spellings, and only when a caller passes them.
//!
//! None of these modules reads or writes files, the network or processes.

pub mod engine;
pub mod judge;
pub mod logic;
pub mod punct;
pub mod rule;
pub mod stable;
pub mod values;

pub use engine::{Engine, EngineOptions, EngineStats, HOMOPHONE_CAP, MEMO_CAP, SEGMENT_CANDS_CAP, ScoreCall};
pub use judge::{FixedSpan, Judge, Request, Response, SegmentView, SpanCandidate};
pub use rule::{
    COMMAS, Conditions, Counting, HoldReason, PERIODS, RuleConfig, flush_count, hold_reasons, is_period, right_counts,
};
pub use punct::{Attached, PUNCT, Punct, attach_punct, is_punct, parse_punct};
pub use stable::{Bound, bound, carry_survival, stable_counts};
pub use values::{HOLD_MAX, check_hold, check_nats, parse_stable_k};

/// `Engine` moves to the IME's worker thread.
const _: () = {
    const fn assert_send<T: Send>() {}
    assert_send::<Engine>();
};
