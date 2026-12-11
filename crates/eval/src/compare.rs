//! `--compare <file>`: rerun with the options recorded in a report's header
//! and compare the comparable parts.
//!
//! The comparable part of a report is every line after the header section up
//! to the `== latency ==` line (or the end).

use anyhow::Context;

use crate::cli::{self, Command, Options};

/// The `args:` value of the report's header section.
pub fn recorded_args(report: &str) -> anyhow::Result<&str> {
    let mut lines = report.lines();
    anyhow::ensure!(lines.next() == Some("== header =="), "the file is not a fluentim-eval report");
    for l in lines {
        if l.starts_with("== ") {
            break;
        }
        if let Some(v) = l.strip_prefix("args: ") {
            return Ok(v);
        }
    }
    anyhow::bail!("the report header has no args line")
}

/// The options to rerun `report` with: its recorded args, `data` and
/// `assets` from the current command line, no latency pass.
pub fn rerun_options(report: &str, current: &Options) -> anyhow::Result<Options> {
    let args = recorded_args(report)?;
    let mut o = match cli::parse(args.split_whitespace().map(str::to_string)) {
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
