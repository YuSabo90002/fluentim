//! fluentim-input: the implicit-commit state machine.
//!
//! The machine keeps the typed keystrokes as the source of truth and computes the
//! reading and the preedit from them (design memo "操作体系"). It never calls the
//! judge itself: [`InputMachine::judge_ticket`] hands out a request, and the caller
//! (the fcitx5 worker thread, or a mock judge in tests) returns the result through
//! [`InputMachine::apply_judgment`]. A result for an older reading is dropped.
//!
//! Flushing happens only in these places:
//!
//! - a judgment: the leading segments that meet the decision conditions
//!   ([`fluentim_rule::hold_reasons`]) and have `hold` input segments to their right,
//!   counted with [`Counting::Eng`] ([`fluentim_rule::flush_count`]); not while a period
//!   is in the reading. Under [`Judgment::Marginal`] the leading segments whose
//!   statistic reaches the threshold of their right-context depth
//!   ([`fluentim_rule::marginal_hold_reasons`], depth counted as `hold` is counted
//!   above) flush with no `hold` requirement, and the last segment never flushes;
//! - the keystroke (Char or Space) after a period-class character: everything up to
//!   the period;
//! - Enter, the moving keys, [`InputMachine::commit_all`] and [`InputMachine::reset`]:
//!   everything;
//! - Ctrl+K: the first segment (in candidate mode the selected candidate, also Down);
//! - the preedit limit: while the preedit is longer than
//!   [`PREEDIT_MAX_BYTES`], the leftmost segment (its judged surface, or hiragana where
//!   nothing is judged) flushes.
//!
//! No other trigger (segment count, time, keystroke count, a preedit length under the
//! limit) flushes: a long sentence held up to its period is shown whole.
//!
//! The preedit shows every part as it would flush now (judged segments as their
//! surface, the rest as hiragana); each run of held segments and not yet judged reading
//! is wrapped in one 〔…〕 pair ([`PENDING_OPEN`], [`PENDING_CLOSE`]). The brackets are
//! display only: they never reach the committed text, the commit log or the log events.
//!
//! This crate does no file, network or process I/O.
//!
//! # Punctuation
//!
//! With [`Punct::Attach`] (the default), each reflected judgment re-attaches the
//! punctuation of [`fluentim_rule::PUNCT`] to the preceding segment
//! ([`fluentim_rule::attach_punct`]) before the decision conditions, the display, the
//! counting and the flush: a comma flushes with the segment before it and never counts
//! as an input segment to the right. Punctuation with no preceding segment in the
//! preedit (the segment before it already flushed) flushes at once: on the keystroke
//! when the reading is punctuation only, otherwise at the first reflected judgment.
//! After a period the next keystroke first flushes up to the period as before; a punctuation
//! keystroke then has no preceding segment and flushes too
//! (「！？」: 「！」 with the text before it, then 「？」 at once). With
//! [`Punct::Count`] the engine segments are used as they are.
//!
//! # Comma
//!
//! [`InputConfig::comma`] = [`Comma::Attach`] (the default) handles 「、」「，」 as
//! above. With [`Comma::Period`] they are period-class characters: everything up to the
//! last one is decided and flushes on the next keystroke. This holds
//! with [`Punct::Count`] too (`comma = period` wins).
//!
//! # Boundary stability K
//!
//! [`InputConfig::stable_k`] = 1 counts [`Counting::Eng`]. With K > 1 an engine segment
//! right of a flush candidate (the rightmost excluded) counts as an input segment once
//! its boundaries ([`fluentim_rule::bound`], in coordinates that flushing does not move)
//! survived K - 1 reflected judgments in a row ([`fluentim_rule::carry_survival`],
//! [`fluentim_rule::stable_counts`]). Only a judgment that [`InputMachine::apply_judgment`]
//! reflects (returns true) counts; a stale result or one that does not cover the
//! reading does not. The re-judgment requested without a keystroke after a flush counts
//! when it is reflected. [`InputMachine::set_config`] keeps the counts.
//!
//! This differs from counting one judgment per keystroke that extends the reading,
//! in two directions: the IME counts
//! more judgments (the re-judgment after a flush, a judgment after BackSpace, a
//! re-request after a configuration change), and fewer (keystrokes whose judgment was
//! superseded before it came back, and keystrokes that do not change the reading, are
//! not counted). The same K is therefore not exactly the same rule in both.
//!
//! # Candidate mode and forced commits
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
//! - a character (digits too: they never pick a candidate by number) or Space flushes
//!   the selected candidate as Ctrl+K does and goes to the end of the rest of the
//!   preedit as in normal input, Space as U+3000 (E6, INTENT Corrections C4); the
//!   flushed segment is no longer in the preedit nor in later judgments;
//! - Enter flushes everything with the selected candidate and passes Return on;
//! - Escape returns to the preedit as it was right before Convert (E4).
//! - BackSpace opens edit mode on the selected candidate's range when it is on (below),
//!   and acts as Escape otherwise.
//!
//! A judgment reflected in candidate mode flushes nothing.
//!
//! The commit log (left context) is cleared only by the moving keys (arrows, Home, End,
//! Tab, … and Escape in normal input, also with an empty preedit), by
//! [`InputMachine::commit_all`] and by [`InputMachine::reset`] (E12). Enter, the flush
//! after a period, Ctrl+K, the flush of a character or Space in candidate mode and a
//! judgment keep it.
//!
//! A segment approved with a candidate other than the judged one would put its reading
//! in the `reselected` set of [`fluentim_rule::hold_reasons`] while it is in the preedit
//! and be forgotten when it flushes (E7). Every approval flushes at once (E6, INTENT
//! Corrections C4 and C5), so no approved segment is ever in the preedit and the set is
//! always empty: nothing is kept in memory, written or carried over.
//!
//! # Edit mode
//!
//! Edit mode is opened only when [`InputConfig::edit`] is on (default off, as other IMEs
//! keep editing the reading an option): BackSpace in candidate mode opens [`Mode::Edit`]
//! on the selected candidate's range; nothing is deleted and the caret is at the end of
//! the range. With it off, BackSpace in candidate mode acts as Escape. BackSpace in
//! normal input never opens it: it removes the last sound (one character of the reading,
//! or one keystroke of unresolved romaji or of an English word).
//!
//! The segment being edited is a range of keystrokes shown in one
//! [`SpanKind::Editing`] span with the caret inside it; the other segments keep their
//! display. Its ends are clean keystroke cuts: the keystrokes on each side, composed
//! alone, give the reading. When a table row emits kana on both sides of a segment
//! boundary (`kit|te`), the range grows to the nearest clean cut and takes in the
//! neighbouring segment, so no keystroke is lost; the same holds after each edit.
//!
//! A segment shown in Japanese is edited as its kana (the reading), as other IMEs edit
//! the reading: its keystrokes are rewritten as one group per character
//! ([`kana::canonical`]; the reading does not change), the caret moves one character,
//! and romaji typed at the caret is shown as typed until it composes, then goes in as
//! kana (what still waits goes in as it composes alone when another key ends it: `n` is
//! ん). A segment shown in English letters (or with romaji left in its reading) is
//! edited as typed, one keystroke at a time.
//!
//! - a character or Space goes in at the caret; BackSpace removes the romaji still
//!   waiting, else the character (keystroke) left of the caret (at the start of the
//!   segment the last one of the unit before, at the start of the preedit nothing; the
//!   key is eaten);
//! - Left / Right move the caret one character (keystroke); past an end of the segment the
//!   neighbouring segment is edited (the caret at its near end) and the one left is
//!   converted again (judged with its range fixed, [`JudgeTicket::fixed`]); left past
//!   the start flushes everything and passes Left on (E12), right past the end returns
//!   to normal input;
//! - Enter returns to normal input, flushes nothing and is eaten;
//! - Convert ends the edit and opens candidate mode on the first segment;
//! - Approve, Up, Down and the other moving keys end the edit, then act as in normal
//!   input;
//! - Escape returns to the state right before BackSpace and drops the keystrokes added
//!   and removed in edit mode (E4): opened in normal input, back to normal input;
//!   opened from candidate mode, back to that candidate mode with the candidate
//!   selected right before BackSpace (INTENT Corrections C4), whose Escape then returns
//!   to the preedit right before Convert.
//!
//! A judgment reflected in edit mode flushes nothing; it keeps the other segments'
//! boundaries and surfaces. [`InputMachine::commit_all`] flushes the edited segment as
//! the kana of its keystrokes. When the preedit would pass the limit in edit mode, the
//! edit ends first.
//!
//! # English words (E1 to E5, E9)
//!
//! A letter run is the keystrokes (ASCII letters, with digits and `-` between them)
//! that run to the end from the start of the preedit, a Space, a punctuation key or the
//! end of a decided segment (not one the judgment decided for the English spelling
//! right after it, INTENT C11). Its last English word ([`english_word`]) is one segment;
//! the romaji-readable part before it stays Japanese. Classes come from the lowercase
//! spelling only ([`classify`]); the case of the keystrokes only restores the text.
//!
//! - Space after an [`WordClass::English`] word flushes everything left of the word as
//!   a period would (judged segments that end before the word as their surface, the
//!   rest as hiragana), then the word as typed and one U+0020; nothing stays in the
//!   preedit and the key is eaten. After any other word Space is [`SPACE`] as before
//!   (`Both` words too).
//! - An English word right before a period-class character flushes as typed, without a
//!   space, when the period flushes; Enter flushes a trailing English word as typed and
//!   passes Return on. [`InputMachine::commit_all`], [`InputMachine::reset`] and the
//!   moving keys flush as before.
//! - Space in candidate mode flushes the selected candidate, then acts as in normal
//!   input; Space in edit mode is unchanged.
//!
//! The flushed English text (and its space) goes into the commit log like any other.
//!
//! # Words readable both ways
//!
//! [`JudgeTicket::spellings`] carries the English segment of every letter run (the run
//! being typed too, up to its unresolved romaji) with its spelling as typed; the caller
//! judges with [`fluentim_rule::Judge::judge_spelled`]. The spellings follow the
//! keystrokes and the decided segments; when they change without the reading changing
//! (the case of an edited word) the generation is bumped and the reading judged again.
//!
//! - A held segment that is exactly a [`WordClass::Both`] word shows the judgment's top
//!   surface (the spelling or kana) inside 〔…〕, as every held segment does, and may
//!   change with each judgment until it flushes under the usual conditions, as that
//!   surface; flushed text is never rewritten.
//! - A segment that flushes as its spelling takes the full-width space right after it
//!   as U+0020 (INTENT Corrections C4); flushed as kana, the space stays full width.
//! - Ctrl+J on a first segment that starts an English segment lists the spelling as
//!   typed (added when the judgment left it out) next to the usual list; a spelling of a
//!   word still being typed stands for its unresolved romaji and flushes it too.
//! - Ending edit mode classifies the edited reading again; that alone flushes nothing.
//!
//! # Log events
//!
//! The machine also collects what happened as [`LogEvent`]s, in order, for
//! [`InputMachine::take_log_events`]: each flush as pieces with their keystrokes and
//! trigger, a reselected candidate, entering and leaving edit mode, BackSpace passed on
//! with an empty preedit, and the input context boundaries (Enter, the moving keys,
//! [`InputMachine::commit_all`], [`InputMachine::reset`]; also with an empty preedit).
//! Collecting them changes nothing else: what flushes and when, the preedit, the commit
//! log and the judge requests are the same. Nothing is written anywhere.

