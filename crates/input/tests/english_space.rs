//! sekkai M007 SC1, E2 to E5, E9, N4: an English word and Space flush the word as one
//! segment with a half-width space, after everything left of it.

mod support;

use sekkai_input::{Key, Mode, SPACE, WordClass, english_word};
use support::*;

/// sekkai M007 E2 (held-out): the English segment of a letter run is its last English
/// word; the romaji-readable part before it stays Japanese, unless at most 2 kana are
/// read before the first leftover letter (INTENT Corrections C5).
#[test]
fn english_word_of_a_run() {
    assert_eq!(english_word("kyouhatest"), Some((6, WordClass::English)));
    assert_eq!(english_word("test"), Some((0, WordClass::English)));
    assert_eq!(english_word("made"), Some((0, WordClass::Both)));
    assert_eq!(english_word("kokomade"), None);
    assert_eq!(english_word("dekite"), None);
    assert_eq!(english_word("x86-64"), Some((0, WordClass::English)));
    assert_eq!(english_word("kyouhaxyz"), Some((6, WordClass::English)));
    for short in ["is", "of", "it", "and", "kak", "kaky"] {
        assert_eq!(english_word(short), Some((0, WordClass::English)), "{short}");
    }
    // The case does not move the segment.
    assert_eq!(english_word("KyouhaTest"), Some((6, WordClass::English)));
}

/// sekkai M007 E2 (held-out), E4: an English word + Space at the start of the preedit
/// flushes `<word> ` at once; nothing is left.
#[test]
fn word_at_the_start_flushes_with_a_space() {
    for word in ["test", "the", "is", "of", "desk", "x86-64", "systemctl"] {
        let mut m = machine();
        let mut j = Mock::new(&[]);
        type_settled(&mut m, &mut j, word);
        assert!(m.handle(Key::Space), "{word}");
        assert_eq!(m.take_commit(), format!("{word} "), "{word}");
        assert!(!m.is_active(), "{word}");
        assert_eq!(m.preedit().text, "", "{word}");
    }
}

/// sekkai M007 E2 (held-out): after a full-width space, after punctuation and after a
/// decided segment the English word starts its own run.
#[test]
fn word_after_a_boundary_flushes_with_a_space() {
    // After a full-width space: the Japanese before it flushes first, as hiragana.
    let mut m = machine();
    let mut j = Mock::new(&[]);
    let (out, rest) = type_joined(&mut m, &mut j, "kyou test ");
    assert_eq!(out, format!("きょう{SPACE}test "));
    assert_eq!(rest, "");

    // After a comma (attached to the segment before it).
    let mut m = machine();
    let mut j = Mock::new(&[]);
    let (out, rest) = type_joined(&mut m, &mut j, "kyou,test ");
    assert_eq!(out, "きょう、test ");
    assert_eq!(rest, "");

    // After a period: the period flushes on the next keystroke, the word on Space.
    let mut m = machine();
    let mut j = Mock::new(&[]);
    let pieces = type_collect(&mut m, &mut j, "kyou.test ");
    assert_eq!(pieces, vec!["きょう。".to_string(), "test ".to_string()]);
    assert!(!m.is_active());

    // After a decided segment (kept in the preedit with a large hold).
    let mut m = machine_with(config(sekkai_input::Punct::Attach, 1, 10));
    let mut j = Mock::new(&[("きょうは", "今日は", SURE)]);
    type_settled(&mut m, &mut j, "kyouhatest");
    assert!(m.is_active());
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "今日はtest ");
    assert!(!m.is_active());

    // A short word after a decided segment is whole (INTENT Corrections C5).
    let mut m = machine_with(config(sekkai_input::Punct::Attach, 1, 10));
    let mut j = Mock::new(&[("きょうは", "今日は", SURE)]);
    type_settled(&mut m, &mut j, "kyouhais");
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "今日はis ");
}

/// sekkai M007 E2 (held-out), E4, N4: an English word typed right after Japanese is only
/// the word; the Japanese before it flushes first as its judged surface, or as hiragana
/// when nothing is judged yet, and nothing typed is lost.
#[test]
fn word_after_japanese_without_a_space() {
    // No judgment back yet: hiragana.
    let mut m = machine();
    type_keys(&mut m, "kyouhatest");
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "きょうはtest ");
    assert!(!m.is_active());

    // Judged and held: the judged surface.
    let mut m = machine();
    let mut j = Mock::new(&[("きょうは", "今日は", UNSURE)]);
    let (out, rest) = type_joined(&mut m, &mut j, "kyouhatest ");
    assert_eq!(out, "今日はtest ");
    assert_eq!(rest, "");

    // Not a listed word: the smallest tail with the first leftover letter.
    let mut m = machine();
    type_keys(&mut m, "kyouhaxyz");
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "きょうはxyz ");

    // A segment crossing the start of the word flushes its left part as hiragana.
    let mut m = machine();
    let mut j = Mock::new(&[("はて", "果て", UNSURE)]);
    let (out, rest) = type_joined(&mut m, &mut j, "kyouhatest ");
    assert_eq!(out, "きょうはtest ");
    assert_eq!(rest, "");
}

