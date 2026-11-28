//! sekkai M005 SC4: boundary stability K counts reflected judgments (`apply_judgment`
//! returned true) in coordinates that flushing does not move.

mod support;

use sekkai_input::{InputConfig, Punct};
use sekkai_rule::{Judge, RuleConfig};
use support::*;

fn words() -> Mock {
    Mock::new(&[("ねこ", "猫", SURE), ("が", "が", SURE), ("すき", "好き", SURE), ("です", "です", SURE), ("、", "、", SURE)])
}

/// Each reflected judgment of the same boundaries adds one; with K = 3 the segment to
/// the right counts on the third. Stale results and results that do not cover the
/// reading are not counted.
#[test]
fn counts_reflected_judgments_only() {
    let mut m = machine_with(config(Punct::Attach, 3, 1));
    let mut j = words();
    type_keys(&mut m, "nekogasu");
    let old = m.judge_ticket().unwrap();
    let old_resp = j.judge(&old.request()).unwrap();
    type_keys(&mut m, "ki");
    let t = m.judge_ticket().unwrap();
    assert_eq!(t.reading, "ねこがすき");
    let resp = j.judge(&t.request()).unwrap();
    let mut short = resp.clone();
    short.segments.pop();

    // 1st reflected judgment: survival 0.
    assert!(m.apply_judgment(&t, &resp));
    assert_eq!(m.take_commit(), "");
    // Not reflected: an older reading, a response that does not cover the reading.
    for _ in 0..5 {
        assert!(!m.apply_judgment(&old, &old_resp));
        assert!(!m.apply_judgment(&t, &short));
    }
    assert_eq!(m.take_commit(), "");
    // 2nd: survival 1, still below K - 1.
    assert!(m.apply_judgment(&t, &resp));
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.preedit().text, "猫が好き");
    // 3rd: 「が」 survived two reflected judgments and counts; 「猫」 flushes.
    assert!(m.apply_judgment(&t, &resp));
    assert_eq!(m.take_commit(), "猫");
    assert_eq!(m.preedit().text, "が好き");
}

/// With K = 1 the counts are those of `eng` from the first judgment on.
#[test]
fn k1_is_eng() {
    for cfg in [config(Punct::Attach, 1, 1), InputConfig { rule: RuleConfig { hold: 1, ..RuleConfig::default() }, ..InputConfig::default() }] {
        let mut m = machine_with(cfg);
        let mut j = words();
        type_keys(&mut m, "nekogasuki");
        assert_eq!(judge_once(&mut m, &mut j), Some(true));
        assert_eq!(m.take_commit(), "猫");
    }
}

/// The re-judgment requested without a keystroke after a flush counts when reflected,
/// and the shorter reading after the flush does not change the correspondence.
#[test]
fn the_rejudgment_after_a_flush_counts() {
    let mut m = machine_with(config(Punct::Attach, 2, 1));
    let mut j = words();
    type_keys(&mut m, "nekoga");
    assert_eq!(judge_once(&mut m, &mut j), Some(true)); // 猫 0, が 0
    type_keys(&mut m, "sukidesu");
    // 猫 1, が 1, 好き 0, です 0: 「が」 counts for 「猫」, 「好き」 not yet.
    assert_eq!(judge_once(&mut m, &mut j), Some(true));
    assert_eq!(m.take_commit(), "猫");
    assert_eq!(m.preedit().text, "が好きです");
    // No keystroke: the machine asks again for the shorter reading.
    let t = m.judge_ticket().unwrap();
    assert_eq!(t.reading, "がすきです");
    let resp = j.judge(&t.request()).unwrap();
    // が 2, 好き 1, です 1: 「好き」 now counts for 「が」.
    assert!(m.apply_judgment(&t, &resp));
    assert_eq!(m.take_commit(), "が");
    assert_eq!(m.preedit().text, "好きです");
}

/// A comma attached to a segment extends its end but does not reset its count.
#[test]
fn an_attached_comma_keeps_the_count() {
    let mut m = machine_with(config(Punct::Attach, 3, 1));
    let mut j = words();
    type_keys(&mut m, "nekoga");
    assert_eq!(judge_once(&mut m, &mut j), Some(true)); // が 0
    type_keys(&mut m, ",");
    assert_eq!(judge_once(&mut m, &mut j), Some(true)); // が、 1
    assert_eq!(m.preedit().text, "猫が、");
    type_keys(&mut m, "suki");
    assert_eq!(judge_once(&mut m, &mut j), Some(true)); // が、 2: counts for 猫
    assert_eq!(m.take_commit(), "猫");
    assert_eq!(m.preedit().text, "が、好き");
}

/// `set_config` keeps the counts.
#[test]
fn set_config_keeps_the_count() {
    let mut m = machine_with(config(Punct::Attach, 3, 1));
    let mut j = words();
    type_keys(&mut m, "nekogasuki");
    let t = m.judge_ticket().unwrap();
    let resp = j.judge(&t.request()).unwrap();
    assert!(m.apply_judgment(&t, &resp)); // 0
    assert!(m.apply_judgment(&t, &resp)); // 1
    assert_eq!(m.take_commit(), "");
    let mut cfg = m.config();
    cfg.rule.strong_nats = 1.0;
    m.set_config(cfg);
    assert!(!m.apply_judgment(&t, &resp));
    // The re-request under the new configuration is the third reflected judgment.
    assert_eq!(judge_once(&mut m, &mut j), Some(true));
    assert_eq!(m.take_commit(), "猫");
}
