//! The GPT-2 forward pass (pre-LN decoder blocks, learned absolute positions,
//! `gelu_new`, output projection tied to the token embedding) with int8
//! weights and f32 activations.
//!
//! Every value one row produces depends only on that row's token, position and
//! the keys and values it attends to, computed with the same operations in the
//! same order whether the row is part of a long prefill, a one-token step or a
//! candidate tree. Parallel work is split by output element only.

use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use rayon::prelude::*;

use crate::kernel::{Kernel, LANES};
use crate::safetensors::SafeTensors;

/// Model sizes read from `config.json`.
#[derive(Clone, Debug)]
pub struct Dims {
    pub embd: usize,
    pub heads: usize,
    pub layers: usize,
    pub positions: usize,
    pub vocab: usize,
    pub inner: usize,
    pub eps: f32,
}

impl Dims {
    fn read(dir: &Path) -> Result<Dims> {
        let path = dir.join("config.json");
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        let c: serde_json::Value = serde_json::from_str(&text).context("config.json")?;
        let get = |k: &str| {
            c[k].as_u64()
                .map(|v| v as usize)
                .ok_or_else(|| anyhow!("config.json: {k} missing"))
        };
        if let Some(act) = c["activation_function"].as_str()
            && act != "gelu_new"
        {
            bail!("config.json: activation_function {act} is not gelu_new");
        }
        let embd = get("n_embd")?;
        let inner = c["n_inner"]
            .as_u64()
            .map(|v| v as usize)
            .unwrap_or(4 * embd);
        let dims = Dims {
            embd,
            heads: get("n_head")?,
            layers: get("n_layer")?,
            positions: get("n_positions")?,
            vocab: get("vocab_size")?,
            inner,
            eps: c["layer_norm_epsilon"].as_f64().unwrap_or(1e-5) as f32,
        };
        if dims.heads == 0 || !dims.embd.is_multiple_of(dims.heads) {
            bail!(
                "config.json: n_embd {} is not a multiple of n_head {}",
                dims.embd,
                dims.heads
            );
        }
        if !dims.embd.is_multiple_of(LANES) || !dims.inner.is_multiple_of(LANES) {
            bail!(
                "config.json: widths {} / {} are not multiples of {LANES}",
                dims.embd,
                dims.inner
            );
        }
        Ok(dims)
    }

    pub fn head_dim(&self) -> usize {
        self.embd / self.heads
    }
}

/// A projection `y = x · W + b` with W stored per output as int8 plus one f32
/// scale: `y[j] = dot(x, q[j]) · scale[j] + bias[j]`.
struct Linear {
    inputs: usize,
    outputs: usize,
    /// `outputs` rows of `inputs` int8 values.
    q: Vec<i8>,
    scale: Vec<f32>,
    bias: Vec<f32>,
}

impl Linear {
    /// From a row-major `[inputs, outputs]` matrix (the layout GPT-2 stores).
    fn from_in_out(w: &[f32], inputs: usize, outputs: usize, bias: Vec<f32>) -> Linear {
        let mut columns = vec![0.0f32; inputs * outputs];
        for i in 0..inputs {
            for j in 0..outputs {
                columns[j * inputs + i] = w[i * outputs + j];
            }
        }
        Linear::from_out_in(&columns, inputs, outputs, bias)
    }

    /// From a row-major `[outputs, inputs]` matrix (one row per output).
    fn from_out_in(w: &[f32], inputs: usize, outputs: usize, bias: Vec<f32>) -> Linear {
        let mut q = vec![0i8; inputs * outputs];
        let mut scale = vec![0.0f32; outputs];
        for j in 0..outputs {
            let col = &w[j * inputs..(j + 1) * inputs];
            let peak = col.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            if peak == 0.0 {
                continue;
            }
            let s = peak / 127.0;
            scale[j] = s;
            for (dst, v) in q[j * inputs..(j + 1) * inputs].iter_mut().zip(col) {
                *dst = (v / s).round().clamp(-127.0, 127.0) as i8;
            }
        }
        Linear {
            inputs,
            outputs,
            q,
            scale,
            bias,
        }
    }
}

struct Block {
    ln1: (Vec<f32>, Vec<f32>),
    qkv: Linear,
    attn_out: Linear,
    ln2: (Vec<f32>, Vec<f32>),
    up: Linear,
    down: Linear,
}

