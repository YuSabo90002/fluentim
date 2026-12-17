//! `--versus <zenz report> --report <mitsume report>` (INTENT SC2, SC5, E4):
//! the line order and format, the comparison direction per metric, equality
//! at printed precision counting as not worse, exit 1 on a missing line or on
//! differing subset, seed or split, and exit 0 when Mitsume is worse.

use std::process::Command as Process;

use fluentim_eval::cli::{Command, parse};
use fluentim_eval::versus;

/// The printed values of one report, in the `--versus` metric order.
#[derive(Clone)]
struct V {
    aj: &'static str,
    oss: &'static str,
    reg: &'static str,
    mozc: &'static str,
    wc: &'static str,
    hold: &'static str,
    ku: &'static str,
    p50: &'static str,
    p95: &'static str,
    rss: &'static str,
}

const ZENZ: V = V {
    aj: "73.37",
    oss: "77.45",
    reg: "72.41",
    mozc: "76.34",
    wc: "6.83",
    hold: "72.62",
    ku: "34.425",
    p50: "12.94",
    p95: "60.46",
    rss: "865",
};

fn report(runtime: &str, subset: &str, seed: &str, split: &str, v: &V, args: &str) -> String {
    format!(
        "== header ==\ntool: fluentim-eval\nmachine: test cpu\nruntime: {runtime}\nmodel: m\nseed: {seed}\n\
         subset: {subset}\nargs: {args}\n== data ==\najimee items: 200, typable readings: 184\n\
         == typing ==\ncorpus: ud-gsd {split}, lines: 328\nwrong-commit rate: {wc}%\n\
         lines with a wrong commit: 50/328 (15.24%)\nhold rate: {hold}%\n\
         keystrokes until flush: mean {ku}, p50 32.000, p95 52.000\n== conversion ==\n\
         ajimee exact match: 135/184 ({aj}%)\najimee MinCER: 3.32%\n\
         mozc oss Conversion Expected: 153/216 (70.83%)\nmozc oss accuracy: 237/306 ({oss}%)\n\
         mozc regression Conversion Expected: 63/87 (72.41%)\nmozc regression accuracy: 63/87 ({reg}%)\n\
         mozc Conversion Expected: 216/303 (71.29%)\nmozc accuracy: 300/393 ({mozc}%)\n\
         == latency ==\npasses: 3\nthreads: 8\ncpus: 0-7\njudgments: 42885\njudgment p50: {p50} ms\n\
         judgment p95: {p95} ms\npass 1 judgment p95: 1.00 ms\npeak resident memory: {rss} MiB\n",
        wc = v.wc,
        hold = v.hold,
        ku = v.ku,
        aj = v.aj,
        oss = v.oss,
        reg = v.reg,
        mozc = v.mozc,
        p50 = v.p50,
        p95 = v.p95,
        rss = v.rss,
    )
}

const ZARGS: &str = "--model xsmall --subset full --seed 20261211";
const MARGS: &str = "--engine mitsume --subset full --seed 20261211 --threshold-nats 2.0";

fn zenz() -> String {
    report("own", "full", "20261211", "test", &ZENZ, ZARGS)
}

fn mitsume(v: &V) -> String {
    report("mitsume", "full", "20261211", "test", v, MARGS)
}

const NAMES: [&str; 10] = [
    "ajimee exact match",
    "mozc oss accuracy",
    "mozc regression accuracy",
    "mozc accuracy",
    "wrong-commit rate",
    "hold rate",
    "keystrokes until flush mean",
    "judgment p50",
    "judgment p95",
    "peak resident memory",
];

#[test]
fn equal_values_are_not_worse_and_the_lines_come_in_order() {
    let text = versus::versus(&zenz(), &mitsume(&ZENZ)).unwrap();
    assert_eq!(
        text,
        "== versus ==\n\
         ajimee exact match: mitsume 73.37% vs zenz 73.37%: not worse: yes\n\
         mozc oss accuracy: mitsume 77.45% vs zenz 77.45%: not worse: yes\n\
         mozc regression accuracy: mitsume 72.41% vs zenz 72.41%: not worse: yes\n\
         mozc accuracy: mitsume 76.34% vs zenz 76.34%: not worse: yes\n\
         wrong-commit rate: mitsume 6.83% vs zenz 6.83%: not worse: yes\n\
         hold rate: mitsume 72.62% vs zenz 72.62%: not worse: yes\n\
         keystrokes until flush mean: mitsume 34.425 vs zenz 34.425: not worse: yes\n\
         judgment p50: mitsume 12.94 ms vs zenz 12.94 ms: not worse: yes\n\
         judgment p95: mitsume 60.46 ms vs zenz 60.46 ms: not worse: yes\n\
         peak resident memory: mitsume 865 MiB vs zenz 865 MiB: not worse: yes\n\
         mitsume-v1-nano not worse on every metric: yes\n\
         source: measured by fluentim-eval (--model xsmall --subset full --seed 20261211) vs \
         (--engine mitsume --subset full --seed 20261211 --threshold-nats 2.0)\n"
    );
}

