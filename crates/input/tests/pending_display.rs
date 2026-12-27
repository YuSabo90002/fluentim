//! The preedit shows every part as it would flush now (judged segments as their
//! surface, the rest as hiragana) and wraps each run of held segments and not yet
//! judged reading in one 〔…〕 pair. The pairs are display only: what flushes, the
//! commit log and the log events never contain them.

mod support;

use fluentim_input::{FlushTrigger, InputMachine, Key, LogEvent, Mode, PENDING_CLOSE, PENDING_OPEN, PREEDIT_MAX_BYTES, SpanKind};
use support::*;

fn owned(v: &[(&str, SpanKind)]) -> Vec<(String, SpanKind)> {
    v.iter().map(|&(s, k)| (s.to_string(), k)).collect()
}

/// The display pairs are at the expected places: opening and closing alternate, never
/// nested, and each pair sits inside `Pending` spans only (〔 at the start of a span,
/// 〕 at the end of one). Valid when no judged surface contains a bracket itself.
fn assert_pairs(m: &InputMachine) {
    let p = m.preedit();
    assert_mode_well_formed(m);
    let mut open = false;
    for &(s, e, k) in &p.spans {
        let t = &p.text[s..e];
        let opens = t.matches(PENDING_OPEN).count();
        let closes = t.matches(PENDING_CLOSE).count();
        if k != SpanKind::Pending {
            assert!(opens == 0 && closes == 0 && !open, "bracket outside a Pending run in {p:?}");
            continue;
        }
        assert!(opens <= 1 && closes <= 1, "{p:?}");
        if opens == 1 {
            assert!(!open && t.starts_with(PENDING_OPEN), "{p:?}");
            open = true;
        } else {
            assert!(open, "Pending span outside a pair in {p:?}");
        }
        if closes == 1 {
            assert!(t.ends_with(PENDING_CLOSE), "{p:?}");
            open = false;
        }
    }
    assert!(!open, "unclosed pair in {p:?}");
}

/// SC3: with no unresolved romaji at the end, the preedit text is what `commit_all`
/// flushes with the pairs inserted. Consumes the preedit (flushes it).
fn assert_preedit_is_commit_all(m: &mut InputMachine) {
    assert_eq!(m.mode(), Mode::Normal);
    assert_pairs(m);
    let shown = m.preedit().text;
    assert!(!shown.ends_with(|c: char| c.is_ascii_alphabetic()), "romaji tail in {shown}");
    assert_eq!(m.take_commit(), "");
    m.commit_all();
    let out = m.take_commit();
    assert_eq!(unbracketed(&shown), out, "{shown}");
    assert!(!out.contains(PENDING_OPEN) && !out.contains(PENDING_CLOSE), "{out}");
}

/// Words below the threshold: held until a period or the limit.
fn unsure() -> Mock {
    Mock::new(&[("ねこ", "猫", UNSURE), ("が", "が", UNSURE), ("いる", "居る", UNSURE)])
}

/// SC2: a held judged segment shows its judged surface inside 〔 〕.
#[test]
fn held_segment_shows_its_surface_in_brackets() {
    let mut m = machine();
    let mut j = Mock::new(&[("ねこ", "猫", SURE), ("が", "が", SURE), ("いる", "居る", UNSURE)]);
    type_settled(&mut m, &mut j, "nekogairu");
    let p = m.preedit();
    assert_eq!(p.text, "猫が〔居る〕");
    assert_eq!(parts(&p), owned(&[("猫", SpanKind::Decided), ("が", SpanKind::Decided), ("〔居る〕", SpanKind::Pending)]));
    assert_preedit_is_commit_all(&mut m);
}

/// SC2: a not yet judged reading shows as hiragana inside 〔 〕.
#[test]
fn unjudged_reading_shows_hiragana_in_brackets() {
    let mut m = machine();
    type_keys(&mut m, "nekoga");
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("〔ねこが〕", SpanKind::Pending)]));
    assert_preedit_is_commit_all(&mut m);
}

