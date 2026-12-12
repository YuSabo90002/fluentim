//! `Judge::judge_spelled`. The asset-free test fixes the default
//! implementation; the ignored tests need `FLUENTIM_DICT` (a system dictionary) and
//! `FLUENTIM_ZENZ` (a zenz model directory or `.swz`) and print one `finding:` line per
//! scene for the words readable both as English and as romaji (made, kite, hello). The
//! sentences are made-up neutral ones.

use std::path::PathBuf;
use std::time::Duration;

use fluentim_rule::{Engine, EngineOptions, Judge, Request, Response, SegmentView, SpanCandidate};

fn span(start: usize, end: usize, surface: &str) -> SpanCandidate {
    SpanCandidate { start, end, surface: surface.to_string() }
}

/// A judge that only implements `judge` and `draft`.
struct Plain {
    calls: usize,
}

impl Judge for Plain {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.calls += 1;
        let r = req.reading;
        let seg = SegmentView {
            start: 0,
            end: r.len(),
            reading: r.to_string(),
            surface: r.to_string(),
            margin: 1.5,
            agree: true,
            homophone_gap: f64::INFINITY,
            unknown: false,
            candidates: vec![span(0, r.len(), r)],
            unconstrained_differs: None,
        };
        Ok(Response {
            segments: vec![seg],
            draft: vec![span(0, r.len(), r)],
            fallback_used: false,
            surviving_candidates: 1,
            memo: false,
            elapsed: Duration::from_millis(3),
            length_bound: false,
        })
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        Ok(vec![span(0, reading.len(), reading)])
    }
}

#[test]
fn default_judge_spelled_is_judge() {
    let mut j = Plain { calls: 0 };
    let reading = "まで";
    let req = Request { left_context: "", reading, fixed: &[], right_context: 3, detect: false, cut: None };
    let a = j.judge(&req).expect("judge");
    let b = j.judge_spelled(&req, &[]).expect("judge_spelled empty");
    let c = j.judge_spelled(&req, &[span(0, reading.len(), "made")]).expect("judge_spelled");
    // Malformed spellings are not looked at by the default either.
    let d = j.judge_spelled(&req, &[span(1, 99, "")]).expect("judge_spelled malformed");
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert_eq!(a, d);
    assert_eq!(j.calls, 4);
}

fn engine() -> Engine {
    let dict = PathBuf::from(std::env::var("FLUENTIM_DICT").expect("FLUENTIM_DICT"));
    let model = PathBuf::from(std::env::var("FLUENTIM_ZENZ").expect("FLUENTIM_ZENZ"));
    Engine::load(&dict, &model, EngineOptions::default()).expect("load")
}

fn without_elapsed(mut r: Response) -> Response {
    r.elapsed = Duration::ZERO;
    r
}

fn assert_covers(resp: &Response, reading: &str) {
    assert!(!resp.segments.is_empty(), "no segments for {reading}");
    let mut pos = 0;
    for s in &resp.segments {
        assert_eq!(s.start, pos, "gap in {reading}");
        assert!(s.end > s.start);
        assert_eq!(s.reading, reading[s.start..s.end]);
        pos = s.end;
    }
    assert_eq!(pos, reading.len(), "{reading} not covered");
}

#[test]
#[ignore = "needs assets"]
fn empty_spellings_match_judge() {
    let mut e = engine();
    let readings = ["きょうはいいてんきです", "まで　いきます", "あしたはあめがふるでしょう", "かいぎはごごからです"];
    for reading in readings {
        for (left, cut) in [("", None), ("駅に着いた。", None), ("", Some("きょう".len().min(reading.len())))] {
            let cut = cut.filter(|&c| reading.is_char_boundary(c));
            let req = Request { left_context: left, reading, fixed: &[], right_context: 1, detect: false, cut };
            let a = without_elapsed(e.judge(&req).expect("judge"));
            let b = without_elapsed(e.judge_spelled(&req, &[]).expect("judge_spelled"));
            assert_eq!(a, b, "{reading} left={left:?} cut={cut:?}");
        }
    }
}

#[test]
#[ignore = "needs assets"]
fn malformed_spellings_are_errors() {
    let mut e = engine();
    let reading = "まで　いきます";
    let req = Request { left_context: "", reading, fixed: &[], right_context: 3, detect: false, cut: None };
    let m = "まで".len();
    let bad: Vec<(&str, Vec<SpanCandidate>)> = vec![
        ("not a char boundary", vec![span(1, m, "made")]),
        ("end not a char boundary", vec![span(0, m - 1, "made")]),
        ("outside the reading", vec![span(0, reading.len() + 1, "made")]),
        ("empty span", vec![span(m, m, "made")]),
        ("overlapping", vec![span(0, m, "made"), span(3, m + 3, "x")]),
        ("not ascending", vec![span(m, m + 3, "x"), span(0, m, "made")]),
        ("empty surface", vec![span(0, m, "")]),
    ];
    for (name, sp) in bad {
        assert!(e.judge_spelled(&req, &sp).is_err(), "{name} must be an error");
    }
    assert!(e.judge_spelled(&req, &[span(0, m, "made")]).is_ok());
}

/// The segments of `resp` overlapping `sp`.
fn overlapping<'a>(resp: &'a Response, sp: &SpanCandidate) -> Vec<&'a SegmentView> {
    resp.segments.iter().filter(|s| s.start < sp.end && s.end > sp.start).collect()
}

#[test]
#[ignore = "needs assets"]
fn both_readable_words_findings() {
    let mut e = engine();
    // (word, its kana reading, Japanese right context, English right context)
    let words = [
        ("made", "まで", "　いきます", "　by"),
        ("kite", "きて", "　ください", "　flying"),
        ("hello", "へっぉ", "　です", "　world"),
    ];
    let lefts = [("noleft", ""), ("jaleft", "駅に着いた。"), ("enleft", "I said ")];
    let mut english_top = 0;
    let mut scenes = 0;
    for (word, kana, ja_right, en_right) in words {
        for (rname, right) in [("jaright", ja_right), ("enright", en_right)] {
            for (lname, left) in lefts {
                for cut_name in ["full", "cut"] {
                    let reading = format!("{kana}{right}");
                    let sp = span(0, kana.len(), word);
                    let cut = (cut_name == "cut").then_some(kana.len());
                    let req = Request {
                        left_context: left,
                        reading: &reading,
                        fixed: &[],
                        right_context: 3,
                        detect: false,
                        cut,
                    };
                    let resp = e.judge_spelled(&req, std::slice::from_ref(&sp)).expect("judge_spelled");
                    assert_covers(&resp, &reading);
                    let segs = overlapping(&resp, &sp);
                    let top: Vec<&str> = segs.iter().map(|s| s.surface.as_str()).collect();
                    let spelled_in = segs.iter().any(|s| s.candidates.contains(&sp));
                    let margin = segs.first().map_or(f64::NAN, |s| s.margin);
                    println!(
                        "finding: {word}/{rname}/{lname}/{cut_name}: top={} spelled_in_candidates={spelled_in} margin={margin:.3}",
                        top.join("|")
                    );
                    assert!(spelled_in, "spelling {word} missing from the candidates of {reading}");
                    scenes += 1;
                    if top.join("") == word {
                        english_top += 1;
                    }
                }
            }
        }
    }
    println!("finding: english_top={english_top}/{scenes}");
}
