//! After edit mode the edited reading is classified again; that
//! alone flushes nothing, and a flushed English word is never called back.

mod support;

use fluentim_input::{Key, Mode, WordClass, classify};
use fluentim_rule::SpanCandidate;
use support::*;

fn span(start: usize, end: usize, surface: &str) -> SpanCandidate {
    SpanCandidate { start, end, surface: surface.to_string() }
}

fn mock() -> Mock {
    Mock::new(&[("まど", "窓", SURE), ("まで", "迄", SURE)])
}

/// A Japanese word edited (as kana) into a word readable both ways gets
/// its spelling, and back again loses it; ending the edit flushes nothing.
#[test]
fn edit_reclassifies_the_reading() {
    assert_eq!(classify("mado"), WordClass::Japanese);
    assert_eq!(classify("made"), WordClass::Both);
    for end in [Key::Enter, Key::Right] {
        let mut m = edit_machine();
        let mut j = mock();
        type_settled(&mut m, &mut j, "mado");
        assert_eq!(j.spelled.last(), Some(&Vec::new()));
        m.handle(Key::Convert);
        assert!(m.handle(Key::Backspace));
        assert_eq!(m.mode(), Mode::Edit);
        type_keys(&mut m, "\u{8}de");
        assert!(m.handle(end));
        assert_eq!(m.mode(), Mode::Normal);
        let t = m.judge_ticket().expect("judged again");
        assert_eq!(t.spellings, vec![span(0, 6, "made")], "{end:?}");
        settle(&mut m, &mut j);
        assert_eq!(m.take_commit(), "", "{end:?}");
        assert!(m.is_active());

        // Back to Japanese: the spelling goes away.
        m.handle(Key::Convert);
        assert!(m.handle(Key::Backspace));
        assert_eq!(m.mode(), Mode::Edit);
        type_keys(&mut m, "\u{8}do");
        assert!(m.handle(end));
        let t = m.judge_ticket().expect("judged again");
        assert!(t.spellings.is_empty(), "{t:?}");
        settle(&mut m, &mut j);
        assert_eq!(m.take_commit(), "");
        assert_eq!(m.preedit().text, "窓");
    }
}

/// An edit that only changes the case of a word shown as its spelling (edited as
/// typed) keeps the reading and re-asks with the new spelling.
#[test]
fn edit_of_the_case_asks_again() {
    let mut m = edit_machine();
    let mut j = mock();
    j.spell_first = vec!["made".to_string()];
    type_settled(&mut m, &mut j, "made");
    assert_eq!(m.preedit().text, "made");
    m.handle(Key::Convert);
    assert!(m.handle(Key::Backspace));
    for k in [Key::Left, Key::Left, Key::Left, Key::Backspace, Key::Char('M')] {
        m.handle(k);
    }
    assert!(m.handle(Key::Enter));
    let t = m.judge_ticket().expect("judged again");
    assert_eq!(t.reading, "まで");
    assert_eq!(t.spellings, vec![span(0, 6, "Made")]);
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "");
}

/// After an English word flushed, BackSpace on the empty
/// preedit goes to the application and calls nothing back.
#[test]
fn flushed_word_is_not_called_back() {
    for keys in ["test ", "kyouhaGitHub "] {
        let mut m = machine();
        let mut j = Mock::new(&[]);
        type_collect(&mut m, &mut j, keys);
        assert!(!m.is_active());
        assert!(!m.handle(Key::Backspace), "{keys}");
        assert_eq!(m.take_commit(), "");
        assert!(!m.is_active());
        assert_eq!(m.preedit().text, "");
        assert!(m.judge_ticket().is_none());
    }

    // A word readable both ways flushed as its spelling: the same.
    let mut m = machine();
    let mut j = Mock::new(&[("まで", "迄", UNSURE)]);
    j.spell_first = vec!["made".to_string()];
    type_collect(&mut m, &mut j, "made");
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "made");
    assert!(!m.handle(Key::Backspace));
    assert_eq!(m.take_commit(), "");
    assert!(!m.is_active());
}
