//! The `== golden ==` hash encoding on hand-built score-log entries, and the
//! `--compare` runtime rule (a header without a `runtime:` line means
//! sweet-zenz).

use fluentim_eval::cli::Options;
use fluentim_eval::golden::{self, Fnv1a};
use fluentim_eval::compare;
use fluentim_rule::{ScoreCall, ScorerKind};
use fluentim_runtime::{Activations, Family, KernelChoice, Scored};

fn kisha() -> ScoreCall {
    ScoreCall {
        family: Family::Context,
        prompt: "\u{EE00}キシャ\u{EE01}".to_string(),
        candidates: vec!["記者".to_string(), "汽車".to_string()],
        scored: Scored::Scores(vec![-1.5, -2.25]),
    }
}

fn too_long() -> ScoreCall {
    ScoreCall {
        family: Family::Homophone,
        prompt: "ab".to_string(),
        candidates: vec!["c".to_string()],
        scored: Scored::TooLong { tokens: 1025 },
    }
}

/// FNV-1a 64 of `bytes`, written out independently of the crate.
fn reference(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[test]
fn an_empty_log_hashes_to_the_offset_basis() {
    assert_eq!(golden::score_dump_hash(&[]).hex(), "cbf29ce484222325");
}

#[test]
fn scores_hash_to_the_hand_computed_value() {
    // 0x00, u32 LE prompt length 14 and its bytes, u32 LE 2 candidates, each
    // length-prefixed, then -1.5 (0xbfc00000) and -2.25 (0xc0100000) as u32 LE.
    // Computed by hand (Python struct + FNV-1a) to 0xa730861c78a2ac39.
    assert_eq!(golden::score_dump_hash(&[kisha()]).0, 0xa730861c78a2ac39);
    let mut bytes = vec![0u8];
    let p = "\u{EE00}キシャ\u{EE01}".as_bytes();
    bytes.extend_from_slice(&(p.len() as u32).to_le_bytes());
    bytes.extend_from_slice(p);
    bytes.extend_from_slice(&2u32.to_le_bytes());
    for c in ["記者", "汽車"] {
        bytes.extend_from_slice(&(c.len() as u32).to_le_bytes());
        bytes.extend_from_slice(c.as_bytes());
    }
    bytes.extend_from_slice(&(-1.5f32).to_bits().to_le_bytes());
    bytes.extend_from_slice(&(-2.25f32).to_bits().to_le_bytes());
    assert_eq!(reference(&bytes), 0xa730861c78a2ac39);
}

#[test]
fn too_long_is_encoded_as_the_marker_and_the_token_count() {
    let bytes: [u8; 24] = [
        0x01, // Homophone
        0x02, 0x00, 0x00, 0x00, b'a', b'b', // prompt
        0x01, 0x00, 0x00, 0x00, // one candidate
        0x01, 0x00, 0x00, 0x00, b'c', // "c"
        0xff, 0xff, 0xff, 0xff, // TooLong marker
        0x01, 0x04, 0x00, 0x00, // 1025 tokens
    ];
    assert_eq!(reference(&bytes), 0x08038e99ff6cba9b);
    assert_eq!(golden::score_dump_hash(&[too_long()]).0, 0x08038e99ff6cba9b);
    assert_eq!(golden::score_dump_hash(&[too_long()]).hex(), "08038e99ff6cba9b");
    // Not the same as the scores it might have had.
    let mut scored = too_long();
    scored.scored = Scored::Scores(vec![f32::from_bits(0xFFFF_FFFF)]);
    assert_ne!(golden::score_dump_hash(&[scored]), golden::score_dump_hash(&[too_long()]));
}

#[test]
fn the_hash_depends_on_the_call_order_and_on_every_bit() {
    let ab = golden::score_dump_hash(&[kisha(), too_long()]);
    let ba = golden::score_dump_hash(&[too_long(), kisha()]);
    assert_eq!(ab.0, 0x96ada2255ccb3e47);
    assert_eq!(ba.0, 0xb2017c86975ffe87);
    let mut one_ulp = kisha();
    one_ulp.scored = Scored::Scores(vec![f32::from_bits((-1.5f32).to_bits() + 1), -2.25]);
    assert_ne!(golden::score_dump_hash(&[one_ulp]), golden::score_dump_hash(&[kisha()]));
    let mut family = kisha();
    family.family = Family::Homophone;
    assert_ne!(golden::score_dump_hash(&[family]), golden::score_dump_hash(&[kisha()]));
}

#[test]
fn the_cold_prefill_hash_encodes_the_rescored_results() {
    let calls = [kisha(), too_long()];
    let same: Vec<Scored> = calls.iter().map(|c| c.scored.clone()).collect();
    assert_eq!(golden::rescored_hash(&calls, &same), golden::score_dump_hash(&calls));
    let s = golden::section(&calls, &same);
    assert_eq!(
        s.lines,
        [
            "score calls: 2",
            "too-long calls: 1",
            "score-dump hash: 96ada2255ccb3e47",
            "cold-prefill hash: 96ada2255ccb3e47",
        ]
    );
    let mut differ = same.clone();
    differ[0] = Scored::Scores(vec![-1.5, -2.0]);
    let s = golden::section(&calls, &differ);
    assert_ne!(s.lines[2]["score-dump hash: ".len()..], s.lines[3]["cold-prefill hash: ".len()..]);
    assert_eq!(Fnv1a::default().hex(), "cbf29ce484222325");
}

fn report(header_extra: &str, args: &str) -> String {
    format!("== header ==\ntool: fluentim-eval\nemulation: none\n{header_extra}model: zenz-v3.1-xsmall\nargs: {args}\n== data ==\nx: 1\n")
}

#[test]
fn compare_reruns_with_the_recorded_runtime_and_sweet_zenz_without_one() {
    let current = Options::default();
    // Every M004 baseline: no runtime line, no --kernel.
    let m004 = report("", "--model xsmall --subset reduced --seed 20261211 --threads 8 --latency-passes 0");
    assert_eq!(compare::recorded_runtime(&m004).unwrap(), ScorerKind::SweetZenz);
    let o = compare::rerun_options(&m004, &current).unwrap();
    assert_eq!(o.runtime, ScorerKind::SweetZenz);
    assert_eq!(o.kernel, KernelChoice::Auto);
    let own = report(
        "runtime: own\n",
        "--model xsmall --subset reduced --seed 20261211 --threads 1 --latency-passes 0 --kernel scalar",
    );
    let o = compare::rerun_options(&own, &current).unwrap();
    assert_eq!((o.runtime, o.kernel, o.threads), (ScorerKind::Own, KernelChoice::Scalar, 1));
    // An own report made before int8 activations (no --activations) reruns with f32.
    assert_eq!(o.activations, Activations::F32);
    assert!(o.canonical_args().ends_with(" --kernel scalar --activations f32"));
    for (recorded, want) in [("int8", Activations::Int8), ("f32", Activations::F32)] {
        let r = report(
            "runtime: own\n",
            &format!("--model xsmall --subset smoke --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --activations {recorded}"),
        );
        assert_eq!(compare::rerun_options(&r, &current).unwrap().activations, want);
    }
    let sz = report("runtime: sweet-zenz\n", "--model xsmall --subset smoke --seed 1 --threads 8 --latency-passes 3 --kernel auto");
    let o = compare::rerun_options(&sz, &current).unwrap();
    assert_eq!((o.runtime, o.latency_passes), (ScorerKind::SweetZenz, 0));
    assert!(!o.canonical_args().contains("--activations"));
    let o = compare::rerun_options(&m004, &current).unwrap();
    assert!(!o.canonical_args().contains("--activations"));
    assert!(compare::rerun_options(&report("runtime: other\n", "--model xsmall"), &current).is_err());
}

#[test]
fn runtime_and_kernel_options_parse_and_kernel_scalar_needs_the_own_runtime() {
    use fluentim_eval::cli::{Command, parse};
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let Command::Run(o) = parse(args(&["--runtime", "own", "--kernel=scalar", "--threads", "1"])).unwrap() else {
        panic!()
    };
    assert_eq!((o.runtime, o.kernel), (ScorerKind::Own, KernelChoice::Scalar));
    assert_eq!(
        o.canonical_args(),
        "--model xsmall --subset full --seed 20261211 --threads 1 --latency-passes 3 --kernel scalar --activations int8 --threshold-nats 2.7 --strong-nats 1.39"
    );
    // The default runtime is the own one (T005), at the IME's recorded
    // re-calibration thresholds.
    let Command::Run(o) = parse(args(&[])).unwrap() else { panic!() };
    assert_eq!(ScorerKind::DEFAULT, ScorerKind::Own);
    assert_eq!((o.runtime, o.kernel), (ScorerKind::Own, KernelChoice::Auto));
    assert!(o.canonical_args().ends_with(" --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39"));
    assert!(parse(args(&["--runtime", "sweet-zenz", "--kernel", "scalar"])).is_err());
    assert!(parse(args(&["--runtime", "zenz"])).is_err());
    assert!(parse(args(&["--runtime", "own", "--kernel", "avx2"])).is_err());
}

#[test]
fn activations_option_parses_ends_own_args_and_f32_needs_the_own_runtime() {
    use fluentim_eval::cli::{Command, parse};
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let run = |v: &[&str]| match parse(args(v)) {
        Ok(Command::Run(o)) => o,
        other => panic!("{v:?}: {other:?}"),
    };
    // Default int8; both spellings; last one wins.
    assert_eq!(run(&[]).activations, Activations::Int8);
    assert_eq!(run(&["--runtime", "own", "--activations", "f32"]).activations, Activations::F32);
    assert_eq!(run(&["--runtime", "own", "--activations=f32", "--activations", "int8"]).activations, Activations::Int8);
    // The own runtime gets the mode.
    let o = run(&["--runtime", "own", "--activations", "f32", "--threads", "3", "--kernel", "scalar"]);
    let ro = o.runtime_options();
    assert_eq!((ro.threads, ro.kernel, ro.activations), (3, KernelChoice::Scalar, Activations::F32));
    // `args:` of an own run ends with --activations right after --kernel.
    assert_eq!(
        run(&["--runtime", "own", "--subset", "smoke", "--latency-passes", "0"]).canonical_args(),
        "--model xsmall --subset smoke --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39"
    );
    assert!(run(&["--runtime", "own", "--activations", "f32"]).canonical_args().ends_with(" --kernel auto --activations f32 --threshold-nats 2.7 --strong-nats 1.39"));
    // Sweet-zenz: args unchanged (no --activations), f32 is a usage error.
    assert_eq!(
        run(&["--runtime", "sweet-zenz", "--subset", "smoke"]).canonical_args(),
        "--model xsmall --subset smoke --seed 20261211 --threads 8 --latency-passes 3 --kernel auto --threshold-nats 2.7 --strong-nats 1.39"
    );
    assert!(parse(args(&["--runtime", "sweet-zenz", "--activations", "f32"])).is_err());
    assert!(parse(args(&["--runtime", "own", "--activations", "int4"])).is_err());
    assert!(parse(args(&["--runtime", "own", "--activations"])).is_err());
    assert!(fluentim_eval::cli::USAGE.contains("[--activations int8|f32]"));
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
fn args_carry_thresholds_only_when_not_the_recorded_ones_and_the_split_only_for_dev() {
    use fluentim_eval::cli::{Command, parse};
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let canon = |v: &[&str]| match parse(args(v)) {
        Ok(Command::Run(o)) => o.canonical_args(),
        other => panic!("{v:?}: {other:?}"),
    };
    let own = ["--runtime", "own", "--latency-passes", "0"];
    let with = |extra: &[&'static str]| -> Vec<&'static str> { own.iter().chain(extra).copied().collect() };
    // 3.0 / 1.39 and the test split: nothing appended.
    assert_eq!(
        canon(&with(&["--threshold-nats", "3", "--strong-nats", "1.39", "--typing-split", "test"])),
        "--model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --activations int8"
    );
    // Either threshold differing: both, `{:?}` of the f64, after --activations.
    assert_eq!(
        canon(&with(&["--threshold-nats", "3.2"])),
        "--model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --activations int8 --threshold-nats 3.2 --strong-nats 1.39"
    );
    assert!(canon(&with(&["--strong-nats", "1"])).ends_with(" --activations int8 --threshold-nats 2.7 --strong-nats 1.0"));
    // Then the dev split.
    assert!(canon(&with(&["--strong-nats", "0.99", "--typing-split", "dev"]))
        .ends_with(" --activations int8 --threshold-nats 2.7 --strong-nats 0.99 --typing-split dev"));
    assert!(canon(&with(&["--typing-split", "dev"]))
        .ends_with(" --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39 --typing-split dev"));
    // Sweet-zenz: right after --kernel.
    assert_eq!(
        canon(&["--runtime", "sweet-zenz", "--latency-passes", "0", "--typing-split", "dev"]),
        "--model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --threshold-nats 2.7 --strong-nats 1.39 --typing-split dev"
    );
    assert!(canon(&["--runtime", "sweet-zenz", "--threshold-nats", "2.6"])
        .ends_with(" --kernel auto --threshold-nats 2.6 --strong-nats 1.39"));
}

#[test]
fn compare_without_recorded_thresholds_reruns_at_3_0_1_39_on_the_test_split() {
    use fluentim_eval::cli::TypingSplit;
    // Whatever the current options say.
    let current = Options { threshold_nats: 2.0, strong_nats: 0.5, typing_split: TypingSplit::Dev, ..Options::default() };
    for (extra, runtime) in [("", ScorerKind::SweetZenz), ("runtime: own\n", ScorerKind::Own)] {
        let r = report(extra, "--model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 3 --kernel auto");
        let o = compare::rerun_options(&r, &current).unwrap();
        assert_eq!(o.runtime, runtime);
        assert_eq!((o.threshold_nats, o.strong_nats, o.typing_split), (3.0, 1.39, TypingSplit::Test));
        assert!(!o.canonical_args().contains("--threshold-nats") && !o.canonical_args().contains("--typing-split"));
    }
    // Recorded ones are used.
    let r = report(
        "runtime: own\n",
        "--model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 0 --kernel auto --activations int8 --threshold-nats 3.2 --strong-nats 1.19 --typing-split dev",
    );
    let o = compare::rerun_options(&r, &Options::default()).unwrap();
    assert_eq!((o.threshold_nats, o.strong_nats, o.typing_split), (3.2, 1.19, TypingSplit::Dev));
    assert!(o.canonical_args().ends_with(" --activations int8 --threshold-nats 3.2 --strong-nats 1.19 --typing-split dev"));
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
