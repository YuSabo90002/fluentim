//! UTF-8 byte offsets of the machine -> UTF-16 units of TSF.

use fluentim_core::Pending;
use fluentim_input::{Candidates, PENDING_CLOSE, PENDING_OPEN, Preedit, SpanKind};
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
    let r = Render::new("確定", &preedit, None, Pending::Bracket);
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

/// The segment being edited in edit mode is emphasized like the target of
/// candidate mode; unresolved romaji at the end stays plain input.
#[test]
fn the_edited_segment_is_focused_and_trailing_romaji_is_not() {
    let text = "猫iruk".to_string();
    let preedit = Preedit { caret: 4, spans: vec![(0, 3, SpanKind::Decided), (3, 6, SpanKind::Editing), (6, 7, SpanKind::Romaji)], text };
    let r = Render::new("", &preedit, None, Pending::Color);
    assert_eq!(r.spans, vec![(0, 1, Look::Input), (1, 4, Look::Focused), (4, 5, Look::Input)]);
}

#[test]
fn empty_render() {
    let r = Render::new("", &Preedit { text: String::new(), caret: 0, spans: vec![] }, None, Pending::Bracket);
    assert!(r.is_empty());
}

#[test]
fn render_carries_the_candidates() {
    let preedit = Preedit { text: "今日は".into(), caret: 0, spans: vec![(0, 6, SpanKind::Selected), (6, 9, SpanKind::Pending)] };
    let c = Candidates { items: vec!["今日".into(), "京".into()], cursor: 1, range: "きょう".into() };
    let r = Render::new("", &preedit, Some(&c), Pending::Bracket);
    let v = r.candidates.clone().expect("shown");
    assert_eq!(v.items, vec!["今日", "京"]);
    assert_eq!(v.cursor, 1);
    assert_eq!(v.range, "きょう");
    assert_eq!(r.anchor(), (0, 2));
    // A cursor out of range shows nothing.
    let bad = Candidates { items: vec!["今日".into()], cursor: 1, range: "きょう".into() };
    assert_eq!(Render::new("", &preedit, Some(&bad), Pending::Bracket).candidates, None);
    // No focused span: the caret.
    let plain = Preedit { text: "きょう".into(), caret: 9, spans: vec![(0, 9, SpanKind::Pending)] };
    assert_eq!(Render::new("", &plain, None, Pending::Bracket).anchor(), (3, 3));
}

#[test]
fn color_drops_the_brackets_of_pending_runs() {
    // 確定〔今日は〕: a decided part, then one pending run in brackets.
    let text = format!("確定{PENDING_OPEN}今日は{PENDING_CLOSE}");
    let preedit = Preedit {
        caret: text.len(),
        spans: vec![(0, 6, SpanKind::Decided), (6, 15, SpanKind::Pending), (15, 21, SpanKind::Pending)],
        text,
    };
    let r = Render::new("", &preedit, None, Pending::Color);
    assert_eq!(r.preedit, "確定今日は".encode_utf16().collect::<Vec<_>>());
    assert_eq!(r.caret, 5);
    assert_eq!(r.spans, vec![(0, 2, Look::Input), (2, 4, Look::Pending), (4, 5, Look::Pending)]);
    // bracket: as the machine wrote it, every span underlined alike.
    let b = Render::new("", &preedit, None, Pending::Bracket);
    assert_eq!(b.preedit, "確定〔今日は〕".encode_utf16().collect::<Vec<_>>());
    assert_eq!(b.caret, 7);
    assert_eq!(b.spans, vec![(0, 2, Look::Input), (2, 5, Look::Input), (5, 7, Look::Input)]);
}

#[test]
fn color_keeps_the_caret_and_the_target_in_place() {
    // 〔今日〕は〔天気〕 with the caret after は and the candidate target on 天気
    // (a pending run may hold the target): every offset moves left by the
    // brackets before it; brackets outside pending spans stay.
    let text = format!("{PENDING_OPEN}今日{PENDING_CLOSE}は{PENDING_OPEN}天気{PENDING_CLOSE}〔");
    let after_ha = "〔今日〕は".len();
    let preedit = Preedit {
        caret: after_ha,
        spans: vec![
            (0, "〔今日〕".len(), SpanKind::Pending),
            ("〔今日〕".len(), after_ha, SpanKind::Decided),
            (after_ha, after_ha + "〔天気〕".len(), SpanKind::Selected),
            (after_ha + "〔天気〕".len(), text.len(), SpanKind::Decided),
        ],
        text,
    };
    let r = Render::new("", &preedit, None, Pending::Color);
    // Only the pending run loses its brackets; the selected run and the
    // decided 〔 keep theirs.
    assert_eq!(r.preedit, "今日は〔天気〕〔".encode_utf16().collect::<Vec<_>>());
    assert_eq!(r.caret, 3);
    assert_eq!(r.spans, vec![(0, 2, Look::Pending), (2, 3, Look::Input), (3, 7, Look::Focused), (7, 8, Look::Input)]);
    assert_eq!(r.anchor(), (3, 7));
}

#[test]
fn color_with_a_pending_run_of_brackets_only() {
    // A span of nothing but a bracket disappears; the empty preedit stays empty.
    let text = format!("{PENDING_OPEN}{PENDING_CLOSE}");
    let preedit = Preedit { caret: 3, spans: vec![(0, 3, SpanKind::Pending), (3, 6, SpanKind::Pending)], text };
    let r = Render::new("", &preedit, None, Pending::Color);
    assert!(r.preedit.is_empty());
    assert_eq!(r.caret, 0);
    assert!(r.spans.is_empty());
}
