//! Conversion accuracy on AJIMEE-Bench and the Mozc quality_regression_test
//! TSVs, judged directly with the IME's request shape.
//!
//! Each item is one judgment of its whole reading, shaped as the IME's
//! `JudgeTicket::request()` would shape it: the left context is the last
//! [`LEFT_CONTEXT_CHARS`] characters of the item's context (empty for Mozc),
//! nothing fixed, `right_context` from the settings, `detect: false` and
//! `cut: Some(reading.len())`, through `judge_spelled` with no spellings. The
//! conversion output is the concatenation of the response's segment surfaces.
//!
//! Items whose reading the keystroke generator cannot type (or whose keys do
//! not compose back to the reading) are excluded and counted.
//!
//! - AJIMEE *exact match*: the output equals one of the item's `expected`.
//! - AJIMEE *MinCER*: the minimum over `expected` of the character edit
//!   distance between output and expected ÷ the expected length in
//!   characters, averaged over the judged items, as a percentage.
//! - Mozc: `Conversion Expected` passes when the output equals `value`,
//!   `Conversion Match` when the regular expression `value` matches the whole
//!   output, `Conversion Not Match` when it does not. Rows with any other
//!   command are excluded and counted.

use std::collections::BTreeMap;

use anyhow::Context;
use fluentim_rule::{Judge, Request};

use crate::corpus::ajimee::AjimeeItem;
use crate::corpus::mozc::{self, MozcRow};
use crate::corpus::{self, TypedLine};
use crate::keys;
use crate::report::{self, Section};

/// Longest left context, in characters (as `InputMachine` keeps it).
pub const LEFT_CONTEXT_CHARS: usize = 200;

/// The one-line caveat printed next to the AJIMEE numbers.
pub const AJIMEE_CAVEAT: &str = "ajimee caveat: AJIMEE-Bench and the zenz training data both draw on Wikipedia, so these numbers are for comparison between runs, not absolute accuracy";

/// [`AJIMEE_CAVEAT`] for a `--engine mitsume` run: Mitsume's training data,
/// not zenz's.
pub const AJIMEE_CAVEAT_MITSUME: &str = "ajimee caveat: Mitsume's author reports removing AJIMEE-Bench items from its training data by 12-character match, but that data includes Wikipedia, which AJIMEE-Bench also draws on, so these numbers are for comparison between runs, not absolute accuracy";

/// The three Mozc commands judged, in report order.
pub const MOZC_COMMANDS: [&str; 3] = ["Conversion Expected", "Conversion Match", "Conversion Not Match"];

/// The last [`LEFT_CONTEXT_CHARS`] characters of `context`.
pub fn left_context(context: &str) -> &str {
    let n = context.chars().count();
    let skip = n.saturating_sub(LEFT_CONTEXT_CHARS);
    match context.char_indices().nth(skip) {
        Some((at, _)) => &context[at..],
        None => "",
    }
}

/// Whether the generator can type `reading` and its keys compose back to it.
pub fn typable(reading: &str) -> bool {
    if reading.is_empty() {
        return false;
    }
    let pieces = vec![(reading.to_string(), reading.to_string())];
    corpus::build_line("", &pieces).as_ref().is_ok_and(TypedLine::round_trips)
}

/// Converts `reading` with one judgment in the IME's request shape and
/// returns the concatenated segment surfaces.
pub fn convert(judge: &mut dyn Judge, context: &str, reading: &str, right_context: usize) -> anyhow::Result<String> {
    let req = Request {
        left_context: left_context(context),
        reading,
        fixed: &[],
        right_context,
        detect: false,
        cut: Some(reading.len()),
    };
    let resp = judge.judge_spelled(&req, &[])?;
    Ok(resp.segments.iter().map(|s| s.surface.as_str()).collect())
}

/// Character edit distance (Levenshtein over `char`s).
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let sub = prev[j] + usize::from(ca != cb);
            cur[j + 1] = sub.min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

