//! M010 T002 (INTENT SC3, E6–E9, N1, N3): `--calibrate` without a model. The
//! pool-adjacent-violators fit (monotone, deterministic, independent of the
//! sample order, equal statistics pooled), the ρ_d(q) inversion with
//! [`calibrate::NEVER`], the dev selection rule with its ties and the
//! no-level fallback, the seeded 1000-of-N train sample, the labels of one
//! judgment, the parameter file's format (first `command:` line, last and
//! only `chosen:` line, read back exactly) and the usage errors.

use fluentim_eval::calibrate::{self, Calibration, Choice, IsoMap, Labels, Step};
use fluentim_eval::cli::{self, Command, Options};
use fluentim_eval::subset::{self, SplitMix64};
use fluentim_eval::typing::Totals;
use fluentim_mitsume::MarginalCounts;
use fluentim_rule::{Judgment, SegmentView};

fn parse(args: &[&str]) -> Result<Options, cli::UsageError> {
    match cli::parse(args.iter().map(|s| s.to_string()))? {
        Command::Run(o) => Ok(o),
        Command::Help => panic!("help"),
    }
}

/// Seeded synthetic samples: P(correct) grows with the statistic, a few
/// statistics repeat.
fn samples(seed: u64, n: usize) -> Vec<(f64, bool)> {
    let mut r = SplitMix64::new(seed);
    (0..n)
        .map(|_| {
            let x = r.below(200) as f64 / 200.0;
            let correct = (r.below(1000) as f64 / 1000.0) < 0.3 + 0.7 * x;
            (x, correct)
        })
        .collect()
}

fn step(lo: f64, hi: f64, count: u64, correct: u64) -> Step {
    Step { lo, hi, count, correct }
}

#[test]
fn pav_is_monotone_and_covers_every_sample() {
    let s = samples(7, 5000);
    let m = calibrate::fit(&s);
    assert!(!m.steps.is_empty());
    assert_eq!(m.steps.iter().map(|s| s.count).sum::<u64>(), 5000);
    assert_eq!(m.steps.iter().map(|s| s.correct).sum::<u64>(), s.iter().filter(|x| x.1).count() as u64);
    for w in m.steps.windows(2) {
        assert!(w[0].hi < w[1].lo, "steps ascending and disjoint: {w:?}");
        assert!(w[0].rate() <= w[1].rate(), "non-decreasing: {w:?}");
    }
    for st in &m.steps {
        assert!(st.lo <= st.hi && st.count > 0);
    }
}

#[test]
fn pav_is_deterministic_and_order_independent() {
    let s = samples(11, 3000);
    let a = calibrate::fit(&s);
    let mut rev = s.clone();
    rev.reverse();
    let mut shuffled = s.clone();
    let mut r = SplitMix64::new(3);
    for i in (1..shuffled.len()).rev() {
        let j = r.below(i as u64 + 1) as usize;
        shuffled.swap(i, j);
    }
    assert_eq!(a, calibrate::fit(&s));
    assert_eq!(a, calibrate::fit(&rev));
    assert_eq!(a, calibrate::fit(&shuffled));
}

#[test]
fn pav_pools_equal_statistics_and_merges_violators() {
    // 0.2 → 1/1, 0.5 → 1/2: a violation, merged into one step 2/3.
    let m = calibrate::fit(&[(0.5, true), (0.2, true), (0.5, false)]);
    assert_eq!(m.steps, vec![step(0.2, 0.5, 3, 2)]);
    // Already monotone: one step per distinct statistic.
    let m = calibrate::fit(&[(0.9, true), (0.1, false), (0.9, true), (0.5, true), (0.5, false)]);
    assert_eq!(m.steps, vec![step(0.1, 0.1, 1, 0), step(0.5, 0.5, 2, 1), step(0.9, 0.9, 2, 2)]);
    assert_eq!(calibrate::fit(&[]), IsoMap::default());
}

