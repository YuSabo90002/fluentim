//! Evaluation corpora and the typed lines replayed through the IME.

pub mod ajimee;
pub mod ita;
pub mod mozc;
pub mod ud_gsd;

use std::path::Path;

use crate::keys;
use crate::subset::{self, Corpus, Subset};

/// The end of one token in a typed line: byte ends in `gold` and `keys`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenSpan {
    pub gold_end: usize,
    pub key_end: usize,
}

/// One line to type: its gold text, the normalised hiragana reading, the
/// romaji keys that compose to that reading, and per-token ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypedLine {
    pub id: String,
    pub gold: String,
    pub reading: String,
    pub keys: String,
    pub tokens: Vec<TokenSpan>,
}

/// Builds a typed line from (gold, normalised reading) pieces. Fails with the
/// first character the generator cannot type. The round trip is not checked
/// here (see [`TypedLine::round_trips`]).
pub fn build_line(id: &str, pieces: &[(String, String)]) -> Result<TypedLine, keys::Untypable> {
    let readings: Vec<&str> = pieces.iter().map(|(_, r)| r.as_str()).collect();
    let (keys, key_ends) = keys::romanize_tokens(&readings)?;
    let mut gold = String::new();
    let mut tokens = Vec::with_capacity(pieces.len());
    for ((g, _), key_end) in pieces.iter().zip(key_ends) {
        gold.push_str(g);
        tokens.push(TokenSpan { gold_end: gold.len(), key_end });
    }
    Ok(TypedLine { id: id.to_string(), gold, reading: readings.concat(), keys, tokens })
}

impl TypedLine {
    /// Whether the keys compose back to the reading through the composer.
    pub fn round_trips(&self) -> bool {
        keys::round_trip(&self.keys, &self.reading)
    }
}

/// The typed lines of a run: `Full` = every non-excluded UD GSD test
/// sentence, `Reduced` = the seeded pick of them, `Smoke` = the first ITA
/// recitation sentences. Corpus order; lines that fail the round trip are
/// left out (the data section counts them).
pub fn typing_lines(data: &Path, subset: Subset, seed: u64) -> anyhow::Result<Vec<TypedLine>> {
    typing_lines_of(data, subset, seed, "test")
}

/// [`typing_lines`] with the UD GSD split `split` (`test` or `dev`) for the
/// full and reduced subsets; `dev` takes every non-excluded dev sentence that
/// round-trips (the full subset).
pub fn typing_lines_of(data: &Path, subset: Subset, seed: u64, split: &str) -> anyhow::Result<Vec<TypedLine>> {
    let lines: Vec<TypedLine> = match subset {
        Subset::Smoke => {
            let ita = ita::load(data)?;
            ita.into_iter()
                .filter(|l| l.file == "recitation")
                .filter_map(|l| l.line.ok())
                .filter(TypedLine::round_trips)
                .take(subset::SMOKE_ITA)
                .collect()
        }
        Subset::Full | Subset::Reduced => {
            let split = ud_gsd::load_split(data, split)?;
            let ok: Vec<TypedLine> = split.lines.into_iter().filter(TypedLine::round_trips).collect();
            subset::pick(subset, seed, Corpus::UdGsdTest, ok.len())
                .into_iter()
                .map(|i| ok[i].clone())
                .collect()
        }
    };
    Ok(lines)
}
