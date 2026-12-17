//! `MitsumeJudge`: Mitsume behind the IME's `Judge` seam (needs
//! `FLUENTIM_TEST_MITSUME` for the tests that open the model). Byte spans are
//! Mitsume's char spans mapped through the reading, margins are the
//! top-1/top-2 alternative gap (infinite with one alternative), `agree`,
//! `unknown` and `homophone_gap` are fixed, the surfaces concatenate to
//! candidate 0, and requests the replay never sends are errors. Moved from
//! fluentim-eval's `tests/mitsume_judge.rs` (M008 T001); the `--engine
//! mitsume` command-line tests stay there.

use fluentim_mitsume::judge::{self as mitsume_judge, MitsumeJudge};
use fluentim_mitsume::{Converted, Mitsume, MitsumeSegment};
use fluentim_rule::{FixedSpan, Judge, Request, SegmentView, SpanCandidate};

/// (left context, reading): multibyte kana throughout (char and byte offsets
/// differ after the first character), ASCII mixed in, punctuation.
const READINGS: [(&str, &str); 6] = [
    ("", "きょうはいいてんきですね"),
    ("今日は", "いいてんきですね"),
    ("", "がっこうにいって、ともだちとあった。"),
    ("", "ふぁいるをほぞんしますか？"),
    ("", "を"),
    ("私は", "にほんごのにゅうりょくほうほうをけんきゅうしています"),
];

/// Serialises the tests that run Mitsume: two Mitsume runtimes converting
/// at the same time in one process do not give repeatable bits (the command
/// never runs two at once).
static MODEL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn model_lock() -> std::sync::MutexGuard<'static, ()> {
    MODEL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The Mitsume bundle directory named by `FLUENTIM_TEST_MITSUME`. Panics when
/// it is unset.
fn mitsume_bundle() -> std::path::PathBuf {
    match std::env::var_os("FLUENTIM_TEST_MITSUME") {
        Some(p) => std::path::PathBuf::from(p),
        None => panic!(
            "FLUENTIM_TEST_MITSUME is not set: set it to the Mitsume bundle \
             ($(nix build .#mitsume-v1-nano --no-link --print-out-paths))"
        ),
    }
}

fn request<'a>(context: &'a str, reading: &'a str) -> Request<'a> {
    Request { left_context: context, reading, fixed: &[], right_context: 3, detect: false, cut: Some(reading.len()) }
}

/// The byte offset of char index `i` of `reading`.
fn byte_at(reading: &str, i: usize) -> usize {
    reading.char_indices().map(|(b, _)| b).chain(std::iter::once(reading.len())).nth(i).expect("char index inside the reading")
}

/// The gap the judge must report for `seg`.
fn gap(seg: &MitsumeSegment) -> f64 {
    match seg.alternatives.as_slice() {
        [a, b, ..] => (a.1 - b.1) as f64,
        _ => f64::INFINITY,
    }
}

/// Checks `views` against the conversion `c` of `reading`.
fn check_views(reading: &str, c: &Converted, views: &[SegmentView]) {
    assert_eq!(views.len(), c.segments.len(), "{reading:?}: one view per Mitsume segment");
    for (v, seg) in views.iter().zip(&c.segments) {
        let (s, e) = (byte_at(reading, seg.start), byte_at(reading, seg.end));
        assert_eq!((v.start, v.end), (s, e), "{reading:?}: char span {}..{} maps to bytes {s}..{e}", seg.start, seg.end);
        assert_eq!(v.reading, &reading[s..e]);
        assert_eq!(v.surface, seg.surface);
        assert_eq!(v.margin.to_bits(), gap(seg).to_bits(), "{reading:?} {}: margin is the alternative gap", seg.surface);
        assert!(v.agree);
        assert!(!v.unknown);
        assert_eq!(v.homophone_gap, f64::INFINITY);
        assert_eq!(v.unconstrained_differs, None);
        let want: Vec<SpanCandidate> =
            seg.alternatives.iter().map(|(t, _)| SpanCandidate { start: s, end: e, surface: t.clone() }).collect();
        assert_eq!(v.candidates, want);
    }
    let surfaces: String = views.iter().map(|v| v.surface.as_str()).collect();
    assert_eq!(surfaces, c.candidates[0].0, "{reading:?}: surfaces concatenate to candidate 0");
}

