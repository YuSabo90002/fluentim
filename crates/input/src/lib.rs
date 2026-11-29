//! sekkai-input: the minimal implicit-commit state machine of sekkai M001.
//!
//! The machine keeps the typed keystrokes as the source of truth and computes the
//! reading and the preedit from them (design memo "操作体系"). It never calls the
//! judge itself: [`InputMachine::judge_ticket`] hands out a request, and the caller
//! (the fcitx5 worker thread, or a mock judge in tests) returns the result through
//! [`InputMachine::apply_judgment`]. A result for an older reading is dropped.
//!
//! Flushing (sekkai M001 SC4, SC6, N3) happens only in these places:
//!
//! - a judgment: the leading segments that meet the decision conditions
//!   ([`sekkai_rule::hold_reasons`]) and have `hold` input segments to their right,
//!   counted with [`Counting::Eng`] ([`sekkai_rule::flush_count`]); not while a period
//!   is in the reading;
//! - the keystroke (Char or Space) after a period-class character: everything up to
//!   the period;
//! - Enter, [`InputMachine::commit_all`] and [`InputMachine::reset`]: everything.
//!
//! No other trigger (preedit length, segment count, time, keystroke count) flushes.
//! This crate does no file, network or process I/O (sekkai M001 N4).
//!
//! # Punctuation (sekkai M005 SC7, E9, E10)
//!
//! With [`Punct::Attach`] (the default), each reflected judgment re-attaches the
//! punctuation of [`sekkai_rule::PUNCT`] to the preceding segment
//! ([`sekkai_rule::attach_punct`]) before the decision conditions, the display, the
//! counting and the flush: a comma flushes with the segment before it and never counts
//! as an input segment to the right. Punctuation with no preceding segment in the
//! preedit (the segment before it already flushed) flushes at once: on the keystroke
//! when the reading is punctuation only, otherwise at the first reflected judgment.
//! After a period the next keystroke first flushes up to the period as before (sekkai
//! M001 SC6); a punctuation keystroke then has no preceding segment and flushes too
//! (「！？」: 「！」 with the text before it, then 「？」 at once). With
//! [`Punct::Count`] the engine segments are used as they are (M004).
//!
//! # Boundary stability K (sekkai M005 SC4)
//!
//! [`InputConfig::stable_k`] = 1 counts [`Counting::Eng`]. With K > 1 an engine segment
//! right of a flush candidate (the rightmost excluded) counts as an input segment once
//! its boundaries ([`sekkai_rule::bound`], in coordinates that flushing does not move)
//! survived K - 1 reflected judgments in a row ([`sekkai_rule::carry_survival`],
//! [`sekkai_rule::stable_counts`]). Only a judgment that [`InputMachine::apply_judgment`]
//! reflects (returns true) counts; a stale result or one that does not cover the
//! reading does not. The re-judgment requested without a keystroke after a flush counts
//! when it is reflected. [`InputMachine::set_config`] keeps the counts.
//!
//! This differs from tacitype's `stable:K`, which counts one judgment per keystroke
//! that extends the reading, in two directions (evidence-pitfalls): the IME counts
//! more judgments (the re-judgment after a flush, a judgment after BackSpace, a
//! re-request after a configuration change), and fewer (keystrokes whose judgment was
//! superseded before it came back, and keystrokes that do not change the reading, are
//! not counted). The same K is therefore not exactly the same rule in both.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use sekkai_rule::{
    Bound, Counting, Request, Response, RuleConfig, SegmentView, attach_punct, bound, carry_survival, flush_count,
    hold_reasons, is_period, is_punct, right_counts, stable_counts,
};
pub use sekkai_rule::Punct;
use sweet_engine::romaji::Composer;

/// What the Space key inserts into the preedit and the reading. Full width, the form
/// sweet-zenz's prompt uses for a space.
pub const SPACE: char = '\u{3000}';

/// Longest left context kept from the commit log, in characters (sweet-zenz cuts it to
/// 40 itself).
const LEFT_CONTEXT_CHARS: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// A printable ASCII character other than the space.
    Char(char),
    Space,
    Enter,
    Backspace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    /// A decided segment, shown as its surface.
    Decided,
    /// A held segment or a not yet judged reading, shown as hiragana.
    Pending,
    /// Unresolved romaji at the end, shown as typed.
    Romaji,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preedit {
    pub text: String,
    pub caret: usize,
    pub spans: Vec<(usize, usize, SpanKind)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JudgeTicket {
    pub generation: u64,
    pub reading: String,
    pub left_context: String,
    pub right_context: usize,
}

impl JudgeTicket {
    pub fn request(&self) -> Request<'_> {
        Request {
            left_context: &self.left_context,
            reading: &self.reading,
            fixed: &[],
            right_context: self.right_context,
            detect: false,
            cut: Some(self.reading.len()),
        }
    }
}

