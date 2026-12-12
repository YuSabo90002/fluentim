//! fluentim's own CPU runtime for the zenz-v3.1 GPT-2 models: it reads the
//! pinned Hugging Face files unmodified and returns, for a conversion prompt,
//! the log-probability of each candidate conversion.
//!
//! # What this crate was written from
//!
//! This crate is fluentim's own code. It is not derived from `crates/zenz`
//! (sweet-zenz), sweet-ime, or any other GPT-2 implementation; from
//! `crates/zenz` only the interface fluentim calls (load, prompt, score) and
//! the prompt format were taken. It was written from:
//!
//! - the GPT-2 model definition: pre-LN decoder blocks (layer norm → causal
//!   multi-head self-attention → residual, layer norm → two-layer MLP with
//!   `gelu_new` → residual), learned absolute position embeddings, a final
//!   layer norm and an output projection tied to the token embedding; weight
//!   matrices stored `[inputs, outputs]` (the `Conv1D` layout);
//! - the safetensors file format: an 8-byte little-endian header length, a
//!   JSON header of names, dtypes, shapes and data offsets, then raw
//!   little-endian tensor data;
//! - the GPT-2 byte-level BPE description: bytes mapped to printable
//!   characters, adjacent pairs merged by `merges.txt` rank, ids from
//!   `vocab.json`;
//! - the pinned `config.json` of zenz-v3.1-xsmall (n_embd 512, n_head 8,
//!   n_layer 6) and zenz-v3.1-small (768, 12, 12): vocab 6000, n_positions
//!   1024, `gelu_new`, layer-norm epsilon 1e-5;
//! - fluentim's program decisions on numerics, determinism and KV reuse.
//!
//! # Numerics
//!
//! Weights are quantized in memory at load to int8 per output column with one
//! f32 scale; activations stay f32. Nothing is written to disk. Every inner
//! product follows one reduction order fixed by the scalar code (see
//! [`Kernel`]); the AVX2 and NEON kernels reproduce it bit for bit. There is no
//! fused multiply-add, and `exp`, `tanh` and `ln` come from the pure-Rust
//! `libm` crate on every ISA. Parallel work is split by output element only, so
//! the thread count never changes a result; prefill and one-token steps use the
//! same per-row arithmetic, so a warm prefix cache and a cold prefill give the
//! same bits.
//!
//! # Scoring
//!
//! [`Runtime::score`] keeps, per prompt [`Family`], up to
//! [`KV_SLOTS_PER_FAMILY`] remembered token sequences with their keys and
//! values (least recently used evicted first), reuses the longest common token
//! prefix, prefills the rest and scores every candidate in one pass over the
//! candidates' token trie, where each trie node attends to the prompt and its
//! own ancestors only. A prompt whose tokens plus the longest candidate's
//! tokens exceed `n_positions` is refused with [`Scored::TooLong`]; positions
//! are never clamped.

// Sums are written `a = a + b` so the order of every float operation reads
// directly off the code.
#![allow(clippy::assign_op_pattern)]

mod kernel;
mod model;
mod safetensors;
mod tokenizer;

use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};

pub use kernel::Kernel;
use model::{Memory, Model, Row};
use tokenizer::Tokenizer;

/// Remembered sequences kept per prompt family.
pub const KV_SLOTS_PER_FAMILY: usize = 2;

/// Characters of left context kept in a conversion prompt.
pub const LEFT_CONTEXT_CHARS: usize = 40;

const CONTEXT_MARK: char = '\u{EE02}';
const READING_MARK: char = '\u{EE00}';
const OUTPUT_MARK: char = '\u{EE01}';
const END_OF_TEXT: &str = "</s>";

/// Which kernel [`Runtime::load`] uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelChoice {
    /// AVX2 on x86_64 when the CPU has it, NEON on aarch64, else scalar.
    Auto,
    /// The scalar reference.
    Scalar,
}

/// Load options.
#[derive(Clone, Debug)]
pub struct Options {
    /// Worker threads (0 is taken as 1).
    pub threads: usize,
    pub kernel: KernelChoice,
}

impl Default for Options {
    fn default() -> Options {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .clamp(1, 8);
        Options {
            threads,
            kernel: KernelChoice::Auto,
        }
    }
}

/// Prompt families; each has its own remembered sequences, so one family's
/// prompts never evict another's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// Conversion-context prompts, with or without left context.
    Context,
    /// Context-free homophone prompts.
    Homophone,
}

