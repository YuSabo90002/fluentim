//! sekkai M001 SC4, E4, N3: display by character kind, and the left-to-right flush.

mod support;

use sekkai_input::SpanKind::{Decided, Pending, Romaji};
use support::*;

fn words() -> Mock {
    Mock::new(&[
        ("わたし", "私", SURE),
        ("は", "は", SURE),
        ("ねこ", "猫", SURE),
        ("あめ", "雨", UNSURE),
        ("が", "が", SURE),
        ("すき", "好き", SURE),
        ("です", "です", SURE),
    ])
}

fn owned(v: &[(&str, sekkai_input::SpanKind)]) -> Vec<(String, sekkai_input::SpanKind)> {
    v.iter().map(|&(s, k)| (s.to_string(), k)).collect()
}

/// sekkai M001 SC4: decided segments show kanji-kana, held ones hiragana, the romaji
/// tail letters; no marker characters; the spans cover the text without gaps.
#[test]
fn display_by_character_kind() {
    let mut m = machine();
    let mut j = words();
    type_keys(&mut m, "ameganekok");
    settle(&mut m, &mut j);
    let p = m.preedit();
    assert_eq!(p.text, "あめが猫k");
    assert_eq!(parts(&p), owned(&[("あめ", Pending), ("が", Decided), ("猫", Decided), ("k", Romaji)]));
    assert_well_formed(&p);
    // Not yet judged reading is hiragana.
    type_keys(&mut m, "a");
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("あめ", Pending), ("が", Decided), ("猫", Decided), ("か", Pending)]));
    assert_well_formed(&p);
}

/// sekkai M001 SC4, E4: a segment that meets the conditions flushes once three input
/// segments (the rightmost excluded) are to its right; flushes go left to right.
#[test]
fn flushes_left_to_right_with_three_to_the_right() {
    let mut m = machine();
    let mut j = words();
    // 私/は/猫/が/好き/です: eng right counts 4,3,2,1,0,0 -> 私 and は flush.
    type_keys(&mut m, "watasihanekogasukidesu");
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "私は");
    assert_eq!(m.preedit().text, "猫が好きです");
    assert_well_formed(&m.preedit());

    // Typed one keystroke at a time, the same text flushes in the same order.
    let mut m = machine();
    let mut j = words();
    let mut flushed = Vec::new();
    for c in "watasihanekogasukidesu".chars() {
        type_settled(&mut m, &mut j, &c.to_string());
        let t = m.take_commit();
        if !t.is_empty() {
            flushed.push(t);
        }
    }
    assert_eq!(flushed.concat(), "私は");
    assert_eq!(m.preedit().text, "猫が好きです");
}

/// sekkai M001 N3: a leading segment that does not meet the conditions never flushes,
/// however many segments are to its right, and nothing to its right flushes either.
#[test]
fn a_held_leading_segment_blocks_everything() {
    let mut m = machine();
    let mut j = words();
    let keys = "amehanekogasukidesuwatasihanekogasukidesu";
    for c in keys.chars() {
        type_settled(&mut m, &mut j, &c.to_string());
        assert_eq!(m.take_commit(), "", "after {c}");
    }
    let p = m.preedit();
    assert_eq!(p.text, "あめは猫が好きです私は猫が好きです");
    assert_eq!(parts(&p)[0], ("あめ".to_string(), Pending));
    assert_eq!(j.segments(&j.requests.last().unwrap().1).len(), 12);

    // Only the leading ready segment flushes when the second is held.
    let mut m = machine();
    let mut j = words();
    type_keys(&mut m, "watasiameganekosukidesu");
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "私");
    assert_eq!(m.preedit().text, "あめが猫好きです");
}
