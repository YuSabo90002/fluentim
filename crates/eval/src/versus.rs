//! `--versus <zenz report> --report <mitsume report>`: compares the printed
//! lines of a zenz report and a Mitsume report of the same subset, seed and
//! typing split, metric by metric (INTENT SC2, E4). It runs nothing and
//! loads no model.
//!
//! "Not worse" uses zero tolerance on the values as printed (E4): `>=` for
//! the AJIMEE and Mozc percentages, `<=` for the rest. Equal counts as not
//! worse. The verdict is informational: it switches nothing.

use anyhow::{Context, bail, ensure};

/// How a metric's value is found in a report.
#[derive(Clone, Copy, Debug)]
enum Find {
    /// The percentage in `<prefix><a>/<n> (<x>%)`.
    Ratio(&'static str),
    /// The number after the prefix, up to the end marker.
    Number(&'static str, &'static str),
    /// Like `Number`, but only inside the `== latency ==` section.
    Latency(&'static str, &'static str),
}

/// One metric: its printed name, unit, where it is found, and whether a
/// higher value is worse.
struct Metric {
    name: &'static str,
    unit: &'static str,
    find: Find,
    higher_is_worse: bool,
}

const METRICS: [Metric; 10] = [
    Metric { name: "ajimee exact match", unit: "%", find: Find::Ratio("ajimee exact match: "), higher_is_worse: false },
    Metric { name: "mozc oss accuracy", unit: "%", find: Find::Ratio("mozc oss accuracy: "), higher_is_worse: false },
    Metric {
        name: "mozc regression accuracy",
        unit: "%",
        find: Find::Ratio("mozc regression accuracy: "),
        higher_is_worse: false,
    },
    Metric { name: "mozc accuracy", unit: "%", find: Find::Ratio("mozc accuracy: "), higher_is_worse: false },
    Metric { name: "wrong-commit rate", unit: "%", find: Find::Number("wrong-commit rate: ", "%"), higher_is_worse: true },
    Metric { name: "hold rate", unit: "%", find: Find::Number("hold rate: ", "%"), higher_is_worse: true },
    Metric {
        name: "keystrokes until flush mean",
        unit: "",
        find: Find::Number("keystrokes until flush: mean ", ","),
        higher_is_worse: true,
    },
    Metric { name: "judgment p50", unit: " ms", find: Find::Latency("judgment p50: ", " ms"), higher_is_worse: true },
    Metric { name: "judgment p95", unit: " ms", find: Find::Latency("judgment p95: ", " ms"), higher_is_worse: true },
    Metric {
        name: "peak resident memory",
        unit: " MiB",
        find: Find::Latency("peak resident memory: ", " MiB"),
        higher_is_worse: true,
    },
];

/// One compared metric as printed, and whether Mitsume is not worse.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub ok: bool,
}

/// The value of a header line `<key>: <value>`.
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

/// The lines of the `== latency ==` section.
fn latency_section<'a>(report: &'a str, name: &str) -> anyhow::Result<Vec<&'a str>> {
    let mut lines = report.lines().skip_while(|l| *l != "== latency ==");
    ensure!(lines.next().is_some(), "{name}: no == latency == section");
    Ok(lines.take_while(|l| !l.starts_with("== ")).collect())
}

/// The typing split from `corpus: ud-gsd <split>, lines: <n>`.
fn split<'a>(report: &'a str, name: &str) -> anyhow::Result<&'a str> {
    report
        .lines()
        .find_map(|l| l.strip_prefix("corpus: ud-gsd "))
        .and_then(|r| r.split_once(','))
        .map(|(s, _)| s)
        .with_context(|| format!("{name}: no corpus: ud-gsd line"))
}

fn checked<'a>(name: &str, metric: &str, v: &'a str) -> anyhow::Result<&'a str> {
    ensure!(v.parse::<f64>().is_ok_and(f64::is_finite), "{name}: not a number in the {metric} line: {v:?}");
    Ok(v)
}

