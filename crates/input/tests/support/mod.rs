//! Mock judge and drivers shared by the fluentim-input tests (no dictionary, no model).
#![allow(dead_code)]

use std::time::Duration;

use std::num::NonZeroU32;

use fluentim_input::{Comma, InputConfig, InputMachine, Key, Mode, Preedit, Punct, SpanKind};
use fluentim_rule::{FixedSpan, Judge, Request, Response, RuleConfig, SegmentView, SpanCandidate};

/// Margin of a word that clears the default threshold (3.0).
pub const SURE: f64 = 5.0;
/// Margin of a word below the default threshold.
pub const UNSURE: f64 = 1.0;

/// A `fluentim_rule::Judge` that cuts the reading with a fixed word list (longest match,
/// left to right). A position no word matches becomes a one-character segment whose
/// surface is its reading and whose margin is `fallback_margin`.
pub struct Mock {
    words: Vec<(String, String, f64)>,
    /// Other candidates (reading, surface): listed in `SegmentView.candidates` of every
    /// segment whose range they overlap from its start or inside it, in this order.
    alts: Vec<(String, String)>,
    pub fallback_margin: f64,
    pub requests: Vec<(String, String)>,
    /// `Request.fixed` of each request, in order.
    pub fixed: Vec<Vec<FixedSpan>>,
    /// The `spellings` of each `judge_spelled` call, in order.
    pub spelled: Vec<Vec<SpanCandidate>>,
    /// Spellings (as typed) the judgment ranks first: the segment of the spelling's range
    /// gets it as its surface. Others are listed right after the surface.
    pub spell_first: Vec<String>,
    /// Margin of a segment cut at a spelling's range (`None`: the word list's margin, or
    /// `fallback_margin`).
    pub spell_margin: Option<f64>,
    /// `Response.length_bound` of every judgment (as if the scorer refused the prompt).
    pub length_bound: bool,
    /// `SegmentView.marginal` by segment reading (the marginal judgment's statistic);
    /// a reading not listed gets `fallback_marginal`.
    pub marginals: Vec<(String, f64)>,
    pub fallback_marginal: f64,
    /// Marginal statistic of a segment cut at a spelling's range (`None`: as other
    /// segments).
    pub spell_marginal: Option<f64>,
}

impl Mock {
    /// `words`: (reading, surface, margin). Unmatched characters are held (margin 0).
    pub fn new(words: &[(&str, &str, f64)]) -> Mock {
        Mock {
            words: words.iter().map(|&(r, s, m)| (r.to_string(), s.to_string(), m)).collect(),
            alts: Vec::new(),
            fallback_margin: 0.0,
            requests: Vec::new(),
            fixed: Vec::new(),
            spelled: Vec::new(),
            spell_first: Vec::new(),
            spell_margin: None,
            length_bound: false,
            marginals: Vec::new(),
            fallback_marginal: 0.0,
            spell_marginal: None,
        }
    }

    /// Adds other candidates (reading, surface) to the segments they overlap.
    pub fn with_alts(mut self, alts: &[(&str, &str)]) -> Mock {
        self.alts.extend(alts.iter().map(|&(r, s)| (r.to_string(), s.to_string())));
        self
    }

    /// Sets the marginal statistic of the segments with these readings.
    pub fn with_marginals(mut self, marginals: &[(&str, f64)]) -> Mock {
        self.marginals.extend(marginals.iter().map(|&(r, m)| (r.to_string(), m)));
        self
    }

    /// Every character is its own segment, surface = reading, all decided.
    pub fn per_char() -> Mock {
        Mock { fallback_margin: SURE, ..Mock::new(&[]) }
    }

    pub fn segments(&self, reading: &str) -> Vec<SegmentView> {
        self.segments_fixed(reading, &[])
    }

