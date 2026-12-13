//! The GPT-2 forward pass (pre-LN decoder blocks, learned absolute positions,
//! `gelu_new`, output projection tied to the token embedding) with int8
//! weights and either f32 activations or int8 activations quantized in groups
//! of [`INT8_GROUP`] consecutive values of a row (see [`Activations`]).
//!
//! Every value one row produces depends only on that row's token, position and
//! the keys and values it attends to, computed with the same operations in the
//! same order whether the row is part of a long prefill, a one-token step or a
//! candidate tree. Parallel work is split by output element only.

use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use rayon::prelude::*;

use crate::Activations;
use crate::kernel::{Groups, Kernel, LANES, PACK_COLS, offset_i8, pack_i8};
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
    /// How the activations entering this projection are taken.
    input: Input,
    /// With [`Input::Groups`]: `Σ` of each group of each output's int8
    /// weights, at `g * outputs + j`.
    gsum: Vec<i32>,
    /// With int8 activations on a kernel with [`Kernel::groups_i8`]: the
    /// weights packed for it ([`pack_i8`]) and `−128 · gsum`; empty otherwise.
    packed: Vec<i8>,
    goff: Vec<i32>,
}

/// What enters one projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Input {
    /// f32 activations.
    F32,
    /// int8 activations: each group of `size` consecutive values of a row
    /// quantized on its own ([`quantize_row`]).
    Groups(usize),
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
            input: Input::F32,
            gsum: Vec::new(),
            packed: Vec::new(),
            goff: Vec::new(),
        }
    }

    /// Sets what enters this projection (building the grouped weights for
    /// [`Input::Groups`]).
    fn set_input(&mut self, input: Input, kernel: Kernel) -> Result<()> {
        self.input = input;
        self.gsum = Vec::new();
        self.packed = Vec::new();
        self.goff = Vec::new();
        let size = match input {
            Input::F32 => return Ok(()),
            Input::Groups(size) => size,
        };
        if size == 0 || !self.inputs.is_multiple_of(size) {
            bail!("group size {size} does not divide {}", self.inputs);
        }
        let groups = self.inputs / size;
        self.gsum = vec![0i32; groups * self.outputs];
        for j in 0..self.outputs {
            for g in 0..groups {
                let src = &self.q[j * self.inputs + g * size..j * self.inputs + (g + 1) * size];
                self.gsum[g * self.outputs + j] = src.iter().map(|v| *v as i32).sum();
            }
        }
        if kernel.has_groups_i8()
            && size.is_multiple_of(4)
            && self.outputs.is_multiple_of(PACK_COLS)
        {
            self.packed = pack_i8(&self.q, self.outputs, self.inputs);
            self.goff = self.gsum.iter().map(|s| -128 * *s).collect();
        }
        Ok(())
    }
}

/// With [`Activations::Int8`]: values per quantization group (each group of
/// this many consecutive values of a projection's input row has its own
/// scale). The attention output projection keeps f32 activations; QKV, the
/// MLP up and down projections and the vocabulary projection take int8 ones.
pub const INT8_GROUP: usize = 8;

/// This pass's attention scores computed side by side (see [`Attend::one`]).
const KEYS_AT_ONCE: usize = 8;

/// What one layer's attention reads (see [`Model::forward`]).
struct Attend<'a> {
    /// This pass's queries, keys and values: `3 · embd` per row.
    qkv: &'a [f32],
    /// The remembered keys transposed per head: element `i` of key `p` of
    /// head `hh` at `(hh * head_dim + i) * memory_len + p`.
    mem_kt: &'a [f32],
    /// The remembered values, `embd` per position.
    mem_v: &'a [f32],
    rows: &'a [Row],
    memory_len: usize,
    embd: usize,
    head_dim: usize,
    scale: f32,
}

