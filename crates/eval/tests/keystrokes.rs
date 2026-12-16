//! E5 (held-out): "Kana are normalised to the hiragana the user would type
//! (katakana → hiragana, long-vowel ー kept, half-width forms widened) before
//! romaji generation; ん before a vowel or y is typed as `nn`, っ as a doubled
//! consonant; every generated line must round-trip through the composer to the
//! same reading". Every case feeds the generated keys through
//! fluentim's own `fluentim_input::kana::Composer` (one `push` per key, then
//! `flush`), the composer `InputMachine` uses.

use fluentim_eval::corpus::{build_line, TokenSpan};
use fluentim_eval::keys::{normalize, romanize, romanize_tokens};
use fluentim_input::kana::Composer;

fn composed(keys: &str) -> String {
    let mut c = Composer::new();
    for ch in keys.chars() {
        c.push(ch);
    }
    c.flush();
    c.kana().to_string()
}

/// Normalises `text`, checks the reading, generates keys and checks the
/// round trip through the composer. Returns the keys.
fn typed(text: &str, reading: &str) -> String {
    assert_eq!(normalize(text), reading, "normalised reading of {text:?}");
    let keys = romanize(reading).expect("typable");
    assert!(keys.bytes().all(|b| (0x21..0x7f).contains(&b)), "printable ASCII keys: {keys:?}");
    assert_eq!(composed(&keys), reading, "round trip of {keys:?}");
    keys
}

#[test]
fn katakana_becomes_hiragana() {
    let keys = typed("カタカナヲヨム", "かたかなをよむ");
    assert_eq!(keys, "katakanawoyomu");
    typed("ヴァイオリン", "ゔぁいおりん");
}

#[test]
fn long_vowel_mark_is_kept() {
    let keys = typed("コーヒー", "こーひー");
    assert_eq!(keys, "ko-hi-");
    typed("らーめん", "らーめん");
}

#[test]
fn half_width_forms_are_widened() {
    typed("ｶﾞｯｺｳ", "がっこう");
    typed("ﾊﾟﾝﾀﾞ", "ぱんだ");
    typed("ｺｰﾋｰ｡", "こーひー。");
    assert_eq!(normalize("ｳﾞ"), "ゔ");
}

#[test]
fn n_before_a_vowel_is_nn() {
    let keys = typed("きんえん", "きんえん");
    assert_eq!(keys, "kinnenn");
    let keys = typed("ほんい", "ほんい");
    assert!(keys.starts_with("honni"), "{keys}");
}

#[test]
fn n_before_y_is_nn() {
    let keys = typed("こんや", "こんや");
    assert_eq!(keys, "konnya");
    assert_ne!(composed("konya"), "こんや", "a single n would read as にゃ");
}

#[test]
fn n_before_n_and_at_the_end_is_nn() {
    assert_eq!(typed("こんな", "こんな"), "konnna");
    assert!(typed("ほん", "ほん").ends_with("nn"));
}

#[test]
fn n_before_other_consonants_is_single() {
    assert_eq!(typed("かんじ", "かんじ"), "kanji");
}

#[test]
fn small_tsu_doubles_the_next_consonant() {
    assert_eq!(typed("がっこう", "がっこう"), "gakkou");
    assert_eq!(typed("まっちゃ", "まっちゃ"), "maccha");
    assert_eq!(typed("ざっし", "ざっし"), "zasshi");
    assert_eq!(typed("きって", "きって"), "kitte");
}

#[test]
fn small_tsu_without_a_following_consonant() {
    assert_eq!(typed("あっ", "あっ"), "axtu");
    typed("あっ。", "あっ。");
    typed("えっあ", "えっあ");
}

#[test]
fn punctuation_is_typed_as_the_composer_maps_it() {
    let keys = typed("はい,そう.", "はい、そう。");
    assert_eq!(keys, "hai,sou.");
    typed("はい、そう。", "はい、そう。");
    assert_eq!(typed("あ-", "あー"), "a-");
    typed("「え」『お』！？", "「え」『お』！？");
    typed("!?", "！？");
    typed("あ・い〜う…", "あ・い〜う…");
}

#[test]
fn combined_kana() {
    typed("ティーシャツ", "てぃーしゃつ");
    typed("フォーク", "ふぉーく");
    typed("ジェット", "じぇっと");
    typed("ウィキ", "うぃき");
}

#[test]
fn untypable_characters_are_rejected() {
    assert!(romanize("ゐる").is_err());
    assert!(romanize("abc").is_err());
    assert!(romanize("（").is_err());
}

#[test]
fn a_whole_line_round_trips_with_token_ends() {
    let pieces = vec![
        ("学校".to_string(), "がっ".to_string()),
        ("行".to_string(), "こう".to_string()),
        ("案".to_string(), "あん".to_string()),
        ("。".to_string(), "。".to_string()),
    ];
    let line = build_line("t1", &pieces).unwrap();
    assert_eq!(line.reading, "がっこうあん。");
    assert_eq!(line.keys, "gakkouann.");
    assert_eq!(composed(&line.keys), line.reading);
    assert!(line.round_trips());
    assert_eq!(
        line.tokens,
        vec![
            TokenSpan { gold_end: "学校".len(), key_end: "gak".len() },
            TokenSpan { gold_end: "学校行".len(), key_end: "gakkou".len() },
            TokenSpan { gold_end: "学校行案".len(), key_end: "gakkouann".len() },
            TokenSpan { gold_end: line.gold.len(), key_end: line.keys.len() },
        ]
    );
    let (_, ends) = romanize_tokens(&["かん", "や"]).unwrap();
    assert_eq!(ends, vec!["kann".len(), "kannya".len()]);
}
