//! Local learning (issue #4): what the user commits, kept in the pinned engine's
//! two histories, on this machine only.
//!
//! - The confirmed history (`mitsume_core::history::History`, 確定の履歴): every
//!   committed piece as (reading, spelling), with a bonus added to the edges that
//!   spell it in later conversions. A piece the user chose ([`CommitPiece::chosen`])
//!   counts as chosen over the first candidate, which the engine weighs more.
//! - The input history (`mitsume_core::input_history::InputHistory`, 入力履歴):
//!   each commit as one sentence of the commit stream, read by mitsume-v1-nano's
//!   pruner as per-edge features (its `hist_emb_*` tables).
//!
//! Nothing here touches files: [`Learner::snapshot`] gives each history as the
//! engine's own TSV text and [`Learner::load`] takes it back; the caller reads and
//! writes the files. Nothing goes over the network. While learning is off the
//! engine runs with empty histories and the learned ones wait in memory.

use std::path::Path;

use fluentim_rule::{Commit, CommitPiece, Learned};
use mitsume_core::history::{Committed, History};
use mitsume_core::input_history::InputHistory;

use crate::Mitsume;

/// File name of the confirmed history.
pub const HISTORY_FILE: &str = "history.tsv";
/// File name of the input history.
pub const INPUT_HISTORY_FILE: &str = "input-history.tsv";

/// The learning state kept beside the engine.
#[derive(Debug, Default)]
pub struct Learner {
    /// Learning is off: the learned histories, taken out of the engine.
    stash: Option<(History, InputHistory)>,
    /// Something was learned since the last snapshot.
    dirty: bool,
}

/// The trailing characters both texts share that are not kana: the punctuation
/// and spaces flushed with a piece (`、` after `今日は`), which are not part of
/// the word.
fn trim_shared_tail<'a>(reading: &'a str, surface: &'a str) -> (&'a str, &'a str) {
    let (mut r, mut s) = (reading, surface);
    while let (Some(a), Some(b)) = (r.chars().last(), s.chars().last()) {
        if a != b || is_kana(a) {
            break;
        }
        r = &r[..r.len() - a.len_utf8()];
        s = &s[..s.len() - b.len_utf8()];
    }
    (r, s)
}

fn is_kana(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{3096}' | '\u{30A1}'..='\u{30FA}' | 'ー')
}

/// The pieces worth learning, trimmed: a reading of hiragana (and ー) only, and
/// a surface.
fn usable(piece: &CommitPiece) -> Option<(&str, &str, bool)> {
    let (r, s) = trim_shared_tail(&piece.reading, &piece.surface);
    let kana = !r.is_empty() && r.chars().all(|c| matches!(c, '\u{3041}'..='\u{3096}' | 'ー'));
    (kana && !s.is_empty() && !s.chars().any(char::is_whitespace)).then_some((r, s, piece.chosen))
}

impl Learner {
    /// Whether learning is on.
    pub fn on(&self) -> bool {
        self.stash.is_none()
    }

    /// Learns `commit` into the engine's histories (nothing while off). Returns
    /// whether anything was learned.
    pub fn learn(&mut self, m: &mut Mitsume, commit: &Commit) -> bool {
        if !self.on() {
            return false;
        }
        let pieces: Vec<(&str, &str, bool)> = commit.pieces.iter().filter_map(usable).collect();
        if pieces.is_empty() {
            return false;
        }
        let reading: String = pieces.iter().map(|p| p.0).collect();
        let mut at = 0;
        let segments: Vec<Committed> = pieces
            .iter()
            .map(|&(r, s, chosen)| {
                let start = at;
                at += r.chars().count();
                Committed { start, end: at, surface: s.to_string(), chosen }
            })
            .collect();
        let engine = &mut m.rt.engine;
        // A piece the lattice cannot spell is refused by the engine; the rest of
        // the input history still learns the sentence.
        let _ = engine.commit(&reading, &segments, None);
        let pairs: Vec<(&str, &str)> = pieces.iter().map(|&(r, s, _)| (r, s)).collect();
        engine.record_input(&pairs);
        self.dirty = true;
        true
    }