/// The result of [`Runtime::score`].
#[derive(Clone, Debug, PartialEq)]
pub enum Scored {
    /// One natural-log probability per candidate, in input order: the
    /// candidate's tokens followed by the end-of-text token, given the prompt.
    Scores(Vec<f32>),
    /// Prompt tokens plus the longest candidate's tokens exceed `n_positions`.
    TooLong { tokens: usize },
}

struct Slot {
    memory: Memory,
    used: u64,
}

/// A loaded model with its tokenizer and remembered prefixes.
pub struct Runtime {
    model: Model,
    tokenizer: Tokenizer,
    end_of_text: u32,
    slots: HashMap<Family, Vec<Slot>>,
    clock: u64,
}

impl Runtime {
    /// Loads `config.json`, `vocab.json`, `merges.txt` and `model.safetensors`
    /// from a Hugging Face style model directory.
    pub fn load(model_dir: &Path, opts: Options) -> Result<Runtime> {
        let kernel = match opts.kernel {
            KernelChoice::Auto => Kernel::detect(),
            KernelChoice::Scalar => Kernel::Scalar,
        };
        let tokenizer = Tokenizer::load(model_dir)?;
        let vocab_text =
            std::fs::read_to_string(model_dir.join("vocab.json")).context("vocab.json")?;
        let vocab: HashMap<String, u32> =
            serde_json::from_str(&vocab_text).context("vocab.json")?;
        let end_of_text = *vocab
            .get(END_OF_TEXT)
            .with_context(|| format!("vocab.json has no {END_OF_TEXT}"))?;
        let model = Model::load(model_dir, kernel, opts.threads.max(1))
            .with_context(|| format!("load model from {}", model_dir.display()))?;
        if tokenizer.vocab_size() > model.dims.vocab {
            anyhow::bail!(
                "vocab.json has {} ids, the model {}",
                tokenizer.vocab_size(),
                model.dims.vocab
            );
        }
        Ok(Runtime {
            model,
            tokenizer,
            end_of_text,
            slots: HashMap::new(),
            clock: 0,
        })
    }

    /// The kernel in use.
    pub fn kernel(&self) -> Kernel {
        self.model.kernel()
    }

    /// The model's maximum sequence length.
    pub fn n_positions(&self) -> usize {
        self.model.dims.positions
    }

    /// Token ids of `text`.
    pub fn encode(&self, text: &str) -> Vec<u32> {
        self.tokenizer.encode(text)
    }

    /// Drops every remembered sequence; the next [`score`](Self::score) prefills from scratch.
    pub fn clear_cache(&mut self) {
        self.slots.clear();
    }

