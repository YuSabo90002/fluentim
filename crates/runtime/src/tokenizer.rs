//! GPT-2 byte-level BPE over `vocab.json` and `merges.txt`, without a prefix
//! space.
//!
//! Text is taken as UTF-8 bytes; each byte is written as one printable
//! character (bytes in `!`..=`~`, `¡`..=`¬` and `®`..=`ÿ` stand for themselves,
//! the remaining 68 bytes take U+0100 upward in byte order). A byte whose
//! character is not in the vocabulary is dropped, as the reference
//! implementation does without an unknown token. Then the adjacent pair with
//! the lowest merge rank (leftmost on a tie) is merged until no listed pair
//! remains.
//!
//! The text is split per Unicode character before merging. That is exact for
//! the pinned files: [`Tokenizer::load`] checks that no merge result spans two
//! characters (every byte after its first is a UTF-8 continuation byte), so no
//! merge can cross a character boundary and any pre-tokenization that keeps
//! characters whole gives the same ids. Strings such as `</s>` in
//! `vocab.json` are not produced by any merge and so never come out of
//! `encode`; text `</s>` encodes as its four characters.

use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};

pub struct Tokenizer {
    /// Token id of each single byte, or `None` when the byte is not in the vocabulary.
    byte_token: [Option<u32>; 256],
    /// (left id, right id) → (rank, merged id).
    merges: HashMap<(u32, u32), (u32, u32)>,
    vocab_size: usize,
}

/// The byte → character map of byte-level BPE.
fn byte_chars() -> [char; 256] {
    let mut out = ['\0'; 256];
    let mut next = 256u32;
    for b in 0..256u32 {
        let printable =
            (0x21..=0x7e).contains(&b) || (0xa1..=0xac).contains(&b) || (0xae..=0xff).contains(&b);
        let c = if printable {
            b
        } else {
            let c = next;
            next += 1;
            c
        };
        out[b as usize] = char::from_u32(c).unwrap_or('\0');
    }
    out
}

impl Tokenizer {
    pub fn load(dir: &Path) -> Result<Tokenizer> {
        let vocab_path = dir.join("vocab.json");
        let vocab_text = std::fs::read_to_string(&vocab_path)
            .with_context(|| format!("read {}", vocab_path.display()))?;
        let vocab: HashMap<String, u32> =
            serde_json::from_str(&vocab_text).context("vocab.json")?;
        let vocab_size = vocab.values().map(|&i| i as usize + 1).max().unwrap_or(0);

        // Byte values of every byte character.
        let chars = byte_chars();
        let mut char_byte = HashMap::new();
        for (b, c) in chars.iter().enumerate() {
            char_byte.insert(*c, b as u8);
        }
        let mut byte_token = [None; 256];
        for (b, c) in chars.iter().enumerate() {
            byte_token[b] = vocab.get(&c.to_string()).copied();
        }

        let merges_path = dir.join("merges.txt");
        let merges_text = std::fs::read_to_string(&merges_path)
            .with_context(|| format!("read {}", merges_path.display()))?;
        let mut merges = HashMap::new();
        let mut rank = 0u32;
        for (n, line) in merges_text.lines().enumerate() {
            if line.is_empty() || (n == 0 && line.starts_with("#version")) {
                continue;
            }
            let (a, b) = line
                .split_once(' ')
                .ok_or_else(|| anyhow!("merges.txt:{}: no space", n + 1))?;
            let (Some(&ia), Some(&ib), Some(&im)) =
                (vocab.get(a), vocab.get(b), vocab.get(&format!("{a}{b}")))
            else {
                bail!("merges.txt:{}: {line:?} is not in vocab.json", n + 1);
            };
            let merged: Option<Vec<u8>> = format!("{a}{b}")
                .chars()
                .map(|c| char_byte.get(&c).copied())
                .collect();
            match merged {
                Some(bytes) if bytes[1..].iter().all(|b| b & 0xc0 == 0x80) => {}
                _ => bail!(
                    "merges.txt:{}: {line:?} crosses a character boundary",
                    n + 1
                ),
            }
            merges.entry((ia, ib)).or_insert((rank, im));
            rank += 1;
        }
        Ok(Tokenizer {
            byte_token,
            merges,
            vocab_size,
        })
    }

    pub fn vocab_size(&self) -> usize {
        self.vocab_size
    }

    pub fn encode(&self, text: &str) -> Vec<u32> {
        let mut out = Vec::with_capacity(text.len());
        let mut buf = [0u8; 4];
        let mut parts: Vec<u32> = Vec::with_capacity(4);
        for c in text.chars() {
            parts.clear();
            parts.extend(
                c.encode_utf8(&mut buf)
                    .bytes()
                    .filter_map(|b| self.byte_token[b as usize]),
            );
            loop {
                let mut best: Option<(u32, usize, u32)> = None;
                for i in 0..parts.len().saturating_sub(1) {
                    if let Some(&(rank, id)) = self.merges.get(&(parts[i], parts[i + 1]))
                        && best.is_none_or(|(r, _, _)| rank < r)
                    {
                        best = Some((rank, i, id));
                    }
                }
                let Some((_, i, id)) = best else { break };
                parts[i] = id;
                parts.remove(i + 1);
            }
            out.extend_from_slice(&parts);
        }
        out
    }
}
