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
//! - Enter, the moving keys, [`InputMachine::commit_all`] and [`InputMachine::reset`]:
//!   everything;
//! - Ctrl+K: the first segment (in candidate mode the selected candidate, also Down).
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
//!
//! # Candidate mode and forced commits (sekkai M006 SC1, SC8)
//!
//! [`Key::Convert`] (Ctrl+J, the conversion key) opens [`Mode::Candidate`] on the first
//! segment of the preedit. The candidate list ([`InputMachine::candidates`]) comes from
//! that segment's [`SegmentView::candidates`] that start at the head of the reading:
//! the judged surface, the other surfaces of the same range, the candidates with another
//! end, and the range as hiragana. The selected candidate is shown as one
//! [`SpanKind::Selected`] span at the head of the preedit with the caret at its start.
//! In candidate mode:
//!
//! - Convert / Up select the next / previous candidate, wrapping at both ends (E2);
//! - Approve (Ctrl+K) / Down flush the selected candidate and open the next segment;
//! - Left / Right shrink / grow the range by one character (E3) and ask for a judgment
//!   with the new end fixed ([`JudgeTicket::fixed`]);
//! - a character or Space approves the selected candidate without flushing it and goes
//!   to the end as in normal input (E6); an approved segment stays fixed with its
//!   surface in later judgments and is shown decided;
//! - Enter flushes everything with the selected candidate and passes Return on;
//! - Escape returns to the preedit as it was right before Convert (E4).
//!
//! A judgment reflected in candidate mode flushes nothing.
//!
//! The commit log (left context) is cleared only by the moving keys (arrows, Home, End,
//! Tab, … and Escape in normal input, also with an empty preedit), by
//! [`InputMachine::commit_all`] and by [`InputMachine::reset`] (E12). Enter, the flush
//! after a period, Ctrl+K and a judgment keep it.
//!
//! A segment approved with a candidate other than the judged one puts its reading in
//! the `reselected` set of [`sekkai_rule::hold_reasons`] while it is in the preedit
//! (E7). The set lives in memory only and is emptied when the segment flushes.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

pub use sekkai_rule::Punct;
use sekkai_rule::{
    Bound, Counting, FixedSpan, Request, Response, RuleConfig, SegmentView, attach_punct, bound, carry_survival,
    flush_count, hold_reasons, is_period, is_punct, right_counts, stable_counts,
};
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
    /// Ctrl+J and the conversion key.
    Convert,
    /// Ctrl+K.
    Approve,
    Left,
    Right,
    Up,
    Down,
    Escape,
    /// Home, End, Tab, Delete, Page Up, Page Down.
    Move,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Candidate,
    Edit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    /// A decided segment, shown as its surface.
    Decided,
    /// A held segment or a not yet judged reading, shown as hiragana.
    Pending,
    /// Unresolved romaji at the end, shown as typed.
    Romaji,
    /// The target of candidate mode (the selected candidate's range at the head),
    /// shown as the selected candidate.
    Selected,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preedit {
    pub text: String,
    pub caret: usize,
    pub spans: Vec<(usize, usize, SpanKind)>,
}

/// The candidate window of [`Mode::Candidate`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidates {
    /// Surfaces, one or more.
    pub items: Vec<String>,
    /// The selected candidate, `< items.len()`.
    pub cursor: usize,
    /// Reading of the selected candidate's range (hiragana, no marks).
    pub range: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JudgeTicket {
    pub generation: u64,
    pub reading: String,
    pub left_context: String,
    pub right_context: usize,
    /// Boundaries (and surfaces) the judgment must keep: the approved segments and, after
    /// a resize in candidate mode, the new end of the target. Empty in normal input
    /// without approved segments.
    pub fixed: Vec<FixedSpan>,
}

