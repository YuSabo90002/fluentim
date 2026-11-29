//! sekkai M006 SC1, E2, E3, E6, N5: candidate mode (design memo "候補表示中"), except
//! BackSpace (T003).

mod support;

use sekkai_input::{Candidates, Key, Mode, SPACE, SpanKind};
use sekkai_rule::FixedSpan;
use support::*;

/// かき (柿) を たべた (食べた), with another surface of the same range (牡蠣), two
/// candidates from the head with another end (蚊, 夏季を) and one that starts inside the
/// first segment (木を, never offered for it).
fn words() -> Mock {
    Mock::new(&[("かき", "柿", SURE), ("を", "を", SURE), ("たべた", "食べた", SURE)]).with_alts(&[
        ("かき", "牡蠣"),
        ("か", "蚊"),
        ("かきを", "夏季を"),
        ("きを", "木を"),
    ])
}

fn owned(v: &[(&str, SpanKind)]) -> Vec<(String, SpanKind)> {
    v.iter().map(|&(s, k)| (s.to_string(), k)).collect()
}

fn cands(m: &sekkai_input::InputMachine) -> Candidates {
    m.candidates().expect("candidate mode")
}

/// Typed and judged 「かきをたべた」, shown 「柿を食べた」 (all decided, nothing flushed).
fn typed() -> (sekkai_input::InputMachine, Mock) {
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "kakiwotabeta");
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.preedit().text, "柿を食べた");
    (m, j)
}

/// SC1: Convert opens candidate mode on the first segment: one Selected span at the
/// head, the caret at its start, the other spans as before; nothing flushes.
#[test]
fn convert_selects_the_first_segment() {
    let (mut m, _j) = typed();
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.candidates(), None);
    let before = parts(&m.preedit());
    assert!(m.handle(Key::Convert));
    assert_eq!(m.mode(), Mode::Candidate);
    assert_eq!(m.take_commit(), "");
    let p = m.preedit();
    assert_well_formed(&p);
    assert_eq!(p.caret, 0);
    let after = parts(&p);
    assert_eq!(after[0], ("柿".to_string(), SpanKind::Selected));
    assert_eq!(after[1..], before[1..]);
    assert_eq!(p.spans.iter().filter(|s| s.2 == SpanKind::Selected).count(), 1);
}

/// SC1: the list order of the interface contract: the judged surface, the same range,
/// other ends from the head in engine order, then the range as hiragana; a candidate
/// starting inside the segment is not offered.
#[test]
fn candidate_list_order() {
    let (mut m, _j) = typed();
    m.handle(Key::Convert);
    let c = cands(&m);
    assert_eq!(c.items, ["柿", "牡蠣", "蚊", "夏季を", "かき"]);
    assert_eq!(c.cursor, 0);
    assert_eq!(c.range, "かき");
}

/// SC1: a candidate with another boundary moves the Selected span and the range; the
/// reading after it shows as pending hiragana until judged. Selecting flushes nothing.
#[test]
fn other_boundary_moves_the_range() {
    let (mut m, _j) = typed();
    m.handle(Key::Convert);
    assert!(m.select_candidate(3));
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.mode(), Mode::Candidate);
    let c = cands(&m);
    assert_eq!((c.cursor, c.range.as_str()), (3, "かきを"));
    let p = m.preedit();
    assert_well_formed(&p);
    assert_eq!(parts(&p), owned(&[("夏季を", SpanKind::Selected), ("食べた", SpanKind::Decided)]));

    assert!(m.select_candidate(2));
    let c = cands(&m);
    assert_eq!((c.cursor, c.range.as_str()), (2, "か"));
    let p = m.preedit();
    assert_well_formed(&p);
    assert_eq!(
        parts(&p),
        owned(&[
            ("蚊", SpanKind::Selected),
            ("き", SpanKind::Pending),
            ("を", SpanKind::Decided),
            ("食べた", SpanKind::Decided)
        ])
    );
    assert!(!m.select_candidate(5));
    assert_eq!(cands(&m).cursor, 2);
    assert_eq!(m.take_commit(), "");
}

/// select_candidate does nothing outside candidate mode.
#[test]
fn select_candidate_needs_candidate_mode() {
    let (mut m, _j) = typed();
    assert!(!m.select_candidate(0));
    assert_eq!(m.mode(), Mode::Normal);
}

