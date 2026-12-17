//! M010 T001 (INTENT SC1, SC2, N2): `--judgment margin|marginal` and `--rho
//! <r0>,<r1>,<r2>,<r3>`. Parsing and usage errors (exit 2), the defaults from
//! the IME's `Settings::default()`, the `args:` suffix only under the marginal
//! judgment, the round trip of `canonical_args()`, `--compare`'s margin
//! judgment for a recorded `args:` without `--judgment`
//! (`RECORDED_JUDGMENT`), `input_config()`, and the two `== mitsume ==` lines.

use fluentim_eval::cli::{self, Command, Options, TypingSplit};
use fluentim_eval::compare;
use fluentim_mitsume::MarginalCounts;
use fluentim_rule::Judgment;

fn parse(args: &[&str]) -> Result<Options, cli::UsageError> {
    match cli::parse(args.iter().map(|s| s.to_string()))? {
        Command::Run(o) => Ok(o),
        Command::Help => panic!("help"),
    }
}

fn report(runtime: &str, args: &str) -> String {
    format!("== header ==\nruntime: {runtime}\nargs: {args}\n== typing ==\nx\n")
}

/// `Options::default().canonical_args()` at HEAD f83a394 (the margin judgment,
/// IME thresholds 1.0 and 3.0).
const DEFAULT_ARGS: &str =
    "--engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 3 --threshold-nats 1.0 --strong-nats 3.0";

#[test]
fn defaults_follow_the_ime_settings() {
    let r = fluentim_fcitx5::Settings::default().input.rule;
    assert_eq!((r.judgment, r.rho, r.marginal_with_gap), (Judgment::Margin, fluentim_fcitx5::config::MARGINAL_RHO, false));
    let o = Options::default();
    assert_eq!((o.judgment, o.rho), (r.judgment, r.rho));
    assert_eq!(cli::ime_judgment(), (r.judgment, r.rho));
    let p = parse(&[]).unwrap();
    assert_eq!((p.judgment, p.rho), (r.judgment, r.rho));
    assert_eq!(cli::RECORDED_JUDGMENT, Judgment::Margin);
}

/// N2: the default `args:` is the one HEAD f83a394 printed.
#[test]
fn n2_default_args_unchanged() {
    assert_eq!(Options::default().canonical_args(), DEFAULT_ARGS);
    assert_eq!(parse(&[]).unwrap().canonical_args(), DEFAULT_ARGS);
    assert_eq!(parse(&["--judgment", "margin"]).unwrap().canonical_args(), DEFAULT_ARGS);
}

#[test]
fn flags_parse() {
    let o = parse(&["--judgment", "marginal", "--rho", "0.9,0.8,0.5,0"]).unwrap();
    assert_eq!((o.judgment, o.rho), (Judgment::Marginal, [0.9, 0.8, 0.5, 0.0]));
    let o = parse(&["--judgment=marginal", "--rho=1.5,1,0.25,0.125"]).unwrap();
    assert_eq!((o.judgment, o.rho), (Judgment::Marginal, [1.5, 1.0, 0.25, 0.125]));
    // Without --rho the default thresholds.
    let o = parse(&["--judgment", "marginal"]).unwrap();
    assert_eq!(o.rho, fluentim_fcitx5::config::MARGINAL_RHO);
    assert_eq!(parse(&["--judgment", "margin"]).unwrap().judgment, Judgment::Margin);
    let cfg = parse(&["--judgment", "marginal", "--rho", "0.9,0.8,0.5,0"]).unwrap().input_config();
    assert_eq!((cfg.rule.judgment, cfg.rule.rho), (Judgment::Marginal, [0.9, 0.8, 0.5, 0.0]));
    assert!(!cfg.rule.marginal_with_gap);
    let cfg = Options::default().input_config();
    assert_eq!((cfg.rule.judgment, cfg.rule.rho), (Judgment::Margin, fluentim_fcitx5::config::MARGINAL_RHO));
    assert!(cli::USAGE.contains("[--judgment margin|marginal] [--rho <r0>,<r1>,<r2>,<r3>]"));
}

#[test]
fn usage_errors() {
    for bad in [
        vec!["--judgment", "gap"],
        vec!["--judgment"],
        vec!["--rho", "0.5,0.5,0.5,0.5"],
        vec!["--judgment", "margin", "--rho", "0.5,0.5,0.5,0.5"],
        vec!["--judgment", "marginal", "--rho", "0.5,0.5,0.5"],
        vec!["--judgment", "marginal", "--rho", "0.5,0.5,0.5,0.5,0.5"],
        vec!["--judgment", "marginal", "--rho", "0.5,0.5,-0.1,0.5"],
        vec!["--judgment", "marginal", "--rho", "0.5,NaN,0.5,0.5"],
        vec!["--judgment", "marginal", "--rho", "0.5,inf,0.5,0.5"],
        vec!["--judgment", "marginal", "--rho", "0.5,x,0.5,0.5"],
        vec!["--judgment", "marginal", "--rho", ""],
        vec!["--judgment", "marginal", "--rho"],
        // The M006 adapter always uses the margin judgment.
        vec!["--engine", "mitsume", "--judgment", "marginal"],
        vec!["--engine", "mitsume", "--rho", "0.5,0.5,0.5,0.5"],
        // Not with the file-only commands.
        vec!["--against", "a", "--latency-against", "b", "--report", "c", "--judgment", "marginal"],
        vec!["--default-check", "a", "--baseline", "b", "--report", "c", "--judgment", "marginal"],
    ] {
        assert!(parse(&bad).is_err(), "{bad:?} accepted");
    }
    // The M006 adapter with --judgment margin parses, with the margin judgment.
    let o = parse(&["--engine", "mitsume", "--judgment", "margin"]).unwrap();
    assert_eq!(o.judgment, Judgment::Margin);
    assert_eq!(parse(&["--engine", "mitsume"]).unwrap().judgment, Judgment::Margin);
}