/// The printed value of `m` in `report`.
fn value<'a>(report: &'a str, name: &str, m: &Metric) -> anyhow::Result<&'a str> {
    let missing = || format!("{name}: no {} line", m.name);
    match m.find {
        Find::Ratio(prefix) => {
            let line = report.lines().find_map(|l| l.strip_prefix(prefix)).with_context(missing)?;
            let v = line.split_once(" (").and_then(|(_, r)| r.strip_suffix("%)")).with_context(missing)?;
            checked(name, m.name, v)
        }
        Find::Number(prefix, end) => {
            let line = report.lines().find_map(|l| l.strip_prefix(prefix)).with_context(missing)?;
            let v = line.split_once(end).map(|(v, _)| v).with_context(missing)?;
            checked(name, m.name, v)
        }
        Find::Latency(prefix, end) => {
            let line =
                latency_section(report, name)?.into_iter().find_map(|l| l.strip_prefix(prefix)).with_context(missing)?;
            let v = line.strip_suffix(end).with_context(missing)?;
            checked(name, m.name, v)
        }
    }
}

/// The compared lines of the Mitsume report `mitsume` against the zenz
/// report `zenz`. A missing line, a report of the wrong runtime, or reports
/// of differing subset, seed or typing split is an error.
pub fn compare(zenz: &str, mitsume: &str) -> anyhow::Result<Vec<Line>> {
    let (zn, mn) = ("--versus", "--report");
    let rz = header(zenz, zn, "runtime")?;
    ensure!(rz == "own", "{zn}: expected runtime: own (zenz), got {rz}");
    let rm = header(mitsume, mn, "runtime")?;
    ensure!(rm == "mitsume", "{mn}: expected runtime: mitsume, got {rm}");
    for key in ["subset", "seed"] {
        let (a, b) = (header(zenz, zn, key)?, header(mitsume, mn, key)?);
        ensure!(a == b, "{zn} and {mn} differ in {key}: {a} vs {b}");
    }
    let (a, b) = (split(zenz, zn)?, split(mitsume, mn)?);
    ensure!(a == b, "{zn} and {mn} differ in the typing split: {a} vs {b}");
    latency_section(zenz, zn)?;
    latency_section(mitsume, mn)?;
    METRICS
        .iter()
        .map(|m| {
            let (w, v) = (value(zenz, zn, m)?, value(mitsume, mn, m)?);
            let (x, y): (f64, f64) = (v.parse().expect("checked"), w.parse().expect("checked"));
            let ok = if m.higher_is_worse { x <= y } else { x >= y };
            let u = m.unit;
            let verdict = if ok { "yes" } else { "no" };
            Ok(Line { text: format!("{}: mitsume {v}{u} vs zenz {w}{u}: not worse: {verdict}", m.name), ok })
        })
        .collect()
}

/// The printed `== versus ==` text: the metric lines, the overall line and
/// the source line naming both reports' `args:`.
pub fn render(zenz: &str, mitsume: &str, lines: &[Line]) -> anyhow::Result<String> {
    let all = lines.iter().all(|l| l.ok);
    let mut s = String::from("== versus ==\n");
    for l in lines {
        s.push_str(&l.text);
        s.push('\n');
    }
    s.push_str(&format!("mitsume-v1-nano not worse on every metric: {}\n", if all { "yes" } else { "no" }));
    s.push_str(&format!(
        "source: measured by fluentim-eval ({}) vs ({})\n",
        header(zenz, "--versus", "args")?,
        header(mitsume, "--report", "args")?
    ));
    Ok(s)
}

/// Compares the two report texts and renders the result.
pub fn versus(zenz: &str, mitsume: &str) -> anyhow::Result<String> {
    let lines = compare(zenz, mitsume)?;
    render(zenz, mitsume, &lines)
}

/// Reads the two files and compares them.
pub fn run(zenz: &std::path::Path, mitsume: &std::path::Path) -> anyhow::Result<String> {
    let read = |p: &std::path::Path| std::fs::read_to_string(p).with_context(|| format!("cannot read {}", p.display()));
    versus(&read(zenz)?, &read(mitsume)?)
}