/// SC2, E1: consecutive held segments and a not yet judged reading after them are one
/// pair; a decided segment between held ones splits them into two pairs.
#[test]
fn adjacent_held_and_unjudged_parts_share_one_pair() {
    let mut m = machine();
    let mut j = unsure();
    type_settled(&mut m, &mut j, "nekoga");
    type_keys(&mut m, "iru");
    let p = m.preedit();
    assert_eq!(p.text, "〔猫がいる〕");
    assert_eq!(
        parts(&p),
        owned(&[("〔猫", SpanKind::Pending), ("が", SpanKind::Pending), ("いる〕", SpanKind::Pending)])
    );
    assert_preedit_is_commit_all(&mut m);

    let mut m = machine();
    let mut j = Mock::new(&[("ねこ", "猫", UNSURE), ("が", "が", SURE), ("いる", "居る", UNSURE), ("よ", "よ", UNSURE)]);
    type_settled(&mut m, &mut j, "nekogairuyo");
    let p = m.preedit();
    assert_eq!(p.text, "〔猫〕が〔居るよ〕");
    assert_eq!(
        parts(&p),
        owned(&[
            ("〔猫〕", SpanKind::Pending),
            ("が", SpanKind::Decided),
            ("〔居る", SpanKind::Pending),
            ("よ〕", SpanKind::Pending)
        ])
    );
    assert_preedit_is_commit_all(&mut m);
}

/// SC2, E2: decided segments waiting for their right context have no brackets; with
/// nothing held or unjudged there are none at all; an empty preedit is empty.
#[test]
fn decided_segments_waiting_have_no_brackets() {
    let mut m = machine();
    assert_eq!(m.preedit().text, "");
    assert!(m.preedit().spans.is_empty());
    let mut j = Mock::new(&[("ねこ", "猫", SURE), ("が", "が", SURE), ("いる", "居る", SURE)]);
    type_settled(&mut m, &mut j, "nekogairu");
    let p = m.preedit();
    assert_eq!(p.text, "猫が居る");
    assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Decided), "{p:?}");
    assert_preedit_is_commit_all(&mut m);
}

/// SC2, E4: everything up to a period is decided and shown without brackets; the
/// reading after the flush is bracketed again.
#[test]
fn period_decides_without_brackets() {
    let mut m = machine();
    let mut j = unsure();
    type_settled(&mut m, &mut j, "nekogairu");
    assert_eq!(m.preedit().text, "〔猫が居る〕");
    type_settled(&mut m, &mut j, ".");
    let p = m.preedit();
    assert_eq!(p.text, "猫が居る。");
    assert!(parts(&p).iter().all(|(_, k)| *k == SpanKind::Decided), "{p:?}");
    assert_pairs(&m);
    type_settled(&mut m, &mut j, "neko");
    assert_eq!(m.take_commit(), "猫が居る。");
    assert_eq!(m.preedit().text, "〔猫〕");
    assert_preedit_is_commit_all(&mut m);
}

/// SC2, E3: unresolved romaji at the end goes after the closing 〕.
#[test]
fn romaji_goes_after_the_closing_bracket() {
    let mut m = machine();
    let mut j = unsure();
    type_settled(&mut m, &mut j, "nekoga");
    type_keys(&mut m, "k");
    let p = m.preedit();
    assert_eq!(p.text, "〔猫が〕k");
    assert_eq!(parts(&p).last().unwrap(), &("k".to_string(), SpanKind::Romaji));
    assert_eq!(p.caret, p.text.len());
    assert_pairs(&m);
    // Unjudged reading with romaji.
    let mut m = machine();
    type_keys(&mut m, "kak");
    assert_eq!(m.preedit().text, "〔か〕k");
    assert_pairs(&m);
}

/// SC2: a held word readable both as English and Japanese is held, so it is bracketed,
/// as its judged surface (the kana surface or the spelling).
#[test]
fn held_both_way_word_is_bracketed() {
    for (spell, top) in [(false, "迄"), (true, "made")] {
        let mut m = machine_with(config(fluentim_input::Punct::Attach, 1, 1));
        let mut j = Mock::new(&[("まで", "迄", UNSURE)]);
        if spell {
            j.spell_first = vec!["made".to_string()];
        }
        type_collect(&mut m, &mut j, "made");
        let p = m.preedit();
        assert_eq!(parts(&p), vec![(format!("〔{top}〕"), SpanKind::Pending)], "{spell}");
        assert_preedit_is_commit_all(&mut m);
    }
}