/// Keys and values of the rows already computed for one sequence, per layer.
#[derive(Clone, Default)]
pub struct Memory {
    pub tokens: Vec<u32>,
    /// Per layer: `tokens.len()` rows of `embd` keys.
    keys: Vec<Vec<f32>>,
    /// Per layer: `tokens.len()` rows of `embd` values.
    values: Vec<Vec<f32>>,
}

impl Memory {
    pub fn truncate(&mut self, len: usize, embd: usize) {
        self.tokens.truncate(len);
        for k in &mut self.keys {
            k.truncate(len * embd);
        }
        for v in &mut self.values {
            v.truncate(len * embd);
        }
    }
}

/// One row of a forward pass: its token, its position, and which earlier rows
/// of the same pass it attends to after the first `memory_len` remembered rows
/// (in position order, ending with itself).
pub struct Row {
    pub token: u32,
    pub position: usize,
    pub sees: Vec<usize>,
}

pub struct Model {
    pub dims: Dims,
    kernel: Kernel,
    pool: Option<rayon::ThreadPool>,
    token_embedding: Vec<f32>,
    position_embedding: Vec<f32>,
    blocks: Vec<Block>,
    final_ln: (Vec<f32>, Vec<f32>),
    head: Linear,
}

fn take(st: &SafeTensors, name: &str, shape: &[usize]) -> Result<Vec<f32>> {
    let candidates = [name.to_string(), format!("transformer.{name}")];
    let mut last = None;
    for n in &candidates {
        match st.f32(n) {
            Ok((v, s)) => {
                if s != shape {
                    bail!("tensor {n}: shape {s:?}, expected {shape:?}");
                }
                return Ok(v);
            }
            Err(e) => last = Some(e),
        }
    }
    Err(last.unwrap_or_else(|| anyhow!("tensor {name} missing")))
}

impl Model {
    pub fn load(dir: &Path, kernel: Kernel, threads: usize) -> Result<Model> {
        let dims = Dims::read(dir)?;
        let st = SafeTensors::open(&dir.join("model.safetensors"))?;
        let (e, f) = (dims.embd, dims.inner);
        let token_embedding = take(&st, "wte.weight", &[dims.vocab, e])?;
        let position_embedding = take(&st, "wpe.weight", &[dims.positions, e])?;
        let mut blocks = Vec::with_capacity(dims.layers);
        for l in 0..dims.layers {
            let p = |s: &str| format!("h.{l}.{s}");
            let lin = |w: &str, b: &str, i: usize, o: usize| -> Result<Linear> {
                let wv = take(&st, &p(w), &[i, o])?;
                let bv = take(&st, &p(b), &[o])?;
                Ok(Linear::from_in_out(&wv, i, o, bv))
            };
            blocks.push(Block {
                ln1: (
                    take(&st, &p("ln_1.weight"), &[e])?,
                    take(&st, &p("ln_1.bias"), &[e])?,
                ),
                qkv: lin("attn.c_attn.weight", "attn.c_attn.bias", e, 3 * e)?,
                attn_out: lin("attn.c_proj.weight", "attn.c_proj.bias", e, e)?,
                ln2: (
                    take(&st, &p("ln_2.weight"), &[e])?,
                    take(&st, &p("ln_2.bias"), &[e])?,
                ),
                up: lin("mlp.c_fc.weight", "mlp.c_fc.bias", e, f)?,
                down: lin("mlp.c_proj.weight", "mlp.c_proj.bias", f, e)?,
            });
        }
        let final_ln = (
            take(&st, "ln_f.weight", &[e])?,
            take(&st, "ln_f.bias", &[e])?,
        );
        // The output projection is the token embedding (tied weights), no bias.
        let head = Linear::from_out_in(&token_embedding, e, dims.vocab, vec![0.0; dims.vocab]);
        let threads = threads.max(1);
        let pool = if threads > 1 {
            Some(
                rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build()
                    .context("thread pool")?,
            )
        } else {
            None
        };
        Ok(Model {
            dims,
            kernel,
            pool,
            token_embedding,
            position_embedding,
            blocks,
            final_ln,
            head,
        })
    }

    pub fn kernel(&self) -> Kernel {
        self.kernel
    }

