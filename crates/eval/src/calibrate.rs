//! `--calibrate`: the calibration of the marginal judgment (M010, INTENT SC3,
//! E6–E9, N1, N3; program SYNTHESIS § Cut-off calibration).
//!
//! The command prints the parameter file to stdout:
//!
//! 1. `command: fluentim-eval <canonical args> --calibrate`: rerunning it
//!    reprints the file byte for byte. No line carries the commit, the
//!    machine, a time or the data path.
//! 2. `== selection ==`: the typable UD GSD train lines (corpus order, the
//!    lines that round-trip), reduced to [`SAMPLE_SIZE`] by
//!    [`crate::subset::seeded_sample`] with the run's `--seed` xor
//!    [`TRAIN_SALT`]; the seed, the typable count and the chosen sent_ids in
//!    sample order (E8).
//! 3. `== labels ==`: the sample replayed with the margin judgment (the IME
//!    default `InputConfig`) on the IME's Mitsume judge, on the same
//!    `InputMachine` path as [`crate::replay::replay_keys`]. At every
//!    reflected judgment that is not length-bound, after `attach_punct` as
//!    the machine applies it, each segment i except the last whose preceding
//!    text (the committed text, the leading punctuation and the surfaces of
//!    segments 0..i) is a gold prefix ([`crate::typing::fold`]) gives one
//!    sample: (depth bucket of `right_counts(n, Counting::Eng)[i]`, the
//!    segment's `marginal`, correct = the text through segment i is still a
//!    gold prefix) ([`judgment_samples`]).
//! 4. `== fit ==`: per depth bucket 0, 1, 2, ≥3 (E7), a non-decreasing
//!    isotonic map from statistic to P(correct) by pool-adjacent-violators,
//!    equal statistics pooled ([`fit`]); each step's statistic range (Rust
//!    `{:?}`, exact), count, correct count and fitted rate.
//! 5. `== reliability ==`: per bucket, ten statistic bins of width 0.1
//!    (count, mean statistic, observed rate, fitted rate): the calibration
//!    curve.
//! 6. `== dev ==`: for every level q of [`LEVEL_GRID`], ρ_d(q) = the smallest
//!    train statistic at which bucket d's map reaches q, or [`NEVER`]
//!    ([`rho_at`]); the full UD GSD dev split replayed once per level under
//!    the marginal judgment and once under the margin default (the
//!    reference), with shared inference ([`crate::cutoff::replay_configs`]).
//!    Then [`RULE`] and the `chosen:` line last ([`select`], rates compared
//!    as printed in hundredths, E5, E9). The test split is never read (N1).
//!
//! Determinism (E6): one judge at `--quality-threads` (1 by default), a
//! fixed seed, a fixed replay order (train sample, then dev line by line with
//! the configurations in a fixed order), integer pooling in the fit, and
//! fixed-point printing. Fused marginals depend on the engine's conversion
//! history in the last bits (M010 T001 Log), so the whole command always
//! converts in the same order.

use std::path::Path;

use anyhow::Context;
use fluentim_input::{InputConfig, InputMachine, Key};
use fluentim_rule::{Counting, Judge, Judgment, Punct, SegmentView, attach_punct, depth_bucket, right_counts};

use crate::cli::Options;
use crate::corpus::{self, TypedLine};
use crate::cutoff;
use crate::mitsume::{self, MarginalCounts};
use crate::report;
use crate::subset::{self, Subset};
use crate::sweep;
use crate::typing::{self, Totals};

/// Lines of the train sample.
pub const SAMPLE_SIZE: usize = 1000;

/// The salt xored into `--seed` for the train sample ("CALTRAIN").
pub const TRAIN_SALT: u64 = 0x4341_4c54_5241_494e;

/// Depth buckets 0, 1, 2 and ≥3.
pub const BUCKETS: usize = 4;

/// ρ_d of a level that bucket d's map never reaches: above 1.0, "never at
/// that depth".
pub const NEVER: f64 = 2.0;

/// The calibrated levels q (target P(correct)), ascending, in (0, 1].
pub const LEVEL_GRID: [f64; 20] = [
    0.5, 0.6, 0.7, 0.8, 0.85, 0.9, 0.92, 0.94, 0.95, 0.96, 0.97, 0.975, 0.98, 0.985, 0.99, 0.9925, 0.995, 0.9975, 0.999, 1.0,
];

/// Reliability bins per bucket.
pub const BINS: usize = 10;

