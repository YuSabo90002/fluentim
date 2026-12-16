//! `--default-check <previous default report> --baseline <recorded baseline>
//! --report <Mitsume report>`: the M008 check that Mitsume may be the
//! default (INTENT SC1, SC2, E1, E2, E3, N4). It reads the three files, runs
//! nothing and loads no model, so it reproduces after the previous default's
//! converter is deleted.
//!
//! The Mitsume report's wrong-commit rate (`== typing ==`) must not be
//! higher, its AJIMEE exact match (`== conversion ==`) not lower and its
//! judgment p95 (`== latency ==`) not higher than each of the previous
//! default's back-to-back report and the recorded baseline (E2); its
//! context-bearing exact match (`== slices ==`) must not be lower than the
//! previous default's (E3). Every value is the printed two-decimal number,
//! compared in integer hundredths with zero tolerance. Hold rate, keystrokes
//! until flush mean, Mozc regression accuracy and peak resident memory are
//! reported for the three files without a verdict (N4), `n/a` where a report
//! lacks the line.
//!
//! The three reports must agree in `seed:`, `subset:` and the typing split
//! (`--typing-split dev` in `args:`, absent = test). They may differ in
//! everything else: the recorded baseline (`x86_64-xsmall.txt`, M004) has no
//! `runtime:` line and another `model:`.

use anyhow::{Context, bail, ensure};

const PREVIOUS: &str = "--default-check";
const BASELINE: &str = "--baseline";
const MITSUME: &str = "--report";

/// The value of the header line `<key>: <value>` of `report` (named `name`
/// in errors).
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

/// The typing split of `report`: `dev` when its `args:` line carries
/// `--typing-split dev`, otherwise `test`.
fn typing_split(report: &str, name: &str) -> anyhow::Result<&'static str> {
    let args = header(report, name, "args")?;
    let words: Vec<&str> = args.split_whitespace().collect();
    let mut split = "test";
    for (i, w) in words.iter().enumerate() {
        let v = if *w == "--typing-split" {
            words.get(i + 1).copied()
        } else {
            w.strip_prefix("--typing-split=")
        };
        if let Some(v) = v {
            split = match v {
                "dev" => "dev",
                "test" => "test",
                _ => bail!("{name}: unknown typing split in args: {v}"),
            };
        }
    }
    Ok(split)
}

/// The rest of the first line starting with `prefix` inside the section `==
/// <section> ==` of `report`, or `None` when the section or line is absent.
fn find<'a>(report: &'a str, section: &str, prefix: &str) -> Option<&'a str> {
    let title = format!("== {section} ==");
    let mut lines = report.lines().skip_while(|l| *l != title);
    lines.next()?;
    lines.take_while(|l| !l.starts_with("== ")).find_map(|l| l.strip_prefix(prefix))
}

/// [`find`], an error naming the file when absent.
fn in_section<'a>(report: &'a str, name: &str, section: &str, prefix: &str) -> anyhow::Result<&'a str> {
    let title = format!("== {section} ==");
    ensure!(report.lines().any(|l| l == title), "{name}: no {title} section");
    find(report, section, prefix).with_context(|| format!("{name}: no line starting with {prefix:?} in {title}"))
}

/// A printed non-negative number with exactly two decimals, in hundredths.
fn hundredths(name: &str, what: &str, v: &str) -> anyhow::Result<i64> {
    let bad = || format!("{name}: not a two-decimal number in the {what} line: {v:?}");
    let (int, frac) = v.split_once('.').with_context(bad)?;
    ensure!(
        !int.is_empty() && int.len() <= 12 && frac.len() == 2 && int.bytes().chain(frac.bytes()).all(|b| b.is_ascii_digit()),
        bad()
    );
    Ok(int.parse::<i64>().with_context(bad)? * 100 + frac.parse::<i64>().with_context(bad)?)
}

/// The printed wrong-commit rate (`wrong-commit rate: <x>%` in `== typing
/// ==`).
fn wrong_commit<'a>(report: &'a str, name: &str) -> anyhow::Result<&'a str> {
    let v = in_section(report, name, "typing", "wrong-commit rate: ")?;
    v.strip_suffix('%').with_context(|| format!("{name}: no percentage in the wrong-commit rate line"))
}

/// The percentage of a `<a>/<b> (<x>%)` value.
fn ratio_pct<'a>(v: &'a str, name: &str, what: &str) -> anyhow::Result<&'a str> {
    v.split_once(" (")
        .and_then(|(_, r)| r.strip_suffix("%)"))
        .with_context(|| format!("{name}: no percentage in the {what} line"))
}

/// The printed AJIMEE exact-match percentage (`ajimee exact match: <a>/<n>
/// (<x>%)` in `== conversion ==`).
fn ajimee<'a>(report: &'a str, name: &str) -> anyhow::Result<&'a str> {
    ratio_pct(in_section(report, name, "conversion", "ajimee exact match: ")?, name, "ajimee exact match")
}

/// The printed judgment p95 (`judgment p95: <x> ms` in `== latency ==`).
fn p95<'a>(report: &'a str, name: &str) -> anyhow::Result<&'a str> {
    let v = in_section(report, name, "latency", "judgment p95: ")?;
    v.strip_suffix(" ms").with_context(|| format!("{name}: no milliseconds in the judgment p95 line"))
}

