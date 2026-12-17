//! `--compare <file>`: rerun with the options recorded in a report's header
//! and compare the comparable parts.
//!
//! The comparable part of a report is every line after the header section up
//! to the `== latency ==` line (or the end). Only own-runtime reports (header
//! line `runtime: own`) can be rerun; a report without it (every M004 report
//! and the other sweet-zenz records) was recorded with the deleted sweet-zenz
//! scorer and is refused. An own-runtime report reruns with `--engine zenz`:
//! its `args:` has no `--engine` (every report made before M008 T010, when
//! zenz was the default engine) or `--engine zenz`. A report whose `args:`
//! has no `--activations`
//! (every own report made before int8 activations) reruns with
//! `--activations f32`. A report whose `args:` has no `--threshold-nats` /
//! `--strong-nats` reruns at 3.0 / 1.39, and one without `--typing-split` on
//! the UD GSD test split, whatever the current defaults (every report made
//! before T004). A report whose `args:` has no `--hold` reruns at `hold` 3
//! (every report made before M006 T002). A Mitsume report (header line
//! `runtime: mitsume`, made with `--engine mitsume`) reruns with its
//! recorded args, which name every option it uses, and `--mitsume-assets`
//! from the current command line. A Mitsume report whose `args:` has
//! `--adapter ime` was judged by the IME's Mitsume judge
//! (`fluentim_mitsume::ImeJudge`) and reruns with it; an `args:` without
//! `--adapter` means the M006 adapter (`MitsumeJudge`), so every report made
//! before M008 T006 reruns as it was made (`--engine mitsume` without
//! `--adapter` still parses as the M006 adapter; only a command line with no
//! `--engine` at all defaults to `--adapter ime`). A report made with `--curves`,
//! `--slices` or `--ablation` has them last in its `args:` and reruns with
//! them, so its `== curves ==`, `== slices ==` and `== ablation ==` sections
//! are compared too.

use anyhow::Context;

use crate::cli::{self, Command, Options};

/// The value of the header line `<key>: <value>`, if the header has one.
fn header_value<'a>(report: &'a str, key: &str) -> anyhow::Result<Option<&'a str>> {
    let mut lines = report.lines();
    anyhow::ensure!(lines.next() == Some("== header =="), "the file is not a fluentim-eval report");
    for l in lines {
        if l.starts_with("== ") {
            break;
        }
        if let Some(v) = l.strip_prefix(key).and_then(|r| r.strip_prefix(": ")) {
            return Ok(Some(v));
        }
    }
    Ok(None)
}

/// The `args:` value of the report's header section.
pub fn recorded_args(report: &str) -> anyhow::Result<&str> {
    header_value(report, "args")?.context("the report header has no args line")
}

/// Fails unless the report's header has the line `runtime: own` or
/// `runtime: mitsume`: every other report was recorded with the deleted
/// sweet-zenz scorer.
pub fn ensure_own(report: &str) -> anyhow::Result<()> {
    match header_value(report, "runtime")? {
        Some("own" | "mitsume") => Ok(()),
        _ => anyhow::bail!("the report was recorded with the deleted sweet-zenz scorer and cannot be rerun"),
    }
}

/// Whether the report's header has the line `runtime: mitsume`.
fn is_mitsume(report: &str) -> anyhow::Result<bool> {
    Ok(header_value(report, "runtime")? == Some("mitsume"))
}

/// The options to rerun `report` (an own-runtime or Mitsume report, see
/// [`ensure_own`]) with: its recorded args (a Mitsume report: its args, no
/// `--hold` hold 3, no split the test split; otherwise: `--engine zenz`, no
/// `--activations` means `f32`; no thresholds mean 3.0 /
/// 1.39, no split the test split, no `--hold` hold 3), `data`, `assets` and `mitsume_assets` from
/// the current command line, no latency pass.
pub fn rerun_options(report: &str, current: &Options) -> anyhow::Result<Options> {
    let args = recorded_args(report)?;
    ensure_own(report)?;
    if is_mitsume(report)? {
        anyhow::ensure!(
            args.split_whitespace().next() == Some("--engine") && args.split_whitespace().nth(1) == Some("mitsume"),
            "a runtime: mitsume report whose args do not start with --engine mitsume: {args}"
        );
        let argv = ["--hold", &cli::RECORDED_HOLD.to_string(), "--typing-split", "test"]
            .into_iter()
            .map(str::to_string)
            .chain(args.split_whitespace().map(str::to_string))
            .collect::<Vec<_>>();
        return finish(argv, args, current);
    }
    let f32_before_int8 = !args.split_whitespace().any(|a| a == "--activations" || a.starts_with("--activations="));
    let recorded_thresholds = [
        // No `--engine` in a recorded args is zenz, whatever the default.
        "--engine".to_string(),
        "zenz".to_string(),
        "--threshold-nats".to_string(),
        format!("{:?}", cli::RECORDED_THRESHOLD_NATS),
        "--strong-nats".to_string(),
        format!("{:?}", cli::RECORDED_STRONG_NATS),
        "--hold".to_string(),
        cli::RECORDED_HOLD.to_string(),
        "--typing-split".to_string(),
        "test".to_string(),
    ];
    let argv = recorded_thresholds
        .into_iter()
        .chain(f32_before_int8.then(|| ["--activations".to_string(), "f32".to_string()]).into_iter().flatten())
        .chain(args.split_whitespace().map(str::to_string))
        .collect::<Vec<_>>();
    finish(argv, args, current)
}

/// Parses the rerun's `argv` (built from the recorded `args`) and takes
/// `--data`, `--assets` and `--mitsume-assets` from `current`, with no
/// latency pass.
fn finish(argv: Vec<String>, args: &str, current: &Options) -> anyhow::Result<Options> {
    let mut o = match cli::parse(argv) {
        Ok(Command::Run(o)) => o,
        Ok(Command::Help) => anyhow::bail!("the recorded args ask for help: {args}"),
        Err(e) => anyhow::bail!("the recorded args are not valid: {e}"),
    };
    o.data = current.data.clone();
    o.assets = current.assets.clone();
    o.mitsume_assets = current.mitsume_assets.clone();
    o.compare = None;
    o.latency_passes = 0;
    Ok(o)
}

/// The comparable lines of `report`.
pub fn comparable(report: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut in_header = true;
    for l in report.lines() {
        if l == "== latency ==" {
            break;
        }
        if in_header {
            if l.starts_with("== ") && l != "== header ==" {
                in_header = false;
            } else {
                continue;
            }
        }
        out.push(l);
    }
    out
}

/// The differing lines of the comparable parts (`-` old, `+` new, by line
/// position); empty when identical.
pub fn diff(old: &str, new: &str) -> Vec<String> {
    let (a, b) = (comparable(old), comparable(new));
    let mut out = Vec::new();
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(i), b.get(i));
        if x != y {
            if let Some(x) = x {
                out.push(format!("-{x}"));
            }
            if let Some(y) = y {
                out.push(format!("+{y}"));
            }
        }
    }
    out
}

/// Reads the report at `path`.
pub fn read(path: &std::path::Path) -> anyhow::Result<String> {
    std::fs::read_to_string(path).context("reading the --compare report")
}