impl JudgeTicket {
    pub fn request(&self) -> Request<'_> {
        Request {
            left_context: &self.left_context,
            reading: &self.reading,
            fixed: &self.fixed,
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
    /// Met the decision conditions in its judgment, or approved (period forcing is
    /// applied on top, from the current reading).
    decided: bool,
    /// Candidates starting at `start`, as (end, surface), in the engine's order.
    cands: Vec<(usize, String)>,
}

/// A segment approved in candidate mode and not flushed yet. The approved segments
/// form a chain from the head of the reading.
#[derive(Clone, Debug)]
struct Approved {
    start: usize,
    end: usize,
    reading: String,
    surface: String,
    /// Approved with a candidate other than the judged one (E7).
    reselected: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Item {
    /// End of the range; the range always starts at the head of the reading.
    end: usize,
    surface: String,
}

/// What Escape restores (E4).
#[derive(Clone, Debug)]
struct Saved {
    segs: Vec<Seg>,
    approved: Vec<Approved>,
    judged: Option<u64>,
}

#[derive(Clone, Debug)]
struct Cand {
    items: Vec<Item>,
    cursor: usize,
    /// End of the range fixed by the last resize.
    want: Option<usize>,
    /// The list was built from a judgment (otherwise it is the range as hiragana and the
    /// next reflected judgment rebuilds it).
    built: bool,
    saved: Saved,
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
    /// Judged segments over the current reading, left to right (gaps are hiragana).
    segs: Vec<Seg>,
    /// Approved and not flushed segments, a chain from the head of the reading.
    approved: Vec<Approved>,
    /// Candidate mode.
    cand: Option<Cand>,
    /// Bumped whenever the reading or the fixed layout changes.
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

fn push_span(text: &mut String, spans: &mut Vec<(usize, usize, SpanKind)>, s: &str, kind: SpanKind) {
    if !s.is_empty() {
        let start = text.len();
        text.push_str(s);
        spans.push((start, text.len(), kind));
    }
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
            approved: Vec::new(),
            cand: None,
            generation: 0,
            judged: None,
            reading: String::new(),
            log: String::new(),
            out: String::new(),
        }
    }

    /// Handles one key. True: sekkai eats the key; false: the application gets it. In
    /// both cases flushed text is taken with [`InputMachine::take_commit`] (the caller
    /// sends it before passing the key on).
    pub fn handle(&mut self, key: Key) -> bool {
        if self.cand.is_some() {
            return self.handle_candidate(key);
        }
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
            Key::Convert => {
                if !self.is_active() {
                    return false;
                }
                self.enter_candidate();
                true
            }
            Key::Approve => {
                if !self.is_active() {
                    return false;
                }
                // sekkai M006 E9: the first segment flushes at once as its judged surface;
                // with no judgment back yet the key is eaten and nothing flushes.
                if let Some(s) = self.segs.first()
                    && s.start == 0
                {
                    let end = s.end;
                    self.flush_prefix(end);
                }
                true
            }
            // sekkai M006 E4, E12: a moving key flushes everything, clears the commit
            // log (also with an empty preedit) and goes to the application.
            Key::Left | Key::Right | Key::Up | Key::Down | Key::Move | Key::Escape => {
                self.commit_all();
                false
            }
        }
    }

    fn handle_candidate(&mut self, key: Key) -> bool {
        match key {
            Key::Convert => {
                self.step(1);
                true
            }
            Key::Up => {
                self.step(-1);
                true
            }
            Key::Approve | Key::Down => {
                self.approve_and_flush();
                true
            }
            Key::Left => {
                self.resize(false);
                true
            }
            Key::Right => {
                self.resize(true);
                true
            }
            // Backspace (edit mode) belongs to sekkai M006 T003; until then it cancels
            // the selection like Escape, so nothing typed is lost.
            Key::Escape | Key::Backspace => {
                self.restore();
                true
            }
            Key::Enter => {
                self.flush_all();
                false
            }
            Key::Move => {
                self.commit_all();
                false
            }
            Key::Char(c) if !c.is_ascii_graphic() => false,
            Key::Char(_) | Key::Space => {
                // sekkai M006 E6: approve the selected candidate, then the key goes to the
                // end as in normal input.
                self.approve_in_place();
                self.handle(key)
            }
        }
    }

    pub fn mode(&self) -> Mode {
        if self.cand.is_some() { Mode::Candidate } else { Mode::Normal }
    }

    /// The candidate window; `Some` only in [`Mode::Candidate`].
    pub fn candidates(&self) -> Option<Candidates> {
        self.cand.as_ref().map(|c| Candidates {
            items: c.items.iter().map(|i| i.surface.clone()).collect(),
            cursor: c.cursor,
            range: self.reading[..c.items[c.cursor].end].to_string(),
        })
    }