/// One step worse at printed precision on one metric gives `no` on that
/// line only: lower for the AJIMEE and Mozc percentages, higher for the rest.
#[test]
fn one_step_worse_says_no_on_that_line_only() {
    let worse = [
        ("aj", "73.36"),
        ("oss", "77.44"),
        ("reg", "72.40"),
        ("mozc", "76.33"),
        ("wc", "6.84"),
        ("hold", "72.63"),
        ("ku", "34.426"),
        ("p50", "12.95"),
        ("p95", "60.47"),
        ("rss", "866"),
    ];
    for (i, (field, value)) in worse.iter().enumerate() {
        let mut v = ZENZ.clone();
        match *field {
            "aj" => v.aj = value,
            "oss" => v.oss = value,
            "reg" => v.reg = value,
            "mozc" => v.mozc = value,
            "wc" => v.wc = value,
            "hold" => v.hold = value,
            "ku" => v.ku = value,
            "p50" => v.p50 = value,
            "p95" => v.p95 = value,
            "rss" => v.rss = value,
            _ => unreachable!(),
        }
        let lines = versus::compare(&zenz(), &mitsume(&v)).unwrap();
        assert_eq!(lines.len(), 10);
        for (j, l) in lines.iter().enumerate() {
            assert!(l.text.starts_with(&format!("{}: mitsume ", NAMES[j])), "{l:?}");
            let want = if i == j { "no" } else { "yes" };
            assert!(l.text.ends_with(&format!(": not worse: {want}")), "{i} {j}: {}", l.text);
            assert_eq!(l.ok, i != j);
        }
        let text = versus::render(&zenz(), &mitsume(&v), &lines).unwrap();
        assert!(text.contains("mitsume-v1-nano not worse on every metric: no\n"), "{text}");
    }
    // The task's example: wrong-commit 6.84% vs 6.83% is worse.
    let mut v = ZENZ.clone();
    v.wc = "6.84";
    let text = versus::versus(&zenz(), &mitsume(&v)).unwrap();
    assert!(text.contains("wrong-commit rate: mitsume 6.84% vs zenz 6.83%: not worse: no\n"));
}

/// One step better on every metric is `yes` everywhere.
#[test]
fn better_on_every_metric_is_yes() {
    let v = V {
        aj: "90.00",
        oss: "80.00",
        reg: "80.00",
        mozc: "80.00",
        wc: "1.81",
        hold: "71.64",
        ku: "20.000",
        p50: "5.00",
        p95: "10.00",
        rss: "300",
    };
    let lines = versus::compare(&zenz(), &mitsume(&v)).unwrap();
    assert!(lines.iter().all(|l| l.ok));
}

