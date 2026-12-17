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

/// A zenz run's options (`--engine zenz`: zenz is no longer the default
/// engine since M008 T010; the cases below were written for it).
fn zenz() -> Options {
    parse(&["--engine", "zenz"]).unwrap()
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
    let ime = sweet_fcitx5::Settings::default().input.rule.hold;
    assert_eq!(ime, 3);
    assert_eq!(cli::ime_hold(), ime);
    assert_eq!(Options::default().hold, ime);
    assert_eq!(parse(&[]).unwrap().hold, ime);
    assert_eq!(cli::RECORDED_HOLD, 3);
}

#[test]
fn args_gain_the_hold_suffix_only_when_not_three() {
    let base = zenz().canonical_args();
    assert!(!base.contains("--hold"));
    assert!(base.ends_with(" --activations int8 --threshold-nats 2.7 --strong-nats 1.39"), "{base}");
    assert_eq!(Options { hold: 3, ..zenz() }.canonical_args(), base);
    for h in [1usize, 2, 4] {
        let a = Options { hold: h, ..zenz() }.canonical_args();
        assert_eq!(a, format!("{base} --hold {h}"));
    }
    // Thresholds 3.0 / 1.39 (no threshold part): after --activations.
    let a = Options { hold: 1, threshold_nats: 3.0, strong_nats: 1.39, ..zenz() }.canonical_args();
    assert!(a.ends_with(" --kernel auto --activations int8 --hold 1"), "{a}");
    // Before --typing-split dev.
    let a = Options { hold: 2, typing_split: TypingSplit::Dev, ..zenz() }.canonical_args();
    assert!(a.ends_with(" --threshold-nats 2.7 --strong-nats 1.39 --hold 2 --typing-split dev"), "{a}");
    // The canonical args parse back to the same options (zenz and the
    // default, Mitsume with `--adapter ime`).
    for h in 1..=4usize {
        for start in [zenz(), Options::default()] {
            let o = Options { hold: h, subset: Subset::Reduced, latency_passes: 0, ..start };
            let args = o.canonical_args();
            assert_eq!(parse(&args.split_whitespace().collect::<Vec<_>>()).unwrap(), o);
        }
    }
}

fn report(args: &str) -> String {
    format!("== header ==\ntool: fluentim-eval\nruntime: own\nargs: {args}\n== data ==\n")
}

#[test]
fn compare_reruns_a_report_without_hold_at_three() {
    let current = Options::default();
    let old = "--model xsmall --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39";
    let o = compare::rerun_options(&report(old), &current).unwrap();
    assert_eq!(o.hold, 3);
    // A recorded args without --engine reruns as zenz; the rerun's own args
    // name it (M008 T010).
    assert_eq!(o.canonical_args(), format!("--engine zenz {old}"));
    // Even when the current command line asked for another hold.
    let o = compare::rerun_options(&report(old), &Options { hold: 1, ..Options::default() }).unwrap();
    assert_eq!(o.hold, 3);
    // A recorded --hold is kept.
    let o = compare::rerun_options(&report(&format!("{old} --hold 1")), &current).unwrap();
    assert_eq!(o.hold, 1);
    assert_eq!(o.canonical_args(), format!("--engine zenz {old} --hold 1"));
    // The committed M005 reports have no --hold and rerun unchanged.
    let reduced = "--model xsmall --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --kernel auto";
    let o = compare::rerun_options(&report(reduced), &current).unwrap();
    assert_eq!(o.hold, 3);
    assert!(!o.canonical_args().contains("--hold"));
}

#[test]
fn input_config_carries_the_hold() {
    let ime = sweet_fcitx5::Settings::default().input;
    for h in 1..=4usize {
        // A zenz run: the IME's `converter = sweet` thresholds.
        let cfg = Options { hold: h, ..zenz() }.input_config();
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
