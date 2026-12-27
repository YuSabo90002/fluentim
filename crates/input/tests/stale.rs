//! A judgment for an older reading is dropped; one for the current reading applies.

mod support;

use fluentim_input::Key;
use fluentim_rule::Judge;
use support::*;

fn words() -> Mock {
    Mock::new(&[("ねこ", "猫", SURE), ("が", "が", SURE), ("すき", "好き", SURE), ("です", "です", SURE), ("よ", "よ", SURE)])
}

#[test]
fn old_result_is_dropped() {
    let mut m = machine();
    let mut j = words();
    type_keys(&mut m, "neko");
    let old = m.judge_ticket().unwrap();
    let old_resp = j.judge(&old.request()).unwrap();
    // The reading changes before the result comes back.
    type_keys(&mut m, "ga");
    let before = m.preedit();
    assert!(!m.apply_judgment(&old, &old_resp));
    assert_eq!(m.preedit(), before);
    assert_eq!(m.preedit().text, "〔ねこが〕");
    assert_eq!(m.take_commit(), "");

    let cur = m.judge_ticket().unwrap();
    assert!(cur.generation > old.generation);
    assert_eq!(cur.reading, "ねこが");
    let resp = j.judge(&cur.request()).unwrap();
    assert!(m.apply_judgment(&cur, &resp));
    assert_eq!(m.preedit().text, "猫が");
    assert_eq!(m.judge_ticket(), None);
    // Applying the same result twice is harmless.
    assert!(m.apply_judgment(&cur, &resp));
    assert_eq!(m.preedit().text, "猫が");
}

#[test]
fn old_result_does_not_flush() {
    // A result that would flush (five ready segments) arrives after BackSpace changed
    // the reading: dropped, nothing flushes.
    let mut m = machine();
    let mut j = words();
    type_keys(&mut m, "nekogasukidesuyo");
    let old = m.judge_ticket().unwrap();
    let old_resp = j.judge(&old.request()).unwrap();
    // One BackSpace removes よ (one sound).
    m.handle(Key::Backspace);
    assert!(!m.apply_judgment(&old, &old_resp));
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.preedit().text, "〔ねこがすきです〕");

    // The same reading typed again is a new generation: the old ticket stays stale.
    type_keys(&mut m, "yo");
    assert!(!m.apply_judgment(&old, &old_resp));
    assert_eq!(m.take_commit(), "");
    let cur = m.judge_ticket().unwrap();
    assert_eq!(cur.reading, old.reading);
    let resp = j.judge(&cur.request()).unwrap();
    assert!(m.apply_judgment(&cur, &resp));
    assert_eq!(m.take_commit(), "猫");
}