#[test]
fn a_missing_line_or_a_mismatch_is_an_error() {
    let m = mitsume(&ZENZ);
    for line in [
        "ajimee exact match: 135/184 (73.37%)\n",
        "mozc oss accuracy: 237/306 (77.45%)\n",
        "mozc regression accuracy: 63/87 (72.41%)\n",
        "mozc accuracy: 300/393 (76.34%)\n",
        "wrong-commit rate: 6.83%\n",
        "hold rate: 72.62%\n",
        "keystrokes until flush: mean 34.425, p50 32.000, p95 52.000\n",
        "judgment p50: 12.94 ms\n",
        "judgment p95: 60.46 ms\n",
        "peak resident memory: 865 MiB\n",
        "subset: full\n",
        "seed: 20261211\n",
        "runtime: mitsume\n",
        "corpus: ud-gsd test, lines: 328\n",
    ] {
        assert!(m.contains(line), "{line}");
        assert!(versus::compare(&zenz(), &m.replace(line, "")).is_err(), "mitsume without {line}");
        assert!(versus::compare(&zenz().replace(line.replace("mitsume", "own").as_str(), ""), &m).is_err(), "zenz without {line}");
    }
    // No latency section on either side.
    let cut = |s: &str| s[..s.find("== latency ==").unwrap()].to_string();
    assert!(versus::compare(&zenz(), &cut(&m)).is_err());
    assert!(versus::compare(&cut(&zenz()), &m).is_err());
    // Differing subset, seed or split.
    assert!(versus::compare(&zenz(), &report("mitsume", "reduced", "20261211", "test", &ZENZ, MARGS)).is_err());
    assert!(versus::compare(&zenz(), &report("mitsume", "full", "1", "test", &ZENZ, MARGS)).is_err());
    assert!(versus::compare(&zenz(), &report("mitsume", "full", "20261211", "dev", &ZENZ, MARGS)).is_err());
    // The wrong runtime on either side, or the two swapped.
    assert!(versus::compare(&m, &zenz()).is_err());
    assert!(versus::compare(&zenz(), &zenz()).is_err());
    assert!(versus::compare(&m, &m).is_err());
}

#[test]
fn versus_takes_report_and_only_data() {
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let two = ["--versus", "z", "--report", "m"];
    let Ok(Command::Run(o)) = parse(args(&two)) else { panic!() };
    let v = o.versus.unwrap();
    assert_eq!((v.zenz.to_str(), v.mitsume.to_str()), (Some("z"), Some("m")));
    assert!(o.against.is_none());
    let with = |extra: &[&'static str]| -> Vec<&'static str> { two.iter().chain(extra).copied().collect() };
    assert!(parse(args(&with(&["--data", "d"]))).is_ok());
    // `--assets` (the zenz dictionary and models) was removed in M008 T011.
    for extra in [
        &["--assets", "e"][..],
        &["--subset", "smoke"],
        &["--compare", "x"],
        &["--engine", "mitsume"],
        &["--against", "a"],
        &["--latency-against", "b"],
        &["--curves"],
    ] {
        assert!(parse(args(&with(extra))).is_err(), "{extra:?}");
    }
    assert!(parse(args(&["--versus", "z"])).is_err());
}

/// The built command: exit 0 when Mitsume is worse (informational), 1 on a
/// missing line or a mismatch with one stderr line and no stdout, 2 on a
/// usage error.
#[test]
fn the_command_exits_0_when_worse_and_1_on_a_bad_report() {
    let dir = std::env::temp_dir().join(format!("fluentim-versus-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, text: &str| {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        p
    };
    let z = write("z.txt", &zenz());
    let run = |m: &std::path::Path| {
        Process::new(env!("CARGO_BIN_EXE_fluentim-eval"))
            .args(["--versus".as_ref(), z.as_os_str(), "--report".as_ref(), m.as_os_str()])
            .output()
            .unwrap()
    };
    let mut v = ZENZ.clone();
    v.p95 = "70.00";
    v.aj = "70.00";
    let worse = write("worse.txt", &mitsume(&v));
    let out = run(&worse);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.starts_with("== versus ==\n"));
    assert!(text.contains("judgment p95: mitsume 70.00 ms vs zenz 60.46 ms: not worse: no\n"));
    assert!(text.contains("ajimee exact match: mitsume 70.00% vs zenz 73.37%: not worse: no\n"));
    assert!(text.contains("mitsume-v1-nano not worse on every metric: no\n"));
    assert_eq!(text.lines().count(), 13);
    for bad in [
        mitsume(&ZENZ).replace("hold rate: 72.62%\n", ""),
        report("mitsume", "reduced", "20261211", "test", &ZENZ, MARGS),
        report("mitsume", "full", "7", "test", &ZENZ, MARGS),
        report("mitsume", "full", "20261211", "dev", &ZENZ, MARGS),
    ] {
        let p = write("bad.txt", &bad);
        let out = run(&p);
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert_eq!(String::from_utf8(out.stderr).unwrap().lines().count(), 1);
    }
    let out = Process::new(env!("CARGO_BIN_EXE_fluentim-eval"))
        .args(["--versus".as_ref(), z.as_os_str(), "--report".as_ref(), worse.as_os_str(), "--seed".as_ref(), "1".as_ref()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    std::fs::remove_dir_all(&dir).unwrap();
}
