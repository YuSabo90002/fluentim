//! Edit mode (design memo "編集モード中") and the
//! BackSpace rows that open it.

mod support;

use fluentim_input::{InputMachine, Key, Mode, SPACE, SpanKind};
use fluentim_rule::FixedSpan;
use support::*;

/// ねこ (猫) が いる (居る), every word sure; three segments flush nothing (hold 3).
fn words() -> Mock {
    Mock::new(&[("ねこ", "猫", SURE), ("が", "が", SURE), ("いる", "居る", SURE)])
}

fn owned(v: &[(&str, SpanKind)]) -> Vec<(String, SpanKind)> {
    v.iter().map(|&(s, k)| (s.to_string(), k)).collect()
}

/// Typed and judged 「ねこがいる」, shown 「猫が居る」 (all decided, nothing flushed).
fn typed() -> (InputMachine, Mock) {
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "nekogairu");
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.preedit().text, "猫が居る");
    (m, j)
}

/// E14: the checks of every scene: well formed for the mode, only the edited segment
/// (and unresolved romaji at the end) as romaji.
fn check(m: &InputMachine) {
    assert_mode_well_formed(m);
    let p = m.preedit();
    for (s, k) in parts(&p) {
        if !matches!(k, SpanKind::Editing | SpanKind::Romaji) {
            assert!(!s.chars().any(|c| c.is_ascii_alphabetic()), "romaji outside the edited segment: {p:?}");
        }
    }
}

fn caret_in_segment(m: &InputMachine) -> usize {
    let p = m.preedit();
    let (s, _, _) = *p.spans.iter().find(|s| s.2 == SpanKind::Editing).expect("edited segment");
    p.caret - s
}

/// SC1 (普段の入力中): BackSpace with a decided segment at the end opens edit mode on the
/// last segment: nothing removed, nothing flushed, the caret at its end.
#[test]
fn backspace_on_a_decided_end_opens_edit_mode() {
    let (mut m, _j) = typed();
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Edit);
    assert_eq!(m.take_commit(), "");
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("猫", SpanKind::Decided), ("が", SpanKind::Decided), ("iru", SpanKind::Editing)]));
    assert_eq!(p.caret, p.text.len());
    assert_eq!(m.candidates(), None);
    check(&m);
}

/// SC1: with hiragana or unresolved romaji at the end, BackSpace removes one keystroke
/// as before and stays in normal input.
#[test]
fn backspace_on_a_reading_or_romaji_removes_a_keystroke() {
    // Unresolved romaji after the decided segments.
    let (mut m, mut j) = typed();
    type_keys(&mut m, "k");
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.preedit().text, "猫が居る");
    settle(&mut m, &mut j);

    // A held (pending) segment at the end.
    let mut m = machine();
    let mut j = Mock::new(&[("ねこ", "猫", SURE), ("が", "が", SURE), ("いる", "居る", UNSURE)]);
    type_settled(&mut m, &mut j, "nekogairu");
    assert_eq!(parts(&m.preedit()).last().unwrap(), &("〔居る〕".to_string(), SpanKind::Pending));
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.preedit().text, "猫が〔い〕r");

    // Nothing judged yet.
    let mut m = machine();
    type_keys(&mut m, "kaki");
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.preedit().text, "〔か〕k");
    assert_eq!(m.take_commit(), "");
}

/// SC1 (候補表示中): BackSpace opens edit mode on the selected candidate's range, the
/// caret at its end; nothing flushes.
#[test]
fn backspace_in_candidate_mode_edits_the_range() {
    let (mut m, mut j) = typed();
    assert!(m.handle(Key::Convert));
    assert_eq!(m.mode(), Mode::Candidate);
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Edit);
    assert_eq!(m.candidates(), None);
    assert_eq!(m.take_commit(), "");
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("neko", SpanKind::Editing), ("が", SpanKind::Decided), ("居る", SpanKind::Decided)]));
    assert_eq!(p.caret, 4);
    check(&m);

    // A range grown in candidate mode.
    let (mut m, _) = typed();
    m.handle(Key::Convert);
    m.handle(Key::Right);
    settle(&mut m, &mut j);
    assert_eq!(m.candidates().unwrap().range, "ねこが");
    assert!(m.handle(Key::Backspace));
    let p = m.preedit();
    assert_eq!(parts(&p)[0], ("nekoga".to_string(), SpanKind::Editing));
    assert_eq!(p.caret, 6);
    check(&m);
}

