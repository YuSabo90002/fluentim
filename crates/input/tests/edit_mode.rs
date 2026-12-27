//! Edit mode (design memo "編集モード中") with [`InputConfig::edit`] on, opened by
//! BackSpace in candidate mode. A segment shown in Japanese is edited as its kana, one
//! character at a time; English words are edited as typed (tests/english_edit.rs).
//! BackSpace in normal input removes the last sound and never opens edit mode.

mod support;

use fluentim_input::{InputConfig, InputMachine, Key, Mode, SPACE, SpanKind};
use fluentim_rule::FixedSpan;
use support::*;

/// ねこ (猫) が いる (居る), every word sure; three segments flush nothing (hold 3).
fn words() -> Mock {
    Mock::new(&[("ねこ", "猫", SURE), ("が", "が", SURE), ("いる", "居る", SURE)])
}

fn owned(v: &[(&str, SpanKind)]) -> Vec<(String, SpanKind)> {
    v.iter().map(|&(s, k)| (s.to_string(), k)).collect()
}

/// Typed and judged 「ねこがいる」, shown 「猫が居る」 (all decided, nothing flushed),
/// edit mode on.
fn typed() -> (InputMachine, Mock) {
    let mut m = edit_machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "nekogairu");
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.preedit().text, "猫が居る");
    (m, j)
}

/// [`typed`], then Ctrl+J and BackSpace: editing ねこ with the caret at its end.
fn editing() -> (InputMachine, Mock) {
    let (mut m, j) = typed();
    assert!(m.handle(Key::Convert));
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Edit);
    (m, j)
}

/// E14: the checks of every scene: well formed for the mode, romaji only in the edited
/// segment (keys waiting at the caret) and unresolved at the end.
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

/// BackSpace in normal input never opens edit mode, also with it on and a decided
/// segment at the end: it removes the last sound.
#[test]
fn backspace_in_normal_input_removes_the_last_sound() {
    let (mut m, mut j) = typed();
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.preedit().text, "猫が〔い〕");
    settle(&mut m, &mut j);
    assert_mode_well_formed(&m);

    // Unresolved romaji: one keystroke.
    let (mut m, _) = typed();
    type_keys(&mut m, "k");
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit().text, "猫が居る");

    // A held segment at the end.
    let mut m = machine();
    let mut j = Mock::new(&[("ねこ", "猫", SURE), ("が", "が", SURE), ("いる", "居る", UNSURE)]);
    type_settled(&mut m, &mut j, "nekogairu");
    assert_eq!(parts(&m.preedit()).last().unwrap(), &("〔居る〕".to_string(), SpanKind::Pending));
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.preedit().text, "猫が〔い〕");

    // One sound, also when it took several keystrokes; a っ left by a cut row stays.
    for (keys, shown) in [("kaki", "〔か〕"), ("kyou", "〔きょ〕"), ("akya", "〔あ〕"), ("kitte", "〔きっ〕"), ("honn", "〔ほ〕")] {
        let mut m = machine();
        type_keys(&mut m, keys);
        assert!(m.handle(Key::Backspace));
        assert_eq!(m.mode(), Mode::Normal);
        assert_eq!(m.preedit().text, shown, "{keys}");
        assert_eq!(m.take_commit(), "");
    }
}

/// SC1 (候補表示中): BackSpace opens edit mode on the selected candidate's range, shown
/// as its kana, the caret at its end; nothing flushes. With edit mode off it acts as
/// Escape.
#[test]
fn backspace_in_candidate_mode_edits_the_range() {
    let (mut m, _) = editing();
    assert_eq!(m.candidates(), None);
    assert_eq!(m.take_commit(), "");
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("ねこ", SpanKind::Editing), ("が", SpanKind::Decided), ("居る", SpanKind::Decided)]));
    assert_eq!(p.caret, "ねこ".len());
    check(&m);

    // A range grown in candidate mode.
    let (mut m, mut j) = typed();
    m.handle(Key::Convert);
    m.handle(Key::Right);
    settle(&mut m, &mut j);
    assert_eq!(m.candidates().unwrap().range, "ねこが");
    assert!(m.handle(Key::Backspace));
    let p = m.preedit();
    assert_eq!(parts(&p)[0], ("ねこが".to_string(), SpanKind::Editing));
    assert_eq!(p.caret, "ねこが".len());
    check(&m);

    // Edit mode off.
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "nekogairu");
    let before = m.preedit();
    m.handle(Key::Convert);
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.preedit(), before);
    assert_eq!(m.take_commit(), "");
}

