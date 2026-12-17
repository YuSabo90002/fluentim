//! INTENT SC1, E2, E3, E4 (M010 T001): the per-segment marginal statistic on
//! the default Mitsume path. Needs `FLUENTIM_TEST_MITSUME_IME` (the installed
//! bundle, `$out/share/fluentim/mitsume-v1-nano`) or `FLUENTIM_TEST_ASSETS`
//! (`$out/share/fluentim`).
//!
//! Reachability first (LESSONS 008): every conversion through the public
//! `Mitsume::convert` (`GgmlRuntime::convert`) that has a pruned DAG must
//! carry the engine's post-LM `fused_marginals` on every edge.
//!
//! Then `ImeJudge`'s `SegmentView.marginal`: the matched fused value (attn
//! under `MarginalSource::Attn`), 1.0 for a decided span, 0.0 for a trailing
//! spelling, 1.0 for an earlier spelling, 0.0 under the length bound, the
//! counts of `take_marginal_counts`, and that the source changes neither the
//! hash nor any margin or homophone gap (E4). The matching and the attn
//! fallback themselves are checked on synthetic conversions.

use fluentim_input::{InputMachine, Key};
use fluentim_mitsume::judge::{self, K};
use fluentim_mitsume::{DagEdge, ImeJudge, MarginalCounts, MarginalSource, Mitsume, MitsumeSegment, ime_threads};
use fluentim_rule::{FixedSpan, Judge, Request, Response, RuleConfig, SpanCandidate};

/// Serialises the tests that run Mitsume (two runtimes converting at the
/// same time in one process do not give repeatable bits).
static MODEL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn model_lock() -> std::sync::MutexGuard<'static, ()> {
    MODEL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The installed bundle: `FLUENTIM_TEST_MITSUME_IME`, or else
/// `$FLUENTIM_TEST_ASSETS/mitsume-v1-nano`.
fn installed() -> std::path::PathBuf {
    if let Some(p) = std::env::var_os("FLUENTIM_TEST_MITSUME_IME") {
        return std::path::PathBuf::from(p);
    }
    match std::env::var_os("FLUENTIM_TEST_ASSETS") {
        Some(a) => std::path::PathBuf::from(a).join("mitsume-v1-nano"),
        None => panic!(
            "neither FLUENTIM_TEST_MITSUME_IME nor FLUENTIM_TEST_ASSETS is set: set FLUENTIM_TEST_MITSUME_IME to \
             $(nix build .#fluentim --no-link --print-out-paths)/share/fluentim/mitsume-v1-nano"
        ),
    }
}

/// Fixed readings (short, mid-sentence prefix, and long enough for the
/// engine's long-sentence path), each with and without left context.
const READINGS: [(&str, &str); 6] = [
    ("", "きょうはいいてんきです"),
    ("", "わたしはがくせいです"),
    ("", "きょうは"),
    ("今日は", "いいてんきです"),
    ("", "あしたはともだちとえいがをみにいくよていです"),
    ("", "かれはとうきょうだいがくでけいざいがくをべんきょうしている"),
];

/// LESSONS 008: `fused_marginals` is populated on the `Mitsume::convert`
/// path for every conversion with a pruned DAG, on every edge, in [0, 1].
#[test]
fn fused_marginals_reach_mitsume_convert() {
    let _g = model_lock();
    let mut m = Mitsume::open(&installed(), ime_threads()).expect("the Mitsume bundle opens");
    let mut missing = Vec::new();
    let mut with_dag = 0usize;
    for (ctx, reading) in READINGS {
        let c = m.convert(ctx, reading, 5).expect("converts");
        if c.dag.is_empty() {
            continue;
        }
        with_dag += 1;
        if c.dag.iter().any(|e| e.fused_marginal.is_none()) {
            missing.push(reading);
            continue;
        }
        for e in &c.dag {
            let f = e.fused_marginal.unwrap();
            assert!((0.0..=1.0).contains(&f), "{reading:?}: fused marginal {f} of {e:?} outside [0, 1]");
        }
        // Candidate 0's segments are on the fused best path, so each should
        // find its edge with a positive fused marginal.
        for s in &c.segments {
            let e = c.dag.iter().find(|e| (e.start, e.end, e.surface.as_str()) == (s.start, s.end, s.surface.as_str()));
            if let Some(e) = e {
                eprintln!("{reading:?} {}..{} {:?}: fused {:?} attn {}", s.start, s.end, s.surface, e.fused_marginal, e.attn_marginal);
            } else {
                eprintln!("{reading:?} {}..{} {:?}: unmatched", s.start, s.end, s.surface);
            }
        }
    }
    assert!(with_dag > 0, "no conversion had a pruned DAG");
    assert!(missing.is_empty(), "NEEDS-ORCHESTRATOR: fused_marginals unavailable on Mitsume::convert — readings: {missing:?}");
}