/// E5: a character and Space go in at the caret; BackSpace removes the keystroke left
/// of the caret; Left and Right move one keystroke inside the segment.
#[test]
fn keys_go_in_at_the_caret() {
    let (mut m, mut j) = typed();
    m.handle(Key::Backspace);
    for _ in 0..2 {
        assert!(m.handle(Key::Left));
    }
    assert_eq!(caret_in_segment(&m), 1);
    assert!(m.handle(Key::Space));
    let p = m.preedit();
    assert_eq!(p.text, format!("猫がi{SPACE}ru"));
    assert_eq!(caret_in_segment(&m), 1 + SPACE.len_utf8());
    check(&m);
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit().text, "猫がiru");
    assert_eq!(caret_in_segment(&m), 1);
    assert!(m.handle(Key::Char('k')));
    assert_eq!(m.preedit().text, "猫がikru");
    assert!(m.handle(Key::Right));
    assert_eq!(caret_in_segment(&m), 3);
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit().text, "猫がiku");
    assert_eq!(caret_in_segment(&m), 2);
    assert_eq!(m.mode(), Mode::Edit);
    check(&m);
    // A judgment in edit mode flushes nothing and leaves the display alone.
    settle(&mut m, &mut j);
    assert_eq!(m.preedit().text, "猫がiku");
    assert_eq!(m.take_commit(), "");
    assert!(m.handle(Key::Enter));
    settle(&mut m, &mut j);
    assert_eq!(m.preedit().text, "猫が〔いく〕");
}

/// E5: BackSpace at the start of the segment removes the last keystroke of the segment
/// before; when that leaves a table row across the boundary (「g」+「iru」 is ぎる), the
/// segment takes in the rest of the one before, so no keystroke is lost. At the start of
/// the preedit BackSpace removes nothing and is eaten.
#[test]
fn backspace_at_the_segment_start() {
    let (mut m, mut j) = typed();
    m.handle(Key::Backspace);
    for _ in 0..3 {
        m.handle(Key::Left);
    }
    assert_eq!(caret_in_segment(&m), 0);
    assert!(m.handle(Key::Backspace));
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("猫", SpanKind::Decided), ("giru", SpanKind::Editing)]));
    assert_eq!(caret_in_segment(&m), 1, "the caret stays where it was, after 「g」");
    assert_eq!(m.take_commit(), "");
    check(&m);
    assert!(m.handle(Key::Enter));
    settle(&mut m, &mut j);
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "猫ぎる");

    // The start of the preedit.
    let (mut m, _) = typed();
    m.handle(Key::Convert);
    m.handle(Key::Backspace);
    for _ in 0..4 {
        m.handle(Key::Left);
    }
    let before = m.preedit();
    assert_eq!(before.caret, 0);
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit(), before);
    assert_eq!(m.mode(), Mode::Edit);
}

/// E5: Left and Right past an end of the segment edit the neighbouring segment (the
/// caret at its near end) and convert the one left again: its judgment is requested
/// with its range fixed and shows it as before once back. Right past the end of the
/// preedit returns to normal input.
#[test]
fn moving_across_segments() {
    let (mut m, mut j) = typed();
    m.handle(Key::Backspace);
    for _ in 0..3 {
        assert!(m.handle(Key::Left));
    }
    assert_eq!(m.judge_ticket().map(|t| t.fixed.is_empty()), Some(false));
    settle(&mut m, &mut j);
    assert!(m.handle(Key::Left));
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("猫", SpanKind::Decided), ("ga", SpanKind::Editing), ("〔いる〕", SpanKind::Pending)]));
    assert_eq!(caret_in_segment(&m), 2);
    check(&m);
    let t = m.judge_ticket().expect("the segment left is judged again");
    assert_eq!(t.reading, "ねこがいる");
    assert_eq!(
        t.fixed,
        [
            FixedSpan { end: "ねこ".len(), surface: Some("猫".to_string()) },
            FixedSpan { end: "ねこが".len(), surface: None }
        ]
    );
    settle(&mut m, &mut j);
    assert_eq!(parts(&m.preedit()), owned(&[("猫", SpanKind::Decided), ("ga", SpanKind::Editing), ("居る", SpanKind::Decided)]));
    assert_eq!(m.take_commit(), "");

    // Right: inside, then across to いる (caret at its start), then out at the end.
    assert!(m.handle(Key::Right));
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("猫", SpanKind::Decided), ("〔が〕", SpanKind::Pending), ("iru", SpanKind::Editing)]));
    assert_eq!(caret_in_segment(&m), 0);
    assert!(m.judge_ticket().is_some(), "が is judged again");
    settle(&mut m, &mut j);
    assert_eq!(parts(&m.preedit()), owned(&[("猫", SpanKind::Decided), ("が", SpanKind::Decided), ("iru", SpanKind::Editing)]));
    for _ in 0..3 {
        assert!(m.handle(Key::Right));
    }
    assert_eq!(m.mode(), Mode::Edit);
    assert!(m.handle(Key::Right));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.take_commit(), "");
    settle(&mut m, &mut j);
    assert_eq!(m.preedit().text, "猫が居る");
    assert_mode_well_formed(&m);
}