/// Character error rate of `output` against one `expected`: edit distance ÷
/// expected length (an empty expected counts 0 when the output is empty
/// too, else 1).
pub fn cer(output: &str, expected: &str) -> f64 {
    let len = expected.chars().count();
    let d = edit_distance(output, expected);
    if len == 0 {
        return if d == 0 { 0.0 } else { 1.0 };
    }
    d as f64 / len as f64
}

/// The minimum CER of `output` over `expected` (1 when `expected` is empty).
pub fn min_cer(output: &str, expected: &[String]) -> f64 {
    expected.iter().map(|e| cer(output, e)).fold(None, |m: Option<f64>, c| Some(m.map_or(c, |m| m.min(c)))).unwrap_or(1.0)
}

/// Whether `output` equals one of `expected`.
pub fn exact_match(output: &str, expected: &[String]) -> bool {
    expected.iter().any(|e| e == output)
}

/// The verdict of a Mozc row on `output`: `Some(pass)` for the three judged
/// commands, `None` for any other command. A `Match`/`Not Match` value that
/// is not a valid regular expression is an error.
pub fn mozc_verdict(command: &str, value: &str, output: &str) -> anyhow::Result<Option<bool>> {
    Ok(match command {
        "Conversion Expected" => Some(output == value),
        "Conversion Match" => Some(whole_match(value, output)?),
        "Conversion Not Match" => Some(!whole_match(value, output)?),
        _ => None,
    })
}

fn whole_match(pattern: &str, output: &str) -> anyhow::Result<bool> {
    let re = regex::Regex::new(&format!("^(?:{pattern})$")).with_context(|| format!("Mozc regex {pattern}"))?;
    Ok(re.is_match(output))
}

/// The percentage `x` (a fraction) with two decimals.
pub fn pct_f(x: f64) -> String {
    format!("{:.2}", x * 100.0)
}

/// AJIMEE results of a run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AjimeeTotals {
    pub items: u64,
    pub untypable: u64,
    pub judged: u64,
    pub exact: u64,
    /// Sum of the judged items' MinCER, in item order.
    pub cer_sum: f64,
}

/// Judges every typable item in order.
pub fn judge_ajimee(judge: &mut dyn Judge, right_context: usize, items: &[AjimeeItem]) -> anyhow::Result<AjimeeTotals> {
    Ok(judge_ajimee_items(judge, right_context, items)?.0)
}

/// [`judge_ajimee`] and the per-item verdicts, in item order: `None` for an
/// untypable item, else `Some(exact match)` (the judgment counted in
/// `ajimee exact match`).
pub fn judge_ajimee_items(
    judge: &mut dyn Judge,
    right_context: usize,
    items: &[AjimeeItem],
) -> anyhow::Result<(AjimeeTotals, Vec<Option<bool>>)> {
    let mut t = AjimeeTotals { items: items.len() as u64, ..AjimeeTotals::default() };
    let mut verdicts = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        eprint!("\rfluentim-eval: AJIMEE item {}/{}", i + 1, items.len());
        if !typable(&item.reading) {
            t.untypable += 1;
            verdicts.push(None);
            continue;
        }
        let out = convert(judge, &item.context, &item.reading, right_context)
            .with_context(|| format!("AJIMEE item {}", item.index))?;
        t.judged += 1;
        let exact = exact_match(&out, &item.expected);
        if exact {
            t.exact += 1;
        }
        verdicts.push(Some(exact));
        t.cer_sum += min_cer(&out, &item.expected);
    }
    if !items.is_empty() {
        eprintln!();
    }
    Ok((t, verdicts))
}

/// Mozc results of a run: per (file, command) passes and judged rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MozcTotals {
    pub rows: u64,
    pub untypable: u64,
    /// Rows with a command other than the three, by command.
    pub other: BTreeMap<String, u64>,
    /// (file, command) → (passed, judged).
    pub judged: BTreeMap<(String, String), (u64, u64)>,
}