#[test]
fn rho_is_the_smallest_statistic_reaching_the_level() {
    let m = IsoMap { steps: vec![step(0.1, 0.4, 2, 1), step(0.5, 0.7, 10, 9), step(0.8, 1.0, 4, 4)] };
    assert_eq!(calibrate::rho_at(&m, 0.3), 0.1);
    assert_eq!(calibrate::rho_at(&m, 0.5), 0.1);
    assert_eq!(calibrate::rho_at(&m, 0.9), 0.5);
    assert_eq!(calibrate::rho_at(&m, 0.95), 0.8);
    assert_eq!(calibrate::rho_at(&m, 1.0), 0.8);
    // Never reached: 2.0, "never at that depth".
    let low = IsoMap { steps: vec![step(0.0, 0.9, 10, 9)] };
    assert_eq!(calibrate::rho_at(&low, 0.95), calibrate::NEVER);
    assert_eq!(calibrate::rho_at(&IsoMap::default(), 0.5), calibrate::NEVER);
    assert_eq!(calibrate::NEVER, 2.0);
    let maps = [m.clone(), low.clone(), IsoMap::default(), m];
    assert_eq!(calibrate::rhos(&maps, 0.95), [0.8, 2.0, 2.0, 0.8]);
    assert_eq!(calibrate::rho_text(&[0.8, 2.0, 2.0, 0.123456789]), "0.8,2.0,2.0,0.123456789");
}

#[test]
fn level_grid_is_ascending_in_unit_interval() {
    let g = calibrate::LEVEL_GRID;
    assert!(g.len() <= 32);
    assert!(g.windows(2).all(|w| w[0] < w[1]));
    assert!(g.iter().all(|&q| q > 0.0 && q <= 1.0));
}

#[test]
fn selection_rule_ties_and_fallback() {
    // Reference wrong-commit rate 2.94 %.
    let r = 294;
    // Qualified: indices 1, 2, 3 (wrong <= 294); lowest hold 4000 at 2 and 3: the higher level.
    let pts = [(300, 1000), (294, 5000), (200, 4000), (100, 4000), (500, 10)];
    assert_eq!(calibrate::select(r, &pts), Some(Choice { index: 3, qualified: true }));
    let pts = [(294, 4000), (293, 3000), (295, 100)];
    assert_eq!(calibrate::select(r, &pts), Some(Choice { index: 1, qualified: true }));
    // None qualifies: the lowest wrong-commit rate, ties the higher level.
    let pts = [(400, 10), (300, 20), (300, 90), (500, 0)];
    assert_eq!(calibrate::select(r, &pts), Some(Choice { index: 2, qualified: false }));
    assert_eq!(calibrate::select(r, &[]), None);
    assert!(calibrate::RULE.starts_with("rule: "));
}

#[test]
fn train_sample_is_a_seeded_1000_of_n() {
    let a = calibrate::train_sample(20261211, 3972);
    assert_eq!(a, calibrate::train_sample(20261211, 3972));
    assert_eq!(a.len(), calibrate::SAMPLE_SIZE);
    assert_eq!(calibrate::SAMPLE_SIZE, 1000);
    assert!(a.windows(2).all(|w| w[0] < w[1]) && *a.last().unwrap() < 3972);
    assert_eq!(a, subset::seeded_sample(20261211 ^ calibrate::TRAIN_SALT, 3972, 1000));
    assert_ne!(a, subset::seeded_sample(20261211, 3972, 1000), "the salt is dedicated");
    assert_ne!(a, calibrate::train_sample(1, 3972));
    assert_eq!(calibrate::train_sample(5, 700), (0..700).collect::<Vec<_>>());
}

fn seg(reading: &str, surface: &str, marginal: f64) -> SegmentView {
    SegmentView {
        start: 0,
        end: reading.len(),
        reading: reading.into(),
        surface: surface.into(),
        margin: 0.0,
        agree: true,
        homophone_gap: f64::INFINITY,
        unknown: false,
        candidates: Vec::new(),
        unconstrained_differs: None,
        marginal,
    }
}

