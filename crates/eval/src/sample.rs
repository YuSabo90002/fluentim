//! The hand-checked sample of rebuilt UD GSD readings
//! (`eval/ud-gsd-reading-sample.tsv`).
//!
//! Leading `#` lines describe the source, licence, selection and checker and
//! record `# agreement: <a>/<n> (<pct>%)`. The header row is
//! `sent_id text rebuilt checked agree` (tab-separated). `checked` is the
//! reading written by hand from the text; `rebuilt` is the rebuild output when
//! the sample was made. The command recomputes agreement against the current
//! rebuild.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Context;

use crate::report::pct;
use crate::subset;

/// Sentences in the sample.
pub const SAMPLE_SIZE: usize = 50;

const SAMPLE_SALT: u64 = 0x5341_4d50_4c45_0000; // "SAMPLE"

pub const HEADER: &str = "sent_id\ttext\trebuilt\tchecked\tagree";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleRow {
    pub sent_id: String,
    pub text: String,
    pub rebuilt: String,
    pub checked: String,
    pub agree: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sample {
    /// The `# agreement:` line's a and n, if present.
    pub recorded: Option<(usize, usize)>,
    pub rows: Vec<SampleRow>,
}

/// Indices (ascending) of the sampled sentences among `len` non-excluded UD
/// GSD test sentences.
pub fn pick(seed: u64, len: usize) -> Vec<usize> {
    subset::seeded_sample(seed ^ SAMPLE_SALT, len, SAMPLE_SIZE)
}

/// `<a>/<n> (<pct>%)`.
pub fn agreement_text(a: usize, n: usize) -> String {
    format!("{a}/{n} ({}%)", pct(a as u64, n as u64))
}

pub fn parse(text: &str) -> anyhow::Result<Sample> {
    let mut recorded = None;
    let mut rows = Vec::new();
    let mut seen_header = false;
    for (n, line) in text.lines().enumerate() {
        if let Some(c) = line.strip_prefix('#') {
            if let Some(v) = c.trim_start().strip_prefix("agreement:") {
                let frac = v.split_whitespace().next().unwrap_or("");
                let (a, b) = frac.split_once('/').context("agreement line without a/n")?;
                recorded = Some((a.parse().context("agreement a")?, b.parse().context("agreement n")?));
            }
            continue;
        }
        if line.is_empty() {
            continue;
        }
        if !seen_header {
            anyhow::ensure!(line == HEADER, "sample line {}: expected the header row", n + 1);
            seen_header = true;
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        anyhow::ensure!(cols.len() == 5, "sample line {}: expected 5 columns", n + 1);
        rows.push(SampleRow {
            sent_id: cols[0].to_string(),
            text: cols[1].to_string(),
            rebuilt: cols[2].to_string(),
            checked: cols[3].to_string(),
            agree: cols[4].to_string(),
        });
    }
    Ok(Sample { recorded, rows })
}

pub fn load(path: &Path) -> anyhow::Result<Sample> {
    let text = std::fs::read_to_string(path).context("reading the reading sample")?;
    parse(&text)
}

/// (agreeing rows, rows): rows whose `checked` equals the current rebuild of
/// their sentence. `current` maps sent_id to the current rebuilt reading of
/// non-excluded sentences; an excluded or missing sentence disagrees.
pub fn agreement(sample: &Sample, current: &BTreeMap<String, String>) -> (usize, usize) {
    let a = sample
        .rows
        .iter()
        .filter(|r| current.get(&r.sent_id).is_some_and(|c| *c == r.checked))
        .count();
    (a, sample.rows.len())
}
