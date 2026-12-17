//! `--sweep --reference <file>` (M008 T006, INTENT E9, N8, owner ruling C5
//! and the 2026-12-16 homophone ruling): the grid (`GAP_GRID` ×
//! `STRONG_GRID`), the selection rule on a synthetic reference and grid
//! (ties broken by the larger threshold, then the larger strong), shared
//! inference equal to a fresh replay at two grid points on the IME's Mitsume
//! judge (bundle `FLUENTIM_TEST_MITSUME_IME`; panics when unset), a
//! byte-identical second run, the dev-split-only rule (exit 2), a reference
//! with another seed (exit 1, one error line), and the `command:` line
//! round-tripping through the argument parser.

use std::path::PathBuf;
use std::process::Command as Process;
use std::sync::Mutex;

use fluentim_eval::cli::{self, Adapter, Command, EngineChoice, Options, TypingSplit};
use fluentim_eval::corpus::{TypedLine, build_line};
use fluentim_eval::cutoff::GAP_GRID;
use fluentim_eval::sweep::{self, Reference, STRONG_GRID};
use fluentim_eval::typing::Totals;

/// Serialises the tests that run Mitsume.
static MODEL: Mutex<()> = Mutex::new(());

fn parse(v: &[&str]) -> Result<Command, cli::UsageError> {
    cli::parse(v.iter().map(|s| s.to_string()))
}

fn opts(v: &[&str]) -> Options {
    match parse(v) {
        Ok(Command::Run(o)) => o,
        other => panic!("{v:?}: {other:?}"),
    }
}

const SWEEP: [&str; 11] = [
    "--engine",
    "mitsume",
    "--adapter",
    "ime",
    "--subset",
    "full",
    "--typing-split",
    "dev",
    "--sweep",
    "--reference",
    "eval/baseline/ref.txt",
];

#[test]
fn strong_grid_is_ascending_positive_and_has_the_current_value() {
    assert_eq!(STRONG_GRID, [0.25, 0.5, 0.75, 1.0, 1.25, 1.39, 1.5, 1.75, 2.0, 2.5, 3.0]);
    assert!(STRONG_GRID.windows(2).all(|w| w[0] < w[1]));
    assert!(STRONG_GRID.iter().all(|&s| s > 0.0));
    assert!(STRONG_GRID.contains(&sweet_fcitx5::MITSUME_STRONG_NATS));
    let g = sweep::grid();
    assert_eq!(g.len(), GAP_GRID.len() * STRONG_GRID.len());
    assert_eq!(g.len(), 220);
    assert_eq!(g[0], (GAP_GRID[0], STRONG_GRID[0]));
    assert_eq!(g[1], (GAP_GRID[0], STRONG_GRID[1]));
    assert_eq!(g[STRONG_GRID.len()], (GAP_GRID[1], STRONG_GRID[0]));
    assert_eq!(*g.last().unwrap(), (GAP_GRID[GAP_GRID.len() - 1], STRONG_GRID[STRONG_GRID.len() - 1]));
}

/// Totals with the given wrong-commit rate and hold rate in hundredths of a
/// percent (10000 flushes, 10000 gold characters).
fn totals(wrong: u64, hold: u64) -> Totals {
    Totals {
        implicit_flushes: 10000,
        wrong_lines: wrong,
        gold_chars: 10000,
        held_chars: hold,
        until_flush: vec![3, 4],
        ..Totals::default()
    }
}

fn reference(hold: &str) -> Reference {
    Reference {
        model: "zenz-v3.1-xsmall".into(),
        file: "ref.txt".into(),
        wrong_commit: "6.19".into(),
        hold: hold.into(),
        until_flush_mean: "35.747".into(),
    }
}

