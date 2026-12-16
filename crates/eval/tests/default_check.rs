//! `--default-check` (M008 SC1, SC2, E1, E2, E3, N4): the line order and
//! format, the zero-tolerance boundaries of every compared metric against
//! each file, the context-bearing line from `== slices ==`, the recorded
//! baseline without `runtime:`, the seed/subset/split and missing-line
//! errors, the options and the built command's exit statuses.

use std::path::{Path, PathBuf};
use std::process::Command as Process;

use fluentim_eval::cli::{Command, parse};
use fluentim_eval::default_check;

/// The metrics of one report.
#[derive(Clone)]
struct M {
    wc: &'static str,
    aj: &'static str,
    p95: &'static str,
    /// `None`: no `== slices ==` section.
    ctx: Option<&'static str>,
    hold: &'static str,
    keys: &'static str,
    mozc: &'static str,
    rss: Option<&'static str>,
}

/// A report with the header lines `head` (after `machine:`) and metrics `m`.
fn report(head: &str, m: &M) -> String {
    let mut s = format!(
        "== header ==\ntool: fluentim-eval\ncommit: abc\nmachine: AMD Ryzen 7 9800X3D 8-Core Processor\n{head}\
         == data ==\nkeystroke lines: 5192, round-trip failures: 0\n\
         == typing ==\ncorpus: ud-gsd test, lines: 328\nwrong-commit rate: {}%\nhold rate: {}%\n\
         keystrokes until flush: mean {}, p50 33.000, p95 52.000\n\
         == conversion ==\najimee exact match: 1/184 ({}%)\nmozc regression accuracy: {}\n",
        m.wc, m.hold, m.keys, m.aj, m.mozc
    );
    if let Some(c) = m.ctx {
        s.push_str(&format!("== slices ==\ncontext-bearing exact match: {c}\nslice numbers: not exercised (0 items)\n"));
    }
    s.push_str(&format!(
        "== latency ==\npasses: 3\nthreads: 8\njudgment p50: 12.62 ms\njudgment p95: {} ms\npass 1 judgment p95: 1.00 ms\n",
        m.p95
    ));
    if let Some(r) = m.rss {
        s.push_str(&format!("peak resident memory: {r}\n"));
    }
    s
}

const PREV_HEAD: &str = "runtime: own\nmodel: zenz-v3.1-xsmall\nseed: 20261211\nsubset: full\n\
     args: --engine zenz --model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 3 --slices --ablation\n";
/// The recorded baseline's header: no `runtime:` line, sweet-zenz model.
const BASE_HEAD: &str = "model: zenz-v3.1-xsmall\nseed: 20261211\nsubset: full\n\
     args: --model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 3\n";
const MITS_HEAD: &str = "runtime: mitsume\nmodel: mitsume-v1-nano\nseed: 20261211\nsubset: full\n\
     args: --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 3 --threshold-nats 1.0 --strong-nats 3.0 --slices --ablation\n";

fn prev_m() -> M {
    M {
        wc: "6.83",
        aj: "73.37",
        p95: "60.46",
        ctx: Some("70/92 (76.09%)"),
        hold: "72.62",
        keys: "34.800",
        mozc: "64/87 (73.56%)",
        rss: Some("865 MiB"),
    }
}

fn base_m() -> M {
    M { wc: "6.88", aj: "73.37", p95: "65.96", ctx: None, hold: "73.42", keys: "34.800", mozc: "64/87 (73.56%)", rss: Some("757 MiB") }
}

fn mits_m() -> M {
    M {
        wc: "1.81",
        aj: "90.76",
        p95: "16.55",
        ctx: Some("85/92 (92.39%)"),
        hold: "47.68",
        keys: "15.998",
        mozc: "68/87 (78.16%)",
        rss: Some("308 MiB"),
    }
}

fn check3(p: &M, b: &M, m: &M) -> (String, bool) {
    default_check::check(&report(PREV_HEAD, p), &report(BASE_HEAD, b), &report(MITS_HEAD, m)).unwrap()
}

