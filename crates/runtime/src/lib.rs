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
//! f32 scale. Nothing is written to disk. By default ([`Activations::Int8`])
//! the activations entering attention QKV, MLP up and down and the vocabulary
//! projection are quantized in groups of [`INT8_GROUP`] (8) consecutive values
//! of one row: one f32 scale per group from that group's largest magnitude,
//! values rounded to −127..=127 (never −128) by [`quantize_row`]; each
//! group's int8 products are summed exactly in int32, scaled back as
//! `p = (acc as f32) · group_scale`, the groups' `p` added in group order
//! (separate multiply and add), and the sum taken to
//! `sum · column_scale + bias`. The attention output projection keeps f32
//! activations (it was the measure that lowered the int8 score error at the
//! smallest cost; see docs/evaluation.md 「int8 化と再較正」). A scale never
//! depends on another row. [`Activations::F32`] keeps f32 activations against
//! the int8 weights in every projection (the scores of the first own-runtime
//! baselines). Attention, softmax, layer norms, `gelu_new` and the log-sum-exp
//! stay f32 either way. Every inner
//! f32 inner product follows one reduction order fixed by the scalar code (see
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
//! own ancestors only. A candidate's score therefore depends only on the
//! prompt and the candidate: the runtime also remembers the scores of up to
//! [`SCORE_MEMO_PROMPTS`] recent prompts (least recently used evicted first,
//! at most [`SCORE_MEMO_PER_PROMPT`] candidates each) and runs only the
//! candidates it has not scored for that prompt; [`Runtime::clear_cache`]
//! forgets them with the key/value slots. A prompt whose tokens plus the
//! longest candidate's tokens exceed `n_positions` is refused with
//! [`Scored::TooLong`]; positions are never clamped.
//!
//! # Speed
//!
//! The order of every float operation is fixed per output element; only the
//! number of independent elements in flight changes. The AVX2 path computes
//! tiles of rows times columns with one eight-lane sum per element (see
//! [`Kernel::dots`]), widening each weight column to f32 once per call instead
//! of once per row; work is split by output column (projections), by row
//! (layer norms, log-sum-exp) or by (row, head) (attention) on a persistent
//! pool; `gelu_new` visits its elements grouped by the sign and exponent of the
//! `tanh` argument so the branches inside `libm::tanhf` are predictable. With
//! int8 activations, on a CPU with AVX-512 VNNI the weights are packed at
//! load so one 512-bit `vpdpbusd` updates 16 columns' group sums and the
//! dequantization runs 16 columns at a time (see [`Kernel::groups_i8`]);
//! otherwise each group's integer products run through AVX-VNNI or AVX2
//! `vpmaddubsw`/`vpmaddwd` (see [`Kernel::dots_i8_part`]). Integer sums are
//! exact and the float steps are the same, so every path gives the same bits.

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

pub use kernel::{Kernel, offset_i8};
pub use model::{INT8_GROUP, quantize_row};
use model::{Memory, Model, Row};
use tokenizer::Tokenizer;

/// Remembered sequences kept per prompt family.
pub const KV_SLOTS_PER_FAMILY: usize = 2;

/// Prompts whose candidate scores [`Runtime::score`] keeps, per family
/// together (least recently used evicted first).
pub const SCORE_MEMO_PROMPTS: usize = 64;

/// Candidate scores kept per prompt; a full entry is emptied before it takes
/// another.
pub const SCORE_MEMO_PER_PROMPT: usize = 1024;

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

/// What enters the weight matrices (see the crate's Numerics section).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activations {
    /// Groups of [`INT8_GROUP`] values of each input row quantized on their
    /// own to −127..=127 with int32 accumulation (the default; the attention
    /// output projection keeps f32 activations).
    Int8,
    /// f32 activations against the int8 weights.
    F32,
}

impl Activations {
    /// `int8` or `f32`.
    pub fn label(self) -> &'static str {
        match self {
            Activations::Int8 => "int8",
            Activations::F32 => "f32",
        }
    }
}

