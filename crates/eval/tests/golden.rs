//! The `--compare` runtime rule and the removed zenz path (M008 T011): only a
//! `runtime: mitsume` report reruns; a zenz report (`runtime: own`, its
//! `args:` without `--engine` or with `--engine zenz`) is a read-only record
//! refused with one error, and every other report was recorded with the
//! deleted upstream zenz scorer. The zenz-only options are usage errors. (The
//! `== golden ==` score-log hash tests were deleted with the zenz path: the
//! section is printed only by zenz runs.)

use fluentim_eval::cli::Options;
use fluentim_eval::compare;

fn report(header_extra: &str, args: &str) -> String {
    format!("== header ==\ntool: fluentim-eval\nemulation: none\n{header_extra}model: zenz-v3.1-xsmall\nargs: {args}\n== data ==\nx: 1\n")
}

#[test]
fn compare_refuses_zenz_reports_and_old_scorer_records() {
    let current = Options::default();
    // Every M004 baseline (no runtime line) and every other record is refused.
    let m004 = report("", "--model xsmall --subset reduced --seed 20261211 --threads 8 --latency-passes 0");
    let sz = report("runtime: upstream\n", "--model xsmall --subset smoke --seed 1 --threads 8 --latency-passes 3 --kernel auto");
    for r in [&m004, &sz, &report("runtime: other\n", "--model xsmall")] {
        let e = compare::rerun_options(r, &current).unwrap_err();
        assert!(format!("{e:#}").contains("deleted upstream zenz scorer"), "{e:#}");
        assert!(format!("{e:#}").contains("read-only record"), "{e:#}");
        assert!(compare::ensure_own(r).is_err());
    }
    // Own-runtime (zenz) reports: a read-only record, whatever their args.
    for args in [
        "--model xsmall --subset reduced --seed 20261211 --threads 1 --latency-passes 0 --kernel scalar",
        "--model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39 --typing-split dev",
        "--engine zenz --model xsmall --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39",
    ] {
        let own = report("runtime: own\n", args);
        assert!(compare::ensure_own(&own).is_ok());
        let e = format!("{:#}", compare::rerun_options(&own, &current).unwrap_err());
        assert_eq!(e, compare::ZENZ_REMOVED);
        assert!(e.contains("removed in M008") && e.contains("read-only record") && !e.contains('\n'), "{e}");
    }
}

#[test]
fn zenz_options_are_usage_errors() {
    use fluentim_eval::cli::{Command, parse};
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    // `--engine zenz` was removed in M008 T011.
    let e = parse(args(&["--engine", "zenz"])).unwrap_err();
    assert_eq!(e.0, fluentim_eval::cli::ZENZ_REMOVED);
    assert!(parse(args(&["--engine=zenz", "--subset", "reduced"])).is_err());
    assert!(parse(args(&["--engine", "other"])).is_err());
    // So were the options that fed only zenz or its dictionary.
    for bad in [
        &["--model", "xsmall"][..],
        &["--kernel", "scalar"],
        &["--kernel=auto"],
        &["--activations", "f32"],
        &["--assets", "/x"],
        &["--engine", "mitsume", "--model", "small"],
        &["--versus", "a", "--report", "b", "--assets", "/x"],
        &["--against", "a", "--latency-against", "b", "--report", "c", "--assets", "/x"],
    ] {
        let e = parse(args(bad)).unwrap_err();
        assert!(e.0.starts_with("unknown argument: "), "{bad:?}: {e}");
    }
    // The scorer selection is deleted with the upstream zenz scorer.
    for bad in [&["--runtime", "own"][..], &["--runtime=upstream"]] {
        let e = parse(args(bad)).unwrap_err();
        assert!(e.0.starts_with("unknown argument: "), "{bad:?}: {e}");
    }
    let usage = fluentim_eval::cli::USAGE;
    for gone in ["--runtime", "--engine zenz", "--model", "--kernel", "--activations", "--assets"] {
        assert!(!usage.contains(gone), "{gone}");
    }
    assert!(usage.contains("[--engine mitsume]"));
    // Written args always name the engine.
    let Command::Run(o) = parse(args(&[])).unwrap() else { panic!() };
    assert!(o.canonical_args().starts_with("--engine mitsume --adapter ime "));
}

#[test]
fn threshold_and_split_options_parse_and_bad_values_are_usage_errors() {
    use fluentim_eval::cli::{Command, TypingSplit, ime_thresholds, parse};
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let run = |v: &[&str]| match parse(args(v)) {
        Ok(Command::Run(o)) => o,
        other => panic!("{v:?}: {other:?}"),
    };
    // Defaults: the IME's thresholds and the test split.
    let o = run(&[]);
    assert_eq!((o.threshold_nats, o.strong_nats), ime_thresholds());
    assert_eq!(o.typing_split, TypingSplit::Test);
    let o = run(&["--threshold-nats", "3.2", "--strong-nats=0.99", "--typing-split", "dev"]);
    assert_eq!((o.threshold_nats, o.strong_nats, o.typing_split), (3.2, 0.99, TypingSplit::Dev));
    // The replay's settings carry them.
    let cfg = o.input_config();
    assert_eq!((cfg.rule.threshold_nats, cfg.rule.strong_nats), (3.2, 0.99));
    assert_eq!(run(&["--threshold-nats", "0"]).threshold_nats, 0.0);
    assert_eq!(run(&["--typing-split", "dev", "--typing-split", "test"]).typing_split, TypingSplit::Test);
    // Usage errors: not finite, negative, not a number, missing, unknown split,
    // dev with another subset.
    for bad in [
        &["--threshold-nats", "-1"][..],
        &["--threshold-nats", "NaN"],
        &["--strong-nats", "inf"],
        &["--strong-nats", "-0.5"],
        &["--threshold-nats", "three"],
        &["--strong-nats"],
        &["--typing-split", "train"],
        &["--typing-split", "dev", "--subset", "smoke"],
        &["--typing-split", "dev", "--subset", "reduced"],
    ] {
        assert!(parse(args(bad)).is_err(), "{bad:?}");
    }
    let usage = fluentim_eval::cli::USAGE;
    for w in ["[--threshold-nats <x>]", "[--strong-nats <y>]", "[--typing-split test|dev]"] {
        assert!(usage.contains(w), "{w}");
    }
}

#[test]
fn the_dev_split_names_its_corpus() {
    use fluentim_eval::cli::TypingSplit;
    use fluentim_eval::subset::Subset;
    use fluentim_eval::typing::{corpus_label, corpus_label_of};
    assert_eq!(corpus_label_of(Subset::Full, TypingSplit::Dev), "ud-gsd dev");
    assert_eq!(corpus_label_of(Subset::Full, TypingSplit::Test), "ud-gsd test");
    assert_eq!(corpus_label(Subset::Full), "ud-gsd test");
    assert_eq!(corpus_label(Subset::Smoke), "ita recitation");
}