/// Configuration of the state machine (sekkai M005 E8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputConfig {
    pub rule: RuleConfig,
    pub punct: Punct,
    /// Boundary stability K; 1 is counting `eng` (engine segments to the right, the
    /// rightmost excluded).
    pub stable_k: NonZeroU32,
}

impl Default for InputConfig {
    /// `RuleConfig::default()`, `Punct::Attach`, `stable_k` 1.
    fn default() -> Self {
        InputConfig { rule: RuleConfig::default(), punct: Punct::Attach, stable_k: NonZeroU32::MIN }
    }
}

/// One judged segment of the current reading.
#[derive(Clone, Debug)]
struct Seg {
    start: usize,
    end: usize,
    reading: String,
    surface: String,
    /// Met the decision conditions in its judgment (period forcing is applied on top,
    /// from the current reading).
    decided: bool,
}

pub struct InputMachine {
    cfg: InputConfig,
    /// Bytes of reading flushed so far: added to reading positions, they give the
    /// coordinates that flushing does not move.
    flushed: usize,
    /// Bounds (in those coordinates) and survival counts of the segments of the last
    /// reflected judgment.
    survival: Vec<(Bound, u32)>,
    /// Kana at the start of the reading that no longer maps to keystrokes (only after a
    /// flush cut a single table row in two; see `drop_reading_prefix`).
    head: String,
    /// Keystrokes: printable ASCII and [`SPACE`].
    keys: String,
    /// Judged segments covering a prefix of the current reading, left to right.
    segs: Vec<Seg>,
    /// Bumped whenever the reading changes.
    generation: u64,
    /// Generation the current `segs` were judged at.
    judged: Option<u64>,
    /// The reading at `generation`.
    reading: String,
    /// Commit log: what this machine flushed since the last focus change.
    log: String,
    /// Flushed text not yet taken by `take_commit`.
    out: String,
}

const _: () = {
    const fn assert_send<T: Send>() {}
    assert_send::<InputMachine>();
};

fn compose(keys: &str) -> Composer {
    let mut c = Composer::new();
    for ch in keys.chars() {
        c.push(ch);
    }
    c
}

impl InputMachine {
    /// Same as [`InputMachine::with_config`] with `rule = cfg` and the other fields at
    /// their defaults.
    pub fn new(cfg: RuleConfig) -> InputMachine {
        InputMachine::with_config(InputConfig { rule: cfg, ..InputConfig::default() })
    }

    pub fn with_config(cfg: InputConfig) -> InputMachine {
        InputMachine {
            cfg,
            flushed: 0,
            survival: Vec::new(),
            head: String::new(),
            keys: String::new(),
            segs: Vec::new(),
            generation: 0,
            judged: None,
            reading: String::new(),
            log: String::new(),
            out: String::new(),
        }
    }

    pub fn handle(&mut self, key: Key) -> bool {
        match key {
            Key::Char(c) if !c.is_ascii_graphic() => false,
            Key::Space if !self.is_active() => false,
            Key::Char(_) | Key::Space => {
                // sekkai M001 SC6: the keystroke after a period flushes up to the period;
                // the keystroke itself starts the new preedit.
                if let Some(end) = self.period_end() {
                    self.flush_prefix(end);
                }
                self.keys.push(match key {
                    Key::Char(c) => c,
                    _ => SPACE,
                });
                self.refresh();
                // sekkai M005 E9: punctuation with no preceding segment flushes at once.
                if self.cfg.punct == Punct::Attach && self.reading.chars().all(is_punct) && !self.reading.is_empty() {
                    let end = self.reading.len();
                    self.flush_prefix(end);
                }
                true
            }
            Key::Enter => {
                if self.is_active() {
                    self.flush_all();
                }
                false
            }
            Key::Backspace => {
                if !self.is_active() {
                    return false;
                }
                if self.keys.pop().is_none() {
                    self.head.pop();
                }
                self.refresh();
                true
            }
        }
    }

    pub fn config(&self) -> InputConfig {
        self.cfg
    }

