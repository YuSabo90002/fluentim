//! sekkai M001 SC6, E5: counting `eng` leaves out the rightmost (still typed) segment.

mod support;

use sekkai_rule::{Counting, flush_count, right_counts};
use support::*;

fn words() -> Mock {
    Mock::new(&[
        ("きょう", "今日", SURE),
        ("は", "は", SURE),
        ("いい", "良い", SURE),
        ("てんき", "天気", SURE),
        ("です", "です", SURE),
    ])
}

/// sekkai M001 E5: four segments that all meet the conditions: `eng` counts 2 (= hold - 1)
/// to the right of the first, so it stays; `engall` would count 3 and flush it.
#[test]
fn four_segments_do_not_flush() {
    assert_eq!(right_counts(4, Counting::Eng)[0], 2);
    assert_eq!(right_counts(4, Counting::EngAll)[0], 3);
    assert_eq!(flush_count(&[true; 4], &right_counts(4, Counting::EngAll), 3), 1);
    assert_eq!(flush_count(&[true; 4], &right_counts(4, Counting::Eng), 3), 0);

    let mut m = machine();
    let mut j = words();
    type_keys(&mut m, "kyouhaiitenki");
    settle(&mut m, &mut j);
    assert_eq!(j.requests.len(), 1);
    assert_eq!(j.segments(&j.requests[0].1).len(), 4);
    assert_eq!(m.judge_ticket(), None);
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.preedit().text, "今日は良い天気");
}

/// sekkai M001 E5: five segments: `eng` counts exactly 3 (= hold) to the right of the
/// first, so the first flushes, and only the first.
#[test]
fn five_segments_flush_the_first() {
    assert_eq!(right_counts(5, Counting::Eng)[0], 3);
    assert_eq!(right_counts(5, Counting::Eng)[1], 2);

    let mut m = machine();
    let mut j = words();
    type_keys(&mut m, "kyouhaiitenkidesu");
    settle(&mut m, &mut j);
    assert_eq!(j.requests[0].1, "きょうはいいてんきです");
    assert_eq!(m.take_commit(), "今日");
    assert_eq!(m.preedit().text, "は良い天気です");
    // The rest was judged again with the flushed text as left context: four segments,
    // nothing more flushes.
    assert_eq!(j.requests.last().unwrap(), &("今日".to_string(), "はいいてんきです".to_string()));
    assert_eq!(m.judge_ticket(), None);
}