/// E5: a character and Space go in at the caret; romaji waits there until it composes
/// (shown as typed) and goes in as kana; BackSpace removes the character left of the
/// caret (or the romaji still waiting); Left and Right move one character.
#[test]
fn keys_go_in_at_the_caret() {
    let (mut m, mut j) = editing();
    assert!(m.handle(Key::Left));
    assert_eq!(caret_in_segment(&m), "ね".len());
    assert!(m.handle(Key::Space));
    let p = m.preedit();
    assert_eq!(p.text, format!("ね{SPACE}こが居る"));
    assert_eq!(caret_in_segment(&m), "ね".len() + SPACE.len_utf8());
    check(&m);
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit().text, "ねこが居る");
    assert_eq!(caret_in_segment(&m), "ね".len());
    assert!(m.handle(Key::Char('k')));
    assert_eq!(m.preedit().text, "ねkこが居る");
    assert_eq!(caret_in_segment(&m), "ねk".len());
    check(&m);
    assert!(m.handle(Key::Char('a')));
    assert_eq!(m.preedit().text, "ねかこが居る");
    assert_eq!(caret_in_segment(&m), "ねか".len());
    assert!(m.handle(Key::Right));
    assert_eq!(caret_in_segment(&m), "ねかこ".len());
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit().text, "ねかが居る");
    assert_eq!(caret_in_segment(&m), "ねか".len());
    assert_eq!(m.mode(), Mode::Edit);
    check(&m);
    // BackSpace removes romaji still waiting first.
    m.handle(Key::Char('s'));
    assert_eq!(m.preedit().text, "ねかsが居る");
    m.handle(Key::Backspace);
    assert_eq!(m.preedit().text, "ねかが居る");
    // A judgment in edit mode flushes nothing and leaves the display alone.
    settle(&mut m, &mut j);
    assert_eq!(m.preedit().text, "ねかが居る");
    assert_eq!(m.take_commit(), "");
    assert!(m.handle(Key::Enter));
    assert_eq!(m.mode(), Mode::Normal);
    settle(&mut m, &mut j);
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "ねかが居る");
}

/// Romaji left waiting at the caret goes in as it composes when nothing follows: a
/// moving key or Enter types a lone `n` as ん.
#[test]
fn waiting_romaji_goes_in_on_the_next_key() {
    let (mut m, mut j) = editing();
    m.handle(Key::Left);
    m.handle(Key::Char('n'));
    assert_eq!(m.preedit().text, "ねnこが居る");
    assert!(m.handle(Key::Right));
    assert_eq!(m.preedit().text, "ねんこが居る");
    assert_eq!(caret_in_segment(&m), "ねんこ".len());
    check(&m);
    m.handle(Key::Char('n'));
    assert!(m.handle(Key::Enter));
    assert_eq!(m.mode(), Mode::Normal);
    settle(&mut m, &mut j);
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "ねんこんが居る");
}

