//! Asset-free parts of the conversion call layer: candidate filtering and replacement,
//! the zenz top and its tie rule, per-segment margins, truncation cuts, and the
//! homophone gap (SYNTHESIS § 決定済み表記の保持, § 文節ごとの確信度の出し方).
//!
//! Positions are UTF-8 byte offsets into the reading the candidates were made from.

use std::cmp::Ordering;
use std::collections::HashSet;

use anyhow::bail;

use crate::judge::{FixedSpan, SpanCandidate};

/// One whole-reading candidate: its segments, the word readings of each segment
/// (used for the unknown-word check), and its rank for the tie rule (lower first).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cand {
    pub segs: Vec<SpanCandidate>,
    pub words: Vec<Vec<String>>,
    pub rank: usize,
}

impl Cand {
    /// A candidate whose segments carry no word readings (tests, fallbacks).
    pub fn new(segs: Vec<SpanCandidate>, rank: usize) -> Cand {
        let words = segs.iter().map(|_| Vec::new()).collect();
        Cand { segs, words, rank }
    }

    pub fn surface(&self) -> String {
        surface(&self.segs)
    }
}

pub fn span(start: usize, end: usize, surface: &str) -> SpanCandidate {
    SpanCandidate { start, end, surface: surface.to_string() }
}

/// Concatenated surface of the segments.
pub fn surface(segs: &[SpanCandidate]) -> String {
    segs.iter().map(|s| s.surface.as_str()).collect()
}

/// True when the segments are non-empty spans that cover `0..len` left to right with no gap.
pub fn covers(segs: &[SpanCandidate], len: usize) -> bool {
    let mut pos = 0;
    for s in segs {
        if s.start != pos || s.end <= s.start {
            return false;
        }
        pos = s.end;
    }
    pos == len && (len == 0 || !segs.is_empty())
}

/// Checks `fixed` against `reading` and returns the boundaries to pass to `convert`
/// (every fixed end) and the decided spans (`surface: Some`) with their starts.
pub fn fixed_layout(fixed: &[FixedSpan], reading: &str) -> anyhow::Result<(Vec<usize>, Vec<SpanCandidate>)> {
    let mut boundaries = Vec::with_capacity(fixed.len());
    let mut decided = Vec::new();
    let mut start = 0;
    for f in fixed {
        if f.end <= start || f.end > reading.len() || !reading.is_char_boundary(f.end) {
            bail!(
                "FixedSpan の end {} が不正です（直前の区切り {start}、読みの長さ {}、文字の境界でない可能性）",
                f.end,
                reading.len()
            );
        }
        boundaries.push(f.end);
        if let Some(s) = &f.surface {
            decided.push(span(start, f.end, s));
        }
        start = f.end;
    }
    Ok((boundaries, decided))
}

/// The boundaries and decided spans that still apply to the reading cut at `cut`.
pub fn truncate_layout(boundaries: &[usize], decided: &[SpanCandidate], cut: usize) -> (Vec<usize>, Vec<SpanCandidate>) {
    (
        boundaries.iter().copied().filter(|&b| b <= cut).collect(),
        decided.iter().filter(|d| d.end <= cut).cloned().collect(),
    )
}

/// True when `segs` has a segment with exactly this span and surface.
pub fn has_span(segs: &[SpanCandidate], s: &SpanCandidate) -> bool {
    segs.iter().any(|x| x == s)
}

/// True when every decided span appears with its surface.
pub fn satisfies(segs: &[SpanCandidate], decided: &[SpanCandidate]) -> bool {
    decided.iter().all(|d| has_span(segs, d))
}

/// For each segment, whether it is a decided span.
pub fn decided_mask(segs: &[SpanCandidate], decided: &[SpanCandidate]) -> Vec<bool> {
    segs.iter()
        .map(|s| decided.iter().any(|d| d.start == s.start && d.end == s.end))
        .collect()
}

