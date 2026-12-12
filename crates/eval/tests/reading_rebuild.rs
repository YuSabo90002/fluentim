//! E4: the UD GSD typed-reading rebuild rules and exclusions, on self-written
//! CoNLL-U fixtures (not corpus text).

use fluentim_eval::corpus::ud_gsd::{split_from, typed_line};
use fluentim_eval::reading::{parse_conllu, rebuild, rebuild_token, Exclusion, Token, Unidic};

/// One token line. `unidic` is the UnidicInfo value (lForm, lemma, orth,
/// orthBase, pron, then five more fields), or None for no UnidicInfo.
fn tok(id: usize, form: &str, unidic: Option<&str>, begin: bool) -> String {
    let mut misc = vec![format!("BunsetuBILabel={}", if begin { "B" } else { "I" }), "SpaceAfter=No".to_string()];
    if let Some(u) = unidic {
        misc.push(format!("UnidicInfo={u}"));
    }
    format!("{id}\t{form}\t{form}\tX\tX\t_\t0\tdep\t_\t{}", misc.join("|"))
}

fn sentence(id: &str, tokens: &[String]) -> String {
    let mut s = format!("# sent_id = {id}\n# text = x\n");
    for t in tokens {
        s.push_str(t);
        s.push('\n');
    }
    s.push('\n');
    s
}

fn token(form: &str, lform: &str, lemma: &str, orth: &str, orth_base: &str, pron: &str) -> Token {
    Token {
        form: form.to_string(),
        unidic: Some(Unidic {
            lform: lform.to_string(),
            lemma: lemma.to_string(),
            orth: orth.to_string(),
            orth_base: orth_base.to_string(),
            pron: pron.to_string(),
        }),
        bunsetsu_begin: true,
    }
}

#[test]
fn kana_orth_is_typed_as_written() {
    assert_eq!(rebuild_token(&token("ありがとう", "アリガトウ", "有り難う", "ありがとう", "ありがとう", "アリガトー")), Ok("ありがとう".into()));
    assert_eq!(rebuild_token(&token("テレビ", "テレビ", "テレビ", "テレビ", "テレビ", "テレビ")), Ok("てれび".into()));
}

#[test]
fn uninflected_word_uses_lform() {
    assert_eq!(rebuild_token(&token("机", "ツクエ", "机", "机", "机", "ツクエ")), Ok("つくえ".into()));
    assert_eq!(rebuild_token(&token("書く", "カク", "書く", "書く", "書く", "カク")), Ok("かく".into()));
}

#[test]
fn inflected_word_uses_lform_stem_and_okurigana() {
    // 書い: base 書く (lForm カク), surface okurigana い.
    assert_eq!(rebuild_token(&token("書い", "カク", "書く", "書い", "書く", "カイ")), Ok("かい".into()));
    // 食べ: base 食べる, okurigana べる dropped from lForm タベル, surface べ added.
    assert_eq!(rebuild_token(&token("食べ", "タベル", "食べる", "食べ", "食べる", "タベ")), Ok("たべ".into()));
    // Potential form: orthBase 読める does not end lForm ヨム; the lemma 読む does.
    assert_eq!(rebuild_token(&token("読め", "ヨム", "読む", "読め", "読める", "ヨメ")), Ok("よめ".into()));
}

#[test]
fn pron_cross_check_accepts_long_vowels_and_particles() {
    assert_eq!(rebuild_token(&token("学校", "ガッコウ", "学校", "学校", "学校", "ガッコー")), Ok("がっこう".into()));
    assert_eq!(rebuild_token(&token("は", "ハ", "は", "は", "は", "ワ")), Ok("は".into()));
    assert_eq!(rebuild_token(&token("へ", "ヘ", "へ", "へ", "へ", "エ")), Ok("へ".into()));
    assert_eq!(rebuild_token(&token("を", "ヲ", "を", "を", "を", "オ")), Ok("を".into()));
}

#[test]
fn pron_cross_check_rejects_a_different_reading() {
    assert_eq!(rebuild_token(&token("今日", "コンニチ", "今日", "今日", "今日", "キョー")), Err(Exclusion::PronMismatch));
}

#[test]
fn punctuation_is_typed_as_the_composer_maps_it() {
    let comma = Token { form: ",".into(), unidic: None, bunsetsu_begin: false };
    assert_eq!(rebuild_token(&comma), Ok("、".into()));
    let full_stop = Token { form: "。".into(), unidic: None, bunsetsu_begin: false };
    assert_eq!(rebuild_token(&full_stop), Ok("。".into()));
}