    pub fn empty_memory(&self) -> Memory {
        Memory {
            tokens: Vec::new(),
            keys: vec![Vec::new(); self.dims.layers],
            values: vec![Vec::new(); self.dims.layers],
        }
    }

    fn run<R: Send>(&self, f: impl FnOnce() -> R + Send) -> R {
        match &self.pool {
            Some(p) => p.install(f),
            None => f(),
        }
    }

    /// `out[t] = lin(x[t])` for `rows` rows. Work is split by output column.
    fn project(&self, lin: &Linear, x: &[f32], rows: usize) -> Vec<f32> {
        let (n_in, n_out) = (lin.inputs, lin.outputs);
        let kernel = self.kernel;
        // Column-major result: column j holds its `rows` values.
        let mut cols = vec![0.0f32; n_out * rows];
        let column = |j: usize, dst: &mut [f32]| {
            let w = &lin.q[j * n_in..(j + 1) * n_in];
            for (t, d) in dst.iter_mut().enumerate() {
                let acc = kernel.dot(&x[t * n_in..(t + 1) * n_in], w);
                *d = acc * lin.scale[j] + lin.bias[j];
            }
        };
        if self.pool.is_some() && rows * n_out * n_in >= 1 << 16 {
            let per = 16usize;
            self.run(|| {
                cols.par_chunks_mut(per * rows)
                    .enumerate()
                    .for_each(|(c, chunk)| {
                        for (k, dst) in chunk.chunks_mut(rows).enumerate() {
                            column(c * per + k, dst);
                        }
                    })
            });
        } else {
            for (j, dst) in cols.chunks_mut(rows).enumerate() {
                column(j, dst);
            }
        }
        let mut out = vec![0.0f32; rows * n_out];
        for j in 0..n_out {
            for t in 0..rows {
                out[t * n_out + j] = cols[j * rows + t];
            }
        }
        out
    }

    fn layer_norm(&self, x: &[f32], ln: &(Vec<f32>, Vec<f32>), rows: usize) -> Vec<f32> {
        let e = self.dims.embd;
        let n = e as f32;
        let mut out = vec![0.0f32; rows * e];
        for t in 0..rows {
            let r = &x[t * e..(t + 1) * e];
            let mut sum = 0.0f32;
            for v in r {
                sum = sum + *v;
            }
            let mean = sum / n;
            let mut sq = 0.0f32;
            for v in r {
                let d = *v - mean;
                sq = sq + d * d;
            }
            let inv = 1.0 / (sq / n + self.dims.eps).sqrt();
            for i in 0..e {
                out[t * e + i] = ((r[i] - mean) * inv) * ln.0[i] + ln.1[i];
            }
        }
        out
    }