/// E5, E12: Left past the start of the preedit flushes everything (the edited segment as
/// the kana of its keystrokes), passes Left on and clears the commit log.
#[test]
fn left_past_the_start_flushes_everything() {
    let (mut m, _j) = typed();
    m.handle(Key::Convert);
    m.handle(Key::Backspace);
    m.handle(Key::Char('k'));
    for _ in 0..5 {
        assert!(m.handle(Key::Left));
    }
    assert!(!m.handle(Key::Left));
    assert_eq!(m.take_commit(), "ねこkが居る");
    assert_eq!(m.mode(), Mode::Normal);
    assert!(!m.is_active());
    type_keys(&mut m, "ka");
    assert_eq!(m.judge_ticket().unwrap().left_context, "", "the commit log is cleared");
}

/// E5: Enter returns to normal input, flushes nothing and is eaten.
#[test]
fn enter_returns_to_normal_input() {
    let (mut m, mut j) = typed();
    type_keys(&mut m, "\u{8}");
    assert!(m.handle(Key::Left));
    assert!(m.handle(Key::Enter));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.take_commit(), "");
    assert_mode_well_formed(&m);
    settle(&mut m, &mut j);
    assert_eq!(m.preedit().text, "猫が居る");
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "猫が居る");
}

/// E10: Convert ends the edit and opens candidate mode on the first segment.
#[test]
fn convert_ends_the_edit_with_candidates() {
    let (mut m, mut j) = typed();
    m.handle(Key::Backspace);
    m.handle(Key::Backspace);
    assert_eq!(m.preedit().text, "猫がir");
    assert!(m.handle(Key::Convert));
    assert_eq!(m.mode(), Mode::Candidate);
    let c = m.candidates().unwrap();
    assert_eq!((c.items[0].as_str(), c.range.as_str()), ("猫", "ねこ"));
    let p = m.preedit();
    assert_eq!(parts(&p)[0], ("猫".to_string(), SpanKind::Selected));
    assert_eq!(p.text, "猫が〔い〕r");
    check(&m);
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "");
}

/// The keys outside the table end the edit, then act as in normal input: Approve
/// flushes the first segment, the moving keys flush everything and go on.
#[test]
fn other_keys_end_the_edit() {
    let (mut m, _j) = typed();
    m.handle(Key::Backspace);
    assert!(m.handle(Key::Approve));
    assert_eq!(m.take_commit(), "猫");
    assert_eq!(m.mode(), Mode::Normal);
    for k in [Key::Up, Key::Down, Key::Move] {
        let (mut m, _j) = typed();
        m.handle(Key::Backspace);
        m.handle(Key::Char('k'));
        assert!(!m.handle(k), "{k:?}");
        // The edited segment changed, so it flushes as the kana of its keystrokes.
        assert_eq!(m.take_commit(), "猫がいるk", "{k:?}");
        assert_eq!(m.mode(), Mode::Normal);
        assert!(!m.is_active());
    }
}

/// A judgment reflected in edit mode flushes nothing, even where normal input would
/// flush (hold 1); commit_all flushes the edited segment as kana and returns to normal.
#[test]
fn judgment_in_edit_mode_flushes_nothing() {
    let mut m = machine_with(config(fluentim_input::Punct::Attach, 1, 1));
    let mut j = words();
    type_keys(&mut m, "nekogairu");
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "猫");
    assert_eq!(m.preedit().text, "が居る");
    m.handle(Key::Backspace);
    m.handle(Key::Char('k'));
    type_keys(&mut m, "ane");
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.mode(), Mode::Edit);
    assert_eq!(m.preedit().text, "がirukane");
    m.commit_all();
    assert_eq!(m.take_commit(), "がいるかね");
    assert_eq!(m.mode(), Mode::Normal);
    assert!(!m.is_active());
}

