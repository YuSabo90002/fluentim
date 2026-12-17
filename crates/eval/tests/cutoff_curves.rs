//! `--curves` (M006 T005, INTENT SC3): the `== curves ==` line format and the
//! `args:` suffix; shared inference across grid points and confidences equal
//! to fresh replays of every grid point (owner correction "推論を使い回す形に
//! 直して"); the reuse key covers every input of the call; `--curves` leaves
//! the other sections unchanged; latency never goes through the reuse layer.
//!
//! The model tests load zenz-v3.1-xsmall from `FLUENTIM_TEST_ASSETS` (the
//! `share/fluentim` directory of `nix build .#fluentim`) and mitsume-v1-nano
//! from `FLUENTIM_TEST_MITSUME`, and panic when the variable is unset. The
//! test process has no evaluation data directory, so the typed lines and
//! the AJIMEE/Mozc items are a fixed smoke-sized fixture built here with the
//! corpus code.

mod support;

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use fluentim_eval::cli::{self, Command, EngineChoice, Options, TypingSplit};
use fluentim_eval::corpus::ajimee::AjimeeItem;
use fluentim_eval::corpus::build_line;
use fluentim_eval::corpus::mozc::MozcRow;
use fluentim_eval::cutoff::{self, Confidence, CurvePoint, Reuse};
use fluentim_eval::mitsume::{Converted, Mitsume};
use fluentim_eval::mitsume_judge::Converter;
use fluentim_eval::subset::Subset;
use fluentim_eval::{Corpora, latency, report};
use fluentim_rule::{FixedSpan, Judge, Request, Response, SpanCandidate};
use support::TableJudge;

/// Serialises the tests that run Mitsume: two Mitsume runtimes converting at
/// the same time in one process do not give repeatable bits.
static MODEL: Mutex<()> = Mutex::new(());

fn model_lock() -> MutexGuard<'static, ()> {
    MODEL.lock().unwrap_or_else(|e| e.into_inner())
}

fn assets() -> PathBuf {
    let root = std::env::var_os("FLUENTIM_TEST_ASSETS")
        .unwrap_or_else(|| panic!("FLUENTIM_TEST_ASSETS is not set: point it at the share/fluentim directory of `nix build .#fluentim`"));
    PathBuf::from(root)
}

fn line(id: &str, pieces: &[(&str, &str)]) -> fluentim_eval::corpus::TypedLine {
    let p: Vec<(String, String)> = pieces.iter().map(|(g, r)| (g.to_string(), r.to_string())).collect();
    build_line(id, &p).unwrap()
}

/// Typed lines long enough for flushes before the final Enter.
fn lines() -> Vec<fluentim_eval::corpus::TypedLine> {
    vec![
        line(
            "c1",
            &[
                ("今日", "きょう"),
                ("は", "は"),
                ("とても", "とても"),
                ("いい", "いい"),
                ("天気", "てんき"),
                ("な", "な"),
                ("ので", "ので"),
                ("公園", "こうえん"),
                ("に", "に"),
                ("行き", "いき"),
                ("ます", "ます"),
                ("。", "。"),
            ],
        ),
        line(
            "c2",
            &[
                ("私", "わたし"),
                ("は", "は"),
                ("日本語", "にほんご"),
                ("の", "の"),
                ("入力", "にゅうりょく"),
                ("方法", "ほうほう"),
                ("を", "を"),
                ("研究", "けんきゅう"),
                ("して", "して"),
                ("い", "い"),
                ("ます", "ます"),
                ("。", "。"),
            ],
        ),
        line(
            "c3",
            &[
                ("学校", "がっこう"),
                ("に", "に"),
                ("行って", "いって"),
                ("、", "、"),
                ("友達", "ともだち"),
                ("と", "と"),
                ("会った", "あった"),
                ("。", "。"),
            ],
        ),
    ]
}