mod english;
pub mod kana;
mod log;
pub mod words;

pub use english::{EnglishFinder, EnglishSpan, WordClass, capital_spans, classify, english_word};
pub use log::{BoundaryCause, FlushPiece, FlushTrigger, LogEvent};

use std::collections::BTreeSet;
use std::num::NonZeroU32;

pub use fluentim_rule::Punct;
use fluentim_rule::{
    Bound, Counting, FixedSpan, Judgment, Request, Response, RuleConfig, SegmentView, SpanCandidate, attach_punct, bound,
    carry_survival, flush_count, hold_reasons, is_period, is_punct, marginal_hold_reasons, right_counts, stable_counts,
};
use kana::Composer;

/// What the Space key inserts into the preedit and the reading. Full width, the form
/// the conversion prompt uses for a space.
pub const SPACE: char = '\u{3000}';

/// Longest preedit text in bytes; see the module notes.
pub const PREEDIT_MAX_BYTES: usize = 4000;

/// Opens a run of held or not yet judged parts in the preedit (display only).
pub const PENDING_OPEN: char = '\u{3014}';
/// Closes a run of held or not yet judged parts in the preedit (display only).
pub const PENDING_CLOSE: char = '\u{3015}';

/// Longest left context kept from the commit log, in characters (the conversion prompt
/// cuts it to 40 itself).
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
    /// A held segment or a not yet judged reading, shown as it would flush now (judged
    /// surface, or hiragana where nothing is judged); each run of them is wrapped in one
    /// 〔…〕 pair, 〔 in the run's first span and 〕 in its last.
    Pending,
    /// Unresolved romaji at the end, shown as typed.
    Romaji,
    /// The target of candidate mode (the selected candidate's range at the head),
    /// shown as the selected candidate.
    Selected,
    /// The segment being edited in edit mode, shown as its kana (an English word as its
    /// keystrokes) with the caret inside; the frontends emphasize it as they do
    /// [`SpanKind::Selected`], so edit mode does not look like normal input.
    Editing,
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
    /// Boundaries (and surfaces) the judgment must keep: after a resize in candidate mode
    /// the new end of the target, in edit mode the other segments and the edited range.
    /// Empty in normal input.
    pub fixed: Vec<FixedSpan>,
    /// The English segments of `reading`:
    /// one per word that [`english_word`] finds at the end of a letter run
    /// ([`WordClass::English`] or [`WordClass::Both`]), the run being typed included.
    /// `start` and `end` are byte positions of `reading` (character boundaries,
    /// ascending, not overlapping); `surface` is the spelling as typed (its case kept).
    /// Empty without such a word. Not part of [`JudgeTicket::request`]: the caller
    /// passes it to [`fluentim_rule::Judge::judge_spelled`].
    pub spellings: Vec<SpanCandidate>,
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

/// How 「、」「，」 are handled. `Attach` (default): as
/// [`InputConfig::punct`] says. `Period`: like a period, everything up to it is
/// decided and flushes on the next keystroke; this wins over [`Punct::Count`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Comma {
    #[default]
    Attach,
    Period,
}

/// Parses `"attach"` or `"period"`. The caller trims surrounding whitespace.
pub fn parse_comma(s: &str) -> Result<Comma, String> {
    match s {
        "attach" => Ok(Comma::Attach),
        "period" => Ok(Comma::Period),
        _ => Err(format!("attach か period でなければなりません（{s:?}）")),
    }
}

/// True when `c` ends a sentence like a period: a period-class character, and with
/// [`Comma::Period`] also 「、」「，」. Everything up to the last such
/// character in the reading is decided and flushes on the next keystroke.
pub fn is_period_like(c: char, comma: Comma) -> bool {
    is_period(c) || (comma == Comma::Period && matches!(c, '、' | '，'))
}

/// Configuration of the state machine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputConfig {
    pub rule: RuleConfig,
    pub punct: Punct,
    /// 「、」「，」 as punctuation (`Attach`) or as a period (`Period`).
    pub comma: Comma,
    /// Boundary stability K; 1 is counting `eng` (engine segments to the right, the
    /// rightmost excluded).
    pub stable_k: NonZeroU32,
    /// Edit mode can be opened (BackSpace in candidate mode). Off: BackSpace in
    /// candidate mode acts as Escape.
    pub edit: bool,
}

impl Default for InputConfig {
    /// `RuleConfig::default()`, `Punct::Attach`, `Comma::Attach`, `stable_k` 1, edit
    /// mode off.
    fn default() -> Self {
        InputConfig {
            rule: RuleConfig::default(),
            punct: Punct::Attach,
            comma: Comma::Attach,
            stable_k: NonZeroU32::MIN,
            edit: false,
        }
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
    /// Decided for the English spelling being typed: it was first decided by a judgment
    /// whose ticket had an English segment starting at `end` (the judge cut the reading
    /// there for the spelling). Its end does not start a letter run
    /// ([`InputMachine::english_tail`], INTENT C11).
    spelled_cut: bool,
    /// Candidates starting at `start`, as (end, surface), in the engine's order.
    cands: Vec<(usize, String)>,
}

#[derive(Clone, Debug, PartialEq)]
struct Item {
    /// End of the range; the range always starts at the head of the reading.
    end: usize,
    surface: String,
    /// The surface also stands for the unresolved romaji at the end (the spelling of an
    /// English word still being typed): it flushes with the item.
    rest: bool,
}

/// What Escape restores (E4).
#[derive(Clone, Debug)]
struct Saved {
    segs: Vec<Seg>,
    judged: Option<u64>,
}

/// What Escape restores in edit mode (E4): the state right before BackSpace,
/// including the candidate mode BackSpace was pressed in.
#[derive(Clone, Debug)]
struct EditSaved {
    head: String,
    keys: String,
    reading: String,
    segs: Vec<Seg>,
    judged: Option<u64>,
    generation: u64,
    /// The candidate mode edit mode was opened from (selected candidate, list, range
    /// and its own pre-Convert copy); `None` when opened in normal input.
    cand: Option<Box<Cand>>,
}

/// Edit mode: the segment being edited.
#[derive(Clone, Debug)]
struct Edit {
    /// Keystrokes `[ks, ke)` of the segment; both are clean cuts (`clean_cut`).
    ks: usize,
    ke: usize,
    /// Caret, a keystroke position in `[ks, ke]`.
    caret: usize,
    /// Reading `[rs, re)` of those keystrokes.
    rs: usize,
    re: usize,
    /// Edited as its kana (the reading): the keystrokes are one group per character
    /// ([`kana::canonical`]) and the caret moves one character at a time; romaji typed
    /// at the caret waits in `typing` until it composes. False for a segment shown in
    /// English letters, edited as typed.
    kana: bool,
    /// Keys typed at the caret that do not compose yet (kana editing only).
    typing: Composer,
    saved: EditSaved,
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
    /// Candidate mode.
    cand: Option<Cand>,
    /// Edit mode.
    edit: Option<Edit>,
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
    /// The English segments of the current reading with their class,
    /// recomputed whenever the keystrokes or the judged segments change.
    spellings: Vec<Spelling>,
    /// Log events not yet taken by `take_log_events`.
    events: Vec<LogEvent>,
    /// Where English segments are found besides the built-in rule
    /// ([`InputMachine::set_english_finder`]).
    finder: Option<std::sync::Arc<dyn EnglishFinder>>,
}

/// One English segment of the reading: its range and surface (how it flushes), its
/// class and the spelling as typed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Spelling {
    span: SpanCandidate,
    class: WordClass,
    typed: String,
}

/// One English segment of a letter run, in keystrokes: `[ks, ke)`, the reading
/// position where it starts, its class and the surface it flushes as.
#[derive(Clone, Debug)]
struct Eng {
    ks: usize,
    ke: usize,
    rs: usize,
    class: WordClass,
    surface: String,
}

/// How an English word flushes: as typed when the keystrokes have a capital letter
/// (`KeyBoard`, `Github`), otherwise as the finder writes it (`google` -> `Google`),
/// or as typed when it does not know (owner rulings 2026-12-26 「2b」 and 「1」).
fn english_surface(typed: &str, known: Option<&str>) -> String {
    match known {
        Some(k) if !typed.bytes().any(|b| b.is_ascii_uppercase()) && k.eq_ignore_ascii_case(typed) => k.to_string(),
        _ => typed.to_string(),
    }
}

/// One part of a flushed text, before the parts are grouped into [`FlushPiece`]s.
#[derive(Clone, Debug)]
struct Unit {
    /// Reading range `[rs, re)` it covers.
    rs: usize,
    re: usize,
    /// Flushed text.
    text: String,
    /// Reading for the log (the spelling for an English word).
    reading: String,
    english: bool,
    /// A judged segment (or the selected candidate): a piece may end after it.
    seg: bool,
    /// Keystroke position where it starts, when known without a search.
    ks: Option<usize>,
}

impl Unit {
    fn new(rs: usize, re: usize, text: &str, reading: &str) -> Unit {
        Unit { rs, re, text: text.to_string(), reading: reading.to_string(), english: false, seg: false, ks: None }
    }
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

fn prev_boundary(s: &str, p: usize) -> usize {
    s[..p].char_indices().next_back().map_or(0, |(i, _)| i)
}

fn next_boundary(s: &str, p: usize) -> usize {
    s[p..].chars().next().map_or(p, |c| p + c.len_utf8())
}

/// Bytes of the longest common prefix of `a` and `b` (a char boundary of both).
fn common_prefix(a: &str, b: &str) -> usize {
    let mut n = 0;
    for (x, y) in a.chars().zip(b.chars()) {
        if x != y {
            break;
        }
        n += x.len_utf8();
    }
    n
}

/// Bytes of the longest common suffix of `a` and `b`.
fn common_suffix(a: &str, b: &str) -> usize {
    let mut n = 0;
    for (x, y) in a.chars().rev().zip(b.chars().rev()) {
        if x != y {
            break;
        }
        n += x.len_utf8();
    }
    n
}

fn shift_seg(s: Seg, by: isize) -> Seg {
    let mv = |p: usize| (p as isize + by) as usize;
    Seg { start: mv(s.start), end: mv(s.end), cands: s.cands.into_iter().map(|(e, x)| (mv(e), x)).collect(), ..s }
}

fn push_span(text: &mut String, spans: &mut Vec<(usize, usize, SpanKind)>, s: &str, kind: SpanKind) {
    if !s.is_empty() {
        let start = text.len();
        text.push_str(s);
        spans.push((start, text.len(), kind));
    }
}

/// Ends the run of held parts whose last span is the last one in `spans` with 〕.
fn close_run(text: &mut String, spans: &mut [(usize, usize, SpanKind)]) {
    text.push(PENDING_CLOSE);
    if let Some(last) = spans.last_mut() {
        last.1 = text.len();
    }
}

impl InputMachine {
    /// Same as [`InputMachine::with_config`] with `rule = cfg` and the other fields at
    /// their defaults.
    pub fn new(cfg: RuleConfig) -> InputMachine {
        InputMachine::with_config(InputConfig { rule: cfg, ..InputConfig::default() })
    }