/// E2 (held-out): 「候補の巡回は両端で折り返す。最後の候補で Ctrl+J（変換）を押すと最初の
/// 候補に、最初の候補で上矢印を押すと最後の候補に戻る。候補が 1 つだけのときは、どちらも
/// 変わらない」.
#[test]
fn e2_cycling_wraps_at_both_ends() {
    let (mut m, _j) = typed();
    m.handle(Key::Convert);
    for i in 1..5 {
        assert!(m.handle(Key::Convert));
        assert_eq!(cands(&m).cursor, i);
    }
    assert_eq!(m.preedit().text, "かきを食べた");
    assert!(m.handle(Key::Convert));
    assert_eq!(cands(&m).cursor, 0, "Convert on the last candidate goes to the first");
    assert!(m.handle(Key::Up));
    assert_eq!(cands(&m).cursor, 4, "Up on the first candidate goes to the last");
    assert!(m.handle(Key::Up));
    assert_eq!(cands(&m).cursor, 3);
    assert_eq!(m.take_commit(), "");

    // A single candidate.
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "wo");
    m.handle(Key::Convert);
    assert_eq!(cands(&m).items, ["を"]);
    assert!(m.handle(Key::Convert));
    assert_eq!(cands(&m).cursor, 0);
    assert!(m.handle(Key::Up));
    assert_eq!(cands(&m).cursor, 0);
    assert_eq!(m.preedit().text, "を");
}

/// E3 (held-out): 「左右の伸縮の端。先頭の文節が読み 1 文字のときの左（縮める）と、先頭の
/// 文節が preedit の残り全部のときの右（伸ばす）は、何も変えず候補窓もそのまま」.
#[test]
fn e3_resize_ends_change_nothing() {
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "wotabeta");
    m.handle(Key::Convert);
    let (p, c) = (m.preedit(), cands(&m));
    assert_eq!(c.range, "を");
    assert!(m.handle(Key::Left));
    assert_eq!((m.preedit(), cands(&m)), (p, c));
    assert!(m.judge_ticket().is_none());

    let mut m = machine();
    type_settled(&mut m, &mut j, "kaki");
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    let (p, c) = (m.preedit(), cands(&m));
    assert_eq!(c.range, "かき");
    assert!(m.handle(Key::Right));
    assert_eq!((m.preedit(), cands(&m)), (p, c));
    assert!(m.judge_ticket().is_none());
    assert_eq!(m.take_commit(), "");
}

/// E3 (held-out): 「伸縮したら、新しい範囲で候補を作り直し、選択は最初の候補に戻す」. The
/// judgment asked after the resize fixes the new end of the range.
#[test]
fn e3_resize_rebuilds_the_list() {
    let (mut m, mut j) = typed();
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    assert_eq!(cands(&m).cursor, 1);

    // Grow: かき -> かきを.
    assert!(m.handle(Key::Right));
    let c = cands(&m);
    assert_eq!((c.items.clone(), c.cursor, c.range.as_str()), (vec!["かきを".to_string()], 0, "かきを"));
    let t = m.judge_ticket().expect("a judgment with the new end fixed");
    assert_eq!(t.fixed, [FixedSpan { end: "かきを".len(), surface: None }]);
    settle(&mut m, &mut j);
    let c = cands(&m);
    assert_eq!(c.items, ["かきを", "夏季を"], "only candidates of exactly the new range");
    assert_eq!((c.cursor, c.range.as_str()), (0, "かきを"));
    assert_eq!(j.fixed.last().unwrap(), &[FixedSpan { end: "かきを".len(), surface: None }]);
    m.handle(Key::Convert);
    let p = m.preedit();
    assert_well_formed(&p);
    assert_eq!(parts(&p), owned(&[("夏季を", SpanKind::Selected), ("食べた", SpanKind::Decided)]));

    // Shrink twice: かきを -> かき -> か.
    assert!(m.handle(Key::Left));
    assert_eq!(m.judge_ticket().unwrap().fixed, [FixedSpan { end: "かき".len(), surface: None }]);
    assert!(m.handle(Key::Left));
    let c = cands(&m);
    assert_eq!((c.items.clone(), c.cursor), (vec!["か".to_string()], 0));
    assert_eq!(m.judge_ticket().unwrap().fixed, [FixedSpan { end: "か".len(), surface: None }]);
    settle(&mut m, &mut j);
    let c = cands(&m);
    assert_eq!(c.items, ["か", "蚊"]);
    assert_eq!((c.cursor, c.range.as_str()), (0, "か"));
    let p = m.preedit();
    assert_well_formed(&p);
    assert_eq!(parts(&p)[0], ("か".to_string(), SpanKind::Selected));
    assert_eq!(p.text, "かきを食べた");
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.mode(), Mode::Candidate);
}