fn open_ime(source: MarginalSource) -> ImeJudge {
    let mut j = ImeJudge::open(&installed(), ime_threads()).expect("the Mitsume bundle opens");
    j.set_marginal_source(source);
    j
}

fn request<'a>(context: &'a str, reading: &'a str, fixed: &'a [FixedSpan]) -> Request<'a> {
    Request { left_context: context, reading, fixed, right_context: 3, detect: false, cut: Some(reading.len()) }
}

/// The reading and spellings the IME's input machine sends after `keys`.
fn typed(keys: &str) -> (String, Vec<SpanCandidate>) {
    let mut m = InputMachine::new(RuleConfig::default());
    for c in keys.chars() {
        let k = if c == ' ' { Key::Space } else { Key::Char(c) };
        assert!(m.handle(k), "{keys:?}: {c:?} not eaten");
    }
    let t = m.judge_ticket().expect("a ticket after typing");
    (t.reading, t.spellings)
}

/// The statistic each segment of a plain stretch must carry: the matched
/// edge's fused marginal (`attn`: its attn marginal) of the same conversion.
fn expected(context: &str, reading: &str, attn: bool) -> Vec<f64> {
    let mut m = Mitsume::open(&installed(), ime_threads()).expect("the Mitsume bundle opens");
    let c = m.convert(context, reading, K).expect("converts");
    c.segments
        .iter()
        .map(|s| {
            let e = c
                .dag
                .iter()
                .find(|e| (e.start, e.end, e.surface.as_str()) == (s.start, s.end, s.surface.as_str()))
                .expect("every segment of these readings matches an edge");
            if attn { f64::from(e.attn_marginal) } else { f64::from(e.fused_marginal.expect("fused")) }
        })
        .collect()
}

/// AC1, AC2: on the plain readings the IME judge's statistic is the matched
/// fused marginal, no conversion falls back to attn, and every segment is
/// matched; under `MarginalSource::Attn` it is the attn marginal.
#[test]
fn ime_statistic_is_the_matched_fused_marginal() {
    let _g = model_lock();
    let readings = [("", "きょうはいいてんきです"), ("", "わたしはがくせいです"), ("今日は", "いいてんきです")];
    for (source, attn) in [(MarginalSource::Fused, false), (MarginalSource::Attn, true)] {
        for (ctx, reading) in readings {
            let want = expected(ctx, reading, attn);
            let mut j = open_ime(source);
            let r = j.judge(&request(ctx, reading, &[])).unwrap();
            let got: Vec<f64> = r.segments.iter().map(|s| s.marginal).collect();
            assert_eq!(got, want, "{source:?} {reading:?}");
            assert!(got.iter().all(|m| (0.0..=1.0).contains(m)), "{got:?}");
            let c = j.take_marginal_counts();
            assert_eq!(
                c,
                MarginalCounts { conversions: 1, attn_fallback: 0, segments: want.len() as u64, unmatched: 0 },
                "{source:?} {reading:?}"
            );
            assert_eq!(j.take_marginal_counts(), MarginalCounts::default(), "take resets");
        }
    }
}

/// `Response` with every float but `marginal` as bits.
fn without_marginal(r: &Response) -> Vec<String> {
    r.segments
        .iter()
        .map(|s| {
            format!(
                "{}..{} {} {} m {:016x} hg {:016x} {:?}",
                s.start,
                s.end,
                s.reading,
                s.surface,
                s.margin.to_bits(),
                s.homophone_gap.to_bits(),
                s.candidates
            )
        })
        .collect()
}

/// E4: two IME judges that differ only in the statistic's source give the
/// same hash, calls, margins and homophone gaps.
#[test]
fn e4_source_changes_no_hash_margin_or_gap() {
    let _g = model_lock();
    let cases: Vec<(String, String, Vec<SpanCandidate>)> = vec![
        ("".to_string(), "きょうはいいてんきです".to_string(), Vec::new()),
        ("私は".to_string(), "がくせいです".to_string(), Vec::new()),
        {
            let (r, sp) = typed("kinoumade");
            ("".to_string(), r, sp)
        },
    ];
    let mut runs = Vec::new();
    for source in [MarginalSource::Fused, MarginalSource::Attn] {
        let mut j = open_ime(source);
        let mut out = Vec::new();
        for (ctx, reading, sp) in &cases {
            let r = j.judge_spelled(&request(ctx, reading, &[]), sp).unwrap();
            out.push(without_marginal(&r));
        }
        runs.push((out, j.hasher(), j.take_calls()));
    }
    assert_eq!(runs[0], runs[1]);
}

