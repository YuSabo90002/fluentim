//! sekkai M001 SC6: a period-class character decides every segment up to it; the next
//! keystroke flushes them; BackSpace right after the period edits the last segment
//! (sekkai M006), and removing the period there undoes the forcing.

mod support;

use sekkai_input::{Key, Mode, SpanKind};
use support::*;

/// Every word is below the threshold: nothing would be decided without the period.
fn unsure() -> Mock {
    Mock::new(&[("ねこ", "猫", UNSURE), ("が", "が", UNSURE), ("いる", "居る", UNSURE)])
}

#[test]
fn period_decides_and_the_next_char_flushes() {
    for (key, mark) in [('.', "。"), ('?', "？"), ('!', "！")] {
        let mut m = machine();
        let mut j = unsure();
        type_settled(&mut m, &mut j, "nekogairu");
        let p = m.preedit();
        assert_eq!(p.text, "ねこがいる");
        assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Pending), "{p:?}");

        type_settled(&mut m, &mut j, &key.to_string());
        let p = m.preedit();
        assert_eq!(p.text, format!("猫が居る{mark}"), "{key}");
        assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Decided), "{p:?}");
        assert_well_formed(&p);
        assert_eq!(m.take_commit(), "", "{key}: the period itself does not flush");

        // The next Char flushes everything up to the period; it starts the new preedit.
        assert!(m.handle(Key::Char('k')));
        assert_eq!(m.take_commit(), format!("猫が居る{mark}"), "{key}");
        assert_eq!(m.preedit().text, "k");
        type_settled(&mut m, &mut j, "a");
        assert_eq!(m.preedit().text, "か");
        assert_eq!(m.take_commit(), "");
        assert_eq!(j.requests.last().unwrap().0, format!("猫が居る{mark}"));
    }
}

#[test]
fn space_after_period_flushes_too() {
    let mut m = machine();
    let mut j = unsure();
    type_settled(&mut m, &mut j, "neko.");
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "猫。");
    assert_eq!(m.preedit().text, sekkai_input::SPACE.to_string());
}

#[test]
fn period_forcing_covers_only_up_to_the_period() {
    // Before the period is judged, everything up to it is shown decided.
    let mut m = machine();
    let mut j = unsure();
    type_settled(&mut m, &mut j, "nekoga");
    type_keys(&mut m, ".");
    let p = m.preedit();
    assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Decided), "{p:?}");
    assert_eq!(p.text, "猫が。");
    // Letters typed after the flush are not forced.
    type_settled(&mut m, &mut j, "neko");
    assert_eq!(m.take_commit(), "猫が。");
    let p = m.preedit();
    assert_eq!(p.text, "ねこ");
    assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Pending), "{p:?}");
}

/// sekkai M006 SC1 (PLAN 「計画上の解釈」): after a period everything up to it is
/// decided, so BackSpace right after it opens edit mode on the last segment (the period
/// with the segment it is attached to) and removes nothing. Removing the period there
/// undoes the forcing.
#[test]
fn backspace_after_period_edits_the_last_segment() {
    let mut m = machine();
    let mut j = unsure();
    type_settled(&mut m, &mut j, "nekogairu.");
    let g = m.judge_ticket();
    assert_eq!(g, None);
    assert_eq!(m.preedit().text, "猫が居る。");
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Edit);
    assert_eq!(m.take_commit(), "");
    let p = m.preedit();
    assert_eq!(
        parts(&p),
        [("猫".to_string(), SpanKind::Decided), ("が".to_string(), SpanKind::Decided), ("iru.".to_string(), SpanKind::Romaji)]
    );
    assert_eq!(p.caret, p.text.len());
    assert_mode_well_formed(&m);

    // BackSpace in edit mode removes the period keystroke; nothing is forced any more.
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.preedit().text, "ねこがiru");
    assert!(m.handle(Key::Enter));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.take_commit(), "");
    assert!(m.judge_ticket().is_some());
    settle(&mut m, &mut j);
    let p = m.preedit();
    assert_eq!(p.text, "ねこがいる");
    assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Pending), "{p:?}");
    type_settled(&mut m, &mut j, "k");
    assert_eq!(m.take_commit(), "", "no period left to flush");
    assert_eq!(m.preedit().text, "ねこがいるk");
}