fn corpora() -> Corpora {
    Corpora {
        typing_corpus: "fixture",
        lines: lines(),
        ajimee: vec![
            AjimeeItem { index: "1".into(), context: "".into(), reading: "きょうはいいてんきです".into(), expected: vec!["今日はいい天気です".into()] },
            AjimeeItem { index: "2".into(), context: "".into(), reading: "あめ".into(), expected: vec!["雨".into()] },
        ],
        mozc: vec![
            MozcRow { file: "oss".into(), label: "a".into(), key: "こうえん".into(), value: "公園".into(), command: "Conversion Expected".into() },
            MozcRow { file: "regression".into(), label: "b".into(), key: "あめ".into(), value: "飴".into(), command: "Conversion Not Match".into() },
        ],
    }
}

fn parse(v: &[&str]) -> Result<Command, cli::UsageError> {
    cli::parse(v.iter().map(|s| s.to_string()))
}

fn opts(v: &[&str]) -> Options {
    match parse(v) {
        Ok(Command::Run(o)) => o,
        other => panic!("{v:?}: {other:?}"),
    }
}

/// A zenz run's options (`--engine zenz`; zenz is no longer the default
/// engine since M008 T010, and these cases were written for it).
fn zenz_opts() -> Options {
    opts(&["--engine", "zenz"])
}

/// An `--engine mitsume` run's options without `--adapter`: the M006
/// adapter the curves are made with (`--curves` cannot be used with
/// `--adapter ime`, the default since M008 T010).
fn m006_opts() -> Options {
    opts(&["--engine", "mitsume"])
}

#[test]
fn curves_flag_args_suffix_and_line_format() {
    // A flag without a value, last in args: for both engines, after the split.
    let o = opts(&["--engine", "zenz", "--curves", "--subset", "reduced", "--latency-passes", "0"]);
    assert!(o.curves);
    assert!(o.canonical_args().ends_with(" --threshold-nats 2.7 --strong-nats 1.39 --curves"), "{}", o.canonical_args());
    let o = opts(&["--engine", "zenz", "--subset", "full", "--typing-split", "dev", "--curves", "--latency-passes", "0"]);
    assert_eq!(o.typing_split, TypingSplit::Dev);
    assert!(o.canonical_args().ends_with(" --typing-split dev --curves"), "{}", o.canonical_args());
    let o = opts(&["--engine", "mitsume", "--curves", "--threshold-nats", "1.5", "--hold", "2", "--typing-split", "dev"]);
    assert_eq!(o.engine, EngineChoice::Mitsume);
    assert_eq!(
        o.canonical_args(),
        "--engine mitsume --subset full --seed 20261211 --threads 8 --latency-passes 3 --threshold-nats 1.5 --hold 2 --typing-split dev --curves"
    );
    assert!(!opts(&[]).curves);
    assert!(!opts(&[]).canonical_args().contains("--curves"));
    // Not with the default adapter (`--adapter ime`).
    assert!(parse(&["--curves"]).is_err());
    // The canonical args parse back to the same options.
    for o in [
        opts(&["--engine", "zenz", "--curves", "--subset", "reduced"]),
        opts(&["--engine", "mitsume", "--curves", "--subset", "reduced", "--threshold-nats", "0.75"]),
    ] {
        assert_eq!(opts(&o.canonical_args().split_whitespace().collect::<Vec<_>>()), o);
    }
    assert!(parse(&["--curves=1"]).is_err());
    assert!(parse(&["--against", "a", "--latency-against", "b", "--report", "c", "--curves"]).is_err());
    assert!(cli::USAGE.contains("[--curves]"));
    // Grids: ascending, fixed; margin holds 2.7, gap holds 0, marginal in (0, 1].
    for g in [&cutoff::MARGIN_GRID[..], &cutoff::GAP_GRID, &cutoff::MARGINAL_GRID] {
        assert!(g.windows(2).all(|w| w[0] < w[1]));
    }
    assert!(cutoff::MARGIN_GRID.contains(&2.7));
    assert!(cutoff::GAP_GRID.contains(&0.0));
    assert!(cutoff::MARGINAL_GRID.iter().all(|&t| t > 0.0 && t <= 1.0));

    // The line format.
    let mut totals = fluentim_eval::typing::Totals {
        implicit_flushes: 8,
        wrong_lines: 1,
        gold_chars: 300,
        held_chars: 213,
        until_flush: vec![3, 4, 6],
        ..Default::default()
    };
    let p = CurvePoint { confidence: Confidence::Margin, threshold: 2.7, totals: totals.clone(), segments: 0, unmatched: 0 };
    assert_eq!(
        cutoff::curve_line(&p),
        "margin 2.7: hold rate 71.00%, wrong-commit rate 12.50%, keystrokes until flush mean 4.333, implicit flushes 8"
    );
    let p = CurvePoint { confidence: Confidence::Gap, threshold: 0.0, ..p };
    assert!(cutoff::curve_line(&p).starts_with("gap 0.0: hold rate 71.00%, "));
    totals.until_flush.clear();
    let p = CurvePoint { confidence: Confidence::Marginal, threshold: 0.05, totals, segments: 40, unmatched: 7 };
    assert_eq!(
        cutoff::curve_line(&p),
        "marginal 0.05: hold rate 71.00%, wrong-commit rate 12.50%, keystrokes until flush mean 0.000, implicit flushes 8, unmatched 7/40"
    );
    let s = cutoff::section(&[p.clone()]);
    assert_eq!(report::render(&[s]), format!("== curves ==\n{}\n", cutoff::curve_line(&p)));
}

