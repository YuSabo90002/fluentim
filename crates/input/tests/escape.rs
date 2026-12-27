//! 「Esc はユーザーの裁定「入る前の状態にそのまま戻す」のとおり。
//! 候補表示中は Ctrl+J（変換）を押す直前の preedit・区切り・カーソルに、編集モード中は
//! BackSpace で入る直前の状態に戻す。候補表示中から BackSpace で入った編集モードの Esc は、
//! 候補表示中（BackSpace の直前に選んでいた候補のまま）に戻す（Corrections C4「候補表示中に
//! 戻す」）。普段の入力中で preedit があるときの Esc は、移動キーと同じに扱う（全部流して
//! からアプリに渡す）」.

mod support;

use fluentim_input::{InputMachine, Key, Mode, Preedit};
use support::*;

/// かき (柿 / 牡蠣) を たべた (食べた), every word sure (three segments flush nothing).
fn words() -> Mock {
    Mock::new(&[("かき", "柿", SURE), ("を", "を", SURE), ("たべた", "食べた", SURE)]).with_alts(&[("かき", "牡蠣")])
}

/// Typed and judged 「柿を食べた」, edit mode on.
fn typed() -> (InputMachine, Mock) {
    let mut m = edit_machine();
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

/// 編集モード中: after adding and removing characters (also across segments and in the
/// segment before), Escape gives the candidate mode right before BackSpace and its own
/// Escape the preedit right before Convert.
#[test]
fn edit_mode_after_adding_and_removing_keystrokes() {
    let (mut m, mut j) = typed();
    let before = m.preedit();
    m.handle(Key::Convert);
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Edit);
    for k in [Key::Char('k'), Key::Char('a'), Key::Left, Key::Left, Key::Backspace, Key::Space] {
        m.handle(k);
        settle(&mut m, &mut j);
    }
    assert_ne!(m.preedit().text, before.text);
    // 　|きか: three characters, then into を and たべた.
    for _ in 0..5 {
        m.handle(Key::Right);
    }
    m.handle(Key::Backspace);
    settle(&mut m, &mut j);
    assert_eq!(m.mode(), Mode::Edit);
    assert_eq!(m.take_commit(), "");
    assert!(m.handle(Key::Escape));
    assert_eq!(m.mode(), Mode::Candidate);
    assert!(m.judge_ticket().is_none());
    assert_back(&mut m, &mut j, &before, "柿を食べた");

    // Escape at once, before any judgment came back.
    let (mut m, mut j) = typed();
    let before = m.preedit();
    m.handle(Key::Convert);
    m.handle(Key::Backspace);
    assert!(m.handle(Key::Escape));
    assert_back(&mut m, &mut j, &before, "柿を食べた");
}

/// Edit mode opened by
/// BackSpace in candidate mode. After adding and removing keystrokes and a reflected
/// judgment, Escape goes back to that candidate mode with the candidate selected right
/// before BackSpace (the same list, range and preedit, caret 0) and flushes nothing; the
/// next Escape gives the preedit right before Convert in normal input. Also after a
/// resize.
#[test]
fn e4_edit_from_candidate_returns_to_candidate() {
    for resized in [false, true] {
        let (mut m, mut j) = typed();
        let before_convert = m.preedit();
        assert!(m.handle(Key::Convert));
        if resized {
            // Grow then shrink back: the list is rebuilt with the end fixed.
            m.handle(Key::Right);
            settle(&mut m, &mut j);
            m.handle(Key::Left);
            settle(&mut m, &mut j);
        }
        let n = m.candidates().unwrap().items.len();
        assert!(n >= 2, "resized {resized}: {:?}", m.candidates());
        // The second candidate.
        m.handle(Key::Convert);
        let cands = m.candidates().unwrap();
        assert_eq!(cands.cursor, 1, "resized {resized}");
        let before = m.preedit();
        assert_eq!(before.caret, 0);
        assert!(m.judge_ticket().is_none(), "resized {resized}: settled before BackSpace");

        assert!(m.handle(Key::Backspace));
        assert_eq!(m.mode(), Mode::Edit);
        for k in [Key::Char('i'), Key::Left, Key::Backspace, Key::Char('k'), Key::Backspace] {
            m.handle(k);
            settle(&mut m, &mut j);
        }
        m.handle(Key::Char('a'));
        settle(&mut m, &mut j);
        assert_eq!(m.mode(), Mode::Edit);
        assert_ne!(m.preedit().text, before.text, "resized {resized}");
        assert_eq!(m.take_commit(), "");

        assert!(m.handle(Key::Escape));
        assert_eq!(m.mode(), Mode::Candidate, "resized {resized}");
        assert_eq!(m.candidates(), Some(cands.clone()), "resized {resized}");
        assert_eq!(m.preedit(), before, "resized {resized}");
        assert_eq!(m.take_commit(), "");
        assert_mode_well_formed(&m);
        // The keystrokes are those of before BackSpace: no judgment is asked anew, and
        // settling changes nothing.
        assert!(m.judge_ticket().is_none(), "resized {resized}");
        settle(&mut m, &mut j);
        assert_eq!(m.mode(), Mode::Candidate);
        assert_eq!(m.candidates(), Some(cands), "resized {resized}");
        assert_eq!(m.preedit(), before, "resized {resized}");
        assert_eq!(m.take_commit(), "");

        // The candidate mode's own Escape: the preedit right before Convert.
        assert_back(&mut m, &mut j, &before_convert, "柿を食べた");
    }
}

/// Escape at once after BackSpace in candidate mode (no judgment in edit mode) also
/// returns to the candidate mode as it was.
#[test]
fn e4_edit_from_candidate_escape_at_once() {
    let (mut m, mut j) = typed();
    let before_convert = m.preedit();
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    let cands = m.candidates().unwrap();
    let before = m.preedit();
    m.handle(Key::Backspace);
    assert_eq!(m.mode(), Mode::Edit);
    assert!(m.handle(Key::Escape));
    assert_eq!(m.mode(), Mode::Candidate);
    assert_eq!(m.candidates(), Some(cands));
    assert_eq!(m.preedit(), before);
    assert_eq!(m.take_commit(), "");
    assert_back(&mut m, &mut j, &before_convert, "柿を食べた");
}

/// A preedit with unresolved romaji and a held segment, Escape from edit mode (through
/// the candidate mode it was opened from) keeps them too (state, not only text).
#[test]
fn edit_mode_keeps_held_segments_and_romaji() {
    let mut m = edit_machine();
    let mut j = Mock::new(&[("かき", "柿", SURE), ("を", "を", UNSURE)]);
    type_settled(&mut m, &mut j, "kakiwo");
    let before = m.preedit();
    assert_eq!(before.text, "柿〔を〕");
    m.handle(Key::Convert);
    m.handle(Key::Backspace);
    assert_eq!(m.mode(), Mode::Edit);
    m.handle(Key::Right);
    m.handle(Key::Char('n'));
    settle(&mut m, &mut j);
    // Back to the candidate mode first (Corrections C4), then to the preedit before
    // Convert.
    assert!(m.handle(Key::Escape));
    assert_eq!(m.mode(), Mode::Candidate);
    assert_eq!(m.take_commit(), "");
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
