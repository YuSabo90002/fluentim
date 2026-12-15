//! Mitsume (mitsume-engine with ggml, pinned in `nix/mitsume.nix`) inside the
//! evaluation only (INTENT C1): never in the IME, the C ABI or `.#fluentim`.
//!
//! [`Mitsume`] runs the CPU backend at exactly the requested ggml thread
//! count with the bundle's default quantisation and fusion settings, and
//! returns a conversion's whole candidates, the segments of the first one
//! with their full-span alternatives, and the pruned DAG's edge marginals.
//! Reading spans are Unicode scalar (char) indices of the reading, as Mitsume
//! gives them.

use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use mitsume_core::Conversion;
use mitsume_ggml::{DeviceMode, GgmlRuntime, RuntimeOptions};

/// The environment variable that would override Mitsume's ggml thread count.
pub const THREADS_ENV: &str = "MITSUME_GGML_THREADS";

/// The files of a Mitsume bundle that [`Mitsume::open`] reads (`english.dat`
/// is not used).
pub const BUNDLE_FILES: [&str; 4] = ["config.json", "vocab.json", "lexicon.dict", "model.safetensors"];

/// The mitsume-v1-nano bundle baked into `.#eval`; `None` in other builds.
pub fn default_bundle_dir() -> Option<PathBuf> {
    option_env!("FLUENTIM_EVAL_MITSUME_DIR").map(PathBuf::from)
}

/// The pinned mitsume-engine commit (40 hex) baked into `.#eval`; `"unknown"`
/// in other builds.
pub fn engine_commit() -> &'static str {
    option_env!("FLUENTIM_EVAL_MITSUME_ENGINE").unwrap_or("unknown")
}

/// The pinned mitsume-v1-nano revision (40 hex) baked into `.#eval`;
/// `"unknown"` in other builds.
pub fn model_revision() -> &'static str {
    option_env!("FLUENTIM_EVAL_MITSUME_MODEL").unwrap_or("unknown")
}

// ggml's CPU feature queries (ggml-cpu.c): each reports whether ggml was
// compiled with that instruction set.
#[cfg(target_arch = "x86_64")]
unsafe extern "C" {
    fn ggml_cpu_has_avx() -> std::ffi::c_int;
    fn ggml_cpu_has_avx2() -> std::ffi::c_int;
    fn ggml_cpu_has_avx512() -> std::ffi::c_int;
    fn ggml_cpu_has_f16c() -> std::ffi::c_int;
    fn ggml_cpu_has_fma() -> std::ffi::c_int;
}

/// The ggml CPU features compiled in and available on this CPU, lowercase,
/// in a fixed order (`avx`, `avx2`, `avx512f`, `f16c`, `fma`).
pub fn cpu_features() -> Vec<&'static str> {
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: the functions take no arguments and only return constants.
        let compiled = unsafe {
            [
                ("avx", ggml_cpu_has_avx() != 0, std::arch::is_x86_feature_detected!("avx")),
                ("avx2", ggml_cpu_has_avx2() != 0, std::arch::is_x86_feature_detected!("avx2")),
                ("avx512f", ggml_cpu_has_avx512() != 0, std::arch::is_x86_feature_detected!("avx512f")),
                ("f16c", ggml_cpu_has_f16c() != 0, std::arch::is_x86_feature_detected!("f16c")),
                ("fma", ggml_cpu_has_fma() != 0, std::arch::is_x86_feature_detected!("fma")),
            ]
        };
        compiled.iter().filter(|(_, built, here)| *built && *here).map(|(name, _, _)| *name).collect()
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        Vec::new()
    }
}

/// One conversion's result.
#[derive(Clone, Debug, PartialEq)]
pub struct Converted {
    /// Up to `k` whole-reading candidates, best first, with their scores.
    pub candidates: Vec<(String, f32)>,
    /// The segments of candidate 0 in reading order (empty without a
    /// candidate).
    pub segments: Vec<MitsumeSegment>,
    /// Every edge of the pruned DAG in stored order (empty when none).
    pub dag: Vec<DagEdge>,
}

/// A segment of the first candidate.
#[derive(Clone, Debug, PartialEq)]
pub struct MitsumeSegment {
    /// Reading span, in char indices of the reading.
    pub start: usize,
    pub end: usize,
    /// The segment's text in candidate 0.
    pub surface: String,
    /// The segment's full-span candidates (`Engine::segment_candidates` with
    /// the same `k`, the neighbouring segments as they are), best first, with
    /// their scores; no partial candidate and no candidate with an empty path.
    pub alternatives: Vec<(String, f32)>,
}

/// An edge of the pruned DAG.
#[derive(Clone, Debug, PartialEq)]
pub struct DagEdge {
    /// Reading span, in char indices of the reading (`Conversion::edge_info`).
    pub start: usize,
    pub end: usize,
    pub surface: String,
    /// `PrunedDag.marginals` (softened CRF marginal).
    pub marginal: f32,
    /// `PrunedDag.attn_marginals` (sharp CRF marginal).
    pub attn_marginal: f32,
}

