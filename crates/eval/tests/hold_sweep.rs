//! M006 T002: `--hold <h>` (SC4, E7). Parsing (1..=4 as
//! `fluentim_rule::check_hold`, usage error otherwise), the default from the
//! IME's `Settings::default()`, the `args:` suffix only when `h != 3`,
//! `--compare`'s `--hold 3` for a recorded `args:` without it, and that
//! `input_config()` carries the value.

use fluentim_eval::cli::{self, Command, Options, TypingSplit};
use fluentim_eval::compare;
use fluentim_eval::subset::Subset;

fn parse(args: &[&str]) -> Result<Options, cli::UsageError> {
    match cli::parse(args.iter().map(|s| s.to_string()))? {
        Command::Run(o) => Ok(o),
        Command::Help => panic!("help"),
    }
}

/// An M006-adapter run's options (`--engine mitsume` without `--adapter`;
/// the zenz path these cases were first written for was removed in M008
/// T011).
fn m006() -> Options {
    parse(&["--engine", "mitsume"]).unwrap()
}

#[test]
fn hold_parses_one_to_four_and_rejects_the_rest() {
    for h in 1..=4usize {
        assert_eq!(parse(&["--hold", &h.to_string()]).unwrap().hold, h);
        assert_eq!(parse(&[&format!("--hold={h}")]).unwrap().hold, h);
        assert_eq!(fluentim_rule::check_hold(h), Ok(h));
    }
    for bad in ["0", "5", "-1", "x", "1.5", ""] {
        assert!(parse(&["--hold", bad]).is_err(), "--hold {bad} accepted");
    }
    assert!(fluentim_rule::check_hold(0).is_err() && fluentim_rule::check_hold(5).is_err());
    assert!(parse(&["--hold"]).is_err());
    // Not with --against.
    assert!(parse(&["--against", "a", "--latency-against", "b", "--report", "c", "--hold", "1"]).is_err());
    assert!(cli::USAGE.contains("[--hold <h>]"));
}

#[test]
fn hold_defaults_to_the_ime_hold() {
    let ime = fluentim_fcitx5::Settings::default().input.rule.hold;
    assert_eq!(ime, 3);
    assert_eq!(cli::ime_hold(), ime);
    assert_eq!(Options::default().hold, ime);
    assert_eq!(parse(&[]).unwrap().hold, ime);
    assert_eq!(cli::RECORDED_HOLD, 3);
}

#[test]
fn args_gain_the_hold_suffix_only_when_not_three() {
    for start in [m006(), Options::default()] {
        let base = start.canonical_args();
        assert!(!base.contains("--hold"));
        assert_eq!(Options { hold: 3, ..start.clone() }.canonical_args(), base);
        for h in [1usize, 2, 4] {
            let a = Options { hold: h, ..start.clone() }.canonical_args();
            assert_eq!(a, format!("{base} --hold {h}"));
        }
        // Before --typing-split dev.
        let a = Options { hold: 2, typing_split: TypingSplit::Dev, ..start.clone() }.canonical_args();
        assert_eq!(a, format!("{base} --hold 2 --typing-split dev"));
    }
    assert!(Options::default().canonical_args().ends_with(&format!(" --strong-nats {:?}", cli::ime_thresholds().1)));
    // The canonical args parse back to the same options (the M006 adapter
    // and the default, Mitsume with `--adapter ime`).
    for h in 1..=4usize {
        for start in [m006(), Options::default()] {
            let o = Options { hold: h, subset: Subset::Reduced, latency_passes: 0, ..start };
            let args = o.canonical_args();
            assert_eq!(parse(&args.split_whitespace().collect::<Vec<_>>()).unwrap(), o);
        }
    }
}

fn report(runtime: &str, args: &str) -> String {
    format!("== header ==\ntool: fluentim-eval\nruntime: {runtime}\nargs: {args}\n== data ==\n")
}

#[test]
fn compare_reruns_a_report_without_hold_at_three() {
    let current = Options::default();
    // The committed M006 reports have no --hold.
    let old = "--engine mitsume --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.7";
    let o = compare::rerun_options(&report("mitsume", old), &current).unwrap();
    assert_eq!(o.hold, 3);
    assert_eq!(o.canonical_args(), old);
    // Even when the current command line asked for another hold.
    let o = compare::rerun_options(&report("mitsume", old), &Options { hold: 1, ..Options::default() }).unwrap();
    assert_eq!(o.hold, 3);
    // A recorded --hold is kept.
    let o = compare::rerun_options(&report("mitsume", &format!("{old} --hold 1")), &current).unwrap();
    assert_eq!(o.hold, 1);
    assert_eq!(o.canonical_args(), format!("{old} --hold 1"));
    // A zenz report (no --engine, or --engine zenz) is a read-only record
    // since M008 T011, with or without --hold.
    let zenz = "--model xsmall --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39";
    for args in [zenz.to_string(), format!("{zenz} --hold 1"), format!("--engine zenz {zenz}")] {
        let e = compare::rerun_options(&report("own", &args), &current).unwrap_err();
        assert!(format!("{e:#}").contains("removed in M008"), "{e:#}");
    }
}

#[test]
fn input_config_carries_the_hold() {
    let ime = fluentim_fcitx5::Settings::default().input;
    for h in 1..=4usize {
        // An M006-adapter run: the IME's previous default thresholds.
        let cfg = Options { hold: h, ..m006() }.input_config();
        assert_eq!(cfg.rule.hold, h);
        assert_eq!(cfg.rule.threshold_nats, 2.7);
        assert_eq!(cfg.rule.strong_nats, 1.39);
        let mut expect = ime;
        expect.rule.hold = h;
        expect.rule.threshold_nats = 2.7;
        expect.rule.strong_nats = 1.39;
        assert_eq!(format!("{cfg:?}"), format!("{expect:?}"));
        // The default run: the IME's defaults with the hold.
        let cfg = Options { hold: h, ..Options::default() }.input_config();
        let mut expect = ime;
        expect.rule.hold = h;
        assert_eq!(format!("{cfg:?}"), format!("{expect:?}"));
    }
    assert_eq!(format!("{:?}", Options::default().input_config()), format!("{ime:?}"));
}
