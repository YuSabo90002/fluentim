//! UD Japanese GSD splits: rebuilt readings, exclusions and typed lines.

use std::path::Path;

use anyhow::Context;

use super::{build_line, TypedLine};
use crate::reading::{self, Exclusion, Sentence};

pub const SPLITS: [&str; 3] = ["train", "dev", "test"];

/// One split, after the reading rebuild.
#[derive(Clone, Debug)]
pub struct Split {
    pub name: String,
    /// Every sentence in the file.
    pub sentences: usize,
    /// Excluded sentences per reason, indexed by [`Exclusion::index`].
    pub excluded_by: [usize; Exclusion::ALL.len()],
    /// Bunsetsu (BunsetuBILabel=B) in non-excluded sentences.
    pub bunsetsu: usize,
    /// One typed line per non-excluded sentence, in corpus order.
    pub lines: Vec<TypedLine>,
}

impl Split {
    pub fn excluded(&self) -> usize {
        self.excluded_by.iter().sum()
    }
}

pub fn path(data: &Path, split: &str) -> std::path::PathBuf {
    data.join("ud-gsd").join(format!("ja_gsd-ud-{split}.conllu"))
}

pub fn load_sentences(data: &Path, split: &str) -> anyhow::Result<Vec<Sentence>> {
    let p = path(data, split);
    let text = std::fs::read_to_string(&p).with_context(|| format!("reading UD GSD {split}"))?;
    reading::parse_conllu(&text).with_context(|| format!("parsing UD GSD {split}"))
}

/// The typed line of one sentence, or why it is excluded.
pub fn typed_line(sentence: &Sentence) -> Result<TypedLine, Exclusion> {
    let readings = reading::rebuild(sentence)?;
    let pieces: Vec<(String, String)> =
        sentence.tokens.iter().zip(readings).map(|(t, r)| (t.form.clone(), r)).collect();
    build_line(&sentence.sent_id, &pieces).map_err(|_| Exclusion::Untypable)
}

pub fn split_from(name: &str, sentences: &[Sentence]) -> Split {
    let mut out = Split {
        name: name.to_string(),
        sentences: sentences.len(),
        excluded_by: [0; Exclusion::ALL.len()],
        bunsetsu: 0,
        lines: Vec::new(),
    };
    for s in sentences {
        match typed_line(s) {
            Ok(line) => {
                out.bunsetsu += s.bunsetsu();
                out.lines.push(line);
            }
            Err(e) => out.excluded_by[e.index()] += 1,
        }
    }
    out
}

pub fn load_split(data: &Path, split: &str) -> anyhow::Result<Split> {
    Ok(split_from(split, &load_sentences(data, split)?))
}
