//! 「preedit の上限 4000 バイト。preedit が上限を超えそうなとき
//! は、左の文節から決定して流し、上限の中に収める。打鍵は失わない。保留が句点まで延びる
//! 長い文（上限の手前まで）は、そのまま全部表示される」.

mod support;

use fluentim_input::{Key, Mode, PREEDIT_MAX_BYTES, SpanKind};
use support::*;

/// Every character its own held segment (surface = reading): only the limit flushes.
fn held() -> Mock {
    Mock::new(&[])
}

#[test]
fn the_limit_is_4000_bytes() {
    assert_eq!(PREEDIT_MAX_BYTES, 4000);
}

/// At every point of a long keystroke sequence the preedit is at most 4000 bytes, and
/// what flushed followed by the preedit (without its 〔〕) is everything typed; judged after every
/// keystroke.
#[test]
fn long_input_judged_stays_under_the_limit_and_loses_nothing() {
    let mut m = machine();
    let mut j = held();
    let mut out = String::new();
    let mut flushed_any = false;
    for i in 1..=1600 {
        for c in ['k', 'a'] {
            m.handle(Key::Char(c));
            let t = m.take_commit();
            flushed_any |= !t.is_empty();
            out.push_str(&t);
            settle(&mut m, &mut j);
            let t = m.take_commit();
            flushed_any |= !t.is_empty();
            out.push_str(&t);
            let p = m.preedit();
            assert!(p.text.len() <= PREEDIT_MAX_BYTES, "{} bytes after {i}", p.text.len());
            let typed = "か".repeat(if c == 'a' { i } else { i - 1 });
            let tail = if c == 'k' { "k" } else { "" };
            assert_eq!(format!("{out}{}", unbracketed(&p.text)), format!("{typed}{tail}"));
        }
    }
    assert!(flushed_any);
    assert!(m.preedit().text.len() > PREEDIT_MAX_BYTES - 6, "the preedit is kept full");
    assert_well_formed(&m.preedit());
}

/// The same without any judgment back: the hiragana flushes from the left.
#[test]
fn long_input_unjudged_stays_under_the_limit_and_loses_nothing() {
    let mut m = machine();
    let mut out = String::new();
    for i in 1..=1500 {
        type_keys(&mut m, "ka");
        out.push_str(&m.take_commit());
        let p = m.preedit();
        assert!(p.text.len() <= PREEDIT_MAX_BYTES);
        assert_eq!(format!("{out}{}", unbracketed(&p.text)), "か".repeat(i));
    }
    assert!(!out.is_empty());
    m.commit_all();
    out.push_str(&m.take_commit());
    assert_eq!(out, "か".repeat(1500));
}

/// A long sentence held up to its period, under the limit, is shown whole and nothing
/// flushes until the next keystroke.
#[test]
fn a_long_sentence_up_to_the_period_is_shown_whole() {
    let mut m = machine();
    let mut j = held();
    let n = 1300;
    let keys = format!("{}.", "ka".repeat(n));
    let mut out = String::new();
    for c in keys.chars() {
        m.handle(key_of(c));
        out.push_str(&m.take_commit());
        settle(&mut m, &mut j);
        out.push_str(&m.take_commit());
    }
    assert_eq!(out, "", "nothing flushes under the limit");
    let p = m.preedit();
    let whole = format!("{}。", "か".repeat(n));
    assert!(whole.len() <= PREEDIT_MAX_BYTES);
    assert_eq!(p.text, whole);
    assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Decided));
    assert_well_formed(&p);
    // The next keystroke flushes up to the period.
    m.handle(Key::Char('a'));
    assert_eq!(m.take_commit(), whole);
}

/// Edit mode under the limit flushes nothing; an edit that would pass the limit ends
/// the edit first, then the left flushes; nothing is lost.
#[test]
fn edit_mode_and_the_limit() {
    let mut m = edit_machine();
    let mut j = held();
    let n = 1330;
    // Decided up to the period, 3993 bytes.
    type_settled(&mut m, &mut j, &format!("{}.", "ka".repeat(n)));
    let mut out = m.take_commit();
    assert_eq!(out, "");
    assert!(m.handle(Key::Convert));
    settle(&mut m, &mut j);
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Edit);
    assert_eq!(m.take_commit(), "");
    let mut flushed_in_edit = false;
    // Spaces at the caret: each adds 3 bytes.
    for _ in 0..10 {
        let before = m.preedit().text.len();
        m.handle(Key::Space);
        let t = m.take_commit();
        if !flushed_in_edit && before + 3 <= PREEDIT_MAX_BYTES {
            assert_eq!(t, "", "under the limit nothing flushes");
            assert_eq!(m.mode(), Mode::Edit);
        } else if !flushed_in_edit {
            assert!(!t.is_empty(), "over the limit the left flushes");
            assert_eq!(m.mode(), Mode::Normal, "the edit ends first");
            flushed_in_edit = true;
        }
        out.push_str(&t);
        settle(&mut m, &mut j);
        out.push_str(&m.take_commit());
        assert!(m.preedit().text.len() <= PREEDIT_MAX_BYTES);
        assert_mode_well_formed(&m);
    }
    assert!(flushed_in_edit);
    m.commit_all();
    out.push_str(&m.take_commit());
    assert_eq!(out.chars().filter(|&c| c == '\u{3000}').count(), 10);
    let typed: String = out.chars().filter(|&c| c != '\u{3000}').collect();
    assert_eq!(typed, format!("{}。", "か".repeat(n)));
}
