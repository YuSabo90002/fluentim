//! Conversion call layer: `Converter::convert` proposes whole-reading candidates,
//! the scorer scores them, and each segment gets its top surface and confidence
//! (SYNTHESIS § 決定済み表記の保持, § 文節ごとの確信度の出し方, § 使う API の範囲).
//!
//! Only `Dictionary::open`, `Converter::new`, `configure(false, false)`,
//! `set_english_words(false, false)`, `convert`, `segment_candidates` and
//! `Dictionary::lookup` are called on the dictionary side. The scorer is one of two
//! backends ([`ScorerKind`]): sweet-zenz (`Zenz::load`/`prompt`/`score`) or fluentim's
//! own runtime (`fluentim_runtime::Runtime::load`/`score` and `fluentim_runtime::prompt`,
//! with [`Family::Context`] for the full, truncated and detect prompts and
//! [`Family::Homophone`] for the context-free homophone prompts). The model is one
//! instance scored serially in a fixed order.
//!
//! Length bound: when a scoring returns [`Scored::TooLong`] (own runtime only), the
//! judgment stops scoring and returns the draft conversion's segmentation with
//! [`Response::length_bound`] set; [`crate::hold_reasons`] then holds every segment.
//!
//! The scoring memo, the segment candidates and the homophone gaps are kept in
//! least-recently-used maps capped by [`MEMO_CAP`], [`SEGMENT_CANDS_CAP`] and
//! [`HOMOPHONE_CAP`]; an evicted entry is recomputed to the same value.
//!
//! Order of the scoring calls in one `judge`: the full reading (two `score` calls on
//! the same prompt: the filtered n-best to fix the zenz top, then the n-best plus the
//! segment insertions into that top — the values come from the second call only;
//! user ruling 2026-11-27), then each truncated reading in ascending cut order (two
//! calls each, same rule), then the homophone readings in segment order, then the
//! unconstrained `detect` scoring.

use std::collections::HashMap;
use std::hash::Hash;
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use fluentim_runtime::{Family, Kernel, Runtime, Scored};
use sweet_engine::{Conversion, Converter, Dictionary};
use sweet_zenz::Zenz;