    /// Selects the candidate `index` in [`Mode::Candidate`] (as cycling does; nothing
    /// flushes). False and no change otherwise.
    pub fn select_candidate(&mut self, index: usize) -> bool {
        match self.cand.as_mut() {
            Some(c) if index < c.items.len() => {
                c.cursor = index;
                true
            }
            _ => false,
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
        // Reading not covered by a segment: decided up to a period, pending after it.
        let gap = |text: &mut String, spans: &mut Vec<_>, from: usize, to: usize| {
            let mid = forced.clamp(from, to);
            push_span(text, spans, &reading[from..mid], SpanKind::Decided);
            push_span(text, spans, &reading[mid..to], SpanKind::Pending);
        };
        let mut covered = 0;
        let mut caret = None;
        if let Some(c) = &self.cand {
            let it = &c.items[c.cursor];
            push_span(&mut text, &mut spans, &it.surface, SpanKind::Selected);
            covered = it.end;
            caret = Some(0);
        }
        for s in &self.segs {
            if s.start < covered {
                continue;
            }
            gap(&mut text, &mut spans, covered, s.start);
            if s.decided || s.end <= forced {
                push_span(&mut text, &mut spans, &s.surface, SpanKind::Decided);
            } else {
                push_span(&mut text, &mut spans, &reading[s.start..s.end], SpanKind::Pending);
            }
            covered = s.end;
        }
        gap(&mut text, &mut spans, covered, reading.len());
        let pending = compose(&self.keys);
        push_span(&mut text, &mut spans, pending.pending(), SpanKind::Romaji);
        let caret = caret.unwrap_or(text.len());
        Preedit { text, caret, spans }
    }

    /// Flushes what the preedit shows (in candidate mode with the selected candidate),
    /// returns to [`Mode::Normal`] and clears the commit log (focus change, IME off).
    pub fn commit_all(&mut self) {
        if self.is_active() {
            self.flush_all();
        }
        self.cand = None;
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
            fixed: self.fixed_spans(),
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
        // sekkai M006 E7: readings approved with another candidate, while in the preedit.
        let reselected: BTreeSet<String> =
            self.approved.iter().filter(|a| a.reselected).map(|a| a.reading.clone()).collect();
        let met: Vec<bool> = hold_reasons(&judged, &self.cfg.rule, &reselected, &none)
            .iter()
            .zip(&judged.segments)
            .map(|(r, s)| r.is_empty() || self.is_approved(s))
            .collect();
        let segs: Vec<Seg> = judged
            .segments
            .iter()
            .zip(&met)
            .map(|(s, &decided)| Seg {
                start: s.start,
                end: s.end,
                reading: self.reading[s.start..s.end].to_string(),
                surface: s.surface.clone(),
                decided,
                cands: s
                    .candidates
                    .iter()
                    .filter(|c| c.start == s.start && c.end > c.start)
                    .map(|c| (c.end, c.surface.clone()))
                    .collect(),
            })
            .collect();
        // sekkai M006: a judgment reflected in candidate mode flushes nothing; it only
        // builds the list when the list is still the range as hiragana.
        if self.cand.is_some() {
            self.segs = segs;
            self.judged = Some(self.generation);
            let c = self.cand.as_ref().unwrap();
            if !c.built {
                let items = match (self.segs.first(), c.want) {
                    (Some(s), Some(e)) if s.start == 0 && s.end == e => Some(self.items_for(s, false)),
                    (Some(s), None) if s.start == 0 => Some(self.items_for(s, true)),
                    _ => None,
                };
                let c = self.cand.as_mut().unwrap();
                if let Some(items) = items {
                    c.items = items;
                    c.cursor = 0;
                }
                c.built = true;
            }
            return true;
        }
        // sekkai M005 SC4: survival of each segment's boundaries over reflected judgments.
        let bounds: Vec<Bound> = judged
            .segments
            .iter()
            .map(|s| bound(self.flushed + s.start, self.flushed + s.end, &s.reading))
            .collect();
        let survival = carry_survival(&self.survival, &bounds);
        self.survival = bounds.into_iter().zip(survival.iter().copied()).collect();
        self.segs = segs;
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

    fn is_approved(&self, s: &SegmentView) -> bool {
        self.approved.iter().any(|a| a.start == s.start && a.end <= s.end)
    }

    /// The fixed layout of the next judgment: the new end of the target after a resize,
    /// then the approved segments that chain from it (from the head otherwise).
    fn fixed_spans(&self) -> Vec<FixedSpan> {
        let (mut out, mut at) = match self.cand.as_ref().and_then(|c| c.want) {
            Some(e) => (vec![FixedSpan { end: e, surface: None }], e),
            None => (Vec::new(), 0),
        };
        for a in &self.approved {
            if a.start == at && a.end <= self.reading.len() {
                out.push(FixedSpan { end: a.end, surface: Some(a.surface.clone()) });
                at = a.end;
            }
        }
        out
    }

    /// The candidate list of a segment at the head: its surface, the other surfaces of
    /// the same range, (with `other_ends`) the candidates ending elsewhere, and the range
    /// as hiragana. Range and surface pairs are unique.
    fn items_for(&self, s: &Seg, other_ends: bool) -> Vec<Item> {
        let reading = &self.reading;
        let mut items: Vec<Item> = Vec::new();
        let mut add = |end: usize, surface: &str| {
            let item = Item { end, surface: surface.to_string() };
            if end > 0 && reading.is_char_boundary(end) && !surface.is_empty() && !items.contains(&item) {
                items.push(item);
            }
        };
        add(s.end, &s.surface);
        for (e, surface) in &s.cands {
            if *e == s.end {
                add(*e, surface);
            }
        }
        if other_ends {
            for (e, surface) in &s.cands {
                if *e != s.end {
                    add(*e, surface);
                }
            }
        }
        add(s.end, &reading[..s.end]);
        items
    }

    fn kana_item(&self, end: usize) -> Item {
        Item { end, surface: self.reading[..end].to_string() }
    }

    fn save(&self) -> Saved {
        Saved { segs: self.segs.clone(), approved: self.approved.clone(), judged: self.judged }
    }

    /// The candidate state for the first segment of the preedit.
    fn target(&self, saved: Saved) -> Cand {
        match self.segs.first() {
            Some(s) if s.start == 0 => Cand { items: self.items_for(s, true), cursor: 0, want: None, built: true, saved },
            first => {
                let end = first.map_or(self.reading.len(), |s| s.start);
                Cand { items: vec![self.kana_item(end)], cursor: 0, want: None, built: false, saved }
            }
        }
    }

    fn enter_candidate(&mut self) {
        // Only unresolved romaji: there is no segment to convert.
        if self.reading.is_empty() {
            return;
        }
        let saved = self.save();
        self.cand = Some(self.target(saved));
    }

    /// sekkai M006 E2: cycling wraps at both ends.
    fn step(&mut self, delta: isize) {
        if let Some(c) = self.cand.as_mut() {
            let n = c.items.len() as isize;
            c.cursor = (c.cursor as isize + delta).rem_euclid(n) as usize;
        }
    }

    /// sekkai M006 E3: shrink or grow the range by one character, then rebuild the list
    /// from a judgment with the new end fixed.
    fn resize(&mut self, grow: bool) {
        let Some(c) = self.cand.as_ref() else { return };
        let end = c.items[c.cursor].end;
        let new_end = if grow {
            match self.reading[end..].chars().next() {
                Some(ch) => end + ch.len_utf8(),
                None => return,
            }
        } else {
            match self.reading[..end].chars().next_back() {
                Some(ch) if ch.len_utf8() < end => end - ch.len_utf8(),
                _ => return,
            }
        };
        let item = self.kana_item(new_end);
        let c = self.cand.as_mut().unwrap();
        c.items = vec![item];
        c.cursor = 0;
        c.want = Some(new_end);
        c.built = false;
        self.generation += 1;
    }

    /// sekkai M006 E4: back to the preedit as it was right before Convert.
    fn restore(&mut self) {
        if let Some(c) = self.cand.take() {
            self.segs = c.saved.segs;
            self.approved = c.saved.approved;
            self.judged = c.saved.judged;
        }
    }

    /// Ctrl+K / Down in candidate mode: flush the selected candidate and open the next
    /// segment, or return to normal input when no reading is left.
    fn approve_and_flush(&mut self) {
        let Some(c) = self.cand.take() else { return };
        let it = c.items[c.cursor].clone();
        self.emit(&it.surface);
        self.cut(it.end);
        if !self.reading.is_empty() {
            let saved = self.save();
            self.cand = Some(self.target(saved));
        }
    }

    /// A character or Space in candidate mode: the selected candidate becomes an approved
    /// segment at the head (fixed in later judgments) and candidate mode ends.
    fn approve_in_place(&mut self) {
        let Some(c) = self.cand.take() else { return };
        let it = c.items[c.cursor].clone();
        let reading = self.reading[..it.end].to_string();
        let mut approved = vec![Approved {
            start: 0,
            end: it.end,
            reading: reading.clone(),
            surface: it.surface.clone(),
            reselected: c.cursor != 0,
        }];
        let mut at = it.end;
        for a in &self.approved {
            if a.start == at {
                approved.push(a.clone());
                at = a.end;
            }
        }
        self.approved = approved;
        let seg = Seg {
            start: 0,
            end: it.end,
            reading,
            surface: it.surface,
            decided: true,
            cands: c.items.iter().map(|i| (i.end, i.surface.clone())).collect(),
        };
        let rest = std::mem::take(&mut self.segs).into_iter().filter(|s| s.start >= it.end);
        self.segs = std::iter::once(seg).chain(rest).collect();
        // The fixed layout changed: ask again even if the reading does not change.
        self.generation += 1;
    }

    /// Byte end of the last period-class character in the reading.
    fn period_end(&self) -> Option<usize> {
        self.reading.char_indices().rev().find(|&(_, c)| is_period(c)).map(|(i, c)| i + c.len_utf8())
    }

    fn compute_reading(&self) -> String {
        format!("{}{}", self.head, compose(&self.keys).kana())
    }

    /// Recomputes the reading; bumps the generation when it changed and keeps only the
    /// judged and approved segments that still match it.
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
            let keep = self
                .approved
                .iter()
                .take_while(|a| reading.get(a.start..a.end) == Some(a.reading.as_str()))
                .count();
            self.approved.truncate(keep);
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

    /// Flushes everything (Enter, focus change): in candidate mode the selected
    /// candidate, then the segments and the rest; unresolved romaji resolves by the last
    /// table rule (`n` -> ん) and leftover letters stay as typed (sekkai M001 E8).
    fn flush_all(&mut self) {
        let mut c = compose(&self.keys);
        c.flush();
        let full = format!("{}{}", self.head, c.kana());
        let (mut text, mut covered) = match self.cand.take() {
            Some(c) => {
                let it = &c.items[c.cursor];
                (it.surface.clone(), it.end)
            }
            None => (String::new(), 0),
        };
        for s in &self.segs {
            if s.start < covered {
                continue;
            }
            text.push_str(&full[covered..s.start]);
            text.push_str(&s.surface);
            covered = s.end;
        }
        text.push_str(&full[covered..]);
        self.emit(&text);
        self.flushed += full.len();
        self.head.clear();
        self.keys.clear();
        self.segs.clear();
        self.approved.clear();
        self.refresh();
    }

    /// Flushes the reading `[0, end)`: judged segments inside it as their surface, the
    /// rest as hiragana.
    fn flush_prefix(&mut self, end: usize) {
        let mut text = String::new();
        let mut covered = 0;
        for s in &self.segs {
            if s.end <= end {
                text.push_str(&self.reading[covered..s.start]);
                text.push_str(&s.surface);
                covered = s.end;
            } else {
                break;
            }
        }
        text.push_str(&self.reading[covered..end]);
        self.emit(&text);
        self.cut(end);
    }

    /// Removes the already emitted reading `[0, end)` and moves the segments after it.
    fn cut(&mut self, end: usize) {
        self.flushed += end;
        self.drop_reading_prefix(end);
        self.segs = std::mem::take(&mut self.segs)
            .into_iter()
            .filter(|s| s.start >= end)
            .map(|s| Seg {
                start: s.start - end,
                end: s.end - end,
                cands: s.cands.into_iter().map(|(e, surface)| (e - end, surface)).collect(),
                ..s
            })
            .collect();
        self.approved = std::mem::take(&mut self.approved)
            .into_iter()
            .filter(|a| a.start >= end)
            .map(|a| Approved { start: a.start - end, end: a.end - end, ..a })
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