/// Load options.
#[derive(Clone, Debug)]
pub struct Options {
    /// Worker threads (0 is taken as 1).
    pub threads: usize,
    pub kernel: KernelChoice,
    pub activations: Activations,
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
            activations: Activations::Int8,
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

/// Scores already computed for one prompt, by candidate token ids.
struct Memo {
    scores: HashMap<Vec<u32>, f32>,
    used: u64,
}

/// A loaded model with its tokenizer and remembered prefixes.
pub struct Runtime {
    model: Model,
    tokenizer: Tokenizer,
    end_of_text: u32,
    slots: HashMap<Family, Vec<Slot>>,
    memo: HashMap<(Family, Vec<u32>), Memo>,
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
        let model = Model::load(model_dir, kernel, opts.activations, opts.threads.max(1))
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
            memo: HashMap::new(),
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

    /// Drops every remembered sequence and every remembered score; the next
    /// [`score`](Self::score) prefills from scratch.
    pub fn clear_cache(&mut self) {
        self.slots.clear();
        self.memo.clear();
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

        // A candidate's score depends only on the prompt and that candidate
        // (each trie node attends to the prompt and its own ancestors), so a
        // score remembered from an earlier call is the value scoring it again
        // would give. Only the candidates not remembered (each once) go
        // through the model.
        self.clock += 1;
        let clock = self.clock;
        let key = (family, prompt_ids);
        let mut out: Vec<Option<f32>> = match self.memo.get_mut(&key) {
            Some(m) => {
                m.used = clock;
                cands.iter().map(|c| m.scores.get(c).copied()).collect()
            }
            None => vec![None; cands.len()],
        };
        let mut todo: Vec<Vec<u32>> = Vec::new();
        for (c, o) in cands.iter().zip(&out) {
            if o.is_none() && !todo.contains(c) {
                todo.push(c.clone());
            }
        }
        if !todo.is_empty() {
            let fresh = self.score_ids(family, &key.1, &todo, clock);
            for (o, c) in out.iter_mut().zip(&cands) {
                if o.is_none()
                    && let Some(i) = todo.iter().position(|t| t == c)
                {
                    *o = Some(fresh[i]);
                }
            }
            if !self.memo.contains_key(&key)
                && self.memo.len() >= SCORE_MEMO_PROMPTS
                && let Some(old) = self
                    .memo
                    .iter()
                    .min_by_key(|(_, m)| m.used)
                    .map(|(k, _)| k.clone())
            {
                self.memo.remove(&old);
            }
            let memo = self.memo.entry(key).or_insert_with(|| Memo {
                scores: HashMap::new(),
                used: clock,
            });
            for (c, v) in todo.into_iter().zip(fresh) {
                if memo.scores.len() >= SCORE_MEMO_PER_PROMPT {
                    memo.scores.clear();
                }
                memo.scores.insert(c, v);
            }
        }
        Scored::Scores(
            out.into_iter()
                .map(|o| o.expect("every candidate is remembered or scored"))
                .collect(),
        )
    }

    /// Scores each of `cands` (distinct, non-empty prompt) through the model,
    /// reusing and updating the family's remembered sequences.
    fn score_ids(
        &mut self,
        family: Family,
        prompt_ids: &[u32],
        cands: &[Vec<u32>],
        clock: u64,
    ) -> Vec<f32> {
        let e = self.model.dims.embd;
        let p = prompt_ids.len();

        // Pick the remembered sequence sharing the longest prefix.
        let slots = self.slots.entry(family).or_default();
        let shared = |m: &Memory| {
            m.tokens
                .iter()
                .zip(prompt_ids)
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
        for c in cands {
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
        plan.iter()
            .map(|steps| {
                let mut s = 0.0f32;
                for &(row, k) in steps {
                    s = s + lp[row][k];
                }
                s
            })
            .collect()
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