    pub fn with_config(cfg: InputConfig) -> InputMachine {
        // The reading index of the English word split is built here, once per process,
        // never inside a keystroke's judgment.
        words::warm();
        InputMachine {
            cfg,
            flushed: 0,
            survival: Vec::new(),
            head: String::new(),
            keys: String::new(),
            segs: Vec::new(),
            cand: None,
            edit: None,
            generation: 0,
            judged: None,
            reading: String::new(),
            log: String::new(),
            out: String::new(),
            spellings: Vec::new(),
            events: Vec::new(),
            finder: None,
        }
    }

    /// Finds English segments with `finder` as well as with the built-in rule (the
    /// owner's plan of 2026-12-26, `docs/english-mixing-plan.md`): for each letter run
    /// the finder's segments are used when it gives any answer; a word readable both
    /// ways at the end of the run that it left out stays one. Without a finder (or
    /// after `None`) only the built-in rule runs.
    pub fn set_english_finder(&mut self, finder: Option<std::sync::Arc<dyn EnglishFinder>>) {
        self.finder = finder;
        self.respell(true);
    }

    /// Whether [`InputMachine::set_english_finder`] gave a finder.
    pub fn has_english_finder(&self) -> bool {
        self.finder.is_some()
    }

    /// The log events since the last call, in the order they happened (drains).
    pub fn take_log_events(&mut self) -> Vec<LogEvent> {
        std::mem::take(&mut self.events)
    }

    /// Handles one key. True: fluentim eats the key; false: the application gets it. In
    /// both cases flushed text is taken with [`InputMachine::take_commit`] (the caller
    /// sends it before passing the key on).
    pub fn handle(&mut self, key: Key) -> bool {
        let eaten = if self.cand.is_some() {
            self.handle_candidate(key)
        } else if self.edit.is_some() {
            self.handle_edit(key)
        } else {
            self.handle_normal(key)
        };
        self.enforce_limit();
        eaten
    }

    fn handle_normal(&mut self, key: Key) -> bool {
        match key {
            Key::Char(c) if !c.is_ascii_graphic() => false,
            Key::Space if !self.is_active() => false,
            Key::Char(c) => {
                self.type_key(c);
                true
            }
            Key::Space => {
                // An English word and a half-width space flush.
                if !self.english_space(FlushTrigger::EnglishSpace) {
                    self.type_key(SPACE);
                }
                true
            }
            Key::Enter => {
                if self.is_active() {
                    // An English word before the period flushes as typed.
                    if let Some(end) = self.period_end()
                        && self.period_english(end).is_some()
                    {
                        self.flush_period(end, FlushTrigger::Enter);
                    }
                    self.flush_all(true, FlushTrigger::Enter);
                }
                // The boundary is recorded with an empty preedit too.
                self.events.push(LogEvent::Boundary(BoundaryCause::Enter));
                false
            }
            Key::Backspace => {
                if !self.is_active() {
                    // Only the count; nothing of what it removes.
                    self.events.push(LogEvent::PassBackspace);
                    return false;
                }
                self.remove_last_sound();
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
                // The first segment flushes at once as its judged surface;
                // with no judgment back yet the key is eaten and nothing flushes.
                if let Some(s) = self.segs.first()
                    && s.start == 0
                {
                    let end = s.end;
                    self.flush_prefix(end, FlushTrigger::Approve);
                }
                true
            }
            // A moving key flushes everything, clears the commit
            // log (also with an empty preedit) and goes to the application.
            Key::Left | Key::Right | Key::Up | Key::Down | Key::Move | Key::Escape => {
                self.commit_moving();
                false
            }
        }
    }

    /// BackSpace in normal input: removes the last sound. Unresolved romaji, an English
    /// word being typed or a segment shown in English letters at the end lose one
    /// keystroke; otherwise the keystrokes of the last sound of the reading go (one
    /// character, or two with a small kana: きゃ)
    /// (those left that compose to a prefix of the rest, plus [`kana::canonical`] groups
    /// for what they miss: `kitte` becomes `kixtu`, きっ). With no keystrokes left the
    /// kana at the start goes.
    fn remove_last_sound(&mut self) {
        let tail = compose(&self.keys);
        let shown_english = self.preedit().spans.last().is_some_and(|&(s, e, k)| {
            k != SpanKind::Romaji && self.preedit().text[s..e].chars().any(|c| c.is_ascii_alphabetic())
        });
        if self.keys.is_empty() {
            self.head.pop();
            return;
        }
        if !tail.pending().is_empty() || shown_english || self.english_tail(self.keys.len()).is_some() {
            self.keys.pop();
            return;
        }
        let kana = tail.kana();
        let Some(last) = kana.chars().next_back() else {
            self.keys.pop();
            return;
        };
        // A small kana goes with the kana before it (きゃ is one sound).
        let mut cut = kana.len() - last.len_utf8();
        if "ぁぃぅぇぉゃゅょゎ".contains(last)
            && let Some(before) = kana[..cut].chars().next_back()
        {
            cut -= before.len_utf8();
        }
        let target = &kana[..cut];
        // The longest prefix of the keystrokes that composes alone to a prefix of the
        // target.
        let cuts: Vec<usize> = self.keys.char_indices().map(|(i, _)| i).collect();
        for &p in cuts.iter().rev() {
            let c = compose(&self.keys[..p]);
            if c.pending().is_empty() && target.starts_with(c.kana()) {
                let rest = &target[c.kana().len()..];
                match kana::canonical(rest) {
                    Some(groups) => {
                        self.keys.truncate(p);
                        self.keys.push_str(&groups);
                    }
                    None => {
                        self.keys.pop();
                    }
                }
                return;
            }
        }
        self.keys.pop();
    }

    /// A character or Space ([`SPACE`]) typed at the end of the preedit.
    fn type_key(&mut self, c: char) {
        // The keystroke after a period flushes up to the period; the
        // keystroke itself starts the new preedit.
        if let Some(end) = self.period_end() {
            self.flush_period(end, FlushTrigger::Period);
        }
        self.keys.push(c);
        self.refresh();
        // Punctuation with no preceding segment flushes at once.
        if self.cfg.punct == Punct::Attach && self.reading.chars().all(is_punct) && !self.reading.is_empty() {
            let end = self.reading.len();
            self.flush_prefix(end, FlushTrigger::Punct);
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
            Key::Escape => {
                self.restore();
                true
            }
            // Edit mode off: as Escape.
            Key::Backspace if !self.cfg.edit => {
                self.restore();
                true
            }
            // The selected candidate's range goes back to its reading.
            Key::Backspace => {
                // The candidate mode is kept so
                // that Escape in edit mode returns to it.
                if let Some(c) = self.cand.take() {
                    let end = c.items[c.cursor].end;
                    let mut saved = self.edit_saved();
                    saved.cand = Some(Box::new(c));
                    if !self.enter_edit(0, end, saved.clone()) {
                        self.cand = saved.cand.map(|c| *c);
                    }
                }
                true
            }
            Key::Enter => {
                self.flush_all(true, FlushTrigger::Enter);
                self.events.push(LogEvent::Boundary(BoundaryCause::Enter));
                false
            }
            Key::Move => {
                self.commit_moving();
                false
            }
            Key::Char(c) if !c.is_ascii_graphic() => false,
            Key::Char(_) | Key::Space => {
                // The selected candidate flushes as
                // with Ctrl+K, then the key goes to the end of the rest as in normal input.
                // This flush keeps the commit log.
                self.flush_selected(FlushTrigger::Candidate);
                match key {
                    Key::Char(c) => self.type_key(c),
                    // Then Space as in normal input.
                    _ => {
                        if !self.english_space(FlushTrigger::EnglishSpace) {
                            self.type_key(SPACE);
                        }
                    }
                }
                true
            }
        }
    }

    fn handle_edit(&mut self, key: Key) -> bool {
        match key {
            Key::Char(c) if !c.is_ascii_graphic() => false,
            Key::Char(c) => {
                self.edit_insert(c);
                true
            }
            Key::Space => {
                self.edit_insert(SPACE);
                true
            }
            Key::Backspace => {
                self.edit_backspace();
                true
            }
            Key::Left => self.edit_left(),
            Key::Right => {
                self.edit_right();
                true
            }
            Key::Enter => {
                self.end_edit();
                true
            }
            Key::Convert => {
                self.end_edit();
                self.enter_candidate();
                true
            }
            Key::Escape => {
                self.restore_edit();
                true
            }
            Key::Approve | Key::Up | Key::Down | Key::Move => {
                self.end_edit();
                self.handle_normal(key)
            }
        }
    }

    pub fn mode(&self) -> Mode {
        if self.cand.is_some() {
            Mode::Candidate
        } else if self.edit.is_some() {
            Mode::Edit
        } else {
            Mode::Normal
        }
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

    /// Replaces the configuration. The preedit, the flushed text not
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
        let mut text = String::new();
        let mut spans = Vec::new();
        let mut from = 0;
        let mut caret = None;
        let mut rest = false;
        if let Some(c) = &self.cand {
            let it = &c.items[c.cursor];
            push_span(&mut text, &mut spans, &it.surface, SpanKind::Selected);
            from = it.end;
            caret = Some(0);
            rest = it.rest;
        }
        let pending = compose(&self.keys);
        match &self.edit {
            Some(e) => {
                self.render(&mut text, &mut spans, from, e.rs);
                if e.kana {
                    // The reading, the keys still waiting at the caret.
                    let rp = self.caret_reading(e);
                    let typing = e.typing.pending();
                    caret = Some(text.len() + (rp - e.rs) + typing.len());
                    let shown = format!("{}{typing}{}", &self.reading[e.rs..rp], &self.reading[rp..e.re]);
                    push_span(&mut text, &mut spans, &shown, SpanKind::Editing);
                } else {
                    caret = Some(text.len() + (e.caret - e.ks));
                    push_span(&mut text, &mut spans, &self.keys[e.ks..e.ke], SpanKind::Editing);
                }
                self.render(&mut text, &mut spans, e.re, self.reading.len());
                if e.ke < self.keys.len() {
                    push_span(&mut text, &mut spans, pending.pending(), SpanKind::Romaji);
                }
            }
            None => {
                self.render(&mut text, &mut spans, from, self.reading.len());
                // A spelling that stands for the unresolved romaji shows it.
                if !rest {
                    push_span(&mut text, &mut spans, pending.pending(), SpanKind::Romaji);
                }
            }
        }
        let caret = caret.unwrap_or(text.len());
        Preedit { text, caret, spans }
    }

