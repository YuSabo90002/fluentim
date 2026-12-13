//! E8 plumbing: while every judgment is length bound (`Response.length_bound`),
//! typing never flushes implicitly, and Enter still commits what was typed.

mod support;

use fluentim_input::Key;
use support::*;

fn words(length_bound: bool) -> Mock {
    let mut j = Mock::new(&[
        ("わたし", "私", SURE),
        ("は", "は", SURE),
        ("ねこ", "猫", SURE),
        ("が", "が", SURE),
        ("すき", "好き", SURE),
        ("です", "です", SURE),
    ]);
    j.length_bound = length_bound;
    j
}

const KEYS: &str = "watasihanekogasukidesuwatasihanekogasukidesu";

#[test]
fn length_bound_never_flushes_implicitly() {
    // Without the bound the same typing flushes (the words are all sure).
    let mut m = machine();
    let mut j = words(false);
    assert!(!type_collect(&mut m, &mut j, KEYS).is_empty());

    let mut m = machine();
    let mut j = words(true);
    for c in KEYS.chars() {
        type_settled(&mut m, &mut j, &c.to_string());
        assert_eq!(m.take_commit(), "", "flushed after {c}");
    }
    let text = m.preedit().text;
    assert_eq!(unbracketed(&text), "私は猫が好きです私は猫が好きです");
    assert!(text.starts_with('〔'), "every segment is held: {text}");
    assert_mode_well_formed(&m);

    // Enter commits the reading as shown.
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "私は猫が好きです私は猫が好きです");
    assert_eq!(m.preedit().text, "");
}
