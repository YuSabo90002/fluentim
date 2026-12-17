//! INTENT SC4, E7, E12, C11 (M010 T001): the marginal judgment in the input
//! machine. Under `Judgment::Marginal` the leading run of segments whose
//! statistic reaches `rho[min(d, 3)]` flushes with no `hold`, the last
//! segment never flushes implicitly, depth is counted as `hold` is (`eng`, or
//! `stable_counts` with `stable_k > 1`), and the margin judgment flushes as
//! before whatever the statistic says.

mod support;

use fluentim_input::{InputConfig, InputMachine, Punct};
use fluentim_rule::{Judge, Judgment, RuleConfig};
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

/// The marginal judgment with thresholds `rho`, boundary stability `k` and
/// `hold` 3 (unused by it).
fn marginal_cfg(rho: [f64; 4], k: u32) -> InputConfig {
    let mut c = config(Punct::Attach, k, 3);
    c.rule = RuleConfig { judgment: Judgment::Marginal, rho, ..c.rule };
    c
}

/// Types `keys` without judging, then applies one judgment.
fn one_judgment(m: &mut InputMachine, j: &mut Mock, keys: &str) -> String {
    type_keys(m, keys);
    assert_eq!(judge_once(m, j), Some(true));
    m.take_commit()
}

/// The leading met run flushes with no `hold`: hold 3 would flush nothing
/// with three segments, the marginal judgment flushes all but the last.
#[test]
fn leading_run_flushes_without_hold() {
    let mut j = words().with_marginals(&[("わたし", 0.95), ("は", 0.95), ("ねこ", 0.95)]);
    let mut m = machine_with(marginal_cfg([0.9; 4], 1));
    assert_eq!(one_judgment(&mut m, &mut j, "watasihaneko"), "私は");
    assert_eq!(m.preedit().text, "〔猫〕");
    // The margin judgment with hold 3 flushes nothing on the same judgment.
    let mut j = words().with_marginals(&[("わたし", 0.95), ("は", 0.95), ("ねこ", 0.95)]);
    let mut m = machine_with(config(Punct::Attach, 1, 3));
    assert_eq!(one_judgment(&mut m, &mut j, "watasihaneko"), "");
}

/// E7: segment i needs `rho[min(d_i, 3)]`; equality meets it. 私 has depth 1
/// (`eng`: 私/は/猫 gives 1, 0, 0).
#[test]
fn e7_threshold_by_depth() {
    let marg = [("わたし", 0.6), ("は", 1.0), ("ねこ", 1.0)];
    let mut m = machine_with(marginal_cfg([0.5, 0.7, 0.0, 0.0], 1));
    assert_eq!(one_judgment(&mut m, &mut words().with_marginals(&marg), "watasihaneko"), "");
    assert_eq!(unbracketed(&m.preedit().text), "私は猫");
    let mut m = machine_with(marginal_cfg([0.5, 0.6, 2.0, 2.0], 1));
    assert_eq!(one_judgment(&mut m, &mut words().with_marginals(&marg), "watasihaneko"), "私は");
    // A held leading segment blocks the segments to its right.
    let marg = [("わたし", 0.1), ("は", 1.0), ("ねこ", 1.0), ("が", 1.0), ("すき", 1.0)];
    let mut m = machine_with(marginal_cfg([0.5; 4], 1));
    assert_eq!(one_judgment(&mut m, &mut words().with_marginals(&marg), "watasihanekogasuki"), "");
}

/// The last segment never flushes implicitly, whatever its statistic.
#[test]
fn last_segment_never_flushes() {
    // Partial readings (わ, た) are unmatched one-char segments with statistic 0.
    let mut j = words().with_marginals(&[("わたし", 1.0)]);
    let mut m = machine_with(marginal_cfg([0.5; 4], 1));
    for c in "watasi".chars() {
        type_settled(&mut m, &mut j, &c.to_string());
        assert_eq!(m.take_commit(), "", "after {c}");
    }
    assert_eq!(m.preedit().text, "〔私〕");
    // Typed on, every segment but the last flushes as it stops being last.
    let mut j = Mock::per_char().with_marginals(&[]);
    j.fallback_marginal = 1.0;
    let mut m = machine_with(marginal_cfg([0.0; 4], 1));
    let (flushed, left) = type_joined(&mut m, &mut j, "aiueo");
    assert_eq!((flushed.as_str(), unbracketed(&left).as_str()), ("あいうえ", "お"));
}

