//! `--composer-check` (M007 SC2, E6, E7, N4): the line order and format,
//! identical and differing non-latency sections, the wrong-commit, AJIMEE and
//! p95 limits at their exact boundaries, the old composer report differing
//! from the previous default, the header and latency errors, the options and
//! the built command's exit statuses.

use std::path::{Path, PathBuf};
use std::process::Command as Process;

use fluentim_eval::cli::{Command, parse};
use fluentim_eval::composer_check;

const ARGS: &str = "--model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 3 --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39";

/// A report with wrong-commit rate `wc`, AJIMEE `aj` (of 184), the typing
/// line `hold` and judgment p95 `p95` (`None`: no `== latency ==`).
fn report_with(commit: &str, wc: &str, aj: (u32, &str), hold: &str, p95: Option<&str>) -> String {
    let mut s = format!(
        "== header ==\ntool: fluentim-eval\ncommit: {commit}\nmachine: AMD Ryzen 7 9800X3D 8-Core Processor\n\
         runtime: own\nmodel: zenz-v3.1-xsmall\nseed: 20261211\nsubset: full\nargs: {ARGS}\n\
         == data ==\nkeystroke lines: 5192, round-trip failures: 0\n\
         == typing ==\ncorpus: ud-gsd test, lines: 328\nwrong-commit rate: {wc}%\nhold rate: {hold}%\n\
         == conversion ==\najimee exact match: {}/184 ({}%)\n",
        aj.0, aj.1
    );
    if let Some(p) = p95 {
        s.push_str(&format!(
            "== latency ==\npasses: 3\nthreads: 8\njudgment p50: 12.94 ms\njudgment p95: {p} ms\npass 1 judgment p95: 1.00 ms\n"
        ));
    }
    s
}

fn previous() -> String {
    report_with("prev", "6.83", (135, "73.37"), "72.62", Some("60.46"))
}

fn old() -> String {
    report_with("old", "6.83", (135, "73.37"), "72.62", Some("60.46"))
}

fn own(wc: &str, aj: (u32, &str), p95: &str) -> String {
    report_with("own", wc, aj, "72.62", Some(p95))
}

fn check(own: &str) -> (String, bool) {
    composer_check::check(&previous(), &old(), own).unwrap()
}

#[test]
fn identical_sections_print_every_line_in_order_and_pass() {
    let (text, pass) = check(&own("6.83", (135, "73.37"), "60.46"));
    assert!(pass);
    assert_eq!(
        text,
        "== composer check ==\n\
         non-latency sections: identical\n\
         old composer non-latency sections: identical\n\
         wrong-commit rate: own 6.83% vs previous 6.83%: +0.00 pt (limit +0.10): ok\n\
         ajimee exact match: own 73.37% vs previous 73.37%: not lower: yes\n\
         judgment p95: own 60.46 ms vs old 60.46 ms: +0.00% (limit +5.00%): ok\n\
         verdict: pass\n"
    );
}

#[test]
fn a_differing_line_is_printed_verbatim_and_counted() {
    let r = report_with("own", "6.83", (135, "73.37"), "72.70", Some("60.46"));
    let (text, pass) = check(&r);
    assert!(pass);
    assert_eq!(
        text,
        "== composer check ==\n\
         non-latency sections: 2 differing lines\n\
         -hold rate: 72.62%\n\
         +hold rate: 72.70%\n\
         old composer non-latency sections: identical\n\
         wrong-commit rate: own 6.83% vs previous 6.83%: +0.00 pt (limit +0.10): ok\n\
         ajimee exact match: own 73.37% vs previous 73.37%: not lower: yes\n\
         judgment p95: own 60.46 ms vs old 60.46 ms: +0.00% (limit +5.00%): ok\n\
         verdict: pass\n"
    );
}

#[test]
fn wrong_commit_limit_is_plus_0_10_pt() {
    let (text, pass) = check(&own("6.93", (135, "73.37"), "60.46"));
    assert!(pass);
    assert!(text.contains("wrong-commit rate: own 6.93% vs previous 6.83%: +0.10 pt (limit +0.10): ok\n"), "{text}");
    let (text, pass) = check(&own("6.94", (135, "73.37"), "60.46"));
    assert!(!pass);
    assert!(text.contains("wrong-commit rate: own 6.94% vs previous 6.83%: +0.11 pt (limit +0.10): over\n"), "{text}");
    assert!(text.ends_with("verdict: fail\n"));
    let (text, pass) = check(&own("6.70", (135, "73.37"), "60.46"));
    assert!(pass);
    assert!(text.contains(": -0.13 pt (limit +0.10): ok\n"), "{text}");
}

#[test]
fn ajimee_may_not_be_lower_by_one_item() {
    let (text, pass) = check(&own("6.83", (136, "73.91"), "60.46"));
    assert!(pass);
    assert!(text.contains("ajimee exact match: own 73.91% vs previous 73.37%: not lower: yes\n"), "{text}");
    let (text, pass) = check(&own("6.83", (134, "72.83"), "60.46"));
    assert!(!pass);
    assert!(text.contains("ajimee exact match: own 72.83% vs previous 73.37%: not lower: no\n"), "{text}");
    assert!(text.ends_with("verdict: fail\n"));
}

