//! What happened in the state machine, as events for the input log.
//!
//! The machine only collects these in memory; [`crate::InputMachine::take_log_events`]
//! drains them in the order they happened. Whether anything is recorded, the time, the
//! English character counts and the file are the caller's business (the fcitx5 layer):
//! this crate does no file, network or process I/O and never reads a log back.
//!
//! Invariant: over any period, the `surface` of every [`LogEvent::Flush`] joined in
//! order equals what [`crate::InputMachine::take_commit`] returned in that period,
//! joined in order.

/// One event of the state machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogEvent {
    Flush(FlushPiece),
    /// A candidate other than item 0 (the judged surface) was flushed; emitted right
    /// before that Flush.
    Reselect { before: String, after: String, english: bool },
    EditEnter,
    /// Edit mode ended with Enter or by moving out (the edited range is judged
    /// again): `reading` is that range's reading, for local learning (the piece
    /// later flushed with this reading was fixed by the user). Empty when the
    /// edit ended because everything was flushed (the range went out as kana).
    EditEnd { reading: String },
    EditCancel,
    /// BackSpace in normal input with an empty preedit (the application gets it).
    PassBackspace,
    Boundary(BoundaryCause),
}

/// One piece of a flush: the flushed reading cut at the ends of judged segments where
/// the keystrokes have a clean cut (the keystrokes on each side, composed alone, give
/// the reading). Segments a table row crosses stay one piece. An English word (flushed
/// as its spelling) is one piece with `english` set, the U+0020 flushed after it
/// included in its `surface`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlushPiece {
    /// The text flushed for this piece.
    pub surface: String,
    /// The reading as the machine had it (U+3000 and punctuation included); for an
    /// English piece the spelling as typed (without the trailing space).
    pub reading: String,
    /// The keystrokes that made the reading, in order (printable ASCII and U+3000). The
    /// unresolved romaji carried over at the end of a flush may also start the next
    /// piece; kana left without keystrokes (after a flush cut a table row) have none;
    /// keystrokes removed with BackSpace in the preedit are not here.
    pub keys: String,
    pub english: bool,
    pub trigger: FlushTrigger,
}

/// What made a flush.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlushTrigger {
    /// A reflected judgment.
    Judgment,
    /// The keystroke after a period: up to the period.
    Period,
    /// Punctuation with no preceding segment (on the keystroke or the judgment).
    Punct,
    /// An English word and Space (the Japanese before it too).
    EnglishSpace,
    /// Enter (normal input and candidate mode).
    Enter,
    /// A moving key or Escape in normal input (also Left past the start in edit mode).
    Move,
    /// [`crate::InputMachine::commit_all`] and [`crate::InputMachine::reset`].
    CommitAll,
    /// Ctrl+K in normal input.
    Approve,
    /// The selected candidate (Ctrl+K, Down, a character or Space in candidate mode).
    Candidate,
    /// The preedit limit.
    Limit,
}

/// What ended the input context: recorded even with an empty preedit, after the flush
/// it caused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundaryCause {
    Enter,
    Move,
    CommitAll,
}