/// E5: BackSpace at the start of the segment removes the last character of the unit
/// before, which joins the edited range. At the start of the preedit BackSpace removes
/// nothing and is eaten.
#[test]
fn backspace_at_the_segment_start() {
    let (mut m, mut j) = editing();
    // Right past the end of ねこ: editing が, the caret at its start.
    assert!(m.handle(Key::Right));
    assert_eq!(caret_in_segment(&m), 0);
    settle(&mut m, &mut j);
    assert!(m.handle(Key::Backspace));
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("ねが", SpanKind::Editing), ("居る", SpanKind::Decided)]));
    assert_eq!(caret_in_segment(&m), "ね".len(), "the caret stays where it was, before が");
    assert_eq!(m.take_commit(), "");
    check(&m);
    assert!(m.handle(Key::Enter));
    settle(&mut m, &mut j);
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "ねが居る");

    // The start of the preedit.
    let (mut m, _) = editing();
    for _ in 0..2 {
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
    let (mut m, mut j) = editing();
    settle(&mut m, &mut j);
    assert!(m.handle(Key::Right));
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("〔ねこ〕", SpanKind::Pending), ("が", SpanKind::Editing), ("居る", SpanKind::Decided)]));
    assert_eq!(caret_in_segment(&m), 0);
    check(&m);
    let t = m.judge_ticket().expect("the segment left is judged again");
    assert_eq!(t.reading, "ねこがいる");
    assert_eq!(
        t.fixed,
        [
            FixedSpan { end: "ねこ".len(), surface: None },
            FixedSpan { end: "ねこが".len(), surface: None },
            FixedSpan { end: "ねこがいる".len(), surface: Some("居る".to_string()) },
        ]
    );
    settle(&mut m, &mut j);
    assert_eq!(parts(&m.preedit()), owned(&[("猫", SpanKind::Decided), ("が", SpanKind::Editing), ("居る", SpanKind::Decided)]));
    assert_eq!(m.take_commit(), "");

    // Left: back across to ねこ (caret at its end).
    assert!(m.handle(Key::Left));
    assert_eq!(parts(&m.preedit()), owned(&[("ねこ", SpanKind::Editing), ("〔が〕", SpanKind::Pending), ("居る", SpanKind::Decided)]));
    assert_eq!(caret_in_segment(&m), "ねこ".len());
    settle(&mut m, &mut j);

    // Right: across to が, inside, across to いる, then out at the end.
    assert!(m.handle(Key::Right));
    assert!(m.handle(Key::Right));
    assert_eq!(caret_in_segment(&m), "が".len());
    assert!(m.handle(Key::Right));
    assert_eq!(parts(&m.preedit()).last().unwrap(), &("いる".to_string(), SpanKind::Editing));
    assert_eq!(caret_in_segment(&m), 0);
    settle(&mut m, &mut j);
    for _ in 0..2 {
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
    let (mut m, _j) = editing();
    m.handle(Key::Char('k'));
    // The waiting 「k」 goes in as typed; then ね|こ|k.
    for _ in 0..3 {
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
    let (mut m, mut j) = editing();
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
    let (mut m, mut j) = editing();
    m.handle(Key::Backspace);
    assert_eq!(m.preedit().text, "ねが居る");
    type_keys(&mut m, "ko");
    assert_eq!(m.preedit().text, "ねこが居る");
    assert!(m.handle(Key::Convert));
    assert_eq!(m.mode(), Mode::Candidate);
    settle(&mut m, &mut j);
    let c = m.candidates().unwrap();
    assert_eq!((c.items[0].as_str(), c.range.as_str()), ("猫", "ねこ"));
    let p = m.preedit();
    assert_eq!(parts(&p)[0], ("猫".to_string(), SpanKind::Selected));
    check(&m);
    assert_eq!(m.take_commit(), "");
}

/// The keys outside the table end the edit, then act as in normal input: Approve
/// flushes the first segment once judged, the moving keys flush everything and go on.
#[test]
fn other_keys_end_the_edit() {
    let (mut m, mut j) = editing();
    assert!(m.handle(Key::Approve));
    assert_eq!(m.mode(), Mode::Normal);
    settle(&mut m, &mut j);
    assert!(m.handle(Key::Approve));
    assert_eq!(m.take_commit(), "猫");
    for k in [Key::Up, Key::Down, Key::Move] {
        let (mut m, _j) = editing();
        m.handle(Key::Char('k'));
        assert!(!m.handle(k), "{k:?}");
        // The edited segment changed, so it flushes as the kana of its keystrokes.
        assert_eq!(m.take_commit(), "ねこkが居る", "{k:?}");
        assert_eq!(m.mode(), Mode::Normal);
        assert!(!m.is_active());
    }
}

/// A judgment reflected in edit mode flushes nothing, even where normal input would
/// flush (hold 1); commit_all flushes the edited segment as kana and returns to normal.
#[test]
fn judgment_in_edit_mode_flushes_nothing() {
    let mut m = machine_with(InputConfig { edit: true, ..config(fluentim_input::Punct::Attach, 1, 1) });
    let mut j = words();
    type_keys(&mut m, "nekogairu");
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "猫");
    assert_eq!(m.preedit().text, "が居る");
    m.handle(Key::Convert);
    m.handle(Key::Backspace);
    assert_eq!(m.mode(), Mode::Edit);
    type_keys(&mut m, "kane");
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.mode(), Mode::Edit);
    assert_eq!(m.preedit().text, "がかね居る");
    m.commit_all();
    assert_eq!(m.take_commit(), "がかね居る");
    assert_eq!(m.mode(), Mode::Normal);
    assert!(!m.is_active());
}

/// A segment whose keystrokes a table row crosses (「kitte」: the っ row ends inside
/// て's keystrokes) is edited together with its neighbour.
#[test]
fn a_row_across_the_boundary_keeps_every_keystroke() {
    let mut m = edit_machine();
    let mut j = Mock::new(&[("きっ", "切っ", SURE), ("て", "て", SURE)]);
    type_settled(&mut m, &mut j, "kitte");
    assert_eq!(m.preedit().text, "切って");
    m.handle(Key::Convert);
    settle(&mut m, &mut j);
    assert_eq!(m.candidates().unwrap().range, "きっ");
    // 切っ cannot be cut from て by keystrokes: the edited range is the whole 「kitte」.
    assert!(m.handle(Key::Backspace));
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("きって", SpanKind::Editing)]));
    check(&m);
    assert!(m.handle(Key::Enter));
    settle(&mut m, &mut j);
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "切って");
}

/// E14 (unit side): in every scene the preedit text is its spans joined, the kinds are
/// those of the contract, there is no marker, and in edit mode romaji is only in the
/// edited segment, with the caret inside it.
#[test]
fn e14_every_scene_is_well_formed() {
    let (mut m, mut j) = typed();
    let keys = [
        Key::Convert,
        Key::Backspace,
        Key::Left,
        Key::Char('a'),
        Key::Right,
        Key::Right,
        Key::Right,
        Key::Space,
        Key::Backspace,
        Key::Left,
        Key::Left,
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
        Key::Convert,
        Key::Backspace,
        Key::Left,
        Key::Right,
        Key::Right,
        Key::Right,
        Key::Convert,
        Key::Right,
        Key::Backspace,
        Key::Escape,
        Key::Escape,
        Key::Convert,
        Key::Backspace,
        Key::Escape,
        Key::Escape,
        Key::Convert,
        Key::Approve,
        Key::Convert,
        Key::Backspace,
        Key::Right,
        Key::Right,
        Key::Enter,
        Key::Convert,
        Key::Down,
    ];
    for n in 0..=steps.len() {
        let mut m = edit_machine();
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
    for k in [Key::Convert, Key::Backspace, Key::Right, Key::Right, Key::Char('i'), Key::Enter] {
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
