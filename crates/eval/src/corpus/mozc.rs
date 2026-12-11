//! Mozc `quality_regression_test` TSVs (columns label, key, value, command).

use std::path::Path;

use anyhow::Context;

pub const FILES: [&str; 2] = ["oss", "regression"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MozcRow {
    /// `oss` or `regression`.
    pub file: String,
    pub label: String,
    /// Hiragana reading.
    pub key: String,
    pub value: String,
    pub command: String,
}

pub fn parse(file: &str, text: &str) -> anyhow::Result<Vec<MozcRow>> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.strip_prefix('\u{feff}').unwrap_or(line).trim_end_matches('\r');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 4 {
            anyhow::bail!("Mozc {file} line {}: expected at least 4 columns, found {}", n + 1, cols.len());
        }
        out.push(MozcRow {
            file: file.to_string(),
            label: cols[0].to_string(),
            key: cols[1].to_string(),
            value: cols[2].to_string(),
            command: cols[3].to_string(),
        });
    }
    Ok(out)
}

/// `oss` rows first, then `regression`, each file in line order.
pub fn load(data: &Path) -> anyhow::Result<Vec<MozcRow>> {
    let mut out = Vec::new();
    for file in FILES {
        let p = data.join("mozc").join(format!("{file}.tsv"));
        let text = std::fs::read_to_string(&p).with_context(|| format!("reading Mozc {file}.tsv"))?;
        out.extend(parse(file, &text)?);
    }
    Ok(out)
}
