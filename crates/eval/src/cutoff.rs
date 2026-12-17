//! `--curves`: risk-coverage curves of the cut-off confidence on the typing
//! replay (INTENT SC3), with the inference shared across grid points and
//! across the confidences of one engine (owner correction "推論を使い回す形に
//! 直して").
//!
//! Each curve point replays the run's typing lines with the run's
//! `InputConfig`, only `threshold_nats` set to the point's grid value, and
//! prints the point's hold rate, wrong-commit rate, mean keystrokes until
//! flush and implicit flushes ([`crate::typing`]'s definitions and number
//! formats). The confidences (Mitsume, the M006 adapter; the zenz `margin`
//! curve was removed with the zenz path in M008 T011):
//!
//! - `gap`, the segment's top-1/top-2 alternative score gap, over
//!   [`GAP_GRID`], and `marginal`, the `attn_marginal` of the first pruned
//!   DAG edge with the segment's start, end and surface ([`match_marginals`],
//!   0 when none matches, so it is always held), over [`MARGINAL_GRID`].
//!
//! Shared inference: the lines are replayed one at a time; each line runs for
//! every (confidence, grid value) of the engine, each run on a fresh
//! `InputMachine`, and each curve point's totals are accumulated in line
//! order. The results of the inference calls of the line are kept in a cache
//! keyed on every input of the call ([`ConvertCache`], below the confidence
//! mapping, on context, reading and k; [`JudgeCache`] for `--ablation` and
//! `--sweep`: the method, left context, reading, fixed spans, right context,
//! detect, cut and spellings) and compared on the full key; the cache is cleared after
//! each line, so it holds at most the distinct calls of one line across all
//! curve points. A request that differs in any input runs real inference.
//! Every curve point equals a full replay of that point from scratch
//! ([`mitsume_curves`] with `reuse: false`).

use std::collections::HashMap;

use fluentim_input::InputConfig;
use fluentim_rule::{Judge, Request, Response, SpanCandidate};

use crate::corpus::TypedLine;
use crate::mitsume::Converted;
use crate::mitsume_judge::{ConvertJudge, Converter, MitsumeConfidence};
use crate::replay;
use crate::report::{self, Section};
use crate::typing::{self, Totals};

/// Mitsume `gap` thresholds, ascending; contains 0 and the chosen operating
/// point (fixed on the UD GSD dev split before any test-split run).
pub const GAP_GRID: [f64; 20] = [
    0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 2.7, 3.0, 3.5, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0,
];

/// Mitsume `marginal` thresholds, ascending, each in (0, 1], so that an
/// unmatched segment (confidence 0) is always held.
pub const MARGINAL_GRID: [f64; 14] = [0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 0.98, 0.99, 1.0];

/// [`fluentim_mitsume::judge::match_marginals`] (moved there with the
/// Mitsume judge, M008 T001).
pub use crate::mitsume_judge::match_marginals;

/// The confidence a curve thresholds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confidence {
    /// Mitsume: the top-1/top-2 alternative score gap.
    Gap,
    /// Mitsume: the segment's matched `attn_marginal`.
    Marginal,
}

impl Confidence {
    /// `gap` or `marginal`.
    pub fn label(self) -> &'static str {
        match self {
            Confidence::Gap => "gap",
            Confidence::Marginal => "marginal",
        }
    }
}

/// One point of a curve.
#[derive(Clone, Debug, PartialEq)]
pub struct CurvePoint {
    pub confidence: Confidence,
    pub threshold: f64,
    pub totals: Totals,
    /// Segments judged in the point's replay (marginal: counted; else 0).
    pub segments: u64,
    /// Of those, segments without a matching DAG edge (marginal only).
    pub unmatched: u64,
}

