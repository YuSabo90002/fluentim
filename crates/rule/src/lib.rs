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

pub mod engine;
pub mod logic;
pub mod rule;

pub use engine::{Engine, EngineOptions, EngineStats, FixedSpan, Judge, Request, Response, SegmentView, SpanCandidate};
pub use rule::{
    COMMAS, Conditions, Counting, HoldReason, PERIODS, RuleConfig, flush_count, hold_reasons, is_period, right_counts,
};

/// `Engine` moves to the IME's worker thread (sekkai M001 SC7).
const _: () = {
    const fn assert_send<T: Send>() {}
    assert_send::<Engine>();
};
