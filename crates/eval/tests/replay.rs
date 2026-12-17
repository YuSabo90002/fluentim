//! The synchronous replay driver and the three typing metrics, pinned on a
//! mock judge (`support::TableJudge`: one decided segment per character)
//! with the IME's default settings (`fluentim_fcitx5::Settings::default()`:
//! hold 3, right segments counted without the rightmost one). Under them a
//! character flushes once four more characters stand to its right, so from
//! the fifth kana on every kana typed flushes the oldest one.

mod support;

use fluentim_eval::corpus::{TokenSpan, TypedLine, build_line};
use fluentim_eval::replay::{LineRun, replay_keys};
use fluentim_eval::report::render;
use fluentim_eval::typing::{Totals, fixed3, fold, line_metrics, nearest_rank, section};
use fluentim_input::InputConfig;
use support::TableJudge;

fn ime() -> InputConfig {
    fluentim_fcitx5::Settings::default().input
}

/// A line of one-kana tokens typed as plain vowels: token `i` ends at key `i + 1`.
fn vowel_line(gold: &str, keys: &str) -> TypedLine {
    let tokens = gold
        .char_indices()
        .enumerate()
        .map(|(i, (at, c))| TokenSpan { gold_end: at + c.len_utf8(), key_end: i + 1 })
        .collect();
    TypedLine { id: "v".into(), gold: gold.into(), reading: gold.into(), keys: keys.into(), tokens }
}

#[test]
fn every_keystroke_with_a_ticket_is_judged_with_the_ime_request_and_none_is_dropped() {
    let mut judge = TableJudge::new(&[]);
    let run = replay_keys(&mut judge, ime(), "aiueoaiueo").unwrap();
    // Ten keys and Enter.
    assert_eq!(run.keystrokes, 11);
    assert_eq!(run.dropped, 0);
    assert_eq!(run.judgments as usize, judge.readings.len());
    // Each key's new reading is judged before the next key, and each flush
    // changes the reading, which is judged again before the next key.
    let expected = [
        "あ", "あい", "あいう", "あいうえ", "あいうえお", "いうえお", "いうえおあ", "うえおあ", "うえおあい", "えおあい",
        "えおあいう", "おあいう", "おあいうえ", "あいうえ", "あいうえお", "いうえお",
    ];
    assert_eq!(judge.readings, expected);
    // `JudgeTicket::request()`: no detection, cut at the whole reading.
    for (r, shape) in judge.readings.iter().zip(&judge.shapes) {
        assert_eq!(*shape, (false, Some(r.len())));
    }
    assert_eq!(run.commits, ["", "", "", "", "あ", "い", "う", "え", "お", "あ"]);
    assert_eq!(run.final_commit, "いうえお");
}

#[test]
fn a_key_without_a_reading_asks_no_judgment() {
    let mut judge = TableJudge::new(&[]);
    let run = replay_keys(&mut judge, ime(), "ka").unwrap();
    // `k` alone leaves no reading, so only `ka` is judged.
    assert_eq!(judge.readings, ["か"]);
    assert_eq!((run.keystrokes, run.judgments, run.dropped), (3, 1, 0));
    assert_eq!(run.committed(), "か");
}

#[test]
fn hold_rate_and_keystrokes_until_flush_on_a_hand_computed_line() {
    let line = vowel_line("あいうえおあいうえお", "aiueoaiueo");
    let mut judge = TableJudge::new(&[]);
    let run = replay_keys(&mut judge, ime(), &line.keys).unwrap();
    let m = line_metrics(&line, &run);
    // Keys 5..=10 each flush one kana: tokens 1..=6, each four keys after its own.
    assert_eq!(m.implicit_flushes, 6);
    assert!(!m.wrong);
    assert_eq!(m.until_flush, [4, 4, 4, 4, 4, 4]);
    // The last four kana wait for Enter.
    assert_eq!((m.gold_chars, m.held_chars), (10, 4));
    let mut t = Totals::default();
    t.add(&line, &run, &m);
    let text = render(&[section("ud-gsd test", &t)]);
    assert_eq!(
        text,
        "== typing ==\n\
         corpus: ud-gsd test, lines: 1\n\
         keystrokes: 11, judgments: 16, dropped: 0\n\
         implicit flushes: 6\n\
         wrong-commit rate: 0.00%\n\
         lines with a wrong commit: 0/1 (0.00%)\n\
         hold rate: 40.00%\n\
         tokens flushed on a gold prefix: 6/10\n\
         keystrokes until flush: mean 4.000, p50 4.000, p95 4.000\n"
    );
}