/// `<confidence> <threshold>: hold rate <x>%, wrong-commit rate <y>%,
/// keystrokes until flush mean <m>, implicit flushes <n>`, then `, unmatched
/// <u>/<s>` for `marginal`. The threshold is printed with `{:?}` as in
/// `args:`.
pub fn curve_line(p: &CurvePoint) -> String {
    let t = &p.totals;
    let sum: u64 = t.until_flush.iter().sum();
    let mut l = format!(
        "{} {:?}: hold rate {}%, wrong-commit rate {}%, keystrokes until flush mean {}, implicit flushes {}",
        p.confidence.label(),
        p.threshold,
        report::pct(t.held_chars, t.gold_chars),
        report::pct(t.wrong_lines, t.implicit_flushes),
        typing::fixed3(sum, t.until_flush.len() as u64),
        t.implicit_flushes
    );
    if p.confidence == Confidence::Marginal {
        l.push_str(&format!(", unmatched {}/{}", p.unmatched, p.segments));
    }
    l
}

/// The `== curves ==` section: one line per point, in the given order.
pub fn section(points: &[CurvePoint]) -> Section {
    let mut s = Section::new("curves");
    for p in points {
        s.line(curve_line(p));
    }
    s
}

/// Inference calls of a curves replay: real calls and calls answered from
/// the per-line cache.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reuse {
    pub calls: u64,
    pub reused: u64,
}

/// The full key of a [`Judge`] call.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct JudgeKey {
    /// 0 `judge`, 1 `judge_spelled`, 2 `draft`.
    method: u8,
    left_context: String,
    reading: String,
    fixed: Vec<(usize, Option<String>)>,
    right_context: usize,
    detect: bool,
    cut: Option<usize>,
    spellings: Vec<(usize, usize, String)>,
}

impl JudgeKey {
    fn of(method: u8, req: &Request<'_>, spellings: &[SpanCandidate]) -> JudgeKey {
        JudgeKey {
            method,
            left_context: req.left_context.to_string(),
            reading: req.reading.to_string(),
            fixed: req.fixed.iter().map(|f| (f.end, f.surface.clone())).collect(),
            right_context: req.right_context,
            detect: req.detect,
            cut: req.cut,
            spellings: spellings.iter().map(|s| (s.start, s.end, s.surface.clone())).collect(),
        }
    }

    fn draft(reading: &str) -> JudgeKey {
        JudgeKey {
            method: 2,
            left_context: String::new(),
            reading: reading.to_string(),
            fixed: Vec::new(),
            right_context: 0,
            detect: false,
            cut: None,
            spellings: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
enum Stored {
    Response(Response),
    Draft(Vec<SpanCandidate>),
}

/// A [`Judge`] that answers a call whose every input equals an earlier call's
/// with a clone of that call's result, and passes every other call to
/// `inner`.
pub struct JudgeCache<'a> {
    inner: &'a mut dyn Judge,
    map: HashMap<JudgeKey, Stored>,
    pub reuse: Reuse,
}

impl<'a> JudgeCache<'a> {
    pub fn new(inner: &'a mut dyn Judge) -> JudgeCache<'a> {
        JudgeCache { inner, map: HashMap::new(), reuse: Reuse::default() }
    }

    /// Forgets every stored result.
    pub fn clear(&mut self) {
        self.map.clear();
    }

    fn response(
        &mut self,
        key: JudgeKey,
        call: impl FnOnce(&mut dyn Judge) -> anyhow::Result<Response>,
    ) -> anyhow::Result<Response> {
        if let Some(Stored::Response(r)) = self.map.get(&key) {
            self.reuse.reused += 1;
            return Ok(r.clone());
        }
        self.reuse.calls += 1;
        let r = call(&mut *self.inner)?;
        self.map.insert(key, Stored::Response(r.clone()));
        Ok(r)
    }
}

impl Judge for JudgeCache<'_> {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.response(JudgeKey::of(0, req, &[]), |j| j.judge(req))
    }

    fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        self.response(JudgeKey::of(1, req, spellings), |j| j.judge_spelled(req, spellings))
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        let key = JudgeKey::draft(reading);
        if let Some(Stored::Draft(d)) = self.map.get(&key) {
            self.reuse.reused += 1;
            return Ok(d.clone());
        }
        self.reuse.calls += 1;
        let d = self.inner.draft(reading)?;
        self.map.insert(key, Stored::Draft(d.clone()));
        Ok(d)
    }
}

