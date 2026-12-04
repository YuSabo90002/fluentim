//! The new keys in normal input and the forced
//! commits (design memo "強制的に決定・切り離す場面").

mod support;

use fluentim_input::{InputMachine, Key, Mode, Preedit, Punct};
use support::*;

fn words() -> Mock {
    Mock::new(&[("かき", "柿", SURE), ("を", "を", SURE), ("たべた", "食べた", SURE)]).with_alts(&[("かき", "牡蠣")])
}

const MOVING: [Key; 6] = [Key::Left, Key::Right, Key::Up, Key::Down, Key::Move, Key::Escape];

/// The left context of the next judgment after typing 「た」.
fn left_after_typing(m: &mut InputMachine) -> String {
    assert!(m.handle(Key::Char('t')));
    assert!(m.handle(Key::Char('a')));
    m.judge_ticket().expect("a judgment for 「た」").left_context
}

/// A machine whose commit log holds 「柿」 (flushed by Enter, which keeps the log).
fn with_log() -> (InputMachine, Mock) {
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "kaki");
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "柿");
    (m, j)
}

/// E1 (criterion SC1): with an empty preedit every key of the table goes to the
/// application and fluentim does nothing.
#[test]
fn e1_empty_preedit_passes_every_key() {
    let keys = [
        Key::Convert,
        Key::Approve,
        Key::Left,
        Key::Right,
        Key::Up,
        Key::Down,
        Key::Escape,
        Key::Move,
        Key::Backspace,
        Key::Enter,
        Key::Space,
    ];
    let mut m = machine();
    for k in keys {
        assert!(!m.handle(k), "{k:?}");
        assert_eq!(m.take_commit(), "", "{k:?}");
        assert_eq!(m.preedit(), Preedit::default(), "{k:?}");
        assert_eq!(m.mode(), Mode::Normal, "{k:?}");
        assert!(!m.is_active());
        assert!(m.judge_ticket().is_none());
    }
    // The same after something was flushed.
    let (mut m, _j) = with_log();
    for k in keys {
        assert!(!m.handle(k), "{k:?}");
        assert_eq!(m.take_commit(), "", "{k:?}");
        assert_eq!(m.preedit(), Preedit::default(), "{k:?}");
        assert_eq!(m.mode(), Mode::Normal, "{k:?}");
    }
}

/// SC1 (normal input): arrows, Home/End/Tab/… and Escape flush everything and go to
/// the application.
#[test]
fn moving_keys_flush_everything() {
    for k in MOVING {
        let mut m = machine();
        let mut j = words();
        type_settled(&mut m, &mut j, "kakiwotabeta");
        type_keys(&mut m, "k");
        assert!(!m.handle(k), "{k:?}");
        assert_eq!(m.take_commit(), "柿を食べたk", "{k:?}");
        assert_eq!(m.preedit(), Preedit::default());
        assert_eq!(m.mode(), Mode::Normal);
        assert!(!m.is_active());
    }
}

/// SC1: Convert in normal input opens candidate mode; the existing keys keep their rows.
#[test]
fn convert_and_existing_keys() {
    let mut m = machine();
    let mut j = words();
    assert_eq!(type_settled(&mut m, &mut j, "kaki"), [true; 4]);
    assert!(m.handle(Key::Convert));
    assert_eq!(m.mode(), Mode::Candidate);
    assert_eq!(m.take_commit(), "");
    assert!(m.handle(Key::Escape));
    assert_eq!(m.mode(), Mode::Normal);
    // Space, BackSpace of the reading and Enter as before.
    assert!(m.handle(Key::Space));
    assert_eq!(m.preedit().text, "柿〔\u{3000}〕");
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit().text, "柿");
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "柿");
}

/// E9 (criterion SC1): Ctrl+K in normal input flushes the first segment as its judged
/// surface at once; the rest stays in normal input. Without a judgment back it is eaten
/// and flushes nothing.
#[test]
fn e9_approve_flushes_the_first_segment() {
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "kakiwotabeta");
    assert!(m.handle(Key::Approve));
    assert_eq!(m.take_commit(), "柿");
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.preedit().text, "を食べた");
    assert_well_formed(&m.preedit());
    settle(&mut m, &mut j);
    assert_eq!(m.preedit().text, "を食べた");

    let mut m = machine();
    type_keys(&mut m, "kaki");
    assert!(m.handle(Key::Approve));
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.preedit().text, "〔かき〕");
    assert_eq!(m.mode(), Mode::Normal);
}