#[test]
fn judge_maps_mitsume_segments_onto_the_reading() {
    let _lock = model_lock();
    let dir = mitsume_bundle();
    let mut raw = Mitsume::open(&dir, 1).expect("open Mitsume");
    let mut judge = MitsumeJudge::new(Mitsume::open(&dir, 1).expect("open Mitsume"));
    let mut shifted = false;
    for (context, reading) in READINGS {
        let c = raw.convert(context, reading, mitsume_judge::K).expect("convert");
        assert!(!c.candidates.is_empty(), "{reading:?}: no candidate");
        let resp = judge.judge_spelled(&request(context, reading), &[]).expect("judge");
        check_views(reading, &c, &resp.segments);
        shifted |= resp.segments.iter().zip(&c.segments).any(|(v, s)| v.start != s.start);
        assert!(!resp.length_bound && !resp.fallback_used && !resp.memo);
        let draft: Vec<SpanCandidate> =
            resp.segments.iter().map(|v| SpanCandidate { start: v.start, end: v.end, surface: v.surface.clone() }).collect();
        assert_eq!(resp.draft, draft);
        // `judge` and `draft` give the same segments; `cut: None` is accepted.
        let none = Request { cut: None, ..request(context, reading) };
        assert_eq!(judge.judge(&none).expect("judge").segments, resp.segments);
        if context.is_empty() {
            assert_eq!(judge.draft(reading).expect("draft"), draft);
        }
    }
    assert!(shifted, "no segment whose byte start differs from its char start");
    let calls = judge.take_calls();
    let empty = READINGS.iter().filter(|(c, _)| c.is_empty()).count() as u64;
    assert_eq!(calls, 2 * READINGS.len() as u64 + empty);
    assert_eq!(judge.take_calls(), 0);
}

#[test]
fn result_hash_repeats_on_a_fresh_judge() {
    let _lock = model_lock();
    let dir = mitsume_bundle();
    let hash = || {
        let mut j = MitsumeJudge::new(Mitsume::open(&dir, 1).expect("open Mitsume"));
        let start = j.hasher();
        for (context, reading) in READINGS {
            j.judge(&request(context, reading)).expect("judge");
        }
        assert_ne!(j.hasher(), start);
        j.hasher()
    };
    assert_eq!(hash(), hash());
}

#[test]
fn single_alternative_margin_is_infinite_and_spans_are_bytes() {
    // A synthetic conversion of a three-kana reading (3 bytes per char).
    let reading = "かきく";
    let c = Converted {
        candidates: vec![("書き区".to_string(), -3.0)],
        segments: vec![
            MitsumeSegment {
                start: 0,
                end: 2,
                surface: "書き".to_string(),
                alternatives: vec![("書き".to_string(), -1.0), ("柿".to_string(), -3.5)],
                unknown: Some(false),
            },
            MitsumeSegment {
                start: 2,
                end: 3,
                surface: "区".to_string(),
                alternatives: vec![("区".to_string(), -2.0)],
                unknown: None,
            },
        ],
        dag: Vec::new(),
    };
    let v = mitsume_judge::segment_views(reading, &c).expect("views");
    check_views(reading, &c, &v);
    assert_eq!((v[0].start, v[0].end, v[1].start, v[1].end), (0, 6, 6, 9));
    assert_eq!(v[0].margin, 2.5);
    assert_eq!(v[1].margin, f64::INFINITY);
    // A span outside the reading is an error.
    let mut bad = c.clone();
    bad.segments[1].end = 4;
    assert!(mitsume_judge::segment_views(reading, &bad).is_err());
}

#[test]
fn requests_the_replay_never_sends_are_errors() {
    let _lock = model_lock();
    let dir = mitsume_bundle();
    let mut judge = MitsumeJudge::new(Mitsume::open(&dir, 1).expect("open Mitsume"));
    let reading = "きょうはいいてんきですね";
    let fixed = [FixedSpan { end: 6, surface: None }];
    let e = judge.judge(&Request { fixed: &fixed, ..request("", reading) }).unwrap_err();
    assert!(format!("{e:#}").contains("fixed"), "{e:#}");
    let e = judge.judge(&Request { cut: Some(6), ..request("", reading) }).unwrap_err();
    assert!(format!("{e:#}").contains("cut"), "{e:#}");
    assert_eq!(judge.take_calls(), 0, "a refused request converts nothing");
}
