//! sekkai M001 SC6, E7: the M001 keys one by one.

mod support;

use sekkai_input::{Key, SPACE, SpanKind};
use support::*;

fn words() -> Mock {
    Mock::new(&[("ねこ", "猫", SURE), ("が", "が", SURE), ("いる", "居る", UNSURE)])
}

/// sekkai M001 SC6: a character goes to the end of the preedit; romaji becomes kana and
/// an unfinished romaji tail stays as letters at the end.
#[test]
fn char_goes_to_the_end() {
    let mut m = machine();
    assert_eq!(type_keys(&mut m, "ka"), [true, true]);
    assert_eq!(m.preedit().text, "か");
    assert!(m.is_active());
    type_keys(&mut m, "k");
    let p = m.preedit();
    assert_eq!(p.text, "かk");
    assert_eq!(parts(&p).last().unwrap(), &("k".to_string(), SpanKind::Romaji));
    assert_well_formed(&p);
    type_keys(&mut m, "y");
    assert_eq!(m.preedit().text, "かky");
    type_keys(&mut m, "o");
    assert_eq!(m.preedit().text, "かきょ");
    assert_eq!(m.take_commit(), "");
}

/// sekkai M001 SC6: Space in a non-empty preedit adds one space at its end and flushes
/// nothing.
#[test]
fn space_adds_one_space() {
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "nekoga");
    let before = m.preedit().text;
    assert!(m.handle(Key::Space));
    settle(&mut m, &mut j);
    let p = m.preedit();
    assert_eq!(p.text, format!("{before}{SPACE}"));
    assert_well_formed(&p);
    assert_eq!(m.take_commit(), "");
}

/// sekkai M001 SC6: Enter flushes the whole preedit left to right and passes Return to
/// the application (which inserts the newline).
#[test]
fn enter_flushes_everything() {
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "nekogairu");
    assert_eq!(m.preedit().text, "猫がいる");
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "猫が居る");
    assert_eq!(m.preedit().text, "");
    assert!(m.preedit().spans.is_empty());
    assert!(!m.is_active());
    assert_eq!(m.judge_ticket(), None);
    assert_eq!(m.take_commit(), "");
}

/// sekkai M001 SC6: commit_all (focus change) flushes everything and empties the
/// commit log (the left context).
#[test]
fn commit_all_flushes_and_clears_the_log() {
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "nekoga");
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "猫が");
    type_keys(&mut m, "ka");
    assert_eq!(m.judge_ticket().unwrap().left_context, "猫が");
    m.commit_all();
    assert_eq!(m.take_commit(), "か");
    assert_eq!(m.preedit().text, "");
    assert!(!m.is_active());
    type_keys(&mut m, "ki");
    assert_eq!(m.judge_ticket().unwrap().left_context, "");
}

/// sekkai M001 SC6: BackSpace in a non-empty preedit removes only the last keystroke
/// (one romaji letter) and never touches flushed text.
#[test]
fn backspace_removes_the_last_keystroke() {
    let mut m = machine();
    type_keys(&mut m, "kak");
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit().text, "か");
    assert!(m.handle(Key::Backspace));
    // The `a` keystroke went; the `k` before it is back to romaji.
    assert_eq!(m.preedit().text, "k");
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit().text, "");
    assert!(!m.is_active());

    let mut j = words();
    type_settled(&mut m, &mut j, "neko");
    m.handle(Key::Enter);
    assert_eq!(m.take_commit(), "猫");
    type_keys(&mut m, "ki");
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit().text, "k");
    assert!(m.handle(Key::Backspace));
    assert!(!m.is_active());
    // The preedit is empty: BackSpace goes to the application, the flush stays.
    assert!(!m.handle(Key::Backspace));
    assert_eq!(m.take_commit(), "");
}

/// sekkai M001 E7: with an empty preedit, BackSpace, Enter and Space go to the
/// application untouched and nothing is flushed.
#[test]
fn empty_preedit_passes_keys_through() {
    let mut m = machine();
    for k in [Key::Backspace, Key::Enter, Key::Space] {
        assert!(!m.handle(k), "{k:?}");
        assert_eq!(m.take_commit(), "");
        assert!(!m.is_active());
        assert_eq!(m.preedit(), Default::default());
        assert_eq!(m.judge_ticket(), None);
    }
}
