//! `--against` (yes/no per line, equality, a missing line, model or subset
//! mismatch, the worse verdict's exit 1) and `--score-delta` (options and the
//! `== score delta ==` section).

use std::process::Command as Process;

use fluentim_eval::against;
use fluentim_eval::cli::{Command, parse};
use fluentim_eval::delta;
use fluentim_rule::ScoreCall;
use fluentim_runtime::{Family, Scored};

fn report(model: &str, subset: &str, wc: &str, hold: &str, ku: &str, aj: &str, p95: &str) -> String {
    format!(
        "== header ==\ntool: fluentim-eval\nmodel: {model}\nsubset: {subset}\nargs: x\n== typing ==\n\
         wrong-commit rate: {wc}%\nlines with a wrong commit: 1/2 (50.00%)\nhold rate: {hold}%\n\
         keystrokes until flush: mean {ku}, p50 1.000, p95 2.000\n== conversion ==\n\
         ajimee exact match: 1/2 ({aj}%)\n== latency ==\njudgment p95: {p95} ms\npass 1 judgment p95: 1.00 ms\n"
    )
}

fn base() -> String {
    report("zenz-v3.1-xsmall", "full", "6.88", "73.42", "34.800", "73.37", "65.96")
}

fn latency() -> String {
    report("zenz-v3.1-xsmall", "full", "6.88", "73.42", "34.800", "73.37", "66.80")
}

fn texts(r: &str) -> (Vec<String>, String, bool) {
    let lines = against::compare(&base(), &latency(), r).unwrap();
    let (text, ok) = against::render(&lines);
    (lines.into_iter().map(|l| l.text).collect(), text, ok)
}

#[test]
fn every_line_better_or_equal_is_not_worse() {
    let r = report("zenz-v3.1-xsmall", "full", "6.83", "72.62", "34.425", "73.37", "60.46");
    let (lines, text, ok) = texts(&r);
    assert!(ok);
    assert_eq!(
        text,
        "== against ==\n\
         wrong-commit rate: 6.83% vs 6.88%: not higher: yes\n\
         hold rate: 72.62% vs 73.42%: not higher: yes\n\
         keystrokes until flush mean: 34.425 vs 34.800: not higher: yes\n\
         ajimee exact match: 73.37% vs 73.37%: not lower: yes\n\
         judgment p95: 60.46 ms vs 66.80 ms: not higher: yes\n\
         verdict: not worse\n"
    );
    assert_eq!(lines.len(), 5);
    // Equal everywhere (p95 equal to the latency baseline) is not worse.
    let same = report("zenz-v3.1-xsmall", "full", "6.88", "73.42", "34.800", "73.37", "66.80");
    assert!(texts(&same).2);
}

#[test]
fn each_line_says_no_when_worse_and_the_verdict_is_worse() {
    let good = ["6.88", "73.42", "34.800", "73.37", "66.80"];
    let bad = ["6.89", "73.43", "34.801", "73.36", "66.81"];
    let words = ["not higher", "not higher", "not higher", "not lower", "not higher"];
    for i in 0..5 {
        let mut v = good;
        v[i] = bad[i];
        let r = report("zenz-v3.1-xsmall", "full", v[0], v[1], v[2], v[3], v[4]);
        let (lines, text, ok) = texts(&r);
        assert!(!ok, "line {i}");
        assert!(text.ends_with("verdict: worse\n"));
        for (j, l) in lines.iter().enumerate() {
            let want = if i == j { "no" } else { "yes" };
            assert!(l.ends_with(&format!("{}: {want}", words[j])), "{i} {j}: {l}");
        }
    }
}

#[test]
fn a_missing_line_or_another_model_or_subset_is_an_error() {
    let r = report("zenz-v3.1-xsmall", "full", "6.83", "72.62", "34.425", "73.37", "60.46");
    let missing = r.replace("hold rate: 72.62%\n", "");
    assert!(against::compare(&base(), &latency(), &missing).is_err());
    let no_p95 = latency().replace("judgment p95: 66.80 ms\n", "");
    assert!(against::compare(&base(), &no_p95, &r).is_err());
    let small = report("zenz-v3.1-small (uncalibrated)", "full", "6.83", "72.62", "34.425", "73.37", "60.46");
    assert!(against::compare(&base(), &latency(), &small).is_err());
    let reduced = report("zenz-v3.1-xsmall", "reduced", "6.83", "72.62", "34.425", "73.37", "60.46");
    assert!(against::compare(&base(), &latency(), &reduced).is_err());
}