/// The context-bearing line's value `<a>/<b> (<p>%)` (`== slices ==`).
fn context<'a>(report: &'a str, name: &str) -> anyhow::Result<&'a str> {
    in_section(report, name, "slices", "context-bearing exact match: ")
}

fn yes(ok: bool) -> &'static str {
    if ok { "yes" } else { "no" }
}

/// The three values of a reported line, `n/a` for a missing one.
fn reported(out: &mut String, label: &str, values: [Option<String>; 3]) {
    let [m, p, b] = values.map(|v| v.unwrap_or_else(|| "n/a".to_string()));
    out.push_str(&format!("{label}: mitsume {m}, previous {p}, baseline {b}\n"));
}

/// The `== default check ==` text of the previous default's report
/// `previous`, the recorded baseline `baseline` and the Mitsume report
/// `mitsume`, and whether the verdict is `pass`. A file that is not a
/// fluentim-eval report, lacks a compared line or `== latency ==`, or differs
/// from the others in `seed:`, `subset:` or typing split is an error.
pub fn check(previous: &str, baseline: &str, mitsume: &str) -> anyhow::Result<(String, bool)> {
    let files = [(PREVIOUS, previous), (BASELINE, baseline), (MITSUME, mitsume)];
    for (name, text) in &files {
        ensure!(text.lines().next() == Some("== header =="), "{name}: not a fluentim-eval report");
        ensure!(text.lines().any(|l| l == "== latency =="), "{name}: no == latency == section");
    }
    for key in ["seed", "subset"] {
        let m = header(mitsume, MITSUME, key)?;
        for (name, text) in &files[..2] {
            let v = header(text, name, key)?;
            ensure!(v == m, "{MITSUME} and {name} differ in {key}: {m} vs {v}");
        }
    }
    let m_split = typing_split(mitsume, MITSUME)?;
    for (name, text) in &files[..2] {
        let v = typing_split(text, name)?;
        ensure!(v == m_split, "{MITSUME} and {name} differ in typing split: {m_split} vs {v}");
    }

    let mut out = String::from("== default check ==\n");
    let mut pass = true;
    // (label, unit, lower is better, value getter)
    type Get = for<'a> fn(&'a str, &str) -> anyhow::Result<&'a str>;
    let compared: [(&str, &str, bool, Get); 3] = [
        ("wrong-commit rate", "%", true, wrong_commit),
        ("ajimee exact match", "%", false, ajimee),
        ("judgment p95", " ms", true, p95),
    ];
    for (label, unit, lower_better, get) in compared {
        let m = get(mitsume, MITSUME)?;
        let mh = hundredths(MITSUME, label, m)?;
        for (who, name, text) in [("previous", PREVIOUS, previous), ("baseline", BASELINE, baseline)] {
            let v = get(text, name)?;
            let vh = hundredths(name, label, v)?;
            let ok = if lower_better { mh <= vh } else { mh >= vh };
            pass &= ok;
            let rule = if lower_better { "not higher" } else { "not lower" };
            out.push_str(&format!("{label}: mitsume {m}{unit} vs {who} {v}{unit}: {rule}: {}\n", yes(ok)));
        }
    }
    let mc = context(mitsume, MITSUME)?;
    let pc = context(previous, PREVIOUS)?;
    let what = "context-bearing exact match";
    let ok = hundredths(MITSUME, what, ratio_pct(mc, MITSUME, what)?)?
        >= hundredths(PREVIOUS, what, ratio_pct(pc, PREVIOUS, what)?)?;
    pass &= ok;
    out.push_str(&format!("{what}: mitsume {mc} vs previous {pc}: not lower: {}\n", yes(ok)));

    let each = |f: &dyn Fn(&str) -> Option<String>| [f(mitsume), f(previous), f(baseline)];
    reported(&mut out, "hold rate", each(&|r| find(r, "typing", "hold rate: ").map(str::to_string)));
    reported(
        &mut out,
        "keystrokes until flush mean",
        each(&|r| {
            find(r, "typing", "keystrokes until flush: mean ")
                .map(|v| v.split_once(',').map_or(v, |(a, _)| a).to_string())
        }),
    );
    reported(
        &mut out,
        "mozc regression accuracy",
        each(&|r| find(r, "conversion", "mozc regression accuracy: ").map(str::to_string)),
    );
    reported(
        &mut out,
        "peak resident memory",
        each(&|r| find(r, "latency", "peak resident memory: ").map(str::to_string)),
    );
    out.push_str(if pass { "verdict: pass\n" } else { "verdict: fail\n" });
    Ok((out, pass))
}

/// Reads the three files and checks them ([`check`]).
pub fn run(previous: &std::path::Path, baseline: &std::path::Path, mitsume: &std::path::Path) -> anyhow::Result<(String, bool)> {
    let read = |p: &std::path::Path| std::fs::read_to_string(p).with_context(|| format!("cannot read {}", p.display()));
    check(&read(previous)?, &read(baseline)?, &read(mitsume)?)
}