#[test]
fn p95_limit_is_plus_5_00_percent_rounded_up() {
    let (text, pass) = check(&own("6.83", (135, "73.37"), "63.48"));
    assert!(pass);
    assert!(text.contains("judgment p95: own 63.48 ms vs old 60.46 ms: +5.00% (limit +5.00%): ok\n"), "{text}");
    let (text, pass) = check(&own("6.83", (135, "73.37"), "63.49"));
    assert!(!pass);
    assert!(text.contains("judgment p95: own 63.49 ms vs old 60.46 ms: +5.02% (limit +5.00%): over\n"), "{text}");
    assert!(text.ends_with("verdict: fail\n"));
    let (text, pass) = check(&own("6.83", (135, "73.37"), "58.00"));
    assert!(pass);
    // (58.00 / 60.46 - 1) * 100 = -4.0688..., rounded toward +inf.
    assert!(text.contains("judgment p95: own 58.00 ms vs old 60.46 ms: -4.06% (limit +5.00%): ok\n"), "{text}");
}

#[test]
fn an_old_report_differing_from_the_previous_fails() {
    let o = report_with("old", "6.83", (135, "73.37"), "72.70", Some("60.46"));
    let (text, pass) = composer_check::check(&previous(), &o, &own("6.83", (135, "73.37"), "60.46")).unwrap();
    assert!(!pass);
    assert!(text.contains("\nold composer non-latency sections: 2 differing lines\nwrong-commit rate: "), "{text}");
    assert!(text.ends_with("verdict: fail\n"));
}

#[test]
fn header_mismatch_missing_latency_or_line_is_an_error() {
    let n = own("6.83", (135, "73.37"), "60.46");
    let (p, o) = (previous(), old());
    for (key, from, to) in [
        ("args", "--latency-passes 3", "--latency-passes 1"),
        ("seed", "seed: 20261211", "seed: 1"),
        ("subset", "subset: full", "subset: reduced"),
        ("machine", "machine: AMD", "machine: Intel"),
    ] {
        let bad = |s: &str| s.replacen(from, to, 1);
        for (a, b, c) in [(bad(&p), o.clone(), n.clone()), (p.clone(), bad(&o), n.clone()), (p.clone(), o.clone(), bad(&n))] {
            let e = composer_check::check(&a, &b, &c).unwrap_err().to_string();
            assert!(e.contains(key), "{key}: {e}");
        }
    }
    let no_latency = report_with("old", "6.83", (135, "73.37"), "72.62", None);
    assert!(composer_check::check(&p, &no_latency, &n).is_err());
    let no_latency_own = report_with("own", "6.83", (135, "73.37"), "72.62", None);
    assert!(composer_check::check(&p, &o, &no_latency_own).is_err());
    assert!(composer_check::check(&p, &o, &n.replace("wrong-commit rate: 6.83%\n", "")).is_err());
    assert!(composer_check::check(&p.replace("ajimee exact match", "x"), &o, &n).is_err());
    assert!(composer_check::check(&p, &o, "compare: identical\n").is_err());
    // The p95 of a pass line is not the latency section's p95.
    let only_pass = o.replace("judgment p95: 60.46 ms\n", "");
    assert!(composer_check::check(&p, &only_pass, &n).is_err());
}

#[test]
fn composer_check_options_go_together_and_alone() {
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let three = ["--composer-check", "a", "--latency-old", "b", "--report", "c"];
    let Ok(Command::Run(o)) = parse(args(&three)) else { panic!() };
    let c = o.composer_check.unwrap();
    assert_eq!((c.previous.to_str(), c.old.to_str(), c.own.to_str()), (Some("a"), Some("b"), Some("c")));
    let with = |extra: &[&'static str]| -> Vec<&'static str> { three.iter().chain(extra).copied().collect() };
    for extra in [&["--data", "d"][..], &["--assets", "e"], &["--subset", "smoke"], &["--against", "x"], &["--versus", "x"], &["--curves"]] {
        assert!(parse(args(&with(extra))).is_err(), "{extra:?}");
    }
    assert!(parse(args(&["--composer-check", "a", "--report", "c"])).is_err());
    assert!(parse(args(&["--composer-check", "a", "--latency-old", "b"])).is_err());
    assert!(parse(args(&["--latency-old", "b", "--report", "c"])).is_err());
}

fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, text).unwrap();
    p
}

/// The built command: exit 0 on pass, 1 on fail and on an error (one stderr
/// line, nothing on stdout), 2 on a usage error.
#[test]
fn the_command_exits_0_on_pass_1_on_fail_or_error_2_on_usage() {
    let dir = std::env::temp_dir().join(format!("fluentim-composer-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = write(&dir, "p.txt", &previous());
    let o = write(&dir, "o.txt", &old());
    let run = |args: &[&std::ffi::OsStr]| Process::new(env!("CARGO_BIN_EXE_fluentim-eval")).args(args).output().unwrap();
    let check = |n: &Path| {
        run(&["--composer-check".as_ref(), p.as_os_str(), "--latency-old".as_ref(), o.as_os_str(), "--report".as_ref(), n.as_os_str()])
    };
    let good = write(&dir, "good.txt", &own("6.83", (135, "73.37"), "63.48"));
    let out = check(&good);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.starts_with("== composer check ==\n") && text.ends_with("verdict: pass\n"), "{text}");
    let slow = write(&dir, "slow.txt", &own("6.83", (135, "73.37"), "63.49"));
    let out = check(&slow);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8(out.stdout).unwrap().ends_with("verdict: fail\n"));
    let broken = write(&dir, "broken.txt", &own("6.83", (135, "73.37"), "60.46").replace("seed: 20261211", "seed: 7"));
    let out = check(&broken);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.starts_with("fluentim-eval: error: "), "{err}");
    let out = check(&dir.join("missing.txt"));
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let out = run(&["--composer-check".as_ref(), p.as_os_str(), "--report".as_ref(), good.as_os_str()]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}