/// SC2: in candidate mode the parts after the selected candidate follow the same rule;
/// the selected candidate is never inside a pair.
#[test]
fn candidate_mode_brackets_the_rest_only() {
    let mut m = machine();
    let mut j = Mock::new(&[("かき", "柿", SURE), ("を", "を", UNSURE), ("たべた", "食べた", SURE)])
        .with_alts(&[("かき", "牡蠣")]);
    type_settled(&mut m, &mut j, "kakiwotabeta");
    assert_eq!(m.preedit().text, "柿〔を〕食べた");
    assert!(m.handle(Key::Convert));
    assert!(m.handle(Key::Convert));
    let p = m.preedit();
    assert_eq!(
        parts(&p),
        owned(&[("牡蠣", SpanKind::Selected), ("〔を〕", SpanKind::Pending), ("食べた", SpanKind::Decided)])
    );
    assert_eq!(p.caret, 0);
    assert_pairs(&m);
    // A held first segment: selected, and the held rest after it has its own pair.
    let mut m = machine();
    let mut j = unsure();
    type_settled(&mut m, &mut j, "nekogairu");
    assert!(m.handle(Key::Convert));
    let p = m.preedit();
    assert_eq!(parts(&p), owned(&[("猫", SpanKind::Selected), ("〔が", SpanKind::Pending), ("居る〕", SpanKind::Pending)]));
    assert_pairs(&m);
    // Enter commits the selected candidate and the rest without brackets.
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "猫が居る");
}

/// SC2: in edit mode the parts before and after the edited segment follow the same rule;
/// a pair never spans across the edited segment.
#[test]
fn edit_mode_brackets_each_side() {
    let mut m = edit_machine();
    let mut j = Mock::new(&[("ねこ", "猫", UNSURE), ("が", "が", SURE), ("いる", "居る", UNSURE)]);
    type_settled(&mut m, &mut j, "nekogairu");
    assert_eq!(m.preedit().text, "〔猫〕が〔居る〕");
    // Candidate mode on 猫, BackSpace edits its range, Right moves to が.
    assert!(m.handle(Key::Convert));
    assert!(m.handle(Key::Backspace));
    assert_eq!(m.mode(), Mode::Edit);
    assert_eq!(parts(&m.preedit())[0], ("ねこ".to_string(), SpanKind::Editing));
    assert_eq!(parts(&m.preedit())[2], ("〔居る〕".to_string(), SpanKind::Pending));
    assert_pairs(&m);
    assert!(m.handle(Key::Right));
    settle(&mut m, &mut j);
    assert_eq!(m.mode(), Mode::Edit);
    let p = m.preedit();
    assert_eq!(
        parts(&p),
        owned(&[("〔猫〕", SpanKind::Pending), ("が", SpanKind::Editing), ("〔居る〕", SpanKind::Pending)])
    );
    assert_eq!(p.caret, "〔猫〕".len());
    assert_pairs(&m);
    assert_eq!(m.take_commit(), "");
    m.commit_all();
    assert_eq!(m.take_commit(), "猫が居る");
}

/// SC3: for scenes without a romaji tail the preedit equals the commit_all text with
/// the pairs inserted, also mixed with decided segments, spaces and a period.
#[test]
fn preedit_equals_commit_all_with_pairs() {
    let words = || {
        Mock::new(&[
            ("きょう", "今日", SURE),
            ("は", "は", UNSURE),
            ("いい", "良い", SURE),
            ("てんき", "天気", UNSURE),
            ("です", "です", SURE),
        ])
    };
    for keys in ["kyou", "kyouha", "kyouhaii", "kyouhaii tenki", "kyouhaiitenkidesu", "kyouha.", "ha ii"] {
        let mut m = machine();
        let mut j = words();
        type_collect(&mut m, &mut j, keys);
        assert_preedit_is_commit_all(&mut m);
        // Not judged yet.
        let mut m = machine();
        type_keys(&mut m, keys);
        assert_preedit_is_commit_all(&mut m);
    }
}

/// The events as text, every field included.
fn event_texts(events: &[LogEvent]) -> String {
    format!("{events:?}")
}