fn lines_of(points: &[CurvePoint]) -> Vec<String> {
    points.iter().map(cutoff::curve_line).collect()
}

/// Every point of `fresh` equals the point of `reused` (line and totals).
fn assert_same(fresh: &[CurvePoint], reused: &[CurvePoint]) {
    assert_eq!(lines_of(fresh), lines_of(reused));
    assert_eq!(fresh, reused, "per-point totals");
}

fn load_zenz() -> fluentim_rule::Engine {
    fluentim_eval::replay::load_engine(&assets(), cli::Model::Xsmall, zenz_opts().runtime_options()).expect("load zenz")
}

#[test]
fn reuse_equals_fresh_replays_margin() {
    let cfg = zenz_opts().input_config();
    let lines = lines();
    let mut fresh_engine = load_zenz();
    let (fresh, f) = cutoff::zenz_curves(&mut fresh_engine, cfg, &lines, &cutoff::MARGIN_GRID, false).expect("fresh");
    let mut engine = load_zenz();
    let (reused, r) = cutoff::zenz_curves(&mut engine, cfg, &lines, &cutoff::MARGIN_GRID, true).expect("reused");
    assert_eq!(fresh.len(), cutoff::MARGIN_GRID.len());
    assert!(fresh.iter().all(|p| p.confidence == Confidence::Margin));
    assert_same(&fresh, &reused);
    assert!(r.reused > 0 && r.calls < f.calls, "reuse saves calls: fresh {f:?}, reused {r:?}");
    assert_eq!(r.calls + r.reused, f.calls, "every fresh call is a real call or a reuse");
    // The curve is not flat: the replay is sensitive to the threshold.
    assert_ne!(fresh.first().unwrap().totals, fresh.last().unwrap().totals);
}

/// The Mitsume curves of the fixture, fresh and with reuse, each from a
/// freshly opened quality instance (1 thread), computed once.
fn mitsume_pair() -> &'static (Vec<CurvePoint>, Reuse, Vec<CurvePoint>, Reuse) {
    static PAIR: OnceLock<(Vec<CurvePoint>, Reuse, Vec<CurvePoint>, Reuse)> = OnceLock::new();
    PAIR.get_or_init(|| {
        let _lock = model_lock();
        let dir = support::mitsume_bundle();
        let cfg = m006_opts().input_config();
        let lines = lines();
        let mut m = Mitsume::open(&dir, 1).expect("open Mitsume");
        let (fresh, f) =
            cutoff::mitsume_curves(&mut m, cfg, &lines, &cutoff::GAP_GRID, &cutoff::MARGINAL_GRID, false).expect("fresh");
        drop(m);
        let mut m = Mitsume::open(&dir, 1).expect("open Mitsume");
        let (reused, r) =
            cutoff::mitsume_curves(&mut m, cfg, &lines, &cutoff::GAP_GRID, &cutoff::MARGINAL_GRID, true).expect("reused");
        (fresh, f, reused, r)
    })
}