/// The `rule:` line of the dev selection (owner ruling C2 "誤確定を margin
/// 以下に (推奨)").
pub const RULE: &str = "rule: among levels whose dev wrong-commit rate <= the margin judgment's dev wrong-commit rate, the lowest dev hold rate; ties: the higher level; when no level qualifies: the lowest dev wrong-commit rate, ties: the higher level";

/// The indices into the typable train lines of the sample, ascending (=
/// sample order).
pub fn train_sample(seed: u64, typable: usize) -> Vec<usize> {
    subset::seeded_sample(seed ^ TRAIN_SALT, typable, SAMPLE_SIZE)
}

/// One labelled sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Depth bucket ([`depth_bucket`]).
    pub bucket: usize,
    pub statistic: f64,
    pub correct: bool,
}

/// The samples of one reflected judgment: `gold` is the folded gold text,
/// `before` the text committed before the judgment, `lead` the leading
/// punctuation the judgment flushes, `segments` the judgment's segments
/// after `attach_punct`. Segment i (never the last) gives a sample when the
/// text before it is a gold prefix.
pub fn judgment_samples(gold: &str, before: &str, lead: &str, segments: &[SegmentView]) -> Vec<Sample> {
    let n = segments.len();
    let depth = right_counts(n, Counting::Eng);
    let mut text = format!("{before}{lead}");
    let mut out = Vec::new();
    if !gold.starts_with(&typing::fold(&text)) {
        return out;
    }
    for i in 0..n.saturating_sub(1) {
        text.push_str(&segments[i].surface);
        let correct = gold.starts_with(&typing::fold(&text));
        out.push(Sample { bucket: depth_bucket(depth[i]), statistic: segments[i].marginal, correct });
        if !correct {
            break;
        }
    }
    out
}

/// The samples of a labelling replay, by bucket, and its counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Labels {
    /// (statistic, correct) per bucket, in replay order.
    pub samples: [Vec<(f64, bool)>; BUCKETS],
    /// Reflected judgments.
    pub judgments: u64,
    /// Of those, length-bound ones (no samples).
    pub length_bound: u64,
}

impl Labels {
    fn add(&mut self, s: Sample) {
        self.samples[s.bucket].push((s.statistic, s.correct));
    }
}

/// The segments of `segments` as the machine with `punct` reflects them:
/// (leading punctuation bytes, segments).
fn as_applied(punct: Punct, segments: &[SegmentView]) -> (usize, Vec<SegmentView>) {
    match punct {
        Punct::Attach => {
            let a = attach_punct(segments);
            (a.lead, a.segments)
        }
        Punct::Count => (0, segments.to_vec()),
    }
}

/// Replays `lines` with `cfg` on `judge` (the [`crate::replay::replay_keys`]
/// path: a fresh machine per line, every pending judgment after every key,
/// then Enter) and labels every reflected judgment ([`judgment_samples`]).
pub fn label_lines(judge: &mut dyn Judge, cfg: InputConfig, lines: &[TypedLine]) -> anyhow::Result<Labels> {
    let mut labels = Labels::default();
    for (i, line) in lines.iter().enumerate() {
        eprint!("\rfluentim-eval: calibrate: train line {}/{}", i + 1, lines.len());
        label_line(judge, cfg, line, &mut labels).map_err(|e| e.context(format!("line {}", line.id)))?;
    }
    if !lines.is_empty() {
        eprintln!();
    }
    Ok(labels)
}

fn label_line(judge: &mut dyn Judge, cfg: InputConfig, line: &TypedLine, labels: &mut Labels) -> anyhow::Result<()> {
    let gold = typing::fold(&line.gold);
    let mut m = InputMachine::with_config(cfg);
    let mut committed = String::new();
    for c in line.keys.chars() {
        m.handle(Key::Char(c));
        committed.push_str(&m.take_commit());
        while let Some(ticket) = m.judge_ticket() {
            let resp = judge
                .judge_spelled(&ticket.request(), &ticket.spellings)
                .with_context(|| format!("judgment of a {}-byte reading", ticket.reading.len()))?;
            if !m.apply_judgment(&ticket, &resp) {
                break;
            }
            labels.judgments += 1;
            if resp.length_bound {
                labels.length_bound += 1;
            } else {
                let (lead, segments) = as_applied(cfg.punct, &resp.segments);
                for s in judgment_samples(&gold, &committed, &ticket.reading[..lead], &segments) {
                    labels.add(s);
                }
            }
            committed.push_str(&m.take_commit());
        }
    }
    m.handle(Key::Enter);
    Ok(())
}

