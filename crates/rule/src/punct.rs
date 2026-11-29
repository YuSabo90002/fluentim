//! Punctuation attached to the preceding segment and not counted as a segment of its
//! own (sekkai M005 SC7, E9, E10).
//!
//! The engine puts a comma at the head of the next segment or makes it a segment of its
//! own. [`attach_punct`] moves it to the end of the preceding segment, so the comma
//! flushes with that segment and never counts as an input segment to the right. The
//! reading passed to the engine does not change (the caller's responsibility), and the
//! ordering against period forcing belongs to the state machine, not here.

use crate::engine::SegmentView;

/// Punctuation characters (sekkai M005 E10). Romaji `,` and `.` arrive here already
/// converted to `、` and `。`; other symbols (`・`, `…`, half-width `?`, `!`, `,`, `.`)
/// stay ordinary segments. Narrower than [`crate::PERIODS`] and [`crate::COMMAS`].
pub const PUNCT: &[char] = &['、', '。', '，', '．', '？', '！'];

/// True when `c` is in [`PUNCT`] (sekkai M005 E10).
pub fn is_punct(c: char) -> bool {
    PUNCT.contains(&c)
}

/// How punctuation is counted (sekkai M005 E1). `Attach` (default): attached to the
/// preceding segment and not counted. `Count`: the M003 way, as the engine segments it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Punct {
    #[default]
    Attach,
    Count,
}

/// Parses `"attach"` or `"count"`. The caller trims surrounding whitespace.
pub fn parse_punct(s: &str) -> Result<Punct, String> {
    match s {
        "attach" => Ok(Punct::Attach),
        "count" => Ok(Punct::Count),
        _ => Err(format!("attach か count でなければなりません（{s:?}）")),
    }
}

/// The segments after [`attach_punct`].
#[derive(Clone, Debug, PartialEq)]
pub struct Attached {
    /// Bytes of punctuation at the head of the reading with no preceding segment. The
    /// caller flushes them at once without waiting for the next segment (sekkai M005 E9).
    pub lead: usize,
    /// Covers the reading from `lead` to the end, left to right without gaps, in the
    /// same coordinates as the input.
    pub segments: Vec<SegmentView>,
}

/// Byte length of the run of [`PUNCT`] characters at the head of `s`.
fn punct_prefix(s: &str) -> usize {
    s.char_indices().find(|&(_, c)| !is_punct(c)).map_or(s.len(), |(i, _)| i)
}

/// Moves the punctuation at the head of each segment's reading to the preceding segment
/// (sekkai M005 SC7, E9, E10).
///
/// `segments` are the judgment's segments, covering the reading left to right without
/// gaps (`start`/`end` are byte positions in the reading).
///
/// 1. A segment whose reading starts with a run of [`PUNCT`] characters, and whose
///    surface starts with the same run, gives that run to the preceding segment (added
///    to its `end`, `reading` and `surface`; removed from its own `start`, `reading` and
///    `surface`).
/// 2. A segment whose reading is all [`PUNCT`] is merged whole into the preceding one.
/// 3. Consecutive punctuation all attaches to the preceding segment.
/// 4. A run with no preceding segment becomes `lead` (sekkai M005 E9).
/// 5. The receiving segment keeps its `margin`, `agree`, `homophone_gap`, `unknown`,
///    `candidates` and `unconstrained_differs`; those of a merged punctuation-only
///    segment are dropped.
/// 6. A segment whose surface does not start with its reading's run, and characters
///    outside [`PUNCT`], are not moved.
pub fn attach_punct(segments: &[SegmentView]) -> Attached {
    let mut lead = 0;
    let mut out: Vec<SegmentView> = Vec::with_capacity(segments.len());
    for seg in segments {
        let p = punct_prefix(&seg.reading);
        if p == 0 || !seg.surface.starts_with(&seg.reading[..p]) {
            out.push(seg.clone());
            continue;
        }
        let run = &seg.reading[..p];
        let whole = p == seg.reading.len();
        match out.last_mut() {
            Some(prev) if whole => {
                prev.end = seg.end;
                prev.reading.push_str(&seg.reading);
                prev.surface.push_str(&seg.surface);
            }
            Some(prev) => {
                prev.end = seg.start + p;
                prev.reading.push_str(run);
                prev.surface.push_str(run);
                out.push(strip_head(seg, p));
            }
            // A leading punctuation-only segment with a longer surface cannot go to
            // `lead` without losing surface text; it stays as it is (rule 6).
            None if whole && seg.surface.len() != p => out.push(seg.clone()),
            None if whole => lead += p,
            None => {
                lead += p;
                out.push(strip_head(seg, p));
            }
        }
    }
    Attached { lead, segments: out }
}

fn strip_head(seg: &SegmentView, p: usize) -> SegmentView {
    let mut s = seg.clone();
    s.start += p;
    s.reading = seg.reading[p..].to_string();
    s.surface = seg.surface[p..].to_string();
    s
}
