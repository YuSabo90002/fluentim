//! M010 T002 (INTENT SC1, E1–E3, C7, C11): `--curves --calibration <params
//! file>` with the IME adapter, without a model. The `--calibration`
//! requirements and usage errors, the canonical args, the configurations of
//! the curves, the W(H) comparison (ties go to margin; a curve with no point
//! at or below H cannot win), the `== curves ==` lines and the parsing of
//! the `chosen:` line.

use std::num::NonZeroU32;
use std::path::PathBuf;

use fluentim_eval::calibrate::{self, IsoMap, Params, Step};
use fluentim_eval::cli::{self, Command, Options};
use fluentim_eval::cutoff::{self, GAP_GRID, ImeCurves, MARGINAL_GRID};
use fluentim_eval::typing::Totals;
use fluentim_mitsume::MarginalCounts;
use fluentim_rule::Judgment;

fn parse(args: &[&str]) -> Result<Options, cli::UsageError> {
    match cli::parse(args.iter().map(|s| s.to_string()))? {
        Command::Run(o) => Ok(o),
        Command::Help => panic!("help"),
    }
}

const PARAMS: &str = "eval/calibration/m010-marginal-params.txt";

#[test]
fn calibration_requirements() {
    let e = parse(&["--curves"]).unwrap_err();
    assert_eq!(e.0, "--curves with --adapter ime needs --calibration <params file>");
    let e = parse(&["--calibration", PARAMS]).unwrap_err();
    assert_eq!(e.0, "--calibration needs --curves");
    assert!(parse(&["--engine", "mitsume", "--curves", "--calibration", PARAMS]).is_err());
    assert!(parse(&["--engine", "mitsume", "--adapter", "ime", "--curves"]).is_err());
    assert!(parse(&["--typing-split", "dev", "--sweep", "--reference", "r", "--calibration", PARAMS]).is_err());
    // The M006 --curves is unchanged.
    let o = parse(&["--engine", "mitsume", "--curves", "--latency-passes", "0"]).unwrap();
    assert!(o.curves && o.calibration.is_none());
    assert!(o.canonical_args().ends_with(" --threshold-nats 2.7 --curves"), "{}", o.canonical_args());
    assert!(cli::USAGE.contains("--calibration <params file>"));
}

#[test]
fn canonical_args_carry_the_file_as_given() {
    let o = parse(&["--latency-passes", "0", "--curves", "--calibration", PARAMS]).unwrap();
    assert_eq!(o.calibration, Some(PathBuf::from(PARAMS)));
    assert_eq!(
        o.canonical_args(),
        format!(
            "--engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 1.0 --strong-nats 3.0 --curves --calibration {PARAMS}"
        )
    );
    let o = parse(&["--curves", "--calibration=./x/p.txt", "--slices"]).unwrap();
    assert!(o.canonical_args().ends_with(" --curves --calibration ./x/p.txt --slices"), "{}", o.canonical_args());
    // The args round-trip.
    let o = parse(&["--latency-passes", "0", "--curves", "--calibration", PARAMS]).unwrap();
    let args = o.canonical_args();
    assert_eq!(parse(&args.split_whitespace().collect::<Vec<_>>()).unwrap(), o);
    assert!(!parse(&[]).unwrap().canonical_args().contains("--calibration"));
}

#[test]
fn w_of_h_and_ties_go_to_margin() {
    // (wrong-commit, hold) in hundredths.
    let pts = [(500, 1000), (300, 4000), (200, 4768), (100, 6000)];
    assert_eq!(cutoff::w_at(4768, &pts), Some(200));
    assert_eq!(cutoff::w_at(4767, &pts), Some(300));
    assert_eq!(cutoff::w_at(999, &pts), None);
    assert!(cutoff::marginal_better(Some(199), Some(200)));
    assert!(!cutoff::marginal_better(Some(200), Some(200)), "ties go to margin");
    assert!(!cutoff::marginal_better(Some(201), Some(200)));
    assert!(!cutoff::marginal_better(None, Some(200)), "no point <= H cannot win");
    assert_eq!(
        cutoff::better_line(4768, Some(279), Some(279), None),
        "better: margin (W(47.68%): marginal 2.79%, margin 2.79%, attn none%; ties go to margin)"
    );
    assert_eq!(
        cutoff::better_line(4768, Some(5), Some(279), Some(1000)),
        "better: marginal (W(47.68%): marginal 0.05%, margin 2.79%, attn 10.00%; ties go to margin)"
    );
}

#[test]
fn chosen_line_parses_exactly() {
    let line = "chosen: level 0.99 rho 0.912345678901234,0.5,2.0,1e-5 dev wrong-commit rate 2.50%, dev hold rate 40.00% (x)";
    let (q, rho) = calibrate::parse_chosen(line).unwrap();
    assert_eq!(q, 0.99);
    assert_eq!(rho, [0.912345678901234, 0.5, 2.0, 1e-5]);
    assert_eq!(calibrate::rho_text(&rho), "0.912345678901234,0.5,2.0,1e-5");
    assert!(calibrate::parse_chosen("chosen: none").is_err());
    assert!(calibrate::parse_chosen("chosen: level 0.9 rho 1,2,3 dev").is_err());
}

fn params() -> Params {
    let m = IsoMap {
        steps: vec![
            Step { lo: 0.1, hi: 0.3, count: 10, correct: 5 },
            Step { lo: 0.5, hi: 0.8, count: 100, correct: 95 },
            Step { lo: 0.9, hi: 1.0, count: 50, correct: 50 },
        ],
    };
    let maps = [m.clone(), m.clone(), IsoMap::default(), m];
    let rho = calibrate::rhos(&maps, 0.95);
    Params { maps, level: 0.95, rho }
}