/// One step of an isotonic map: the pooled samples with statistics from `lo`
/// to `hi`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub lo: f64,
    pub hi: f64,
    pub count: u64,
    pub correct: u64,
}

impl Step {
    /// The fitted P(correct): `correct / count`.
    pub fn rate(&self) -> f64 {
        self.correct as f64 / self.count as f64
    }
}

/// A non-decreasing step map from statistic to P(correct), steps ascending.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IsoMap {
    pub steps: Vec<Step>,
}

impl IsoMap {
    /// The fitted rate at `x`: the rate of the last step with `lo <= x`, the
    /// first step's below it; 0 for an empty map.
    pub fn value_at(&self, x: f64) -> f64 {
        match self.steps.iter().rev().find(|s| s.lo <= x).or(self.steps.first()) {
            Some(s) => s.rate(),
            None => 0.0,
        }
    }
}

/// The pool-adjacent-violators fit of `samples` (statistic, correct): sorted
/// by statistic ([`f64::total_cmp`]), equal statistics pooled into one block,
/// then adjacent blocks merged while the left one's rate exceeds the right
/// one's (compared exactly in integers). The result does not depend on the
/// order of `samples`.
pub fn fit(samples: &[(f64, bool)]) -> IsoMap {
    let mut v = samples.to_vec();
    v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut blocks: Vec<Step> = Vec::new();
    for (x, c) in v {
        match blocks.last_mut() {
            Some(b) if b.hi.total_cmp(&x).is_eq() => {
                b.count += 1;
                b.correct += u64::from(c);
            }
            _ => blocks.push(Step { lo: x, hi: x, count: 1, correct: u64::from(c) }),
        }
    }
    let mut out: Vec<Step> = Vec::with_capacity(blocks.len());
    for b in blocks {
        out.push(b);
        while out.len() >= 2 {
            let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
            if u128::from(a.correct) * u128::from(b.count) > u128::from(b.correct) * u128::from(a.count) {
                out.pop();
                *out.last_mut().unwrap() =
                    Step { lo: a.lo, hi: b.hi, count: a.count + b.count, correct: a.correct + b.correct };
            } else {
                break;
            }
        }
    }
    IsoMap { steps: out }
}

/// ρ(q) of one bucket: the smallest train statistic at which `map` reaches
/// `q` (the `lo` of the first step whose rate is at least `q`), or [`NEVER`].
pub fn rho_at(map: &IsoMap, q: f64) -> f64 {
    map.steps.iter().find(|s| s.rate() >= q).map_or(NEVER, |s| s.lo)
}

/// ρ_d(q) of every bucket.
pub fn rhos(maps: &[IsoMap; BUCKETS], q: f64) -> [f64; BUCKETS] {
    std::array::from_fn(|d| rho_at(&maps[d], q))
}

/// `r0,r1,r2,r3`, each `{:?}` (parses back to the exact `f64`; usable as
/// `--rho`).
pub fn rho_text(rho: &[f64; BUCKETS]) -> String {
    let [r0, r1, r2, r3] = rho;
    format!("{r0:?},{r1:?},{r2:?},{r3:?}")
}

/// The dev selection's choice: the index into the levels and whether it
/// qualified (dev wrong-commit rate <= the margin judgment's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub index: usize,
    pub qualified: bool,
}

/// [`RULE`] over `points` (dev wrong-commit rate, dev hold rate), both in
/// printed hundredths, in ascending level order, against the margin
/// judgment's dev wrong-commit rate `reference` (hundredths). `None` only for
/// no points.
pub fn select(reference: u64, points: &[(u64, u64)]) -> Option<Choice> {
    let mut best: Option<usize> = None;
    for (i, &(w, h)) in points.iter().enumerate() {
        // A later tie has the higher level.
        if w <= reference && best.is_none_or(|b| h <= points[b].1) {
            best = Some(i);
        }
    }
    if let Some(index) = best {
        return Some(Choice { index, qualified: true });
    }
    for (i, &(w, _)) in points.iter().enumerate() {
        if best.is_none_or(|b| w <= points[b].0) {
            best = Some(i);
        }
    }
    best.map(|index| Choice { index, qualified: false })
}

/// `wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>,
/// implicit flushes <n>` of `t`.
pub fn point(t: &Totals) -> String {
    format!("{}, implicit flushes {}", sweep::quality(t), t.implicit_flushes)
}

