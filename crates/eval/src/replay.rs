//! Synchronous replay of typed lines through the IME's state machine.
//!
//! The IME (`crates/fcitx5`) hands each [`fluentim_input::JudgeTicket`] to a
//! worker thread, which calls `judge.judge_spelled(&ticket.request(),
//! &ticket.spellings)` and reflects the response with `apply_judgment`; a
//! response that arrives after the next keystroke is dropped. Here the same
//! calls run on the calling thread right after every keystroke, until the
//! machine asks for no further judgment, so no judgment is ever late and the
//! result does not depend on machine speed.

use std::path::Path;

use anyhow::Context;
use fluentim_input::{InputConfig, InputMachine, Key};
use fluentim_rule::{Engine, EngineOptions, Judge, ScorerKind};

use crate::cli::Model;

/// What one typed line produced.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineRun {
    /// The text taken with `take_commit()` after each typed key, in key order
    /// (entry `i` after key `i + 1`); empty when that key flushed nothing.
    pub commits: Vec<String>,
    /// The text the final Enter flushed.
    pub final_commit: String,
    /// Keys handed to the machine: every typed key and the final Enter.
    pub keystrokes: u64,
    /// Judgments asked of the judge.
    pub judgments: u64,
    /// Judgments whose `apply_judgment` returned false (expected 0: nothing
    /// changes the machine between the ticket and the response).
    pub dropped: u64,
}

impl LineRun {
    /// Everything the line committed, the final Enter included.
    pub fn committed(&self) -> String {
        let mut s: String = self.commits.concat();
        s.push_str(&self.final_commit);
        s
    }
}

/// Judges every pending ticket of `m` on this thread, as the IME's worker
/// would, and counts the judgments and the dropped ones.
fn judge_pending(m: &mut InputMachine, judge: &mut dyn Judge, run: &mut LineRun) -> anyhow::Result<()> {
    while let Some(ticket) = m.judge_ticket() {
        run.judgments += 1;
        let resp = judge
            .judge_spelled(&ticket.request(), &ticket.spellings)
            .with_context(|| format!("judgment of a {}-byte reading", ticket.reading.len()))?;
        if !m.apply_judgment(&ticket, &resp) {
            // The same ticket would come back forever.
            run.dropped += 1;
            break;
        }
    }
    Ok(())
}

/// Types `keys` (printable ASCII) into a fresh machine with `cfg`, judging
/// after every key, then presses Enter.
pub fn replay_keys(judge: &mut dyn Judge, cfg: InputConfig, keys: &str) -> anyhow::Result<LineRun> {
    let mut m = InputMachine::with_config(cfg);
    let mut run = LineRun::default();
    for c in keys.chars() {
        m.handle(Key::Char(c));
        run.keystrokes += 1;
        judge_pending(&mut m, judge, &mut run)?;
        run.commits.push(m.take_commit());
    }
    m.handle(Key::Enter);
    run.keystrokes += 1;
    run.final_commit = m.take_commit();
    Ok(run)
}

/// Loads the engine the way the IME does: `system.dict` and the model's
/// directory under `assets`, `EngineOptions::default()`, with the scorer
/// `scorer` (`runtime` sets up the own runtime and is ignored for
/// sweet-zenz).
pub fn load_engine(
    assets: &Path,
    model: Model,
    scorer: ScorerKind,
    runtime: fluentim_runtime::Options,
) -> anyhow::Result<Engine> {
    let dict = assets.join("system.dict");
    let dir = assets.join(model.dir());
    Engine::load_with(&dict, &dir, EngineOptions::default(), scorer, runtime).context("cannot load the engine")
}