/// A loaded Mitsume runtime (CPU, fixed thread count).
pub struct Mitsume {
    rt: GgmlRuntime,
}

impl Mitsume {
    /// Opens the bundle in `dir` on the CPU with exactly `threads` ggml
    /// threads. Refuses `threads == 0`, a set `MITSUME_GGML_THREADS` (it
    /// would override the count) and a bundle missing one of
    /// [`BUNDLE_FILES`].
    pub fn open(dir: &Path, threads: usize) -> anyhow::Result<Mitsume> {
        if threads == 0 {
            bail!("Mitsume needs at least one thread (threads == 0)");
        }
        let n_threads = i32::try_from(threads).context("Mitsume thread count too large")?;
        if std::env::var_os(THREADS_ENV).is_some() {
            bail!("{THREADS_ENV} is set; unset it so that the thread count stays {threads}");
        }
        for name in BUNDLE_FILES {
            let p = dir.join(name);
            if !p.is_file() {
                bail!("Mitsume bundle {} lacks {name}", dir.display());
            }
        }
        let opts = RuntimeOptions { device: DeviceMode::Cpu, n_threads, ..RuntimeOptions::default() };
        let rt = GgmlRuntime::open(dir, opts)
            .map_err(anyhow::Error::msg)
            .with_context(|| format!("cannot open the Mitsume bundle {}", dir.display()))?;
        Ok(Mitsume { rt })
    }

    /// The runtime's backend summary (`GgmlRuntime::backend_summary`).
    pub fn backend(&self) -> String {
        self.rt.backend_summary()
    }

    /// Converts `reading` (hiragana, as the IME composes it) after the
    /// committed left text `context` (may be empty), keeping up to `k` whole
    /// candidates.
    pub fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted> {
        let (cands, mut conv) = self
            .rt
            .convert(context, reading, k)
            .map_err(anyhow::Error::msg)
            .with_context(|| format!("Mitsume cannot convert {reading:?}"))?;
        let candidates: Vec<(String, f32)> = cands.iter().take(k).map(|c| (c.text.clone(), c.score)).collect();
        let dag = dag_edges(&conv);
        let mut segments = Vec::new();
        if let Some(first) = cands.first() {
            let parts = conv.path_segments(&first.path);
            // Edit candidate 0 so that `segment_candidates` sees its segments.
            set_segments(&mut conv, &cands)?;
            for (i, seg) in parts.iter().enumerate() {
                let (Some(&e0), Some(&e1)) = (seg.edges.first(), seg.edges.last()) else {
                    bail!("Mitsume segment {i} of {reading:?} has no edge");
                };
                let start = conv.edge_info(e0).0;
                let end = conv.edge_info(e1).1;
                let surface = conv.text(&seg.edges);
                let mut alternatives: Vec<(String, f32)> = self
                    .rt
                    .engine
                    .segment_candidates(&mut conv, i, k)
                    .map_err(|e| anyhow::anyhow!("Mitsume segment candidates of {reading:?} segment {i}: {e}"))?
                    .into_iter()
                    .filter(|c| !c.partial && !c.path.is_empty())
                    .map(|c| (c.text, c.score))
                    .collect();
                alternatives.sort_by(|a, b| b.1.total_cmp(&a.1));
                segments.push(MitsumeSegment { start, end, surface, alternatives });
            }
        }
        Ok(Converted { candidates, segments, dag })
    }
}

/// Starts editing candidate 0 of `conv`, after checking that the runtime's
/// candidate 0 is the conversion's (the LM fusion re-ranks the list).
fn set_segments(conv: &mut Conversion, cands: &[mitsume_core::Candidate]) -> anyhow::Result<()> {
    let index = conv
        .candidates()
        .iter()
        .position(|c| c.path == cands[0].path)
        .context("Mitsume's best candidate is not in the conversion's list")?;
    conv.split(index).map_err(|e| anyhow::anyhow!("Mitsume cannot split candidate {index}: {e}"))?;
    Ok(())
}

/// Every pruned-DAG edge of `conv` in stored order.
fn dag_edges(conv: &Conversion) -> Vec<DagEdge> {
    let Some(dag) = conv.pruned_dag() else {
        return Vec::new();
    };
    dag.edges
        .iter()
        .enumerate()
        .map(|(i, &e)| {
            let (start, end, surface) = conv.edge_info(e);
            DagEdge {
                start,
                end,
                surface: surface.to_string(),
                marginal: dag.marginals.get(i).copied().unwrap_or(f32::NAN),
                attn_marginal: dag.attn_marginals.get(i).copied().unwrap_or(f32::NAN),
            }
        })
        .collect()
}

#[allow(dead_code)]
fn assert_send() {
    fn is_send<T: Send>() {}
    is_send::<Mitsume>();
}