    /// Runs `rows` after the first `memory_len` rows of `memory` and returns
    /// each row's final hidden state (before the last layer norm). With
    /// `remember`, the rows' keys and values are appended to `memory`
    /// (the rows must then be consecutive positions following it).
    pub fn forward(
        &self,
        memory: &mut Memory,
        memory_len: usize,
        rows: &[Row],
        remember: bool,
    ) -> Vec<f32> {
        let d = &self.dims;
        let (e, hd) = (d.embd, d.head_dim());
        let n = rows.len();
        let mut x = vec![0.0f32; n * e];
        for (t, row) in rows.iter().enumerate() {
            let te = &self.token_embedding[row.token as usize * e..(row.token as usize + 1) * e];
            let pe = &self.position_embedding[row.position * e..(row.position + 1) * e];
            for i in 0..e {
                x[t * e + i] = te[i] + pe[i];
            }
        }
        let scale = 1.0 / (hd as f32).sqrt();
        for (l, block) in self.blocks.iter().enumerate() {
            let h = self.layer_norm(&x, &block.ln1, n);
            let qkv = self.project(&block.qkv, &h, n);
            let mem_k = &memory.keys[l][..memory_len * e];
            let mem_v = &memory.values[l][..memory_len * e];
            // One attention output per (row, head).
            let mut attn = vec![0.0f32; n * e];
            let one = |t: usize, hh: usize, out: &mut [f32]| {
                let q = &qkv[t * 3 * e + hh * hd..t * 3 * e + (hh + 1) * hd];
                let key = |p: usize| -> &[f32] {
                    if p < memory_len {
                        &mem_k[p * e + hh * hd..p * e + (hh + 1) * hd]
                    } else {
                        let r = rows[t].sees[p - memory_len];
                        &qkv[r * 3 * e + e + hh * hd..r * 3 * e + e + (hh + 1) * hd]
                    }
                };
                let value = |p: usize| -> &[f32] {
                    if p < memory_len {
                        &mem_v[p * e + hh * hd..p * e + (hh + 1) * hd]
                    } else {
                        let r = rows[t].sees[p - memory_len];
                        &qkv[r * 3 * e + 2 * e + hh * hd..r * 3 * e + 2 * e + (hh + 1) * hd]
                    }
                };
                let count = memory_len + rows[t].sees.len();
                let mut w = vec![0.0f32; count];
                let mut top = f32::NEG_INFINITY;
                for (p, s) in w.iter_mut().enumerate() {
                    let k = key(p);
                    let mut acc = 0.0f32;
                    for i in 0..hd {
                        acc = acc + q[i] * k[i];
                    }
                    *s = acc * scale;
                    top = top.max(*s);
                }
                let mut total = 0.0f32;
                for s in w.iter_mut() {
                    *s = libm::expf(*s - top);
                    total = total + *s;
                }
                out.fill(0.0);
                for (p, s) in w.iter().enumerate() {
                    let a = *s / total;
                    let v = value(p);
                    for i in 0..hd {
                        out[i] = out[i] + a * v[i];
                    }
                }
            };
            let work = n * d.heads * (memory_len + n) * hd;
            if self.pool.is_some() && work >= 1 << 16 {
                self.run(|| {
                    attn.par_chunks_mut(hd)
                        .enumerate()
                        .for_each(|(c, out)| one(c / d.heads, c % d.heads, out));
                });
            } else {
                for (c, out) in attn.chunks_mut(hd).enumerate() {
                    one(c / d.heads, c % d.heads, out);
                }
            }
            if remember {
                for t in 0..n {
                    memory.keys[l].extend_from_slice(&qkv[t * 3 * e + e..t * 3 * e + 2 * e]);
                    memory.values[l].extend_from_slice(&qkv[t * 3 * e + 2 * e..t * 3 * e + 3 * e]);
                }
            }
            let o = self.project(&block.attn_out, &attn, n);
            for i in 0..n * e {
                x[i] = x[i] + o[i];
            }
            let h = self.layer_norm(&x, &block.ln2, n);
            let mut u = self.project(&block.up, &h, n);
            for v in u.iter_mut() {
                *v = gelu(*v);
            }
            let o = self.project(&block.down, &u, n);
            for i in 0..n * e {
                x[i] = x[i] + o[i];
            }
        }
        if remember {
            memory.tokens.extend(rows.iter().map(|r| r.token));
        }
        x
    }

    /// For each row of hidden states, `log_softmax(head(ln_f(h)))` evaluated at
    /// the requested token ids: `picks[r]` lists the ids wanted from row `r`.
    pub fn log_probs(&self, hidden: &[f32], picks: &[Vec<u32>]) -> Vec<Vec<f32>> {
        let rows = picks.len();
        let h = self.layer_norm(hidden, &self.final_ln, rows);
        let logits = self.project(&self.head, &h, rows);
        let v = self.dims.vocab;
        picks
            .iter()
            .enumerate()
            .map(|(r, want)| {
                let row = &logits[r * v..(r + 1) * v];
                let top = row.iter().fold(f32::NEG_INFINITY, |m, x| m.max(*x));
                let mut total = 0.0f32;
                for x in row {
                    total = total + libm::expf(*x - top);
                }
                let norm = top + libm::logf(total);
                want.iter().map(|&id| row[id as usize] - norm).collect()
            })
            .collect()
    }
}

/// `gelu_new`: `0.5 · x · (1 + tanh(√(2/π) · (x + 0.044715 · x³)))`.
fn gelu(x: f32) -> f32 {
    const ROOT_TWO_OVER_PI: f32 = 0.797_884_6;
    let inner = ROOT_TWO_OVER_PI * (x + 0.044715 * (x * x * x));
    0.5 * x * (1.0 + libm::tanhf(inner))
}