#[test]
fn against_options_go_together_and_alone() {
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let three = ["--against", "a", "--latency-against", "b", "--report", "c"];
    let Ok(Command::Run(o)) = parse(args(&three)) else { panic!() };
    let a = o.against.unwrap();
    assert_eq!((a.quality.to_str(), a.latency.to_str(), a.report.to_str()), (Some("a"), Some("b"), Some("c")));
    let with = |extra: &[&'static str]| -> Vec<&'static str> { three.iter().chain(extra).copied().collect() };
    assert!(parse(args(&with(&["--data", "d", "--assets", "e"]))).is_ok());
    for extra in [&["--subset", "smoke"][..], &["--runtime", "own"], &["--score-delta"], &["--compare", "x"]] {
        assert!(parse(args(&with(extra))).is_err(), "{extra:?}");
    }
    assert!(parse(args(&["--against", "a", "--report", "c"])).is_err());
    assert!(parse(args(&["--latency-against", "b"])).is_err());
}

/// The built command: exit 0 for not worse, 1 for worse and for a missing line.
#[test]
fn the_command_exits_1_for_worse_and_for_a_missing_line() {
    let dir = std::env::temp_dir().join(format!("fluentim-against-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, text: &str| {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        p
    };
    let q = write("q.txt", &base());
    let l = write("l.txt", &latency());
    let run = |r: &std::path::Path| {
        Process::new(env!("CARGO_BIN_EXE_fluentim-eval"))
            .args(["--against".as_ref(), q.as_os_str(), "--latency-against".as_ref(), l.as_os_str(), "--report".as_ref(), r.as_os_str()])
            .output()
            .unwrap()
    };
    let good = write("good.txt", &report("zenz-v3.1-xsmall", "full", "6.83", "72.62", "34.425", "73.37", "60.46"));
    let out = run(&good);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8(out.stdout).unwrap().ends_with("verdict: not worse\n"));
    let worse = write("worse.txt", &report("zenz-v3.1-xsmall", "full", "6.83", "72.62", "34.425", "73.37", "70.00"));
    let out = run(&worse);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("judgment p95: 70.00 ms vs 66.80 ms: not higher: no\n") && text.ends_with("verdict: worse\n"));
    let broken = write("broken.txt", &base().replace("hold rate: 73.42%\n", ""));
    let out = run(&broken);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(String::from_utf8(out.stderr).unwrap().lines().count(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn score_delta_is_an_own_runtime_option_and_ends_args() {
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let Ok(Command::Run(o)) = parse(args(&["--runtime", "own", "--score-delta", "--subset", "reduced"])) else { panic!() };
    assert!(o.score_delta);
    assert!(o.canonical_args().ends_with(" --score-delta"));
    assert!(parse(args(&["--runtime", "sweet-zenz", "--score-delta"])).is_err());
    let Ok(Command::Run(o)) = parse(args(&[])) else { panic!() };
    assert!(!o.score_delta && !o.canonical_args().contains("--score-delta"));
}

#[test]
fn the_score_delta_section_skips_too_long_and_prints_three_decimals() {
    let call = |scored: Scored, n: usize| ScoreCall {
        family: Family::Context,
        prompt: "p".to_string(),
        candidates: (0..n).map(|i| i.to_string()).collect(),
        scored,
    };
    let calls = [
        call(Scored::Scores(vec![-1.0, -2.0]), 2),
        call(Scored::TooLong { tokens: 1025 }, 1),
        call(Scored::Scores(vec![-3.5]), 1),
    ];
    let old = [Some(vec![-1.25, -2.0]), None, Some(vec![-3.0])];
    let d = delta::deltas(&calls, &old);
    assert_eq!(d, vec![0.25, 0.0, -0.5]);
    assert_eq!(
        delta::section(&d).lines,
        [
            "scored candidates: 3",
            "nonzero deltas: 2",
            "delta (own - sweet-zenz): min -0.500, p10 -0.500, p50 0.000, p90 0.250, max 0.250",
            "abs delta: p50 0.250, p95 0.500, max 0.500",
        ]
    );
}