/// Judges every row in order (the command is checked first, then the
/// reading).
pub fn judge_mozc(judge: &mut dyn Judge, right_context: usize, rows: &[MozcRow]) -> anyhow::Result<MozcTotals> {
    Ok(judge_mozc_rows(judge, right_context, rows)?.0)
}

/// [`judge_mozc`] and the per-row verdicts, in row order: `None` for a row
/// with another command or an untypable reading, else `Some(pass)`.
pub fn judge_mozc_rows(
    judge: &mut dyn Judge,
    right_context: usize,
    rows: &[MozcRow],
) -> anyhow::Result<(MozcTotals, Vec<Option<bool>>)> {
    let mut t = MozcTotals { rows: rows.len() as u64, ..MozcTotals::default() };
    let mut verdicts = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        eprint!("\rfluentim-eval: Mozc row {}/{}", i + 1, rows.len());
        if !MOZC_COMMANDS.contains(&row.command.as_str()) {
            *t.other.entry(row.command.clone()).or_default() += 1;
            verdicts.push(None);
            continue;
        }
        let reading = keys::normalize(&row.key);
        if !typable(&reading) {
            t.untypable += 1;
            verdicts.push(None);
            continue;
        }
        let out = convert(judge, "", &reading, right_context)
            .with_context(|| format!("Mozc {} row {} ({})", row.file, i + 1, row.label))?;
        let pass = mozc_verdict(&row.command, &row.value, &out)?.unwrap_or(false);
        let e = t.judged.entry((row.file.clone(), row.command.clone())).or_default();
        e.1 += 1;
        if pass {
            e.0 += 1;
        }
        verdicts.push(Some(pass));
    }
    if !rows.is_empty() {
        eprintln!();
    }
    Ok((t, verdicts))
}

fn rate(label: &str, a: u64, n: u64) -> String {
    format!("{label}: {a}/{n} ({}%)", report::pct(a, n))
}

/// The `== conversion ==` section.
pub fn section(a: &AjimeeTotals, m: &MozcTotals) -> Section {
    section_with_caveat(a, m, AJIMEE_CAVEAT)
}

/// [`section`] with the AJIMEE caveat line `caveat`.
pub fn section_with_caveat(a: &AjimeeTotals, m: &MozcTotals, caveat: &str) -> Section {
    let mut s = Section::new("conversion");
    s.line(format!("ajimee items: {}, judged: {}, untypable: {}", a.items, a.judged, a.untypable));
    s.line(rate("ajimee exact match", a.exact, a.judged));
    let mean = if a.judged == 0 { 0.0 } else { a.cer_sum / a.judged as f64 };
    s.line(format!("ajimee MinCER: {}%", pct_f(mean)));
    s.line(caveat);
    let other: u64 = m.other.values().sum();
    s.line(format!("mozc rows: {}, judged: {}, untypable: {}, other commands: {other}", m.rows, m.rows - m.untypable - other, m.untypable));
    for (cmd, n) in &m.other {
        s.line(format!("mozc excluded command {cmd}: {n}"));
    }
    let (mut pass, mut judged) = (0, 0);
    for file in mozc::FILES {
        let (mut fp, mut fj) = (0, 0);
        for cmd in MOZC_COMMANDS {
            let (p, j) = m.judged.get(&(file.to_string(), cmd.to_string())).copied().unwrap_or((0, 0));
            s.line(rate(&format!("mozc {file} {cmd}"), p, j));
            fp += p;
            fj += j;
        }
        s.line(rate(&format!("mozc {file} accuracy"), fp, fj));
        pass += fp;
        judged += fj;
    }
    for cmd in MOZC_COMMANDS {
        let (p, j) = mozc::FILES
            .iter()
            .map(|f| m.judged.get(&(f.to_string(), cmd.to_string())).copied().unwrap_or((0, 0)))
            .fold((0, 0), |(a, b), (p, j)| (a + p, b + j));
        s.line(rate(&format!("mozc {cmd}"), p, j));
    }
    s.line(rate("mozc accuracy", pass, judged));
    s
}
