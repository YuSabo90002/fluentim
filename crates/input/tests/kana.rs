//! fluentim's own romaji composer (`fluentim_input::kana`), pinned by expected values
//! only.
//!
//! Known differences from the earlier upstream composer with the default table: none. The
//! corner rows the corpora never type (the digit separator `5.5`/`1,000`, the `z`
//! symbol rows, full-width digits) are implemented too and pinned below; the
//! committed `eval/baseline/composer-equality.txt` records the comparison with the
//! old composer.

use fluentim_input::kana::{Composer, canonical, to_hiragana};

fn states(keys: &str) -> Vec<(String, String)> {
    let mut c = Composer::new();
    keys.chars()
        .map(|k| {
            c.push(k);
            (c.kana().to_string(), c.pending().to_string())
        })
        .collect()
}

fn pair(kana: &str, pending: &str) -> (String, String) {
    (kana.to_string(), pending.to_string())
}

#[test]
fn whole_words() {
    for (keys, kana) in [
        ("konnnichiha", "こんにちは"),
        ("kannji", "かんじ"),
        ("gakkou", "がっこう"),
        ("kon'ya", "こんや"),
        ("hello", "へっぉ"),
        ("xtu", "っ"),
        ("xtsu", "っ"),
        ("ltu", "っ"),
        ("shinbun", "しんぶん"),
        ("kyouha", "きょうは"),
        ("KyouHa", "きょうは"),
        ("tsukue", "つくえ"),
        ("dhi", "でぃ"),
        ("xn", "ん"),
    ] {
        assert_eq!(to_hiragana(keys), kana, "{keys}");
    }
}

/// A capital X or N does not take the consonant of the Japanese after it (issue #41).
#[test]
fn a_capital_does_not_take_the_next_consonant() {
    for (keys, kana) in [
        ("Xnitoukou", "xにとうこう"),
        ("Xnotoukou", "xのとうこう"),
        ("kyouhaXni", "きょうはxに"),
        ("Xkara", "xから"),
        ("Xyori", "xより"),
        ("Nnitoukou", "んにとうこう"),
        // Lowercase, all capitals and a vowel after the capital: the table as it is.
        ("xni", "んい"),
        ("XN", "ん"),
        ("xNi", "んい"),
        ("nni", "んい"),
        ("Xtu", "xつ"),
        ("XTU", "っ"),
        ("xka", "ゕ"),
        ("Xa", "ぁ"),
        ("Nani", "なに"),
    ] {
        assert_eq!(to_hiragana(keys), kana, "{keys}");
    }
    assert_eq!(states("Xni"), vec![pair("", "x"), pair("x", "n"), pair("xに", "")]);
    // The case goes with its key.
    let mut c = Composer::new();
    c.push_str("xK");
    assert!(c.pop());
    c.push('n');
    assert_eq!((c.kana(), c.pending()), ("ん", ""));
    let mut c = Composer::new();
    c.push('X');
    assert!(c.pop());
    c.push_str("xn");
    assert_eq!((c.kana(), c.pending()), ("ん", ""));
}

#[test]
fn flush_emits_unfinished_keys_as_typed() {
    let mut c = Composer::new();
    c.push_str("ky");
    assert_eq!((c.kana(), c.pending()), ("", "ky"));
    c.flush();
    assert_eq!((c.kana(), c.pending()), ("ky", ""));

    let mut c = Composer::new();
    c.push_str("kan");
    assert_eq!((c.kana(), c.pending()), ("か", "n"));
    c.flush();
    assert_eq!((c.kana(), c.pending()), ("かん", ""));
}

#[test]
fn n_before_a_digit_is_n() {
    let mut c = Composer::new();
    c.push_str("n1");
    assert_eq!((c.kana(), c.pending()), ("ん1", ""));
}

#[test]
fn qu_waits_then_composes() {
    assert_eq!(states("qu"), vec![pair("", "q"), pair("くぅ", "")]);
}

#[test]
fn kyouha_key_by_key() {
    assert_eq!(
        states("kyouha"),
        vec![
            pair("", "k"),
            pair("", "ky"),
            pair("きょ", ""),
            pair("きょう", ""),
            pair("きょう", "h"),
            pair("きょうは", ""),
        ]
    );
    // A doubled consonant carries its consonant.
    assert_eq!(states("kk"), vec![pair("", "k"), pair("っ", "k")]);
}

#[test]
fn a_clone_composes_on_its_own() {
    let mut c = Composer::new();
    c.push_str("kan");
    let mut copy = c.clone();
    copy.flush();
    assert_eq!(copy.kana(), "かん");
    c.push('a');
    assert_eq!((c.kana(), c.pending()), ("かな", ""));
}

#[test]
fn symbols_and_z_rows() {
    assert_eq!(to_hiragana("-,.[]~/!?"), "ー、。「」〜・！？");
    assert_eq!(to_hiragana("z/z.z,zhzjzkzlz-z[z]"), "・…‥←↓↑→〜『』");
}

#[test]
fn digit_separators() {
    assert_eq!(to_hiragana("5.5"), "5.5");
    assert_eq!(to_hiragana("1,000"), "1,000");
    assert_eq!(to_hiragana("5."), "5。");
    assert_eq!(to_hiragana("a.5"), "あ。5");
    assert_eq!(to_hiragana("５.５"), "５.５");
}

/// Kana editing's keystroke groups: one per character, each composing alone to it, so
/// the groups compose back to the text and any group boundary can be cut.
#[test]
fn canonical_groups_compose_back_one_character_each() {
    // A digit separator only composes between digits: the whole text has groups.
    assert_eq!(canonical("1,000えん").as_deref(), Some("1,000enn"));
    for text in ["かいました。", "きゃっかんー", "ねこ　が、いる！", "ゔぁ"] {
        let keys = canonical(text).unwrap_or_else(|| panic!("{text}"));
        assert_eq!(to_hiragana(&keys), text);
        let mut built = String::new();
        for c in text.chars() {
            let group = canonical(&c.to_string()).unwrap();
            assert_eq!(to_hiragana(&format!("{built}{group}")), format!("{}{c}", to_hiragana(&built)), "{text}: {c}");
            built.push_str(&group);
        }
    }
    assert_eq!(canonical("かいました。").as_deref(), Some("kaimasita."));
    assert_eq!(canonical("ん").as_deref(), Some("nn"));
    assert_eq!(canonical("っ").as_deref(), Some("xtu"));
    // Romaji left in the reading has no groups.
    assert_eq!(canonical("ごおgぇ"), None);
}
