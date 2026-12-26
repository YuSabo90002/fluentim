//! What a text service writes into the document after each change: the text
//! to commit and the preedit, with the preedit's caret and spans in UTF-16
//! code units (TSF's unit) instead of the machine's UTF-8 byte offsets, and
//! the candidate window of candidate mode.

use fluentim_core::Pending;
use fluentim_input::{Candidates, PENDING_CLOSE, PENDING_OPEN, Preedit, SpanKind};

use crate::candidates::CandidateView;

/// The look of a preedit span: every span is underlined; the target of
/// candidate mode and the segment being edited in edit mode are also
/// highlighted; with `pending = color` the held and not
/// yet judged parts are blue with a dotted underline instead of in 〔…〕.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Input,
    Focused,
    Pending,
}

impl Look {
    pub const ALL: [Look; 3] = [Look::Input, Look::Focused, Look::Pending];

    /// The position of `self` in [`Look::ALL`].
    pub fn index(self) -> usize {
        Look::ALL.iter().position(|&l| l == self).expect("listed")
    }
}

/// One change to show: `commit` goes into the document for good, then the
/// preedit follows it as the composition.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Render {
    pub commit: Vec<u16>,
    pub preedit: Vec<u16>,
    /// Caret in the preedit (UTF-16 units).
    pub caret: u32,
    /// Spans of the preedit (UTF-16 units, end exclusive).
    pub spans: Vec<(u32, u32, Look)>,
    /// The candidate window (`None`: hidden).
    pub candidates: Option<CandidateView>,
}

impl Render {
    /// From the machine's commit text, preedit and candidate list. With
    /// [`Pending::Color`] the 〔〕 around the pending runs are dropped and the
    /// pending spans get [`Look::Pending`]; with [`Pending::Bracket`] the
    /// preedit is shown as the machine wrote it.
    pub fn new(commit: &str, preedit: &Preedit, candidates: Option<&Candidates>, pending: Pending) -> Render {
        let color = pending == Pending::Color;
        // Byte offsets of the dropped brackets (each one UTF-16 unit).
        let mut dropped: Vec<usize> = Vec::new();
        if color {
            for &(a, b, kind) in &preedit.spans {
                if kind != SpanKind::Pending {
                    continue;
                }
                for (i, c) in preedit.text[a.min(b)..b].char_indices() {
                    if c == PENDING_OPEN || c == PENDING_CLOSE {
                        dropped.push(a + i);
                    }
                }
            }
        }
        let to16 = |byte: usize| {
            utf16_offset(&preedit.text, byte) - dropped.iter().filter(|&&p| p < byte).count() as u32
        };
        let text: String = preedit
            .text
            .char_indices()
            .filter(|(i, _)| !dropped.contains(i))
            .map(|(_, c)| c)
            .collect();
        Render {
            commit: commit.encode_utf16().collect(),
            preedit: text.encode_utf16().collect(),
            caret: to16(preedit.caret),
            spans: preedit
                .spans
                .iter()
                .map(|&(a, b, kind)| {
                    let look = match kind {
                        SpanKind::Selected | SpanKind::Editing => Look::Focused,
                        SpanKind::Pending if color => Look::Pending,
                        _ => Look::Input,
                    };
                    (to16(a), to16(b), look)
                })
                .filter(|(a, b, _)| a < b)
                .collect(),
            candidates: candidates.and_then(CandidateView::new),
        }
    }

    /// The span the candidate window goes under: the target of candidate
    /// mode, or the caret when there is none.
    pub fn anchor(&self) -> (u32, u32) {
        self.spans
            .iter()
            .find(|s| s.2 == Look::Focused)
            .map_or((self.caret, self.caret), |&(a, b, _)| (a, b))
    }

    /// Whether nothing changes in the document.
    pub fn is_empty(&self) -> bool {
        self.commit.is_empty() && self.preedit.is_empty()
    }
}

/// The UTF-16 offset of the UTF-8 byte offset `byte` in `text` (clamped to
/// the text; a byte inside a character counts from that character's start).
pub fn utf16_offset(text: &str, byte: usize) -> u32 {
    let mut units = 0u32;
    for (i, c) in text.char_indices() {
        if i >= byte {
            break;
        }
        if i + c.len_utf8() > byte {
            break;
        }
        units += c.len_utf16() as u32;
    }
    units
}
