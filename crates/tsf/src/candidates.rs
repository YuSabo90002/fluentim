//! What the candidate window of candidate mode shows: every candidate, the
//! selected one and the reading of its range, paged as fcitx5 pages them
//! (crates/fcitx5/cpp/engine.cpp): [`PAGE_SIZE`] rows, no labels (digits are
//! typed as text), the page holding the selected candidate.

use std::ops::Range;

use fluentim_input::Candidates;

/// Rows per page (fcitx5's `kPageSize`).
pub const PAGE_SIZE: usize = 9;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CandidateView {
    /// Every candidate, one or more.
    pub items: Vec<String>,
    /// The selected candidate, `< items.len()`.
    pub cursor: usize,
    /// Reading of the selected candidate's range (hiragana, no marks).
    pub range: String,
}

impl CandidateView {
    /// From the machine's candidate list; `None` when it has no candidate or
    /// the cursor is out of range (nothing is shown then, as in fcitx5).
    pub fn new(c: &Candidates) -> Option<CandidateView> {
        (c.cursor < c.items.len())
            .then(|| CandidateView { items: c.items.clone(), cursor: c.cursor, range: c.range.clone() })
    }

    /// The page holding the selected candidate.
    pub fn page(&self) -> usize {
        self.cursor / PAGE_SIZE
    }

    pub fn page_count(&self) -> usize {
        self.items.len().div_ceil(PAGE_SIZE)
    }

    /// The candidates (absolute indices) of the shown page.
    pub fn page_items(&self) -> Range<usize> {
        let start = self.page() * PAGE_SIZE;
        start..(start + PAGE_SIZE).min(self.items.len())
    }

    /// The first candidate of every page (`ITfCandidateListUIElement::GetPageIndex`).
    pub fn page_starts(&self) -> Vec<u32> {
        (0..self.page_count()).map(|p| (p * PAGE_SIZE) as u32).collect()
    }

    /// The candidate on row `row` (0-based) of the shown page.
    pub fn item_at_row(&self, row: usize) -> Option<usize> {
        let r = self.page_items();
        (row < r.len()).then(|| r.start + row)
    }

    /// The line above the candidates: the reading, and the page (`2/3`) when
    /// there is more than one.
    pub fn header(&self) -> String {
        if self.page_count() > 1 {
            format!("{}  {}/{}", self.range, self.page() + 1, self.page_count())
        } else {
            self.range.clone()
        }
    }
}
