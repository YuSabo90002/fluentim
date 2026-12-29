//! `capital_spans`: the English words capitals mark in a letter run (owner ruling
//! 2026-12-28 「2」, docs/capital-english-plan.md), with and without word starts from a
//! conversion.

use fluentim_input::capital_spans;

fn none(_: &str) -> Option<Vec<usize>> {
    None
}

/// The marked words of `run`, as text.
fn marked<'a>(run: &'a str, starts: &dyn Fn(&str) -> Option<Vec<usize>>) -> Vec<&'a str> {
    capital_spans(run, false, &[], starts).into_iter().map(|(a, b)| &run[a..b]).collect()
}

#[test]
fn lowercase_marks_nothing() {
    for run in ["kyouhatest", "googletokeiyakusuru", "takahashi"] {
        assert!(marked(run, &none).is_empty(), "{run}");
    }
}

#[test]
fn a_capitalized_word_is_english_to_the_end() {
    for run in ["Tokyo", "Takahashi", "I", "KeyBoard", "HTTPserver", "Plan", "Snake"] {
        assert_eq!(marked(run, &none), [run], "{run}");
    }
}

#[test]
fn japanese_starts_after_capitals_and_a_lone_capital() {
    assert_eq!(marked("AInituite", &none), ["AI"]);
    assert_eq!(marked("OKdesu", &none), ["OK"]);
    assert_eq!(marked("MsaizunoTshatsu", &none), ["M", "T"]);
    assert_eq!(marked("kyouhaMsaizu", &none), ["M"]);
    assert_eq!(marked("kyouhaA", &none), ["A"]);
    assert_eq!(marked("Xnitoukousuru", &none), ["X"]);
    assert_eq!(marked("kyouhaXnitoukousuru", &none), ["X"]);
    assert_eq!(marked("Xkaratoukousuru", &none), ["X"]);
    assert_eq!(marked("Nnitoukousuru", &none), ["N"]);
    assert_eq!(marked("PlanBdeiku", &none), ["PlanB"]);
    assert_eq!(marked("TypeAnohou", &none), ["TypeA"]);
}

#[test]
fn without_word_starts_a_lone_particle_or_a_longer_rest() {
    assert_eq!(marked("Tanakaga", &none), ["Tanaka"]);
    assert_eq!(marked("Tokyonisumu", &none), ["Tokyo"]);
    // はし is not a particle alone and has fewer than three kana.
    assert_eq!(marked("Takahashi", &none), ["Takahashi"]);
}

#[test]
fn word_starts_choose_the_particle() {
    // 高橋|は|走っ|た: words start at 0, 4, 5 and 8 of たかはしははしった.
    let takahashi = |r: &str| (r == "たかはしははしった").then(|| vec![0, 4, 5, 8]);
    assert_eq!(marked("Takahashihahashitta", &takahashi), ["Takahashi"]);
    // 木下|です: one word up to です, so no cut at の.
    let kinoshita = |r: &str| (r == "きのしたです").then(|| vec![0, 4]);
    assert_eq!(marked("Kinoshitadesu", &kinoshita), ["Kinoshita"]);
}

#[test]
fn unfinished_romaji_at_the_end_is_allowed_when_open() {
    assert_eq!(capital_spans("Tokyonisumu", true, &[], &none), [(0, 5)]);
    assert_eq!(capital_spans("Tshats", true, &[], &none), [(0, 1)]);
}

#[test]
fn lowercase_english_words_after_the_cut_do_not_keep_it_from_japanese() {
    // `github` and `push` found from the lowercase spelling.
    let english = [(0, 6), (8, 12)];
    let run = "Githubnipushsuru";
    let got: Vec<&str> = capital_spans(run, false, &english, &none).into_iter().map(|(a, b)| &run[a..b]).collect();
    assert_eq!(got, ["Github"]);
}
