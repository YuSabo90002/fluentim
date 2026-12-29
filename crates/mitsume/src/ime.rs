//! [`ImeJudge`]: Mitsume behind the IME's [`Judge`] seam with the IME's
//! edit-mode fixed spans and English spellings (INTENT E5 as corrected by C9).
//!
//! A request is split into pieces at every fixed end and at both ends of every
//! usable spelling (`logic::check_spellings`, `logic::usable_spellings`,
//! `logic::truncate_spellings`: a spelling crossing a fixed boundary or
//! overlapping a decided span is not used, the fixed layout wins):
//!
//! - a decided fixed span (`surface: Some`) is one segment with that surface,
//!   margin `f64::INFINITY` and the one candidate `[surface]`;
//! - a spelling is one segment whose surface is the spelling as typed (case
//!   kept, decided by fluentim's SCOWL classification, never by Mitsume); its
//!   candidates are the spelling first, then the whole candidates Mitsume gives
//!   when the spelling's kana is converted as its own stretch with the same
//!   left context, so Ctrl+J on a word readable both ways still lists kana;
//!   its margin is the top-1/top-2 score gap of those Mitsume candidates
//!   (`f64::INFINITY` with fewer than two), except a trailing spelling
//!   (`end == reading.len()`, the English word still being typed), whose
//!   margin is `0.0` so the threshold holds it until Space, punctuation or
//!   Enter flushes it (owner ruling 2026-12-16; its `homophone_gap` stays
//!   `f64::INFINITY`);
//! - every other stretch (a `surface: None` span is a hard boundary) is
//!   converted with [`Mitsume::convert`] after the request's left context plus
//!   the surfaces before it (decided surfaces, spellings as typed, candidate 0
//!   of the earlier stretches), and its segments become [`SegmentView`]s as
//!   [`judge::segment_views_by`] gives them with [`MitsumeConfidence::Gap`],
//!   moved to byte offsets of the whole reading.
//!
//! Every segment has `agree == true` and `unconstrained_differs == None` (the
//! disagreement hold condition is dropped, SYNTHESIS § Hold conditions);
//! `unknown` is the segment's Mitsume unknown-word signal when
//! [`CARRY_UNKNOWN_WORD`] is true.
//!
//! Homophone gap (owner ruling 2026-12-16, the homophone hold carried onto
//! Mitsume): the last segment of the whole reading, when it comes from a
//! converted stretch, gets the context-free gap of Mitsume's candidates for
//! its reading alone — `logic::homophone_gap` over the candidates of
//! `Mitsume::convert("", segment reading, K)` (the previous converter's definition, a
//! segment reading scored alone, with Mitsume's list in place of zenz). That
//! extra conversion runs on every such request, after the stretch
//! conversions, and is counted and hashed like them. Every other segment, a
//! decided span, a spelling and every segment of a length-bound response
//! keep `f64::INFINITY`.
//!
//! Length bound: a stretch longer than the pruner admits (`max_tokens` of the
//! bundle's `config.json` minus `<bos>`, `<sep>` and `<eos>`, the left context
//! shrinking first) is not converted; the response is then the hiragana
//! segmentation (one segment per piece, decided spans and spellings as
//! above) with `length_bound == true`, and nothing is converted.
//!
//! Marginal statistic (M010, `SegmentView.marginal`, read only under the
//! marginal judgment): a stretch segment gets the statistic of its matched
//! pruned-DAG edge ([`judge::match_statistic`]): the fused marginal under
//! [`MarginalSource::Fused`] (the default), or `attn_marginal` when that
//! conversion has no fused marginals (counted as an attn fallback) and always
//! under [`MarginalSource::Attn`]; a segment without a matching edge gets 0.0
//! and is counted as unmatched. A decided span gets 1.0, a trailing spelling
//! 0.0 (the forced hold), a non-trailing spelling 1.0 (SCOWL decides its
//! surface, so no DAG edge can match it), a hiragana stretch without a
//! Mitsume candidate 0.0, and every segment of a length-bound response 0.0.
//! The statistic is not hashed, and it changes no margin, homophone gap,
//! conversion or hash; [`ImeJudge::take_marginal_counts`] reports the counts.
//!
//! The only conversion entry point is [`Mitsume::convert`] (the pinned
//! engine's public reading conversion). `english.dat` is never read or
//! consulted here (INTENT E7, C9). Local learning (issue #4, [`crate::learn`]):
//! [`Judge::learn`] feeds what the user committed into the engine's confirmed
//! history and input history, in memory; the caller saves
//! [`Judge::take_learned`]. [`Judge::set_user_words`] lays the words the user
//! registered over the engine's lattice, with learning on or off.
//! Every conversion is counted and added to the running FNV-1a hash with
//! [`judge::hash_call`] in call order.