/// AC2: a decided span gets 1.0, a trailing spelling 0.0 and an earlier
/// spelling 1.0; the stretch segments keep their matched statistic.
#[test]
fn decided_spans_and_spellings() {
    let _g = model_lock();
    let mut j = open_ime(MarginalSource::Fused);
    // A decided span 今日 over きょう, then a stretch.
    let reading = "きょうはいいてんきです";
    let fixed = [FixedSpan { end: "きょう".len(), surface: Some("今日".to_string()) }];
    let r = j.judge(&request("", reading, &fixed)).unwrap();
    assert_eq!((r.segments[0].surface.as_str(), r.segments[0].marginal), ("今日", 1.0));
    assert!(r.segments[1..].iter().all(|s| (0.0..=1.0).contains(&s.marginal)));
    let c = j.take_marginal_counts();
    assert_eq!((c.conversions, c.attn_fallback, c.segments as usize), (1, 0, r.segments.len() - 1));

    // A trailing spelling: 0.0 (held); its kana conversion is not a stretch.
    let (reading, sp) = typed("made");
    assert_eq!(sp.len(), 1, "made is a spelling");
    let r = j.judge_spelled(&request("", &reading, &[]), &sp).unwrap();
    assert_eq!(r.segments.len(), 1);
    assert_eq!((r.segments[0].surface.as_str(), r.segments[0].marginal), ("made", 0.0));
    assert_eq!(j.take_marginal_counts(), MarginalCounts::default());

    // An earlier spelling: 1.0; the stretch after it is matched.
    let (reading, sp) = typed("made kyouha");
    assert_eq!(sp.len(), 1);
    let r = j.judge_spelled(&request("", &reading, &[]), &sp).unwrap();
    let spelled = r.segments.iter().find(|s| s.end == sp[0].end).expect("the spelling's segment");
    assert_eq!((spelled.surface.as_str(), spelled.marginal), ("made", 1.0));
    let c = j.take_marginal_counts();
    assert!(c.conversions >= 1 && c.attn_fallback == 0, "{c:?}");
}

/// Every segment of a length-bound response gets 0.0, and nothing is counted.
#[test]
fn length_bound_gets_zero() {
    let _g = model_lock();
    let mut j = open_ime(MarginalSource::Fused);
    let reading = "あ".repeat(j.max_stretch_chars() + 1);
    let r = j.judge(&request("", &reading, &[])).unwrap();
    assert!(r.length_bound);
    assert!(r.segments.iter().all(|s| s.marginal == 0.0));
    assert_eq!(j.take_marginal_counts(), MarginalCounts::default());
}

fn seg(start: usize, end: usize, surface: &str) -> MitsumeSegment {
    MitsumeSegment { start, end, surface: surface.to_string(), alternatives: Vec::new(), unknown: None }
}

fn edge(start: usize, end: usize, surface: &str, attn: f32, fused: Option<f32>) -> DagEdge {
    DagEdge { start, end, surface: surface.to_string(), marginal: 0.5, attn_marginal: attn, fused_marginal: fused }
}

/// E2, E3: the matching on synthetic conversions. Fused when every edge has
/// it; attn when any edge lacks it (the fallback) or under the attn source;
/// an unmatched segment gets 0.0 and is counted; the first matching edge in
/// DAG order wins.
#[test]
fn e2_e3_matching_and_fallback() {
    let segs = [seg(0, 2, "今日"), seg(2, 3, "は"), seg(3, 5, "天気")];
    let dag = vec![
        edge(0, 2, "今日", 0.5, Some(0.75)),
        edge(0, 2, "今日", 0.1, Some(0.1)),
        edge(2, 3, "は", 0.25, Some(1.0)),
        edge(3, 5, "転機", 0.5, Some(0.5)),
    ];
    assert!(judge::has_fused(&dag));
    let st = judge::match_statistic(&segs, &dag, false);
    assert_eq!((st.values.clone(), st.unmatched, st.fused), (vec![0.75, 1.0, 0.0], 1, true));
    let st = judge::match_statistic(&segs, &dag, true);
    assert_eq!((st.values.clone(), st.unmatched, st.fused), (vec![0.5, 0.25, 0.0], 1, true));
    // No fused marginals: attn, recorded as not fused.
    let mut none = dag.clone();
    for e in &mut none {
        e.fused_marginal = None;
    }
    assert!(!judge::has_fused(&none));
    let st = judge::match_statistic(&segs, &none, false);
    assert_eq!((st.values.clone(), st.unmatched, st.fused), (vec![0.5, 0.25, 0.0], 1, false));
    // An empty DAG: every segment unmatched, no fused marginals.
    let st = judge::match_statistic(&segs, &[], false);
    assert_eq!((st.values, st.unmatched, st.fused), (vec![0.0; 3], 3, false));
}
