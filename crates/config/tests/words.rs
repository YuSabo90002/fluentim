//! `words.tsv`: what the IME reads and how the settings app changes it.

use fluentim_config::words::{add_word, check_word, parse_words, remove_word, replace_word};
use fluentim_rule::UserWord;

fn word(reading: &str, surface: &str) -> UserWord {
    UserWord { reading: reading.into(), surface: surface.into(), adjective: false }
}

#[test]
fn reads_words_and_skips_what_it_cannot_use() {
    let text = "\u{feff}# mine\r\nふるえんと\tfluentim\r\n\r\nめろい\tメロい\t形容詞\r\nabc\tx\r\nよみだけ\r\nあき\t亜樹\t名詞\r\n \
                リョクガセン \t緑牙仙\t\r\nふるえんと\tfluentim\r\nあき\t";
    let (words, warnings) = parse_words(text);
    let adjective = UserWord { adjective: true, ..word("めろい", "メロい") };
    assert_eq!(words, [word("ふるえんと", "fluentim"), adjective, word("りょくがせん", "緑牙仙")]);
    let lines: Vec<&str> = warnings.iter().map(|w| w.split(": ").next().unwrap()).collect();
    assert_eq!(lines, ["words.tsv:5", "words.tsv:6", "words.tsv:7", "words.tsv:10"]);
    assert!(warnings.iter().all(|w| !w.contains("亜樹") && !w.contains("よみだけ")), "{warnings:?}");
    assert_eq!(parse_words(""), (vec![], vec![]));
}

#[test]
fn checks_a_word() {
    assert_eq!(check_word(" ヴァイオリン ", " 提琴 ", false), Ok(word("ゔぁいおりん", "提琴")));
    assert_eq!(check_word("こーど", "Claude Code", false), Ok(word("こーど", "Claude Code")));
    for (reading, surface) in [("", "x"), ("漢字", "x"), ("ty", "x"), ("あ い", "x"), ("あ", ""), ("あ", " "), ("あ", "a\tb"), ("あ", "a\nb")] {
        assert!(check_word(reading, surface, false).is_err(), "{reading:?} {surface:?}");
    }
    assert!(check_word(&"あ".repeat(32), &"亜".repeat(64), false).is_ok());
    assert!(check_word(&"あ".repeat(33), "亜", false).is_err());
    assert!(check_word("あ", &"亜".repeat(65), false).is_err());
    assert!(check_word("えもい", "エモイ", true).is_ok());
    for (reading, surface) in [("めろ", "メロ"), ("めろい", "メロ"), ("い", "い")] {
        assert!(check_word(reading, surface, true).is_err(), "{reading:?} {surface:?}");
    }
}

#[test]
fn changes_one_word_and_keeps_the_other_lines() {
    let new = add_word("", &word("あき", "亜樹")).unwrap();
    assert!(new.starts_with('#') && new.ends_with("\nあき\t亜樹\n"), "{new:?}");
    assert_eq!(parse_words(&new), (vec![word("あき", "亜樹")], vec![]));

    let text = "# mine\r\nあき\t亜樹\r\n??\r\nアキ\t亜樹\r\nりん\t凛音";
    let added = add_word(text, &word("あき", "亜紀")).unwrap();
    assert_eq!(added, format!("{text}\r\nあき\t亜紀\r\n"));
    assert!(add_word(text, &word("りん", "凛音")).is_err());

    let adjective = check_word("あおい", "蒼い", true).unwrap();
    assert_eq!(replace_word(text, &word("あき", "亜樹"), &adjective).unwrap(), "# mine\r\nあおい\t蒼い\t形容詞\r\n??\r\nりん\t凛音");
    assert!(replace_word(text, &word("あき", "亜樹"), &word("りん", "凛音")).is_err());
    assert!(replace_word(text, &word("ない", "無い"), &adjective).is_err());

    assert_eq!(remove_word(text, &word("あき", "亜樹")), "# mine\r\n??\r\nりん\t凛音");
    assert_eq!(remove_word(text, &word("ない", "無い")), text);
}