#[test]
fn rule_on_a_synthetic_grid_with_ties() {
    let points = [(1.0, 0.5), (1.0, 1.0), (2.0, 0.5), (2.0, 1.0), (3.0, 0.5), (3.0, 1.0)];
    let t = [
        totals(250, 5000), // feasible, wrong 2.50
        totals(200, 6000), // feasible, wrong 2.00
        totals(200, 6500), // feasible, wrong 2.00 (tie, larger threshold)
        totals(200, 6939), // feasible (equal hold), wrong 2.00 (tie, same threshold, larger strong)
        totals(100, 6940), // infeasible: lower wrong-commit, hold above the reference
        totals(300, 1000), // feasible, wrong 3.00
    ];
    let (out, chosen) = sweep::render("ARGS", &reference("69.39"), &points, &t);
    assert!(chosen);
    let l: Vec<&str> = out.lines().collect();
    assert_eq!(l[0], "command: fluentim-eval ARGS");
    assert_eq!(l[1], sweep::RULE);
    assert_eq!(
        l[1],
        "rule: among grid points whose dev hold rate <= the reference dev hold rate, the lowest dev wrong-commit rate; ties: the larger threshold-nats, then the larger strong-nats"
    );
    assert_eq!(
        l[2],
        "reference zenz-v3.1-xsmall (ref.txt): wrong-commit rate 6.19%, hold rate 69.39%, keystrokes until flush mean 35.747"
    );
    assert_eq!(l[3], "threshold-nats 1.0 strong-nats 0.5: wrong-commit rate 2.50%, hold rate 50.00%, keystrokes until flush mean 3.500, feasible: yes");
    assert_eq!(l[7], "threshold-nats 3.0 strong-nats 0.5: wrong-commit rate 1.00%, hold rate 69.40%, keystrokes until flush mean 3.500, feasible: no");
    assert_eq!(l.len(), 3 + points.len() + 1);
    assert_eq!(*l.last().unwrap(), "chosen: threshold-nats 2.0 strong-nats 1.0 (dev hold rate 69.39% <= reference dev hold rate 69.39%)");

    // Tie on wrong-commit between two thresholds, same strong: the larger
    // threshold wins.
    let points = [(1.0, 1.0), (2.0, 1.0)];
    let (out, _) = sweep::render("A", &reference("50.00"), &points, &[totals(100, 4000), totals(100, 4500)]);
    assert!(out.ends_with("chosen: threshold-nats 2.0 strong-nats 1.0 (dev hold rate 45.00% <= reference dev hold rate 50.00%)\n"), "{out}");
    // Same threshold: the larger strong wins.
    let points = [(1.0, 0.5), (1.0, 1.5)];
    let (out, _) = sweep::render("A", &reference("50.00"), &points, &[totals(100, 4000), totals(100, 4500)]);
    assert!(out.ends_with("chosen: threshold-nats 1.0 strong-nats 1.5 (dev hold rate 45.00% <= reference dev hold rate 50.00%)\n"), "{out}");
    // No feasible point: chosen none, not chosen.
    let (out, chosen) = sweep::render("A", &reference("10.00"), &points, &[totals(100, 4000), totals(100, 4500)]);
    assert!(!chosen);
    assert!(out.ends_with("chosen: none (no grid point has a dev hold rate <= reference dev hold rate 10.00%)\n"), "{out}");
}