/// E6 (held-out, INTENT Corrections C4): 「候補表示中の数字キーは、文字として扱う（候補の
/// 番号選びには使わない）。候補表示中の文字と Space は、選んでいる候補（先頭の文節）を承認
/// してその場で本文に流し、打った文字（Space は全角の空白）を preedit の末尾に入れる」.
/// The flushed segment is not in later judgments (`fixed` stays empty).
#[test]
fn e6_character_flushes_the_selected_candidate() {
    for (key, tail) in [(Key::Char('1'), "1"), (Key::Char('k'), "k"), (Key::Space, "\u{3000}")] {
        let (mut m, mut j) = typed();
        m.handle(Key::Convert);
        m.handle(Key::Convert);
        assert_eq!(cands(&m).items[1], "牡蠣");
        assert!(m.handle(key), "{key:?} is eaten");
        assert_eq!(m.take_commit(), "牡蠣", "{key:?} flushes exactly the selected candidate");
        assert_eq!(m.mode(), Mode::Normal, "{key:?}");
        assert_eq!(m.candidates(), None);
        let p = m.preedit();
        assert_well_formed(&p);
        assert_eq!(p.text, format!("を食べた{tail}"), "{key:?}");
        assert_eq!(p.caret, p.text.len());
        if let Some(t) = m.judge_ticket() {
            assert!(t.fixed.is_empty(), "{key:?}: {:?}", t.fixed);
            assert!(!t.reading.starts_with("かき"), "{key:?}: {}", t.reading);
        }
        settle(&mut m, &mut j);
        assert!(j.fixed.last().unwrap().is_empty(), "{key:?}");
        assert!(!j.requests.last().unwrap().1.starts_with("かき"));
        assert_eq!(m.take_commit(), "");
        assert_eq!(m.preedit().text, format!("を食べた{tail}"));
        assert_well_formed(&m.preedit());
        assert!(!m.handle(Key::Enter));
        let tail = if key == Key::Space { SPACE.to_string() } else { tail.to_string() };
        assert_eq!(m.take_commit(), format!("を食べた{tail}"));
    }
}

/// E6 (INTENT Corrections C4, author's observation c-3): after a character flushed the
/// selected candidate, Convert opens candidate mode on the first segment of the rest of
/// the preedit, not on the flushed one; with nothing left Convert goes to the application.
#[test]
fn e6_convert_after_the_flush_targets_the_rest() {
    let (mut m, mut j) = typed();
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    assert!(m.handle(Key::Char('k')));
    assert_eq!(m.take_commit(), "牡蠣");
    settle(&mut m, &mut j);
    assert!(m.handle(Key::Convert));
    assert_eq!(m.mode(), Mode::Candidate);
    let c = cands(&m);
    assert_eq!((c.items.clone(), c.range.as_str()), (vec!["を".to_string()], "を"));
    let p = m.preedit();
    assert_well_formed(&p);
    assert_eq!(parts(&p)[0], ("を".to_string(), SpanKind::Selected));
    assert_eq!(m.take_commit(), "");

    // The whole preedit was the selected candidate: only the typed space is left; after
    // Enter the preedit is empty and Convert goes to the application.
    let mut m = machine();
    let mut j = words();
    type_settled(&mut m, &mut j, "kaki");
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "牡蠣");
    assert_eq!(m.preedit().text, "\u{3000}");
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "\u{3000}");
    assert!(!m.handle(Key::Convert));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.take_commit(), "");
}

/// SC1, E9: Approve and Down flush the selected candidate and open the next segment;
/// after the last one the machine is back in normal input.
#[test]
fn approve_and_down_flush_and_go_on() {
    let (mut m, _j) = typed();
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    assert!(m.handle(Key::Approve));
    assert_eq!(m.take_commit(), "牡蠣");
    assert_eq!(m.mode(), Mode::Candidate);
    assert_eq!(cands(&m).items, ["を"]);
    let p = m.preedit();
    assert_well_formed(&p);
    assert_eq!(parts(&p), owned(&[("を", SpanKind::Selected), ("食べた", SpanKind::Decided)]));
    assert!(m.handle(Key::Down));
    assert_eq!(m.take_commit(), "を");
    assert_eq!(m.mode(), Mode::Candidate);
    assert_eq!(cands(&m).range, "たべた");
    assert!(m.handle(Key::Down));
    assert_eq!(m.take_commit(), "食べた");
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.preedit().text, "");
    assert!(!m.is_active());
}

