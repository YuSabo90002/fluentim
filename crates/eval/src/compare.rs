//! `--compare <file>`: rerun with the options recorded in a report's header
//! and compare the comparable parts.
//!
//! The comparable part of a report is every line after the header section up
//! to the `== latency ==` line (or the end). The rerun uses the scorer the
//! header's `runtime:` line names; a header without one (every M004 report)
//! means sweet-zenz. An own-runtime report whose `args:` has no
//! `--activations` (every own report made before int8 activations) reruns with
//! `--activations f32`. A report whose `args:` has no `--threshold-nats` /
//! `--strong-nats` reruns at 3.0 / 1.39, and one without `--typing-split` on
//! the UD GSD test split, whatever the current defaults (every report made
//! before T004 and the sweet-zenz baselines).

use anyhow::Context;
use fluentim_rule::ScorerKind;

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

/// The scorer the report's `runtime:` header line names; sweet-zenz when the
/// header has no `runtime:` line.
pub fn recorded_runtime(report: &str) -> anyhow::Result<ScorerKind> {
    match header_value(report, "runtime")? {
        None => Ok(ScorerKind::SweetZenz),
        Some(v) => ScorerKind::parse(v).with_context(|| format!("the report header names an unknown runtime: {v}")),
    }
}

/// The options to rerun `report` with: its recorded runtime and args (an own
/// report without `--activations` means `f32`; no thresholds mean 3.0 /
/// 1.39, no split the test split), `data` and `assets` from the
/// current command line, no latency pass.
pub fn rerun_options(report: &str, current: &Options) -> anyhow::Result<Options> {
    let args = recorded_args(report)?;
    let runtime = recorded_runtime(report)?;
    let f32_before_int8 = runtime == ScorerKind::Own
        && !args.split_whitespace().any(|a| a == "--activations" || a.starts_with("--activations="));
    let recorded_thresholds = [
        "--threshold-nats".to_string(),
        format!("{:?}", cli::RECORDED_THRESHOLD_NATS),
        "--strong-nats".to_string(),
        format!("{:?}", cli::RECORDED_STRONG_NATS),
        "--typing-split".to_string(),
        "test".to_string(),
    ];
    let argv = ["--runtime".to_string(), runtime.key().to_string()]
        .into_iter()
        .chain(recorded_thresholds)
        .chain(f32_before_int8.then(|| ["--activations".to_string(), "f32".to_string()]).into_iter().flatten())
        .chain(args.split_whitespace().map(str::to_string));
    let mut o = match cli::parse(argv) {
        Ok(Command::Run(o)) => o,
        Ok(Command::Help) => anyhow::bail!("the recorded args ask for help: {args}"),
        Err(e) => anyhow::bail!("the recorded args are not valid: {e}"),
    };
    o.data = current.data.clone();
    o.assets = current.assets.clone();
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