/// A [`Converter`] that answers a conversion whose context, reading and `k`
/// equal an earlier one's with a clone of that [`Converted`], and passes
/// every other conversion to `inner`.
pub struct ConvertCache<'a> {
    inner: &'a mut dyn Converter,
    map: HashMap<(String, String, usize), Converted>,
    pub reuse: Reuse,
}

impl<'a> ConvertCache<'a> {
    pub fn new(inner: &'a mut dyn Converter) -> ConvertCache<'a> {
        ConvertCache { inner, map: HashMap::new(), reuse: Reuse::default() }
    }

    /// Forgets every stored result.
    pub fn clear(&mut self) {
        self.map.clear();
    }
}

impl Converter for ConvertCache<'_> {
    fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted> {
        let key = (context.to_string(), reading.to_string(), k);
        if let Some(c) = self.map.get(&key) {
            self.reuse.reused += 1;
            return Ok(c.clone());
        }
        self.reuse.calls += 1;
        let c = self.inner.convert(context, reading, k)?;
        self.map.insert(key, c.clone());
        Ok(c)
    }
}

/// `cfg` with `threshold_nats` = `threshold`.
fn at(cfg: InputConfig, threshold: f64) -> InputConfig {
    let mut c = cfg;
    c.rule.threshold_nats = threshold;
    c
}

/// Replays `line` with `cfg` on `judge` and adds it to `totals`.
fn replay_line(judge: &mut dyn Judge, cfg: InputConfig, line: &TypedLine, totals: &mut Totals) -> anyhow::Result<()> {
    let run = replay::replay_keys(judge, cfg, &line.keys).map_err(|e| e.context(format!("line {}", line.id)))?;
    let m = typing::line_metrics(line, &run);
    totals.add(line, &run, &m);
    Ok(())
}

fn points(confidence: Confidence, grid: &[f64]) -> Vec<CurvePoint> {
    grid.iter()
        .map(|&threshold| CurvePoint { confidence, threshold, totals: Totals::default(), segments: 0, unmatched: 0 })
        .collect()
}

fn progress(what: &str, i: usize, n: usize) {
    eprint!("\rfluentim-eval: curves {what} {}/{n}", i + 1);
}

fn progress_end(n: usize) {
    if n > 0 {
        eprintln!();
    }
}

/// Counts the calls passed to `inner`.
struct Counting<'a> {
    inner: &'a mut dyn Judge,
    calls: u64,
}

impl Judge for Counting<'_> {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.calls += 1;
        self.inner.judge(req)
    }

    fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        self.calls += 1;
        self.inner.judge_spelled(req, spellings)
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        self.calls += 1;
        self.inner.draft(reading)
    }
}

/// Counts the conversions passed to `inner`.
struct CountingConverter<'a> {
    inner: &'a mut dyn Converter,
    calls: u64,
}

impl Converter for CountingConverter<'_> {
    fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted> {
        self.calls += 1;
        self.inner.convert(context, reading, k)
    }
}

/// The Mitsume confidence a curve point's judge maps to.
fn mitsume_confidence(c: Confidence) -> MitsumeConfidence {
    match c {
        Confidence::Marginal => MitsumeConfidence::Marginal,
        Confidence::Gap => MitsumeConfidence::Gap,
    }
}

/// Replays `line` for point `p` on a [`ConvertJudge`] over `conv`.
fn mitsume_point_line(conv: &mut dyn Converter, cfg: InputConfig, line: &TypedLine, p: &mut CurvePoint) -> anyhow::Result<()> {
    let mut j = ConvertJudge::new(conv, mitsume_confidence(p.confidence));
    replay_line(&mut j, at(cfg, p.threshold), line, &mut p.totals)?;
    if p.confidence == Confidence::Marginal {
        p.segments += j.segments;
        p.unmatched += j.unmatched;
    }
    Ok(())
}

