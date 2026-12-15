//! fluentim-mitsume-probe: opens the Mitsume bundle baked into `.#eval` (or
//! the directory given as the only argument) at 1 ggml thread, converts a
//! fixed set of readings and prints what the measurement will read: the
//! candidates with score bits, the first candidate's segments with their
//! alternatives, the pruned DAG and how many segments match a DAG edge with
//! the same (start, end, surface). Plain text, deterministic, nothing timed.

use std::fmt::Write as _;
use std::path::PathBuf;

use anyhow::Context;
use fluentim_eval::mitsume::{self, Converted, Mitsume};

/// (left context, reading): with and without context, long readings, ー, っ,
/// small kana and punctuation.
const READINGS: [(&str, &str); 10] = [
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

const THREADS: usize = 1;
const K: usize = 5;

fn bits(x: f32) -> String {
    format!("{:08x}", x.to_bits())
}

/// How many of `c`'s segments have a DAG edge with the same span and surface.
fn matching(c: &Converted) -> usize {
    c.segments
        .iter()
        .filter(|s| c.dag.iter().any(|e| e.start == s.start && e.end == s.end && e.surface == s.surface))
        .count()
}

fn run() -> anyhow::Result<String> {
    let mut args = std::env::args_os().skip(1);
    let dir = match args.next() {
        Some(p) => PathBuf::from(p),
        None => mitsume::default_bundle_dir().context("no Mitsume bundle baked in: pass its directory")?,
    };
    anyhow::ensure!(args.next().is_none(), "usage: fluentim-mitsume-probe [BUNDLE_DIR]");
    let mut m = Mitsume::open(&dir, THREADS)?;
    let mut out = String::new();
    writeln!(out, "tool: fluentim-mitsume-probe")?;
    writeln!(out, "engine commit: {}", mitsume::engine_commit())?;
    writeln!(out, "model revision: {}", mitsume::model_revision())?;
    writeln!(out, "cpu features: {}", mitsume::cpu_features().join("+"))?;
    writeln!(out, "backend: {}", m.backend())?;
    writeln!(out, "threads: {THREADS}")?;
    writeln!(out, "k: {K}")?;
    let (mut matched, mut total) = (0usize, 0usize);
    for (n, (context, reading)) in READINGS.iter().enumerate() {
        let c = m.convert(context, reading, K)?;
        writeln!(out)?;
        writeln!(out, "reading {n}: context {context:?} reading {reading:?} chars {}", reading.chars().count())?;
        for (i, (text, score)) in c.candidates.iter().enumerate() {
            writeln!(out, "  candidate {i}: {text} score {}", bits(*score))?;
        }
        for (i, s) in c.segments.iter().enumerate() {
            let alts: Vec<String> = s.alternatives.iter().map(|(t, sc)| format!("{t}={}", bits(*sc))).collect();
            writeln!(out, "  segment {i}: [{}, {}) {} alternatives {}", s.start, s.end, s.surface, alts.join(" "))?;
        }
        writeln!(out, "  dag edges: {}", c.dag.len())?;
        for (i, e) in c.dag.iter().enumerate() {
            writeln!(
                out,
                "  dag {i}: [{}, {}) {} marginal {} attn_marginal {}",
                e.start,
                e.end,
                e.surface,
                bits(e.marginal),
                bits(e.attn_marginal)
            )?;
        }
        let a = matching(&c);
        writeln!(out, "  segments with a dag edge: {a}/{}", c.segments.len())?;
        matched += a;
        total += c.segments.len();
    }
    writeln!(out)?;
    writeln!(out, "segments matching a dag edge: {matched}/{total}")?;
    Ok(out)
}

fn main() {
    match run() {
        Ok(text) => print!("{text}"),
        Err(e) => {
            eprintln!("fluentim-mitsume-probe: {e:#}");
            std::process::exit(1);
        }
    }
}
