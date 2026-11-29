//! sekkai M007 SC1, E2, E6, E14, N3, N4: a word readable both ways (made, kite, hello)
//! goes to the judgment with its English spelling as a candidate, is held as a pending
//! segment shown as the judgment's top surface, and flushes as the judgment says once
//! the flush conditions are met.

mod support;

use sekkai_input::{Key, Mode, Punct, SPACE, SpanKind, WordClass, classify};
use sekkai_rule::SpanCandidate;
use support::*;

const BOTH: [(&str, &str, &str); 3] = [("made", "まで", "迄"), ("kite", "きて", "来て"), ("hello", "へっぉ", "ヘッォ")];

/// Hold 1: one input segment to the right meets the flush conditions.
fn held1() -> sekkai_input::InputMachine {
    machine_with(config(Punct::Attach, 1, 1))
}

fn span(start: usize, end: usize, surface: &str) -> SpanCandidate {
    SpanCandidate { start, end, surface: surface.to_string() }
}

/// sekkai M007 E6 (held-out), E5, N3: a word readable both ways is in
/// `JudgeTicket.spellings` with its range of the reading and its spelling as typed; the
/// case changes only the spelling. Japanese gives no spelling.
#[test]
fn both_words_are_spellings_as_typed() {
    for (word, kana) in [("made", "まで"), ("kite", "きて"), ("hello", "へっぉ"), ("Made", "まで"), ("HeLLo", "へっぉ")] {
        assert_eq!(classify(word), WordClass::Both, "{word}");
        let mut m = machine();
        let mut j = Mock::new(&[]);
        type_settled(&mut m, &mut j, word);
        let want = vec![span(0, kana.len(), word)];
        assert_eq!(j.spelled.last(), Some(&want), "{word}");
        // The current reading is judged with them (nothing more is asked).
        assert!(m.judge_ticket().is_none(), "{word}");
    }

    // Two words readable both ways: one spelling each, ascending.
    let mut m = machine();
    let mut j = Mock::new(&[]);
    type_settled(&mut m, &mut j, "made kite");
    let t = m.judge_ticket();
    assert!(t.is_none());
    let both = "まで".len() + SPACE.len_utf8();
    assert_eq!(j.spelled.last(), Some(&vec![span(0, 6, "made"), span(both, both + 6, "kite")]));

    // Japanese only: every request has no spelling (the same requests as before).
    let mut m = machine();
    let mut j = Mock::new(&[]);
    type_settled(&mut m, &mut j, "kyouha");
    assert!(!j.spelled.is_empty());
    assert!(j.spelled.iter().all(|s| s.is_empty()), "{:?}", j.spelled);
}

/// sekkai M007 E6 (held-out), E2 (INTENT Corrections C4), N4: the held word shows the
/// judgment's top surface (spelling or kana) and does not flush before the flush
/// conditions are met; once the right context meets them it flushes as the judgment
/// says. As its spelling it takes the full-width space after it as U+0020; as kana the
/// space stays full width.
#[test]
fn held_word_shows_the_top_and_flushes_as_judged() {
    for (word, kana, kanji) in BOTH {
        for spell in [true, false] {
            let mut m = held1();
            let mut j = Mock::new(&[(kana, kanji, UNSURE), ("です", "です", SURE)]);
            if spell {
                j.spell_first = vec![word.to_string()];
            }
            let top = if spell { word } else { kanji };
            let out = type_collect(&mut m, &mut j, &format!("{word} de"));
            assert!(out.is_empty(), "{word} {spell}: {out:?}");
            let p = m.preedit();
            assert_eq!(parts(&p)[0], (top.to_string(), SpanKind::Pending), "{word} {spell}");
            assert_eq!(p.text, format!("{top}{SPACE}で"), "{word} {spell}");
            assert_well_formed(&p);

            // The right context makes the judgment sure: the word flushes as judged.
            j.spell_margin = Some(SURE);
            let out = type_collect(&mut m, &mut j, "su");
            if spell {
                assert_eq!(out, vec![format!("{word} ")], "{word}");
                assert_eq!(m.preedit().text, "です", "{word}");
            } else {
                assert_eq!(out, vec![kanji.to_string()], "{word}");
                assert_eq!(m.preedit().text, format!("{SPACE}です"), "{word}");
                assert!(!m.handle(Key::Enter));
                assert_eq!(m.take_commit(), format!("{SPACE}です"), "{word}");
            }
        }
    }
}

