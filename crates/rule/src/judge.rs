//! The judgment seam shared by the converters: the request a caller passes, the
//! per-segment view and response a judgment returns, and the [`Judge`] trait.
//!
//! Positions are UTF-8 byte offsets into the request's reading.

use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SpanCandidate {
    pub start: usize,
    pub end: usize,
    pub surface: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedSpan {
    pub end: usize,
    pub surface: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub left_context: &'a str,
    pub reading: &'a str,
    pub fixed: &'a [FixedSpan],
    pub right_context: usize,
    pub detect: bool,
    /// Where the reading is cut for the truncated judgment. `None`: each judged segment
    /// `i` is judged on the reading cut at the end of engine segment
    /// `min(i + right_context, n - 1)`. `Some(c)`: `right_context` is unused;
    /// judged segments ending at or before `c` take their surface, margin, agree and
    /// candidates from the judgment of `reading[..c]` (the full judgment when
    /// `c == reading.len()`), the others from the full judgment. `c` must satisfy
    /// `0 < c <= reading.len()` on a character boundary, or the judgment fails.
    pub cut: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SegmentView {
    pub start: usize,
    pub end: usize,
    pub reading: String,
    pub surface: String,
    pub margin: f64,
    pub agree: bool,
    pub homophone_gap: f64,
    pub unknown: bool,
    pub candidates: Vec<SpanCandidate>,
    pub unconstrained_differs: Option<bool>,
    /// The per-segment statistic of the marginal judgment, in [0, 1]: the
    /// matched pruned-DAG edge's fused marginal (or its `attn_marginal` under
    /// the fallback), 0.0 when no edge matches, 1.0 for a decided span or a
    /// non-trailing English spelling, 0.0 for a trailing spelling. Read only
    /// under `Judgment::Marginal`.
    pub marginal: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Response {
    pub segments: Vec<SegmentView>,
    pub draft: Vec<SpanCandidate>,
    pub fallback_used: bool,
    pub surviving_candidates: usize,
    pub memo: bool,
    pub elapsed: Duration,
    /// True when the judgment hit the converter's length bound: the segments
    /// follow the draft conversion and their margins and gaps are not judged.
    pub length_bound: bool,
}

/// One piece the IME committed, for local learning (issue #4): its reading
/// (hiragana, as the machine had it) and the text committed for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitPiece {
    pub reading: String,
    pub surface: String,
    /// The user chose it: a candidate other than the judged one (Ctrl+J), or
    /// the range fixed in edit mode. Learned more strongly than a piece the IME
    /// committed by itself.
    pub chosen: bool,
}

/// What one flush committed, in order (one sentence of the commit stream).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Commit {
    pub pieces: Vec<CommitPiece>,
}

/// A word the user registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserWord {
    /// Hiragana (and ー).
    pub reading: String,
    pub surface: String,
    /// It inflects; the reading ends in い.
    pub adjective: bool,
}

/// The files of what a judge has learned: `(file name, contents)`.
pub type Learned = Vec<(&'static str, String)>;

/// The saved files of what a judge learned, as [`Judge::sync_learned`] uses
/// them.
pub trait LearnedFiles {
    /// The text of the file `name` now (`None`: no such file).
    fn read(&mut self, name: &str) -> Option<String>;
    /// Holds the files for this process alone until the sync ends (a lock
    /// other processes respect); returns whether it does. Read again after
    /// it: another process may have written meanwhile.
    fn lock(&mut self) -> bool;
    /// Replaces the file `name` with `text` (under the lock); returns
    /// whether it did.
    fn write(&mut self, name: &'static str, text: &str) -> bool;
}

pub trait Judge {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response>;
    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>>;

    /// Learns from what the user committed. Everything stays in memory; the
    /// caller saves [`Judge::take_learned`]. The default learns nothing, so the
    /// evaluation and other judges keep their behavior.
    fn learn(&mut self, commit: &Commit) {
        let _ = commit;
    }

    /// Turns local learning on or off. Off: nothing is learned and what was
    /// learned is not used, but kept for when it is turned on again. The
    /// default does nothing.
    fn set_learning(&mut self, on: bool) {
        let _ = on;
    }

    /// Replaces the words the user registered. They are used also while
    /// learning is off. The default ignores them.
    fn set_user_words(&mut self, words: &[UserWord]) {
        let _ = words;
    }

    /// What has been learned, when it changed since the last call (`None`
    /// otherwise, and always while learning is off). The default has nothing.
    fn take_learned(&mut self) -> Option<Learned> {
        None
    }

    /// Brings the saved files and what was learned together. A judge whose
    /// files several processes share merges what the others wrote. The
    /// default saves [`Judge::take_learned`] under the lock and reads
    /// nothing.
    fn sync_learned(&mut self, files: &mut dyn LearnedFiles) {
        if let Some(learned) = self.take_learned()
            && files.lock()
        {
            for (name, text) in learned {
                files.write(name, &text);
            }
        }
    }

    /// [`Judge::judge`] with English spellings as candidates of their spans of
    /// `req.reading` (byte ranges on character boundaries, ascending, non-overlapping;
    /// ASCII surfaces as typed). Empty `spellings` means the same as `judge`. The
    /// default ignores `spellings`, so other implementations keep their behavior.
    fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        let _ = spellings;
        self.judge(req)
    }
}