#[test]
fn labels_of_one_judgment() {
    let gold = "今日はいい天気です";
    let segs = [seg("きょうは", "今日は", 0.9), seg("いい", "いい", 0.8), seg("てんき", "転機", 0.3), seg("です", "です", 0.7)];
    let s = calibrate::judgment_samples(gold, "", "", &segs);
    // n = 4: depths 2, 1, 0; the third is wrong and stops; the last is never a sample.
    assert_eq!(s.len(), 3);
    assert_eq!((s[0].bucket, s[0].statistic, s[0].correct), (2, 0.9, true));
    assert_eq!((s[1].bucket, s[1].correct), (1, true));
    assert_eq!((s[2].bucket, s[2].statistic, s[2].correct), (0, 0.3, false));
    // Committed text before the judgment counts; deep segments go to bucket 3+.
    let many: Vec<SegmentView> = ["天", "気", "で", "す", "ね", "x"].iter().map(|c| seg(c, c, 0.5)).collect();
    let s = calibrate::judgment_samples("今日はいい天気ですね", "今日はいい", "", &many);
    assert_eq!(s.iter().map(|x| x.bucket).collect::<Vec<_>>(), vec![3, 3, 2, 1, 0]);
    assert!(s.iter().all(|x| x.correct));
    // Committed text off the gold prefix: no samples.
    assert!(calibrate::judgment_samples(gold, "明日", "", &segs).is_empty());
    // A single segment: none.
    assert!(calibrate::judgment_samples(gold, "", "", &segs[..1]).is_empty());
}

fn totals(wrong: u64, flushes: u64, held: u64, gold: u64) -> Totals {
    Totals {
        lines: 10,
        implicit_flushes: flushes,
        wrong_lines: wrong,
        held_chars: held,
        gold_chars: gold,
        until_flush: vec![1, 2, 3],
        ..Totals::default()
    }
}

fn calibration() -> Calibration {
    let o = parse(&["--calibrate"]).unwrap();
    let mut labels = Labels { judgments: 50, length_bound: 2, ..Labels::default() };
    for d in 0..calibrate::BUCKETS {
        labels.samples[d] = samples(d as u64 + 100, 400);
    }
    let dev = (0..calibrate::LEVEL_GRID.len())
        .map(|i| totals(10 - (i as u64 % 10), 400, 4000 + 100 * i as u64, 10000))
        .collect();
    Calibration {
        command: o.calibrate_command().unwrap(),
        seed: o.seed,
        typable: 3972,
        sent_ids: calibrate::train_sample(o.seed, 3972).iter().map(|i| format!("train-s{i}")).collect(),
        labels,
        counts: MarginalCounts { conversions: 9, attn_fallback: 1, segments: 40, unmatched: 3 },
        dev_lines: 500,
        reference_cfg: (1.0, 3.0, 3),
        reference: totals(9, 300, 4768, 10000),
        dev,
    }
}

#[test]
fn parameter_file_format() {
    let c = calibration();
    let text = calibrate::render(&c);
    assert_eq!(text, calibrate::render(&c), "deterministic");
    assert!(text.ends_with('\n'));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[0],
        "command: fluentim-eval --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 1.0 --strong-nats 3.0 --calibrate"
    );
    let last = *lines.last().unwrap();
    assert!(last.starts_with("chosen: level "), "{last}");
    assert_eq!(lines.iter().filter(|l| l.starts_with("chosen: level ")).count(), 1);
    assert_eq!(lines[lines.len() - 2], calibrate::RULE);
    assert!(lines[lines.len() - 3].starts_with("margin reference (threshold-nats 1.0 strong-nats 3.0 hold 3): wrong-commit rate 3.00%, hold rate 47.68%"));
    for s in ["== selection ==", "== labels ==", "== fit ==", "== reliability ==", "== dev =="] {
        assert_eq!(lines.iter().filter(|l| **l == s).count(), 1, "{s}");
    }
    assert_eq!(lines.iter().filter(|l| l.starts_with("line: train-s")).count(), 1000);
    assert_eq!(lines.iter().filter(|l| l.starts_with("level ")).count(), calibrate::LEVEL_GRID.len());
    for d in ["0", "1", "2", "3+"] {
        assert_eq!(lines.iter().filter(|l| l.starts_with(&format!("bucket {d} bin "))).count(), calibrate::BINS);
        assert!(lines.iter().any(|l| l.starts_with(&format!("bucket {d} step 1: statistic "))));
    }
    assert!(lines.contains(&"marginal source: fused 8/9, attn fallback 1/9"));
    assert!(lines.contains(&"marginal unmatched: 3/40"));
    // No line depends on the commit, the machine, a time or a path.
    for bad in ["commit:", "machine:", "/nix/store", "/home/", " ms"] {
        assert!(!text.contains(bad), "{bad}");
    }
    // The chosen line follows the rule over the printed dev lines and reads back exactly.
    let p = calibrate::read_params(&text).expect("read back");
    let (q, rho) = calibrate::parse_chosen(last).unwrap();
    assert_eq!((p.level, p.rho), (q, rho));
    assert_eq!(p.maps, calibrate::fits(&c.labels));
    assert_eq!(rho, calibrate::rhos(&p.maps, q));
    let want = format!("chosen: level {q:?} rho {} dev wrong-commit rate ", calibrate::rho_text(&rho));
    assert!(last.starts_with(&want), "{last}");
    // Levels whose dev wrong-commit rate is <= 3.00 %: wrong 10 - i % 10 over 400 flushes.
    let pts: Vec<(u64, u64)> = c.dev.iter().map(fluentim_eval::cutoff::rates).collect();
    let choice = calibrate::select(300, &pts).unwrap();
    assert!(choice.qualified);
    assert_eq!(q, calibrate::LEVEL_GRID[choice.index]);
}

