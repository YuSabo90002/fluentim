//! The `== golden ==` section of own-runtime reports: a hash of every score
//! the own runtime returned in the quality sections, and the same hash with
//! every call re-scored from a cold cache.
//!
//! Encoding, per score-log entry in call order (typing replay, AJIMEE, Mozc):
//!
//! - one byte family: 0 `Context`, 1 `Homophone`;
//! - the prompt: u32 LE byte length, then its UTF-8 bytes;
//! - u32 LE candidate count, then per candidate its u32 LE byte length and
//!   UTF-8 bytes;
//! - `Scores`: each value's `f32::to_bits()` as u32 LE; `TooLong`: the u32
//!   0xFFFFFFFF, then `tokens` as u32 LE.
//!
//! The hash is 64-bit FNV-1a over those bytes (offset basis
//! 0xcbf29ce484222325, prime 0x100000001b3), printed as 16 lowercase hex
//! digits. It covers the exact bit patterns of the scores, not rounded text,
//! so any change of a single bit of any score changes it.
//!
//! The cold-prefill hash encodes the same entries, in the same order, with
//! the scores of a separately loaded own [`Runtime`] whose cache is cleared
//! before every call: equal hashes mean warm-prefix scoring (as typing
//! reuses it) and cold prefill gave the same bits.

use fluentim_rule::ScoreCall;
use fluentim_runtime::{Family, Runtime, Scored};

use crate::report::Section;

pub const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
pub const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// A running 64-bit FNV-1a hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fnv1a(pub u64);

impl Default for Fnv1a {
    fn default() -> Self {
        Fnv1a(FNV_OFFSET_BASIS)
    }
}

impl Fnv1a {
    pub fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 ^= x as u64;
            self.0 = self.0.wrapping_mul(FNV_PRIME);
        }
    }

    pub fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }

    fn len(&mut self, n: usize) {
        self.u32(u32::try_from(n).expect("a length beyond u32"));
    }

    fn text(&mut self, s: &str) {
        self.len(s.len());
        self.bytes(s.as_bytes());
    }

    /// Adds one entry: `family`, `prompt` and `candidates` as called, with
    /// the result `scored`.
    pub fn entry(&mut self, family: Family, prompt: &str, candidates: &[String], scored: &Scored) {
        self.bytes(&[match family {
            Family::Context => 0,
            Family::Homophone => 1,
        }]);
        self.text(prompt);
        self.len(candidates.len());
        for c in candidates {
            self.text(c);
        }
        match scored {
            Scored::Scores(v) => {
                for x in v {
                    self.u32(x.to_bits());
                }
            }
            Scored::TooLong { tokens } => {
                self.u32(0xFFFF_FFFF);
                self.len(*tokens);
            }
        }
    }

    /// 16 lowercase hex digits.
    pub fn hex(self) -> String {
        format!("{:016x}", self.0)
    }
}

/// The hash of `calls` as logged.
pub fn score_dump_hash(calls: &[ScoreCall]) -> Fnv1a {
    let mut h = Fnv1a::default();
    for c in calls {
        h.entry(c.family, &c.prompt, &c.candidates, &c.scored);
    }
    h
}

/// The hash of `calls` with each result replaced by `rescored[i]`.
pub fn rescored_hash(calls: &[ScoreCall], rescored: &[Scored]) -> Fnv1a {
    assert_eq!(calls.len(), rescored.len());
    let mut h = Fnv1a::default();
    for (c, s) in calls.iter().zip(rescored) {
        h.entry(c.family, &c.prompt, &c.candidates, s);
    }
    h
}

/// Re-scores every call on `rt`, clearing its cache before each one.
/// Progress goes to stderr.
pub fn rescore_cold(rt: &mut Runtime, calls: &[ScoreCall]) -> Vec<Scored> {
    let mut out = Vec::with_capacity(calls.len());
    for (i, c) in calls.iter().enumerate() {
        if i % 256 == 0 || i + 1 == calls.len() {
            eprint!("\rfluentim-eval: cold-prefill call {}/{}", i + 1, calls.len());
        }
        rt.clear_cache();
        out.push(rt.score(c.family, &c.prompt, &c.candidates));
    }
    if !calls.is_empty() {
        eprintln!();
    }
    out
}

/// The `== golden ==` section of `calls` and their cold re-scoring.
pub fn section(calls: &[ScoreCall], cold: &[Scored]) -> Section {
    let mut s = Section::new("golden");
    s.line(format!("score calls: {}", calls.len()));
    let too_long = calls.iter().filter(|c| matches!(c.scored, Scored::TooLong { .. })).count();
    s.line(format!("too-long calls: {too_long}"));
    s.line(format!("score-dump hash: {}", score_dump_hash(calls).hex()));
    s.line(format!("cold-prefill hash: {}", rescored_hash(calls, cold).hex()));
    s
}