/// The `gap` curve over `gap_grid`, then the `marginal` curve over
/// `marginal_grid`, of Mitsume (`conv`) on `lines` with `cfg` (only
/// `threshold_nats` varies). With `reuse`, lines are replayed one at a time
/// for every point of both curves through one per-line [`ConvertCache`];
/// without it, every point is a full replay of all lines on `conv` itself.
/// Both give the same points.
pub fn mitsume_curves(
    conv: &mut dyn Converter,
    cfg: InputConfig,
    lines: &[TypedLine],
    gap_grid: &[f64],
    marginal_grid: &[f64],
    reuse: bool,
) -> anyhow::Result<(Vec<CurvePoint>, Reuse)> {
    let mut pts = points(Confidence::Gap, gap_grid);
    pts.extend(points(Confidence::Marginal, marginal_grid));
    if !reuse {
        let mut counting = CountingConverter { inner: conv, calls: 0 };
        for p in &mut pts {
            for (i, line) in lines.iter().enumerate() {
                progress("line", i, lines.len());
                mitsume_point_line(&mut counting, cfg, line, p)?;
            }
            progress_end(lines.len());
        }
        return Ok((pts, Reuse { calls: counting.calls, reused: 0 }));
    }
    let mut cache = ConvertCache::new(conv);
    for (i, line) in lines.iter().enumerate() {
        progress("line", i, lines.len());
        for p in &mut pts {
            mitsume_point_line(&mut cache, cfg, line, p)?;
        }
        cache.clear();
    }
    progress_end(lines.len());
    Ok((pts, cache.reuse))
}

/// Prints `fluentim-eval: curves: <n> inference calls, <h> reused` to stderr.
pub fn report_reuse(r: Reuse) {
    eprintln!("fluentim-eval: curves: {} inference calls, {} reused", r.calls, r.reused);
}

/// Replays `lines` once for every configuration of `cfgs` on `judge` and
/// returns the totals of each, in `cfgs` order (`--ablation` and `--sweep`,
/// [`crate::sweep`]). With `reuse`, lines are replayed one at a time for
/// every configuration through a per-line [`JudgeCache`] (shared inference,
/// the `--curves` pattern); without it, every configuration is a full replay
/// of all lines on `judge` itself. Both give the same totals.
pub fn replay_configs(
    judge: &mut dyn Judge,
    cfgs: &[InputConfig],
    lines: &[TypedLine],
    reuse: bool,
) -> anyhow::Result<(Vec<Totals>, Reuse)> {
    let mut totals = vec![Totals::default(); cfgs.len()];
    if !reuse {
        let mut calls = Counting { inner: judge, calls: 0 };
        for (cfg, t) in cfgs.iter().zip(&mut totals) {
            for (i, line) in lines.iter().enumerate() {
                progress("line", i, lines.len());
                replay_line(&mut calls, *cfg, line, t)?;
            }
            progress_end(lines.len());
        }
        return Ok((totals, Reuse { calls: calls.calls, reused: 0 }));
    }
    let mut cache = JudgeCache::new(judge);
    for (i, line) in lines.iter().enumerate() {
        progress("line", i, lines.len());
        for (cfg, t) in cfgs.iter().zip(&mut totals) {
            replay_line(&mut cache, *cfg, line, t)?;
        }
        cache.clear();
    }
    progress_end(lines.len());
    Ok((totals, cache.reuse))
}

/// The `margin` point whose hold rate is `H` of the IME curves' W(H): the
/// IME default `threshold_nats` (M008 T010).
pub const MARGIN_DEFAULT_POINT: f64 = 1.0;

/// `--curves --calibration <file>` with `--adapter ime` (M010 T002, INTENT
/// SC1, E1–E3, C7, C11): the totals of every configuration of the IME curves
/// on the typing lines, in [`ime_fused_configs`] and [`ime_attn_configs`]
/// order, and the fused curves' marginal statistic counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImeCurves {
    /// `margin <t>` over [`GAP_GRID`].
    pub margin: Vec<Totals>,
    /// `marginal <q>` over [`crate::calibrate::LEVEL_GRID`].
    pub marginal: Vec<Totals>,
    /// `attn <t>` over [`MARGINAL_GRID`].
    pub attn: Vec<Totals>,
    /// The chosen ρ_d of the parameter file.
    pub rho: [f64; 4],
    /// `marginal chosen (rho …)`.
    pub chosen: Totals,
    /// `marginal chosen + gap` (`marginal_with_gap`, `threshold_nats` 1.0).
    pub gap: Totals,
    /// `marginal chosen homophones off`.
    pub homophones_off: Totals,
    /// `marginal chosen stable_k 2`.
    pub stable_k2: Totals,
    /// The fused curves' replay ([`crate::mitsume::MarginalCounts`]).
    pub counts: crate::mitsume::MarginalCounts,
}

