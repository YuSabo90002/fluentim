//! `--ablation` (INTENT E4) and `--sweep --reference <file>` (INTENT E9,
//! owner ruling C5 "開発分割で1コマンドの格子探索 (推奨)", and the
//! 2026-12-16 ruling that carries the homophone hold onto Mitsume, so
//! `strong_nats` is swept too).
//!
//! Both replay the run's typing lines once per configuration with shared
//! inference ([`cutoff::replay_configs`]: one per-line exact-input judgment
//! cache, the `--curves` pattern of owner correction "推論を使い回す形に直し
//! て"); the judgments do not depend on a hold condition or a threshold, so
//! every configuration equals a fresh replay of it.
//!
//! - `--ablation`: for each hold condition of [`CONDITIONS`], the replay
//!   with only that `Conditions` flag false (everything else as the main
//!   pass): `<condition> off: wrong-commit rate <x>%, hold rate <y>%,
//!   keystrokes until flush mean <z>`.
//! - `--sweep`: every pair of [`GAP_GRID`] × [`STRONG_GRID`] (threshold
//!   ascending, then strong ascending) on the UD GSD dev split, against a
//!   committed reference dev report, with the selection rule [`RULE`]. Rates
//!   are compared as printed, in hundredths of a percent. Nothing is timed,
//!   so a rerun prints the same bytes.

use std::path::Path;

use anyhow::Context;
use fluentim_input::InputConfig;
use fluentim_rule::Judge;

use crate::corpus::TypedLine;
use crate::cutoff::{self, Reuse};
pub use crate::cutoff::GAP_GRID;
use crate::report::{self, Section};
use crate::typing::{self, Totals};

/// The `strong_nats` grid of `--sweep`: ascending, strictly positive (so the
/// carried homophone hold is never switched off), and containing the current
/// 1.39.
pub const STRONG_GRID: [f64; 11] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.39, 1.5, 1.75, 2.0, 2.5, 3.0];

/// The hold conditions `--ablation` switches off one at a time, in report
/// order.
pub const CONDITIONS: [&str; 4] = ["homophones", "reselected", "disagreement", "unknown_word"];

/// The `rule:` line of `--sweep`.
pub const RULE: &str = "rule: among grid points whose dev hold rate <= the reference dev hold rate, the lowest dev wrong-commit rate; ties: the larger threshold-nats, then the larger strong-nats";

/// `cfg` with the hold condition `name` ([`CONDITIONS`]) switched off.
pub fn condition_off(cfg: InputConfig, name: &str) -> InputConfig {
    let mut c = cfg;
    let k = &mut c.rule.conditions;
    match name {
        "homophones" => k.homophones = false,
        "reselected" => k.reselected = false,
        "disagreement" => k.disagreement = false,
        "unknown_word" => k.unknown_word = false,
        other => panic!("unknown hold condition {other}"),
    }
    c
}

/// `wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>`
/// of `t`, in the `== typing ==` number formats.
pub fn quality(t: &Totals) -> String {
    let sum: u64 = t.until_flush.iter().sum();
    format!(
        "wrong-commit rate {}%, hold rate {}%, keystrokes until flush mean {}",
        report::pct(t.wrong_lines, t.implicit_flushes),
        report::pct(t.held_chars, t.gold_chars),
        typing::fixed3(sum, t.until_flush.len() as u64)
    )
}

/// The totals of every [`CONDITIONS`] entry switched off alone, in order,
/// replayed on `judge` with `cfg` otherwise (shared inference with `reuse`,
/// else fresh replays; both give the same totals).
pub fn ablation(
    judge: &mut dyn Judge,
    cfg: InputConfig,
    lines: &[TypedLine],
    reuse: bool,
) -> anyhow::Result<(Vec<Totals>, Reuse)> {
    let cfgs: Vec<InputConfig> = CONDITIONS.iter().map(|c| condition_off(cfg, c)).collect();
    cutoff::replay_configs(judge, &cfgs, lines, reuse)
}

/// The `== ablation ==` section of [`ablation`]'s totals.
pub fn ablation_section(totals: &[Totals]) -> Section {
    let mut s = Section::new("ablation");
    for (name, t) in CONDITIONS.iter().zip(totals) {
        s.line(format!("{name} off: {}", quality(t)));
    }
    s
}

/// The grid of `--sweep`: every (threshold-nats, strong-nats) of
/// [`GAP_GRID`] × [`STRONG_GRID`], threshold ascending, then strong
/// ascending.
pub fn grid() -> Vec<(f64, f64)> {
    GAP_GRID.iter().flat_map(|&t| STRONG_GRID.iter().map(move |&s| (t, s))).collect()
}

/// The totals of every point of `points` on `judge` with `cfg` (only
/// `threshold_nats` and `strong_nats` vary), in order.
pub fn sweep_totals(
    judge: &mut dyn Judge,
    cfg: InputConfig,
    lines: &[TypedLine],
    points: &[(f64, f64)],
    reuse: bool,
) -> anyhow::Result<(Vec<Totals>, Reuse)> {
    let cfgs: Vec<InputConfig> = points
        .iter()
        .map(|&(t, s)| {
            let mut c = cfg;
            c.rule.threshold_nats = t;
            c.rule.strong_nats = s;
            c
        })
        .collect();
    cutoff::replay_configs(judge, &cfgs, lines, reuse)
}

/// A rate as printed (`12.34`) in hundredths (`1234`).
pub fn hundredths(printed: &str) -> anyhow::Result<u64> {
    let (int, frac) = printed.split_once('.').with_context(|| format!("not a rate with two decimals: {printed}"))?;
    anyhow::ensure!(frac.len() == 2, "not a rate with two decimals: {printed}");
    let i: u64 = int.parse().with_context(|| format!("not a rate: {printed}"))?;
    let f: u64 = frac.parse().with_context(|| format!("not a rate: {printed}"))?;
    Ok(i * 100 + f)
}

