//! A boundary the judgment decided for the English spelling being typed is not where
//! the English word starts (INTENT C11): `kyouhatest` + Space commits the Japanese
//! left part, then `test `, also when a judgment decided `きょう` alone because the
//! spelling `hates` was cut right after it. Mock judges only; no model.

mod support;

use fluentim_input::{Key, Punct};
use support::*;

/// `きょう` is not decided until the spelling `hates` is cut right after it; then a
/// judgment decides it alone (surface 橋, kept in the preedit by a large hold) with
/// `hates` as the held segment after it (preedit `橋〔hates〕t`). Space flushes 橋, the kana
/// `は` and `test `: the letters `ha` stay Japanese and nothing typed is lost.
#[test]
fn boundary_decided_for_the_spelling_is_not_a_word_start() {
    let mut m = machine_with(config(Punct::Attach, 1, 10));
    // Nothing is decided while the reading is only kana.
    let mut held = Mock::new(&[]);
    type_settled(&mut m, &mut held, "kyouhate");
    assert_eq!(unbracketed(&m.preedit().text), "きょうはて");

    // The spelling `hates` is cut by the judge; the left `きょう` is decided alone.
    let mut j = Mock::new(&[("きょう", "橋", SURE), ("はてs", "はてs", UNSURE)]);
    j.spell_first = vec!["hates".to_string()];
    // `s` is judged once the last `t` follows it (the `t` stays unresolved romaji).
    type_settled(&mut m, &mut j, "st");
    let p = m.preedit();
    assert_eq!(unbracketed(&p.text), "橋hatest", "{p:?}");
    assert!(j.spelled.last().unwrap().iter().any(|s| s.surface == "hates"), "{:?}", j.spelled);
    assert_eq!(m.take_commit(), "");
    assert!(m.is_active());
    assert!(m.handle(Key::Space));
    let out = m.take_commit();
    assert_eq!(out, "橋はtest ");
    assert!(out.ends_with("test ") && !out.contains("hatest"), "{out}");
    assert!(!m.is_active());
}

/// The same keystrokes with no judgment between them: the word is `test` and the left
/// part flushes as hiragana.
#[test]
fn without_judgment_the_word_is_test() {
    let mut m = machine_with(config(Punct::Attach, 1, 10));
    type_keys(&mut m, "kyouhatest");
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "きょうはtest ");
}