/// `cfg` with the marginal judgment at `rho` (no gap, `stable_k` as in
/// `cfg`).
fn marginal_at(cfg: InputConfig, rho: [f64; 4]) -> InputConfig {
    let mut c = cfg;
    c.rule.judgment = fluentim_rule::Judgment::Marginal;
    c.rule.rho = rho;
    c.rule.marginal_with_gap = false;
    c
}

/// The configurations replayed with the fused statistic, in order: `margin`
/// over [`GAP_GRID`] (`cfg` with the margin judgment and only
/// `threshold_nats` varied), `marginal` over
/// [`crate::calibrate::LEVEL_GRID`] (ρ_d(q) from `params`), then the chosen
/// ρ_d, the chosen ρ_d with `marginal_with_gap` at `threshold_nats` 1.0,
/// with the homophone hold off, and with `stable_k` 2.
pub fn ime_fused_configs(cfg: InputConfig, params: &crate::calibrate::Params) -> Vec<InputConfig> {
    let mut out = Vec::new();
    for &t in &GAP_GRID {
        let mut c = at(cfg, t);
        c.rule.judgment = fluentim_rule::Judgment::Margin;
        out.push(c);
    }
    for &q in &crate::calibrate::LEVEL_GRID {
        out.push(marginal_at(cfg, params.rho_at(q)));
    }
    let chosen = marginal_at(cfg, params.rho);
    out.push(chosen);
    let mut gap = chosen;
    gap.rule.marginal_with_gap = true;
    gap.rule.threshold_nats = MARGIN_DEFAULT_POINT;
    out.push(gap);
    let mut homophones = chosen;
    homophones.rule.conditions.homophones = false;
    out.push(homophones);
    let mut stable = chosen;
    stable.stable_k = std::num::NonZeroU32::new(2).expect("2 is not zero");
    out.push(stable);
    out
}

/// The configurations replayed with the `attn_marginal` statistic: the
/// marginal judgment with the same raw `t` at every depth, over
/// [`MARGINAL_GRID`].
pub fn ime_attn_configs(cfg: InputConfig) -> Vec<InputConfig> {
    MARGINAL_GRID.iter().map(|&t| marginal_at(cfg, [t; 4])).collect()
}

/// Splits the fused totals (in [`ime_fused_configs`] order) and the attn
/// totals into an [`ImeCurves`].
pub fn ime_curves_of(
    fused: Vec<Totals>,
    attn: Vec<Totals>,
    rho: [f64; 4],
    counts: crate::mitsume::MarginalCounts,
) -> anyhow::Result<ImeCurves> {
    let (g, l) = (GAP_GRID.len(), crate::calibrate::LEVEL_GRID.len());
    anyhow::ensure!(fused.len() == g + l + 4, "{} fused totals, expected {}", fused.len(), g + l + 4);
    anyhow::ensure!(attn.len() == MARGINAL_GRID.len(), "{} attn totals, expected {}", attn.len(), MARGINAL_GRID.len());
    let mut it = fused.into_iter();
    let margin: Vec<Totals> = it.by_ref().take(g).collect();
    let marginal: Vec<Totals> = it.by_ref().take(l).collect();
    let mut next = || it.next().expect("counted above");
    Ok(ImeCurves {
        margin,
        marginal,
        attn,
        rho,
        chosen: next(),
        gap: next(),
        homophones_off: next(),
        stable_k2: next(),
        counts,
    })
}

/// (wrong-commit rate, hold rate) of `t` as printed, in hundredths.
pub fn rates(t: &Totals) -> (u64, u64) {
    let h = |n, d| crate::sweep::hundredths(&report::pct(n, d)).expect("report::pct prints two decimals");
    (h(t.wrong_lines, t.implicit_flushes), h(t.held_chars, t.gold_chars))
}