fn hundredths_of(num: u64, den: u64) -> u64 {
    sweep::hundredths(&report::pct(num, den)).expect("report::pct prints two decimals")
}

/// Everything the parameter file prints.
#[derive(Clone, Debug, PartialEq)]
pub struct Calibration {
    /// The canonical arguments after `fluentim-eval ` ([`Options::calibrate_command`]).
    pub command: String,
    pub seed: u64,
    /// Typable train lines (the population of the sample).
    pub typable: usize,
    /// The sample's sent_ids in sample order.
    pub sent_ids: Vec<String>,
    pub labels: Labels,
    /// The train replay's marginal statistic counts.
    pub counts: MarginalCounts,
    /// The dev lines replayed.
    pub dev_lines: usize,
    /// The margin reference's configuration (`threshold_nats`, `strong_nats`,
    /// `hold`).
    pub reference_cfg: (f64, f64, usize),
    /// The margin judgment's dev totals.
    pub reference: Totals,
    /// The dev totals of every [`LEVEL_GRID`] level, in order.
    pub dev: Vec<Totals>,
}

/// The fits of `labels`, by bucket.
pub fn fits(labels: &Labels) -> [IsoMap; BUCKETS] {
    std::array::from_fn(|d| fit(&labels.samples[d]))
}

fn reliability(out: &mut String, d: usize, map: &IsoMap, samples: &[(f64, bool)]) {
    let mut v = samples.to_vec();
    v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut count = [0u64; BINS];
    let mut correct = [0u64; BINS];
    let mut stat = [0f64; BINS];
    let mut fitted = [0f64; BINS];
    for (x, c) in v {
        let b = ((x * BINS as f64).floor().max(0.0) as usize).min(BINS - 1);
        count[b] += 1;
        correct[b] += u64::from(c);
        stat[b] += x;
        fitted[b] += map.value_at(x);
    }
    for b in 0..BINS {
        let range = format!("{:.1}-{:.1}", b as f64 / BINS as f64, (b + 1) as f64 / BINS as f64);
        if count[b] == 0 {
            out.push_str(&format!("bucket {} bin {range}: count 0\n", label(d)));
            continue;
        }
        let n = count[b] as f64;
        out.push_str(&format!(
            "bucket {} bin {range}: count {}, mean statistic {:.4}, observed rate {:.4}, fitted rate {:.4}\n",
            label(d),
            count[b],
            stat[b] / n,
            correct[b] as f64 / n,
            fitted[b] / n
        ));
    }
}

/// `0`, `1`, `2` or `3+`.
fn label(d: usize) -> &'static str {
    ["0", "1", "2", "3+"][d]
}

