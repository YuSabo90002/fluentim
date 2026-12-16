//! `--composer-check <previous report> --latency-old <old composer report>
//! --report <own composer report>`: the M007 check of the own composer build
//! (INTENT SC2, E6, E7, N4). It reads the three files, runs nothing and
//! loads no model.
//!
//! The non-latency sections ([`compare::comparable`]) of the own report are
//! compared with the previous default's report and every differing line is
//! printed ([`compare::diff`]); the old composer report's non-latency
//! sections must be identical to the previous default's. Wrong-commit rate
//! may be at most 0.10 percentage points above the previous default's (E6),
//! AJIMEE exact match not lower (zero tolerance), and judgment p95 of the
//! own report at most 5 % above the old composer report's, measured back to
//! back (E7). Every value is the printed two-decimal number, compared in
//! integer hundredths.

use anyhow::{Context, bail, ensure};

use crate::compare;

/// The wrong-commit limit: +0.10 percentage points, in hundredths.
pub const WRONG_COMMIT_LIMIT: i64 = 10;
/// The judgment p95 limit: +5.00 %, in hundredths of a percent.
pub const P95_LIMIT: i64 = 500;

/// The header keys the three reports must share.
const SAME_HEADER: [&str; 4] = ["machine", "seed", "subset", "args"];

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

/// The rest of the first line starting with `prefix` inside the section `==
/// <section> ==` of `report`.
fn in_section<'a>(report: &'a str, name: &str, section: &str, prefix: &str) -> anyhow::Result<&'a str> {
    let title = format!("== {section} ==");
    let mut lines = report.lines().skip_while(|l| *l != title);
    ensure!(lines.next().is_some(), "{name}: no {title} section");
    lines
        .take_while(|l| !l.starts_with("== "))
        .find_map(|l| l.strip_prefix(prefix))
        .with_context(|| format!("{name}: no line starting with {prefix:?} in {title}"))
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

/// `+d.dd` or `-d.dd` for a signed value in hundredths.
fn signed(h: i64) -> String {
    let sign = if h < 0 { '-' } else { '+' };
    let a = h.abs();
    format!("{sign}{}.{:02}", a / 100, a % 100)
}

/// The printed wrong-commit rate (`wrong-commit rate: <x>%` in `== typing
/// ==`).
fn wrong_commit<'a>(report: &'a str, name: &str) -> anyhow::Result<&'a str> {
    let v = in_section(report, name, "typing", "wrong-commit rate: ")?;
    v.strip_suffix('%').with_context(|| format!("{name}: no percentage in the wrong-commit rate line"))
}

/// The printed AJIMEE exact-match percentage (`ajimee exact match: <a>/<n>
/// (<x>%)` in `== conversion ==`).
fn ajimee<'a>(report: &'a str, name: &str) -> anyhow::Result<&'a str> {
    let v = in_section(report, name, "conversion", "ajimee exact match: ")?;
    v.split_once('(')
        .and_then(|(_, r)| r.strip_suffix("%)"))
        .with_context(|| format!("{name}: no percentage in the ajimee exact match line"))
}

/// The printed judgment p95 (`judgment p95: <x> ms` in `== latency ==`).
fn p95<'a>(report: &'a str, name: &str) -> anyhow::Result<&'a str> {
    let v = in_section(report, name, "latency", "judgment p95: ")?;
    v.strip_suffix(" ms").with_context(|| format!("{name}: no milliseconds in the judgment p95 line"))
}

/// The `non-latency sections` line of `diff` with `label`, followed by the
/// differing lines when `listed`.
fn sections_lines(out: &mut String, label: &str, diff: &[String], listed: bool) {
    if diff.is_empty() {
        out.push_str(&format!("{label}: identical\n"));
        return;
    }
    out.push_str(&format!("{label}: {} differing lines\n", diff.len()));
    if listed {
        for l in diff {
            out.push_str(l);
            out.push('\n');
        }
    }
}

/// The `== composer check ==` text of the previous default's report
/// `previous`, the old composer report `old` and the own composer report
/// `own`, and whether the verdict is `pass`. A report that is not a
/// fluentim-eval report, lacks a needed line or (old and own) `== latency
/// ==`, or whose `machine:`, `seed:`, `subset:` or `args:` differs from the
/// others is an error.
pub fn check(previous: &str, old: &str, own: &str) -> anyhow::Result<(String, bool)> {
    let files = [("--composer-check", previous), ("--latency-old", old), ("--report", own)];
    for (name, text) in &files {
        ensure!(text.lines().next() == Some("== header =="), "{name}: not a fluentim-eval report");
    }
    for key in SAME_HEADER {
        let p = header(previous, "--composer-check", key)?;
        for (name, text) in &files[1..] {
            let v = header(text, name, key)?;
            ensure!(v == p, "--composer-check and {name} differ in {key}: {p} vs {v}");
        }
    }
    let own_wc = wrong_commit(own, "--report")?;
    let prev_wc = wrong_commit(previous, "--composer-check")?;
    let own_aj = ajimee(own, "--report")?;
    let prev_aj = ajimee(previous, "--composer-check")?;
    let own_p95 = p95(own, "--report")?;
    let old_p95 = p95(old, "--latency-old")?;
    let wc_d = hundredths("--report", "wrong-commit rate", own_wc)? - hundredths("--composer-check", "wrong-commit rate", prev_wc)?;
    let aj_ok = hundredths("--report", "ajimee exact match", own_aj)? >= hundredths("--composer-check", "ajimee exact match", prev_aj)?;
    let (a, b) = (hundredths("--report", "judgment p95", own_p95)?, hundredths("--latency-old", "judgment p95", old_p95)?);
    ensure!(b > 0, "--latency-old: the judgment p95 is 0 ms");
    // (own / old - 1) * 100 in hundredths of a percent, rounded toward +inf.
    let num = (a - b) * 10_000;
    let p = num.div_euclid(b) + i64::from(num.rem_euclid(b) != 0);

    let own_diff = compare::diff(previous, own);
    let old_diff = compare::diff(previous, old);
    let wc_ok = wc_d <= WRONG_COMMIT_LIMIT;
    let p_ok = p <= P95_LIMIT;
    let pass = old_diff.is_empty() && wc_ok && aj_ok && p_ok;
    let word = |ok: bool| if ok { "ok" } else { "over" };

    let mut out = String::from("== composer check ==\n");
    sections_lines(&mut out, "non-latency sections", &own_diff, true);
    sections_lines(&mut out, "old composer non-latency sections", &old_diff, false);
    out.push_str(&format!(
        "wrong-commit rate: own {own_wc}% vs previous {prev_wc}%: {} pt (limit +0.10): {}\n",
        signed(wc_d),
        word(wc_ok)
    ));
    out.push_str(&format!(
        "ajimee exact match: own {own_aj}% vs previous {prev_aj}%: not lower: {}\n",
        if aj_ok { "yes" } else { "no" }
    ));
    out.push_str(&format!(
        "judgment p95: own {own_p95} ms vs old {old_p95} ms: {}% (limit +5.00%): {}\n",
        signed(p),
        word(p_ok)
    ));
    out.push_str(if pass { "verdict: pass\n" } else { "verdict: fail\n" });
    Ok((out, pass))
}

/// Reads the three files and checks them ([`check`]).
pub fn run(previous: &std::path::Path, old: &std::path::Path, own: &std::path::Path) -> anyhow::Result<(String, bool)> {
    let read = |p: &std::path::Path| std::fs::read_to_string(p).with_context(|| format!("cannot read {}", p.display()));
    check(&read(previous)?, &read(old)?, &read(own)?)
}