use crate::logic::{self, Cand};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SpanCandidate {
    pub start: usize,
    pub end: usize,
    pub surface: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedSpan {
    pub end: usize,
    pub surface: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub left_context: &'a str,
    pub reading: &'a str,
    pub fixed: &'a [FixedSpan],
    pub right_context: usize,
    pub detect: bool,
    /// Where the reading is cut for the truncated judgment. `None`: each judged segment
    /// `i` is judged on the reading cut at the end of engine segment
    /// `min(i + right_context, n - 1)`. `Some(c)`: `right_context` is unused;
    /// judged segments ending at or before `c` take their surface, margin, agree and
    /// candidates from the judgment of `reading[..c]` (the full judgment when
    /// `c == reading.len()`), the others from the full judgment. `c` must satisfy
    /// `0 < c <= reading.len()` on a character boundary, or the judgment fails.
    pub cut: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SegmentView {
    pub start: usize,
    pub end: usize,
    pub reading: String,
    pub surface: String,
    pub margin: f64,
    pub agree: bool,
    pub homophone_gap: f64,
    pub unknown: bool,
    pub candidates: Vec<SpanCandidate>,
    pub unconstrained_differs: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Response {
    pub segments: Vec<SegmentView>,
    pub draft: Vec<SpanCandidate>,
    pub fallback_used: bool,
    pub surviving_candidates: usize,
    pub memo: bool,
    pub elapsed: Duration,
    /// True when a scoring of this judgment returned [`Scored::TooLong`]: the segments
    /// follow the draft conversion and their margins and gaps are not judged.
    pub length_bound: bool,
}

/// Which scorer an [`Engine`] uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScorerKind {
    /// The sweet-zenz scorer (`sweet_zenz::Zenz`).
    SweetZenz,
    /// fluentim's own runtime (`fluentim_runtime::Runtime`).
    Own,
}

impl ScorerKind {
    /// The scorer [`Engine::load`] uses.
    pub const DEFAULT: ScorerKind = ScorerKind::Own;

    /// `sweet-zenz` or `own`.
    pub fn key(self) -> &'static str {
        match self {
            ScorerKind::SweetZenz => "sweet-zenz",
            ScorerKind::Own => "own",
        }
    }

    /// The scorer whose [`key`](Self::key) is `s`.
    pub fn parse(s: &str) -> Option<ScorerKind> {
        match s {
            "sweet-zenz" => Some(ScorerKind::SweetZenz),
            "own" => Some(ScorerKind::Own),
            _ => None,
        }
    }
}

/// One scorer call actually made (see [`Engine::set_score_log`]).
#[derive(Clone, Debug, PartialEq)]
pub struct ScoreCall {
    pub family: Family,
    pub prompt: String,
    pub candidates: Vec<String>,
    pub scored: Scored,
}

/// Re-scores the `calls` of an own-runtime score log on the sweet-zenz scorer loaded
/// from `model`, in call order, for the evaluation's `--score-delta` (removed with
/// sweet-zenz). The own prompt is the sweet-zenz prompt byte for byte. `None` for a
/// [`Scored::TooLong`] entry, which is not scored.
pub fn sweet_zenz_scores(model: &Path, calls: &[ScoreCall]) -> anyhow::Result<Vec<Option<Vec<f32>>>> {
    let z = Zenz::load(model).with_context(|| format!("zenz モデルを読めません: {}", model.display()))?;
    Ok(calls
        .iter()
        .map(|c| match c.scored {
            Scored::Scores(_) => Some(z.score(&c.prompt, &c.candidates)),
            Scored::TooLong { .. } => None,
        })
        .collect())
}

/// Most scorings the memo keeps.
pub const MEMO_CAP: usize = 4096;
/// Most readings whose segment candidates are kept.
pub const SEGMENT_CANDS_CAP: usize = 4096;
/// Most readings whose homophone gap is kept.
pub const HOMOPHONE_CAP: usize = 4096;

/// A map keeping at most `cap` entries; inserting into a full map evicts the least
/// recently used entry (looked up or inserted longest ago).
struct Lru<K, V> {
    cap: usize,
    clock: u64,
    map: HashMap<K, (V, u64)>,
}

impl<K: Hash + Eq + Clone, V> Lru<K, V> {
    fn new(cap: usize) -> Lru<K, V> {
        Lru { cap: cap.max(1), clock: 0, map: HashMap::new() }
    }

    fn get<Q>(&mut self, k: &Q) -> Option<&V>
    where
        K: std::borrow::Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.clock += 1;
        let clock = self.clock;
        self.map.get_mut(k).map(|e| {
            e.1 = clock;
            &e.0
        })
    }

    fn insert(&mut self, k: K, v: V) {
        self.clock += 1;
        if !self.map.contains_key(&k) && self.map.len() >= self.cap {
            let oldest = self.map.iter().min_by_key(|(_, e)| e.1).map(|(k, _)| k.clone());
            if let Some(old) = oldest {
                self.map.remove(&old);
            }
        }
        self.map.insert(k, (v, self.clock));
    }

    fn clear(&mut self) {
        self.map.clear();
    }
}

enum Backend {
    SweetZenz(Zenz),
    Own(Runtime),
}

pub trait Judge {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response>;
    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>>;