/// The parameter file of `c`: the sections described in the module docs,
/// `chosen:` last.
pub fn render(c: &Calibration) -> String {
    let maps = fits(&c.labels);
    let mut out = String::new();
    out.push_str(&format!("command: fluentim-eval {}\n", c.command));
    out.push_str("== selection ==\n");
    out.push_str(&format!("corpus: ud-gsd train, typable lines: {}\n", c.typable));
    out.push_str(&format!("seed: {}, salt: 0x{TRAIN_SALT:016x}\n", c.seed));
    out.push_str(&format!("sample: {} lines (seeded_sample(seed ^ salt, {}, {SAMPLE_SIZE}), sample order)\n", c.sent_ids.len(), c.typable));
    for id in &c.sent_ids {
        out.push_str(&format!("line: {id}\n"));
    }
    out.push_str("== labels ==\n");
    out.push_str("labels: the margin judgment replay of the sample; per reflected judgment that is not length-bound, after attach_punct, every segment but the last whose preceding text is a gold prefix; correct: the text through the segment is still a gold prefix\n");
    out.push_str(&format!("judgments: {}, length-bound: {}\n", c.labels.judgments, c.labels.length_bound));
    for l in crate::marginal_lines(&c.counts) {
        out.push_str(&l);
        out.push('\n');
    }
    for d in 0..BUCKETS {
        let s = &c.labels.samples[d];
        let k = s.iter().filter(|x| x.1).count();
        out.push_str(&format!("bucket {}: samples {}, correct {k}\n", label(d), s.len()));
    }
    out.push_str("== fit ==\n");
    for (d, map) in maps.iter().enumerate() {
        out.push_str(&format!("bucket {} steps: {}\n", label(d), map.steps.len()));
        for (i, s) in map.steps.iter().enumerate() {
            out.push_str(&format!(
                "bucket {} step {}: statistic {:?} to {:?}, count {}, correct {}, fitted {:.6}\n",
                label(d),
                i + 1,
                s.lo,
                s.hi,
                s.count,
                s.correct,
                s.rate()
            ));
        }
    }
    out.push_str("== reliability ==\n");
    for (d, map) in maps.iter().enumerate() {
        reliability(&mut out, d, map, &c.labels.samples[d]);
    }
    out.push_str("== dev ==\n");
    out.push_str(&format!("corpus: ud-gsd dev, lines: {}\n", c.dev_lines));
    let reference_wrong = hundredths_of(c.reference.wrong_lines, c.reference.implicit_flushes);
    let mut pts = Vec::with_capacity(c.dev.len());
    for (&q, t) in LEVEL_GRID.iter().zip(&c.dev) {
        let w = hundredths_of(t.wrong_lines, t.implicit_flushes);
        let h = hundredths_of(t.held_chars, t.gold_chars);
        pts.push((w, h));
        out.push_str(&format!(
            "level {q:?} rho {}: {}, qualifies: {}\n",
            rho_text(&rhos(&maps, q)),
            point(t),
            if w <= reference_wrong { "yes" } else { "no" }
        ));
    }
    let (rt, rs, rh) = c.reference_cfg;
    let ref_wrong = report::pct(c.reference.wrong_lines, c.reference.implicit_flushes);
    out.push_str(&format!("margin reference (threshold-nats {rt:?} strong-nats {rs:?} hold {rh}): {}\n", point(&c.reference)));
    out.push_str(RULE);
    out.push('\n');
    let choice = select(reference_wrong, &pts).expect("LEVEL_GRID is not empty");
    let q = LEVEL_GRID[choice.index];
    let t = &c.dev[choice.index];
    let reason = if choice.qualified {
        format!("the lowest dev hold rate among levels with a dev wrong-commit rate <= the margin judgment's {ref_wrong}%")
    } else {
        format!("no level has a dev wrong-commit rate <= the margin judgment's {ref_wrong}%; the lowest dev wrong-commit rate")
    };
    out.push_str(&format!(
        "chosen: level {q:?} rho {} dev wrong-commit rate {}%, dev hold rate {}% ({reason})\n",
        rho_text(&rhos(&maps, q)),
        report::pct(t.wrong_lines, t.implicit_flushes),
        report::pct(t.held_chars, t.gold_chars)
    ));
    out
}

/// The calibration a parameter file records: the per-bucket fits and the
/// `chosen:` line.
#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    pub maps: [IsoMap; BUCKETS],
    pub level: f64,
    pub rho: [f64; BUCKETS],
}

impl Params {
    /// ρ_d(q) from the fits.
    pub fn rho_at(&self, q: f64) -> [f64; BUCKETS] {
        rhos(&self.maps, q)
    }
}

/// Parses a `chosen: level <q> rho <r0>,<r1>,<r2>,<r3> …` line: the level and
/// the four exact `rho` values.
pub fn parse_chosen(line: &str) -> anyhow::Result<(f64, [f64; BUCKETS])> {
    let bad = || anyhow::anyhow!("not a chosen line: {line}");
    let rest = line.strip_prefix("chosen: level ").ok_or_else(bad)?;
    let mut words = rest.split(' ');
    let q: f64 = words.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
    anyhow::ensure!(words.next() == Some("rho"), "not a chosen line: {line}");
    let r = words.next().ok_or_else(bad)?;
    let parts: Vec<&str> = r.split(',').collect();
    anyhow::ensure!(parts.len() == BUCKETS, "not a chosen line: {line}");
    let mut rho = [0.0; BUCKETS];
    for (o, p) in rho.iter_mut().zip(parts) {
        *o = p.parse().map_err(|_| bad())?;
    }
    Ok((q, rho))
}

/// Parses a `bucket <d> step <i>: statistic <lo> to <hi>, count <n>, correct
/// <k>, fitted <r>` line.
fn parse_step(line: &str) -> Option<(usize, Step)> {
    let rest = line.strip_prefix("bucket ")?;
    let (d, rest) = rest.split_once(" step ")?;
    let d = ["0", "1", "2", "3+"].iter().position(|l| *l == d)?;
    let (_, rest) = rest.split_once(": statistic ")?;
    let (lo, rest) = rest.split_once(" to ")?;
    let (hi, rest) = rest.split_once(", count ")?;
    let (count, rest) = rest.split_once(", correct ")?;
    let (correct, _) = rest.split_once(", fitted ")?;
    Some((d, Step { lo: lo.parse().ok()?, hi: hi.parse().ok()?, count: count.parse().ok()?, correct: correct.parse().ok()? }))
}