#[test]
fn no_qualifying_level_is_stated() {
    let mut c = calibration();
    c.reference = totals(0, 300, 4768, 10000);
    let text = calibrate::render(&c);
    let last = text.lines().last().unwrap();
    assert!(last.contains("(no level has a dev wrong-commit rate <= the margin judgment's 0.00%; the lowest dev wrong-commit rate)"), "{last}");
}

#[test]
fn read_params_refuses_other_files() {
    assert!(calibrate::read_params("== header ==\nchosen: level 0.5 rho 1.0,1.0,1.0,1.0 x\n").is_err());
    let text = calibrate::render(&calibration());
    // A chosen rho that is not the fit's.
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let n = lines.len();
    lines[n - 1] = "chosen: level 0.5 rho 0.25,0.25,0.25,0.25 dev wrong-commit rate 1.00%, dev hold rate 1.00% (x)".into();
    assert!(calibrate::read_params(&(lines.join("\n") + "\n")).is_err());
}

#[test]
fn calibrate_parses_and_round_trips() {
    let o = parse(&["--calibrate"]).unwrap();
    assert!(o.calibrate);
    assert_eq!(o.latency_passes, 0);
    assert_eq!(o.judgment, Judgment::Margin);
    let cmd = o.calibrate_command().unwrap();
    // `fluentim-eval <command args>` is the same run.
    let again = parse(&cmd.split_whitespace().collect::<Vec<_>>()).unwrap();
    assert_eq!(again, o);
    assert_eq!(again.calibrate_command().unwrap(), cmd);
    let o = parse(&["--calibrate", "--seed", "7", "--quality-threads", "2", "--latency-passes", "0"]).unwrap();
    assert!(o.calibrate_command().unwrap().ends_with(" --seed 7 --threads 8 --latency-passes 0 --threshold-nats 1.0 --strong-nats 3.0 --quality-threads 2 --calibrate"));
    assert_eq!(parse(&[]).unwrap().calibrate_command(), None);
    assert!(cli::USAGE.contains("--calibrate"));
}

#[test]
fn calibrate_usage_errors() {
    let refused: [&[&str]; 13] = [
        &["--calibrate", "--typing-split", "dev"],
        &["--calibrate", "--typing-split", "test"],
        &["--calibrate", "--curves"],
        &["--calibrate", "--curves", "--calibration", "p"],
        &["--calibrate", "--compare", "x"],
        &["--calibrate", "--sweep", "--reference", "r"],
        &["--calibrate", "--slices"],
        &["--calibrate", "--ablation"],
        &["--calibrate", "--judgment", "margin"],
        &["--calibrate", "--judgment", "marginal", "--rho", "1,1,1,1"],
        &["--calibrate", "--latency-passes", "3"],
        &["--calibrate", "--subset", "reduced"],
        &["--calibrate", "--engine", "mitsume"],
    ];
    for args in refused {
        assert!(parse(args).is_err(), "{args:?}");
    }
    let e = parse(&["--calibrate", "--slices"]).unwrap_err();
    assert_eq!(e.0, "--slices cannot be used with --calibrate");
    let e = parse(&["--calibrate", "--latency-passes", "1"]).unwrap_err();
    assert!(e.0.contains("--latency-passes must be 0"), "{e}");
    assert!(parse(&["--calibrate=1"]).is_err());
    assert!(parse(&["--against", "a", "--latency-against", "b", "--report", "c", "--calibrate"]).is_err());
}
