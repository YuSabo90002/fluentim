//! Local learning of the fcitx5 layer (issue #4): which commits the judge learns.
//!
//! Each input context has its own [`logging::Recorder`](crate::logging::Recorder)
//! for learning, gated like the input log with `learn` in place of `log`
//! ([`crate::config::Settings::learn_gate`]): nothing is learned in a password,
//! sensitive, terminal or disabled field, an excluded application, the XIM
//! frontend or an unknown application (unless the log keys allow those), nor
//! from a preedit typed while learning was off. [`Tracker::commits`] turns the
//! events that pass into [`Commit`]s for the worker:
//!
//! - every flushed piece, except an English word (flushed as its spelling);
//! - a piece is `chosen` when the user picked it: a candidate other than the
//!   judged one ([`LogEvent::Reselect`], right before its flush), or the range
//!   last fixed in edit mode ([`LogEvent::EditEnd`] with that reading);
//! - a boundary ends the commit (one sentence of the commit stream) and forgets
//!   the ranges fixed in edit mode.
//!
//! Nothing here writes or prints typed text.

use fluentim_input::LogEvent;
use fluentim_rule::{Commit, CommitPiece};

/// The learning state of one input context.
#[derive(Debug, Default)]
pub struct Tracker {
    /// Readings of ranges fixed in edit mode, not yet flushed.
    corrected: Vec<String>,
    /// The next flush follows a reselection.
    reselected: bool,
}

impl Tracker {
    /// A boundary without the machine (focus out or click with an empty
    /// preedit): forgets the ranges fixed in edit mode.
    pub fn boundary(&mut self) {
        self.corrected.clear();
        self.reselected = false;
    }

    /// The commits in `events` (those that passed the learning gate), in order.
    pub fn commits(&mut self, events: &[LogEvent]) -> Vec<Commit> {
        let mut out = Vec::new();
        let mut current = Commit::default();
        for ev in events {
            match ev {
                LogEvent::Reselect { english, .. } => self.reselected = !english,
                LogEvent::EditEnd { reading } if !reading.is_empty() => self.corrected.push(reading.clone()),
                LogEvent::Flush(p) => {
                    let reselected = std::mem::take(&mut self.reselected);
                    if p.english {
                        continue;
                    }
                    let fixed = self.corrected.iter().position(|r| *r == p.reading).map(|i| self.corrected.remove(i));
                    current.pieces.push(CommitPiece {
                        reading: p.reading.clone(),
                        surface: p.surface.clone(),
                        chosen: reselected || fixed.is_some(),
                    });
                }
                LogEvent::Boundary(_) => {
                    if !current.pieces.is_empty() {
                        out.push(std::mem::take(&mut current));
                    }
                    self.corrected.clear();
                    self.reselected = false;
                }
                _ => {}
            }
        }
        if !current.pieces.is_empty() {
            out.push(current);
        }
        out
    }
}