impl Attend<'_> {
    /// Row `t`'s attention output for head `hh`. The AVX2 kernel runs the same
    /// code compiled for AVX2: the compiler may then process more independent
    /// elements per instruction, never change one element's operations.
    fn one(&self, kernel: Kernel, t: usize, hh: usize, out: &mut [f32]) {
        #[cfg(target_arch = "x86_64")]
        if kernel == Kernel::Avx2 {
            // SAFETY: `Kernel::Avx2` is only constructed after run-time detection.
            unsafe { self.one_avx2(t, hh, out) };
            return;
        }
        let _ = kernel;
        self.one_any(t, hh, out);
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn one_avx2(&self, t: usize, hh: usize, out: &mut [f32]) {
        self.one_any(t, hh, out);
    }

    #[inline(always)]
    fn one_any(&self, t: usize, hh: usize, out: &mut [f32]) {
        let (e, hd, memory_len) = (self.embd, self.head_dim, self.memory_len);
        let qkv = self.qkv;
        let sees = &self.rows[t].sees;
        let q = &qkv[t * 3 * e + hh * hd..t * 3 * e + (hh + 1) * hd];
        let key =
            |r: usize| -> &[f32] { &qkv[r * 3 * e + e + hh * hd..r * 3 * e + e + (hh + 1) * hd] };
        let value = |p: usize| -> &[f32] {
            if p < memory_len {
                &self.mem_v[p * e + hh * hd..p * e + (hh + 1) * hd]
            } else {
                let r = sees[p - memory_len];
                &qkv[r * 3 * e + 2 * e + hh * hd..r * 3 * e + 2 * e + (hh + 1) * hd]
            }
        };
        let count = memory_len + sees.len();
        let mut w = vec![0.0f32; count];
        // Each score is `Σ q[i] · k[i]` summed in `i` order, then scaled. The
        // remembered keys' sums are updated side by side, one `i` at a time.
        let kt = &self.mem_kt[hh * hd * memory_len..(hh + 1) * hd * memory_len];
        let (mem_w, own_w) = w.split_at_mut(memory_len);
        for (qi, kti) in q.iter().zip(kt.chunks_exact(memory_len.max(1))) {
            for (a, k) in mem_w.iter_mut().zip(kti) {
                *a = *a + *qi * *k;
            }
        }
        for a in mem_w.iter_mut() {
            *a = *a * self.scale;
        }
        // This pass's keys, [`KEYS_AT_ONCE`] at a time, then one at a time.
        let mut chunks = own_w.chunks_exact_mut(KEYS_AT_ONCE);
        let mut p = 0;
        for ws in &mut chunks {
            let ks: [&[f32]; KEYS_AT_ONCE] = std::array::from_fn(|j| key(sees[p + j]));
            let mut acc = [0.0f32; KEYS_AT_ONCE];
            for i in 0..hd {
                let qi = q[i];
                for (a, k) in acc.iter_mut().zip(&ks) {
                    *a = *a + qi * k[i];
                }
            }
            for (s, a) in ws.iter_mut().zip(acc) {
                *s = a * self.scale;
            }
            p += KEYS_AT_ONCE;
        }
        for s in chunks.into_remainder() {
            let k = key(sees[p]);
            let mut acc = 0.0f32;
            for i in 0..hd {
                acc = acc + q[i] * k[i];
            }
            *s = acc * self.scale;
            p += 1;
        }
        let mut top = f32::NEG_INFINITY;
        for s in w.iter() {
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
    }
}

/// The row-major output of [`Model::project`], written by workers that
/// each own a different range of columns.
struct Columns(*mut f32);

// SAFETY: the pointer is only used to write disjoint elements of one live
// buffer while `project` holds it.
unsafe impl Sync for Columns {}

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
    pub fn load(
        dir: &Path,
        kernel: Kernel,
        activations: Activations,
        threads: usize,
    ) -> Result<Model> {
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
        let mut head = Linear::from_out_in(&token_embedding, e, dims.vocab, vec![0.0; dims.vocab]);
        // Which activations enter each projection: fixed per model, the same
        // on every kernel and ISA.
        let (groups, attn_out) = match activations {
            Activations::Int8 => (Input::Groups(INT8_GROUP), Input::F32),
            Activations::F32 => (Input::F32, Input::F32),
        };
        for b in &mut blocks {
            b.qkv.set_input(groups, kernel)?;
            b.attn_out.set_input(attn_out, kernel)?;
            b.up.set_input(groups, kernel)?;
            b.down.set_input(groups, kernel)?;
        }
        head.set_input(groups, kernel)?;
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

    /// `out[t] = lin(x[t])` for `rows` rows, row-major.
    ///
    /// Work is split by output column: each worker owns a contiguous range of
    /// columns and computes every row's value for them, so which thread
    /// computes a value never changes how it is computed.
    ///
    /// With [`Input::Groups`] every group of `size` values of every input row
    /// is first quantized on its own ([`quantize_row`]); with `acc[g]` the
    /// exact int32 sum of group `g` and `p[g] = (acc[g] as f32) · xs[t][g]`,
    /// each value is `s · scale[j] + bias[j]` where `s = p[0]`, then
    /// `s = s + p[g]` for each later group in order (separate multiplies and
    /// adds). With [`Input::F32`] it is `dot(x[t], q[j]) · scale[j] + bias[j]`.
    /// [`Kernel::groups_i8`] computes the grouped values when the kernel has
    /// it, else [`Kernel::dots_i8_part`] per group and the sum below; both
    /// give the same bits.
    fn project(&self, lin: &Linear, x: &[f32], rows: usize) -> Vec<f32> {
        let (n_in, n_out) = (lin.inputs, lin.outputs);
        let kernel = self.kernel;
        let mut out = vec![0.0f32; rows * n_out];
        let dst = Columns(out.as_mut_ptr());
        let size = match lin.input {
            Input::F32 => 0,
            Input::Groups(size) => size,
        };
        let quantized = (size > 0).then(|| self.quantize(x, rows, n_in, size));
        let groups = n_in.checked_div(size).unwrap_or(0);
        // Columns j0..j1 for every row.
        let range = |j0: usize, j1: usize| {
            let dst = &dst;
            match &quantized {
                None => {
                    let w = &lin.q[j0 * n_in..j1 * n_in];
                    kernel.dots(x, rows, w, j1 - j0, n_in, &mut |t, c, acc| {
                        let j = j0 + c;
                        let v = acc * lin.scale[j] + lin.bias[j];
                        // SAFETY: t < rows and j < n_out, so the index is inside
                        // `out`; each column range belongs to one worker only.
                        unsafe { *dst.0.add(t * n_out + j) = v };
                    })
                }
                Some((xq, xu, xs))
                    if !lin.packed.is_empty()
                        && j0.is_multiple_of(PACK_COLS)
                        && (j1 - j0).is_multiple_of(PACK_COLS) =>
                {
                    let width = j1 - j0;
                    let mut buf = vec![0.0f32; rows * width];
                    let _ = xq;
                    kernel.groups_i8(
                        &Groups {
                            xu,
                            xs,
                            rows,
                            n: n_in,
                            size,
                            packed: &lin.packed[j0 * n_in..j1 * n_in],
                            goff: &lin.goff[j0..],
                            gstride: n_out,
                            scale: &lin.scale[j0..j1],
                            bias: &lin.bias[j0..j1],
                            cols: width,
                        },
                        &mut buf,
                    );
                    for (t, b) in buf.chunks_exact(width).enumerate() {
                        // SAFETY: row t, columns j0..j1 lie inside `out` and
                        // belong to this worker only.
                        let o = unsafe {
                            std::slice::from_raw_parts_mut(dst.0.add(t * n_out + j0), width)
                        };
                        o.copy_from_slice(b);
                    }
                }
                Some((xq, xu, xs)) => {
                    let width = j1 - j0;
                    // acc[g] holds group g's sums, rows × width.
                    let mut acc = vec![0i32; groups * rows * width];
                    let w = &lin.q[j0 * n_in..j1 * n_in];
                    for (g, a) in acc.chunks_exact_mut(rows * width).enumerate() {
                        let wsum = &lin.gsum[g * n_out + j0..g * n_out + j1];
                        kernel.dots_i8_part(xq, xu, rows, w, wsum, width, n_in, g * size, size, a);
                    }
                    let (scale, bias) = (&lin.scale[j0..j1], &lin.bias[j0..j1]);
                    let plane = rows * width;
                    for t in 0..rows {
                        // SAFETY: row t, columns j0..j1 lie inside `out` and
                        // belong to this worker only.
                        let o = unsafe {
                            std::slice::from_raw_parts_mut(dst.0.add(t * n_out + j0), width)
                        };
                        let rs = &xs[t * groups..(t + 1) * groups];
                        let first = &acc[t * width..(t + 1) * width];
                        for (c, ((o, cs), b)) in o.iter_mut().zip(scale).zip(bias).enumerate() {
                            // Group partials added in group order.
                            let mut sum = (first[c] as f32) * rs[0];
                            for g in 1..groups {
                                sum = sum + (acc[g * plane + t * width + c] as f32) * rs[g];
                            }
                            *o = sum * *cs + *b;
                        }
                    }
                }
            }
        };
        let threads = self.pool.as_ref().map_or(1, |p| p.current_num_threads());
        if threads > 1 && rows * n_out * n_in >= 1 << 16 {
            // A few ranges per thread, each a multiple of 16 columns.
            let per = n_out
                .div_ceil(threads * 4)
                .next_multiple_of(PACK_COLS)
                .max(PACK_COLS);
            let ranges = n_out.div_ceil(per);
            self.run(|| {
                (0..ranges)
                    .into_par_iter()
                    .for_each(|r| range(r * per, ((r + 1) * per).min(n_out)))
            });
        } else {
            range(0, n_out);
        }
        out
    }

    /// Every group of `size` consecutive values of every row of `x` (`rows`
    /// rows of `n`; `size` = `n` for one group per row) quantized on its own
    /// by [`quantize_row`]: the int8 values in place of the f32 ones, the
    /// same offset to unsigned bytes ([`offset_i8`]) and one scale per (row,
    /// group) at `t * groups + g`.
    fn quantize(
        &self,
        x: &[f32],
        rows: usize,
        n: usize,
        size: usize,
    ) -> (Vec<i8>, Vec<u8>, Vec<f32>) {
        let groups = n / size;
        let mut q = vec![0i8; rows * n];
        let mut scales = vec![0.0f32; rows * groups];
        let x = &x[..rows * n];
        let kernel = self.kernel;
        // One row's groups, in order, by one worker.
        let one = |x: &[f32], q: &mut [i8], s: &mut [f32]| {
            #[cfg(target_arch = "x86_64")]
            if kernel == Kernel::Avx2 {
                // SAFETY: `Kernel::Avx2` is only constructed after run-time detection.
                unsafe { quantize_groups_avx2(x, q, s, size) };
                return;
            }
            let _ = kernel;
            quantize_groups(x, q, s, size);
        };
        if self.pool.is_some() && rows >= 8 {
            self.run(|| {
                q.par_chunks_mut(n)
                    .zip(scales.par_chunks_mut(groups))
                    .zip(x.par_chunks(n))
                    .for_each(|((q, s), x)| one(x, q, s))
            });
        } else {
            for ((q, s), x) in q
                .chunks_mut(n)
                .zip(scales.chunks_mut(groups))
                .zip(x.chunks(n))
            {
                one(x, q, s);
            }
        }
        let mut xu = vec![0u8; rows * n];
        offset_i8(&q, &mut xu);
        (q, xu, scales)
    }

    fn layer_norm(&self, x: &[f32], ln: &(Vec<f32>, Vec<f32>), rows: usize) -> Vec<f32> {
        let e = self.dims.embd;
        let n = e as f32;
        let mut out = vec![0.0f32; rows * e];
        // One row is normalized by one worker; rows are independent.
        let norm = |t: usize, o: &mut [f32]| {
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
                o[i] = ((r[i] - mean) * inv) * ln.0[i] + ln.1[i];
            }
        };
        if self.pool.is_some() && rows >= 8 {
            self.run(|| {
                out.par_chunks_mut(e)
                    .enumerate()
                    .for_each(|(t, o)| norm(t, o))
            });
        } else {
            for (t, o) in out.chunks_mut(e).enumerate() {
                norm(t, o);
            }
        }
        out
    }

    /// [`gelu`] of every element of `v`, in place, split into chunks of
    /// [`GELU_CHUNK`] elements that workers take whole.
    fn gelu_all(&self, v: &mut [f32]) {
        if self.pool.is_some() && v.len() > GELU_CHUNK {
            self.run(|| v.par_chunks_mut(GELU_CHUNK).for_each(gelu_chunk));
        } else {
            for c in v.chunks_mut(GELU_CHUNK) {
                gelu_chunk(c);
            }
        }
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
        // Inside the pool, every parallel step below starts from a worker.
        self.run(|| self.forward_rows(memory, memory_len, rows, remember))
    }

    fn forward_rows(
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
            // The remembered keys transposed per head: element `i` of key `p`
            // of head `hh` at `(hh * hd + i) * memory_len + p`, so one pass
            // over `i` updates the sums of every remembered key.
            let mut mem_kt = vec![0.0f32; memory_len * e];
            for (p, k) in mem_k.chunks_exact(e).enumerate() {
                for (c, v) in k.iter().enumerate() {
                    mem_kt[c * memory_len + p] = *v;
                }
            }
            // One attention output per (row, head).
            let mut attn = vec![0.0f32; n * e];
            let ctx = Attend {
                qkv: &qkv,
                mem_kt: &mem_kt,
                mem_v,
                rows,
                memory_len,
                embd: e,
                head_dim: hd,
                scale,
            };
            let kernel = self.kernel;
            let one = |c: usize, out: &mut [f32]| ctx.one(kernel, c / d.heads, c % d.heads, out);
            let work = n * d.heads * (memory_len + n) * hd;
            if self.pool.is_some() && work >= 1 << 16 {
                self.run(|| {
                    attn.par_chunks_mut(hd)
                        .enumerate()
                        .for_each(|(c, out)| one(c, out));
                });
            } else {
                for (c, out) in attn.chunks_mut(hd).enumerate() {
                    one(c, out);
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
            self.gelu_all(&mut u);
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
        self.run(|| self.log_probs_rows(hidden, picks))
    }

    fn log_probs_rows(&self, hidden: &[f32], picks: &[Vec<u32>]) -> Vec<Vec<f32>> {
        let rows = picks.len();
        let h = self.layer_norm(hidden, &self.final_ln, rows);
        let logits = self.project(&self.head, &h, rows);
        let v = self.dims.vocab;
        // One row's log-sum-exp is computed by one worker, in vocabulary order.
        let pick = |(r, want): (usize, &Vec<u32>)| -> Vec<f32> {
            let row = &logits[r * v..(r + 1) * v];
            let top = row.iter().fold(f32::NEG_INFINITY, |m, x| m.max(*x));
            let mut total = 0.0f32;
            for x in row {
                total = total + libm::expf(*x - top);
            }
            let norm = top + libm::logf(total);
            want.iter().map(|&id| row[id as usize] - norm).collect()
        };
        if self.pool.is_some() && rows > 1 {
            self.run(|| picks.par_iter().enumerate().map(pick).collect())
        } else {
            picks.iter().enumerate().map(pick).collect()
        }
    }
}

/// Quantizes one activation row to int8 and returns its scale.
///
/// The scale is `peak / 127` from this row's largest magnitude alone, so a
/// row's values never depend on other rows (tokens per call, trie shape,
/// threads or cache state). Each value is `x[i] / scale` rounded to the
/// nearest integer, halves away from zero, and kept in −127..=127 (never
/// −128): the quotient is truncated toward zero, the dropped fraction
/// (exact: `y − trunc(y)` for `|y| < 2^23`) is compared with ±0.5, and the
/// result steps one away from zero when it reaches it. A row with no nonzero
/// value has scale 0 and all-zero values. The largest magnitude is taken over
/// eight interleaved partial maxima, which gives the same value as one
/// sequential maximum (the maximum of a set does not depend on the order).
pub fn quantize_row(x: &[f32], q: &mut [i8]) -> f32 {
    quantize_row_any(x, q)
}

/// [`quantize_row`] of each group of `size` values of `x` in turn, the
/// scales into `s`.
fn quantize_groups(x: &[f32], q: &mut [i8], s: &mut [f32], size: usize) {
    quantize_groups_any(x, q, s, size)
}

/// [`quantize_groups`] with AVX2, eight values at a time when `size` is a
/// multiple of 8: the same operations per element (absolute value, maximum,
/// `x / scale`, truncation, the ±0.5 step and the clamp). A group whose scale
/// is not a finite normal number or that holds a NaN goes through the scalar
/// code instead, so every group gives exactly [`quantize_row`]'s values.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn quantize_groups_avx2(x: &[f32], q: &mut [i8], s: &mut [f32], size: usize) {
    use std::arch::x86_64::*;
    if !size.is_multiple_of(LANES) {
        quantize_groups_any(x, q, s, size);
        return;
    }
    let abs = _mm256_castsi256_ps(_mm256_set1_epi32(0x7fff_ffff));
    for ((x, q), s) in x
        .chunks_exact(size)
        .zip(q.chunks_exact_mut(size))
        .zip(s.iter_mut())
    {
        let mut m = _mm256_setzero_ps();
        let mut nan = 0;
        for c in x.chunks_exact(LANES) {
            // SAFETY: `c` holds 8 f32.
            let v = unsafe { _mm256_loadu_ps(c.as_ptr()) };
            nan |= _mm256_movemask_ps(_mm256_cmp_ps::<_CMP_UNORD_Q>(v, v));
            // `a > m ? a : m`, as the scalar maximum.
            m = _mm256_max_ps(_mm256_and_ps(v, abs), m);
        }
        let mut lane = [0.0f32; LANES];
        // SAFETY: `lane` holds 8 f32.
        unsafe { _mm256_storeu_ps(lane.as_mut_ptr(), m) };
        let mut peak = 0.0f32;
        for l in lane {
            peak = if l > peak { l } else { peak };
        }
        let scale = peak / 127.0;
        if nan != 0 || peak == 0.0 || !(f32::MIN_POSITIVE..=f32::MAX).contains(&scale) {
            *s = quantize_row_any(x, q);
            continue;
        }
        *s = scale;
        let sv = _mm256_set1_ps(scale);
        let half = _mm256_set1_ps(0.5);
        let neg_half = _mm256_set1_ps(-0.5);
        let (lo, hi) = (_mm256_set1_epi32(-127), _mm256_set1_epi32(127));
        for (c, d) in x.chunks_exact(LANES).zip(q.chunks_exact_mut(LANES)) {
            // SAFETY: `c` holds 8 f32.
            let v = unsafe { _mm256_loadu_ps(c.as_ptr()) };
            let y = _mm256_div_ps(v, sv);
            let t = _mm256_cvttps_epi32(y);
            let f = _mm256_sub_ps(y, _mm256_cvtepi32_ps(t));
            let up = _mm256_castps_si256(_mm256_cmp_ps::<_CMP_GE_OQ>(f, half));
            let down = _mm256_castps_si256(_mm256_cmp_ps::<_CMP_LE_OQ>(f, neg_half));
            // A true mask is −1: t − up + down.
            let r = _mm256_add_epi32(_mm256_sub_epi32(t, up), down);
            let r = _mm256_min_epi32(_mm256_max_epi32(r, lo), hi);
            let mut out = [0i32; LANES];
            // SAFETY: `out` holds 8 i32.
            unsafe { _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, r) };
            for (d, o) in d.iter_mut().zip(out) {
                *d = o as i8;
            }
        }
    }
}