/// W(H) (`docs/m006-mitsume.md` § 比べ方の決まり): the minimum wrong-commit
/// rate among the `points` (wrong-commit rate, hold rate; hundredths) whose
/// hold rate is at most `h`; `None` when no point is.
pub fn w_at(h: u64, points: &[(u64, u64)]) -> Option<u64> {
    points.iter().filter(|p| p.1 <= h).map(|p| p.0).min()
}

/// Whether the marginal judgment is better under W(H): its W is strictly
/// below the margin judgment's; ties and a marginal curve with no point go
/// to margin (E1).
pub fn marginal_better(marginal: Option<u64>, margin: Option<u64>) -> bool {
    match (marginal, margin) {
        (Some(a), Some(b)) => a < b,
        (Some(_), None) => true,
        (None, _) => false,
    }
}

/// `x.yy` of a rate in hundredths; `none` for `None`.
fn hundredths_text(v: Option<u64>) -> String {
    v.map_or_else(|| "none".to_string(), |v| format!("{}.{:02}", v / 100, v % 100))
}

/// `better: <marginal|margin> (W(<H>%): marginal <a|none>%, margin
/// <b|none>%, attn <c|none>%; ties go to margin)`.
pub fn better_line(h: u64, marginal: Option<u64>, margin: Option<u64>, attn: Option<u64>) -> String {
    format!(
        "better: {} (W({}%): marginal {}%, margin {}%, attn {}%; ties go to margin)",
        if marginal_better(marginal, margin) { "marginal" } else { "margin" },
        hundredths_text(Some(h)),
        hundredths_text(marginal),
        hundredths_text(margin),
        hundredths_text(attn)
    )
}

/// `<label>: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush
/// mean <z>, implicit flushes <n>` (the `== typing ==` number formats).
pub fn ime_point_line(label: &str, t: &Totals) -> String {
    format!("{label}: {}", crate::calibrate::point(t))
}

/// The `== curves ==` section of an `--adapter ime` run: `margin <t>:`,
/// `marginal <q>:` and `attn <t>:` points, `marginal chosen (rho …):`, its
/// three ablation lines, `marginal source:`, `marginal unmatched:` and last
/// the `better:` line with H = the hold rate of the `margin 1.0` point.
pub fn ime_section(c: &ImeCurves) -> anyhow::Result<Section> {
    let mut s = Section::new("curves");
    for (&t, tot) in GAP_GRID.iter().zip(&c.margin) {
        s.line(ime_point_line(&format!("margin {t:?}"), tot));
    }
    for (&q, tot) in crate::calibrate::LEVEL_GRID.iter().zip(&c.marginal) {
        s.line(ime_point_line(&format!("marginal {q:?}"), tot));
    }
    for (&t, tot) in MARGINAL_GRID.iter().zip(&c.attn) {
        s.line(ime_point_line(&format!("attn {t:?}"), tot));
    }
    s.line(ime_point_line(&format!("marginal chosen (rho {})", crate::calibrate::rho_text(&c.rho)), &c.chosen));
    s.line(ime_point_line("marginal chosen + gap", &c.gap));
    s.line(ime_point_line("marginal chosen homophones off", &c.homophones_off));
    s.line(ime_point_line("marginal chosen stable_k 2", &c.stable_k2));
    for l in crate::marginal_lines(&c.counts) {
        s.line(l);
    }
    let i = GAP_GRID
        .iter()
        .position(|&t| t == MARGIN_DEFAULT_POINT)
        .ok_or_else(|| anyhow::anyhow!("GAP_GRID has no {MARGIN_DEFAULT_POINT:?}"))?;
    let h = rates(&c.margin[i]).1;
    let pts = |v: &[Totals]| v.iter().map(rates).collect::<Vec<_>>();
    s.line(better_line(h, w_at(h, &pts(&c.marginal)), w_at(h, &pts(&c.margin)), w_at(h, &pts(&c.attn))));
    Ok(s)
}