fn of(points: &[CurvePoint], c: Confidence) -> Vec<CurvePoint> {
    points.iter().filter(|p| p.confidence == c).cloned().collect()
}

#[test]
fn reuse_equals_fresh_replays_gap() {
    let (fresh, f, reused, r) = mitsume_pair();
    let (a, b) = (of(fresh, Confidence::Gap), of(reused, Confidence::Gap));
    assert_eq!(a.len(), cutoff::GAP_GRID.len());
    assert_same(&a, &b);
    assert!(r.reused > 0 && r.calls < f.calls, "fresh {f:?}, reused {r:?}");
    assert_eq!(r.calls + r.reused, f.calls);
    assert_ne!(a.first().unwrap().totals, a.last().unwrap().totals);
}

#[test]
fn reuse_equals_fresh_replays_marginal() {
    let (fresh, _, reused, _) = mitsume_pair();
    let (a, b) = (of(fresh, Confidence::Marginal), of(reused, Confidence::Marginal));
    assert_eq!(a.len(), cutoff::MARGINAL_GRID.len());
    assert_same(&a, &b);
    assert!(a.iter().all(|p| p.segments > 0), "every marginal point counts its judged segments");
    // Both curves come from one set of conversions: the reused run's real
    // calls are fewer than one fresh full replay per point.
    let per_point = mitsume_pair().1.calls / (cutoff::GAP_GRID.len() + cutoff::MARGINAL_GRID.len()) as u64;
    assert!(mitsume_pair().3.calls < per_point * 3, "{:?}", mitsume_pair().3);
}

/// Counts its calls and answers each with a response that names the call
/// (`surviving_candidates` = call number), so a reused answer is visible.
#[derive(Default)]
struct Numbered {
    calls: usize,
}

impl Numbered {
    fn response(&mut self) -> Response {
        self.calls += 1;
        Response {
            segments: Vec::new(),
            draft: Vec::new(),
            fallback_used: false,
            surviving_candidates: self.calls,
            memo: false,
            elapsed: Duration::ZERO,
            length_bound: false,
        }
    }
}

impl Judge for Numbered {
    fn judge(&mut self, _req: &Request<'_>) -> anyhow::Result<Response> {
        Ok(self.response())
    }

    fn judge_spelled(&mut self, _req: &Request<'_>, _spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        Ok(self.response())
    }

    fn draft(&mut self, _reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        let n = self.response().surviving_candidates;
        Ok(vec![SpanCandidate { start: 0, end: n, surface: String::new() }])
    }
}

/// The Mitsume counterpart of [`Numbered`].
#[derive(Default)]
struct NumberedConverter {
    calls: usize,
}

impl Converter for NumberedConverter {
    fn convert(&mut self, _context: &str, _reading: &str, _k: usize) -> anyhow::Result<Converted> {
        self.calls += 1;
        Ok(Converted { candidates: vec![(self.calls.to_string(), 0.0)], segments: Vec::new(), dag: Vec::new() })
    }
}