/// Reads a parameter file's text: its fits (`== fit ==` step lines) and its
/// last line, the `chosen:` line, whose rho must equal ρ_d of its level from
/// the fits.
pub fn read_params(text: &str) -> anyhow::Result<Params> {
    anyhow::ensure!(
        text.lines().next().is_some_and(|l| l.starts_with("command: fluentim-eval ") && l.contains(" --calibrate")),
        "not a calibration parameter file (no `command: fluentim-eval … --calibrate` first line)"
    );
    let mut maps: [IsoMap; BUCKETS] = Default::default();
    for l in text.lines().skip_while(|l| *l != "== fit ==").skip(1).take_while(|l| !l.starts_with("== ")) {
        if let Some((d, s)) = parse_step(l) {
            maps[d].steps.push(s);
        }
    }
    let last = text.lines().last().unwrap_or("");
    let (level, rho) = parse_chosen(last)?;
    let p = Params { maps, level, rho };
    anyhow::ensure!(
        p.rho_at(level).map(f64::to_bits) == rho.map(f64::to_bits),
        "the chosen rho {} is not the fit's rho {} at level {level:?}",
        rho_text(&rho),
        rho_text(&p.rho_at(level))
    );
    Ok(p)
}

/// Reads the parameter file at `path` ([`read_params`]).
pub fn read_params_file(path: &Path) -> anyhow::Result<Params> {
    let text = std::fs::read_to_string(path).with_context(|| format!("cannot read the calibration {}", path.display()))?;
    read_params(&text).with_context(|| format!("the calibration {}", path.display()))
}

/// `--calibrate`: runs the calibration and returns the parameter file.
/// Pins `--threads` CPUs, opens the IME's Mitsume judge at
/// `--quality-threads` threads, labels the train sample, fits, and replays
/// the dev split once per level and once for the margin reference.
pub fn run(o: &Options) -> anyhow::Result<String> {
    let command = o.calibrate_command().context("not a --calibrate run")?;
    anyhow::ensure!(o.judgment == Judgment::Margin, "--calibrate replays with the margin judgment");
    crate::latency::pin(o.threads)?;
    let dir = crate::mitsume_dir(o)?;
    let data = crate::data_dir(o)?;
    eprintln!("fluentim-eval: calibrate: reading UD GSD train");
    let train = corpus::typing_lines_of(&data, Subset::Full, o.seed, "train")?;
    let picked = train_sample(o.seed, train.len());
    let sample: Vec<TypedLine> = picked.iter().map(|&i| train[i].clone()).collect();
    eprintln!("fluentim-eval: calibrate: reading UD GSD dev");
    let dev = corpus::typing_lines_of(&data, Subset::Full, o.seed, "dev")?;
    let cfg = o.input_config();
    eprintln!("fluentim-eval: opening the IME's Mitsume ({}) at {} thread(s)", dir.display(), o.quality_threads);
    let mut judge = mitsume::ImeJudge::open(&dir, o.quality_threads)?;
    let labels = label_lines(&mut judge, cfg, &sample)?;
    let counts = judge.take_marginal_counts();
    let maps = fits(&labels);
    let mut cfgs = Vec::with_capacity(LEVEL_GRID.len() + 1);
    for &q in &LEVEL_GRID {
        let mut c = cfg;
        c.rule.judgment = Judgment::Marginal;
        c.rule.rho = rhos(&maps, q);
        cfgs.push(c);
    }
    cfgs.push(cfg);
    eprintln!("fluentim-eval: calibrate: {} dev configurations on {} lines", cfgs.len(), dev.len());
    let (mut totals, reuse) = cutoff::replay_configs(&mut judge, &cfgs, &dev, true)?;
    eprintln!("fluentim-eval: calibrate: {} inference calls, {} reused", reuse.calls, reuse.reused);
    let reference = totals.pop().context("no reference totals")?;
    let c = Calibration {
        command,
        seed: o.seed,
        typable: train.len(),
        sent_ids: sample.iter().map(|l| l.id.clone()).collect(),
        labels,
        counts,
        dev_lines: dev.len(),
        reference_cfg: (cfg.rule.threshold_nats, cfg.rule.strong_nats, cfg.rule.hold),
        reference,
        dev: totals,
    };
    Ok(render(&c))
}