#[test]
fn every_line_in_order_and_pass() {
    let (text, pass) = check3(&prev_m(), &base_m(), &mits_m());
    assert!(pass);
    assert_eq!(
        text,
        "== default check ==\n\
         wrong-commit rate: mitsume 1.81% vs previous 6.83%: not higher: yes\n\
         wrong-commit rate: mitsume 1.81% vs baseline 6.88%: not higher: yes\n\
         ajimee exact match: mitsume 90.76% vs previous 73.37%: not lower: yes\n\
         ajimee exact match: mitsume 90.76% vs baseline 73.37%: not lower: yes\n\
         judgment p95: mitsume 16.55 ms vs previous 60.46 ms: not higher: yes\n\
         judgment p95: mitsume 16.55 ms vs baseline 65.96 ms: not higher: yes\n\
         context-bearing exact match: mitsume 85/92 (92.39%) vs previous 70/92 (76.09%): not lower: yes\n\
         hold rate: mitsume 47.68%, previous 72.62%, baseline 73.42%\n\
         keystrokes until flush mean: mitsume 15.998, previous 34.800, baseline 34.800\n\
         mozc regression accuracy: mitsume 68/87 (78.16%), previous 64/87 (73.56%), baseline 64/87 (73.56%)\n\
         peak resident memory: mitsume 308 MiB, previous 865 MiB, baseline 757 MiB\n\
         verdict: pass\n"
    );
}

#[test]
fn a_missing_reported_line_prints_n_a() {
    let b = M { rss: None, ..base_m() };
    let (text, pass) = check3(&prev_m(), &b, &mits_m());
    assert!(pass);
    assert!(text.contains("peak resident memory: mitsume 308 MiB, previous 865 MiB, baseline n/a\n"), "{text}");
}

/// Equal → yes; one hundredth worse → no, for each metric against each
/// file, and the verdict fails.
#[test]
fn zero_tolerance_boundaries_against_each_file() {
    // wrong-commit: equal to the lower (previous 6.83) passes both; 6.84 fails previous only.
    let p = M { wc: "6.83", ..prev_m() };
    let b = M { wc: "6.90", ..base_m() };
    let (t, pass) = check3(&p, &b, &M { wc: "6.83", ..mits_m() });
    assert!(pass, "{t}");
    assert!(t.contains("wrong-commit rate: mitsume 6.83% vs previous 6.83%: not higher: yes\n"), "{t}");
    let (t, pass) = check3(&p, &b, &M { wc: "6.84", ..mits_m() });
    assert!(!pass);
    assert!(t.contains("wrong-commit rate: mitsume 6.84% vs previous 6.83%: not higher: no\n"), "{t}");
    assert!(t.contains("wrong-commit rate: mitsume 6.84% vs baseline 6.90%: not higher: yes\n"), "{t}");
    assert!(t.ends_with("verdict: fail\n"));
    // against the baseline
    let (t, pass) = check3(&M { wc: "7.00", ..prev_m() }, &b, &M { wc: "6.90", ..mits_m() });
    assert!(pass, "{t}");
    let (t, pass) = check3(&M { wc: "7.00", ..prev_m() }, &b, &M { wc: "6.91", ..mits_m() });
    assert!(!pass);
    assert!(t.contains("wrong-commit rate: mitsume 6.91% vs baseline 6.90%: not higher: no\n"), "{t}");

    // AJIMEE: previous 80.00, baseline 73.37.
    let p = M { aj: "80.00", ..prev_m() };
    let (t, pass) = check3(&p, &base_m(), &M { aj: "80.00", ..mits_m() });
    assert!(pass, "{t}");
    let (t, pass) = check3(&p, &base_m(), &M { aj: "79.99", ..mits_m() });
    assert!(!pass);
    assert!(t.contains("ajimee exact match: mitsume 79.99% vs previous 80.00%: not lower: no\n"), "{t}");
    assert!(t.contains("ajimee exact match: mitsume 79.99% vs baseline 73.37%: not lower: yes\n"), "{t}");
    let p = M { aj: "70.00", ..prev_m() };
    let (t, pass) = check3(&p, &base_m(), &M { aj: "73.37", ..mits_m() });
    assert!(pass, "{t}");
    let (t, pass) = check3(&p, &base_m(), &M { aj: "73.36", ..mits_m() });
    assert!(!pass);
    assert!(t.contains("ajimee exact match: mitsume 73.36% vs baseline 73.37%: not lower: no\n"), "{t}");

    // p95: previous 60.46, baseline 65.96.
    let (t, pass) = check3(&prev_m(), &base_m(), &M { p95: "60.46", ..mits_m() });
    assert!(pass, "{t}");
    let (t, pass) = check3(&prev_m(), &base_m(), &M { p95: "60.47", ..mits_m() });
    assert!(!pass);
    assert!(t.contains("judgment p95: mitsume 60.47 ms vs previous 60.46 ms: not higher: no\n"), "{t}");
    assert!(t.contains("judgment p95: mitsume 60.47 ms vs baseline 65.96 ms: not higher: yes\n"), "{t}");
    let p = M { p95: "70.00", ..prev_m() };
    let (t, pass) = check3(&p, &base_m(), &M { p95: "65.96", ..mits_m() });
    assert!(pass, "{t}");
    let (t, pass) = check3(&p, &base_m(), &M { p95: "65.97", ..mits_m() });
    assert!(!pass);
    assert!(t.contains("judgment p95: mitsume 65.97 ms vs baseline 65.96 ms: not higher: no\n"), "{t}");
}