    /// Scores each candidate as a continuation of `prompt`.
    pub fn score(&mut self, family: Family, prompt: &str, candidates: &[String]) -> Scored {
        if candidates.is_empty() {
            return Scored::Scores(Vec::new());
        }
        let prompt_ids = self.tokenizer.encode(prompt);
        let cands: Vec<Vec<u32>> = candidates
            .iter()
            .map(|c| self.tokenizer.encode(&clean(c)))
            .collect();
        let longest = cands.iter().map(Vec::len).max().unwrap_or(0);
        let total = prompt_ids.len() + longest;
        if total > self.model.dims.positions {
            return Scored::TooLong { tokens: total };
        }
        if prompt_ids.is_empty() {
            // Nothing to condition the first token on.
            return Scored::Scores(vec![f32::NEG_INFINITY; candidates.len()]);
        }
        let e = self.model.dims.embd;
        let p = prompt_ids.len();

        // Pick the remembered sequence sharing the longest prefix.
        self.clock += 1;
        let clock = self.clock;
        let slots = self.slots.entry(family).or_default();
        let shared = |m: &Memory| {
            m.tokens
                .iter()
                .zip(&prompt_ids)
                .take_while(|(a, b)| a == b)
                .count()
        };
        let best = slots
            .iter()
            .enumerate()
            .map(|(i, s)| (shared(&s.memory), s.used, i))
            .max();
        let index = match best {
            Some((len, _, i)) if len > 0 || slots.len() >= KV_SLOTS_PER_FAMILY => {
                if len > 0 {
                    i
                } else {
                    // No prefix in common anywhere and no free slot: reuse the least recently used.
                    slots
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, s)| s.used)
                        .map(|(i, _)| i)
                        .unwrap_or(i)
                }
            }
            _ => {
                slots.push(Slot {
                    memory: self.model.empty_memory(),
                    used: 0,
                });
                slots.len() - 1
            }
        };
        let slot = &mut slots[index];
        slot.used = clock;
        // Recompute at least the last prompt token: its output predicts the first candidate token.
        let keep = shared(&slot.memory).min(p - 1);
        slot.memory.truncate(keep, e);
        let prefill: Vec<Row> = (keep..p)
            .map(|pos| Row {
                token: prompt_ids[pos],
                position: pos,
                sees: (0..=pos - keep).collect(),
            })
            .collect();
        let hidden = self.model.forward(&mut slot.memory, keep, &prefill, true);
        let last = hidden[(prefill.len() - 1) * e..].to_vec();

        // The candidates' token trie: node i holds `token` at position p + depth.
        let mut nodes: Vec<(Option<usize>, u32, usize)> = Vec::new();
        let mut children: HashMap<(Option<usize>, u32), usize> = HashMap::new();
        let mut paths: Vec<Vec<usize>> = Vec::with_capacity(cands.len());
        for c in &cands {
            let mut parent = None;
            let mut path = Vec::with_capacity(c.len());
            for (depth, &tok) in c.iter().enumerate() {
                let next = *children.entry((parent, tok)).or_insert_with(|| {
                    nodes.push((parent, tok, depth));
                    nodes.len() - 1
                });
                path.push(next);
                parent = Some(next);
            }
            paths.push(path);
        }
        let rows: Vec<Row> = (0..nodes.len())
            .map(|i| {
                let mut sees = Vec::new();
                let mut at = Some(i);
                while let Some(n) = at {
                    sees.push(n);
                    at = nodes[n].0;
                }
                sees.reverse();
                Row {
                    token: nodes[i].1,
                    position: p + nodes[i].2,
                    sees,
                }
            })
            .collect();
        let tree_hidden = if rows.is_empty() {
            Vec::new()
        } else {
            self.model.forward(&mut slot.memory, p, &rows, false)
        };

        // Which ids each row's distribution is read at: row 0 is the last prompt
        // token, row 1 + i is trie node i.
        let mut picks: Vec<Vec<u32>> = vec![Vec::new(); nodes.len() + 1];
        let mut want = |row: usize, id: u32| -> usize {
            match picks[row].iter().position(|&x| x == id) {
                Some(k) => k,
                None => {
                    picks[row].push(id);
                    picks[row].len() - 1
                }
            }
        };
        let eot = self.end_of_text;
        let plan: Vec<Vec<(usize, usize)>> = cands
            .iter()
            .zip(&paths)
            .map(|(c, path)| {
                let mut steps = Vec::with_capacity(c.len() + 1);
                let mut row = 0;
                for (k, &tok) in c.iter().enumerate() {
                    steps.push((row, want(row, tok)));
                    row = 1 + path[k];
                }
                steps.push((row, want(row, eot)));
                steps
            })
            .collect();
        let mut all_hidden = last;
        all_hidden.extend_from_slice(&tree_hidden);
        let lp = self.model.log_probs(&all_hidden, &picks);
        Scored::Scores(
            plan.iter()
                .map(|steps| {
                    let mut s = 0.0f32;
                    for &(row, k) in steps {
                        s = s + lp[row][k];
                    }
                    s
                })
                .collect(),
        )
    }
}

/// Spaces become U+3000 and CR/LF are dropped.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\r' | '\n'))
        .map(|c| if c == ' ' { '\u{3000}' } else { c })
        .collect()
}

/// The conversion-context prompt: `[U+EE02 + left context] U+EE00 + reading + U+EE01`.
///
/// The left context is cleaned (spaces → U+3000, CR/LF dropped), cut to its
/// last [`LEFT_CONTEXT_CHARS`] characters and left out when empty. The reading
/// is cleaned the same way with hiragana (U+3041..=U+3096) moved to katakana.
pub fn prompt(reading: &str, left_context: &str) -> String {
    let mut out = String::new();
    let context = clean(left_context);
    let count = context.chars().count();
    let tail: String = context
        .chars()
        .skip(count.saturating_sub(LEFT_CONTEXT_CHARS))
        .collect();
    if !tail.is_empty() {
        out.push(CONTEXT_MARK);
        out.push_str(&tail);
    }
    out.push(READING_MARK);
    for c in clean(reading).chars() {
        let k = if ('\u{3041}'..='\u{3096}').contains(&c) {
            char::from_u32(c as u32 + 0x60).unwrap_or(c)
        } else {
            c
        };
        out.push(k);
    }
    out.push(OUTPUT_MARK);
    out
}
