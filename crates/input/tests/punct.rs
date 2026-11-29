//! sekkai M005 SC7, E9, E10: punctuation is attached to the preceding segment, flushes
//! with it and does not count as an input segment to the right; punctuation with no
//! preceding segment in the preedit flushes at once.

mod support;

use sekkai_input::{Key, Punct, SpanKind};
use support::*;

/// The engine makes 「、」 a segment of its own.
fn alone() -> Mock {
    Mock::new(&[
        ("きょう", "今日", SURE),
        ("は", "は", SURE),
        ("いい", "良い", SURE),
        ("てんき", "天気", SURE),
        // While 「てんき」 is typed, 「てん」 stays one segment.
        ("てん", "点", SURE),
        ("です", "です", SURE),
        ("ね", "ね", SURE),
        ("ねこ", "猫", SURE),
        ("、", "、", SURE),
        ("。", "。", SURE),
    ])
}

/// The engine puts 「、」 at the head of the next segment.
fn at_head() -> Mock {
    Mock::new(&[
        ("きょう", "今日", SURE),
        ("は", "は", SURE),
        ("、いい", "、良い", SURE),
        ("いい", "良い", SURE),
        ("てんき", "天気", SURE),
        ("です", "です", SURE),
        ("ね", "ね", SURE),
    ])
}

fn texts(m: &sekkai_input::InputMachine) -> Vec<String> {
    parts(&m.preedit()).into_iter().map(|(s, _)| s).collect()
}

/// Types `keys`, checking after every keystroke that no 「、」 or 「。」 is alone at
/// the head of the preedit, then flushes with Enter. Returns the flushed pieces.
fn run(m: &mut sekkai_input::InputMachine, j: &mut Mock, keys: &str) -> Vec<String> {
    let mut out = Vec::new();
    for c in keys.chars() {
        out.extend(type_collect(m, j, &c.to_string()));
        let p = m.preedit();
        assert_well_formed(&p);
        assert!(!p.text.starts_with(['、', '。', '？', '！']), "after {c}: {p:?}");
    }
    m.handle(Key::Enter);
    let t = m.take_commit();
    if !t.is_empty() {
        out.push(t);
    }
    out
}

/// sekkai M005 E9: 「、、」 and 「、。」 all attach to the preceding segment and flush
/// with it.
#[test]
fn consecutive_punctuation_attaches_to_the_preceding_segment() {
    for k in [1, 3] {
        let mut m = machine_with(config(Punct::Attach, k, 3));
        let mut j = alone();
        type_settled(&mut m, &mut j, "kyouha,,");
        assert_eq!(texts(&m), ["今日", "は、、"], "k={k}");
        let pieces = run(&mut m, &mut j, "iitenkidesune");
        assert_eq!(pieces, ["今日", "は、、", "良い天気ですね"], "k={k}");
        assert_eq!(pieces.concat(), "今日は、、良い天気ですね");

        let mut m = machine_with(config(Punct::Attach, k, 3));
        let mut j = alone();
        type_settled(&mut m, &mut j, "kyouha,.");
        let p = m.preedit();
        assert_eq!(parts(&p), [("今日".to_string(), SpanKind::Decided), ("は、。".to_string(), SpanKind::Decided)], "k={k}");
        assert_eq!(m.take_commit(), "");
        // The keystroke after the period flushes everything up to it, 「、。」 included.
        assert!(m.handle(Key::Char('n')));
        assert_eq!(m.take_commit(), "今日は、。", "k={k}");
        assert_eq!(m.preedit().text, "n");
    }
    // M004 (`count`): the engine's own segments.
    let mut m = machine_with(config(Punct::Count, 1, 3));
    let mut j = alone();
    type_settled(&mut m, &mut j, "kyouha,.");
    assert_eq!(texts(&m), ["今日", "は", "、", "。"]);
}