    /// [`Judge::judge`] with English spellings as candidates of their spans of
    /// `req.reading` (byte ranges on character boundaries, ascending, non-overlapping;
    /// ASCII surfaces as typed). Empty `spellings` means the same as `judge`. The
    /// default ignores `spellings`, so other implementations keep their behavior.
    fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        let _ = spellings;
        self.judge(req)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineOptions {
    pub nbest: usize,
    pub segment_k: usize,
}

impl Default for EngineOptions {
    /// n-best 10 and 5 segment candidates (SYNTHESIS defaults).
    fn default() -> Self {
        EngineOptions { nbest: 10, segment_k: 5 }
    }
}

/// Running counters of an [`Engine`] (for tests and the calibration spike).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EngineStats {
    /// `Zenz::score` calls actually made (memo hits excluded).
    pub score_calls: usize,
    /// Scorings answered from the memo.
    pub memo_hits: usize,
    /// Segments judged on a truncated reading.
    pub truncated_judged: usize,
    /// Of those, segments whose span was absent from the truncated zenz top
    /// (treated as no confidence: margin 0, agree false).
    pub truncated_missing: usize,
    /// Judgments (full or truncated) that needed the replacement fallback.
    pub fallbacks: usize,
    /// `convert` candidates dropped because their segments did not cover the reading.
    pub uncovered_dropped: usize,
    /// Time of the last `detect` scoring (not part of `Response::elapsed`).
    pub last_detect: Duration,
}

/// One judgment on one reading (full or truncated).
struct Decision {
    /// Candidates of the second scoring: filtered n-best, then insertions.
    cands: Vec<Cand>,
    scores: Vec<f64>,
    top: usize,
    /// `convert` candidate 0 of this reading (with its boundaries, before filtering).
    draft: Cand,
    fallback_used: bool,
    surviving: usize,
}

pub struct Engine {
    converter: Converter,
    backend: Backend,
    opts: EngineOptions,
    memo_on: bool,
    memo: Lru<(String, Vec<String>), Scored>,
    segment_cands: Lru<String, Vec<String>>,
    homophone: Lru<String, f64>,
    stats: EngineStats,
    score_log: Option<Vec<ScoreCall>>,
    /// Set when a scoring of the current judgment returned [`Scored::TooLong`].
    too_long: bool,
}

impl Engine {
    /// Opens the system dictionary at `dict` and the zenz model at `model` (a Hugging
    /// Face style directory or a `.swz` file) with the [`ScorerKind::DEFAULT`] scorer.
    /// The caller finds the assets; this crate does not search for them.
    pub fn load(dict: &Path, model: &Path, opts: EngineOptions) -> anyhow::Result<Engine> {
        Engine::load_with(dict, model, opts, ScorerKind::DEFAULT, fluentim_runtime::Options::default())
    }

    /// [`Engine::load`] with the scorer `scorer`. `runtime` sets up the own runtime
    /// (`model` must then be a Hugging Face style directory); it is ignored for
    /// [`ScorerKind::SweetZenz`].
    pub fn load_with(
        dict: &Path,
        model: &Path,
        opts: EngineOptions,
        scorer: ScorerKind,
        runtime: fluentim_runtime::Options,
    ) -> anyhow::Result<Engine> {
        let d = Dictionary::open(dict).with_context(|| format!("system.dict を開けません: {}", dict.display()))?;
        let converter = Converter::new(d);
        converter.configure(false, false);
        converter.set_english_words(false, false);
        let backend = match scorer {
            ScorerKind::SweetZenz => Backend::SweetZenz(
                Zenz::load(model).with_context(|| format!("zenz モデルを読めません: {}", model.display()))?,
            ),
            ScorerKind::Own => Backend::Own(
                Runtime::load(model, runtime).with_context(|| format!("zenz モデルを読めません: {}", model.display()))?,
            ),
        };
        Ok(Engine {
            converter,
            backend,
            opts: EngineOptions { nbest: opts.nbest.max(1), segment_k: opts.segment_k },
            memo_on: false,
            memo: Lru::new(MEMO_CAP),
            segment_cands: Lru::new(SEGMENT_CANDS_CAP),
            homophone: Lru::new(HOMOPHONE_CAP),
            stats: EngineStats::default(),
            score_log: None,
            too_long: false,
        })
    }

    /// The scorer in use.
    pub fn scorer(&self) -> ScorerKind {
        match self.backend {
            Backend::SweetZenz(_) => ScorerKind::SweetZenz,
            Backend::Own(_) => ScorerKind::Own,
        }
    }