/// A segment whose keystrokes a table row crosses (「kitte」: the っ row ends inside
/// て's keystrokes) is edited together with its neighbour, keystrokes as typed.
#[test]
fn a_row_across_the_boundary_keeps_every_keystroke() {
    let mut m = machine();
    let mut j = Mock::new(&[("きっ", "切っ", SURE), ("て", "て", SURE)]);
    type_settled(&mut m, &mut j, "kitte");
    assert_eq!(m.preedit().text, "切って");
    // て cannot be cut from っ by keystrokes: the edited range is 「tte」 from the
    // nearest clean cut (「ki|tte」), and 切っ, cut in two, shows its rest as hiragana.
    assert!(m.handle(Key::Backspace));
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("〔き〕", SpanKind::Pending), ("tte", SpanKind::Editing)]));
    check(&m);
    assert!(m.handle(Key::Enter));
    settle(&mut m, &mut j);
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "切って");
}

/// E14 (unit side): in every scene the preedit text is its spans joined, the kinds are
/// the four of the contract, there is no marker, and in edit mode only the edited
/// segment is romaji with the caret inside it.
#[test]
fn e14_every_scene_is_well_formed() {
    let (mut m, mut j) = typed();
    let keys = [
        Key::Backspace,
        Key::Left,
        Key::Char('a'),
        Key::Left,
        Key::Left,
        Key::Left,
        Key::Space,
        Key::Backspace,
        Key::Right,
        Key::Right,
        Key::Right,
        Key::Right,
        Key::Convert,
        Key::Convert,
        Key::Backspace,
        Key::Right,
        Key::Right,
        Key::Escape,
        Key::Backspace,
        Key::Enter,
    ];
    for k in keys {
        m.handle(k);
        check(&m);
        settle(&mut m, &mut j);
        check(&m);
        if m.mode() == Mode::Edit {
            assert_eq!(parts(&m.preedit()).iter().filter(|(_, k)| *k == SpanKind::Editing).count(), 1);
        }
    }
}

/// N5 (judgment): no transition loses a keystroke or a surface. With surfaces equal to
/// their readings, after every prefix of the transitions what flushed plus what
/// commit_all flushes is the typed reading.
#[test]
fn n5_no_transition_loses_the_reading() {
    let kana = || Mock::new(&[("ねこ", "ねこ", SURE), ("が", "が", SURE), ("いる", "いる", SURE)]);
    let steps = [
        Key::Backspace,
        Key::Left,
        Key::Left,
        Key::Left,
        Key::Left,
        Key::Convert,
        Key::Right,
        Key::Backspace,
        Key::Escape,
        Key::Backspace,
        Key::Escape,
        Key::Convert,
        Key::Approve,
        Key::Backspace,
        Key::Right,
        Key::Right,
        Key::Enter,
        Key::Backspace,
        Key::Convert,
        Key::Down,
    ];
    for n in 0..=steps.len() {
        let mut m = machine();
        let mut j = kana();
        type_settled(&mut m, &mut j, "nekogairu");
        let mut out = String::new();
        for &k in &steps[..n] {
            m.handle(k);
            out.push_str(&m.take_commit());
            settle(&mut m, &mut j);
            out.push_str(&m.take_commit());
        }
        m.commit_all();
        out.push_str(&m.take_commit());
        assert_eq!(out, "ねこがいる", "after {:?}", &steps[..n]);
    }

    // With other surfaces: what Enter flushes at the end is the text, in order.
    let (mut m, mut j) = typed();
    let mut out = String::new();
    for k in [Key::Backspace, Key::Left, Key::Left, Key::Left, Key::Left, Key::Char('i'), Key::Enter] {
        m.handle(k);
        out.push_str(&m.take_commit());
        settle(&mut m, &mut j);
        out.push_str(&m.take_commit());
        check(&m);
    }
    m.handle(Key::Enter);
    out.push_str(&m.take_commit());
    assert_eq!(out, "猫がい居る");
}
