//! Loading both pinned models, scoring semantics, and the conversion prompt.

mod support;

use fluentim_runtime::{Activations, Family, KernelChoice, Options, Scored, prompt};

fn scores(s: Scored) -> Vec<f32> {
    match s {
        Scored::Scores(v) => v,
        other => panic!("expected scores, got {other:?}"),
    }
}

fn trie_equals_alone(size: &str) {
    for activations in [Activations::Int8, Activations::F32] {
        trie_equals_alone_with(size, activations);
    }
}

fn trie_equals_alone_with(size: &str, activations: Activations) {
    let mut rt = support::load_with(size, 8, KernelChoice::Auto, activations);
    let size = format!("{size} {}", activations.label());
    let p = prompt("きしゃのきしゃ", "");
    // Shared prefixes, one candidate a prefix of others, a duplicate, an empty one.
    let cands = support::strings(&[
        "記者の汽車",
        "記者の記者",
        "汽車の記者",
        "きしゃの汽車",
        "記者",
        "記者の汽車",
        "",
    ]);
    let together = scores(rt.score(Family::Context, &p, &cands));
    assert_eq!(together.len(), cands.len());
    for (i, c) in cands.iter().enumerate() {
        rt.clear_cache();
        let alone = scores(rt.score(Family::Context, &p, std::slice::from_ref(c)));
        assert_eq!(
            alone[0].to_bits(),
            together[i].to_bits(),
            "{size}: {c:?} alone {} vs in trie {}",
            alone[0],
            together[i]
        );
        assert!(
            alone[0].is_finite() && alone[0] < 0.0,
            "{size}: {c:?} {}",
            alone[0]
        );
    }
    assert_eq!(
        together[0].to_bits(),
        together[5].to_bits(),
        "duplicate candidates"
    );
}

#[test]
fn xsmall_loads_and_scores_trie_as_alone() {
    trie_equals_alone("xsmall");
}

#[test]
fn small_loads_and_scores_trie_as_alone() {
    trie_equals_alone("small");
}

#[test]
fn model_prefers_the_right_conversion() {
    for activations in [Activations::Int8, Activations::F32] {
        let mut rt = support::load_with("xsmall", 8, KernelChoice::Auto, activations);
        let s = scores(rt.score(
            Family::Context,
            &prompt("きょうはいいてんきですね", ""),
            &support::strings(&[
                "今日はいい天気ですね",
                "京はいい天気ですね",
                "今日歯いい天気ですね",
            ]),
        ));
        assert!(s[0] > s[1] && s[0] > s[2], "{} {s:?}", activations.label());
    }
}

#[test]
fn empty_candidate_list() {
    let mut rt = support::load("xsmall", 1, KernelChoice::Auto);
    assert_eq!(
        rt.score(Family::Context, &prompt("あ", ""), &[]),
        Scored::Scores(vec![])
    );
    assert_eq!(
        rt.score(Family::Homophone, &prompt("あ", ""), &[]),
        Scored::Scores(vec![])
    );
}

#[test]
fn candidates_are_cleaned_like_the_prompt() {
    let mut rt = support::load("xsmall", 1, KernelChoice::Auto);
    let p = prompt("あい うえ", "");
    let a = scores(rt.score(
        Family::Context,
        &p,
        &support::strings(&["愛 上", "愛\u{3000}上", "愛\r\n\u{3000}上"]),
    ));
    assert_eq!(a[0].to_bits(), a[1].to_bits());
    assert_eq!(a[0].to_bits(), a[2].to_bits());
}

#[test]
fn options_default() {
    let o = Options::default();
    assert!((1..=8).contains(&o.threads), "{}", o.threads);
    assert_eq!(o.kernel, KernelChoice::Auto);
    assert_eq!(o.activations, Activations::Int8);
    assert_eq!(
        (Activations::Int8.label(), Activations::F32.label()),
        ("int8", "f32")
    );
    // threads == 0 is taken as 1.
    let mut rt = support::load("xsmall", 0, KernelChoice::Scalar);
    let s = scores(rt.score(
        Family::Context,
        &prompt("あ", ""),
        &support::strings(&["亜"]),
    ));
    assert!(s[0].is_finite());
}

#[test]
fn prompt_bytes() {
    const C: &str = "\u{EE02}";
    const I: &str = "\u{EE00}";
    const O: &str = "\u{EE01}";
    // Empty context: no context tag.
    assert_eq!(prompt("きょう", ""), format!("{I}キョウ{O}"));
    // Hiragana → katakana over the whole range, katakana and others untouched.
    assert_eq!(
        prompt("ぁゖゔー・カa1", ""),
        format!("{I}ァヶヴー・カa1{O}")
    );
    // ゝゞ (outside U+3041..=U+3096) stay hiragana.
    assert_eq!(prompt("ゝゞ", ""), format!("{I}ゝゞ{O}"));
    // Spaces → U+3000, CR/LF dropped, in the reading and in the context.
    assert_eq!(
        prompt("あ い\r\nう", "前 の\n文\r"),
        format!("{C}前\u{3000}の文{I}ア\u{3000}イウ{O}")
    );
    // A context that is only CR/LF is empty after cleaning.
    assert_eq!(prompt("あ", "\r\n\n"), format!("{I}ア{O}"));
    // Context longer than 40 characters keeps the last 40 (after cleaning).
    let long: String = "一二三四五六七八九十".repeat(4) + "末尾";
    assert_eq!(long.chars().count(), 42);
    let tail: String = long.chars().skip(2).collect();
    assert_eq!(prompt("あ", &long), format!("{C}{tail}{I}ア{O}"));
    let with_newlines = format!("x\n{long}\r\n");
    assert_eq!(prompt("あ", &with_newlines), format!("{C}{tail}{I}ア{O}"));
    // Exactly 40 characters are kept whole; spaces count after becoming U+3000.
    let forty: String = "あいうえおかきくけこ".repeat(4);
    assert_eq!(prompt("", &forty), format!("{C}{forty}{I}{O}"));
    assert_eq!(
        prompt("", &format!(" {forty}")),
        format!("{C}{forty}{I}{O}")
    );
    assert_eq!(
        prompt("", &format!("{forty} ")),
        format!("{C}{}\u{3000}{I}{O}", &forty[3..])
    );
}