/// sekkai M007 E14 (SC1 side): while held, the shown surface follows the judgment;
/// once flushed, later judgments never rewrite the text.
#[test]
fn display_follows_the_judgment_until_the_flush() {
    let mut m = held1();
    let mut j = Mock::new(&[("まで", "迄", UNSURE), ("です", "です", SURE)]);
    type_collect(&mut m, &mut j, "made");
    assert_eq!(parts(&m.preedit()), vec![("迄".to_string(), SpanKind::Pending)]);

    j.spell_first = vec!["made".to_string()];
    assert!(type_collect(&mut m, &mut j, " ").is_empty());
    assert_eq!(parts(&m.preedit())[0], ("made".to_string(), SpanKind::Pending));

    j.spell_first.clear();
    assert!(type_collect(&mut m, &mut j, "de").is_empty());
    assert_eq!(parts(&m.preedit())[0], ("迄".to_string(), SpanKind::Pending));

    j.spell_first = vec!["made".to_string()];
    j.spell_margin = Some(SURE);
    let mut out = type_collect(&mut m, &mut j, "su");
    assert_eq!(out, vec!["made ".to_string()]);

    // Later judgments with the kana first do not touch what flushed.
    j.spell_first.clear();
    out.extend(type_collect(&mut m, &mut j, "ka"));
    assert!(!m.handle(Key::Enter));
    out.push(m.take_commit());
    let all = out.concat();
    assert!(all.starts_with("made "), "{all}");
    assert!(!all.contains('迄') && !all.contains("まで"), "{all}");
    assert_eq!(all, "made ですか");
}

/// sekkai M007 E4, E6, E2 (INTENT Corrections C4), N4: an English word + Space flushes
/// the held word left of it as the reflected judgment's surface, and the full-width
/// space after a spelling as U+0020.
#[test]
fn english_word_and_space_flush_the_held_word_as_judged() {
    for (spell, want) in [(true, "made test ".to_string()), (false, format!("迄{SPACE}test "))] {
        let mut m = machine();
        let mut j = Mock::new(&[("まで", "迄", UNSURE)]);
        if spell {
            j.spell_first = vec!["made".to_string()];
        }
        let out = type_collect(&mut m, &mut j, "made test ").concat();
        assert_eq!(out, want, "{spell}");
        assert!(!m.is_active());
    }
}

/// sekkai M007 N4: the held word is never lost: Enter, Ctrl+K, a period and the focus
/// change flush it as the judgment's surface, the spelling with its space as U+0020.
#[test]
fn held_word_is_not_lost() {
    let cases: [(&str, Key, &str, &str); 4] = [
        ("made", Key::Enter, "made", "迄"),
        ("made de", Key::Approve, "made ", "迄"),
        ("made.", Key::Enter, "made。", "迄。"),
        ("made", Key::Move, "made", "迄"),
    ];
    for (keys, key, spelled, kana) in cases {
        for spell in [true, false] {
            let mut m = machine();
            let mut j = Mock::new(&[("まで", "迄", UNSURE)]);
            if spell {
                j.spell_first = vec!["made".to_string()];
            }
            type_collect(&mut m, &mut j, keys);
            m.handle(key);
            let want = if spell { spelled } else { kana };
            assert_eq!(m.take_commit(), want, "{keys} {key:?} {spell}");
        }
    }
}

/// sekkai M007 E6, E7, N4 (wave-1 finding: the real model can cut a word readable both
/// ways together with the right context): a held segment wider than the word shows
/// hiragana as in M006, flushes as its judged surface, and Ctrl+J still lists the
/// spelling with its own range; nothing typed is lost.
#[test]
fn both_word_inside_a_wider_segment() {
    let wide = format!("きて{SPACE}で");
    let mut m = machine();
    let mut j = Mock::new(&[(wide.as_str(), "来て　出", UNSURE)]);
    type_settled(&mut m, &mut j, "kite de");
    assert_eq!(j.spelled.last(), Some(&vec![span(0, 6, "kite")]));
    assert_eq!(parts(&m.preedit()), vec![(wide.clone(), SpanKind::Pending)]);
    assert!(m.handle(Key::Convert));
    let list = m.candidates().unwrap().items;
    assert_eq!(list[0], "来て　出");
    assert!(list.contains(&"kite".to_string()), "{list:?}");
    assert!(m.handle(Key::Escape));
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "来て　出");

    // Approving the spelling out of the wider segment keeps the rest.
    let mut m = machine();
    let mut j = Mock::new(&[(wide.as_str(), "来て　出", UNSURE)]);
    type_settled(&mut m, &mut j, "kite de");
    assert!(m.handle(Key::Convert));
    let at = m.candidates().unwrap().items.iter().position(|s| s == "kite").unwrap();
    assert!(m.select_candidate(at));
    assert!(m.handle(Key::Approve));
    assert_eq!(m.take_commit(), "kite ");
    while m.mode() == Mode::Candidate {
        m.handle(Key::Approve);
    }
    let rest = m.take_commit() + &m.preedit().text;
    assert_eq!(rest, "で");
}