    /// Shows the reading `[from, to)` as it would flush now: the judged segments inside
    /// it as their surface, the rest as hiragana. Each maximal run of held segments and
    /// not yet judged reading (after the last period) is wrapped in one 〔…〕 pair, which
    /// is part of the run's [`SpanKind::Pending`] spans (〔 in the first, 〕 in the last);
    /// decided segments and everything up to a period have no brackets. The brackets
    /// exist only in the preedit.
    fn render(&self, text: &mut String, spans: &mut Vec<(usize, usize, SpanKind)>, from: usize, to: usize) {
        let reading = &self.reading;
        let forced = self.period_end().unwrap_or(0);
        // (text, held) in order.
        let mut parts: Vec<(&str, bool)> = Vec::new();
        fn gap<'a>(parts: &mut Vec<(&'a str, bool)>, reading: &'a str, forced: usize, from: usize, to: usize) {
            let mid = forced.clamp(from, to);
            parts.push((&reading[from..mid], false));
            parts.push((&reading[mid..to], true));
        }
        let mut covered = from;
        for s in &self.segs {
            if s.start < covered || s.end > to {
                continue;
            }
            gap(&mut parts, reading, forced, covered, s.start);
            parts.push((&s.surface, !(s.decided || s.end <= forced)));
            covered = s.end;
        }
        if covered < to {
            gap(&mut parts, reading, forced, covered, to);
        }
        // Each part keeps its own span; a run's 〔 starts its first span and its 〕 ends
        // its last one.
        let mut open = false;
        for (s, held) in parts.into_iter().filter(|(s, _)| !s.is_empty()) {
            if held && !open {
                push_span(text, spans, &format!("{PENDING_OPEN}{s}"), SpanKind::Pending);
                open = true;
            } else if held {
                push_span(text, spans, s, SpanKind::Pending);
            } else {
                if open {
                    close_run(text, spans);
                    open = false;
                }
                push_span(text, spans, s, SpanKind::Decided);
            }
        }
        if open {
            close_run(text, spans);
        }
    }

    /// Flushes what the preedit shows (in candidate mode with the selected candidate),
    /// returns to [`Mode::Normal`] and clears the commit log (focus change, IME off).
    pub fn commit_all(&mut self) {
        self.commit_with(FlushTrigger::CommitAll);
        self.events.push(LogEvent::Boundary(BoundaryCause::CommitAll));
    }

    /// [`InputMachine::commit_all`] for a moving key: one `Boundary(Move)` instead.
    fn commit_moving(&mut self) {
        self.commit_with(FlushTrigger::Move);
        self.events.push(LogEvent::Boundary(BoundaryCause::Move));
    }

    /// The flush of [`InputMachine::commit_all`], without its boundary event.
    fn commit_with(&mut self, trigger: FlushTrigger) {
        // The edited segment flushes as the kana of its keystrokes.
        self.settle_typing();
        if let Some(e) = self.edit.take() {
            self.events.push(LogEvent::EditEnd { reading: String::new() });
            self.segs.retain(|s| s.end <= e.rs || s.start >= e.re);
        }
        if self.is_active() {
            self.flush_all(false, trigger);
        }
        self.cand = None;
        // Design memo "フォーカス移動 … 確定ログは無効にする".
        self.log.clear();
    }

    /// Same as [`InputMachine::commit_all`]: nothing typed is dropped.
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
            fixed: match &self.edit {
                Some(e) => self.edit_fixed(e),
                None => self.fixed_spans(),
            },
            spellings: self.spellings.iter().map(|s| s.span.clone()).collect(),
        })
    }

    pub fn apply_judgment(&mut self, ticket: &JudgeTicket, resp: &Response) -> bool {
        if ticket.generation != self.generation || ticket.reading != self.reading {
            return false;
        }
        if !covers(&self.reading, resp) {
            return false;
        }
        // Punctuation goes to the preceding segment before anything else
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
        // Readings approved with another candidate, while in the preedit.
        // An approval flushes the segment at once (E6, INTENT Corrections C4, C5), so the
        // set is always empty.
        let reselected = BTreeSet::new();
        // Survival of each segment's boundaries over reflected judgments
        // (stored below only when the judgment is reflected in normal input).
        let bounds: Vec<Bound> = judged
            .segments
            .iter()
            .map(|s| bound(self.flushed + s.start, self.flushed + s.end, &s.reading))
            .collect();
        let survival = carry_survival(&self.survival, &bounds);
        // Input segments to the right of each segment (`hold` and the marginal
        // judgment's depth count them the same way).
        let n = judged.segments.len();
        let right_done =
            if self.cfg.stable_k.get() == 1 { right_counts(n, Counting::Eng) } else { stable_counts(&survival, self.cfg.stable_k) };
        let reasons = match self.cfg.rule.judgment {
            Judgment::Margin => hold_reasons(&judged, &self.cfg.rule, &reselected, &none),
            Judgment::Marginal => marginal_hold_reasons(&judged, &self.cfg.rule, &reselected, &none, &right_done),
        };
        let met: Vec<bool> = reasons.iter().map(|r| r.is_empty()).collect();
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
                // A segment decided before keeps what its first decision was cut for.
                spelled_cut: decided
                    && self
                        .segs
                        .iter()
                        .find(|o| o.decided && o.start == s.start && o.end == s.end && o.surface == s.surface)
                        .map_or_else(|| ticket.spellings.iter().any(|sp| sp.start == s.end), |o| o.spelled_cut),
                cands: s
                    .candidates
                    .iter()
                    .filter(|c| c.start == s.start && c.end > c.start)
                    .map(|c| (c.end, c.surface.clone()))
                    .collect(),
            })
            .collect();
        // A judgment reflected in candidate mode flushes nothing; it only
        // builds the list when the list is still the range as hiragana.
        if self.cand.is_some() {
            self.segs = segs;
            self.judged = Some(self.generation);
            self.respell(false);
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
        // A judgment reflected in edit mode flushes nothing either; the
        // segments it keeps (same range and surface) keep their display.
        if self.edit.is_some() {
            self.segs = segs
                .into_iter()
                .map(|mut s| {
                    if let Some(o) =
                        self.segs.iter().find(|o| o.start == s.start && o.end == s.end && o.surface == s.surface)
                    {
                        s.decided = o.decided;
                        s.spelled_cut = o.spelled_cut;
                    }
                    s
                })
                .collect();
            self.judged = Some(self.generation);
            self.respell(false);
            self.enforce_limit();
            return true;
        }
        self.survival = bounds.into_iter().zip(survival.iter().copied()).collect();
        self.segs = segs;
        self.judged = Some(self.generation);
        self.respell(false);
        // With a period in the reading, everything up to it is already decided and flushes
        // on the next keystroke, so the rule flushes nothing now.
        let k = if self.period_end().is_some() {
            0
        } else {
            match self.cfg.rule.judgment {
                Judgment::Margin => flush_count(&met, &right_done, self.cfg.rule.hold),
                // The leading met run, with no `hold`; never the last segment.
                Judgment::Marginal => met.iter().take_while(|&&m| m).count().min(n.saturating_sub(1)),
            }
        };
        // Punctuation at the head of the reading has no preceding segment
        // in the preedit and flushes without waiting for the next segment.
        // A length-bound judgment flushes nothing implicitly.
        if lead > 0 && !judged.length_bound {
            self.flush_prefix(lead, FlushTrigger::Punct);
        }
        if k > 0 {
            let end = self.segs[k - 1].end;
            self.flush_prefix(end, FlushTrigger::Judgment);
        }
        self.enforce_limit();
        true
    }

    /// The fixed layout of the next judgment: the new end of the target after a resize.
    fn fixed_spans(&self) -> Vec<FixedSpan> {
        match self.cand.as_ref().and_then(|c| c.want) {
            Some(e) => vec![FixedSpan { end: e, surface: None }],
            None => Vec::new(),
        }
    }

    /// The candidate list of a segment at the head: its surface, the other surfaces of
    /// the same range, (with `other_ends`) the candidates ending elsewhere, and the range
    /// as hiragana. Range and surface pairs are unique.
    ///
    /// When an English segment starts at the head, its spelling as typed
    /// is in the list even if the judgment left it out: after the other surfaces of the
    /// same range, or (with `other_ends`) after the candidates ending elsewhere together
    /// with its range as hiragana.
    fn items_for(&self, s: &Seg, other_ends: bool) -> Vec<Item> {
        let reading = &self.reading;
        let head = self.head_spelling();
        let mut items: Vec<Item> = Vec::new();
        let mut add = |end: usize, surface: &str| {
            let item = match &head {
                Some((sp, it)) if sp.end == end && sp.surface == surface => it.clone(),
                _ => Item { end, surface: surface.to_string(), rest: false },
            };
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
        // The spelling as typed after the finder's way of writing it (`google`, `Google`).
        let typed = self.spellings.first().map(|s| s.typed.clone()).filter(|t| head.as_ref().is_some_and(|(sp, it)| !it.rest && *t != sp.surface));
        if let Some((sp, _)) = head.as_ref().filter(|(sp, _)| sp.end == s.end) {
            add(sp.end, &sp.surface);
            if let Some(t) = &typed {
                add(sp.end, t);
            }
        }
        if other_ends {
            for (e, surface) in &s.cands {
                if *e != s.end {
                    add(*e, surface);
                }
            }
            if let Some((sp, _)) = head.as_ref().filter(|(sp, _)| sp.end != s.end) {
                add(sp.end, &sp.surface);
                if let Some(t) = &typed {
                    add(sp.end, t);
                }
                add(sp.end, &reading[..sp.end]);
            }
        }
        add(s.end, &reading[..s.end]);
        items
    }

    /// The English segment that starts at the head of the reading and its candidate:
    /// the spelling as typed. When the word runs on into the unresolved
    /// romaji at the end, the candidate is the whole word and flushes that romaji too.
    fn head_spelling(&self) -> Option<(SpanCandidate, Item)> {
        let sp = self.spellings.first().map(|s| &s.span).filter(|s| s.start == 0 && self.reading.is_char_boundary(s.end))?;
        let typed = &self.spellings[0].typed;
        let resolved = self.keys.len().saturating_sub(compose(&self.keys).pending().len());
        let tail = self.keys.get(resolved..).unwrap_or_default();
        let runs_on = sp.end == self.reading.len()
            && !tail.is_empty()
            && tail.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            && self.keys.get(..resolved).is_some_and(|k| k.ends_with(typed.as_str()));
        let surface = if runs_on { format!("{}{tail}", sp.surface) } else { sp.surface.clone() };
        Some((sp.clone(), Item { end: sp.end, surface, rest: runs_on }))
    }

    fn kana_item(&self, end: usize) -> Item {
        Item { end, surface: self.reading[..end].to_string(), rest: false }
    }

    fn save(&self) -> Saved {
        Saved {
            segs: self.segs.clone(),
            judged: self.judged,
        }
    }

    /// The candidate state for the first segment of the preedit.
    fn target(&self, saved: Saved) -> Cand {
        match self.segs.first() {
            Some(s) if s.start == 0 => Cand { items: self.items_for(s, true), cursor: 0, want: None, built: true, saved },
            first => {
                let end = first.map_or(self.reading.len(), |s| s.start);
                let mut items = vec![self.kana_item(end)];
                // The spelling of an English segment at the head.
                if let Some((_, it)) = self.head_spelling().filter(|(sp, _)| sp.end == end) {
                    items.push(it);
                }
                Cand { items, cursor: 0, want: None, built: false, saved }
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

    /// Cycling wraps at both ends.
    fn step(&mut self, delta: isize) {
        if let Some(c) = self.cand.as_mut() {
            let n = c.items.len() as isize;
            c.cursor = (c.cursor as isize + delta).rem_euclid(n) as usize;
        }
    }

    /// Shrink or grow the range by one character, then rebuild the list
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

    /// Back to the preedit as it was right before Convert.
    fn restore(&mut self) {
        if let Some(c) = self.cand.take() {
            self.segs = c.saved.segs;
            self.judged = c.saved.judged;
            self.respell(false);
        }
    }

    /// Flushes the selected candidate (its surface, its range of the reading) and leaves
    /// candidate mode.
    fn flush_selected(&mut self, trigger: FlushTrigger) {
        self.note_reselect();
        let Some(c) = self.cand.take() else { return };
        let it = &c.items[c.cursor];
        let spelled = self.is_spelling(0, it.end, &it.surface);
        // A spelling takes the full-width space
        // right after it as U+0020.
        if it.rest {
            // The whole word as typed; its unresolved romaji goes with it.
            let unit = Unit { english: true, seg: true, ..Unit::new(0, it.end, &it.surface, &it.surface) };
            let pieces = self.pieces(vec![unit], self.keys.len(), trigger);
            self.emit(&it.surface);
            self.record(pieces);
            self.cut(it.end);
            self.head.clear();
            self.keys.clear();
            self.refresh();
        } else if spelled && self.reading[it.end..].starts_with(SPACE) {
            let end = it.end + SPACE.len_utf8();
            let text = format!("{} ", it.surface);
            let unit = Unit { english: true, seg: true, ..Unit::new(0, end, &text, &it.surface) };
            let pieces = self.pieces(vec![unit], self.drop_ke(end), trigger);
            self.emit(&text);
            self.record(pieces);
            self.cut(end);
        } else {
            let reading = if spelled { it.surface.as_str() } else { &self.reading[..it.end] };
            let unit = Unit { english: spelled, seg: true, ..Unit::new(0, it.end, &it.surface, reading) };
            let pieces = self.pieces(vec![unit], self.drop_ke(it.end), trigger);
            self.emit(&it.surface);
            self.record(pieces);
            self.cut(it.end);
        }
    }

    /// A `Reselect` event when the selected candidate is not item 0.
    fn note_reselect(&mut self) {
        let Some(c) = self.cand.as_ref() else { return };
        if c.cursor == 0 {
            return;
        }
        let spelled = |it: &Item| it.rest || self.is_spelling(0, it.end, &it.surface);
        let (first, it) = (&c.items[0], &c.items[c.cursor]);
        let event = LogEvent::Reselect {
            before: first.surface.clone(),
            after: it.surface.clone(),
            english: spelled(first) || spelled(it),
        };
        self.events.push(event);
    }

    /// Ctrl+K / Down in candidate mode: flush the selected candidate and open the next
    /// segment, or return to normal input when no reading is left.
    fn approve_and_flush(&mut self) {
        if self.cand.is_none() {
            return;
        }
        self.flush_selected(FlushTrigger::Candidate);
        if !self.reading.is_empty() {
            let saved = self.save();
            self.cand = Some(self.target(saved));
        }
    }

    fn edit_saved(&self) -> EditSaved {
        EditSaved {
            head: self.head.clone(),
            keys: self.keys.clone(),
            reading: self.reading.clone(),
            segs: self.segs.clone(),
            judged: self.judged,
            generation: self.generation,
            cand: None,
        }
    }

    /// Reading position of the keystroke cut `p` when it is clean: the keystrokes before
    /// it (unresolved romaji resolved by the last rule) and after it, composed alone and
    /// put side by side, give the reading of all keystrokes. `None` when a table row
    /// emits kana on both sides (`kit|te`). `0` and the end are always clean.
    fn clean_cut(&self, p: usize) -> Option<usize> {
        if p >= self.keys.len() {
            return Some(self.reading.len());
        }
        let mut l = compose(&self.keys[..p]);
        l.flush();
        let r = compose(&self.keys[p..]);
        let full = compose(&self.keys);
        let joined = format!("{}{}", l.kana(), r.kana());
        (joined == full.kana() && r.pending() == full.pending()).then(|| self.head.len() + l.kana().len())
    }

    /// The smallest clean keystroke range covering the reading `[a, b)`, as
    /// `(ks, ke, rs, re)`.
    fn cover(&self, a: usize, b: usize) -> (usize, usize, usize, usize) {
        let cuts: Vec<usize> = self.keys.char_indices().map(|(i, _)| i).chain([self.keys.len()]).collect();
        // Reading length before each cut with the romaji there resolved: equal to the
        // cut's reading position when the cut is clean.
        let mut rb = Vec::with_capacity(cuts.len());
        rb.push(self.head.len());
        let mut c = Composer::new();
        for ch in self.keys.chars() {
            c.push(ch);
            let mut f = c.clone();
            f.flush();
            rb.push(self.head.len() + f.kana().len());
        }
        let mut start = (0, self.head.len());
        for i in (0..cuts.len()).rev() {
            if rb[i] <= a
                && let Some(r) = self.clean_cut(cuts[i])
                && r <= a
            {
                start = (cuts[i], r);
                break;
            }
        }
        let last = cuts.len() - 1;
        let mut end = (self.keys.len(), self.reading.len());
        for i in 0..cuts.len() {
            if cuts[i] < start.0 || (rb[i] < b && i != last) {
                continue;
            }
            if let Some(r) = self.clean_cut(cuts[i])
                && (r >= b || i == last)
            {
                end = (cuts[i], r);
                break;
            }
        }
        (start.0, end.0, start.1, end.1)
    }

    /// Opens edit mode on the reading `[a, b)` with the caret at its end. False (and no
    /// change) when no keystroke maps to it.
    fn enter_edit(&mut self, a: usize, b: usize, saved: EditSaved) -> bool {
        let (ks, ke, rs, re) = self.cover(a, b);
        if ks == ke {
            return false;
        }
        self.events.push(LogEvent::EditEnter);
        let kana = self.kana_editable(rs, re);
        self.edit = Some(Edit { ks, ke, caret: ke, rs, re, kana, typing: Composer::new(), saved });
        if kana {
            self.regroup(re);
        }
        // The fixed layout changed: judge again with the edited range fixed.
        self.generation += 1;
        true
    }

    /// Whether the reading `[a, b)` is edited as kana: it has no ASCII letters and no
    /// segment over it shows any (an English word is edited as typed).
    fn kana_editable(&self, a: usize, b: usize) -> bool {
        self.reading.get(a..b).is_some_and(|r| !r.is_empty() && kana::canonical(r).is_some())
            && !self.segs.iter().any(|s| s.start < b && s.end > a && s.surface.chars().any(|c| c.is_ascii_alphabetic()))
    }

    /// Rewrites the edited keystrokes as one group per character ([`kana::canonical`]),
    /// the caret at the reading position `rp` in `[rs, re]`. The reading does not
    /// change; when the groups would change it the segment is edited as typed instead.
    fn regroup(&mut self, rp: usize) {
        let Some((ks, ke, rs, re)) = self.edit.as_ref().map(|e| (e.ks, e.ke, e.rs, e.re)) else { return };
        let groups = self.reading.get(rs..re).and_then(kana::canonical);
        let before = self.reading.get(rs..rp).and_then(kana::canonical);
        let ok = match (&groups, &before) {
            (Some(g), Some(_)) => {
                let mut keys = self.keys.clone();
                keys.replace_range(ks..ke, g);
                let old = std::mem::replace(&mut self.keys, keys);
                let same = self.compute_reading() == self.reading;
                if !same {
                    self.keys = old;
                }
                same
            }
            _ => false,
        };
        if let Some(e) = self.edit.as_mut() {
            e.kana = ok;
            if let (true, Some(g), Some(b)) = (ok, groups, before) {
                e.ke = ks + g.len();
                e.caret = ks + b.len();
            }
        }
    }

    /// Reading position of the caret.
    fn caret_reading(&self, e: &Edit) -> usize {
        let mut c = compose(self.keys.get(e.ks..e.caret).unwrap_or_default());
        c.flush();
        (e.rs + c.kana().len()).clamp(e.rs, e.re)
    }

    /// The next caret position one character over in kana editing: the nearest clean
    /// cut, or the end of the range.
    fn kana_step(&self, e: &Edit, forward: bool) -> usize {
        let mut p = e.caret;
        loop {
            p = if forward { next_boundary(&self.keys, p) } else { prev_boundary(&self.keys, p) };
            if forward && p >= e.ke {
                return e.ke;
            }
            if !forward && p <= e.ks {
                return e.ks;
            }
            if self.clean_cut(p).is_some() {
                return p;
            }
        }
    }

    /// Puts `text` (composed kana) in at the caret as keystroke groups.
    fn insert_kana(&mut self, text: &str) {
        let Some(e) = self.edit.as_mut() else { return };
        let keys = kana::canonical(text).unwrap_or_else(|| text.to_string());
        self.keys.insert_str(e.caret, &keys);
        e.caret += keys.len();
        e.ke += keys.len();
        self.edit_changed();
    }

    /// Kana editing: the keys still waiting at the caret go in as they compose when
    /// nothing follows (`n` is ん).
    fn settle_typing(&mut self) {
        let Some(e) = self.edit.as_mut() else { return };
        if !e.kana || e.typing.pending().is_empty() {
            return;
        }
        let mut t = std::mem::take(&mut e.typing);
        t.flush();
        let text = t.take_kana();
        self.insert_kana(&text);
    }

    /// Keeps both ends of the edited range on clean cuts, growing it where an edit made
    /// a cut unclean, and recomputes its reading range.
    fn fix_edit(&mut self) {
        let Some((mut ks, mut ke, caret)) = self.edit.as_ref().map(|e| (e.ks, e.ke, e.caret)) else { return };
        let rs = loop {
            match self.clean_cut(ks) {
                Some(r) => break r,
                None => ks = prev_boundary(&self.keys, ks),
            }
        };
        let re = loop {
            match self.clean_cut(ke) {
                Some(r) => break r,
                None => ke = next_boundary(&self.keys, ke),
            }
        };
        if let Some(e) = self.edit.as_mut() {
            e.ks = ks;
            e.ke = ke;
            e.rs = rs;
            e.re = re;
            e.caret = caret.clamp(ks, ke);
        }
    }

    /// After the keystrokes changed in edit mode: recompute the reading, keep the judged
    /// segments the change did not touch (moving those after it) and fix the range.
    fn edit_changed(&mut self) {
        if !self.is_active() {
            self.edit = None;
            self.segs.clear();
            self.refresh();
            return;
        }
        let new = self.compute_reading();
        if new != self.reading {
            self.generation += 1;
            let old = std::mem::take(&mut self.reading);
            let m = common_prefix(&old, &new);
            let tail = old.len() - common_suffix(&old[m..], &new[m..]);
            let by = new.len() as isize - old.len() as isize;
            self.segs = std::mem::take(&mut self.segs)
                .into_iter()
                .filter_map(|s| {
                    if s.end <= m {
                        Some(s)
                    } else if s.start >= tail {
                        Some(shift_seg(s, by))
                    } else {
                        None
                    }
                })
                .filter(|s| new.get(s.start..s.end) == Some(s.reading.as_str()))
                .collect();
            self.reading = new;
        }
        self.fix_edit();
        self.respell(true);
    }

    fn edit_insert(&mut self, ch: char) {
        let Some(e) = self.edit.as_mut() else { return };
        if e.kana {
            e.typing.push(ch);
            let text = e.typing.take_kana();
            if !text.is_empty() {
                self.insert_kana(&text);
            }
            return;
        }
        self.keys.insert(e.caret, ch);
        e.caret += ch.len_utf8();
        e.ke += ch.len_utf8();
        self.edit_changed();
    }

    fn edit_backspace(&mut self) {
        let Some(e) = self.edit.as_mut() else { return };
        if e.kana {
            if e.typing.pop() {
                return;
            }
            let e = e.clone();
            if e.caret > e.ks {
                // One character.
                let p = self.kana_step(&e, false);
                let n = e.caret - p;
                self.keys.replace_range(p..e.caret, "");
                if let Some(e) = self.edit.as_mut() {
                    e.caret -= n;
                    e.ke -= n;
                }
                self.edit_changed();
                return;
            }
            if e.ks > 0 {
                // The last character of the unit before: it joins the edited range.
                let (a, _) = self.unit_before(e.rs);
                if self.kana_editable(a, e.rs) {
                    self.segs.retain(|s| s.end <= a || s.start >= e.re);
                    let (ks, ke, rs, re) = self.cover(a, e.re);
                    if let Some(x) = self.edit.as_mut() {
                        (x.ks, x.ke, x.rs, x.re) = (ks, ke, rs, re);
                    }
                    self.regroup(e.rs);
                    self.generation += 1;
                    if self.edit.as_ref().is_some_and(|x| x.kana && x.caret > x.ks) {
                        self.edit_backspace();
                    }
                    return;
                }
            }
        }
        let Some(e) = self.edit.as_mut() else { return };
        if e.caret > e.ks {
            let p = prev_boundary(&self.keys, e.caret);
            let n = e.caret - p;
            self.keys.replace_range(p..e.caret, "");
            e.caret -= n;
            e.ke -= n;
        } else if e.ks > 0 {
            // The last keystroke of the segment before.
            let p = prev_boundary(&self.keys, e.ks);
            let n = e.ks - p;
            self.keys.replace_range(p..e.ks, "");
            e.ks -= n;
            e.caret -= n;
            e.ke -= n;
        } else if self.head.pop().is_none() {
            // The start of the preedit: nothing to remove.
            return;
        }
        self.edit_changed();
    }

    /// The unit left of the reading position `at`: the segment ending there, or the
    /// hiragana since the segment before.
    fn unit_before(&self, at: usize) -> (usize, usize) {
        match self.segs.iter().rev().find(|s| s.end <= at) {
            Some(s) if s.end == at => (s.start, s.end),
            Some(s) => (s.end, at),
            None => (0, at),
        }
    }

    /// The unit right of the reading position `at`.
    fn unit_after(&self, at: usize) -> (usize, usize) {
        match self.segs.iter().find(|s| s.start >= at) {
            Some(s) if s.start == at => (s.start, s.end),
            Some(s) => (at, s.start),
            None => (at, self.reading.len()),
        }
    }

    /// Edits the unit `[a, b)` instead; the segment left is converted again.
    fn move_edit(&mut self, a: usize, b: usize, at_end: bool) {
        let Some((rs, re)) = self.edit.as_ref().map(|e| (e.rs, e.re)) else { return };
        self.segs.retain(|s| s.end <= rs || s.start >= re);
        let (ks, ke, rs, re) = self.cover(a, b);
        let kana = self.kana_editable(rs, re);
        if let Some(e) = self.edit.as_mut() {
            e.ks = ks;
            e.ke = ke;
            e.rs = rs;
            e.re = re;
            e.caret = if at_end { ke } else { ks };
            e.kana = kana;
        }
        if kana {
            self.regroup(if at_end { re } else { rs });
        }
        self.generation += 1;
    }

    /// Left in edit mode; false when it passed the start of the preedit (everything
    /// flushed, the key goes to the application).
    fn edit_left(&mut self) -> bool {
        self.settle_typing();
        let Some(e) = self.edit.as_ref() else { return false };
        if e.caret > e.ks {
            let p = if e.kana { self.kana_step(e, false) } else { prev_boundary(&self.keys, e.caret) };
            if let Some(e) = self.edit.as_mut() {
                e.caret = p;
            }
            return true;
        }
        if e.ks == 0 {
            // A moving key, so one `Boundary(Move)`.
            self.commit_moving();
            return false;
        }
        let rs = e.rs;
        let (a, b) = self.unit_before(rs);
        self.move_edit(a, b, true);
        true
    }

    fn edit_right(&mut self) {
        self.settle_typing();
        let Some(e) = self.edit.as_ref() else { return };
        if e.caret < e.ke {
            let p = if e.kana { self.kana_step(e, true) } else { next_boundary(&self.keys, e.caret) };
            if let Some(e) = self.edit.as_mut() {
                e.caret = p;
            }
            return;
        }
        if e.ke >= self.keys.len() {
            self.end_edit();
            return;
        }
        let re = e.re;
        let (a, b) = self.unit_after(re);
        self.move_edit(a, b, false);
    }

    /// Back to normal input with the keystrokes as they are; the edited range is judged
    /// again (its last edit-mode judgment stays shown when it is current).
    fn end_edit(&mut self) {
        self.settle_typing();
        if let Some(e) = self.edit.take() {
            let reading = self.reading.get(e.rs..e.re).unwrap_or_default().to_string();
            self.events.push(LogEvent::EditEnd { reading });
            if self.judged != Some(self.generation) {
                self.segs.retain(|s| s.end <= e.rs || s.start >= e.re);
            }
            self.generation += 1;
            // The edited reading is classified again; nothing flushes.
            self.respell(true);
        }
    }

    /// Escape in edit mode: the state right before BackSpace, the
    /// keystrokes added and removed in edit mode dropped. Opened from candidate mode,
    /// back to that candidate mode with the same selected candidate, list and range
    /// (INTENT Corrections C4); its own Escape then returns to the preedit before
    /// Convert. The keystrokes are those of before BackSpace, so a judgment that was
    /// current then is current again and nothing is asked anew.
    fn restore_edit(&mut self) {
        if let Some(e) = self.edit.take() {
            self.events.push(LogEvent::EditCancel);
            let s = e.saved;
            self.head = s.head;
            self.keys = s.keys;
            self.reading = s.reading;
            self.segs = s.segs;
            self.cand = s.cand.map(|c| *c);
            self.generation += 1;
            self.judged = if s.judged == Some(s.generation) { Some(self.generation) } else { s.judged };
            self.respell(false);
        }
    }

    /// The fixed layout of a judgment in edit mode: the other segments with their
    /// surfaces, the hiragana between them and the edited range, each as one span, up to
    /// the last of them.
    fn edit_fixed(&self, e: &Edit) -> Vec<FixedSpan> {
        let mut out: Vec<FixedSpan> = Vec::new();
        let mut at = 0;
        let push = |out: &mut Vec<FixedSpan>, at: &mut usize, end: usize, surface: Option<String>| {
            if end > *at {
                out.push(FixedSpan { end, surface });
                *at = end;
            }
        };
        let mut edit_done = false;
        for s in self.segs.iter().filter(|s| s.end <= e.rs || s.start >= e.re) {
            if s.start < at {
                continue;
            }
            if !edit_done && s.start >= e.re {
                push(&mut out, &mut at, e.rs, None);
                push(&mut out, &mut at, e.re, None);
                edit_done = true;
            }
            push(&mut out, &mut at, s.start, None);
            push(&mut out, &mut at, s.end, Some(s.surface.clone()));
        }
        if !edit_done {
            push(&mut out, &mut at, e.rs, None);
            push(&mut out, &mut at, e.re, None);
        }
        out
    }

    /// Flush from the left while the preedit is over the limit.
    fn enforce_limit(&mut self) {
        if self.cand.is_some() {
            return;
        }
        loop {
            let len = self.preedit().text.len();
            if len <= PREEDIT_MAX_BYTES {
                return;
            }
            if self.edit.is_some() {
                self.end_edit();
                continue;
            }
            let excess = len - PREEDIT_MAX_BYTES;
            let end = match self.segs.first() {
                Some(s) if s.start == 0 => s.end,
                first => {
                    let gap = first.map_or(self.reading.len(), |s| s.start);
                    let mut end = 0;
                    for (i, c) in self.reading[..gap].char_indices() {
                        end = i + c.len_utf8();
                        if end >= excess {
                            break;
                        }
                    }
                    end
                }
            };
            if end == 0 {
                return;
            }
            self.flush_prefix(end, FlushTrigger::Limit);
        }
    }

    /// Byte end of the last character in the reading that [`is_period_like`] accepts
    /// under the current [`InputConfig::comma`].
    fn period_end(&self) -> Option<usize> {
        let comma = self.cfg.comma;
        self.reading.char_indices().rev().find(|&(_, c)| is_period_like(c, comma)).map(|(i, c)| i + c.len_utf8())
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
        self.respell(true);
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
    /// table rule (`n` -> ん) and leftover letters stay as typed. With
    /// `english` (Enter) a trailing English word flushes as typed.
    fn flush_all(&mut self, english: bool, trigger: FlushTrigger) {
        self.note_reselect();
        let mut c = compose(&self.keys);
        c.flush();
        let full = format!("{}{}", self.head, c.kana());
        let mut units = Vec::new();
        let (covered, half) = match &self.cand {
            // The spelling of a word still being typed takes its romaji.
            Some(c) if c.items[c.cursor].rest => {
                let it = &c.items[c.cursor];
                units.push(Unit { english: true, seg: true, ..Unit::new(0, full.len(), &it.surface, &it.surface) });
                (full.len(), None)
            }
            Some(c) => {
                let it = &c.items[c.cursor];
                let spelled = self.is_spelling(0, it.end, &it.surface);
                let reading = if spelled { it.surface.as_str() } else { full.get(..it.end).unwrap_or_default() };
                units.push(Unit { english: spelled, seg: true, ..Unit::new(0, it.end, &it.surface, reading) });
                (it.end, spelled.then_some(it.end))
            }
            None => (0, None),
        };
        let word = match english.then(|| self.english_tail(self.keys.len())).flatten() {
            Some(Eng { ks, rs, class: WordClass::English, surface, .. }) if rs >= covered && covered < full.len() => {
                Some((ks, rs, surface))
            }
            _ => None,
        };
        self.cand = None;
        let stop = word.as_ref().map_or(full.len(), |(_, rs, _)| *rs);
        self.text_units(&full, covered, stop, half, &mut units);
        if let Some((ks, rs, w)) = word {
            units.push(Unit { english: true, ks: Some(ks), ..Unit::new(rs, full.len(), &w, &w) });
        }
        let text: String = units.iter().map(|u| u.text.as_str()).collect();
        let pieces = self.pieces(units, self.keys.len(), trigger);
        self.emit(&text);
        self.record(pieces);
        self.flushed += full.len();
        self.head.clear();
        self.keys.clear();
        self.segs.clear();
        self.refresh();
    }

    /// Flushes the reading `[0, end)`: judged segments inside it as their surface, the
    /// rest as hiragana. When it ends with an English segment flushed as its spelling,
    /// the full-width space right after it flushes too, as U+0020.
    fn flush_prefix(&mut self, end: usize, trigger: FlushTrigger) {
        let end = match self.segs.iter().find(|s| s.end == end) {
            Some(s) if self.is_spelling(s.start, s.end, &s.surface) && self.reading[end..].starts_with(SPACE) => {
                end + SPACE.len_utf8()
            }
            _ => end,
        };
        let mut units = Vec::new();
        self.text_units(&self.reading, 0, end, None, &mut units);
        let text: String = units.iter().map(|u| u.text.as_str()).collect();
        let pieces = self.pieces(units, self.drop_ke(end), trigger);
        self.emit(&text);
        self.record(pieces);
        self.cut(end);
    }

    /// The text of `reading[from, to)` (`reading` starts with the current reading) as
    /// units appended to `units`: the judged segments inside it as their surface, the
    /// rest as hiragana. A full-width space right after a segment that flushes as its
    /// English spelling (or at `half`) becomes U+0020; after kana it stays. That U+0020 (and its
    /// reading) goes with the unit before
    /// it, so the English word's piece holds its space; the joined text is
    /// the same.
    fn text_units(&self, reading: &str, from: usize, to: usize, mut half: Option<usize>, units: &mut Vec<Unit>) {
        let mut covered = from;
        for s in &self.segs {
            if s.start < covered {
                continue;
            }
            if s.end > to {
                break;
            }
            if covered < s.start {
                half = self.gap_units(reading, covered, s.start, half, units);
            }
            let spelled = self.is_spelling(s.start, s.end, &s.surface);
            let read = if spelled { s.surface.as_str() } else { &reading[s.start..s.end] };
            push_unit(units, half, Unit { english: spelled, seg: true, ..Unit::new(s.start, s.end, &s.surface, read) });
            half = spelled.then_some(s.end);
            covered = s.end;
        }
        self.gap_units(reading, covered, to, half, units);
    }

    /// The units of an unjudged range `reading[from, to)`: hiragana, except that an
    /// [`WordClass::English`] segment inside it flushes as its spelling (a word the
    /// finder found before Japanese, `google` in `googleto`, flushed before its
    /// judgment came back). Returns the position after the last such spelling, for the
    /// full-width space rule, or `None`.
    fn gap_units(&self, reading: &str, from: usize, to: usize, mut half: Option<usize>, units: &mut Vec<Unit>) -> Option<usize> {
        let mut at = from;
        // The word at the end of the reading is the one being typed: its Space, period
        // and Enter rules flush it, as before.
        let words = self.spellings.iter().filter(|s| s.class == WordClass::English && s.span.end < self.reading.len());
        for sp in words {
            let (a, b) = (sp.span.start, sp.span.end);
            if a < at || b > to {
                continue;
            }
            if at < a {
                push_unit(units, half, Unit::new(at, a, &reading[at..a], &reading[at..a]));
                half = None;
            }
            let w = sp.span.surface.as_str();
            push_unit(units, half, Unit { english: true, ..Unit::new(a, b, w, w) });
            half = Some(b);
            at = b;
        }
        if at < to {
            push_unit(units, half, Unit::new(at, to, &reading[at..to], &reading[at..to]));
            half = None;
        }
        half
    }

    /// Groups the units of one flush into log pieces: a piece ends
    /// after a judged segment, before and after an English word, where the keystrokes
    /// have a clean cut at that reading position; elsewhere the units stay together.
    /// `ke` is the keystroke position where the flushed keystrokes end.
    fn pieces(&self, units: Vec<Unit>, ke: usize, trigger: FlushTrigger) -> Vec<FlushPiece> {
        let mut out = Vec::new();
        let n = units.len();
        let mut marks: Option<Vec<(usize, usize)>> = None;
        let mut ks = units.first().and_then(|u| u.ks).unwrap_or(0);
        let mut start = 0;
        for i in 0..n {
            let end = if i + 1 == n {
                Some(ke)
            } else if units[i].seg || units[i].english || units[i + 1].english {
                let next = &units[i + 1];
                next.ks.or_else(|| {
                    let marks = marks.get_or_insert_with(|| self.key_marks());
                    self.key_at(marks, next.rs)
                })
            } else {
                None
            };
            let Some(end) = end else { continue };
            let group = &units[start..=i];
            let piece = FlushPiece {
                surface: group.iter().map(|u| u.text.as_str()).collect(),
                reading: group.iter().map(|u| u.reading.as_str()).collect(),
                keys: self.keys.get(ks..end).unwrap_or_default().to_string(),
                english: group.len() == 1 && group[0].english,
                trigger,
            };
            if !(piece.surface.is_empty() && piece.reading.is_empty() && piece.keys.is_empty()) {
                out.push(piece);
            }
            ks = end.max(ks);
            start = i + 1;
        }
        out
    }

    /// Every keystroke cut with the reading length before it (romaji there resolved),
    /// as in [`InputMachine::cover`].
    fn key_marks(&self) -> Vec<(usize, usize)> {
        let mut out = vec![(0, self.head.len())];
        let mut c = Composer::new();
        for (i, ch) in self.keys.char_indices() {
            c.push(ch);
            let mut f = c.clone();
            f.flush();
            out.push((i + ch.len_utf8(), self.head.len() + f.kana().len()));
        }
        out
    }

    /// The first clean keystroke cut at the reading position `r`; 0 inside the kana
    /// that have no keystrokes.
    fn key_at(&self, marks: &[(usize, usize)], r: usize) -> Option<usize> {
        if r <= self.head.len() {
            return Some(0);
        }
        marks.iter().filter(|&&(_, rb)| rb == r).map(|&(p, _)| p).find(|&p| self.clean_cut(p) == Some(r))
    }

    /// The keystroke position where a flush of the reading `[0, end)` ends: where
    /// [`InputMachine::drop_reading_prefix`] cuts the keystrokes (its carried-over romaji
    /// included), or the resolved keystrokes when it keeps the rest as kana.
    fn drop_ke(&self, end: usize) -> usize {
        if end <= self.head.len() {
            return 0;
        }
        match self.drop_cut(end) {
            Some(p) => p,
            None => self.keys.len() - compose(&self.keys).pending().len(),
        }
    }

    /// Records the pieces of one flush.
    fn record(&mut self, pieces: Vec<FlushPiece>) {
        self.events.extend(pieces.into_iter().map(LogEvent::Flush));
    }

    /// True when `[start, end)` is an English segment and `surface` is its spelling.
    fn is_spelling(&self, start: usize, end: usize, surface: &str) -> bool {
        self.spellings.iter().any(|s| s.span.start == start && s.span.end == end && s.span.surface == surface)
    }

    /// The English segments of the current reading: the last English
    /// word of every letter run, as its reading range and its keystrokes as typed. The
    /// classes come from the lowercase spelling only.
    ///
    /// Only the keystrokes whose kana is in the reading count: unfinished romaji at the
    /// end is not judged, so it changes neither the spellings nor the
    /// generation; the run being typed counts up to it.
    fn compute_spellings(&self) -> Vec<Spelling> {
        let run = |c: char| c.is_ascii_alphanumeric() || c == '-';
        let resolved = self.keys.len().saturating_sub(compose(&self.keys).pending().len());
        let keys = self.keys.get(..resolved).unwrap_or_default();
        let mut out: Vec<Spelling> = Vec::new();
        let mut chars = keys.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            if !run(c) || chars.peek().is_some_and(|&(_, n)| run(n)) {
                continue;
            }
            let ke = i + c.len_utf8();
            for e in self.english_spans(ke) {
                let Some(re) = self.clean_cut(e.ke) else { continue };
                let after = out.last().map_or(0, |s| s.span.end);
                let rs = e.rs;
                if rs < re && rs >= after && self.reading.is_char_boundary(rs) && self.reading.is_char_boundary(re) {
                    let span = SpanCandidate { start: rs, end: re, surface: e.surface };
                    out.push(Spelling { span, class: e.class, typed: self.keys[e.ks..e.ke].to_string() });
                }
            }
        }
        out
    }

    /// Recomputes the English segments; with `bump`, a change asks for a new judgment
    /// even when the reading is the same (the case or the edited keystrokes changed).
    fn respell(&mut self, bump: bool) {
        let spellings = self.compute_spellings();
        if spellings != self.spellings {
            self.spellings = spellings;
            if bump {
                self.generation += 1;
            }
        }
    }

    /// The English segments of the letter run that ends at the keystroke position `ke`,
    /// left to right: the words its capitals mark ([`capital_spans`], owner ruling
    /// 2026-12-28 「2」), and the segments of [`InputMachine::lower_spans`] apart from them.
    fn english_spans(&self, ke: usize) -> Vec<Eng> {
        let lower = self.lower_spans(ke);
        let Some(keys) = self.keys.get(..ke) else { return lower };
        let start = keys.len() - keys.chars().rev().take_while(|&c| c.is_ascii_alphanumeric() || c == '-').map(char::len_utf8).sum::<usize>();
        let Some(w) = keys[start..].find(|c: char| c.is_ascii_alphabetic()).map(|f| start + f) else { return lower };
        let mut caps: Vec<Eng> = Vec::new();
        let starts = |reading: &str| self.finder.as_ref()?.word_starts(reading);
        let english: Vec<(usize, usize)> = lower.iter().filter(|l| l.ks >= w).map(|l| (l.ks - w, l.ke - w)).collect();
        for (a, b) in capital_spans(&keys[w..], ke == self.keys.len(), &english, &starts) {
            let (mut ks, e) = (w + a, w + b);
            // Lowercase letters right before the capital that do not read as kana
            // belong to the word (`keyBOARD`, not けyBOARD).
            if let Some(l) = lower.iter().find(|l| l.ks < ks && ks < l.ke)
                && {
                    let mut c = compose(&self.keys[l.ks..ks]);
                    c.flush();
                    c.kana().bytes().any(|b| b.is_ascii_alphabetic())
                }
            {
                ks = l.ks;
            }
            if let (Some(rs), Some(_)) = (self.clean_cut(ks), self.clean_cut(e)) {
                caps.push(Eng { ks, ke: e, rs, class: WordClass::English, surface: self.keys[ks..e].to_string() });
            }
        }
        if caps.is_empty() {
            return lower;
        }
        let mut out: Vec<Eng> = lower.into_iter().filter(|l| !caps.iter().any(|c| l.ks < c.ke && c.ks < l.ke)).collect();
        out.extend(caps);
        out.sort_by_key(|e| e.ks);
        out
    }

    /// [`InputMachine::english_spans`] from the lowercase spelling only.
    /// The run starts at the start of the keystrokes, after a Space or a
    /// punctuation key (any key that is not a letter, a digit or `-`) or at the end of a
    /// segment decided by a judgment (not one decided for the English spelling after it,
    /// `Seg::spelled_cut`), and begins with a letter. Classes come from the lowercase
    /// spelling only.
    ///
    /// With a finder that answers for the run: its segments whose keystroke ends are
    /// clean cuts, then the run's last word by the built-in rule when that is a word
    /// readable both ways ([`WordClass::Both`]) after them. Otherwise the built-in rule:
    /// the run's last English word ([`english_word`]).
    fn lower_spans(&self, ke: usize) -> Vec<Eng> {
        let Some(keys) = self.keys.get(..ke) else { return Vec::new() };
        let Some(mut start) = keys
            .char_indices()
            .rev()
            .take_while(|&(_, c)| c.is_ascii_alphanumeric() || c == '-')
            .last()
            .map(|(i, _)| i)
        else {
            return Vec::new();
        };
        // The finder reads the whole letter run: a judgment that came back while a word
        // was still being typed (`goog` decided as ごお) does not cut the word it finds.
        let whole = keys[start..].find(|c: char| c.is_ascii_alphabetic()).map(|f| start + f);
        let mut answer = whole.and_then(|w| Some((w, self.finder.as_ref()?.find(&keys[w..])?)));
        if answer.is_none() {
            // Segments decided by a reflected judgment (not those forced by a period), except
            // a boundary the judgment put there for the spelling being typed (INTENT C11).
            let ends: Vec<usize> = self.segs.iter().filter(|s| s.decided && !s.spelled_cut).map(|s| s.end).collect();
            if !ends.is_empty()
                && let Some(p) = (start + 1..ke).rev().find(|&p| self.clean_cut(p).is_some_and(|r| ends.contains(&r)))
            {
                start = p;
            }
        }
        let Some(first) = keys[start..].find(|c: char| c.is_ascii_alphabetic()) else { return Vec::new() };
        start += first;
        if answer.is_none() && Some(start) != whole {
            answer = self.finder.as_ref().and_then(|f| f.find(&keys[start..])).map(|found| (start, found));
        }
        if let Some((w, _)) = answer {
            start = w;
        }
        let run = &keys[start..];
        let rule = english_word(run);
        let typed = |a: usize, b: usize| self.keys[a..b].to_string();
        if let Some((_, found)) = answer {
            let mut out: Vec<Eng> = Vec::new();
            for sp in found {
                let (ks, e) = (start + sp.start, start + sp.end);
                if sp.start >= sp.end || e > ke || out.last().is_some_and(|l| l.ke > ks) {
                    continue;
                }
                let (Some(rs), Some(_)) = (self.clean_cut(ks), self.clean_cut(e)) else { continue };
                let class = match classify(&self.keys[ks..e]) {
                    WordClass::Japanese => WordClass::English,
                    c => c,
                };
                let surface = english_surface(&self.keys[ks..e], sp.surface.as_deref());
                out.push(Eng { ks, ke: e, rs, class, surface });
            }
            if let Some((off, WordClass::Both)) = rule
                && out.last().is_none_or(|l| l.ke <= start + off)
                && let Some(rs) = self.clean_cut(start + off)
            {
                out.push(Eng { ks: start + off, ke, rs, class: WordClass::Both, surface: typed(start + off, ke) });
            }
            return out;
        }
        let Some((off, class)) = rule else { return Vec::new() };
        let ks = match self.clean_cut(start + off) {
            Some(_) => start + off,
            None => start,
        };
        match self.clean_cut(ks) {
            Some(rs) => vec![Eng { ks, ke, rs, class, surface: typed(ks, ke) }],
            None => Vec::new(),
        }
    }

    /// The English segment that ends the letter run ending at `ke`, if any
    /// ([`InputMachine::english_spans`]).
    fn english_tail(&self, ke: usize) -> Option<Eng> {
        self.english_spans(ke).pop().filter(|e| e.ke == ke)
    }

    /// Space after an English word: everything left of it flushes,
    /// then the word as typed and U+0020; nothing stays. False (and no change) when the
    /// preedit does not end with an English word.
    fn english_space(&mut self, trigger: FlushTrigger) -> bool {
        let Some(Eng { ks, rs, class: WordClass::English, surface, .. }) = self.english_tail(self.keys.len()) else {
            return false;
        };
        let mut c = compose(&self.keys);
        c.flush();
        let full = self.head.len() + c.kana().len();
        let mut units = Vec::new();
        self.text_units(&self.reading, 0, rs, None, &mut units);
        units.push(Unit { english: true, ks: Some(ks), ..Unit::new(rs, full, &format!("{surface} "), &surface) });
        let text: String = units.iter().map(|u| u.text.as_str()).collect();
        let pieces = self.pieces(units, self.keys.len(), trigger);
        self.emit(&text);
        self.record(pieces);
        self.flushed += full;
        self.head.clear();
        self.keys.clear();
        self.segs.clear();
        self.refresh();
        true
    }

    /// The English word right before the last period-class character, which ends at the
    /// reading position `end`: (keystroke start, keystroke end, reading start).
    fn period_english(&self, end: usize) -> Option<(usize, usize, usize, String)> {
        let at = prev_boundary(&self.reading, end);
        let q = self
            .keys
            .char_indices()
            .rev()
            .filter(|&(_, c)| c.is_ascii_punctuation() && c != '-')
            .map(|(i, _)| i)
            .find(|&p| self.clean_cut(p) == Some(at))?;
        match self.english_tail(q)? {
            Eng { ks, rs, class: WordClass::English, surface, .. } => Some((ks, q, rs, surface)),
            _ => None,
        }
    }

    /// The flush up to a period: an English word right before the
    /// period flushes as typed, without a space.
    fn flush_period(&mut self, end: usize, trigger: FlushTrigger) {
        let Some((ks, ke, rs, w)) = self.period_english(end) else {
            self.flush_prefix(end, trigger);
            return;
        };
        let at = prev_boundary(&self.reading, end);
        let mut units = Vec::new();
        self.text_units(&self.reading, 0, rs, None, &mut units);
        units.push(Unit { english: true, ks: Some(ks), ..Unit::new(rs, at, &w, &w) });
        let period = &self.reading[at..end];
        units.push(Unit { ks: Some(ke), ..Unit::new(at, end, period, period) });
        let text: String = units.iter().map(|u| u.text.as_str()).collect();
        let pieces = self.pieces(units, self.drop_ke(end), trigger);
        self.emit(&text);
        self.record(pieces);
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
        self.refresh();
    }

    /// Removes the reading `[0, end)` from the keystrokes so that the flushed reading
    /// plus the remaining reading equals the typed reading.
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
        if let Some(p) = self.drop_cut(end) {
            let c = compose(&self.keys[..p]);
            self.head.clear();
            self.keys = format!("{}{}", c.pending(), &self.keys[p..]);
            return;
        }
        let at = end - self.head.len();
        let full = compose(&self.keys);
        self.head = full.kana()[at..].to_string();
        self.keys = full.pending().to_string();
    }

    /// The keystroke cut of [`InputMachine::drop_reading_prefix`] for `end` past the
    /// kana without keystrokes: the shortest prefix whose kana is exactly the flushed
    /// reading and whose unresolved romaji, carried over, keeps the rest. `None` when no
    /// keystroke prefix ends there.
    fn drop_cut(&self, end: usize) -> Option<usize> {
        let at = end.checked_sub(self.head.len())?;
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
                return Some(p);
            }
        }
        None
    }
}

/// Appends `u`; when `half` is at its start and its text starts with [`SPACE`], that
/// space becomes U+0020 at the end of the unit before (with the space's reading), as
/// the flushed text always had it.
fn push_unit(units: &mut Vec<Unit>, half: Option<usize>, mut u: Unit) {
    if half == Some(u.rs)
        && let Some(rest) = u.text.strip_prefix(SPACE).map(str::to_string)
    {
        match units.last_mut() {
            Some(prev) => {
                prev.text.push(' ');
                if let Some(r) = u.reading.strip_prefix(SPACE).map(str::to_string) {
                    prev.re += SPACE.len_utf8();
                    u.rs += SPACE.len_utf8();
                    u.reading = r;
                }
                u.text = rest;
            }
            None => u.text = format!(" {rest}"),
        }
    }
    if !u.text.is_empty() || u.rs < u.re {
        units.push(u);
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
