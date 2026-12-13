//! `--against <quality baseline> --latency-against <latency baseline>
//! --report <report>`: compares the printed lines of three reports. It runs
//! nothing and loads no model.
//!
//! Quality (wrong-commit rate, hold rate, keystrokes until flush mean, AJIMEE
//! exact match) comes from the quality baseline, judgment p95 from the latency
//! baseline. Equal counts as not higher / not lower. The verdict is
//! `not worse` when every line says `yes`, else `worse`.

use anyhow::{Context, bail, ensure};

/// One compared quantity: its label, the report's and the baseline's value as
/// printed, and whether the report is not worse.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub ok: bool,
}

/// The value of the first line of `report` starting with `prefix`, up to
/// `end` (or the line's end).
fn printed<'a>(report: &'a str, name: &str, prefix: &str, end: &str) -> anyhow::Result<&'a str> {
    let line = report
        .lines()
        .find_map(|l| l.strip_prefix(prefix))
        .with_context(|| format!("{name}: no line starting with {prefix:?}"))?;
    let v = match line.find(end) {
        Some(i) if !end.is_empty() => &line[..i],
        _ => line,
    };
    ensure!(v.parse::<f64>().is_ok(), "{name}: not a number after {prefix:?}: {v:?}");
    Ok(v)
}

fn header<'a>(report: &'a str, name: &str, key: &str) -> anyhow::Result<&'a str> {
    let mut lines = report.lines();
    ensure!(lines.next() == Some("== header =="), "{name}: not a fluentim-eval report");
    for l in lines {
        if l.starts_with("== ") {
            break;
        }
        if let Some(v) = l.strip_prefix(key).and_then(|r| r.strip_prefix(": ")) {
            return Ok(v);
        }
    }
    bail!("{name}: the header has no {key} line")
}

/// The AJIMEE exact-match percentage: `ajimee exact match: <a>/<n> (<x>%)`.
fn ajimee<'a>(report: &'a str, name: &str) -> anyhow::Result<&'a str> {
    let line = report
        .lines()
        .find_map(|l| l.strip_prefix("ajimee exact match: "))
        .with_context(|| format!("{name}: no ajimee exact match line"))?;
    let v = line
        .split_once('(')
        .and_then(|(_, r)| r.strip_suffix("%)"))
        .with_context(|| format!("{name}: no percentage in the ajimee exact match line"))?;
    ensure!(v.parse::<f64>().is_ok(), "{name}: not a number in the ajimee exact match line: {v:?}");
    Ok(v)
}

fn num(s: &str) -> f64 {
    s.parse().expect("checked when read")
}

fn line(label: &str, unit: &str, report: &str, base: &str, higher_is_worse: bool) -> Line {
    let (r, b) = (num(report), num(base));
    let ok = if higher_is_worse { r <= b } else { r >= b };
    let word = if higher_is_worse { "not higher" } else { "not lower" };
    Line { text: format!("{label}: {report}{unit} vs {base}{unit}: {word}: {}", if ok { "yes" } else { "no" }), ok }
}

/// The compared lines of `report` against the quality baseline `quality` and
/// the latency baseline `latency`. A missing line, or reports of different
/// model or subset, is an error.
pub fn compare(quality: &str, latency: &str, report: &str) -> anyhow::Result<Vec<Line>> {
    let files = [("--against", quality), ("--latency-against", latency), ("--report", report)];
    for key in ["model", "subset"] {
        let r = header(report, "--report", key)?;
        for (name, text) in &files[..2] {
            let v = header(text, name, key)?;
            ensure!(v == r, "{name} and --report differ in {key}: {v} vs {r}");
        }
    }
    let wc = "wrong-commit rate: ";
    let hr = "hold rate: ";
    let ku = "keystrokes until flush: mean ";
    let p95 = "judgment p95: ";
    Ok(vec![
        line("wrong-commit rate", "%", printed(report, "--report", wc, "%")?, printed(quality, "--against", wc, "%")?, true),
        line("hold rate", "%", printed(report, "--report", hr, "%")?, printed(quality, "--against", hr, "%")?, true),
        line(
            "keystrokes until flush mean",
            "",
            printed(report, "--report", ku, ",")?,
            printed(quality, "--against", ku, ",")?,
            true,
        ),
        line("ajimee exact match", "%", ajimee(report, "--report")?, ajimee(quality, "--against")?, false),
        line(
            "judgment p95",
            " ms",
            printed(report, "--report", p95, " ms")?,
            printed(latency, "--latency-against", p95, " ms")?,
            true,
        ),
    ])
}

/// The printed `== against ==` text of `lines` and whether the verdict is
/// `not worse`.
pub fn render(lines: &[Line]) -> (String, bool) {
    let ok = lines.iter().all(|l| l.ok);
    let mut s = String::from("== against ==\n");
    for l in lines {
        s.push_str(&l.text);
        s.push('\n');
    }
    s.push_str(if ok { "verdict: not worse\n" } else { "verdict: worse\n" });
    (s, ok)
}

/// Reads the three files and compares them.
pub fn run(quality: &std::path::Path, latency: &std::path::Path, report: &std::path::Path) -> anyhow::Result<(String, bool)> {
    let read = |p: &std::path::Path| std::fs::read_to_string(p).with_context(|| format!("cannot read {}", p.display()));
    let lines = compare(&read(quality)?, &read(latency)?, &read(report)?)?;
    Ok(render(&lines))
}
