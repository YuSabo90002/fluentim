//! `--compare <file>`: rerun with the options recorded in a report's header
//! and compare the comparable parts.
//!
//! The comparable part of a report is every line after the header section up
//! to the `== latency ==` line (or the end). Only Mitsume reports (header line
//! `runtime: mitsume`, made with `--engine mitsume`) can be rerun.
//!
//! The zenz path (the earlier dictionary's candidates scored by zenz on the
//! own runtime, `--engine zenz`) was removed in M008 T011: an own-runtime report (header
//! line `runtime: own`; its `args:` has no `--engine`, as every report made
//! before M008 T010, or `--engine zenz`) is a read-only record of M004–M008
//! and is refused with one error line ([`ZENZ_REMOVED`]). A report without a
//! `runtime: own|mitsume` line (every M004 report and the other records of
//! the upstream zenz scorer) was recorded with the deleted upstream zenz
//! scorer and is refused too.
//!
//! A Mitsume report reruns with its recorded args, which name every option
//! it uses, and `--mitsume-assets` from the current command line; no
//! `--hold` means hold 3, no `--typing-split` the test split and no
//! `--judgment` the margin judgment ([`cli::RECORDED_JUDGMENT`]). A Mitsume
//! report whose `args:` has `--adapter ime` was judged by the IME's Mitsume
//! judge (`fluentim_mitsume::ImeJudge`) and reruns with it; an `args:`
//! without `--adapter` means the M006 adapter (`MitsumeJudge`), so every
//! report made before M008 T006 reruns as it was made (`--engine mitsume`
//! without `--adapter` still parses as the M006 adapter; only a command line
//! with no `--engine` at all defaults to `--adapter ime`). A report made with
//! `--curves`, `--slices` or `--ablation` has them last in its `args:` and
//! reruns with them, so its `== curves ==`, `== slices ==` and `== ablation
//! ==` sections are compared too.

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

/// The error of `--compare` on a zenz report (`runtime: own`).
pub const ZENZ_REMOVED: &str =
    "the zenz path was removed in M008: this zenz report is a read-only record and cannot be rerun";

/// Fails unless the report's header has the line `runtime: own` or
/// `runtime: mitsume`: every other report was recorded with the deleted
/// upstream zenz scorer.
pub fn ensure_own(report: &str) -> anyhow::Result<()> {
    match header_value(report, "runtime")? {
        Some("own" | "mitsume") => Ok(()),
        _ => anyhow::bail!(
            "the report was recorded with the deleted upstream zenz scorer and cannot be rerun; the zenz path was removed in M008 and the report is a read-only record"
        ),
    }
}

/// Whether the report's header has the line `runtime: mitsume`.
fn is_mitsume(report: &str) -> anyhow::Result<bool> {
    Ok(header_value(report, "runtime")? == Some("mitsume"))
}

/// The options to rerun `report` (a Mitsume report): its recorded args (no
/// `--hold` hold 3, no split the test split, no `--judgment` the margin
/// judgment), `data` and `mitsume_assets`
/// from the current command line, no latency pass. A zenz report
/// (`runtime: own`) fails with [`ZENZ_REMOVED`]; any other report fails as
/// in [`ensure_own`].
pub fn rerun_options(report: &str, current: &Options) -> anyhow::Result<Options> {
    let args = recorded_args(report)?;
    ensure_own(report)?;
    anyhow::ensure!(is_mitsume(report)?, "{ZENZ_REMOVED}");
    anyhow::ensure!(
        args.split_whitespace().next() == Some("--engine") && args.split_whitespace().nth(1) == Some("mitsume"),
        "a runtime: mitsume report whose args do not start with --engine mitsume: {args}"
    );
    let argv = [
        "--hold",
        &cli::RECORDED_HOLD.to_string(),
        "--typing-split",
        "test",
        "--judgment",
        cli::judgment_label(cli::RECORDED_JUDGMENT),
    ]
        .into_iter()
        .map(str::to_string)
        .chain(args.split_whitespace().map(str::to_string))
        .collect::<Vec<_>>();
    finish(argv, args, current)
}

/// Parses the rerun's `argv` (built from the recorded `args`) and takes
/// `--data` and `--mitsume-assets` from `current`, with no latency pass.
fn finish(argv: Vec<String>, args: &str, current: &Options) -> anyhow::Result<Options> {
    let mut o = match cli::parse(argv) {
        Ok(Command::Run(o)) => o,
        Ok(Command::Help) => anyhow::bail!("the recorded args ask for help: {args}"),
        Err(e) => anyhow::bail!("the recorded args are not valid: {e}"),
    };
    o.data = current.data.clone();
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