#[test]
fn reference_must_be_a_dev_report_with_the_same_seed_and_subset() {
    let report = |args: &str, seed: &str, subset: &str| {
        format!(
            "== header ==\ntool: fluentim-eval\nmodel: zenz-v3.1-xsmall\nseed: {seed}\nsubset: {subset}\nargs: {args}\n== data ==\nx\n== typing ==\ncorpus: ud-gsd dev, lines: 3\nwrong-commit rate: 6.19%\nhold rate: 69.39%\nkeystrokes until flush: mean 35.747, p50 30.000, p95 90.000\n== conversion ==\n"
        )
    };
    let dev = "--model xsmall --subset full --seed 20261211 --typing-split dev";
    let r = sweep::read_reference(&report(dev, "20261211", "full"), "f", 20261211, "full").expect("valid");
    assert_eq!(r, Reference {
        model: "zenz-v3.1-xsmall".into(),
        file: "f".into(),
        wrong_commit: "6.19".into(),
        hold: "69.39".into(),
        until_flush_mean: "35.747".into(),
    });
    let e = sweep::read_reference(&report(dev, "1", "full"), "f", 20261211, "full").unwrap_err();
    assert!(format!("{e:#}").contains("seed"), "{e:#}");
    let e = sweep::read_reference(&report(dev, "20261211", "reduced"), "f", 20261211, "full").unwrap_err();
    assert!(format!("{e:#}").contains("subset"), "{e:#}");
    let e = sweep::read_reference(&report("--model xsmall --subset full", "20261211", "full"), "f", 20261211, "full")
        .unwrap_err();
    assert!(format!("{e:#}").contains("--typing-split dev"), "{e:#}");
}

#[test]
fn sweep_arguments_and_usage_errors() {
    let o = opts(&SWEEP);
    assert_eq!(o.engine, EngineChoice::Mitsume);
    assert_eq!(o.adapter, Adapter::Ime);
    assert_eq!(o.typing_split, TypingSplit::Dev);
    assert_eq!(o.latency_passes, 0);
    assert_eq!(o.sweep, Some(PathBuf::from("eval/baseline/ref.txt")));
    let err = |v: &[&str]| match parse(v) {
        Err(e) => e.0,
        other => panic!("{v:?}: {other:?}"),
    };
    // The test split is never used to pick thresholds.
    let mut test = SWEEP.to_vec();
    test[7] = "test";
    assert!(err(&test).contains("--typing-split dev"), "{}", err(&test));
    let mut no_split = SWEEP.to_vec();
    no_split.drain(6..8);
    assert!(err(&no_split).contains("--typing-split dev"));
    // Zenz: the sweep is Mitsume only (`--engine zenz`: without `--engine` a
    // run is Mitsume since M008 T010).
    assert!(err(&["--engine", "zenz", "--sweep", "--reference", "r", "--subset", "full", "--typing-split", "dev"]).contains("needs --engine mitsume"));
    // Latency, compare and the report sections are refused.
    for extra in [&["--latency-passes", "3"][..], &["--compare", "x"], &["--slices"], &["--ablation"]] {
        let mut v = SWEEP.to_vec();
        v.extend_from_slice(extra);
        err(&v);
    }
    let mut v = SWEEP.to_vec();
    v.extend_from_slice(&["--latency-passes", "0"]);
    assert_eq!(opts(&v).latency_passes, 0);
    assert!(err(&["--engine", "mitsume", "--sweep", "--subset", "full", "--typing-split", "dev"]).contains("--reference"));
    assert!(err(&["--engine", "mitsume", "--reference", "r"]).contains("--sweep"));
}

#[test]
fn command_line_round_trips_through_the_parser() {
    for v in [
        SWEEP.to_vec(),
        [&SWEEP[..], &["--hold", "2", "--quality-threads", "4", "--seed", "7", "--threshold-nats", "1.5"]].concat(),
        [&["--engine", "mitsume", "--subset", "full", "--typing-split", "dev"][..], &SWEEP[8..]].concat(),
    ] {
        let o = opts(&v);
        let command = o.sweep_command().expect("a sweep");
        assert!(command.ends_with(" --sweep --reference eval/baseline/ref.txt"), "{command}");
        let again = opts(&command.split_whitespace().collect::<Vec<_>>());
        assert_eq!(again, o, "{command}");
        assert_eq!(again.sweep_command().unwrap(), command);
    }
    // A report run has no sweep command.
    assert!(opts(&["--engine", "mitsume"]).sweep_command().is_none());
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_fluentim-eval")
}

