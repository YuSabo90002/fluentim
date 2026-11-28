//! sekkai M005 E8: replacing the configuration while the preedit is not empty takes
//! effect from the next judgment; the current preedit is neither flushed nor dropped.

mod support;

use sekkai_input::{InputConfig, Punct};
use sekkai_rule::{Judge, RuleConfig};
use support::*;

fn words() -> Mock {
    Mock::new(&[
        ("きょう", "今日", SURE),
        ("は", "は", SURE),
        ("いい", "良い", SURE),
        ("てんき", "天気", SURE),
        ("です", "です", SURE),
        ("ね", "ね", SURE),
    ])
}

#[test]
fn new_values_apply_from_the_next_judgment() {
    let mut m = machine();
    assert_eq!(m.config(), InputConfig::default());
    assert_eq!(m.config().punct, Punct::Attach);
    assert_eq!(m.config().stable_k.get(), 1);
    let mut j = words();
    type_keys(&mut m, "kyouhaiitenkidesu");
    settle(&mut m, &mut j);
    // 「今日」 flushed and is not taken yet.
    assert_eq!(m.preedit().text, "は良い天気です");
    type_keys(&mut m, "ne");
    let old = m.judge_ticket().unwrap();
    let old_resp = j.judge(&old.request()).unwrap();
    let before = m.preedit();
    let generation = old.generation;

    let new = InputConfig { rule: RuleConfig { hold: 1, right_context: 2, ..RuleConfig::default() }, ..m.config() };
    m.set_config(new);
    assert_eq!(m.config(), new);
    assert_eq!(m.preedit(), before);
    assert_eq!(m.take_commit(), "今日");
    // The judgment requested before the change is dropped.
    assert!(!m.apply_judgment(&old, &old_resp));
    assert_eq!(m.preedit(), before);
    assert_eq!(m.take_commit(), "");
    // A new request for the same reading, with the new values.
    let t = m.judge_ticket().unwrap();
    assert_eq!(t.reading, old.reading);
    assert_ne!(t.generation, generation);
    assert_eq!(t.right_context, 2);
    assert_eq!(t.left_context, old.left_context);
    let resp = j.judge(&t.request()).unwrap();
    assert!(m.apply_judgment(&t, &resp));
    // hold 1: は/良い/天気/です/ね flushes は, 良い, 天気 (hold 3 would flush only は).
    assert_eq!(m.take_commit(), "は良い天気");
    assert_eq!(m.preedit().text, "ですね");
}

#[test]
fn hold_3_without_the_change() {
    let mut m = machine();
    let mut j = words();
    type_keys(&mut m, "kyouhaiitenkidesu");
    settle(&mut m, &mut j);
    type_keys(&mut m, "ne");
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "今日は");
    assert_eq!(m.preedit().text, "良い天気ですね");
}

#[test]
fn the_same_value_does_nothing() {
    let mut m = machine();
    let mut j = words();
    type_keys(&mut m, "kyouhaiitenki");
    let t = m.judge_ticket().unwrap();
    let resp = j.judge(&t.request()).unwrap();
    m.set_config(m.config());
    assert_eq!(m.judge_ticket(), Some(t.clone()));
    assert!(m.apply_judgment(&t, &resp));
    m.set_config(InputConfig::default());
    assert_eq!(m.judge_ticket(), None);
    assert_eq!(m.preedit().text, "今日は良い天気");
}
