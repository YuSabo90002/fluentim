//! The `== golden ==` hash encoding on hand-built score-log entries, and the
//! `--compare` runtime rule (a header without a `runtime:` line means
//! sweet-zenz).

use fluentim_eval::cli::Options;
use fluentim_eval::golden::{self, Fnv1a};
use fluentim_eval::compare;
use fluentim_rule::{ScoreCall, ScorerKind};
use fluentim_runtime::{Family, KernelChoice, Scored};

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
    let sz = report("runtime: sweet-zenz\n", "--model xsmall --subset smoke --seed 1 --threads 8 --latency-passes 3 --kernel auto");
    let o = compare::rerun_options(&sz, &current).unwrap();
    assert_eq!((o.runtime, o.latency_passes), (ScorerKind::SweetZenz, 0));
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
    assert_eq!(o.canonical_args(), "--model xsmall --subset full --seed 20261211 --threads 1 --latency-passes 3 --kernel scalar");
    let Command::Run(o) = parse(args(&[])).unwrap() else { panic!() };
    assert_eq!((o.runtime, o.kernel), (ScorerKind::DEFAULT, KernelChoice::Auto));
    assert!(parse(args(&["--runtime", "sweet-zenz", "--kernel", "scalar"])).is_err());
    assert!(parse(args(&["--runtime", "zenz"])).is_err());
    assert!(parse(args(&["--runtime", "own", "--kernel", "avx2"])).is_err());
}