    /// Turns learning on or off.
    pub fn set_on(&mut self, m: &mut Mitsume, on: bool) {
        let engine = &mut m.rt.engine;
        match (self.stash.take(), on) {
            (None, false) => {
                let h = std::mem::replace(engine.history_mut(), History::new());
                let i = std::mem::replace(engine.input_history_mut(), InputHistory::new());
                self.stash = Some((h, i));
            }
            (Some((h, i)), true) => {
                engine.set_history(h);
                engine.set_input_history(i);
            }
            (stash, _) => self.stash = stash,
        }
    }

    /// Replaces the histories with the files' texts (`None`: no file). Returns
    /// a warning per file that does not parse (that history starts empty).
    pub fn load(&mut self, m: &mut Mitsume, history: Option<&str>, input: Option<&str>) -> Vec<String> {
        let mut warnings = Vec::new();
        let h = match history.map(|t| History::parse(t, Path::new(HISTORY_FILE))) {
            Some(Ok(h)) => h,
            Some(Err(e)) => {
                warnings.push(format!("{HISTORY_FILE} を読めないので空から始めます: {e}"));
                History::new()
            }
            None => History::new(),
        };
        let i = match input.map(|t| InputHistory::parse(t, Path::new(INPUT_HISTORY_FILE))) {
            Some(Ok(i)) => i,
            Some(Err(e)) => {
                warnings.push(format!("{INPUT_HISTORY_FILE} を読めないので空から始めます: {e}"));
                InputHistory::new()
            }
            None => InputHistory::new(),
        };
        match &mut self.stash {
            Some(stash) => *stash = (h, i),
            None => {
                m.rt.engine.set_history(h);
                m.rt.engine.set_input_history(i);
            }
        }
        self.dirty = false;
        warnings
    }

    /// Both histories as their files, when something was learned since the last
    /// call; `None` otherwise and while off.
    pub fn snapshot(&mut self, m: &Mitsume) -> Option<Learned> {
        if !self.dirty || !self.on() {
            return None;
        }
        self.dirty = false;
        let engine = &m.rt.engine;
        Some(vec![
            (HISTORY_FILE, engine.history().to_tsv()),
            (INPUT_HISTORY_FILE, engine.input_history().to_tsv()),
        ])
    }

    /// Items in the confirmed history and the input history in use (both 0 while off).
    pub fn sizes(&self, m: &Mitsume) -> (usize, usize) {
        (m.rt.engine.history().len(), m.rt.engine.input_history().len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(r: &str, s: &str) -> CommitPiece {
        CommitPiece { reading: r.into(), surface: s.into(), chosen: false }
    }

    #[test]
    fn punctuation_flushed_with_a_piece_is_trimmed() {
        assert_eq!(trim_shared_tail("きょうは、", "今日は、"), ("きょうは", "今日は"));
        assert_eq!(trim_shared_tail("あめ。", "雨。"), ("あめ", "雨"));
        assert_eq!(trim_shared_tail("うさぎ", "うさぎ"), ("うさぎ", "うさぎ"));
    }

    #[test]
    fn only_kana_readings_with_a_surface_are_used() {
        assert_eq!(usable(&piece("きょうは、", "今日は、")), Some(("きょうは", "今日は", false)));
        assert_eq!(usable(&piece("。", "。")), None);
        assert_eq!(usable(&piece("test", "test ")), None);
        assert_eq!(usable(&piece("あ\u{3000}", "亜\u{3000}")), Some(("あ", "亜", false)));
        assert_eq!(usable(&piece("あ\u{3000}い", "亜\u{3000}胃")), None);
        assert_eq!(usable(&piece("", "")), None);
    }
}