#[test]
fn context_line_comes_from_slices_with_zero_tolerance() {
    let p = M { ctx: Some("70/92 (76.09%)"), ..prev_m() };
    let (t, pass) = check3(&p, &base_m(), &M { ctx: Some("70/92 (76.09%)"), ..mits_m() });
    assert!(pass, "{t}");
    assert!(t.contains("context-bearing exact match: mitsume 70/92 (76.09%) vs previous 70/92 (76.09%): not lower: yes\n"));
    let (t, pass) = check3(&p, &base_m(), &M { ctx: Some("70/93 (76.08%)"), ..mits_m() });
    assert!(!pass);
    assert!(t.contains("context-bearing exact match: mitsume 70/93 (76.08%) vs previous 70/92 (76.09%): not lower: no\n"), "{t}");
    assert!(t.ends_with("verdict: fail\n"));
    // A context-bearing line outside == slices == does not count.
    let moved = report(MITS_HEAD, &M { ctx: None, ..mits_m() })
        .replace("== latency ==\n", "== latency ==\ncontext-bearing exact match: 85/92 (92.39%)\n");
    assert!(default_check::check(&report(PREV_HEAD, &prev_m()), &report(BASE_HEAD, &base_m()), &moved).is_err());
    // The previous default without slices is an error; the baseline needs none.
    assert!(
        default_check::check(&report(PREV_HEAD, &M { ctx: None, ..prev_m() }), &report(BASE_HEAD, &base_m()), &report(MITS_HEAD, &mits_m()))
            .is_err()
    );
}

#[test]
fn seed_subset_split_mismatch_and_missing_lines_are_errors() {
    let (p, b, m) = (report(PREV_HEAD, &prev_m()), report(BASE_HEAD, &base_m()), report(MITS_HEAD, &mits_m()));
    assert!(!b.contains("runtime:"));
    assert!(default_check::check(&p, &b, &m).is_ok());
    for (key, from, to) in [("seed", "seed: 20261211", "seed: 1"), ("subset", "subset: full", "subset: reduced")] {
        let bad = |s: &str| s.replacen(from, to, 1);
        for (x, y, z) in [(bad(&p), b.clone(), m.clone()), (p.clone(), bad(&b), m.clone()), (p.clone(), b.clone(), bad(&m))] {
            let e = default_check::check(&x, &y, &z).unwrap_err().to_string();
            assert!(e.contains(key), "{key}: {e}");
        }
    }
    let dev = |s: &str| s.replacen("--latency-passes 3", "--latency-passes 3 --typing-split dev", 1);
    for (x, y, z) in [(dev(&p), b.clone(), m.clone()), (p.clone(), dev(&b), m.clone()), (p.clone(), b.clone(), dev(&m))] {
        let e = default_check::check(&x, &y, &z).unwrap_err().to_string();
        assert!(e.contains("typing split"), "{e}");
    }
    // All three dev: same split, accepted.
    assert!(default_check::check(&dev(&p), &dev(&b), &dev(&m)).is_ok());
    // An explicit --typing-split test equals the absent option.
    assert!(default_check::check(&p.replacen("--latency-passes 3", "--latency-passes 3 --typing-split test", 1), &b, &m).is_ok());
    // Machine and args may differ.
    assert!(default_check::check(&p.replacen("machine: AMD", "machine: Intel", 1), &b, &m).is_ok());

    let no_latency = |s: &str| s[..s.find("== latency ==").unwrap()].to_string();
    assert!(default_check::check(&no_latency(&p), &b, &m).is_err());
    assert!(default_check::check(&p, &no_latency(&b), &m).is_err());
    assert!(default_check::check(&p, &b, &no_latency(&m)).is_err());
    assert!(default_check::check(&p, &b, &m.replace("wrong-commit rate: 1.81%\n", "")).is_err());
    assert!(default_check::check(&p, &b.replace("ajimee exact match", "x"), &m).is_err());
    assert!(default_check::check(&p, &b, "compare: identical\n").is_err());
    // The p95 of a pass line is not the latency section's p95.
    assert!(default_check::check(&p.replace("judgment p95: 60.46 ms\n", ""), &b, &m).is_err());
}