#[inline(always)]
fn quantize_groups_any(x: &[f32], q: &mut [i8], s: &mut [f32], size: usize) {
    for ((x, q), s) in x
        .chunks_exact(size)
        .zip(q.chunks_exact_mut(size))
        .zip(s.iter_mut())
    {
        *s = quantize_row_any(x, q);
    }
}

#[inline(always)]
fn quantize_row_any(x: &[f32], q: &mut [i8]) -> f32 {
    debug_assert_eq!(x.len(), q.len());
    let mut lane = [0.0f32; LANES];
    let mut chunks = x.chunks_exact(LANES);
    for c in &mut chunks {
        for (l, &v) in lane.iter_mut().zip(c) {
            let a = if v < 0.0 { -v } else { v };
            *l = if a > *l { a } else { *l };
        }
    }
    for (l, &v) in lane.iter_mut().zip(chunks.remainder()) {
        let a = if v < 0.0 { -v } else { v };
        *l = if a > *l { a } else { *l };
    }
    let mut peak = 0.0f32;
    for l in lane {
        peak = if l > peak { l } else { peak };
    }
    if peak == 0.0 {
        q.fill(0);
        return 0.0;
    }
    let scale = peak / 127.0;
    for (d, &v) in q.iter_mut().zip(x) {
        let y = v / scale;
        let t = y as i32;
        let f = y - t as f32;
        let r = if f >= 0.5 {
            t + 1
        } else if f <= -0.5 {
            t - 1
        } else {
            t
        };
        *d = r.clamp(-127, 127) as i8;
    }
    scale
}