use std::path::Path;
use std::time::Duration;

use anyhow::{Context, bail};
use fluentim_rule::logic;
use fluentim_rule::{Commit, Judge, Learned, LearnedFiles, Request, Response, SegmentView, SpanCandidate, UserWord};

use crate::judge::{self, Fnv1a, K, MitsumeConfidence};
use crate::learn::Learner;
use crate::{Converted, Mitsume};

/// Whether `SegmentView.unknown` reflects Mitsume's unknown-word signal
/// (`MitsumeSegment.unknown == Some(true)`); `false` makes it always `false`.
/// `docs/m008-mitsume.md` records `unknown-word signal: yes`, and the E4 dev
/// rule dropped it (`unknown_word on Mitsume: dropped`: wrong-commit 3.06 %
/// with it against 3.05 % on the `unknown_word off` line of
/// `eval/baseline/m008-mitsume-dev-ablation.txt`).
pub const CARRY_UNKNOWN_WORD: bool = false;

/// Tokens the pruner adds around a reading: `<bos>`, `<sep>`, `<eos>`.
const SPECIAL_TOKENS: usize = 3;

/// Where a stretch segment's marginal statistic comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarginalSource {
    /// The engine's post-LM fused marginals; `attn_marginal` for a
    /// conversion without them (counted in [`MarginalCounts::attn_fallback`]).
    #[default]
    Fused,
    /// `attn_marginal` always.
    Attn,
}

/// The marginal statistic's counts since the last
/// [`ImeJudge::take_marginal_counts`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarginalCounts {
    /// Stretch conversions.
    pub conversions: u64,
    /// Of those, conversions without fused marginals.
    pub attn_fallback: u64,
    /// Stretch segments given a matched-or-unmatched statistic.
    pub segments: u64,
    /// Of those, segments without a matching DAG edge (statistic 0.0).
    pub unmatched: u64,
}

/// Mitsume for the IME: fixed spans, English spellings, length bound, a call
/// counter, the running `result hash` and the marginal statistic's source and
/// counts.
pub struct ImeJudge {
    engine: Mitsume,
    /// Longest stretch (in chars) the pruner admits.
    max_chars: usize,
    calls: u64,
    hash: Fnv1a,
    source: MarginalSource,
    counts: MarginalCounts,
    learner: Learner,
}

/// One piece of a request's reading (byte range of the whole reading).
enum Piece {
    /// A decided fixed span with its surface.
    Decided(SpanCandidate),
    /// A usable English spelling (its surface as typed).
    Spelling(SpanCandidate),
    /// A stretch Mitsume converts.
    Stretch(usize, usize),
}

/// The pruner's `max_tokens` from the bundle's `config.json`.
fn pruner_max_tokens(bundle: &Path) -> anyhow::Result<usize> {
    let path = bundle.join("config.json");
    let text = std::fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let cfg: serde_json::Value = serde_json::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))?;
    let n = cfg
        .get("pruner")
        .and_then(|p| p.get("max_tokens"))
        .and_then(serde_json::Value::as_u64)
        .with_context(|| format!("{} has no pruner.max_tokens", path.display()))?;
    let n = usize::try_from(n).context("pruner.max_tokens too large")?;
    anyhow::ensure!(n > SPECIAL_TOKENS, "{} pruner.max_tokens {n} leaves no room for a reading", path.display());
    Ok(n)
}

impl ImeJudge {
    /// Opens the bundle in `bundle` at `threads` ggml threads ([`Mitsume::open`])
    /// and reads the pruner's sequence limit. Converts nothing.
    pub fn open(bundle: &Path, threads: usize) -> anyhow::Result<ImeJudge> {
        let engine = Mitsume::open(bundle, threads)?;
        let max_chars = pruner_max_tokens(bundle)? - SPECIAL_TOKENS;
        Ok(ImeJudge {
            engine,
            max_chars,
            calls: 0,
            hash: Fnv1a::default(),
            source: MarginalSource::default(),
            counts: MarginalCounts::default(),
            learner: Learner::default(),
        })
    }