#[test]
fn default_check_options_go_together_and_alone() {
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let three = ["--default-check", "a", "--baseline", "b", "--report", "c"];
    let Ok(Command::Run(o)) = parse(args(&three)) else { panic!() };
    let c = o.default_check.unwrap();
    assert_eq!((c.previous.to_str(), c.baseline.to_str(), c.mitsume.to_str()), (Some("a"), Some("b"), Some("c")));
    let with = |extra: &[&'static str]| -> Vec<&'static str> { three.iter().chain(extra).copied().collect() };
    for extra in [
        &["--data", "d"][..],
        &["--assets", "e"],
        &["--subset", "smoke"],
        &["--against", "x"],
        &["--versus", "x"],
        &["--latency-old", "x"],
        &["--composer-check", "x"],
        &["--slices"],
    ] {
        assert!(parse(args(&with(extra))).is_err(), "{extra:?}");
    }
    assert!(parse(args(&["--default-check", "a", "--report", "c"])).is_err());
    assert!(parse(args(&["--default-check", "a", "--baseline", "b"])).is_err());
    assert!(parse(args(&["--baseline", "b", "--report", "c"])).is_err());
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
    let dir = std::env::temp_dir().join(format!("fluentim-default-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = write(&dir, "p.txt", &report(PREV_HEAD, &prev_m()));
    let b = write(&dir, "b.txt", &report(BASE_HEAD, &base_m()));
    let run = |args: &[&std::ffi::OsStr]| Process::new(env!("CARGO_BIN_EXE_fluentim-eval")).args(args).output().unwrap();
    let check = |m: &Path| run(&["--default-check".as_ref(), p.as_os_str(), "--baseline".as_ref(), b.as_os_str(), "--report".as_ref(), m.as_os_str()]);
    let good = write(&dir, "good.txt", &report(MITS_HEAD, &mits_m()));
    let out = check(&good);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.starts_with("== default check ==\n") && text.ends_with("verdict: pass\n"), "{text}");
    assert_eq!(text, check3(&prev_m(), &base_m(), &mits_m()).0);
    let slow = write(&dir, "slow.txt", &report(MITS_HEAD, &M { p95: "60.47", ..mits_m() }));
    let out = check(&slow);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8(out.stdout).unwrap().ends_with("verdict: fail\n"));
    let broken = write(&dir, "broken.txt", &report(MITS_HEAD, &mits_m()).replace("seed: 20261211", "seed: 7"));
    let out = check(&broken);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.starts_with("fluentim-eval: error: "), "{err}");
    let out = check(&dir.join("missing.txt"));
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.starts_with("fluentim-eval: error: ") && err.lines().count() == 1, "{err}");
    let out = run(&["--default-check".as_ref(), p.as_os_str(), "--report".as_ref(), good.as_os_str()]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let out = run(&[
        "--default-check".as_ref(),
        p.as_os_str(),
        "--baseline".as_ref(),
        b.as_os_str(),
        "--report".as_ref(),
        good.as_os_str(),
        "--threads".as_ref(),
        "8".as_ref(),
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The committed recorded baseline (M004, no `runtime:` line, sweet-zenz
/// `model:`) is accepted as `--baseline`.
#[test]
fn the_committed_x86_64_xsmall_baseline_is_accepted() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../eval/baseline/x86_64-xsmall.txt");
    let b = std::fs::read_to_string(path).unwrap();
    assert!(!b.contains("\nruntime: "));
    let (t, pass) = default_check::check(&report(PREV_HEAD, &prev_m()), &b, &report(MITS_HEAD, &mits_m())).unwrap();
    assert!(pass, "{t}");
    assert!(t.contains("wrong-commit rate: mitsume 1.81% vs baseline 6.88%: not higher: yes\n"), "{t}");
    assert!(t.contains("judgment p95: mitsume 16.55 ms vs baseline 65.96 ms: not higher: yes\n"), "{t}");
    assert!(t.contains("peak resident memory: mitsume 308 MiB, previous 865 MiB, baseline 757 MiB\n"), "{t}");
}