/// sekkai M007 E4 (SC1): everything held left of the word (judged and held, and not
/// judged) flushes before the word; nothing stays right of it.
#[test]
fn held_segments_left_of_the_word_flush_first() {
    let mut m = machine();
    let mut j = Mock::new(&[("きょう", "今日", UNSURE), ("は", "は", UNSURE)]);
    type_settled(&mut m, &mut j, "kyouha");
    // Not judged after this keystroke.
    type_keys(&mut m, "ne");
    assert_eq!(m.take_commit(), "");
    let (out, rest) = type_joined(&mut m, &mut j, " GitHub ");
    assert_eq!(out, format!("今日はね{SPACE}GitHub "));
    assert_eq!(rest, "");
    assert!(!m.is_active());
}

/// sekkai M007 E5 (held-out), N3: the word flushes as typed; a capital does not make
/// romaji English.
#[test]
fn case_is_restored_and_not_used() {
    for word in ["Test", "GitHub", "TEST", "gitHUB"] {
        let mut m = machine();
        type_keys(&mut m, word);
        assert!(m.handle(Key::Space));
        assert_eq!(m.take_commit(), format!("{word} "), "{word}");
    }
    for word in ["Kyou", "KYOU", "Made"] {
        let mut m = machine();
        type_keys(&mut m, word);
        assert!(m.handle(Key::Space));
        assert_eq!(m.take_commit(), "", "{word}");
        assert!(m.preedit().text.ends_with(SPACE), "{word}");
    }
}

/// sekkai M007 E3 (SC1): Space after Japanese and after a word readable both ways is
/// U+3000 in the preedit; Space with an empty preedit goes to the application.
#[test]
fn other_spaces_are_unchanged() {
    let mut m = machine();
    assert!(!m.handle(Key::Space));
    assert_eq!(m.take_commit(), "");

    let mut m = machine();
    type_keys(&mut m, "kyou");
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.preedit().text, format!("きょう{SPACE}"));

    for (word, kana) in [("made", "まで"), ("kite", "きて"), ("hello", "へっぉ")] {
        let mut m = machine();
        type_keys(&mut m, word);
        assert!(m.handle(Key::Space));
        assert_eq!(m.take_commit(), "", "{word}");
        assert_eq!(m.preedit().text, format!("{kana}{SPACE}"), "{word}");
    }
}

/// sekkai M007 E2 (held-out): an English word right before a period flushes as typed
/// with the period, without a space; one right before Enter flushes as typed and Enter
/// goes to the application.
#[test]
fn period_and_enter_flush_the_word_without_a_space() {
    let mut m = machine();
    let mut j = Mock::new(&[]);
    let pieces = type_collect(&mut m, &mut j, "kyouhaTest.ka");
    assert_eq!(pieces, vec!["きょうはTest。".to_string()]);
    assert_eq!(m.preedit().text, "か");

    let mut m = machine();
    type_keys(&mut m, "GitHub.");
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "GitHub。");

    for (keys, want) in [("kyouhatest", "きょうはtest"), ("Test", "Test"), ("x86-64", "x86-64"), ("kyou", "きょう")] {
        let mut m = machine();
        type_keys(&mut m, keys);
        assert!(!m.handle(Key::Enter), "{keys}");
        assert_eq!(m.take_commit(), want, "{keys}");
        assert!(!m.is_active(), "{keys}");
    }

    // commit_all flushes as before (sekkai M001 E8).
    let mut m = machine();
    type_keys(&mut m, "Test");
    m.commit_all();
    assert_eq!(m.take_commit(), "てst");
}

/// sekkai M007 E9 (SC1): the flushed word and its space go into the commit log.
#[test]
fn flushed_word_is_left_context() {
    let mut m = machine();
    let mut j = Mock::new(&[]);
    type_collect(&mut m, &mut j, "kyouhatest ");
    type_keys(&mut m, "ka");
    let t = m.judge_ticket().unwrap();
    assert!(t.left_context.ends_with("きょうはtest "), "{t:?}");
    assert_eq!(t.reading, "か");
}

/// sekkai M007 E2: Space in candidate mode flushes the selected candidate, then acts
/// as in normal input.
#[test]
fn space_in_candidate_mode() {
    let mut m = machine();
    let mut j = Mock::new(&[("きょう", "今日", UNSURE)]);
    type_settled(&mut m, &mut j, "kyoutest");
    assert!(m.handle(Key::Convert));
    assert_eq!(m.mode(), Mode::Candidate);
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "今日test ");
    assert_eq!(m.mode(), Mode::Normal);
    assert!(!m.is_active());
}