    /// Selects where the marginal statistic comes from (default
    /// [`MarginalSource::Fused`]). Changes no conversion and no hash.
    pub fn set_marginal_source(&mut self, source: MarginalSource) {
        self.source = source;
    }

    /// The marginal statistic's counts since the last take; resets them.
    pub fn take_marginal_counts(&mut self) -> MarginalCounts {
        std::mem::take(&mut self.counts)
    }

    /// Conversions since the last take.
    pub fn take_calls(&mut self) -> u64 {
        std::mem::take(&mut self.calls)
    }

    /// The running `result hash` state.
    pub fn hasher(&self) -> u64 {
        self.hash.0
    }

    /// Whether the runtime loaded `english.dat` (never used here).
    pub fn has_english(&self) -> bool {
        self.engine.has_english()
    }

    /// The runtime's backend summary.
    pub fn backend(&self) -> String {
        self.engine.backend()
    }

    /// Replaces what was learned with the saved files' texts (`None`: no file);
    /// a warning per file that does not parse. See [`crate::learn`].
    pub fn load_learned(&mut self, history: Option<&str>, input: Option<&str>) -> Vec<String> {
        self.learner.load(&mut self.engine, history, input)
    }

    /// Items in the confirmed history and the input history in use.
    pub fn learned_sizes(&self) -> (usize, usize) {
        self.learner.sizes(&self.engine)
    }

    /// The longest stretch, in chars, converted without the length bound.
    pub fn max_stretch_chars(&self) -> usize {
        self.max_chars
    }

    fn admits(&self, stretch: &str) -> bool {
        stretch.chars().count() <= self.max_chars
    }

    /// Converts `reading` after `context`, counting and hashing the call.
    fn convert(&mut self, context: &str, reading: &str) -> anyhow::Result<Converted> {
        let c = self.engine.convert(context, reading, K)?;
        self.calls += 1;
        judge::hash_call(&mut self.hash, context, reading, &c);
        Ok(c)
    }

    /// The pieces of `reading` for the decided spans and usable spellings.
    fn pieces(reading: &str, boundaries: &[usize], decided: &[SpanCandidate], spellings: &[SpanCandidate]) -> Vec<Piece> {
        let mut cuts: Vec<usize> = boundaries.to_vec();
        for s in spellings {
            cuts.push(s.start);
            cuts.push(s.end);
        }
        cuts.push(reading.len());
        cuts.retain(|&c| c > 0);
        cuts.sort_unstable();
        cuts.dedup();
        let mut out = Vec::with_capacity(cuts.len());
        let mut start = 0;
        for end in cuts {
            if let Some(d) = decided.iter().find(|d| d.start == start && d.end == end) {
                out.push(Piece::Decided(d.clone()));
            } else if let Some(s) = spellings.iter().find(|s| s.start == start && s.end == end) {
                out.push(Piece::Spelling(s.clone()));
            } else {
                out.push(Piece::Stretch(start, end));
            }
            start = end;
        }
        out
    }

