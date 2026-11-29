//! sekkai M006 E7 (held-out): 「選び直しは、その入力中だけ使う。候補表示中に別の候補を選んで
//! 承認した文節は、`reselected` の保留理由として今の preedit の中でだけ使う。流した時点で
//! 忘れ、ファイルにもログにも残さない。`reselected = false` のときは使わない」.
//!
//! After INTENT Corrections C4 (E6 「その候補まで流す」) and C5 (E7 unchanged), approving
//! a candidate with a character flushes the segment at once, so it is forgotten at the
//! approval: a later segment with the same reading is never held for `reselected`, and
//! `reselected = true` behaves as `reselected = false`.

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

/// 「かき」 converted, candidate `pick` selected and approved by typing 「kakiwota」 on:
/// the first keystroke flushes the selected candidate at once (returned), the preedit
/// then reads 「かき」「を」「た」, not judged yet.
fn approved_then_same_reading(reselected: bool, pick: usize) -> (InputMachine, Mock, String) {
    let mut m = machine_with(cfg(reselected));
    let mut j = words();
    type_settled(&mut m, &mut j, "kaki");
    assert_eq!(m.take_commit(), "");
    m.handle(Key::Convert);
    assert!(m.select_candidate(pick));
    type_keys(&mut m, "kakiwota");
    assert_eq!(m.mode(), Mode::Normal);
    let flushed = m.take_commit();
    assert_eq!(m.preedit().text, "かきをた");
    (m, j, flushed)
}

/// The approval flushes the reselected segment at once; the later 「かき」 is not held
/// for `reselected` (it flushes as with `reselected = false`).
#[test]
fn e7_reselected_segment_flushes_at_the_approval_and_holds_nothing() {
    let mut results = Vec::new();
    for reselected in [true, false] {
        let (mut m, mut j, flushed) = approved_then_same_reading(reselected, 1);
        assert_eq!(flushed, "牡蠣", "reselected = {reselected}");
        assert_eq!(judge_once(&mut m, &mut j), Some(true));
        // The flushed segment is not in the judgment any more.
        assert_eq!(j.requests.last().unwrap().1, "かきをた");
        assert!(j.fixed.last().unwrap().is_empty());
        let commit = m.take_commit();
        results.push((commit.clone(), m.preedit()));
        assert_eq!(commit, "柿", "reselected = {reselected}: the same reading is not held");
    }
    assert_eq!(results[0], results[1], "reselected = true behaves as reselected = false");
}

/// The judged candidate approved: the same, nothing is held.
#[test]
fn e7_judged_candidate_is_not_a_reselection() {
    for reselected in [true, false] {
        let (mut m, mut j, flushed) = approved_then_same_reading(reselected, 0);
        assert_eq!(flushed, "柿");
        assert_eq!(judge_once(&mut m, &mut j), Some(true));
        assert_eq!(m.take_commit(), "柿", "reselected = {reselected}");
    }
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
        assert_eq!(m.take_commit(), "牡蠣");
        clear(&mut m);
        assert_eq!(m.take_commit(), "を");
        type_keys(&mut m, "kakiwota");
        assert_eq!(judge_once(&mut m, &mut j), Some(true));
        assert_eq!(m.take_commit(), "柿");
        assert!(j.fixed.last().unwrap().is_empty());
    }
}