    /// The own runtime's kernel; `None` for sweet-zenz.
    pub fn kernel(&self) -> Option<Kernel> {
        match &self.backend {
            Backend::SweetZenz(_) => None,
            Backend::Own(rt) => Some(rt.kernel()),
        }
    }

    /// Turns the score log on or off (off by default). While on, every scorer call
    /// actually made (memo hits excluded) is recorded in call order. Turning it off
    /// clears it.
    pub fn set_score_log(&mut self, on: bool) {
        self.score_log = if on { Some(self.score_log.take().unwrap_or_default()) } else { None };
    }

    /// The recorded scorer calls, in call order; the log is emptied.
    pub fn take_score_log(&mut self) -> Vec<ScoreCall> {
        self.score_log.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// Turns the scoring memo on or off. The memo caches scores by (prompt, candidate
    /// list); only threshold sweeps use it. Turning it off clears it.
    pub fn set_memo(&mut self, on: bool) {
        self.memo_on = on;
        if !on {
            self.memo.clear();
        }
    }

    pub fn stats(&self) -> EngineStats {
        self.stats
    }

    pub fn converter(&self) -> &Converter {
        &self.converter
    }

    pub fn options(&self) -> EngineOptions {
        self.opts
    }

    /// The conversion prompt of the scorer in use.
    fn prompt(&self, reading: &str, left_context: &str) -> String {
        match self.backend {
            Backend::SweetZenz(_) => Zenz::prompt(reading, left_context),
            Backend::Own(_) => fluentim_runtime::prompt(reading, left_context),
        }
    }

    /// Scores `cands` after `prompt`. A [`Scored::TooLong`] sets the judgment's length
    /// bound and gives zeros (the values are not used).
    fn score(&mut self, family: Family, prompt: &str, cands: &[String]) -> Vec<f64> {
        let scored = if self.memo_on {
            let key = (prompt.to_string(), cands.to_vec());
            match self.memo.get(&key) {
                Some(v) => {
                    self.stats.memo_hits += 1;
                    v.clone()
                }
                None => {
                    let v = self.call_scorer(family, prompt, cands);
                    self.memo.insert(key, v.clone());
                    v
                }
            }
        } else {
            self.call_scorer(family, prompt, cands)
        };
        match scored {
            Scored::Scores(v) => v.iter().map(|&x| f64::from(x)).collect(),
            Scored::TooLong { .. } => {
                self.too_long = true;
                vec![0.0; cands.len()]
            }
        }
    }

    fn call_scorer(&mut self, family: Family, prompt: &str, cands: &[String]) -> Scored {
        self.stats.score_calls += 1;
        let scored = match &mut self.backend {
            Backend::SweetZenz(z) => Scored::Scores(z.score(prompt, cands)),
            Backend::Own(rt) => rt.score(family, prompt, cands),
        };
        if let Some(log) = &mut self.score_log {
            log.push(ScoreCall {
                family,
                prompt: prompt.to_string(),
                candidates: cands.to_vec(),
                scored: scored.clone(),
            });
        }
        scored
    }

    fn segment_candidates(&mut self, reading: &str) -> Vec<String> {
        if let Some(v) = self.segment_cands.get(reading) {
            return v.clone();
        }
        let v = self.converter.segment_candidates(reading, self.opts.segment_k);
        self.segment_cands.insert(reading.to_string(), v.clone());
        v
    }

    /// `convert` turned into candidates with byte positions. Candidates whose segments
    /// do not cover the reading are dropped; when nothing is left, the reading cut at
    /// the boundaries in hiragana stands in.
    fn convert(&mut self, reading: &str, boundaries: &[usize], n: usize) -> Vec<Cand> {
        let mut out = Vec::new();
        for (rank, conv) in self.converter.convert(reading, boundaries, n).iter().enumerate() {
            match to_cand(conv, rank) {
                Some(c) if logic::covers(&c.segs, reading.len()) && concat_readings(conv) == reading => out.push(c),
                _ => self.stats.uncovered_dropped += 1,
            }
        }
        if out.is_empty() {
            out.push(logic::hiragana_cand(reading, boundaries));
        }
        out
    }

    /// Candidates with a spelling written into its span: the filtered
    /// candidates holding the span as one segment get the spelling in that segment; for a
    /// spelling no candidate holds as one segment, the reading is converted with the
    /// span's two ends as extra boundaries and the span's segments become the spelling.
    fn spelled_cands(
        &mut self,
        reading: &str,
        boundaries: &[usize],
        decided: &[SpanCandidate],
        first: &[Cand],
        spellings: &[SpanCandidate],
    ) -> Vec<Cand> {
        let base = self.opts.nbest;
        let (mut out, missing) = logic::spelled(first, spellings, base);
        for k in missing {
            let sp = &spellings[k];
            let b = logic::boundaries_with(boundaries, sp);
            let conv = self.convert(reading, &b, self.opts.nbest);
            let kept = logic::constrain(&conv, decided, reading).cands;
            out.extend(kept.iter().filter_map(|c| logic::splice_spelling(c, sp, base + c.rank)));
        }
        out
    }

    /// Judges one reading: convert, filter by the decided spans, add the spelled
    /// candidates (none when `spellings` is empty), score them to fix the zenz top, insert
    /// segment candidates into that top, and score the union (same prompt) for the values.
    fn decide(
        &mut self,
        left_context: &str,
        reading: &str,
        boundaries: &[usize],
        decided: &[SpanCandidate],
        spellings: &[SpanCandidate],
    ) -> Decision {
        let nbest = self.convert(reading, boundaries, self.opts.nbest);
        let draft = nbest[0].clone();
        let constrained = logic::constrain(&nbest, decided, reading);
        if constrained.fallback_used {
            self.stats.fallbacks += 1;
        }
        let prompt = self.prompt(reading, left_context);

        let mut first = constrained.cands;
        if !spellings.is_empty() {
            let extra = self.spelled_cands(reading, boundaries, decided, &first, spellings);
            first = logic::union_dedup(first, extra);
        }
        let surfaces: Vec<String> = first.iter().map(Cand::surface).collect();
        let s1 = self.score(Family::Context, &prompt, &surfaces);
        let top1 = logic::pick_top_cands(&first, &s1).unwrap_or(0);

        let mask = logic::decided_mask(&first[top1].segs, decided);
        let targets: Vec<usize> = (0..mask.len()).filter(|&i| !mask[i]).collect();
        let alts: Vec<Vec<String>> = targets
            .iter()
            .map(|&i| {
                let s = &first[top1].segs[i];
                self.segment_candidates(&reading[s.start..s.end])
            })
            .collect();
        let inserted = logic::insertions(&first[top1], &targets, &alts, self.opts.nbest);
        let cands = logic::union_dedup(first, inserted);
        let surfaces: Vec<String> = cands.iter().map(Cand::surface).collect();
        let scores = self.score(Family::Context, &prompt, &surfaces);
        let top = logic::pick_top_cands(&cands, &scores).unwrap_or(0);
        Decision {
            cands,
            scores,
            top,
            draft,
            fallback_used: constrained.fallback_used,
            surviving: constrained.surviving,
        }
    }

    /// Homophone gap of a segment reading scored alone (no left context), memoized per
    /// reading (a length-bound scoring is not memoized).
    fn homophone_gap(&mut self, reading: &str) -> f64 {
        if let Some(&g) = self.homophone.get(reading) {
            return g;
        }
        let alts = self.segment_candidates(reading);
        let g = if alts.len() < 2 {
            f64::INFINITY
        } else {
            let was = std::mem::replace(&mut self.too_long, false);
            let prompt = self.prompt(reading, "");
            let scores = self.score(Family::Homophone, &prompt, &alts);
            let bound = self.too_long;
            self.too_long |= was;
            if bound {
                return f64::INFINITY;
            }
            logic::homophone_gap(&alts, &scores)
        };
        self.homophone.insert(reading.to_string(), g);
        g
    }

    /// The response of a length-bound judgment: the draft conversion's segmentation
    /// (decided spans in their decided surfaces), nothing judged.
    fn bound_response(&self, reading: &str, full: &Decision, decided: &[SpanCandidate], t0: Instant) -> Response {
        let layout = logic::replace_decided(&full.draft, decided, reading);
        let segments = layout
            .segs
            .iter()
            .zip(&layout.words)
            .map(|(seg, words)| {
                let seg_reading = reading[seg.start..seg.end].to_string();
                SegmentView {
                    start: seg.start,
                    end: seg.end,
                    unknown: self.unknown(words, &seg_reading),
                    reading: seg_reading,
                    surface: seg.surface.clone(),
                    margin: 0.0,
                    agree: false,
                    homophone_gap: f64::INFINITY,
                    candidates: logic::overlapping(&full.cands, seg.start, seg.end),
                    unconstrained_differs: None,
                }
            })
            .collect();
        Response {
            segments,
            draft: full.draft.segs.clone(),
            fallback_used: full.fallback_used,
            surviving_candidates: full.surviving,
            memo: self.memo_on,
            elapsed: t0.elapsed(),
            length_bound: true,
        }
    }

    /// True when some word reading of the segment has no dictionary headword.
    fn unknown(&self, words: &[String], segment_reading: &str) -> bool {
        let dict = self.converter.dictionary();
        if words.is_empty() {
            return dict.lookup(segment_reading).is_empty();
        }
        words.iter().any(|w| dict.lookup(w).is_empty())
    }
}

fn concat_readings(conv: &Conversion) -> String {
    conv.segments.iter().map(|s| s.reading.as_str()).collect()
}

fn to_cand(conv: &Conversion, rank: usize) -> Option<Cand> {
    let mut segs = Vec::with_capacity(conv.segments.len());
    let mut words = Vec::with_capacity(conv.segments.len());
    let mut pos = 0;
    for s in &conv.segments {
        if s.reading.is_empty() {
            return None;
        }
        segs.push(SpanCandidate { start: pos, end: pos + s.reading.len(), surface: s.surface.clone() });
        words.push(s.words.iter().map(|w| w.reading.clone()).collect());
        pos += s.reading.len();
    }
    Some(Cand { segs, words, rank })
}

impl Engine {
    /// The judgment of [`Judge::judge`] with `spellings` (already checked) as extra
    /// candidates; empty `spellings` is exactly `judge`.
    fn judge_with(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        let t0 = Instant::now();
        self.too_long = false;
        let reading = req.reading;
        if let Some(c) = req.cut {
            logic::check_cut(reading, c)?;
        }
        if reading.is_empty() {
            if !req.fixed.is_empty() {
                anyhow::bail!("読みが空なのに FixedSpan があります");
            }
            return Ok(Response {
                segments: Vec::new(),
                draft: Vec::new(),
                fallback_used: false,
                surviving_candidates: 0,
                memo: self.memo_on,
                elapsed: t0.elapsed(),
                length_bound: false,
            });
        }
        let (boundaries, decided) = logic::fixed_layout(req.fixed, reading)?;
        let spellings = logic::usable_spellings(spellings, &boundaries, &decided);

        // Full reading first: its zenz top fixes the segments and so the cuts.
        let full = self.decide(req.left_context, reading, &boundaries, &decided, &spellings);
        if self.too_long {
            return Ok(self.bound_response(reading, &full, &decided, t0));
        }
        let top = full.cands[full.top].clone();
        let mask = logic::decided_mask(&top.segs, &decided);
        let judged: Vec<bool> = mask.iter().map(|d| !d).collect();
        let cuts = match req.cut {
            None => logic::cut_points(&top.segs, &judged, req.right_context),
            Some(c) => logic::cut_points_at(&top.segs, &judged, c),
        };

        // Per segment: the deciding judgment (`None` = the full reading) and the index of
        // the same span in that judgment's top (`None` = absent from the truncated top).
        let mut decisions: Vec<Decision> = Vec::new();
        let mut source: Vec<(Option<usize>, Option<usize>)> = (0..top.segs.len()).map(|i| (None, Some(i))).collect();
        for (cut, members) in logic::group_cuts(&cuts) {
            if cut == reading.len() {
                continue;
            }
            let (b, d) = logic::truncate_layout(&boundaries, &decided, cut);
            let sp = logic::truncate_spellings(&spellings, cut);
            let dec = self.decide(req.left_context, &reading[..cut], &b, &d, &sp);
            let k = decisions.len();
            let tsegs = &dec.cands[dec.top].segs;
            for i in members {
                self.stats.truncated_judged += 1;
                let seg = &top.segs[i];
                let j = tsegs.iter().position(|t| t.start == seg.start && t.end == seg.end);
                if j.is_none() {
                    self.stats.truncated_missing += 1;
                }
                source[i] = (Some(k), j);
            }
            decisions.push(dec);
        }
        if self.too_long {
            return Ok(self.bound_response(reading, &full, &decided, t0));
        }

        let mut segments = Vec::with_capacity(top.segs.len());
        for (i, seg) in top.segs.iter().enumerate() {
            let seg_reading = reading[seg.start..seg.end].to_string();
            let (k, j) = source[i];
            let dec = k.map_or(&full, |k| &decisions[k]);
            let (surface, margin, agree, words, candidates) = match j {
                Some(j) => {
                    let t = &dec.cands[dec.top];
                    let s = &t.segs[j];
                    (
                        s.surface.clone(),
                        logic::margin(&dec.cands, &dec.scores, dec.top, j),
                        logic::agree(&dec.draft.segs, s),
                        t.words[j].clone(),
                        logic::overlapping(&dec.cands, seg.start, seg.end),
                    )
                }
                // Span absent from the truncated top: no confidence.
                None => (
                    seg.surface.clone(),
                    0.0,
                    false,
                    top.words[i].clone(),
                    logic::overlapping(&dec.cands, seg.start, seg.end),
                ),
            };
            let unknown = self.unknown(&words, &seg_reading);
            segments.push(SegmentView {
                start: seg.start,
                end: seg.end,
                reading: seg_reading,
                surface,
                margin,
                agree,
                homophone_gap: f64::INFINITY,
                unknown,
                candidates,
                unconstrained_differs: None,
            });
        }
        for s in &mut segments {
            s.homophone_gap = self.homophone_gap(&s.reading);
        }
        if self.too_long {
            return Ok(self.bound_response(reading, &full, &decided, t0));
        }
        let elapsed = t0.elapsed();

        if req.detect {
            let t1 = Instant::now();
            let nbest = self.convert(reading, &[], self.opts.nbest);
            let surfaces: Vec<String> = nbest.iter().map(Cand::surface).collect();
            let prompt = self.prompt(reading, req.left_context);
            let scores = self.score(Family::Context, &prompt, &surfaces);
            if self.too_long {
                return Ok(self.bound_response(reading, &full, &decided, t0));
            }
            let utop = &nbest[logic::pick_top_cands(&nbest, &scores).unwrap_or(0)];
            for s in &mut segments {
                let mine = SpanCandidate { start: s.start, end: s.end, surface: s.surface.clone() };
                s.unconstrained_differs = Some(!logic::has_span(&utop.segs, &mine));
            }
            self.stats.last_detect = t1.elapsed();
        }

        Ok(Response {
            segments,
            draft: full.draft.segs.clone(),
            fallback_used: full.fallback_used,
            surviving_candidates: full.surviving,
            memo: self.memo_on,
            elapsed,
            length_bound: false,
        })
    }
}

impl Judge for Engine {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.judge_with(req, &[])
    }

    /// Each spelling becomes a candidate of its span, scored by zenz with the other
    /// candidates; it reaches the `candidates` of the segments overlapping its span.
    /// Spellings overlapping a decided span or crossing a fixed boundary are not used.
    /// Malformed spans are an error.
    fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        logic::check_spellings(req.reading, spellings)?;
        self.judge_with(req, spellings)
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        if reading.is_empty() {
            return Ok(Vec::new());
        }
        Ok(self.convert(reading, &[], self.opts.nbest).swap_remove(0).segs)
    }
}