    /// The segments with `fixed` honoured: a boundary at every fixed end, and the given
    /// surface where `surface` is `Some`; the reading after the last fixed end is cut by
    /// longest match.
    pub fn segments_fixed(&self, reading: &str, fixed: &[FixedSpan]) -> Vec<SegmentView> {
        let mut out = Vec::new();
        let mut at = 0;
        for f in fixed {
            assert!(f.end > at && f.end <= reading.len() && reading.is_char_boundary(f.end), "bad fixed {fixed:?}");
            let r = &reading[at..f.end];
            let word = self.words.iter().filter(|(w, _, _)| w == r).last();
            let surface = match (&f.surface, word) {
                (Some(s), _) => s.clone(),
                (None, Some((_, s, _))) => s.clone(),
                (None, None) => r.to_string(),
            };
            let margin = word.map_or(self.fallback_margin, |w| w.2);
            out.push(self.view(reading, at, f.end, surface, margin, true));
            at = f.end;
        }
        while at < reading.len() {
            let rest = &reading[at..];
            let word = self
                .words
                .iter()
                .filter(|(r, _, _)| rest.starts_with(r.as_str()))
                .max_by_key(|(r, _, _)| r.len());
            let (len, surface, margin) = match word {
                Some((r, s, m)) => (r.len(), s.clone(), *m),
                None => {
                    let c = rest.chars().next().unwrap();
                    (c.len_utf8(), c.to_string(), self.fallback_margin)
                }
            };
            out.push(self.view(reading, at, at + len, surface, margin, false));
            at += len;
        }
        out
    }

    /// One segment with its candidates: the top first, then every alternative that
    /// starts in `[start, end)` (only those of exactly this range when `exact`, as the
    /// engine does with a fixed boundary), position by position.
    /// [`Mock::segments_fixed`] with English spellings: the segments
    /// are cut as without them; each spelling is a candidate (after the surface) of every
    /// segment its range overlaps. A segment that is exactly a spelling's range takes
    /// [`Mock::spell_margin`] when set, and the spelling as its surface (the kana surface
    /// second) when [`Mock::spell_first`] has it. As the engine does, a spelling that
    /// overlaps a fixed surface or crosses a fixed boundary is not used.
    pub fn segments_spelled(&self, reading: &str, fixed: &[FixedSpan], spellings: &[SpanCandidate]) -> Vec<SegmentView> {
        let mut decided = Vec::new();
        let mut at = 0;
        for f in fixed {
            if f.surface.is_some() {
                decided.push((at, f.end));
            }
            at = f.end;
        }
        let usable: Vec<&SpanCandidate> = spellings
            .iter()
            .filter(|s| !decided.iter().any(|&(a, b)| a < s.end && b > s.start))
            .filter(|s| !fixed.iter().any(|f| s.start < f.end && f.end < s.end))
            .collect();
        let mut out = self.segments_fixed(reading, fixed);
        for v in &mut out {
            for sp in usable.iter().filter(|sp| sp.start < v.end && sp.end > v.start) {
                let c = SpanCandidate::clone(sp);
                if sp.start == v.start && sp.end == v.end {
                    if let Some(m) = self.spell_margin {
                        v.margin = m;
                    }
                    if let Some(m) = self.spell_marginal {
                        v.marginal = m;
                    }
                    if self.spell_first.contains(&sp.surface) {
                        let kana = SpanCandidate { start: v.start, end: v.end, surface: v.surface.clone() };
                        v.candidates.retain(|x| *x != c && *x != kana);
                        v.candidates.insert(0, kana);
                        v.candidates.insert(0, c);
                        v.surface = sp.surface.clone();
                        continue;
                    }
                }
                if !v.candidates.contains(&c) {
                    v.candidates.insert(1.min(v.candidates.len()), c);
                }
            }
        }
        out
    }

    fn view(&self, reading: &str, start: usize, end: usize, surface: String, margin: f64, exact: bool) -> SegmentView {
        let mut candidates = vec![SpanCandidate { start, end, surface: surface.clone() }];
        for (p, _) in reading[start..end].char_indices() {
            let p = start + p;
            for (r, s) in &self.alts {
                let c = SpanCandidate { start: p, end: p + r.len(), surface: s.clone() };
                let fits = reading[p..].starts_with(r.as_str());
                let allowed = !exact || (p == start && c.end == end);
                if fits && allowed && !candidates.contains(&c) {
                    candidates.push(c);
                }
            }
        }
        SegmentView {
            start,
            end,
            reading: reading[start..end].to_string(),
            surface,
            margin,
            agree: true,
            homophone_gap: 10.0,
            unknown: false,
            marginal: self
                .marginals
                .iter()
                .filter(|(r, _)| *r == reading[start..end])
                .last()
                .map_or(self.fallback_marginal, |m| m.1),
            candidates,
            unconstrained_differs: None,
        }
    }
}