/// `gelu_new`: `0.5 · x · (1 + tanh(√(2/π) · (x + 0.044715 · x³)))`.
fn gelu(x: f32) -> f32 {
    0.5 * x * (1.0 + libm::tanhf(gelu_inner(x)))
}

/// The argument of `tanh` in [`gelu`].
#[inline]
fn gelu_inner(x: f32) -> f32 {
    const ROOT_TWO_OVER_PI: f32 = 0.797_884_6;
    ROOT_TWO_OVER_PI * (x + 0.044715 * (x * x * x))
}

/// Elements per [`gelu_chunk`] (indices fit in `u16`).
const GELU_CHUNK: usize = 8192;

/// [`gelu`] of every element of `v` (at most [`GELU_CHUNK`]), in place.
///
/// Each element's value is `gelu(v[i])`, the same operations whatever the
/// visiting order. The elements are visited grouped by the sign and exponent
/// of their `tanh` argument (a counting sort of their indices): neighbouring
/// arguments take the same branches inside `libm::tanhf`, so the branches are
/// predicted instead of following the data at random.
fn gelu_chunk(v: &mut [f32]) {
    debug_assert!(v.len() <= GELU_CHUNK);
    let group = |x: f32| (gelu_inner(x).to_bits() >> 23) as usize;
    let mut start = [0u16; 513];
    for &x in v.iter() {
        start[group(x) + 1] += 1;
    }
    for g in 1..start.len() {
        start[g] += start[g - 1];
    }
    let mut order = [0u16; GELU_CHUNK];
    for (i, &x) in v.iter().enumerate() {
        let g = group(x);
        order[start[g] as usize] = i as u16;
        start[g] += 1;
    }
    for &i in &order[..v.len()] {
        let i = i as usize;
        v[i] = gelu(v[i]);
    }
}