#[test]
fn unidic_info_with_quoted_fields_parses() {
    let text = sentence("q", &[tok(1, "猫", Some("ネコ,猫,猫,猫,ネコ,,,ネコ,ネコ,猫"), true), tok(2, ",", Some(r#",，,",",",",,,,,,，"#), false)]);
    let s = parse_conllu(&text).unwrap();
    assert_eq!(s.len(), 1);
    let u = s[0].tokens[1].unidic.as_ref().unwrap();
    assert_eq!(u.orth, ",");
    assert_eq!(u.orth_base, ",");
    assert_eq!(rebuild(&s[0]), Ok(vec!["ねこ".to_string(), "、".to_string()]));
}

fn fixture() -> String {
    let neko = Some("ネコ,猫,猫,猫,ネコ,,,ネコ,ネコ,猫");
    let ga = Some("ガ,が,が,が,ガ,,,ガ,ガ,が");
    let hashi = Some("ハシル,走る,走っ,走る,ハシッ,,,ハシル,ハシル,走る");
    let ta = Some("タ,た,た,た,タ,,,タ,タ,た");
    let maru = Some(",。,。,。,,,,,,。");
    let mut s = String::new();
    // Kept: 猫が走った。
    s += &sentence("ok-1", &[tok(1, "猫", neko, true), tok(2, "が", ga, false), tok(3, "走っ", hashi, true), tok(4, "た", ta, false), tok(5, "。", maru, false)]);
    // Missing UnidicInfo on one token.
    s += &sentence("missing", &[tok(1, "猫", neko, true), tok(2, "鳥", None, true)]);
    // Digits.
    s += &sentence("digits", &[tok(1, "猫", neko, true), tok(2, "3", Some("サン,三,3,3,サン,,,サン,サン,三"), true)]);
    // Latin letters.
    s += &sentence("latin", &[tok(1, "ABC", Some("エービーシー,ABC,ABC,ABC,エービーシー,,,,,"), true), tok(2, "が", ga, false)]);
    // A symbol the composer cannot type.
    s += &sentence("symbol", &[tok(1, "猫", neko, true), tok(2, "※", Some(",※,※,※,,,,,,※"), false)]);
    // pron disagrees with the rebuilt reading.
    s += &sentence("pron", &[tok(1, "今日", Some("コンニチ,今日,今日,今日,キョー,,,,,"), true), tok(2, "が", ga, false)]);
    // A kana the generator cannot type (pron agrees, so only the generator rejects it).
    s += &sentence("untypable", &[tok(1, "ゐる", Some("ヰル,居る,ゐる,ゐる,ヰル,,,,,"), true)]);
    // Kept: a second sentence after the excluded ones.
    s += &sentence("ok-2", &[tok(1, "猫", neko, true), tok(2, "が", ga, false)]);
    s
}

#[test]
fn excluded_sentences_are_counted_by_reason_and_never_replayed() {
    let sentences = parse_conllu(&fixture()).unwrap();
    assert_eq!(sentences.len(), 8);
    let split = split_from("fixture", &sentences);
    assert_eq!(split.sentences, 8);
    assert_eq!(split.excluded(), 6);
    for (reason, n) in [
        (Exclusion::MissingReading, 1),
        (Exclusion::Digits, 1),
        (Exclusion::Latin, 1),
        (Exclusion::Symbol, 1),
        (Exclusion::NonKanaReading, 0),
        (Exclusion::StemMismatch, 0),
        (Exclusion::PronMismatch, 1),
        (Exclusion::Untypable, 1),
    ] {
        assert_eq!(split.excluded_by[reason.index()], n, "{}", reason.label());
    }
    // Only whole kept sentences become lines; nothing of an excluded one.
    let ids: Vec<&str> = split.lines.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, vec!["ok-1", "ok-2"]);
    assert_eq!(split.lines[0].gold, "猫が走った。");
    assert_eq!(split.lines[0].reading, "ねこがはしった。");
    assert!(split.lines.iter().all(|l| l.round_trips()));
    assert_eq!(split.bunsetsu, 3);
    let by_id = |id: &str| sentences.iter().find(|s| s.sent_id == id).unwrap();
    assert_eq!(typed_line(by_id("missing")).unwrap_err(), Exclusion::MissingReading);
    assert_eq!(typed_line(by_id("untypable")).unwrap_err(), Exclusion::Untypable);
}