#[test]
fn curve_configurations() {
    let base = parse(&[]).unwrap().input_config();
    let p = params();
    let f = cutoff::ime_fused_configs(base, &p);
    let (g, l) = (GAP_GRID.len(), calibrate::LEVEL_GRID.len());
    assert_eq!(f.len(), g + l + 4);
    for (c, &t) in f[..g].iter().zip(&GAP_GRID) {
        assert_eq!(c.rule.judgment, Judgment::Margin);
        assert_eq!(c.rule.threshold_nats, t);
        assert_eq!(c.rule.hold, 3);
    }
    for (c, &q) in f[g..g + l].iter().zip(&calibrate::LEVEL_GRID) {
        assert_eq!(c.rule.judgment, Judgment::Marginal);
        assert_eq!(c.rule.rho, p.rho_at(q));
        assert!(!c.rule.marginal_with_gap);
    }
    let [chosen, gap, homophones, stable] = [f[g + l], f[g + l + 1], f[g + l + 2], f[g + l + 3]];
    assert_eq!(chosen.rule.rho, [0.5, 0.5, 2.0, 0.5]);
    assert_eq!((chosen.rule.judgment, chosen.stable_k), (Judgment::Marginal, NonZeroU32::MIN));
    assert!(gap.rule.marginal_with_gap && gap.rule.threshold_nats == 1.0);
    assert!(!homophones.rule.conditions.homophones && chosen.rule.conditions.homophones);
    assert_eq!(stable.stable_k.get(), 2);
    assert_eq!(stable.rule.rho, chosen.rule.rho);
    let a = cutoff::ime_attn_configs(base);
    assert_eq!(a.len(), MARGINAL_GRID.len());
    for (c, &t) in a.iter().zip(&MARGINAL_GRID) {
        assert_eq!((c.rule.judgment, c.rule.rho), (Judgment::Marginal, [t; 4]));
    }
}

fn t(wrong: u64, held: u64) -> Totals {
    Totals { implicit_flushes: 1000, wrong_lines: wrong, held_chars: held, gold_chars: 10000, until_flush: vec![2], ..Totals::default() }
}

#[test]
fn curves_section_lines() {
    let p = params();
    // margin 1.0 (index 4) holds 47.68 % with 2.80 %.
    let margin: Vec<Totals> = GAP_GRID.iter().map(|&x| t(28 - (x * 2.0) as u64, 3000 + (x * 1768.0) as u64)).collect();
    assert_eq!(cutoff::rates(&margin[4]), (260, 4768));
    let marginal: Vec<Totals> = calibrate::LEVEL_GRID.iter().map(|_| t(26, 4000)).collect();
    let attn: Vec<Totals> = MARGINAL_GRID.iter().map(|_| t(50, 9000)).collect();
    let mut fused = margin.clone();
    fused.extend(marginal.clone());
    fused.extend([t(26, 4000), t(20, 5000), t(30, 3000), t(10, 8000)]);
    let counts = MarginalCounts { conversions: 10, attn_fallback: 2, segments: 30, unmatched: 1 };
    let c: ImeCurves = cutoff::ime_curves_of(fused, attn, p.rho, counts).unwrap();
    let s = cutoff::ime_section(&c).unwrap();
    let text = fluentim_eval::report::render(&[s]);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "== curves ==");
    assert_eq!(lines[1], "margin 0.0: wrong-commit rate 2.80%, hold rate 30.00%, keystrokes until flush mean 2.000, implicit flushes 1000");
    assert_eq!(lines.iter().filter(|l| l.starts_with("margin ")).count(), GAP_GRID.len());
    assert_eq!(lines.iter().filter(|l| l.starts_with("attn ")).count(), MARGINAL_GRID.len());
    assert!(lines.contains(&"marginal 0.95: wrong-commit rate 2.60%, hold rate 40.00%, keystrokes until flush mean 2.000, implicit flushes 1000"));
    let chosen: Vec<&&str> = lines.iter().filter(|l| l.starts_with("marginal chosen (rho ")).collect();
    assert_eq!(chosen, [&"marginal chosen (rho 0.5,0.5,2.0,0.5): wrong-commit rate 2.60%, hold rate 40.00%, keystrokes until flush mean 2.000, implicit flushes 1000"]);
    assert!(lines.contains(&"marginal chosen + gap: wrong-commit rate 2.00%, hold rate 50.00%, keystrokes until flush mean 2.000, implicit flushes 1000"));
    assert!(lines.iter().any(|l| l.starts_with("marginal chosen homophones off: wrong-commit rate 3.00%")));
    assert!(lines.iter().any(|l| l.starts_with("marginal chosen stable_k 2: wrong-commit rate 1.00%")));
    assert!(lines.contains(&"marginal source: fused 8/10, attn fallback 2/10"));
    assert!(lines.contains(&"marginal unmatched: 1/30"));
    // H = 47.68 %: margin W = min wrong among hold <= 47.68 % = 2.60 % (margin 1.0); marginal 2.60 %: a tie.
    assert_eq!(*lines.last().unwrap(), "better: margin (W(47.68%): marginal 2.60%, margin 2.60%, attn none%; ties go to margin)");
    for prefix in ["marginal source: ", "marginal unmatched: ", "better: "] {
        assert_eq!(lines.iter().filter(|l| l.starts_with(prefix)).count(), 1, "{prefix}");
    }
}

#[test]
fn curves_need_every_total() {
    let p = params();
    assert!(cutoff::ime_curves_of(vec![Totals::default(); 3], vec![], p.rho, MarginalCounts::default()).is_err());
}