impl Judge for Mock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        assert!(!req.detect);
        assert_eq!(req.cut, Some(req.reading.len()));
        self.requests.push((req.left_context.to_string(), req.reading.to_string()));
        self.fixed.push(req.fixed.to_vec());
        Ok(Response {
            segments: self.segments_fixed(req.reading, req.fixed),
            draft: Vec::new(),
            fallback_used: false,
            surviving_candidates: 1,
            memo: false,
            elapsed: Duration::ZERO,
            length_bound: self.length_bound,
        })
    }

    /// Records `spellings`; without any, the same response as [`Judge::judge`].
    fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        self.spelled.push(spellings.to_vec());
        let resp = self.judge(req)?;
        if spellings.is_empty() {
            return Ok(resp);
        }
        Ok(Response { segments: self.segments_spelled(req.reading, req.fixed, spellings), ..resp })
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        Ok(self.segments(reading).into_iter().map(|s| SpanCandidate { start: s.start, end: s.end, surface: s.surface }).collect())
    }
}

pub fn machine() -> InputMachine {
    InputMachine::new(RuleConfig::default())
}

/// A configuration with the given punctuation handling, boundary stability K and hold;
/// everything else at its default (`comma = attach`).
pub fn config(punct: Punct, k: u32, hold: usize) -> InputConfig {
    InputConfig {
        rule: RuleConfig { hold, ..RuleConfig::default() },
        punct,
        comma: Comma::Attach,
        stable_k: NonZeroU32::new(k).unwrap(),
        edit: false,
    }
}

pub fn machine_with(cfg: InputConfig) -> InputMachine {
    InputMachine::with_config(cfg)
}

/// [`machine`] with edit mode on ([`InputConfig::edit`]).
pub fn edit_machine() -> InputMachine {
    InputMachine::with_config(InputConfig { edit: true, ..InputConfig::default() })
}

/// One judgment of the current ticket, applied. Returns `apply_judgment`'s result, or
/// `None` when the machine asks for nothing.
pub fn judge_once(m: &mut InputMachine, j: &mut Mock) -> Option<bool> {
    let t = m.judge_ticket()?;
    let resp = j.judge_spelled(&t.request(), &t.spellings).unwrap();
    Some(m.apply_judgment(&t, &resp))
}

/// Types `keys` one at a time, judging to completion after each, and returns every
/// flushed piece in order.
pub fn type_collect(m: &mut InputMachine, j: &mut Mock, keys: &str) -> Vec<String> {
    let mut out = Vec::new();
    for c in keys.chars() {
        m.handle(key_of(c));
        let t = m.take_commit();
        if !t.is_empty() {
            out.push(t);
        }
        settle(m, j);
        let t = m.take_commit();
        if !t.is_empty() {
            out.push(t);
        }
    }
    out
}

/// Judges until the machine asks for nothing more (each judgment completes before the
/// state is read, as the asynchronous judge requires).
pub fn settle(m: &mut InputMachine, j: &mut Mock) {
    for _ in 0..64 {
        let Some(t) = m.judge_ticket() else { return };
        let resp = j.judge_spelled(&t.request(), &t.spellings).unwrap();
        assert!(m.apply_judgment(&t, &resp));
    }
    panic!("judging did not settle");
}

pub fn key_of(c: char) -> Key {
    match c {
        ' ' => Key::Space,
        '\n' => Key::Enter,
        '\u{8}' => Key::Backspace,
        c => Key::Char(c),
    }
}

/// Types `keys` without judging. Returns the `handle` results.
pub fn type_keys(m: &mut InputMachine, keys: &str) -> Vec<bool> {
    keys.chars().map(|c| m.handle(key_of(c))).collect()
}

/// Types `keys`, judging to completion after every keystroke.
pub fn type_settled(m: &mut InputMachine, j: &mut Mock, keys: &str) -> Vec<bool> {
    keys.chars()
        .map(|c| {
            let r = m.handle(key_of(c));
            settle(m, j);
            r
        })
        .collect()
}

/// The preedit text without the 〔〕 pairs the display adds around held and not yet
/// judged parts.
pub fn unbracketed(s: &str) -> String {
    s.chars().filter(|&c| c != '〔' && c != '〕').collect()
}

