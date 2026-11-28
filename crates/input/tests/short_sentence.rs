//! sekkai M001 E4: a short sentence never gets three input segments to the right, so
//! it does not flush on its own even when every segment clears the threshold. In M001
//! it flushes only after a period (on the next keystroke) and on Enter. (The Ctrl+J
//! path, choosing candidates from the left, is ROADMAP M003.)

mod support;

use sekkai_input::{Key, SpanKind};
use support::*;

fn words() -> Mock {
    Mock::new(&[
        ("わたし", "私", SURE),
        ("は", "は", SURE),
        ("ねこ", "猫", SURE),
        ("が", "が", SURE),
        ("すき", "好き", SURE),
        ("。", "。", SURE),
    ])
}

/// (romaji, segments, preedit once judged)
const SENTENCES: &[(&str, usize, &str)] = &[
    ("nekoga", 2, "猫が"),
    ("watasihaneko", 3, "私は猫"),
    ("nekogasuki", 3, "猫が好き"),
    ("watasihanekoga", 4, "私は猫が"),
];

#[test]
fn nothing_flushes_by_itself() {
    for &(keys, n, shown) in SENTENCES {
        let mut m = machine();
        let mut j = words();
        type_settled(&mut m, &mut j, keys);
        assert_eq!(m.take_commit(), "", "{keys}");
        assert_eq!(j.segments(&j.requests.last().unwrap().1).len(), n, "{keys}");
        let p = m.preedit();
        assert_eq!(p.text, shown, "{keys}");
        assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Decided), "{keys}: {p:?}");
    }
}

#[test]
fn period_then_next_keystroke_flushes() {
    for &(keys, _, shown) in SENTENCES {
        let mut m = machine();
        let mut j = words();
        type_settled(&mut m, &mut j, &format!("{keys}."));
        assert_eq!(m.take_commit(), "", "{keys}");
        assert_eq!(m.preedit().text, format!("{shown}。"));
        type_settled(&mut m, &mut j, "s");
        assert_eq!(m.take_commit(), format!("{shown}。"), "{keys}");
        assert_eq!(m.preedit().text, "s");
    }
}

#[test]
fn enter_flushes() {
    for &(keys, _, shown) in SENTENCES {
        let mut m = machine();
        let mut j = words();
        type_settled(&mut m, &mut j, keys);
        assert!(!m.handle(Key::Enter));
        assert_eq!(m.take_commit(), shown, "{keys}");
        assert!(!m.is_active());
    }
}
