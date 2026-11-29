//! sekkai M006 E4 (held-out): 「Esc は入る前の状態にそのまま戻す。候補表示中は Ctrl+J（変換）
//! を押す直前の preedit・区切り・カーソルに、編集モード中は BackSpace で入る直前の preedit
//! に戻し、普段の入力に戻る。普段の入力中で preedit があるときの Esc は、移動キーと同じに
//! 扱う（全部流してからアプリに渡す）」.

mod support;

use sekkai_input::{InputMachine, Key, Mode, Preedit};
use support::*;

/// かき (柿 / 牡蠣) を たべた (食べた), every word sure (three segments flush nothing).
fn words() -> Mock {
    Mock::new(&[("かき", "柿", SURE), ("を", "を", SURE), ("たべた", "食べた", SURE)]).with_alts(&[("かき", "牡蠣")])
}

fn typed() -> (InputMachine, Mock) {
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "kakiwotabeta");
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.preedit().text, "柿を食べた");
    (m, j)
}

/// Escape back in normal input with exactly `before`; nothing flushed; the judged
/// state is kept (no new judgment needed), and Enter flushes the text as before.
fn assert_back(m: &mut InputMachine, j: &mut Mock, before: &Preedit, text: &str) {
    assert!(m.handle(Key::Escape));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.candidates(), None);
    assert_eq!(&m.preedit(), before);
    assert_eq!(m.take_commit(), "");
    assert_mode_well_formed(m);
    settle(m, j);
    assert_eq!(&m.preedit(), before);
    assert_eq!(m.take_commit(), "");
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), text);
}

/// 候補表示中: after cycling and resizing, Escape gives the preedit, boundaries and caret
/// right before Convert.
#[test]
fn candidate_mode_after_cycling_and_resizing() {
    let (mut m, mut j) = typed();
    let before = m.preedit();
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    assert_eq!(m.candidates().unwrap().items[1], "牡蠣");
    m.handle(Key::Right);
    settle(&mut m, &mut j);
    m.handle(Key::Left);
    m.handle(Key::Left);
    settle(&mut m, &mut j);
    m.handle(Key::Up);
    assert_eq!(m.mode(), Mode::Candidate);
    assert_back(&mut m, &mut j, &before, "柿を食べた");
}

/// 編集モード中: after adding and removing keystrokes (also across segments and in the
/// segment before), Escape gives the preedit right before BackSpace.
#[test]
fn edit_mode_after_adding_and_removing_keystrokes() {
    let (mut m, mut j) = typed();
    let before = m.preedit();
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Edit);
    for k in [Key::Char('k'), Key::Char('a'), Key::Left, Key::Left, Key::Backspace, Key::Space] {
        m.handle(k);
        settle(&mut m, &mut j);
    }
    assert_ne!(m.preedit().text, before.text);
    for _ in 0..8 {
        m.handle(Key::Left);
    }
    m.handle(Key::Backspace);
    settle(&mut m, &mut j);
    assert_eq!(m.mode(), Mode::Edit);
    assert_eq!(m.take_commit(), "");
    assert!(m.judge_ticket().is_none());
    assert_back(&mut m, &mut j, &before, "柿を食べた");

    // Escape at once, before any judgment came back.
    let (mut m, mut j) = typed();
    let before = m.preedit();
    m.handle(Key::Backspace);
    assert_back(&mut m, &mut j, &before, "柿を食べた");
}

/// Edit mode opened from candidate mode: Escape goes back to the state right before
/// Convert, in normal input (the BackSpace opened edit mode from the candidate mode
/// that Convert opened).
#[test]
fn edit_mode_from_candidate_mode() {
    let (mut m, mut j) = typed();
    let before = m.preedit();
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    m.handle(Key::Backspace);
    assert_eq!(m.mode(), Mode::Edit);
    m.handle(Key::Char('i'));
    settle(&mut m, &mut j);
    assert_back(&mut m, &mut j, &before, "柿を食べた");
}

/// A preedit with unresolved romaji and a held segment, Escape from edit mode keeps
/// them too (state, not only text).
#[test]
fn edit_mode_keeps_held_segments_and_romaji() {
    let mut m = machine();
    let mut j = Mock::new(&[("かき", "柿", SURE), ("を", "を", UNSURE)]);
    type_settled(&mut m, &mut j, "kakiwo");
    let before = m.preedit();
    assert_eq!(before.text, "柿を");
    // を is held: BackSpace removes a keystroke there, so go to the decided 柿 through
    // candidate mode.
    m.handle(Key::Convert);
    m.handle(Key::Backspace);
    assert_eq!(m.mode(), Mode::Edit);
    m.handle(Key::Right);
    m.handle(Key::Char('n'));
    settle(&mut m, &mut j);
    assert_back(&mut m, &mut j, &before, "柿を");
}

/// 普段の入力中: with a preedit Escape is a moving key: everything flushes and Escape
/// goes to the application.
#[test]
fn normal_input_escape_flushes_everything() {
    let (mut m, _j) = typed();
    type_keys(&mut m, "k");
    assert!(!m.handle(Key::Escape));
    assert_eq!(m.take_commit(), "柿を食べたk");
    assert_eq!(m.mode(), Mode::Normal);
    assert!(!m.is_active());
}
