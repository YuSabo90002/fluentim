//! `--against` (yes/no per line, equality, a missing line, model or subset
//! mismatch, the worse verdict's exit 1), and the deleted scorer selection
//! (`--runtime` is a usage error; `--compare` of a
//! record of the upstream zenz scorer is one stderr line and exit 1).

use std::process::Command as Process;

use fluentim_eval::against;
use fluentim_eval::cli::{Command, parse};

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
    assert!(parse(args(&with(&["--data", "d"]))).is_ok());
    // `--assets` (the zenz dictionary and models) was removed in M008 T011.
    for extra in [&["--subset", "smoke"][..], &["--compare", "x"], &["--assets", "e"]] {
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

/// The built command: the deleted selection options exit 2, and `--compare`
/// of a report recorded with the upstream zenz scorer exits 1 with one
/// stderr line.
#[test]
fn the_command_refuses_the_deleted_scorer() {
    let run = |args: &[&std::ffi::OsStr]| Process::new(env!("CARGO_BIN_EXE_fluentim-eval")).args(args).output().unwrap();
    for bad in [&["--runtime", "own"][..], &["--runtime", "upstream", "--subset", "smoke"]] {
        let args: Vec<&std::ffi::OsStr> = bad.iter().map(|s| s.as_ref()).collect();
        let out = run(&args);
        assert_eq!(out.status.code(), Some(2), "{bad:?}");
        assert!(out.stdout.is_empty());
    }
    let dir = std::env::temp_dir().join(format!("fluentim-deleted-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for header in ["", "runtime: upstream\n"] {
        let p = dir.join("sz.txt");
        std::fs::write(
            &p,
            format!("== header ==\ntool: fluentim-eval\nemulation: none\n{header}model: zenz-v3.1-xsmall\nargs: --model xsmall --subset smoke\n== data ==\nx: 1\n"),
        )
        .unwrap();
        let out = run(&["--compare".as_ref(), p.as_os_str()]);
        assert_eq!(out.status.code(), Some(1), "{header:?}");
        assert!(out.stdout.is_empty());
        let err = String::from_utf8(out.stderr).unwrap();
        assert_eq!(err.lines().count(), 1, "{err}");
        assert_eq!(
            err,
            "fluentim-eval: error: the report was recorded with the deleted upstream zenz scorer and cannot be rerun; the zenz path was removed in M008 and the report is a read-only record\n"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The built command after the zenz path was removed (M008 T011): `--engine
/// zenz` prints usage on stderr and exits 2; `--compare` of a zenz report
/// (`runtime: own`, `args:` without `--engine` or with `--engine zenz`)
/// prints one `fluentim-eval: error:` line and exits 1.
#[test]
fn the_command_refuses_the_removed_zenz_path() {
    let run = |args: &[&std::ffi::OsStr]| Process::new(env!("CARGO_BIN_EXE_fluentim-eval")).args(args).output().unwrap();
    for bad in [&["--engine", "zenz"][..], &["--engine", "zenz", "--subset", "reduced"], &["--engine=zenz"]] {
        let args: Vec<&std::ffi::OsStr> = bad.iter().map(|s| s.as_ref()).collect();
        let out = run(&args);
        assert_eq!(out.status.code(), Some(2), "{bad:?}");
        assert!(out.stdout.is_empty());
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains("removed in M008") && err.contains(fluentim_eval::cli::USAGE), "{err}");
    }
    let dir = std::env::temp_dir().join(format!("fluentim-zenz-removed-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for args in [
        "--model xsmall --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --kernel auto",
        "--engine zenz --model xsmall --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --activations int8",
    ] {
        let p = dir.join("own.txt");
        std::fs::write(
            &p,
            format!("== header ==\ntool: fluentim-eval\nemulation: none\nruntime: own\nmodel: zenz-v3.1-xsmall\nargs: {args}\n== data ==\nx: 1\n"),
        )
        .unwrap();
        let out = run(&["--compare".as_ref(), p.as_os_str()]);
        assert_eq!(out.status.code(), Some(1), "{args}");
        assert!(out.stdout.is_empty());
        let err = String::from_utf8(out.stderr).unwrap();
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(err.starts_with("fluentim-eval: error: ") && err.contains("removed in M008") && err.contains("read-only record"), "{err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