    /// Replaces the configuration (sekkai M005 E8). The preedit, the flushed text not
    /// yet taken, the commit log and the survival counts are kept and nothing flushes.
    /// A different value bumps the generation, so a judgment still running with the old
    /// configuration is dropped by [`InputMachine::apply_judgment`] and
    /// [`InputMachine::judge_ticket`] asks again for the current reading; the next
    /// reflected judgment uses the new values. The same value does nothing.
    pub fn set_config(&mut self, cfg: InputConfig) {
        if cfg != self.cfg {
            self.cfg = cfg;
            self.generation += 1;
        }
    }

    pub fn take_commit(&mut self) -> String {
        std::mem::take(&mut self.out)
    }

    pub fn preedit(&self) -> Preedit {
        let reading = &self.reading;
        let forced = self.period_end().unwrap_or(0);
        let mut text = String::new();
        let mut spans = Vec::new();
        let mut push = |s: &str, kind: SpanKind| {
            if !s.is_empty() {
                let start = text.len();
                text.push_str(s);
                spans.push((start, text.len(), kind));
            }
        };
        let mut covered = 0;
        for s in &self.segs {
            if s.decided || s.end <= forced {
                push(&s.surface, SpanKind::Decided);
            } else {
                push(&reading[s.start..s.end], SpanKind::Pending);
            }
            covered = s.end;
        }
        if forced > covered {
            push(&reading[covered..forced], SpanKind::Decided);
            covered = forced;
        }
        push(&reading[covered..], SpanKind::Pending);
        let pending = compose(&self.keys);
        push(pending.pending(), SpanKind::Romaji);
        let caret = text.len();
        Preedit { text, caret, spans }
    }

    pub fn commit_all(&mut self) {
        if self.is_active() {
            self.flush_all();
        }
        // Design memo "フォーカス移動 … 確定ログは無効にする".
        self.log.clear();
    }

    /// Same as [`InputMachine::commit_all`]: nothing typed is dropped (sekkai M001 N8).
    pub fn reset(&mut self) {
        self.commit_all();
    }

    pub fn is_active(&self) -> bool {
        !self.head.is_empty() || !self.keys.is_empty()
    }

    pub fn judge_ticket(&self) -> Option<JudgeTicket> {
        if self.reading.is_empty() || self.judged == Some(self.generation) {
            return None;
        }
        let skip = self.log.chars().count().saturating_sub(LEFT_CONTEXT_CHARS);
        let left_context = self.log.chars().skip(skip).collect();
        Some(JudgeTicket {
            generation: self.generation,
            reading: self.reading.clone(),
            left_context,
            right_context: self.cfg.rule.right_context,
        })
    }

    pub fn apply_judgment(&mut self, ticket: &JudgeTicket, resp: &Response) -> bool {
        if ticket.generation != self.generation || ticket.reading != self.reading {
            return false;
        }
        if !covers(&self.reading, resp) {
            return false;
        }
        // sekkai M005 SC7: punctuation goes to the preceding segment before anything else
        // looks at the segments.
        let (lead, segments): (usize, Vec<SegmentView>) = match self.cfg.punct {
            Punct::Attach => {
                let a = attach_punct(&resp.segments);
                (a.lead, a.segments)
            }
            Punct::Count => (0, resp.segments.clone()),
        };
        let judged = Response { segments, ..resp.clone() };
        let none = BTreeSet::new();
        let met: Vec<bool> = hold_reasons(&judged, &self.cfg.rule, &none, &none).iter().map(Vec::is_empty).collect();
        // sekkai M005 SC4: survival of each segment's boundaries over reflected judgments.
        let bounds: Vec<Bound> = judged
            .segments
            .iter()
            .map(|s| bound(self.flushed + s.start, self.flushed + s.end, &s.reading))
            .collect();
        let survival = carry_survival(&self.survival, &bounds);
        self.survival = bounds.into_iter().zip(survival.iter().copied()).collect();
        self.segs = judged
            .segments
            .iter()
            .zip(&met)
            .map(|(s, &decided)| Seg {
                start: s.start,
                end: s.end,
                reading: self.reading[s.start..s.end].to_string(),
                surface: s.surface.clone(),
                decided,
            })
            .collect();
        self.judged = Some(self.generation);
        // With a period in the reading, everything up to it is already decided and flushes
        // on the next keystroke (sekkai M001 SC6, E4), so the rule flushes nothing now.
        let n = self.segs.len();
        let k = if self.period_end().is_some() {
            0
        } else {
            let right_done = if self.cfg.stable_k.get() == 1 {
                right_counts(n, Counting::Eng)
            } else {
                stable_counts(&survival, self.cfg.stable_k)
            };
            flush_count(&met, &right_done, self.cfg.rule.hold)
        };
        // sekkai M005 E9: punctuation at the head of the reading has no preceding segment
        // in the preedit and flushes without waiting for the next segment.
        if lead > 0 {
            self.flush_prefix(lead);
        }
        if k > 0 {
            let end = self.segs[k - 1].end;
            self.flush_prefix(end);
        }
        true
    }

