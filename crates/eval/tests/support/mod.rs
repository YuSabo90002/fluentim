//! A word-table `fluentim_rule::Judge` for the replay tests (no dictionary,
//! no model), written for fluentim-eval.
#![allow(dead_code)]

use std::time::Duration;

use fluentim_rule::{Judge, Request, Response, SegmentView, SpanCandidate};

/// A margin above the default threshold (3.0): the segment is decided.
pub const DECIDED: f64 = 10.0;

/// Cuts the reading into one segment per character. A character listed in
/// `surfaces` takes that surface; every other character is its own surface.
/// Every segment is decided (margin [`DECIDED`], agreeing, no close
/// homophone, known word).
pub struct TableJudge {
    surfaces: Vec<(char, String)>,
    /// The reading of each request, in order.
    pub readings: Vec<String>,
    /// `(detect, cut)` of each request, in order.
    pub shapes: Vec<(bool, Option<usize>)>,
    /// `left_context` of each request, in order.
    pub left_contexts: Vec<String>,
    /// `right_context` and the number of fixed spans of each request, in order.
    pub rights: Vec<(usize, usize)>,
}

impl TableJudge {
    pub fn new(surfaces: &[(char, &str)]) -> TableJudge {
        TableJudge {
            surfaces: surfaces.iter().map(|&(c, s)| (c, s.to_string())).collect(),
            readings: Vec::new(),
            shapes: Vec::new(),
            left_contexts: Vec::new(),
            rights: Vec::new(),
        }
    }

    fn surface(&self, c: char) -> String {
        self.surfaces.iter().find(|(k, _)| *k == c).map(|(_, s)| s.clone()).unwrap_or_else(|| c.to_string())
    }
}

impl Judge for TableJudge {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.readings.push(req.reading.to_string());
        self.shapes.push((req.detect, req.cut));
        self.left_contexts.push(req.left_context.to_string());
        self.rights.push((req.right_context, req.fixed.len()));
        let segments = req
            .reading
            .char_indices()
            .map(|(start, c)| {
                let end = start + c.len_utf8();
                let surface = self.surface(c);
                SegmentView {
                    start,
                    end,
                    reading: c.to_string(),
                    surface: surface.clone(),
                    margin: DECIDED,
                    agree: true,
                    homophone_gap: DECIDED,
                    unknown: false,
                    candidates: vec![SpanCandidate { start, end, surface }],
                    unconstrained_differs: None,
                    marginal: 0.0,
                }
            })
            .collect();
        Ok(Response {
            segments,
            draft: Vec::new(),
            fallback_used: false,
            surviving_candidates: 1,
            memo: false,
            elapsed: Duration::ZERO,
            length_bound: false,
        })
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        Ok(reading
            .char_indices()
            .map(|(start, c)| SpanCandidate { start, end: start + c.len_utf8(), surface: self.surface(c) })
            .collect())
    }
}

/// The Mitsume bundle directory named by `FLUENTIM_TEST_MITSUME`
/// (`nix build .#mitsume-v1-nano --no-link --print-out-paths`). Panics when
/// it is unset.
pub fn mitsume_bundle() -> std::path::PathBuf {
    match std::env::var_os("FLUENTIM_TEST_MITSUME") {
        Some(p) => std::path::PathBuf::from(p),
        None => panic!(
            "FLUENTIM_TEST_MITSUME is not set: set it to the Mitsume bundle \
             ($(nix build .#mitsume-v1-nano --no-link --print-out-paths))"
        ),
    }
}
