//! The `--engine mitsume` command line, its `args:` form and `--compare` of
//! a Mitsume report, with `--quality-threads`. The Mitsume judge's own tests
//! moved to fluentim-mitsume's `tests/judge.rs` (M008 T001).

use fluentim_eval::cli::{self, Adapter, Command, EngineChoice, Options, TypingSplit};
use fluentim_eval::compare;

fn parse(v: &[&str]) -> Result<Command, cli::UsageError> {
    cli::parse(v.iter().map(|s| s.to_string()))
}

fn run(v: &[&str]) -> Options {
    match parse(v) {
        Ok(Command::Run(o)) => o,
        other => panic!("{v:?}: {other:?}"),
    }
}

#[test]
fn mitsume_command_line_and_args() {
    // M008 T010: no `--engine` is `--engine mitsume --adapter ime`, and its
    // args name both.
    assert_eq!((run(&[]).engine, run(&[]).adapter), (EngineChoice::Mitsume, Adapter::Ime));
    assert!(run(&[]).canonical_args().starts_with("--engine mitsume --adapter ime "));
    // `--engine mitsume` without `--adapter`: the M006 adapter, at the IME's
    // `converter = sweet` threshold (the IME default before M008 T010).
    let o = run(&["--engine", "mitsume", "--subset", "reduced", "--latency-passes", "0"]);
    assert_eq!((o.engine, o.adapter), (EngineChoice::Mitsume, Adapter::M006));
    assert_eq!(o.threshold_nats, cli::default_thresholds(EngineChoice::Mitsume, Adapter::M006).0);
    assert_eq!(
        o.canonical_args(),
        "--engine mitsume --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.7"
    );
    assert_eq!(
        run(&["--engine=mitsume", "--threshold-nats", "1.5", "--hold", "1", "--typing-split", "dev", "--threads", "4"])
            .canonical_args(),
        "--engine mitsume --subset full --seed 20261211 --threads 4 --latency-passes 3 --threshold-nats 1.5 --hold 1 --typing-split dev"
    );
    // --mitsume-assets is not part of args:.
    let o = run(&["--engine", "mitsume", "--mitsume-assets", "/x"]);
    assert_eq!(o.mitsume_assets.as_deref(), Some(std::path::Path::new("/x")));
    assert!(!o.canonical_args().contains("/x"));
    // Usage errors.
    assert!(parse(&["--engine", "bogus"]).is_err());
    // The zenz-only options are gone (M008 T011); `--strong-nats` stays a
    // usage error for the M006 adapter and is accepted with `--adapter ime`.
    for (opt, v) in [("--kernel", "scalar"), ("--activations", "f32"), ("--model", "small"), ("--strong-nats", "1.0")] {
        assert!(parse(&["--engine", "mitsume", opt, v]).is_err(), "{opt} accepted with --engine mitsume");
        assert!(parse(&[opt, v, "--engine", "mitsume"]).is_err(), "{opt} accepted before --engine mitsume");
        assert!(parse(&["--engine", "zenz", opt, v]).is_err(), "--engine zenz accepted");
    }
    let o = run(&["--engine", "mitsume", "--adapter", "ime", "--strong-nats", "1.0"]);
    assert_eq!((o.adapter, o.strong_nats), (Adapter::Ime, 1.0));
    assert!(o.canonical_args().contains(" --strong-nats 1.0"));
    assert_eq!(run(&["--strong-nats", "2.5"]).strong_nats, 2.5);
    assert!(cli::USAGE.contains("[--engine mitsume]") && cli::USAGE.contains("[--mitsume-assets <dir>]"));
}

#[test]
fn compare_reruns_a_mitsume_report_with_its_args() {
    let args = "--engine mitsume --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.7";
    let report = format!("== header ==\ntool: fluentim-eval\nruntime: mitsume\nmodel: mitsume-v1-nano\nargs: {args}\n== data ==\nx: 1\n");
    assert!(compare::ensure_own(&report).is_ok());
    let current = Options { mitsume_assets: Some("/bundle".into()), ..Options::default() };
    let o = compare::rerun_options(&report, &current).expect("rerun options");
    assert_eq!(o.engine, EngineChoice::Mitsume);
    assert_eq!(o.canonical_args(), args);
    assert_eq!((o.hold, o.typing_split, o.latency_passes), (3, TypingSplit::Test, 0));
    assert_eq!(o.mitsume_assets, current.mitsume_assets);
    // Another tool's report is still refused.
    let other = report.replace("runtime: mitsume", "runtime: sweet-zenz");
    assert!(compare::rerun_options(&other, &current).is_err());
}

#[test]
fn quality_threads_is_mitsume_only_and_in_args_unless_one() {
    let o = run(&["--engine", "mitsume", "--subset", "reduced", "--latency-passes", "0"]);
    assert_eq!(o.quality_threads, 1);
    assert!(!o.canonical_args().contains("--quality-threads"));
    let o = run(&["--engine", "mitsume", "--subset", "reduced", "--latency-passes", "0", "--quality-threads", "8"]);
    assert_eq!(o.quality_threads, 8);
    assert_eq!(
        o.canonical_args(),
        "--engine mitsume --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.7 --quality-threads 8"
    );
    assert_eq!(run(&["--engine", "mitsume", "--quality-threads=1"]).canonical_args(), run(&["--engine", "mitsume"]).canonical_args());
    // Usage errors: with zenz (removed in M008 T011), 0, not a number.
    // Without `--engine` (Mitsume since M008 T010) it is accepted.
    assert!(parse(&["--engine", "zenz", "--quality-threads", "8"]).is_err());
    assert!(parse(&["--quality-threads", "8"]).is_ok());
    assert!(parse(&["--engine", "mitsume", "--quality-threads", "0"]).is_err());
    assert!(parse(&["--engine", "mitsume", "--quality-threads", "x"]).is_err());
    assert!(cli::USAGE.contains("[--quality-threads <n>]"));
}

#[test]
fn compare_reads_quality_threads_from_args_and_one_without() {
    let current = Options { mitsume_assets: Some("/bundle".into()), ..Options::default() };
    let report = |args: &str| format!("== header ==\ntool: fluentim-eval\nruntime: mitsume\nargs: {args}\n== data ==\nx: 1\n");
    let without = "--engine mitsume --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.7";
    let o = compare::rerun_options(&report(without), &current).expect("rerun options");
    assert_eq!(o.quality_threads, 1);
    let with = format!("{without} --quality-threads 8");
    let o = compare::rerun_options(&report(&with), &current).expect("rerun options");
    assert_eq!(o.quality_threads, 8);
    assert_eq!(o.canonical_args(), with);
}