/// sekkai M005 E9: right after the preceding segment flushed (after a period, after
/// Enter), 「、」 flushes at once and does not stay in the preedit.
#[test]
fn punctuation_with_nothing_before_it_flushes_at_once() {
    for k in [1, 3] {
        let mut m = machine_with(config(Punct::Attach, k, 3));
        let mut j = alone();
        type_settled(&mut m, &mut j, "neko.");
        assert!(m.handle(Key::Char(',')));
        assert_eq!(m.take_commit(), "猫。、", "k={k}");
        assert_eq!(m.preedit().text, "");
        assert!(!m.is_active());
        assert_eq!(m.judge_ticket(), None);

        let mut m = machine_with(config(Punct::Attach, k, 3));
        let mut j = alone();
        type_settled(&mut m, &mut j, "neko");
        m.handle(Key::Enter);
        assert_eq!(m.take_commit(), "猫");
        type_settled(&mut m, &mut j, ",");
        assert_eq!(m.take_commit(), "、", "k={k}");
        assert_eq!(m.preedit().text, "");
        // The flushed 「、」 is in the left context of the next judgment.
        type_settled(&mut m, &mut j, "neko");
        assert_eq!(j.requests.last().unwrap(), &("猫、".to_string(), "ねこ".to_string()));
        assert_eq!(m.take_commit(), "");
    }
}

/// sekkai M005 E9 with sekkai M001 SC6: 「！？」: the keystroke after 「！」 flushes up to
/// it, then 「？」 has no preceding segment and flushes at once.
#[test]
fn exclamation_then_question() {
    for k in [1, 3] {
        let mut m = machine_with(config(Punct::Attach, k, 3));
        let mut j = alone();
        type_settled(&mut m, &mut j, "neko!");
        assert_eq!(m.preedit().text, "猫！");
        assert_eq!(m.take_commit(), "");
        assert!(m.handle(Key::Char('?')));
        assert_eq!(m.take_commit(), "猫！？", "k={k}");
        assert_eq!(m.preedit().text, "");
        let pieces = run(&mut m, &mut j, "neko");
        assert_eq!(pieces, ["猫"]);
    }
}

/// sekkai M005 SC7 (a): a 「、」-only segment of the response is not counted as an input
/// segment to the right with `attach`; with `count` it is, and 「今日」 flushes.
#[test]
fn a_comma_segment_is_not_counted() {
    for k in [1, 3] {
        let mut m = machine_with(config(Punct::Attach, k, 3));
        let mut j = alone();
        let pieces = run_no_enter(&mut m, &mut j, "kyouha,iitenki");
        assert_eq!(pieces, Vec::<String>::new(), "k={k}");
        assert_eq!(texts(&m), ["今日", "は、", "良い", "天気"], "k={k}");
        assert_eq!(j.segments(&j.requests.last().unwrap().1).len(), 5);

        let mut m = machine_with(config(Punct::Count, k, 3));
        let mut j = alone();
        let pieces = run_no_enter(&mut m, &mut j, "kyouha,iitenki");
        assert_eq!(pieces, ["今日"], "k={k}");
        assert_eq!(texts(&m), ["は", "、", "良い", "天気"], "k={k}");
    }
}

/// sekkai M005 SC7 (b): when the preceding segment flushes, 「、」 flushes with it and
/// does not stay alone in the preedit after 「今日は、」, whether the engine makes it a
/// segment of its own or puts it at the head of the next segment.
#[test]
fn a_comma_flushes_with_the_preceding_segment() {
    for k in [1, 3] {
        for mock in [alone as fn() -> Mock, at_head] {
            let mut m = machine_with(config(Punct::Attach, k, 3));
            let mut j = mock();
            let pieces = run_no_enter(&mut m, &mut j, "kyouha,iitenkidesune");
            assert_eq!(pieces.concat(), "今日は、", "k={k}");
            assert_eq!(pieces.last().unwrap(), "は、", "k={k}");
            assert_eq!(m.preedit().text, "良い天気ですね", "k={k}");
            m.handle(Key::Enter);
            assert_eq!(pieces.concat() + &m.take_commit(), "今日は、良い天気ですね");
        }
    }
    // M004 (`count`) with the comma at the head of the next segment: 「、」 stays.
    let mut m = machine_with(config(Punct::Count, 1, 3));
    let mut j = at_head();
    let pieces = run_no_enter(&mut m, &mut j, "kyouha,iitenkidesune");
    assert_eq!(pieces.concat(), "今日は");
    assert!(m.preedit().text.starts_with('、'), "{:?}", m.preedit());
}

fn run_no_enter(m: &mut sekkai_input::InputMachine, j: &mut Mock, keys: &str) -> Vec<String> {
    let mut out = Vec::new();
    for c in keys.chars() {
        out.extend(type_collect(m, j, &c.to_string()));
        assert_well_formed(&m.preedit());
    }
    out
}