#[test]
fn exit_status_two_on_the_test_split() {
    let out = Process::new(bin())
        .args(["--sweep", "--reference", "eval/baseline/own-x86_64-xsmall-dev-m006.txt", "--engine", "mitsume", "--adapter", "ime"])
        .args(["--typing-split", "test"])
        .output()
        .expect("run");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--typing-split dev"));
    assert!(out.stdout.is_empty());
}

#[test]
fn exit_status_one_on_a_reference_with_another_seed() {
    let dir = std::env::temp_dir().join(format!("fluentim-eval-sweep-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("ref.txt");
    std::fs::write(
        &file,
        "== header ==\ntool: fluentim-eval\nmodel: zenz-v3.1-xsmall\nseed: 1\nsubset: full\nargs: --model xsmall --subset full --seed 1 --typing-split dev\n== typing ==\nwrong-commit rate: 6.19%\nhold rate: 69.39%\nkeystrokes until flush: mean 35.747, p50 1.000, p95 2.000\n",
    )
    .unwrap();
    let out = Process::new(bin())
        .args(["--engine", "mitsume", "--adapter", "ime", "--subset", "full", "--typing-split", "dev", "--sweep", "--reference"])
        .arg(&file)
        .output()
        .expect("run");
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.contains("seed"), "{err}");
    assert!(out.stdout.is_empty());
}

fn line(id: &str, pieces: &[(&str, &str)]) -> TypedLine {
    let p: Vec<(String, String)> = pieces.iter().map(|(g, r)| (g.to_string(), r.to_string())).collect();
    build_line(id, &p).unwrap()
}

fn lines() -> Vec<TypedLine> {
    vec![
        line(
            "s1",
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
        line("s2", &[("雨", "あめ"), ("が", "が"), ("降って", "ふって"), ("き", "き"), ("た", "た"), ("。", "。")]),
    ]
}

fn ime_bundle() -> PathBuf {
    match std::env::var_os("FLUENTIM_TEST_MITSUME_IME") {
        Some(p) => PathBuf::from(p),
        None => panic!(
            "FLUENTIM_TEST_MITSUME_IME is not set: point it at the share/fluentim/mitsume-v1-nano directory of `nix build .#fluentim`"
        ),
    }
}

#[test]
fn shared_equals_fresh_at_two_grid_points_and_reruns_byte_identical() {
    let _lock = MODEL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = ime_bundle();
    let o = opts(&SWEEP);
    let cfg = o.input_config();
    let lines = lines();
    let points = [(GAP_GRID[0], STRONG_GRID[0]), (GAP_GRID[11], STRONG_GRID[5])];
    let run = |reuse: bool| {
        let mut j = fluentim_eval::mitsume::ImeJudge::open(&dir, 1).expect("open ImeJudge");
        sweep::sweep_totals(&mut j, cfg, &lines, &points, reuse).expect("sweep")
    };
    let (fresh, rf) = run(false);
    let (shared, rs) = run(true);
    assert_eq!(fresh, shared);
    assert_eq!(rf.reused, 0);
    assert!(rs.reused > 0, "{rs:?}");
    // Each point also equals a plain replay at that point.
    for (&(t, s), tot) in points.iter().zip(&shared) {
        let mut c = cfg;
        c.rule.threshold_nats = t;
        c.rule.strong_nats = s;
        let mut j = fluentim_eval::mitsume::ImeJudge::open(&dir, 1).expect("open ImeJudge");
        assert_eq!(&fluentim_eval::typing::replay_lines(&mut j, c, &lines).expect("replay"), tot);
    }
    // The rendered stdout of two runs is byte for byte the same.
    let command = o.sweep_command().unwrap();
    let r = reference("90.00");
    let (a, _) = sweep::render(&command, &r, &points, &shared);
    let (again, _) = run(true);
    let (b, _) = sweep::render(&command, &r, &points, &again);
    assert_eq!(a, b);
}