#[test]
fn a_flush_that_leaves_the_gold_prefix_counts_once_per_line() {
    // か is always judged 蚊: the gold says か.
    let wrong = TypedLine {
        id: "w".into(),
        gold: "かかかかかかか".into(),
        reading: "かかかかかかか".into(),
        keys: "kakakakakakaka".into(),
        tokens: (1..=7).map(|i| TokenSpan { gold_end: 3 * i, key_end: 2 * i }).collect(),
    };
    let mut judge = TableJudge::new(&[('か', "蚊")]);
    let run = replay_keys(&mut judge, ime(), &wrong.keys).unwrap();
    assert_eq!(run.dropped, 0);
    let m = line_metrics(&wrong, &run);
    // Three implicit flushes (keys 10, 12, 14), all off the gold; one counts.
    assert_eq!(m.implicit_flushes, 3);
    assert!(m.wrong);
    assert!(m.until_flush.is_empty());

    let right = vowel_line("あいうえおあいうえお", "aiueoaiueo");
    let mut judge = TableJudge::new(&[]);
    let run_right = replay_keys(&mut judge, ime(), &right.keys).unwrap();
    let m_right = line_metrics(&right, &run_right);

    let mut t = Totals::default();
    t.add(&wrong, &run, &m);
    t.add(&right, &run_right, &m_right);
    let text = render(&[section("ud-gsd test", &t)]);
    // 1 wrong flush of 3 + 6 implicit flushes; 1 of 2 lines.
    assert!(text.contains("\nwrong-commit rate: 11.11%\n"), "{text}");
    assert!(text.contains("\nlines with a wrong commit: 1/2 (50.00%)\n"), "{text}");
    // The hold rate leaves the wrong line out: 4 of 10.
    assert!(text.contains("\nhold rate: 40.00%\n"), "{text}");
}

#[test]
fn a_wrong_flush_after_a_right_one_stops_keystrokes_until_flush() {
    let line = vowel_line("あいう", "aiu");
    let run = LineRun {
        commits: vec!["あ".into(), "".into(), "x".into()],
        final_commit: "う".into(),
        keystrokes: 4,
        judgments: 3,
        dropped: 0,
    };
    let m = line_metrics(&line, &run);
    assert_eq!(m.implicit_flushes, 2);
    assert!(m.wrong);
    assert_eq!(m.until_flush, [0]);
}

#[test]
fn gold_punctuation_is_folded_to_what_the_composer_types() {
    // UD GSD keeps ASCII , ! ? in its gold text; the composer types 、！？.
    assert_eq!(fold("はい,そう!なに?"), "はい、そう！なに？");
    assert_eq!(fold("ｱｲ｡"), "アイ。");
    let line = build_line("p", &[("はい,".into(), "はい、".into()), ("そう!".into(), "そう！".into())]).unwrap();
    let run = LineRun {
        commits: vec!["".into(), "".into(), "".into(), "はい、".into(), "".into(), "".into(), "".into(), "".into()],
        final_commit: "そう！".into(),
        keystrokes: 9,
        judgments: 4,
        dropped: 0,
    };
    assert_eq!(line.keys, "hai,sou!");
    let m = line_metrics(&line, &run);
    assert!(!m.wrong);
    // Token 1 ends at key 4 (the comma), which flushes it.
    assert_eq!(m.until_flush, [0]);
    assert_eq!((m.gold_chars, m.held_chars), (6, 3));
}

#[test]
fn typed_line_keys_round_trip_through_the_replay() {
    let pieces = [("今日".to_string(), "きょう".to_string()), ("は".to_string(), "は".to_string())];
    let line = build_line("r", &pieces).unwrap();
    assert!(line.round_trips());
    assert_eq!(line.keys, "kyouha");
    assert_eq!(line.tokens, [TokenSpan { gold_end: 6, key_end: 4 }, TokenSpan { gold_end: 9, key_end: 6 }]);
    // An identity judge commits exactly the reading the keys compose to.
    let mut judge = TableJudge::new(&[]);
    let run = replay_keys(&mut judge, ime(), &line.keys).unwrap();
    assert_eq!(run.committed(), line.reading);
    assert_eq!(run.keystrokes, line.keys.len() as u64 + 1);
}

#[test]
fn summaries_use_fixed_decimals_and_nearest_rank() {
    assert_eq!(fixed3(0, 0), "0.000");
    assert_eq!(fixed3(10, 3), "3.333");
    assert_eq!(fixed3(2, 3), "0.667");
    assert_eq!(nearest_rank(&[], 50), 0);
    let v: Vec<u64> = (1..=20).rev().collect();
    assert_eq!(nearest_rank(&v, 50), 10);
    assert_eq!(nearest_rank(&v, 95), 19);
    assert_eq!(nearest_rank(&[7], 95), 7);
}