/// SC8, E12 (criterion SC8): the commit log is cleared by the moving keys (also with an
/// empty preedit), commit_all and reset.
#[test]
fn e12_moving_keys_focus_and_reset_clear_the_log() {
    for k in MOVING {
        // With a preedit.
        let (mut m, _j) = with_log();
        type_keys(&mut m, "wo");
        assert_eq!(m.judge_ticket().unwrap().left_context, "柿");
        assert!(!m.handle(k));
        assert_eq!(m.take_commit(), "を");
        assert_eq!(left_after_typing(&mut m), "", "{k:?}");
        // With an empty preedit: the key still goes to the application.
        let (mut m, _j) = with_log();
        assert!(!m.handle(k));
        assert_eq!(m.take_commit(), "");
        assert_eq!(left_after_typing(&mut m), "", "{k:?} on an empty preedit");
    }
    for clear in [InputMachine::commit_all, InputMachine::reset] {
        let (mut m, _j) = with_log();
        type_keys(&mut m, "wo");
        clear(&mut m);
        assert_eq!(m.take_commit(), "を");
        assert_eq!(left_after_typing(&mut m), "");
        let (mut m, _j) = with_log();
        clear(&mut m);
        assert_eq!(left_after_typing(&mut m), "");
    }
    // In candidate mode: Move and commit_all flush the selection and clear the log.
    let (mut m, mut j) = with_log();
    type_settled(&mut m, &mut j, "kaki");
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    assert!(!m.handle(Key::Move));
    assert_eq!(m.take_commit(), "牡蠣");
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(left_after_typing(&mut m), "");
    let (mut m, mut j) = with_log();
    type_settled(&mut m, &mut j, "kaki");
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    m.commit_all();
    assert_eq!(m.take_commit(), "牡蠣");
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(left_after_typing(&mut m), "");
}

/// SC8, E12: Enter, the flush after a period, Ctrl+K (in normal input and in candidate
/// mode) and a judgment's flush keep the commit log.
#[test]
fn e12_enter_period_approve_and_judgment_keep_the_log() {
    // Enter.
    let (mut m, _j) = with_log();
    assert_eq!(left_after_typing(&mut m), "柿");

    // The keystroke after a period.
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "kaki.");
    assert_eq!(m.take_commit(), "");
    type_keys(&mut m, "w");
    assert_eq!(m.take_commit(), "柿。");
    assert_eq!(left_after_typing(&mut m), "柿。");

    // Ctrl+K in normal input.
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "kakiwo");
    assert!(m.handle(Key::Approve));
    assert_eq!(m.take_commit(), "柿");
    assert_eq!(m.judge_ticket().unwrap().left_context, "柿");
    settle(&mut m, &mut j);
    assert_eq!(left_after_typing(&mut m), "柿");

    // Ctrl+K in candidate mode.
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "kakiwo");
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    assert!(m.handle(Key::Approve));
    assert_eq!(m.take_commit(), "牡蠣");
    assert_eq!(m.judge_ticket().unwrap().left_context, "牡蠣");

    // A judgment's flush (hold 1).
    let mut m = machine_with(config(Punct::Attach, 1, 1));
    let mut j = words();
    let flushed = type_collect(&mut m, &mut j, "kakiwotabeta").concat();
    assert_eq!(flushed, "柿を");
    assert_eq!(left_after_typing(&mut m), "柿を");
}

/// SC1, E12 (INTENT Corrections C4, E6): the flush of a character or Space in candidate
/// mode keeps the commit log, like Ctrl+K: the next judgment's left context holds the
/// earlier log and the flushed candidate. N5: the typed reading is not lost.
#[test]
fn e12_character_and_space_flush_in_candidate_mode_keep_the_log() {
    for (key, tail, shown) in
        [(Key::Char('k'), "k", "k"), (Key::Char('1'), "1", "〔1〕"), (Key::Space, "\u{3000}", "〔\u{3000}〕")]
    {
        let (mut m, mut j) = with_log();
        type_settled(&mut m, &mut j, "kakiwo");
        m.handle(Key::Convert);
        m.handle(Key::Convert);
        assert!(m.handle(key), "{key:?}");
        assert_eq!(m.take_commit(), "牡蠣", "{key:?}");
        assert_eq!(m.preedit().text, format!("を{shown}"), "{key:?}");
        let t = m.judge_ticket().expect("a judgment of the rest");
        assert_eq!(t.left_context, "柿牡蠣", "{key:?}");
        settle(&mut m, &mut j);
        assert_eq!(left_after_typing(&mut m), "柿牡蠣", "{key:?}");
        m.commit_all();
        assert_eq!(m.take_commit(), format!("を{tail}た"), "{key:?}");
    }
}