#[test]
fn reuse_key_covers_every_input() {
    let fixed = [FixedSpan { end: 3, surface: Some("今".to_string()) }];
    let fixed_other = [FixedSpan { end: 3, surface: None }];
    let base = Request { left_context: "私は", reading: "きょうは", fixed: &[], right_context: 3, detect: false, cut: None };
    let sp = [SpanCandidate { start: 0, end: 3, surface: "kyo".to_string() }];
    let sp_other = [SpanCandidate { start: 0, end: 3, surface: "kyou".to_string() }];
    let variants: Vec<(&str, Request<'_>, &[SpanCandidate])> = vec![
        ("left context", Request { left_context: "君は", ..base }, &[]),
        ("left context empty", Request { left_context: "", ..base }, &[]),
        ("reading", Request { reading: "きょうも", ..base }, &[]),
        ("fixed", Request { fixed: &fixed, ..base }, &[]),
        ("fixed surface", Request { fixed: &fixed_other, ..base }, &[]),
        ("right context", Request { right_context: 2, ..base }, &[]),
        ("detect", Request { detect: true, ..base }, &[]),
        ("cut", Request { cut: Some(12), ..base }, &[]),
        ("cut other", Request { cut: Some(6), ..base }, &[]),
        ("spellings", base, &sp),
        ("spellings other", base, &sp_other),
    ];
    let mut inner = Numbered::default();
    let mut cache = cutoff::JudgeCache::new(&mut inner);
    let first = cache.judge_spelled(&base, &[]).unwrap().surviving_candidates;
    let mut seen = vec![first];
    for (what, req, spellings) in &variants {
        let before = cache.reuse;
        let n = cache.judge_spelled(req, spellings).unwrap().surviving_candidates;
        assert_eq!(cache.reuse.calls, before.calls + 1, "{what}: reaches real inference");
        assert!(!seen.contains(&n), "{what}: gets its own result");
        seen.push(n);
    }
    // The method is part of the key.
    let n = cache.judge(&base).unwrap().surviving_candidates;
    assert!(!seen.contains(&n), "judge vs judge_spelled");
    seen.push(n);
    let d = cache.draft("きょうは").unwrap()[0].end;
    assert!(!seen.contains(&d), "draft");
    // An identical request is reused, with the stored result.
    let before = cache.reuse;
    assert_eq!(cache.judge_spelled(&base, &[]).unwrap().surviving_candidates, first);
    for (what, req, spellings) in &variants {
        let again = cache.judge_spelled(req, spellings).unwrap().surviving_candidates;
        assert!(seen.contains(&again), "{what}");
    }
    assert_eq!(cache.draft("きょうは").unwrap()[0].end, d);
    assert_eq!(cache.reuse.calls, before.calls, "identical requests run no inference");
    assert_eq!(cache.reuse.reused, before.reused + variants.len() as u64 + 2);
    // After clear, the same request runs again.
    cache.clear();
    assert_ne!(cache.judge_spelled(&base, &[]).unwrap().surviving_candidates, first);
    drop(cache);

    // Mitsume: context, reading and k.
    let mut inner = NumberedConverter::default();
    let mut cache = cutoff::ConvertCache::new(&mut inner);
    let name = |c: Converted| c.candidates[0].0.clone();
    let first = name(cache.convert("私は", "きょうは", 10).unwrap());
    let mut seen = vec![first.clone()];
    for (what, ctx, reading, k) in
        [("context", "君は", "きょうは", 10), ("empty context", "", "きょうは", 10), ("reading", "私は", "きょうも", 10), ("k", "私は", "きょうは", 5)]
    {
        let before = cache.reuse;
        let n = name(cache.convert(ctx, reading, k).unwrap());
        assert_eq!(cache.reuse.calls, before.calls + 1, "{what}: reaches real inference");
        assert!(!seen.contains(&n), "{what}: gets its own result");
        seen.push(n);
    }
    let before = cache.reuse;
    assert_eq!(name(cache.convert("私は", "きょうは", 10).unwrap()), first);
    assert_eq!((cache.reuse.calls, cache.reuse.reused), (before.calls, before.reused + 1));
    drop(cache);
    assert_eq!(inner.calls, 5);
}