/// C11: with `stable_k = 2` depth counts the segments whose boundaries
/// survived one reflected judgment (`stable_counts`); `stable_k = 1` counts `eng`.
#[test]
fn c11_stable_k_counts_depth() {
    let marg = [("わたし", 1.0), ("は", 1.0), ("ねこ", 1.0)];
    // Depth 0 never meets (rho 2.0), depth 1 or more does.
    let rho = [2.0, 0.5, 0.5, 0.5];
    // K = 1: 私 has depth 1 on the first judgment.
    let mut m = machine_with(marginal_cfg(rho, 1));
    assert_eq!(one_judgment(&mut m, &mut words().with_marginals(&marg), "watasihaneko"), "私");
    // K = 2: nothing survived yet on the first judgment, so every depth is 0.
    let mut m = machine_with(marginal_cfg(rho, 2));
    let mut j = words().with_marginals(&marg);
    type_keys(&mut m, "watasihaneko");
    let t = m.judge_ticket().unwrap();
    let resp = j.judge(&t.request()).unwrap();
    assert!(m.apply_judgment(&t, &resp));
    assert_eq!(m.take_commit(), "");
    // The second reflected judgment of the same boundaries: は survived, 私 has depth 1.
    assert!(m.apply_judgment(&t, &resp));
    assert_eq!(m.take_commit(), "私");
    assert_eq!(m.preedit().text, "〔は猫〕");
}

/// E12: a trailing English spelling (statistic 0.0, as the IME judge gives
/// it) stays held; the segments before it flush.
#[test]
fn e12_trailing_spelling_stays_held() {
    let mut j = Mock::new(&[("わたし", "私", SURE), ("は", "は", SURE), ("まで", "迄", SURE)])
        .with_marginals(&[("わたし", 1.0), ("は", 1.0), ("まで", 1.0)]);
    j.spell_first = vec!["made".to_string()];
    j.spell_marginal = Some(0.0);
    let mut m = machine_with(marginal_cfg([0.5; 4], 1));
    type_keys(&mut m, "watasihamade");
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "私は");
    assert_eq!(unbracketed(&m.preedit().text), "made");
    assert!(j.spelled.last().is_some_and(|s| !s.is_empty()));
}

/// A segment with statistic 1.0 (what the IME judge gives a decided span)
/// flushes even at the strictest thresholds (`rho = [1.0; 4]`, the default).
#[test]
fn e12_decided_spans_flush() {
    assert_eq!(RuleConfig::default().rho, [1.0; 4]);
    let mut j = words().with_marginals(&[("わたし", 1.0), ("は", 1.0), ("ねこ", 0.99)]);
    let mut m = machine_with(marginal_cfg(RuleConfig::default().rho, 1));
    assert_eq!(one_judgment(&mut m, &mut j, "watasihanekoga"), "私は");
    assert_eq!(unbracketed(&m.preedit().text), "猫が");
}

/// A length-bound judgment and a period in the reading flush nothing under
/// the marginal judgment either.
#[test]
fn length_bound_and_period_flush_nothing() {
    let mut j = words().with_marginals(&[("わたし", 1.0), ("は", 1.0), ("ねこ", 1.0)]);
    j.length_bound = true;
    let mut m = machine_with(marginal_cfg([0.0; 4], 1));
    assert_eq!(one_judgment(&mut m, &mut j, "watasihaneko"), "");
    let mut j = Mock::per_char();
    j.fallback_marginal = 1.0;
    let mut m = machine_with(marginal_cfg([0.0; 4], 1));
    assert_eq!(one_judgment(&mut m, &mut j, "aiu."), "");
    assert_eq!(unbracketed(&m.preedit().text), "あいう。");
}

/// N2: the margin judgment flushes exactly as before, whatever the statistic.
#[test]
fn n2_margin_ignores_the_statistic() {
    for keys in ["watasihanekogasukidesu", "amehanekogasukidesuwatasiha", "nekoga,sukidesu.watasi"] {
        for cfg in [config(Punct::Attach, 1, 3), config(Punct::Attach, 2, 1), config(Punct::Count, 1, 2)] {
            let mut plain = words();
            let mut a = machine_with(cfg);
            let want = (type_collect(&mut a, &mut plain, keys), a.preedit());
            for fallback in [0.0, 1.0, f64::NAN] {
                let mut j = words().with_marginals(&[("わたし", 0.0), ("ねこ", 1.0)]);
                j.fallback_marginal = fallback;
                let mut b = machine_with(cfg);
                assert_eq!((type_collect(&mut b, &mut j, keys), b.preedit()), want, "{keys} {fallback}");
            }
        }
    }
}