/// The reference of a sweep: a committed dev-split report's typing numbers
/// as printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// The header's `model:` value.
    pub model: String,
    /// The file as given on the command line.
    pub file: String,
    pub wrong_commit: String,
    pub hold: String,
    pub until_flush_mean: String,
}

fn header_value<'a>(report: &'a str, key: &str) -> Option<&'a str> {
    report
        .lines()
        .skip(1)
        .take_while(|l| !l.starts_with("== "))
        .find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix(": ")))
}

/// Reads the reference report `text` (named `file`) for a sweep at `seed`
/// and `subset`: it must be a report whose `args:` has `--typing-split dev`
/// and whose `seed:` and `subset:` equal the sweep's; its `== typing ==`
/// section gives the wrong-commit rate, the hold rate and the mean
/// keystrokes until flush.
pub fn read_reference(text: &str, file: &str, seed: u64, subset: &str) -> anyhow::Result<Reference> {
    anyhow::ensure!(text.lines().next() == Some("== header =="), "the reference {file} is not a fluentim-eval report");
    let args = header_value(text, "args").with_context(|| format!("the reference {file} has no args line"))?;
    let words: Vec<&str> = args.split_whitespace().collect();
    anyhow::ensure!(
        words.windows(2).any(|w| w == ["--typing-split", "dev"]),
        "the reference {file} is not a dev-split report (its args have no --typing-split dev)"
    );
    let rseed = header_value(text, "seed").unwrap_or("");
    anyhow::ensure!(rseed == seed.to_string(), "the reference {file} has seed {rseed}, the sweep seed {seed}");
    let rsubset = header_value(text, "subset").unwrap_or("");
    anyhow::ensure!(rsubset == subset, "the reference {file} has subset {rsubset}, the sweep subset {subset}");
    let model = header_value(text, "model").with_context(|| format!("the reference {file} has no model line"))?;
    let typing: Vec<&str> = text
        .lines()
        .skip_while(|l| *l != "== typing ==")
        .skip(1)
        .take_while(|l| !l.starts_with("== "))
        .collect();
    let field = |prefix: &str, end: &str| -> anyhow::Result<String> {
        typing
            .iter()
            .find_map(|l| l.strip_prefix(prefix))
            .and_then(|r| r.split(end).next())
            .map(str::to_string)
            .with_context(|| format!("the reference {file} has no `{}` typing line", prefix.trim_end()))
    };
    let r = Reference {
        model: model.to_string(),
        file: file.to_string(),
        wrong_commit: field("wrong-commit rate: ", "%")?,
        hold: field("hold rate: ", "%")?,
        until_flush_mean: field("keystrokes until flush: mean ", ",")?,
    };
    hundredths(&r.wrong_commit)?;
    hundredths(&r.hold)?;
    Ok(r)
}

/// The stdout of a sweep and whether a point was chosen: `command:`,
/// [`RULE`], `reference …`, one line per point (`points` and `totals` in
/// grid order), and `chosen: …`.
pub fn render(command: &str, reference: &Reference, points: &[(f64, f64)], totals: &[Totals]) -> (String, bool) {
    let r_hold = hundredths(&reference.hold).unwrap_or(0);
    let mut out = String::new();
    out.push_str(&format!("command: fluentim-eval {command}\n"));
    out.push_str(RULE);
    out.push('\n');
    out.push_str(&format!(
        "reference {} ({}): wrong-commit rate {}%, hold rate {}%, keystrokes until flush mean {}\n",
        reference.model, reference.file, reference.wrong_commit, reference.hold, reference.until_flush_mean
    ));
    // (wrong-commit hundredths, index) of the best feasible point so far.
    let mut best: Option<(u64, usize)> = None;
    for (i, (&(t, s), tot)) in points.iter().zip(totals).enumerate() {
        let hold = report::pct(tot.held_chars, tot.gold_chars);
        let wrong = report::pct(tot.wrong_lines, tot.implicit_flushes);
        let feasible = hundredths(&hold).unwrap_or(u64::MAX) <= r_hold;
        out.push_str(&format!(
            "threshold-nats {t:?} strong-nats {s:?}: {}, feasible: {}\n",
            quality(tot),
            if feasible { "yes" } else { "no" }
        ));
        if feasible {
            let w = hundredths(&wrong).unwrap_or(u64::MAX);
            // Points come threshold ascending, then strong ascending, so a
            // later tie has the larger threshold, or the same threshold and
            // the larger strong.
            if best.is_none_or(|(bw, _)| w <= bw) {
                best = Some((w, i));
            }
        }
    }
    match best {
        Some((_, i)) => {
            let (t, s) = points[i];
            let hold = report::pct(totals[i].held_chars, totals[i].gold_chars);
            out.push_str(&format!(
                "chosen: threshold-nats {t:?} strong-nats {s:?} (dev hold rate {hold}% <= reference dev hold rate {}%)\n",
                reference.hold
            ));
            (out, true)
        }
        None => {
            out.push_str(&format!(
                "chosen: none (no grid point has a dev hold rate <= reference dev hold rate {}%)\n",
                reference.hold
            ));
            (out, false)
        }
    }
}

/// Reads the reference report at `path`.
pub fn read_reference_file(path: &Path, seed: u64, subset: &str) -> anyhow::Result<Reference> {
    let text = std::fs::read_to_string(path).with_context(|| format!("cannot read the reference {}", path.display()))?;
    read_reference(&text, &path.display().to_string(), seed, subset)
}