/// A usage error exits 2: `main` maps every `cli::UsageError` from
/// `cli::parse` to exit status 2 before any output, so the parse error is
/// the exit-2 contract (no child process is spawned here).
#[test]
fn usage_errors_exit_2() {
    for (args, want) in [
        (&["--rho", "0.5,0.5,0.5,0.5"][..], "--rho needs --judgment marginal"),
        (&["--judgment", "marginal", "--rho", "1,2"][..], "--rho: expected four finite numbers"),
        (&["--engine", "mitsume", "--judgment", "marginal"][..], ""),
        (&["--judgment", "maybe"][..], "--judgment: expected margin or marginal, got maybe"),
    ] {
        match cli::parse(args.iter().map(|s| s.to_string())) {
            Err(cli::UsageError(msg)) => {
                assert!(!msg.is_empty() && msg.contains(want), "{args:?}: {msg}");
            }
            Ok(_) => panic!("{args:?}: parsed, expected a usage error (exit 2)"),
        }
    }
}

/// The marginal suffix comes after `--strong-nats`/`--quality-threads` and
/// before `--hold`/`--typing-split`, and the args parse back to the same
/// options.
#[test]
fn canonical_args_round_trip() {
    let o = parse(&["--judgment", "marginal", "--rho", "0.9,0.8,0.5,0"]).unwrap();
    assert_eq!(o.canonical_args(), format!("{DEFAULT_ARGS} --judgment marginal --rho 0.9,0.8,0.5,0.0"));
    let o = parse(&[
        "--judgment",
        "marginal",
        "--rho",
        "1,0.75,0.5,0.25",
        "--quality-threads",
        "4",
        "--hold",
        "2",
        "--typing-split",
        "dev",
        "--slices",
    ])
    .unwrap();
    let args = o.canonical_args();
    assert_eq!(
        args,
        format!(
            "{DEFAULT_ARGS} --quality-threads 4 --judgment marginal --rho 1.0,0.75,0.5,0.25 --hold 2 --typing-split dev --slices"
        )
    );
    let back = parse(&args.split_whitespace().collect::<Vec<_>>()).unwrap();
    assert_eq!(back, o);
    assert_eq!(back.canonical_args(), args);
    assert_eq!(back.typing_split, TypingSplit::Dev);
    // The margin judgment adds nothing, whatever rho says.
    let mut m = Options::default();
    m.rho = [0.5; 4];
    assert_eq!(m.canonical_args(), DEFAULT_ARGS);
}

/// `--compare`: a recorded `args:` without `--judgment` reruns with the
/// margin judgment (`RECORDED_JUDGMENT`), whatever the current default and
/// command line; a recorded marginal judgment is kept.
#[test]
fn compare_reruns_without_judgment_as_margin() {
    let marginal_now = Options { judgment: Judgment::Marginal, rho: [0.5; 4], ..Options::default() };
    for current in [Options::default(), marginal_now] {
        let o = compare::rerun_options(&report("mitsume", DEFAULT_ARGS), &current).unwrap();
        assert_eq!(o.judgment, Judgment::Margin);
        assert_eq!(o.canonical_args(), DEFAULT_ARGS.replace("--latency-passes 3", "--latency-passes 0"));
        // An M006 report too.
        let old = "--engine mitsume --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.7";
        let o = compare::rerun_options(&report("mitsume", old), &current).unwrap();
        assert_eq!(o.judgment, Judgment::Margin);
        assert_eq!(o.canonical_args(), old);
    }
    let recorded = format!("{DEFAULT_ARGS} --judgment marginal --rho 0.9,0.8,0.5,0.0");
    let o = compare::rerun_options(&report("mitsume", &recorded), &Options::default()).unwrap();
    assert_eq!((o.judgment, o.rho), (Judgment::Marginal, [0.9, 0.8, 0.5, 0.0]));
    assert_eq!(o.canonical_args(), recorded.replace("--latency-passes 3", "--latency-passes 0"));
}

/// The two `== mitsume ==` lines of a `--judgment marginal` run.
#[test]
fn marginal_lines() {
    let c = MarginalCounts { conversions: 120, attn_fallback: 3, segments: 400, unmatched: 7 };
    assert_eq!(
        fluentim_eval::marginal_lines(&c),
        ["marginal source: fused 117/120, attn fallback 3/120".to_string(), "marginal unmatched: 7/400".to_string()]
    );
    let z = MarginalCounts::default();
    assert_eq!(
        fluentim_eval::marginal_lines(&z),
        ["marginal source: fused 0/0, attn fallback 0/0".to_string(), "marginal unmatched: 0/0".to_string()]
    );
}
