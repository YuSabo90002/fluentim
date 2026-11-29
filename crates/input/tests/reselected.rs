//! sekkai M006 E7 (held-out): 「選び直しは、その入力中だけ使う。候補表示中に別の候補を選んで
//! 承認した文節は、`reselected` の保留理由として今の preedit の中でだけ使う。流した時点で
//! 忘れ、ファイルにもログにも残さない。`reselected = false` のときは使わない」.

mod support;

use sekkai_input::{InputConfig, InputMachine, Key, Mode, Punct};
use sekkai_rule::Conditions;
use support::*;

/// Every segment clears the threshold; かき is 柿 with 牡蠣 as the other surface.
fn words() -> Mock {
    let mut j = Mock::new(&[("かき", "柿", SURE)]).with_alts(&[("かき", "牡蠣")]);
    j.fallback_margin = SURE;
    j
}

/// Hold 1, counting engine segments, `reselected` on or off.
fn cfg(reselected: bool) -> InputConfig {
    let mut c = config(Punct::Count, 1, 1);
    c.rule.conditions = Conditions { reselected, ..Conditions::default() };
    c
}

/// 「かき」 converted, candidate `pick` selected and approved by typing on: the preedit
/// then reads 「かき」(approved) 「かき」「を」「た」, not judged yet.
fn approved_then_same_reading(reselected: bool, pick: usize) -> (InputMachine, Mock) {
    let mut m = machine_with(cfg(reselected));
    let mut j = words();
    type_settled(&mut m, &mut j, "kaki");
    assert_eq!(m.take_commit(), "");
    m.handle(Key::Convert);
    assert!(m.select_candidate(pick));
    type_keys(&mut m, "kakiwota");
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.take_commit(), "");
    (m, j)
}

#[test]
fn e7_reselected_reading_holds_while_the_segment_is_in_the_preedit() {
    let (mut m, mut j) = approved_then_same_reading(true, 1);
    assert_eq!(judge_once(&mut m, &mut j), Some(true));
    // The approved 牡蠣 flushes by the rule; the other かき is held for `reselected`.
    assert_eq!(m.take_commit(), "牡蠣");
    assert!(m.preedit().text.starts_with("かき"), "{:?}", m.preedit());
}

#[test]
fn e7_reselected_off_does_not_hold() {
    let (mut m, mut j) = approved_then_same_reading(false, 1);
    assert_eq!(judge_once(&mut m, &mut j), Some(true));
    assert_eq!(m.take_commit(), "牡蠣柿");
}

#[test]
fn e7_judged_candidate_is_not_a_reselection() {
    let (mut m, mut j) = approved_then_same_reading(true, 0);
    assert_eq!(judge_once(&mut m, &mut j), Some(true));
    assert_eq!(m.take_commit(), "柿柿");
}

/// Once the approved segment flushed, its reading no longer holds anything.
#[test]
fn e7_forgotten_once_flushed() {
    let (mut m, mut j) = approved_then_same_reading(true, 1);
    judge_once(&mut m, &mut j);
    assert_eq!(m.take_commit(), "牡蠣");
    // The re-judgment after the flush.
    assert_eq!(judge_once(&mut m, &mut j), Some(true));
    assert_eq!(m.take_commit(), "柿");
}

/// commit_all (and reset) forget it too; nothing carries over to the next input.
#[test]
fn e7_forgotten_after_commit_all() {
    for clear in [InputMachine::commit_all, InputMachine::reset] {
        let mut m = machine_with(cfg(true));
        let mut j = words();
        type_settled(&mut m, &mut j, "kaki");
        m.handle(Key::Convert);
        m.select_candidate(1);
        type_keys(&mut m, "wo");
        clear(&mut m);
        assert_eq!(m.take_commit(), "牡蠣を");
        type_keys(&mut m, "kakiwota");
        assert_eq!(judge_once(&mut m, &mut j), Some(true));
        assert_eq!(m.take_commit(), "柿");
    }
}
