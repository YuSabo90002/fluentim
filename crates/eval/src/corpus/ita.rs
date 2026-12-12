//! ITA corpus: ruby transcripts (`ID:text-with-ruby,KATAKANA`) as typed
//! lines. Ruby is written inline after its base, as in `旅行(りょこう)`.

use std::path::Path;

use anyhow::Context;

use super::{build_line, TypedLine};
use crate::keys;

/// The transcript files, in the order they are read.
pub const FILES: [&str; 2] = ["recitation", "emotion"];

/// One transcript line: the typed line, or the character that cannot be typed.
#[derive(Clone, Debug)]
pub struct ItaLine {
    pub file: String,
    pub id: String,
    pub line: Result<TypedLine, keys::Untypable>,
}

fn is_ruby_base(c: char) -> bool {
    matches!(c, '\u{4e00}'..='\u{9fff}' | '\u{3400}'..='\u{4dbf}' | '々' | '〆' | 'ヶ')
        || c.is_ascii_alphanumeric()
        || ('０'..='９').contains(&c)
        || ('Ａ'..='Ｚ').contains(&c)
        || ('ａ'..='ｚ').contains(&c)
}

/// Splits ruby text into (gold, normalised reading) pieces: each ruby base
/// with its reading, and each run of text between them as written.
pub fn pieces(text: &str) -> anyhow::Result<Vec<(String, String)>> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        plain.push_str(&rest[..open]);
        let close = rest[open..].find(')').map(|c| open + c).context("unclosed ruby")?;
        let ruby = &rest[open + 1..close];
        let base_start = plain
            .char_indices()
            .rev()
            .take_while(|(_, c)| is_ruby_base(*c))
            .last()
            .map(|(i, _)| i)
            .context("ruby without a base")?;
        let base = plain.split_off(base_start);
        if !plain.is_empty() {
            let p = std::mem::take(&mut plain);
            let r = keys::normalize(&p);
            out.push((p, r));
        }
        out.push((base, keys::normalize(ruby)));
        rest = &rest[close + 1..];
    }
    plain.push_str(rest);
    if !plain.is_empty() {
        let r = keys::normalize(&plain);
        out.push((plain, r));
    }
    Ok(out)
}

pub fn parse(file: &str, text: &str) -> anyhow::Result<Vec<ItaLine>> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.strip_prefix('\u{feff}').unwrap_or(line).trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let (id, body) = line.split_once(':').with_context(|| format!("ITA {file} line {}: no id", n + 1))?;
        let (ruby, _pron) =
            body.rsplit_once(',').with_context(|| format!("ITA {file} line {}: no reading column", n + 1))?;
        let pieces = pieces(ruby).with_context(|| format!("ITA {file} line {}", n + 1))?;
        out.push(ItaLine { file: file.to_string(), id: id.to_string(), line: build_line(id, &pieces) });
    }
    Ok(out)
}

/// Every transcript line, recitation first, each file in line order.
pub fn load(data: &Path) -> anyhow::Result<Vec<ItaLine>> {
    let mut out = Vec::new();
    for file in FILES {
        let p = data.join("ita").join(format!("{file}_transcript_ruby_utf8.txt"));
        let text = std::fs::read_to_string(&p).with_context(|| format!("reading ITA {file}"))?;
        out.extend(parse(file, &text)?);
    }
    Ok(out)
}
