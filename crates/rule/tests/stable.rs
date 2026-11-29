//! Boundary stability K (sekkai M005 SC7, E2).

use std::num::NonZeroU32;

use sekkai_rule::{Bound, Counting, bound, carry_survival, right_counts, stable_counts};

fn k(v: u32) -> NonZeroU32 {
    NonZeroU32::new(v).unwrap()
}

#[test]
fn bound_drops_trailing_punct() {
    let a = bound(0, "きょうは".len(), "きょうは");
    let b = bound(0, "きょうは、".len(), "きょうは、");
    assert_eq!(a, b);
    assert_eq!(a, Bound { start: 0, core_end: 12 });
    assert_eq!(bound(3, 3 + "は、。".len(), "は、。"), Bound { start: 3, core_end: 6 });
    // `・` is not punctuation.
    assert_eq!(bound(0, "きょう・".len(), "きょう・"), Bound { start: 0, core_end: "きょう・".len() });
    assert_ne!(bound(0, "きょう・".len(), "きょう・"), bound(0, "きょう".len(), "きょう"));
    assert_eq!(bound(5, 5 + "、".len(), "、"), Bound { start: 5, core_end: 5 });
}

#[test]
fn carry_survival_counts_same_bounds() {
    let b0 = Bound { start: 0, core_end: 12 };
    let b1 = Bound { start: 12, core_end: 21 };
    let b2 = Bound { start: 21, core_end: 24 };
    assert_eq!(carry_survival(&[], &[b0, b1]), vec![0, 0]);
    assert_eq!(carry_survival(&[(b0, 0), (b1, 4)], &[b0, b1, b2]), vec![1, 5, 0]);
    // Start equal, end different: reset.
    let b1x = Bound { start: 12, core_end: 24 };
    assert_eq!(carry_survival(&[(b0, 2), (b1, 3)], &[b0, b1x]), vec![3, 0]);
    // The surface is not part of the bound: a reading whose surface changed, with the
    // same boundaries, keeps counting; an attached comma does not reset.
    let prev = bound(0, 12, "きょうは");
    let now = bound(0, 15, "きょうは、");
    assert_eq!(carry_survival(&[(prev, 1)], &[now]), vec![2]);
}

#[test]
fn stable_counts_skip_candidate_and_rightmost() {
    // n = 5; with k = 3, segments with survival >= 2 count.
    let survival = [0, 2, 1, 5, 9];
    assert_eq!(stable_counts(&survival, k(3)), vec![2, 1, 1, 0, 0]);
    // The candidate's own count does not matter.
    assert_eq!(stable_counts(&[9, 2, 2, 0], k(3)), stable_counts(&[0, 2, 2, 0], k(3)));
    // The rightmost one never counts.
    assert_eq!(stable_counts(&[0, 0, 100], k(3)), vec![0, 0, 0]);
    assert_eq!(stable_counts(&[], k(3)), Vec::<usize>::new());
    assert_eq!(stable_counts(&[7], k(1)), vec![0]);
    assert_eq!(stable_counts(&[u32::MAX, u32::MAX, u32::MAX], k(u32::MAX)), vec![1, 0, 0]);
}

#[test]
fn stable_one_equals_eng() {
    // Every survival tuple over {0, 1, 2} for n = 0..=6, plus fixed ones up to 8.
    for n in 0..=8usize {
        let tuples: Vec<Vec<u32>> = if n <= 6 {
            (0..3usize.pow(n as u32))
                .map(|mut code| {
                    (0..n)
                        .map(|_| {
                            let d = (code % 3) as u32;
                            code /= 3;
                            d
                        })
                        .collect()
                })
                .collect()
        } else {
            vec![vec![0; n], vec![1; n], (0..n as u32).collect(), (0..n as u32).map(|v| v * 7 % 5).collect(), vec![u32::MAX; n]]
        };
        let eng = right_counts(n, Counting::Eng);
        for s in tuples {
            assert_eq!(stable_counts(&s, k(1)), eng, "n={n} survival={s:?}");
        }
    }
}