/// `base` with every decided span written in its decided surface. Segments that
/// overlap a decided span are dropped; any part of them outside the decided spans is
/// kept as a hiragana segment, so the result still covers the reading.
pub fn replace_decided(base: &Cand, decided: &[SpanCandidate], reading: &str) -> Cand {
    let mut segs = Vec::new();
    let mut words = Vec::new();
    for (s, w) in base.segs.iter().zip(&base.words) {
        let overlapping: Vec<&SpanCandidate> =
            decided.iter().filter(|d| d.start < s.end && d.end > s.start).collect();
        if overlapping.is_empty() {
            segs.push(s.clone());
            words.push(w.clone());
            continue;
        }
        let mut pos = s.start;
        for d in overlapping {
            if d.start > pos {
                segs.push(span(pos, d.start, &reading[pos..d.start]));
                words.push(vec![reading[pos..d.start].to_string()]);
            }
            pos = pos.max(d.end);
        }
        if pos < s.end {
            segs.push(span(pos, s.end, &reading[pos..s.end]));
            words.push(vec![reading[pos..s.end].to_string()]);
        }
    }
    for d in decided {
        segs.push(d.clone());
        words.push(Vec::new());
    }
    let mut both: Vec<(SpanCandidate, Vec<String>)> = segs.into_iter().zip(words).collect();
    both.sort_by_key(|(s, _)| s.start);
    both.dedup_by(|a, b| a.0 == b.0);
    let (segs, words) = both.into_iter().unzip();
    Cand { segs, words, rank: base.rank }
}

/// Result of [`constrain`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Constrained {
    pub cands: Vec<Cand>,
    pub fallback_used: bool,
    /// Candidates of the n-best that kept every decided surface (0 when the fallback ran).
    pub surviving: usize,
}

/// Steps (2) and (3) of the decided-surface rule: keep the n-best candidates whose
/// decided spans carry the decided surfaces; if none does, rewrite candidate 0.
pub fn constrain(nbest: &[Cand], decided: &[SpanCandidate], reading: &str) -> Constrained {
    let kept: Vec<Cand> = nbest.iter().filter(|c| satisfies(&c.segs, decided)).cloned().collect();
    if !kept.is_empty() || nbest.is_empty() {
        let surviving = kept.len();
        return Constrained { cands: kept, fallback_used: false, surviving };
    }
    Constrained {
        cands: vec![replace_decided(&nbest[0], decided, reading)],
        fallback_used: true,
        surviving: 0,
    }
}

/// Maps NaN to negative infinity so comparisons are total.
pub fn clean(score: f64) -> f64 {
    if score.is_nan() { f64::NEG_INFINITY } else { score }
}

/// Index of the zenz top: highest score; ties go to the lower rank, then to the
/// lexicographically smaller surface, then to the earlier entry.
pub fn pick_top(scores: &[f64], ranks: &[usize], surfaces: &[String]) -> Option<usize> {
    (0..scores.len()).min_by(|&a, &b| {
        clean(scores[b])
            .partial_cmp(&clean(scores[a]))
            .unwrap_or(Ordering::Equal)
            .then(ranks[a].cmp(&ranks[b]))
            .then(surfaces[a].cmp(&surfaces[b]))
            .then(a.cmp(&b))
    })
}

/// [`pick_top`] over candidates.
pub fn pick_top_cands(cands: &[Cand], scores: &[f64]) -> Option<usize> {
    let ranks: Vec<usize> = cands.iter().map(|c| c.rank).collect();
    let surfaces: Vec<String> = cands.iter().map(Cand::surface).collect();
    pick_top(scores, &ranks, &surfaces)
}

/// `margin_i`: score of the top minus the best score among candidates whose span `i`
/// (of the top) differs in surface or in boundaries. Infinity when there is none.
pub fn margin(cands: &[Cand], scores: &[f64], top: usize, i: usize) -> f64 {
    let seg = &cands[top].segs[i];
    let top_score = clean(scores[top]);
    let rival = cands
        .iter()
        .zip(scores)
        .enumerate()
        .filter(|(k, (c, _))| *k != top && !has_span(&c.segs, seg))
        .map(|(_, (_, &s))| clean(s))
        .max_by(f64::total_cmp);
    match rival {
        None => f64::INFINITY,
        Some(r) => {
            let m = top_score - r;
            if m.is_nan() { 0.0 } else { m }
        }
    }
}

/// `agree_i`: the draft has the top's segment `seg` with the same span and surface.
pub fn agree(draft: &[SpanCandidate], seg: &SpanCandidate) -> bool {
    has_span(draft, seg)
}

/// Candidates (b): for each segment index in `targets`, every surface from `alts(i)`
/// written into segment `i` of `top`. The rank is `base_rank` plus the surface's
/// position in its list, so insertions at the same list position tie on rank.
pub fn insertions(top: &Cand, targets: &[usize], alts: &[Vec<String>], base_rank: usize) -> Vec<Cand> {
    let mut out = Vec::new();
    for (&i, list) in targets.iter().zip(alts) {
        for (j, s) in list.iter().enumerate() {
            if *s == top.segs[i].surface {
                continue;
            }
            let mut c = top.clone();
            c.segs[i].surface = s.clone();
            c.rank = base_rank + j;
            out.push(c);
        }
    }
    out
}

