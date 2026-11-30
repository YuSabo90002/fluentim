//! sekkai M001 E6, E8: unfinished romaji is not judged, and is not lost when flushed.

mod support;

use sekkai_input::Key;
use support::*;
use sweet_engine::romaji::to_hiragana;

/// sekkai M001 E6: `k`, `ky` and a trailing `n` stay out of the reading: the ticket's
/// reading does not change and the generation does not grow.
#[test]
fn unfinished_romaji_is_not_judged() {
    for tail in ["k", "ky", "n"] {
        let mut m = machine();
        let mut j = Mock::new(&[]);
        type_keys(&mut m, "ka");
        let before = m.judge_ticket().unwrap();
        assert_eq!(before.reading, "か");
        type_keys(&mut m, tail);
        let after = m.judge_ticket().unwrap();
        assert_eq!(after.reading, "か", "tail {tail}");
        assert_eq!(after.generation, before.generation, "tail {tail}");
        assert_eq!(m.preedit().text, format!("か{tail}"));
        // Once judged, the unfinished tail asks for nothing.
        settle(&mut m, &mut j);
        assert_eq!(j.requests.len(), 1);
        assert_eq!(j.requests[0].1, "か");
    }

    // A lone `n` stays unresolved until the next keystroke decides it.
    let mut m = machine();
    type_keys(&mut m, "kan");
    let g = m.judge_ticket().unwrap().generation;
    type_keys(&mut m, "a");
    let t = m.judge_ticket().unwrap();
    assert_eq!(t.reading, "かな");
    assert!(t.generation > g);
    type_keys(&mut m, "n");
    assert_eq!(m.judge_ticket().unwrap().reading, "かな");
    type_keys(&mut m, "k");
    assert_eq!(m.judge_ticket().unwrap().reading, "かなん");
    assert_eq!(m.preedit().text, "かなんk");
}

/// sekkai M001 E8: on a focus change and on Enter, a trailing `n` becomes ん and other
/// unfinished letters are flushed as typed. sekkai M007 E1, E2 (INTENT Corrections C5):
/// on Enter a short run with letters left (`kak`, `kaky`: at most 2 kana read before
/// the first leftover letter) is an English word and flushes whole as typed.
#[test]
fn unfinished_romaji_is_flushed_not_lost() {
    for (keys, want, enter) in [
        ("kan", "かん", "かん"),
        ("kak", "かk", "kak"),
        ("kaky", "かky", "kaky"),
        ("n", "ん", "ん"),
        ("ky", "ky", "ky"),
    ] {
        let mut m = machine();
        type_keys(&mut m, keys);
        m.commit_all();
        assert_eq!(m.take_commit(), want, "commit_all {keys}");
        assert!(!m.is_active());

        let mut m = machine();
        type_keys(&mut m, keys);
        assert!(!m.handle(Key::Enter));
        assert_eq!(m.take_commit(), enter, "Enter {keys}");
        assert!(!m.is_active());
    }
}

/// sekkai M001 E8, N8: whatever the flushes cut through (っ from a doubled consonant,
/// ん from `n` + consonant), the flushed reading plus the rest equals the typed reading.
#[test]
fn flushed_plus_rest_equals_typed() {
    for typed in ["kittewokaimasita", "sinnbunnwoyomu", "tenkigaiikaradekakeyou", "kyakkannteki", "yattekuren"] {
        for end in [Key::Enter, Key::Space] {
            let mut m = machine();
            let mut j = Mock::per_char();
            let mut flushed = String::new();
            for c in typed.chars() {
                m.handle(Key::Char(c));
                settle(&mut m, &mut j);
                flushed.push_str(&m.take_commit());
            }
            assert!(!flushed.is_empty(), "{typed}: nothing flushed on the way");
            let rest = m.preedit().text;
            if end == Key::Enter {
                m.handle(Key::Enter);
            } else {
                m.commit_all();
            }
            let tail = m.take_commit();
            assert_eq!(format!("{flushed}{tail}"), to_hiragana(typed), "{typed}");
            assert!(tail.starts_with(rest.trim_end_matches(|c: char| c.is_ascii_alphabetic())), "{typed}");
        }
    }
}
