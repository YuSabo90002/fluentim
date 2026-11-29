//! sekkai M006 E8 (held-out): `comma = attach|period`, default `attach`. With `period`
//! 「、」 is a period: everything up to it is decided and flushes on the next keystroke
//! (sekkai M001 SC6). `attach` keeps the M005 handling (attached to the preceding
//! segment, not counted). With `punct = count`, `comma = period` wins.

mod support;

use sekkai_input::{Comma, InputConfig, Key, Mode, Punct, SpanKind, is_period_like, parse_comma};
use support::*;

/// Every word is below the threshold: nothing is decided without forcing.
fn unsure() -> Mock {
    Mock::new(&[
        ("きょう", "今日", UNSURE),
        ("は", "は", UNSURE),
        ("いい", "良い", UNSURE),
        ("てんき", "天気", UNSURE),
        ("、", "、", UNSURE),
    ])
}

fn with_comma(punct: Punct, comma: Comma) -> InputConfig {
    InputConfig { comma, ..config(punct, 1, 3) }
}

#[test]
fn default_is_attach_and_parse_takes_only_the_two_values() {
    assert_eq!(Comma::default(), Comma::Attach);
    assert_eq!(InputConfig::default().comma, Comma::Attach);
    assert_eq!(machine().config().comma, Comma::Attach);
    assert_eq!(parse_comma("attach"), Ok(Comma::Attach));
    assert_eq!(parse_comma("period"), Ok(Comma::Period));
    for bad in ["both", "", "Period", " period", "count"] {
        let e = parse_comma(bad).unwrap_err();
        assert!(!e.contains('\n'), "{e}");
        assert!(e.contains("attach") && e.contains("period"), "{e}");
    }
}

/// `comma = period` (with `punct = attach` and `punct = count`): after 「、」 the
/// preedit up to it is all decided, nothing flushes yet, and the next keystroke flushes
/// everything up to the comma; the keystroke starts the new preedit.
#[test]
fn period_decides_up_to_the_comma_and_the_next_key_flushes() {
    for punct in [Punct::Attach, Punct::Count] {
        let mut m = machine_with(with_comma(punct, Comma::Period));
        let mut j = unsure();
        type_settled(&mut m, &mut j, "kyouha");
        assert!(parts(&m.preedit()).iter().all(|(_, k)| *k == SpanKind::Pending), "{punct:?}");

        type_settled(&mut m, &mut j, ",");
        let p = m.preedit();
        assert_eq!(p.text, "今日は、", "{punct:?}");
        assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Decided), "{punct:?}: {p:?}");
        assert_well_formed(&p);
        assert_eq!(m.take_commit(), "", "{punct:?}: the comma itself does not flush");

        assert!(m.handle(Key::Char('i')));
        assert_eq!(m.take_commit(), "今日は、", "{punct:?}");
        assert_eq!(m.preedit().text, "い", "{punct:?}");
        type_settled(&mut m, &mut j, "i");
        assert_eq!(m.take_commit(), "", "{punct:?}");
        assert_eq!(m.preedit().text, "いい", "{punct:?}");
        // The flushed text stays the left context, as after a period.
        assert_eq!(j.requests.last().unwrap().0, "今日は、", "{punct:?}");
    }
}

/// Space after the comma flushes too, as after a period.
#[test]
fn period_space_after_the_comma_flushes() {
    let mut m = machine_with(with_comma(Punct::Attach, Comma::Period));
    let mut j = unsure();
    type_settled(&mut m, &mut j, "kyouha,");
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "今日は、");
    assert_eq!(m.preedit().text, sekkai_input::SPACE.to_string());
}

/// `comma = attach` (the default): the keystroke after 「、」 does not flush up to the
/// comma; with words below the threshold nothing flushes and 「、」 stays attached to
/// the preceding segment (M005; pending segments show as hiragana).
#[test]
fn attach_keeps_the_m005_handling() {
    for cfg in [with_comma(Punct::Attach, Comma::Attach), InputConfig::default()] {
        let mut m = machine_with(cfg);
        let mut j = unsure();
        let out = type_collect(&mut m, &mut j, "kyouha,ii");
        assert!(out.is_empty(), "{out:?}");
        let p = m.preedit();
        assert_eq!(p.text, "きょうは、いい");
        assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Pending), "{p:?}");
        // 「、」 is attached to 「は」, not a segment of its own.
        let texts: Vec<String> = parts(&p).into_iter().map(|(s, _)| s).collect();
        assert_eq!(texts, ["きょう", "は、", "いい"]);
        assert_well_formed(&p);
    }
}

