//! sekkai M007 SC1, E7: Ctrl+J on an English segment (an English word or a word
//! readable both ways) lists its spelling as typed and kana candidates.

mod support;

use sekkai_input::{InputMachine, Key, Mode, SPACE};
use sekkai_rule::Judge;
use support::*;

/// Judges with `Judge::judge`: the judgment has no spelling in its candidates.
fn settle_plain(m: &mut InputMachine, j: &mut Mock) {
    while let Some(t) = m.judge_ticket() {
        let resp = j.judge(&t.request()).unwrap();
        assert!(m.apply_judgment(&t, &resp));
    }
}

fn items(m: &InputMachine) -> Vec<String> {
    m.candidates().expect("candidate mode").items
}

/// sekkai M007 E7 (SC1): an English word at the head lists its spelling as typed
/// (`Test`, the unresolved `t` included) and the kana; approving the spelling flushes
/// it whole.
#[test]
fn english_word_lists_its_spelling() {
    for spelled in [true, false] {
        let mut m = machine();
        let mut j = Mock::new(&[]);
        if spelled {
            type_settled(&mut m, &mut j, "Test");
        } else {
            type_keys(&mut m, "Test");
            settle_plain(&mut m, &mut j);
        }
        assert!(m.handle(Key::Convert));
        assert_eq!(m.mode(), Mode::Candidate);
        let list = items(&m);
        assert_eq!(list[0], "て", "{spelled}: the judged surface first ({list:?})");
        assert!(list.contains(&"Test".to_string()), "{spelled}: {list:?}");
        assert!(list.contains(&"てs".to_string()), "{spelled}: {list:?}");
        assert_eq!(list.iter().filter(|s| s.eq_ignore_ascii_case("test")).count(), 1, "{list:?}");
        let at = list.iter().position(|s| s == "Test").unwrap();
        assert!(m.select_candidate(at));
        assert_eq!(m.preedit().text, "Test");
        assert_mode_well_formed(&m);
        assert!(m.handle(Key::Approve));
        assert_eq!(m.take_commit(), "Test");
        assert!(!m.is_active());
        assert_eq!(m.mode(), Mode::Normal);
    }
}

/// sekkai M007 E7 (SC1): a word readable both ways lists the judged surface first, its
/// spelling and the kana, each once; the spelling is added when the judgment left it
/// out, and approving it flushes the spelling (with the space after it as U+0020,
/// INTENT Corrections C4).
#[test]
fn both_word_lists_spelling_and_kana() {
    for (first, spelled, want) in [
        (true, true, vec!["made", "迄", "まで"]),
        (false, true, vec!["迄", "made", "まで"]),
        (false, false, vec!["迄", "made", "まで"]),
    ] {
        let mut m = machine();
        let mut j = Mock::new(&[("まで", "迄", UNSURE)]);
        if first {
            j.spell_first = vec!["made".to_string()];
        }
        if spelled {
            type_settled(&mut m, &mut j, "made");
        } else {
            type_keys(&mut m, "made");
            settle_plain(&mut m, &mut j);
        }
        assert!(m.handle(Key::Convert));
        assert_eq!(items(&m), want, "{first} {spelled}");
        let at = want.iter().position(|s| *s == "made").unwrap();
        assert!(m.select_candidate(at));
        assert!(m.handle(Key::Approve));
        assert_eq!(m.take_commit(), "made");
        assert!(!m.is_active());
    }

    // With the full-width space after it, the space flushes as U+0020.
    let mut m = machine();
    let mut j = Mock::new(&[("まで", "迄", UNSURE)]);
    type_settled(&mut m, &mut j, "made ");
    assert_eq!(m.preedit().text, format!("迄{SPACE}"));
    assert!(m.handle(Key::Convert));
    assert!(m.select_candidate(1));
    assert_eq!(items(&m)[1], "made");
    assert!(m.handle(Key::Approve));
    assert_eq!(m.take_commit(), "made ");
    assert!(!m.is_active());

    // The case as typed.
    let mut m = machine();
    let mut j = Mock::new(&[("まで", "迄", UNSURE)]);
    type_settled(&mut m, &mut j, "Made");
    assert!(m.handle(Key::Convert));
    assert_eq!(items(&m), vec!["迄", "Made", "まで"]);
}

/// sekkai M007 E7: a first segment that is not an English segment keeps the M006 list.
#[test]
fn other_first_segments_are_unchanged() {
    for keys in ["kyou", "kyou made", "kyoumade"] {
        let mut m = machine();
        let mut j = Mock::new(&[("きょう", "今日", UNSURE), ("まで", "迄", UNSURE)]).with_alts(&[("きょう", "京")]);
        type_settled(&mut m, &mut j, keys);
        assert!(m.handle(Key::Convert));
        assert_eq!(items(&m), vec!["今日", "京", "きょう"], "{keys}");
    }
}