    fn judge_pieces(&mut self, req: &Request<'_>, pieces: &[Piece]) -> anyhow::Result<Response> {
        let reading = req.reading;
        let bound = pieces.iter().any(|p| match p {
            Piece::Stretch(s, e) => !self.admits(&reading[*s..*e]),
            Piece::Spelling(sp) => !self.admits(&reading[sp.start..sp.end]),
            Piece::Decided(_) => false,
        });
        if bound {
            return Ok(bound_response(reading, pieces));
        }
        let mut context = req.left_context.to_string();
        let mut segments = Vec::new();
        let mut surviving = 0;
        for p in pieces {
            match p {
                Piece::Decided(d) => {
                    segments.push(fixed_view(reading, d, f64::INFINITY, 1.0, vec![d.clone()]));
                    context.push_str(&d.surface);
                }
                Piece::Spelling(sp) => {
                    let kana = &reading[sp.start..sp.end];
                    let c = self.convert(&context, kana)?;
                    surviving += c.candidates.len();
                    // A trailing spelling (the English word still being
                    // typed) is always held until Space, punctuation or
                    // Enter flushes it (owner ruling 2026-12-16); an earlier
                    // one keeps the gap of its kana candidates.
                    let trailing = sp.end == reading.len();
                    let margin = if trailing {
                        0.0
                    } else {
                        match c.candidates.as_slice() {
                            [a, b, ..] => (a.1 - b.1) as f64,
                            _ => f64::INFINITY,
                        }
                    };
                    // The marginal statistic: a trailing spelling is held
                    // (0.0); an earlier one is decided by SCOWL (1.0).
                    let marginal = if trailing { 0.0 } else { 1.0 };
                    let mut candidates = vec![sp.clone()];
                    for (t, _) in &c.candidates {
                        if !candidates.iter().any(|x| x.surface == *t) {
                            candidates.push(SpanCandidate { start: sp.start, end: sp.end, surface: t.clone() });
                        }
                    }
                    segments.push(fixed_view(reading, sp, margin, marginal, candidates));
                    context.push_str(&sp.surface);
                }
                Piece::Stretch(start, end) => {
                    let stretch = &reading[*start..*end];
                    let c = self.convert(&context, stretch)?;
                    surviving += c.candidates.len();
                    let (views, statistic) = stretch_views(stretch, *start, &c, self.source)
                        .with_context(|| format!("Mitsume conversion of {stretch:?}"))?;
                    self.counts.conversions += 1;
                    if !judge::has_fused(&c.dag) {
                        self.counts.attn_fallback += 1;
                    }
                    if let Some(st) = statistic {
                        self.counts.segments += st.values.len() as u64;
                        self.counts.unmatched += st.unmatched as u64;
                    }
                    for v in &views {
                        context.push_str(&v.surface);
                    }
                    segments.extend(views);
                }
            }
        }
        if matches!(pieces.last(), Some(Piece::Stretch(..))) {
            if let Some(last) = segments.last_mut() {
                if last.end == reading.len() {
                    let seg_reading = &reading[last.start..last.end];
                    let c = self.convert("", seg_reading)?;
                    let surfaces: Vec<String> = c.candidates.iter().map(|(t, _)| t.clone()).collect();
                    let scores: Vec<f64> = c.candidates.iter().map(|&(_, v)| f64::from(v)).collect();
                    last.homophone_gap = logic::homophone_gap(&surfaces, &scores);
                }
            }
        }
        let draft = spans(&segments);
        Ok(Response {
            segments,
            draft,
            fallback_used: false,
            surviving_candidates: surviving,
            memo: false,
            elapsed: Duration::ZERO,
            length_bound: false,
        })
    }
}

/// The segment views of the conversion `c` of `stretch`, which starts at
/// byte `offset` of the whole reading: one per Mitsume segment of candidate 0
/// (gap margins, the marginal statistic from `source`), or the hiragana
/// stretch (statistic 0.0) when Mitsume gives no candidate. Also returns the
/// statistic's match, `None` for the hiragana stretch.
fn stretch_views(
    stretch: &str,
    offset: usize,
    c: &Converted,
    source: MarginalSource,
) -> anyhow::Result<(Vec<SegmentView>, Option<judge::Statistic>)> {
    if c.segments.is_empty() {
        let sp = SpanCandidate { start: offset, end: offset + stretch.len(), surface: stretch.to_string() };
        return Ok((vec![SegmentView {
            start: sp.start,
            end: sp.end,
            reading: stretch.to_string(),
            surface: sp.surface.clone(),
            margin: 0.0,
            agree: true,
            homophone_gap: f64::INFINITY,
            unknown: false,
            candidates: vec![sp],
            unconstrained_differs: None,
            marginal: 0.0,
        }], None));
    }
    let (mut views, _) = judge::segment_views_by(stretch, c, MitsumeConfidence::Gap)?;
    let statistic = judge::match_statistic(&c.segments, &c.dag, source == MarginalSource::Attn);
    for ((v, seg), &m) in views.iter_mut().zip(&c.segments).zip(&statistic.values) {
        v.marginal = m;
        v.start += offset;
        v.end += offset;
        for cand in &mut v.candidates {
            cand.start += offset;
            cand.end += offset;
        }
        v.unknown = CARRY_UNKNOWN_WORD && seg.unknown == Some(true);
        v.agree = true;
        v.homophone_gap = f64::INFINITY;
        v.unconstrained_differs = None;
    }
    Ok((views, Some(statistic)))
}

