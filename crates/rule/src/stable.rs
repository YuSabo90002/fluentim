//! Boundary stability K (`stable:K`, sekkai M005 SC2, E2): an engine segment to the
//! right of a flush candidate counts as an input segment once its boundaries have
//! survived `K - 1` reflected judgments in a row. Which judgments count (the IME: each
//! reflected judgment; tacitype: each keystroke that extends the reading) is the
//! caller's choice.

use std::num::NonZeroU32;

use crate::punct::is_punct;

/// The boundaries of a segment, with trailing [`crate::PUNCT`] removed from the end so
/// that attaching a comma does not reset its survival count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Bound {
    pub start: usize,
    pub core_end: usize,
}

/// The [`Bound`] of a segment. `start` and `end` are in coordinates that flushing does
/// not move (the caller adds the bytes flushed so far); `core_end` is `end` minus the
/// bytes of the run of [`crate::PUNCT`] at the end of `reading`.
pub fn bound(start: usize, end: usize, reading: &str) -> Bound {
    let tail: usize = reading.chars().rev().take_while(|&c| is_punct(c)).map(char::len_utf8).sum();
    Bound { start, core_end: end - tail }
}

/// Survival counts of `now` (same length): the count of an equal [`Bound`] in `prev`
/// plus one, or 0 when none. A change of surface does not reset it. `prev` holds the
/// bounds and counts of the previous reflected judgment.
pub fn carry_survival(prev: &[(Bound, u32)], now: &[Bound]) -> Vec<u32> {
    now.iter()
        .map(|b| prev.iter().find(|(p, _)| p == b).map_or(0, |&(_, c)| c.saturating_add(1)))
        .collect()
}

/// For each of the n segments, the number of segments `j` with `i < j < n - 1` (right
/// of the flush candidate, the rightmost one still being typed excluded) whose
/// `survival[j] + 1 >= k`. The candidate's own count does not matter. With `k = 1` this
/// equals [`crate::right_counts`]`(n, Counting::Eng)`.
pub fn stable_counts(survival: &[u32], k: NonZeroU32) -> Vec<usize> {
    let n = survival.len();
    let need = k.get() - 1;
    (0..n)
        .map(|i| survival.iter().take(n.saturating_sub(1)).skip(i + 1).filter(|&&s| s >= need).count())
        .collect()
}
