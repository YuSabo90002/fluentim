//! UTF-8 byte offsets of the machine -> UTF-16 units of TSF.

use fluentim_input::{Preedit, SpanKind};
use fluentim_tsf::text::{Look, Render, utf16_offset};

#[test]
fn offsets_count_utf16_units() {
    let s = "aかb𠮷c";
    assert_eq!(utf16_offset(s, 0), 0);
    assert_eq!(utf16_offset(s, 1), 1); // after a
    assert_eq!(utf16_offset(s, 4), 2); // after か (3 bytes, 1 unit)
    assert_eq!(utf16_offset(s, 5), 3); // after b
    assert_eq!(utf16_offset(s, 9), 5); // after 𠮷 (4 bytes, 2 units)
    assert_eq!(utf16_offset(s, 10), 6);
    // Inside a character: its start. Past the end: the end.
    assert_eq!(utf16_offset(s, 2), 1);
    assert_eq!(utf16_offset(s, 100), 6);
}

#[test]
fn render_converts_caret_and_spans() {
    let text = "漢字かな𠮷".to_string();
    let preedit = Preedit {
        caret: text.len(),
        spans: vec![(0, 6, SpanKind::Decided), (6, 12, SpanKind::Selected), (12, 12, SpanKind::Pending), (12, 16, SpanKind::Pending)],
        text,
    };
    let r = Render::new("確定", &preedit);
    assert_eq!(r.commit, "確定".encode_utf16().collect::<Vec<_>>());
    assert_eq!(r.preedit, "漢字かな𠮷".encode_utf16().collect::<Vec<_>>());
    assert_eq!(r.caret, 6);
    // The empty span is dropped.
    assert_eq!(r.spans, vec![(0, 2, Look::Input), (2, 4, Look::Focused), (4, 6, Look::Input)]);
    assert!(!r.is_empty());
}

#[test]
fn empty_render() {
    let r = Render::new("", &Preedit { text: String::new(), caret: 0, spans: vec![] });
    assert!(r.is_empty());
}