/// A segment that is exactly `sp` (a decided span or a spelling) with the
/// marginal statistic `marginal`.
fn fixed_view(reading: &str, sp: &SpanCandidate, margin: f64, marginal: f64, candidates: Vec<SpanCandidate>) -> SegmentView {
    SegmentView {
        start: sp.start,
        end: sp.end,
        reading: reading[sp.start..sp.end].to_string(),
        surface: sp.surface.clone(),
        margin,
        agree: true,
        homophone_gap: f64::INFINITY,
        unknown: false,
        candidates,
        unconstrained_differs: None,
        marginal,
    }
}

/// The length-bound response: one segment per piece, decided spans and
/// spellings with their surfaces, stretches in hiragana; nothing judged.
fn bound_response(reading: &str, pieces: &[Piece]) -> Response {
    let segments: Vec<SegmentView> = pieces
        .iter()
        .map(|p| {
            let sp = match p {
                Piece::Decided(d) | Piece::Spelling(d) => d.clone(),
                Piece::Stretch(s, e) => SpanCandidate { start: *s, end: *e, surface: reading[*s..*e].to_string() },
            };
            fixed_view(reading, &sp, 0.0, 0.0, vec![sp.clone()])
        })
        .collect();
    let draft = spans(&segments);
    Response {
        segments,
        draft,
        fallback_used: false,
        surviving_candidates: 0,
        memo: false,
        elapsed: Duration::ZERO,
        length_bound: true,
    }
}

fn spans(views: &[SegmentView]) -> Vec<SpanCandidate> {
    views.iter().map(|v| SpanCandidate { start: v.start, end: v.end, surface: v.surface.clone() }).collect()
}

/// Refuses a `cut` the IME never sends (anything but `None` or
/// `Some(reading.len())`).
fn check_cut(req: &Request<'_>) -> anyhow::Result<()> {
    if let Some(cut) = req.cut {
        if cut != req.reading.len() {
            bail!(
                "the Mitsume IME judge cannot judge a request cut at {cut} of a {}-byte reading \
                 (only no cut or the whole reading)",
                req.reading.len()
            );
        }
    }
    Ok(())
}

impl Judge for ImeJudge {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.judge_spelled(req, &[])
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        if reading.is_empty() {
            return Ok(Vec::new());
        }
        if !self.admits(reading) {
            return Ok(vec![SpanCandidate { start: 0, end: reading.len(), surface: reading.to_string() }]);
        }
        let c = self.convert("", reading)?;
        Ok(spans(&stretch_views(reading, 0, &c, self.source)?.0))
    }

    fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        check_cut(req)?;
        let reading = req.reading;
        if reading.is_empty() {
            if !req.fixed.is_empty() {
                bail!("the reading is empty but the request has {} fixed span(s)", req.fixed.len());
            }
            if !spellings.is_empty() {
                bail!("the reading is empty but the request has {} spelling(s)", spellings.len());
            }
            return Ok(Response {
                segments: Vec::new(),
                draft: Vec::new(),
                fallback_used: false,
                surviving_candidates: 0,
                memo: false,
                elapsed: Duration::ZERO,
                length_bound: false,
            });
        }
        logic::check_spellings(reading, spellings)?;
        let (boundaries, decided) = logic::fixed_layout(req.fixed, reading)?;
        let usable = logic::usable_spellings(spellings, &boundaries, &decided);
        let usable = logic::truncate_spellings(&usable, req.cut.unwrap_or(reading.len()));
        let pieces = ImeJudge::pieces(reading, &boundaries, &decided, &usable);
        self.judge_pieces(req, &pieces)
    }

    fn learn(&mut self, commit: &Commit) {
        self.learner.learn(&mut self.engine, commit);
    }

    fn set_learning(&mut self, on: bool) {
        self.learner.set_on(&mut self.engine, on);
    }

    fn set_user_words(&mut self, words: &[UserWord]) {
        self.engine.set_user_words(words);
    }

    fn take_learned(&mut self) -> Option<Learned> {
        self.learner.snapshot(&self.engine)
    }

    fn sync_learned(&mut self, files: &mut dyn LearnedFiles) {
        self.learner.sync(&mut self.engine, files);
    }
}

#[allow(dead_code)]
fn assert_send() {
    fn is_send<T: Send>() {}
    is_send::<ImeJudge>();
}