/// Preedit parts as (text, kind).
pub fn parts(p: &Preedit) -> Vec<(String, SpanKind)> {
    p.spans.iter().map(|&(s, e, k)| (p.text[s..e].to_string(), k)).collect()
}

/// Spans cover the text left to right without gaps, and no marker characters are in
/// the text (the text is the spans' surfaces joined, the kinds are
/// Decided, Pending, Romaji, Selected and Editing only). With a `Selected` span there is exactly
/// one and the caret is at its start. Without one the caret is at the end, or (edit
/// mode) inside or at an edge of the edited segment's `Editing` span; there is at most
/// one `Editing` span and at most one `Romaji` span (the unresolved romaji at the end).
pub fn assert_well_formed(p: &Preedit) {
    let mut at = 0;
    for &(s, e, _) in &p.spans {
        assert_eq!(s, at, "gap or overlap in {p:?}");
        assert!(e > s, "empty span in {p:?}");
        at = e;
    }
    assert_eq!(at, p.text.len(), "spans do not cover {p:?}");
    let joined: String = p.spans.iter().map(|&(s, e, _)| &p.text[s..e]).collect();
    assert_eq!(joined, p.text);
    for &(_, _, k) in &p.spans {
        assert!(matches!(k, SpanKind::Decided | SpanKind::Pending | SpanKind::Romaji | SpanKind::Selected | SpanKind::Editing));
    }
    let editing: Vec<_> = p.spans.iter().filter(|s| s.2 == SpanKind::Editing).collect();
    assert!(editing.len() <= 1, "more than one Editing span in {p:?}");
    let selected: Vec<_> = p.spans.iter().filter(|s| s.2 == SpanKind::Selected).collect();
    match selected.as_slice() {
        [] => {
            assert!(p.text.is_char_boundary(p.caret) && p.caret <= p.text.len(), "caret out of {p:?}");
            if p.caret != p.text.len() {
                let romaji = p.spans.iter().filter(|s| s.2 == SpanKind::Romaji).count();
                assert!(romaji <= 1, "more than one Romaji span in {p:?}");
                let inside = editing.iter().any(|&&(s, e, _)| s <= p.caret && p.caret <= e);
                let edge = p.caret == 0 || p.spans.iter().any(|&(s, _, _)| s == p.caret);
                assert!(inside || edge, "caret not in the edited segment in {p:?}");
            }
        }
        [s] => assert_eq!(p.caret, s.0, "caret not at the start of Selected in {p:?}"),
        _ => panic!("more than one Selected span in {p:?}"),
    }
    for mark in ['▽', '▼', '[', ']', '|', '「', '」'] {
        assert!(!p.text.contains(mark), "marker {mark} in {p:?}");
    }
}

/// [`assert_well_formed`] for the machine's mode: in normal input the caret is at the
/// end and there is no `Selected` span; in candidate mode the caret is 0; in edit mode
/// there is no `Selected` span and the caret is inside or at an edge of the first
/// `Editing` span (or between spans when the edited segment is empty).
pub fn assert_mode_well_formed(m: &InputMachine) {
    let p = m.preedit();
    assert_well_formed(&p);
    let selected = p.spans.iter().any(|s| s.2 == SpanKind::Selected);
    match m.mode() {
        Mode::Normal => {
            assert!(!selected, "Selected in normal input: {p:?}");
            assert!(!p.spans.iter().any(|s| s.2 == SpanKind::Editing), "Editing in normal input: {p:?}");
            assert_eq!(p.caret, p.text.len(), "caret not at the end in {p:?}");
        }
        Mode::Candidate => assert!(selected && p.caret == 0, "{p:?}"),
        Mode::Edit => {
            assert!(!selected, "Selected in edit mode: {p:?}");
            match p.spans.iter().find(|s| s.2 == SpanKind::Editing) {
                Some(&(s, e, _)) if s <= p.caret && p.caret <= e => {}
                _ => assert!(
                    p.caret == 0 || p.caret == p.text.len() || p.spans.iter().any(|&(s, _, _)| s == p.caret),
                    "caret not in the edited segment in {p:?}"
                ),
            }
        }
    }
}

/// Types `keys` with [`type_collect`] and returns everything flushed, joined, and the
/// preedit text left (together they are what was typed).
pub fn type_joined(m: &mut InputMachine, j: &mut Mock, keys: &str) -> (String, String) {
    (type_collect(m, j, keys).concat(), m.preedit().text)
}
