//! UTF-8 byte offsets of the machine -> UTF-16 units of TSF.

use fluentim_input::{Candidates, Preedit, SpanKind};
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
    let r = Render::new("確定", &preedit, None);
    assert_eq!(r.commit, "確定".encode_utf16().collect::<Vec<_>>());
    assert_eq!(r.preedit, "漢字かな𠮷".encode_utf16().collect::<Vec<_>>());
    assert_eq!(r.caret, 6);
    // The empty span is dropped.
    assert_eq!(r.spans, vec![(0, 2, Look::Input), (2, 4, Look::Focused), (4, 6, Look::Input)]);
    assert!(!r.is_empty());
    // Without a focused span the candidate window would go under the caret.
    assert_eq!(r.anchor(), (2, 4));
    assert_eq!(r.candidates, None);
}

#[test]
fn empty_render() {
    let r = Render::new("", &Preedit { text: String::new(), caret: 0, spans: vec![] }, None);
    assert!(r.is_empty());
}

#[test]
fn render_carries_the_candidates() {
    let preedit = Preedit { text: "今日は".into(), caret: 0, spans: vec![(0, 6, SpanKind::Selected), (6, 9, SpanKind::Pending)] };
    let c = Candidates { items: vec!["今日".into(), "京".into()], cursor: 1, range: "きょう".into() };
    let r = Render::new("", &preedit, Some(&c));
    let v = r.candidates.clone().expect("shown");
    assert_eq!(v.items, vec!["今日", "京"]);
    assert_eq!(v.cursor, 1);
    assert_eq!(v.range, "きょう");
    assert_eq!(r.anchor(), (0, 2));
    // A cursor out of range shows nothing.
    let bad = Candidates { items: vec!["今日".into()], cursor: 1, range: "きょう".into() };
    assert_eq!(Render::new("", &preedit, Some(&bad)).candidates, None);
    // No focused span: the caret.
    let plain = Preedit { text: "きょう".into(), caret: 9, spans: vec![(0, 9, SpanKind::Pending)] };
    assert_eq!(Render::new("", &plain, None).anchor(), (3, 3));
}