    /// Byte end of the last period-class character in the reading.
    fn period_end(&self) -> Option<usize> {
        self.reading.char_indices().rev().find(|&(_, c)| is_period(c)).map(|(i, c)| i + c.len_utf8())
    }

    fn compute_reading(&self) -> String {
        format!("{}{}", self.head, compose(&self.keys).kana())
    }

    /// Recomputes the reading; bumps the generation when it changed and keeps only the
    /// judged segments that still match it.
    fn refresh(&mut self) {
        let reading = self.compute_reading();
        if reading != self.reading {
            self.generation += 1;
            let keep = self
                .segs
                .iter()
                .take_while(|s| reading.get(s.start..s.end) == Some(s.reading.as_str()))
                .count();
            self.segs.truncate(keep);
            self.reading = reading;
        }
    }

    fn emit(&mut self, text: &str) {
        self.out.push_str(text);
        self.log.push_str(text);
        let len = self.log.chars().count();
        if len > 2 * LEFT_CONTEXT_CHARS {
            self.log = self.log.chars().skip(len - LEFT_CONTEXT_CHARS).collect();
        }
    }

    /// Flushes everything (Enter, focus change): unresolved romaji resolves by the last
    /// table rule (`n` -> ん) and leftover letters stay as typed (sekkai M001 E8).
    fn flush_all(&mut self) {
        let mut c = compose(&self.keys);
        c.flush();
        let full = format!("{}{}", self.head, c.kana());
        let mut text = String::new();
        let mut covered = 0;
        for s in &self.segs {
            text.push_str(&s.surface);
            covered = s.end;
        }
        text.push_str(&full[covered..]);
        self.emit(&text);
        self.flushed += full.len();
        self.head.clear();
        self.keys.clear();
        self.segs.clear();
        self.refresh();
    }

    /// Flushes the reading `[0, end)`: judged segments inside it as their surface, the
    /// rest as hiragana.
    fn flush_prefix(&mut self, end: usize) {
        let mut text = String::new();
        let mut covered = 0;
        for s in &self.segs {
            if s.end <= end {
                text.push_str(&s.surface);
                covered = s.end;
            } else {
                break;
            }
        }
        text.push_str(&self.reading[covered..end]);
        self.emit(&text);
        self.flushed += end;
        self.drop_reading_prefix(end);
        self.segs = std::mem::take(&mut self.segs)
            .into_iter()
            .filter(|s| s.start >= end)
            .map(|s| Seg { start: s.start - end, end: s.end - end, ..s })
            .collect();
        self.refresh();
    }

    /// Removes the reading `[0, end)` from the keystrokes so that the flushed reading
    /// plus the remaining reading equals the typed reading (sekkai M001 N8).
    ///
    /// The keystrokes are cut after the shortest prefix whose kana is exactly the
    /// flushed reading; its unresolved romaji carries over (`kitt|e`: きっ is flushed,
    /// `t` + `e` remain). When no keystroke prefix ends there (one table row emitted
    /// kana on both sides of `end`), the remaining kana is kept as literal text.
    fn drop_reading_prefix(&mut self, end: usize) {
        if end <= self.head.len() {
            self.head.drain(..end);
            return;
        }
        let at = end - self.head.len();
        let full = compose(&self.keys);
        let rest_kana = &full.kana()[at..];
        let target = &full.kana()[..at];
        let cuts = self.keys.char_indices().map(|(i, _)| i).chain([self.keys.len()]);
        for p in cuts {
            let c = compose(&self.keys[..p]);
            if c.kana() != target {
                continue;
            }
            let keys = format!("{}{}", c.pending(), &self.keys[p..]);
            let r = compose(&keys);
            if r.kana() == rest_kana && r.pending() == full.pending() {
                self.head.clear();
                self.keys = keys;
                return;
            }
        }
        self.head = rest_kana.to_string();
        self.keys = full.pending().to_string();
    }
}

/// True when `resp.segments` cover `reading` left to right without gaps, on character
/// boundaries.
fn covers(reading: &str, resp: &Response) -> bool {
    let mut at = 0;
    for s in &resp.segments {
        if s.start != at || s.end <= s.start || reading.get(s.start..s.end).is_none() {
            return false;
        }
        at = s.end;
    }
    at == reading.len() && !resp.segments.is_empty()
}