#[test]
fn curves_leave_other_sections_unchanged() {
    let corpora = corpora();
    let without_curves = |s: Vec<report::Section>| s.into_iter().filter(|s| s.name != "curves").collect::<Vec<_>>();
    // zenz: the quality sections, `== golden ==` (score log of the main pass
    // only) and `== distributions ==` are the same.
    let o = Options { subset: Subset::Smoke, latency_passes: 0, ..zenz_opts() };
    let oc = Options { curves: true, ..o.clone() };
    let a = fluentim_eval::zenz_body(&o, &mut load_zenz(), &assets(), &corpora).expect("zenz");
    let b = fluentim_eval::zenz_body(&oc, &mut load_zenz(), &assets(), &corpora).expect("zenz --curves");
    let names: Vec<&str> = b.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["typing", "conversion", "distributions", "curves", "golden"]);
    assert_eq!(b[3].lines.len(), cutoff::MARGIN_GRID.len());
    assert!(!a.iter().any(|s| s.name == "curves"));
    assert_eq!(a, without_curves(b.clone()));
    // The curve line at the run's threshold repeats the main pass.
    let typing = &a[0].lines;
    let hold = typing.iter().find_map(|l| l.strip_prefix("hold rate: ")).unwrap();
    let wrong = typing.iter().find_map(|l| l.strip_prefix("wrong-commit rate: ")).unwrap();
    assert!(b[3].lines.iter().any(|l| l.starts_with(&format!("margin 2.7: hold rate {hold}, wrong-commit rate {wrong},"))), "{:?}", b[3]);
    // Header: only the args line differs, by the suffix.
    let (ha, hb) = (fluentim_eval::header_section(&o), fluentim_eval::header_section(&oc));
    for (x, y) in ha.lines.iter().zip(&hb.lines) {
        if x.starts_with("args: ") {
            assert_eq!(format!("{x} --curves"), *y);
        } else {
            assert_eq!(x, y);
        }
    }

    // Mitsume: `== mitsume ==` (convert calls, result hash) and the quality
    // sections come from the main pass only.
    let _lock = model_lock();
    let dir = support::mitsume_bundle();
    let o = Options { subset: Subset::Smoke, latency_passes: 0, ..m006_opts() };
    let oc = Options { curves: true, ..o.clone() };
    let a = fluentim_eval::mitsume_body(&o, Mitsume::open(&dir, 1).expect("open"), &corpora).expect("mitsume");
    let b = fluentim_eval::mitsume_body(&oc, Mitsume::open(&dir, 1).expect("open"), &corpora).expect("mitsume --curves");
    let names: Vec<&str> = b.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["typing", "conversion", "distributions", "curves", "mitsume"]);
    assert_eq!(b[3].lines.len(), cutoff::GAP_GRID.len() + cutoff::MARGINAL_GRID.len());
    assert!(b[3].lines.iter().filter(|l| l.starts_with("marginal ")).all(|l| l.contains(", unmatched ")));
    assert_eq!(a, without_curves(b.clone()));
    let typing = &a[0].lines;
    let hold = typing.iter().find_map(|l| l.strip_prefix("hold rate: ")).unwrap();
    let wrong = typing.iter().find_map(|l| l.strip_prefix("wrong-commit rate: ")).unwrap();
    let t = format!("{:?}", o.threshold_nats);
    assert!(b[3].lines.iter().any(|l| l.starts_with(&format!("gap {t}: hold rate {hold}, wrong-commit rate {wrong},"))), "{:?}", b[3]);
}

/// Counts the calls that reach it.
struct CountingTable {
    inner: TableJudge,
    calls: usize,
}

impl Judge for CountingTable {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.calls += 1;
        self.inner.judge(req)
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        self.calls += 1;
        self.inner.draft(reading)
    }
}

#[test]
fn latency_pass_never_reuses() {
    let cfg = zenz_opts().input_config();
    let lines = lines();
    let mut judge = CountingTable { inner: TableJudge::new(&[('き', "木")]), calls: 0 };
    let (_, r) = cutoff::zenz_curves(&mut judge, cfg, &lines, &cutoff::MARGIN_GRID, true).expect("curves");
    assert!(r.reused > 0, "the curves replay reused calls");
    // A latency pass on the same judge after the curves replay: one real
    // inner call per judgment it times.
    let before = judge.calls;
    let samples = latency::pass(&mut judge, cfg, &lines).expect("latency");
    assert!(!samples.is_empty());
    assert_eq!(judge.calls - before, samples.len());
    // Twice: no answer is kept between passes either.
    let before = judge.calls;
    let again = latency::pass(&mut judge, cfg, &lines).expect("latency");
    assert_eq!(judge.calls - before, again.len());
    assert_eq!(again.len(), samples.len());
}