/// `a` followed by `b`, keeping the first candidate of each surface.
pub fn union_dedup(a: Vec<Cand>, b: Vec<Cand>) -> Vec<Cand> {
    let mut seen = HashSet::new();
    a.into_iter().chain(b).filter(|c| seen.insert(c.surface())).collect()
}

/// For each segment, the cut used to judge it: the end of segment `i + r` (the last
/// segment at most). `None` for segments that are not judged (decided spans).
pub fn cut_points(segs: &[SpanCandidate], judged: &[bool], r: usize) -> Vec<Option<usize>> {
    let n = segs.len();
    (0..n)
        .map(|i| judged[i].then(|| segs[(i + r).min(n - 1)].end))
        .collect()
}

/// Checks the cut of a [`super::Request`] (`cut: Some(c)`): `0 < c <= reading.len()`
/// and `c` on a character boundary of `reading`.
pub fn check_cut(reading: &str, c: usize) -> anyhow::Result<()> {
    if c == 0 || c > reading.len() || !reading.is_char_boundary(c) {
        bail!(
            "切り位置 cut {c} が不正です（読みの長さ {}、0 より大きく読みの長さ以下の文字の境界であること）",
            reading.len()
        );
    }
    Ok(())
}

/// For each segment, the cut used to judge it when the request fixes the cut at `c`
/// (`cut: Some(c)`): `c` for judged segments ending at or before `c`, the end of the
/// last segment (the full reading) for judged segments ending after `c`. `None` for
/// segments that are not judged (decided spans).
pub fn cut_points_at(segs: &[SpanCandidate], judged: &[bool], c: usize) -> Vec<Option<usize>> {
    let full = segs.last().map_or(0, |s| s.end);
    segs.iter()
        .zip(judged)
        .map(|(s, &j)| j.then(|| if s.end <= c { c } else { full }))
        .collect()
}

/// Segments grouped by cut, in ascending cut order (one judgment per cut).
pub fn group_cuts(cuts: &[Option<usize>]) -> Vec<(usize, Vec<usize>)> {
    let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
    for (i, c) in cuts.iter().enumerate() {
        let Some(c) = *c else { continue };
        match groups.iter_mut().find(|(k, _)| *k == c) {
            Some((_, v)) => v.push(i),
            None => groups.push((c, vec![i])),
        }
    }
    groups.sort_by_key(|(c, _)| *c);
    groups
}

/// Homophone gap of one reading scored alone: score of the top surface (list order
/// breaks ties) minus the best score of another surface. Infinity when there is none.
pub fn homophone_gap(surfaces: &[String], scores: &[f64]) -> f64 {
    let ranks: Vec<usize> = (0..surfaces.len()).collect();
    let Some(top) = pick_top(scores, &ranks, surfaces) else {
        return f64::INFINITY;
    };
    let rival = surfaces
        .iter()
        .zip(scores)
        .enumerate()
        .filter(|(k, (s, _))| *k != top && **s != surfaces[top])
        .map(|(_, (_, &v))| clean(v))
        .max_by(f64::total_cmp);
    match rival {
        None => f64::INFINITY,
        Some(r) => {
            let g = clean(scores[top]) - r;
            if g.is_nan() { 0.0 } else { g }
        }
    }
}

/// Segments of `cands` that overlap `start..end`, without duplicates, in candidate order.
pub fn overlapping(cands: &[Cand], start: usize, end: usize) -> Vec<SpanCandidate> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for c in cands {
        for s in &c.segs {
            if s.start < end && s.end > start && seen.insert((s.start, s.end, s.surface.clone())) {
                out.push(s.clone());
            }
        }
    }
    out
}

/// The reading cut into hiragana segments at `boundaries` (used when `convert` returns
/// nothing usable), so the fixed boundaries still hold.
pub fn hiragana_cand(reading: &str, boundaries: &[usize]) -> Cand {
    let mut segs = Vec::new();
    let mut words = Vec::new();
    let mut pos = 0;
    for &b in boundaries.iter().chain(std::iter::once(&reading.len())) {
        if b > pos {
            segs.push(span(pos, b, &reading[pos..b]));
            words.push(vec![reading[pos..b].to_string()]);
            pos = b;
        }
    }
    Cand { segs, words, rank: 0 }
}

