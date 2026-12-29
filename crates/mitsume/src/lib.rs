//! fluentim-mitsume: the pinned Mitsume engine (mitsume-core and mitsume-ggml
//! with its ggml, pinned in `nix/mitsume.nix`) behind fluentim's converter
//! seam, shared by the evaluation and (from M008) the IME.
//!
//! [`Mitsume`] runs the CPU backend at exactly the requested ggml thread
//! count with the bundle's default quantisation and fusion settings, and
//! returns a conversion's whole candidates, the segments of the first one
//! with their full-span alternatives, and the pruned DAG's edge marginals.
//! Reading spans are Unicode scalar (char) indices of the reading, as Mitsume
//! gives them. The only conversion entry point is the pinned runtime's public
//! reading `GgmlRuntime::convert`; nothing here opens keys or feeds a user
//! lexicon. [`learn`] keeps what the user committed in the engine's histories
//! for local learning (issue #4); it reads and writes no file.
//!
//! [`judge`] holds `MitsumeJudge`, Mitsume behind the IME's `Judge` seam.
//! [`ime`] holds [`ImeJudge`], the IME's Mitsume judge with fixed spans,
//! English spellings and the length bound (INTENT E5, C9).

pub mod ime;
pub mod judge;
pub mod keys;
pub mod learn;
pub mod merge;

pub use ime::{ImeJudge, MarginalCounts, MarginalSource};

use std::path::Path;

use anyhow::{Context, bail};
use fluentim_rule::UserWord;
use mitsume_core::Conversion;
use mitsume_core::user_lexicon::{Entry, Kind, UserLexicon};
use mitsume_ggml::{DeviceMode, GgmlRuntime, RuntimeOptions};

/// The environment variable that would override Mitsume's ggml thread count.
pub const THREADS_ENV: &str = "MITSUME_GGML_THREADS";

/// The files a Mitsume bundle must have for [`Mitsume::open`]. An
/// `english.dat` beside them is loaded by `GgmlRuntime::open` when present,
/// but only the engine's keys conversion reads it, which this crate never
/// calls.
pub const BUNDLE_FILES: [&str; 4] = ["config.json", "vocab.json", "lexicon.dict", "model.safetensors"];

/// The fixed probe readings, (left context, reading): with and without
/// context, long readings, ー, っ, small kana and punctuation. Read by
/// `fluentim-mitsume-probe` (fluentim-eval) and `fluentim-parity-probe`
/// (fluentim-parity, whose Linux and Windows outputs are compared).
pub const PROBE_READINGS: [(&str, &str); 10] = [
    ("", "きょうはいいてんきですね"),
    ("今日は", "いいてんきですね"),
    ("", "こーひーをのみにいきませんか"),
    ("", "がっこうにいって、ともだちとあった。"),
    ("", "ちょっとまってください"),
    ("私は", "にほんごのにゅうりょくほうほうをけんきゅうしています"),
    ("", "しゅっぱつのじかんがちかづいてきたので、いそいでえきにむかった。"),
    ("", "ふぁいるをほぞんしますか？"),
    ("昨日の", "ぱーてぃーはたのしかったです"),
    ("", "きしゃのきしゃがきしゃできしゃした"),
];

/// The most ggml threads the IME gives Mitsume.
pub const IME_THREADS_MAX: usize = 8;

/// The IME's Mitsume thread count: `std::thread::available_parallelism()`
/// clamped to `1..=8` ([`IME_THREADS_MAX`]), 1 when unknown.
pub fn ime_threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, IME_THREADS_MAX)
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
    /// Whether the segment is an unknown word: `Some(true)` when every edge
    /// of its path is a pure passthrough fallback edge of the lattice (the
    /// engine's own `pass_only` rule, `kinds == KIND_PASS` and not a user
    /// word; an edge the conversion added after its lattice, such as a
    /// symbol, counts as one), `Some(false)` when an edge comes from the
    /// dictionary, numbers or Latin rules. Read from the public
    /// `Engine::user_lattice` ("`open` builds the same"); `None` when that
    /// lattice does not match the conversion's edges. Not part of the
    /// `result hash` ([`judge::hash_call`]).
    pub unknown: Option<bool>,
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
    /// `Conversion::fused_marginals` (exact post-LM forward-backward edge
    /// marginal) at this edge's index; `None` when the engine returned no
    /// fused marginals for the conversion. Not part of the `result hash`
    /// ([`judge::hash_call`]).
    pub fused_marginal: Option<f32>,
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

    /// Replaces the words the user registered (the engine's user lexicon). A
    /// word that stays keeps how often it was chosen since the IME started;
    /// that is not saved. One the engine refuses is left out.
    pub fn set_user_words(&mut self, words: &[UserWord]) {
        let old = self.rt.engine.user_lexicon();
        let mut new = UserLexicon::new();
        for word in words {
            let used = old.get(&word.reading, &word.surface);
            let _ = new.add(Entry {
                reading: word.reading.clone(),
                surface: word.surface.clone(),
                kind: if word.adjective { Kind::Adjective } else { Kind::Noun },
                count: used.map_or(0, |e| e.count),
                last_selected: used.and_then(|e| e.last_selected),
            });
        }
        self.rt.set_user_lexicon(new);
    }

    /// The runtime's backend summary (`GgmlRuntime::backend_summary`).
    pub fn backend(&self) -> String {
        self.rt.backend_summary()
    }

    /// Whether the runtime loaded an English lexicon (`english.dat` in the
    /// bundle). [`Mitsume::convert`] never uses it.
    pub fn has_english(&self) -> bool {
        self.rt.engine.english().is_some()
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
            let passthrough = PassThrough::new(&self.rt.engine, &conv, reading);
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
                let unknown = passthrough.all(&seg.edges);
                segments.push(MitsumeSegment { start, end, surface, alternatives, unknown });
            }
        }
        Ok(Converted { candidates, segments, dag })
    }
}

/// Which lattice edges of a conversion are pure passthrough fallback edges,
/// from the public `Engine::user_lattice` of its reading (the lattice `open`
/// converts over, in the conversion's edge order); `None` when that lattice
/// does not match the conversion's own edges.
struct PassThrough(Option<Vec<bool>>);

impl PassThrough {
    fn new<B: mitsume_core::Backend>(engine: &mitsume_core::Engine<B>, conv: &Conversion, reading: &str) -> PassThrough {
        let (_, edges, user) = engine.user_lattice(reading);
        let same = edges.len() == user.len()
            && edges.iter().enumerate().all(|(i, e)| {
                let (s, t, surface) = conv.lattice_edge_info(i as u32);
                (s, t, surface) == (usize::from(e.start), usize::from(e.end), e.surface.as_str())
            });
        PassThrough(same.then(|| {
            edges.iter().zip(&user).map(|(e, &u)| !u && e.kinds == mitsume_core::lexicon::KIND_PASS).collect()
        }))
    }

    /// Whether every edge of `path` is a passthrough edge; an edge after the
    /// lattice (added by the conversion) counts as one.
    fn all(&self, path: &[u32]) -> Option<bool> {
        let pass = self.0.as_ref()?;
        Some(path.iter().all(|&e| pass.get(e as usize).copied().unwrap_or(true)))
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
    let fused = conv.fused_marginals();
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
                fused_marginal: fused.map(|f| f.get(i).copied().unwrap_or(f32::NAN)),
            }
        })
        .collect()
}

#[allow(dead_code)]
fn assert_send() {
    fn is_send<T: Send>() {}
    is_send::<Mitsume>();
}
