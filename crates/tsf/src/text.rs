//! What a text service writes into the document after each change: the text
//! to commit and the preedit, with the preedit's caret and spans in UTF-16
//! code units (TSF's unit) instead of the machine's UTF-8 byte offsets.

use fluentim_input::{Preedit, SpanKind};

/// The look of a preedit span: every span is underlined; the target of
/// candidate mode is also highlighted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Input,
    Focused,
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
}

impl Render {
    /// From the machine's commit text and preedit.
    pub fn new(commit: &str, preedit: &Preedit) -> Render {
        let to16 = |byte: usize| utf16_offset(&preedit.text, byte);
        Render {
            commit: commit.encode_utf16().collect(),
            preedit: preedit.text.encode_utf16().collect(),
            caret: to16(preedit.caret),
            spans: preedit
                .spans
                .iter()
                .filter(|(a, b, _)| a < b)
                .map(|&(a, b, kind)| {
                    let look = if kind == SpanKind::Selected { Look::Focused } else { Look::Input };
                    (to16(a), to16(b), look)
                })
                .collect(),
        }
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
