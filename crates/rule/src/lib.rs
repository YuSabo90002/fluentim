//! sekkai-rule: the judgment layer and the core of the implicit-commit rule, shared by
//! the sekkai IME and the tacitype simulator (sekkai M001 SC7).
//!
//! Provenance: moved from tacitype (MIT), commit `30166d1af442f9ea868471b5ca46ac7c31306e8a`
//! (the last commit that changed `src/engine`; tacitype HEAD
//! `3fa35aafc388b7c059a8f6f8bfd5f0dd73ae5d01`):
//!
//! - [`engine`] is tacitype `src/engine/mod.rs`; only the asset lookup changed
//!   ([`Engine::load`] takes the dictionary and model paths).
//! - [`logic`] is tacitype `src/engine/logic.rs`, unchanged.
//! - [`rule`] is the decision-condition section and the left-to-right flush loop of
//!   tacitype `src/sim/mod.rs` `judge_and_flush`, plus `PERIODS` and `COMMAS`. The
//!   number of decided-input segments to the right is counted by the caller and passed
//!   in (sekkai M001 SC7); the gold-boundary state of tacitype stays in tacitype.
//!
//! Added in sekkai M005 (the existing names and the [`RuleConfig`] defaults do not
//! change):
//!
//! - [`punct`]: the punctuation set [`PUNCT`] (sekkai M005 E10) and [`attach_punct`],
//!   which attaches punctuation to the preceding segment so it is not counted as a
//!   segment of its own (sekkai M005 SC7, E9).
//! - [`stable`]: boundary stability K, [`bound`], [`carry_survival`] and
//!   [`stable_counts`]; `stable:1` counts the same as `eng` (sekkai M005 E2).
//! - [`values`]: the value checks shared by the tacitype CLI and settings and the
//!   sekkai config.txt (hold `1..=4`, K at least 1, `punct`, nats).
//!
//! Added in sekkai M007 (the existing names, [`Engine::load`] and [`Judge::judge`] do
//! not change): [`Judge::judge_spelled`], which judges with English spellings as
//! candidates of their spans (sekkai M007 E6). Its default is `judge`; only [`Engine`]
//! uses the spellings, and only when a caller passes them.
//!
//! None of these modules reads or writes files, the network or processes.

pub mod engine;
pub mod logic;
pub mod punct;
pub mod rule;
pub mod stable;
pub mod values;

pub use engine::{Engine, EngineOptions, EngineStats, FixedSpan, Judge, Request, Response, SegmentView, SpanCandidate};
pub use rule::{
    COMMAS, Conditions, Counting, HoldReason, PERIODS, RuleConfig, flush_count, hold_reasons, is_period, right_counts,
};
pub use punct::{Attached, PUNCT, Punct, attach_punct, is_punct, parse_punct};
pub use stable::{Bound, bound, carry_survival, stable_counts};
pub use values::{HOLD_MAX, check_hold, check_nats, parse_stable_k};

/// `Engine` moves to the IME's worker thread (sekkai M001 SC7).
const _: () = {
    const fn assert_send<T: Send>() {}
    assert_send::<Engine>();
};