/// SC1: approving a candidate with another boundary flushes that range; the next
/// target starts after it (the reading left over is judged again before its list is
/// built); a judgment reflected in candidate mode flushes nothing.
#[test]
fn approve_other_boundary() {
    let (mut m, mut j) = typed();
    m.handle(Key::Convert);
    m.select_candidate(3);
    assert!(m.handle(Key::Approve));
    assert_eq!(m.take_commit(), "夏季を");
    assert_eq!(cands(&m).range, "たべた");

    let (mut m, _) = typed();
    m.handle(Key::Convert);
    m.select_candidate(2);
    assert!(m.handle(Key::Down));
    assert_eq!(m.take_commit(), "蚊");
    assert_eq!(m.mode(), Mode::Candidate);
    assert_eq!(cands(&m).range, "き");
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.mode(), Mode::Candidate);
    let c = cands(&m);
    assert_eq!(c.items, ["き", "木を"], "built from the judgment of the reading left over");
    assert_eq!((c.cursor, c.range.as_str()), (0, "き"));
    let p = m.preedit();
    assert_well_formed(&p);
    assert_eq!(p.text, "きを食べた");
}

/// SC1: Enter takes the selected candidate, flushes everything and passes Return on.
#[test]
fn enter_flushes_everything_with_the_selection() {
    let (mut m, _j) = typed();
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "牡蠣を食べた");
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.preedit().text, "");

    let (mut m, _j) = typed();
    m.handle(Key::Convert);
    m.select_candidate(2);
    assert!(!m.handle(Key::Enter));
    assert_eq!(m.take_commit(), "蚊きを食べた");
}

/// E4: Escape returns to the preedit (text, spans, caret) as it was right before
/// Convert, also after cycling and resizing.
#[test]
fn escape_restores_the_preedit() {
    let (mut m, mut j) = typed();
    let before = m.preedit();
    m.handle(Key::Convert);
    m.handle(Key::Convert);
    m.handle(Key::Right);
    settle(&mut m, &mut j);
    m.handle(Key::Up);
    assert!(m.handle(Key::Escape));
    assert_eq!(m.mode(), Mode::Normal);
    assert_eq!(m.candidates(), None);
    assert_eq!(m.preedit(), before);
    assert_eq!(m.take_commit(), "");
    settle(&mut m, &mut j);
    assert_eq!(m.preedit(), before);

    // Before any judgment came back.
    let mut m = machine();
    type_keys(&mut m, "kakiwo");
    let before = m.preedit();
    m.handle(Key::Convert);
    assert_eq!(m.mode(), Mode::Candidate);
    assert_eq!(cands(&m).items, ["かきを"]);
    assert!(m.handle(Key::Escape));
    assert_eq!(m.preedit(), before);
    assert_eq!(m.take_commit(), "");
}

/// A judgment reflected in candidate mode flushes nothing even where normal input
/// would flush (hold 1), and builds the list of a target opened before any judgment.
#[test]
fn judgment_in_candidate_mode_flushes_nothing() {
    let mut m = machine_with(config(sekkai_input::Punct::Attach, 1, 1));
    let mut j = words();
    type_keys(&mut m, "kakiwotabeta");
    assert!(m.handle(Key::Convert));
    assert_eq!(cands(&m).items, ["かきをたべた"]);
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "");
    assert_eq!(cands(&m).items, ["柿", "牡蠣", "蚊", "夏季を", "かき"]);
    assert_eq!(m.preedit().text, "柿を食べた");
    m.set_config(config(sekkai_input::Punct::Attach, 1, 2));
    settle(&mut m, &mut j);
    assert_eq!(m.take_commit(), "");
    assert_eq!(m.mode(), Mode::Candidate);
}

/// N5: no transition loses a keystroke or a surface: what flushed plus what Enter
/// flushes at the end is the whole text, in the order it flushed.
#[test]
fn n5_nothing_is_lost() {
    let mut m = machine();
    let mut j = words();
    let mut out = String::new();
    type_settled(&mut m, &mut j, "kakiwotabeta");
    let steps: &[Key] = &[
        Key::Convert,
        Key::Convert,
        Key::Right,
        Key::Left,
        Key::Up,
        Key::Escape,
        Key::Convert,
        Key::Char('k'),
        Key::Char('a'),
        Key::Convert,
        Key::Convert,
        Key::Approve,
        Key::Escape,
        Key::Convert,
        Key::Escape,
        Key::Space,
    ];
    for &k in steps {
        m.handle(k);
        out.push_str(&m.take_commit());
        settle(&mut m, &mut j);
        out.push_str(&m.take_commit());
        let p = m.preedit();
        assert_well_formed(&p);
        assert!(m.mode() != Mode::Candidate || p.caret == 0);
    }
    m.handle(Key::Enter);
    out.push_str(&m.take_commit());
    // sekkai M006 E6 (INTENT Corrections C4): 「k」 flushed the selected 柿 at once (the
    // 牡蠣 selected earlier was undone by Escape), 「を」 by Ctrl+K, the rest by Enter.
    assert_eq!(out, format!("柿を食べたか{SPACE}"));
}