/// `punct = count` with `comma = attach`: 「、」 is a segment of its own and is not
/// forced (M004); with `comma = period` it is (above): period wins.
#[test]
fn count_with_attach_does_not_force_the_comma() {
    let mut m = machine_with(with_comma(Punct::Count, Comma::Attach));
    let mut j = unsure();
    let out = type_collect(&mut m, &mut j, "kyouha,ii");
    assert!(out.is_empty(), "{out:?}");
    let p = m.preedit();
    let texts: Vec<String> = parts(&p).into_iter().map(|(s, _)| s).collect();
    assert_eq!(texts, ["きょう", "は", "、", "いい"]);
    assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Pending), "{p:?}");
}

/// Changing the setting with `set_config` takes effect on the current reading.
#[test]
fn set_config_switches_the_comma_handling() {
    let mut m = machine_with(with_comma(Punct::Attach, Comma::Attach));
    let mut j = unsure();
    type_settled(&mut m, &mut j, "kyouha,");
    assert!(parts(&m.preedit()).iter().all(|(_, k)| *k == SpanKind::Pending));
    let cfg = InputConfig { comma: Comma::Period, ..m.config() };
    m.set_config(cfg);
    settle(&mut m, &mut j);
    assert!(parts(&m.preedit()).iter().all(|(_, k)| *k == SpanKind::Decided), "{:?}", m.preedit());
    assert!(m.handle(Key::Char('i')));
    assert_eq!(m.take_commit(), "今日は、");
}

/// sekkai M006 E8: the full-width comma 「，」. No keystroke puts 「，」 in the reading:
/// the romaji table turns `,` into 「、」 only, the keystrokes are printable ASCII and
/// `handle` returns false for any other character, and the rest of the reading comes
/// from those keystrokes. So the half of E8 about 「，」 is fixed here on the predicate
/// the period forcing uses (`is_period_like`, which `period_end` calls) and on the
/// key path: `Key::Char('，')` goes to the application in both settings and changes
/// neither the preedit nor the flushed text.
#[test]
fn fullwidth_comma_is_period_like_only_with_period() {
    for c in ['、', '，'] {
        assert!(is_period_like(c, Comma::Period), "{c}");
        assert!(!is_period_like(c, Comma::Attach), "{c}");
    }
    for c in ['。', '．'] {
        assert!(is_period_like(c, Comma::Period) && is_period_like(c, Comma::Attach), "{c}");
    }
    for c in ['あ', ',', 'a', '　'] {
        assert!(!is_period_like(c, Comma::Period) && !is_period_like(c, Comma::Attach), "{c}");
    }
}

#[test]
fn fullwidth_comma_key_does_not_enter_the_reading() {
    for comma in [Comma::Attach, Comma::Period] {
        for punct in [Punct::Attach, Punct::Count] {
            let mut m = machine_with(with_comma(punct, comma));
            let mut j = unsure();
            // Empty preedit.
            assert!(!m.handle(Key::Char('，')), "{comma:?} {punct:?}");
            assert!(!m.is_active());
            assert_eq!(m.take_commit(), "");
            // With a preedit.
            type_settled(&mut m, &mut j, "kyouha");
            let before = m.preedit();
            assert!(!m.handle(Key::Char('，')), "{comma:?} {punct:?}");
            assert_eq!(m.preedit(), before, "{comma:?} {punct:?}");
            assert_eq!(m.take_commit(), "", "{comma:?} {punct:?}");
            assert_eq!(m.mode(), Mode::Normal);
            settle(&mut m, &mut j);
            assert_eq!(m.preedit(), before, "{comma:?} {punct:?}");
            assert_eq!(m.take_commit(), "", "{comma:?} {punct:?}");
        }
    }
}