/// Checks the spellings of [`super::Judge::judge_spelled`] against `reading`: each span
/// is non-empty, inside the reading, on character boundaries, in ascending order without
/// overlap, and has a non-empty surface.
pub fn check_spellings(reading: &str, spellings: &[SpanCandidate]) -> anyhow::Result<()> {
    let mut prev_end = 0;
    for (k, s) in spellings.iter().enumerate() {
        if s.start >= s.end || s.end > reading.len() {
            bail!("綴り {k} の範囲 {}..{} が不正です（読みの長さ {}）", s.start, s.end, reading.len());
        }
        if !reading.is_char_boundary(s.start) || !reading.is_char_boundary(s.end) {
            bail!("綴り {k} の範囲 {}..{} が読みの文字の境界にありません", s.start, s.end);
        }
        if k > 0 && s.start < prev_end {
            bail!("綴り {k} の範囲 {}..{} が昇順でないか、前の綴り（終わり {prev_end}）に重なります", s.start, s.end);
        }
        if s.surface.is_empty() {
            bail!("綴り {k} の表記が空です");
        }
        prev_end = s.end;
    }
    Ok(())
}

/// The spellings that the fixed layout leaves open: a spelling overlapping a decided span
/// or crossing a fixed boundary is not used (the fixed layout wins).
pub fn usable_spellings(spellings: &[SpanCandidate], boundaries: &[usize], decided: &[SpanCandidate]) -> Vec<SpanCandidate> {
    spellings
        .iter()
        .filter(|s| !decided.iter().any(|d| d.start < s.end && d.end > s.start))
        .filter(|s| !boundaries.iter().any(|&b| s.start < b && b < s.end))
        .cloned()
        .collect()
}

/// The spellings that lie inside the reading cut at `cut`.
pub fn truncate_spellings(spellings: &[SpanCandidate], cut: usize) -> Vec<SpanCandidate> {
    spellings.iter().filter(|s| s.end <= cut).cloned().collect()
}

/// `cand` with the segments inside `sp.start..sp.end` replaced by the one segment `sp`.
/// `None` when the candidate has no segment break at `sp.start` or `sp.end`.
pub fn splice_spelling(cand: &Cand, sp: &SpanCandidate, rank: usize) -> Option<Cand> {
    let starts_ok = cand.segs.iter().any(|s| s.start == sp.start);
    let ends_ok = cand.segs.iter().any(|s| s.end == sp.end);
    if !starts_ok || !ends_ok {
        return None;
    }
    let mut segs = Vec::with_capacity(cand.segs.len());
    let mut words = Vec::with_capacity(cand.segs.len());
    for (s, w) in cand.segs.iter().zip(&cand.words) {
        if s.start >= sp.start && s.end <= sp.end {
            if s.start == sp.start {
                segs.push(sp.clone());
                words.push(Vec::new());
            }
            continue;
        }
        segs.push(s.clone());
        words.push(w.clone());
    }
    Some(Cand { segs, words, rank })
}

/// Candidates with one spelling written into a segment that has exactly its span: for
/// each spelling, every candidate of `cands` holding a segment `sp.start..sp.end` with
/// that segment's surface replaced by the spelling. The rank is `base_rank` plus the
/// rank of the candidate it came from. Spellings no candidate holds as one segment are
/// returned in `missing` (by index).
pub fn spelled(cands: &[Cand], spellings: &[SpanCandidate], base_rank: usize) -> (Vec<Cand>, Vec<usize>) {
    let mut out = Vec::new();
    let mut missing = Vec::new();
    for (k, sp) in spellings.iter().enumerate() {
        let mut found = false;
        for c in cands {
            if let Some(i) = c.segs.iter().position(|s| s.start == sp.start && s.end == sp.end) {
                found = true;
                if c.segs[i].surface == sp.surface {
                    continue;
                }
                let mut n = c.clone();
                n.segs[i].surface = sp.surface.clone();
                n.words[i] = Vec::new();
                n.rank = base_rank + c.rank;
                out.push(n);
            }
        }
        if !found {
            missing.push(k);
        }
    }
    (out, missing)
}

/// `boundaries` with the two ends of `sp` added (sorted, without 0 or duplicates).
pub fn boundaries_with(boundaries: &[usize], sp: &SpanCandidate) -> Vec<usize> {
    let mut b: Vec<usize> = boundaries.iter().copied().chain([sp.start, sp.end]).filter(|&x| x > 0).collect();
    b.sort_unstable();
    b.dedup();
    b
}