/// SC4, E8, N1: the pairs never reach the committed text, the commit log (left context
/// of the judgments) or the log events, for every flush trigger: judgment, period,
/// Enter, Ctrl+K, a moving key, commit_all, a candidate and the limit.
#[test]
fn brackets_never_reach_the_text_the_log_or_the_events() {
    type Step = fn(&mut InputMachine, &mut Mock);
    let steps: [(FlushTrigger, Step); 8] = [
        (FlushTrigger::Judgment, |m, j| {
            *j = Mock::per_char();
            type_settled(m, j, "nekogairuyo");
        }),
        (FlushTrigger::Period, |m, j| {
            type_settled(m, j, ".k");
        }),
        (FlushTrigger::Enter, |m, _| {
            m.handle(Key::Enter);
        }),
        (FlushTrigger::Approve, |m, j| {
            settle(m, j);
            m.handle(Key::Approve);
        }),
        (FlushTrigger::Move, |m, _| {
            m.handle(Key::Move);
        }),
        (FlushTrigger::CommitAll, |m, _| m.commit_all()),
        (FlushTrigger::Candidate, |m, j| {
            settle(m, j);
            m.handle(Key::Convert);
            m.handle(Key::Approve);
        }),
        (FlushTrigger::Limit, |m, _| {
            type_keys(m, &"ka".repeat(1400));
        }),
    ];
    for (name, step) in steps {
        let mut m = machine();
        let mut j = unsure();
        type_settled(&mut m, &mut j, "nekogairu");
        type_keys(&mut m, "ga");
        assert!(m.preedit().text.contains(PENDING_OPEN), "{name:?}: {}", m.preedit().text);
        step(&mut m, &mut j);
        settle(&mut m, &mut j);
        let mut out = m.take_commit();
        m.commit_all();
        out.push_str(&m.take_commit());
        let events = m.take_log_events();
        assert!(events.iter().any(|e| matches!(e, LogEvent::Flush(f) if f.trigger == name)), "{name:?}: {events:?}");
        for (what, text) in [("committed text", out.clone()), ("log events", event_texts(&events))] {
            assert!(!text.contains(PENDING_OPEN) && !text.contains(PENDING_CLOSE), "{name:?}: {what}: {text}");
        }
        for (left, reading) in &j.requests {
            assert!(!left.contains(PENDING_OPEN) && !left.contains(PENDING_CLOSE), "{name:?}: left context {left}");
            assert!(!reading.contains(PENDING_OPEN) && !reading.contains(PENDING_CLOSE), "{name:?}: reading {reading}");
        }
        assert!(!out.is_empty(), "{name:?}");
    }
}

/// SC6, E5: the limit counts the bytes of the preedit text actually shown (surfaces and
/// brackets included): held segments alternating with decided ones double the bytes of
/// the reading, and the preedit still never passes 4000 bytes; nothing typed is lost.
#[test]
fn limit_counts_the_shown_text_with_held_segments() {
    let mut m = machine();
    let mut j = Mock::new(&[("か", "蚊", UNSURE), ("き", "木", SURE)]);
    let mut out = String::new();
    let mut max = 0;
    for i in 0..600 {
        for c in "kaki".chars() {
            m.handle(Key::Char(c));
            out.push_str(&m.take_commit());
            settle(&mut m, &mut j);
            out.push_str(&m.take_commit());
            let p = m.preedit();
            max = max.max(p.text.len());
            assert!(p.text.len() <= PREEDIT_MAX_BYTES, "{} bytes at {i}", p.text.len());
        }
        let shown = m.preedit().text;
        assert_eq!(format!("{out}{}", unbracketed(&shown)), "蚊木".repeat(i + 1), "at {i}");
    }
    assert!(!out.is_empty(), "the limit flushed");
    assert!(max > PREEDIT_MAX_BYTES - 12, "the preedit is kept near the limit: {max}");
    assert_pairs(&m);
    assert_preedit_is_commit_all(&mut m);
}

/// E6 (held-out): "a judged surface that itself contains 〔 or 〕 (e.g. a symbol
/// candidate) is committed exactly once as the engine gave it; only the display adds
/// the outer pair".
#[test]
fn e6_surface_with_brackets_is_committed_as_given() {
    let surface = "〔注〕";
    // Held: the display adds only the outer pair.
    let mut m = machine();
    let mut j = Mock::new(&[("ちゅう", surface, UNSURE)]);
    type_settled(&mut m, &mut j, "tyuu");
    let p = m.preedit();
    assert_eq!(p.text, format!("〔{surface}〕"));
    assert_eq!(parts(&p), vec![(format!("〔{surface}〕"), SpanKind::Pending)]);
    assert!(!m.handle(Key::Enter));
    let out = m.take_commit();
    assert_eq!(out, surface);
    assert_eq!(out.matches(surface).count(), 1);
    let events = m.take_log_events();
    let flushed: String = events
        .iter()
        .filter_map(|e| match e {
            LogEvent::Flush(f) => Some(f.surface.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(flushed, surface);

    // Decided: no pair is added; the surface is shown and committed as given.
    let mut m = machine();
    let mut j = Mock::new(&[("ちゅう", surface, SURE)]);
    type_settled(&mut m, &mut j, "tyuu");
    assert_eq!(m.preedit().text, surface);
    m.commit_all();
    assert_eq!(m.take_commit(), surface);
}
