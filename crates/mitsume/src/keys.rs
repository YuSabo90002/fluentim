//! English segments of a letter run found by the pinned engine's typed-key
//! conversion (`Engine::open_keys`, public; the owner's plan of 2026-12-26 in
//! `docs/english-mixing-plan.md`, rulings 「1a、2b」 and 「1」).
//!
//! [`KeysFinder`] opens a second, light runtime of the bundle (no character
//! LM: `use_lm: false`, one thread) with the bundle's `english.dat`, and for a
//! letter run asks `open_keys` for its best conversion. The English words of
//! that conversion, found in the keystrokes in order, are the run's English
//! segments, written as the engine writes them (`Google`); the rest of the run
//! is Japanese. Only where the segments are comes from here: the judge still
//! converts the Japanese with the public `convert` and keeps each segment as
//! its spelling (INTENT C9's flow), so this never changes a kana-kanji
//! conversion.
//!
//! The answer is refused (`None`, the input machine's built-in rule decides)
//! when a word of the conversion is not in the keystrokes, or when a Japanese
//! part of the run does not read as romaji without leftover letters (the
//! engine cut an English word short, as in `commitsite` -> `c` + おっみつぃ):
//! unfinished romaji at the end of the run does not count.
//!
//! The engine is never changed and nothing else is read: no user lexicon, no
//! history, no network.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::Mutex;

use anyhow::{Context, bail};
use fluentim_input::kana::Composer;
use fluentim_input::{EnglishFinder, EnglishSpan};
use mitsume_core::romaji::compose;
use mitsume_ggml::{DeviceMode, GgmlRuntime, RuntimeOptions};

/// How many recent answers are kept: the input machine asks about the same
/// runs several times per keystroke.
const CACHE: usize = 32;

/// How many whole candidates `open_keys` keeps (only the first is read).
const K: usize = 3;

/// The English finder over `open_keys` (see the module docs).
pub struct KeysFinder {
    rt: Mutex<GgmlRuntime>,
    cache: Mutex<VecDeque<(String, Option<Vec<EnglishSpan>>)>>,
    starts: Mutex<VecDeque<(String, Option<Vec<usize>>)>>,
}

impl KeysFinder {
    /// Opens the bundle in `dir` without the character LM, on one CPU thread.
    /// Refuses a bundle whose `english.dat` the runtime did not load.
    pub fn open(dir: &Path) -> anyhow::Result<KeysFinder> {
        let opts = RuntimeOptions { device: DeviceMode::Cpu, n_threads: 1, use_lm: false, use_rev: false, ..RuntimeOptions::default() };
        let rt = GgmlRuntime::open(dir, opts)
            .map_err(anyhow::Error::msg)
            .with_context(|| format!("cannot open the Mitsume bundle {} for English words", dir.display()))?;
        if rt.engine.english().is_none() {
            bail!("the Mitsume bundle {} has no english.dat", dir.display());
        }
        Ok(KeysFinder { rt: Mutex::new(rt), cache: Mutex::new(VecDeque::new()), starts: Mutex::new(VecDeque::new()) })
    }

    fn lookup(&self, run: &str) -> Option<Vec<EnglishSpan>> {
        let lower = run.to_ascii_lowercase();
        let chars: Vec<char> = lower.chars().collect();
        let chunks = compose(&chars);
        let mut rt = self.rt.lock().unwrap_or_else(|e| e.into_inner());
        let conv = rt.engine.open_keys("", &lower, &chunks, K).ok()?;
        let text = conv.candidates().first()?.text.clone();
        drop(rt);
        spans(&lower, &text)
    }
}

/// The English words of `text` (the engine's conversion of the lowercase run
/// `lower`), as spans of `lower`; `None` when a word is not found in order, a
/// word is a single letter (a cut-off piece of a word, `c` of `commit`), or a
/// Japanese part does not read cleanly (module docs). Words inside the
/// unfinished romaji at the end of the run are left out.
pub fn spans(lower: &str, text: &str) -> Option<Vec<EnglishSpan>> {
    let mut all = Composer::new();
    all.push_str(lower);
    let unfinished = lower.len() - all.pending().len();
    let words = text
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|w| w.bytes().any(|b| b.is_ascii_alphabetic()));
    let mut out = Vec::new();
    let mut at = 0;
    for w in words {
        let off = lower[at..].find(&w.to_ascii_lowercase())?;
        let (start, end) = (at + off, at + off + w.len());
        at = end;
        if start >= unfinished {
            continue;
        }
        if w.len() < 2 {
            return None;
        }
        out.push(EnglishSpan { start, end, surface: Some(w.to_string()) });
    }
    let mut from = 0;
    let parts = out.iter().map(|s| (s.start, false)).chain([(lower.len(), true)]);
    for (to, last) in parts {
        let mut c = Composer::new();
        c.push_str(&lower[from..to]);
        if !last {
            c.flush();
        }
        if c.kana().bytes().any(|b| b.is_ascii_alphabetic()) {
            return None;
        }
        from = out.iter().find(|s| s.start == to).map_or(to, |s| s.end);
    }
    Some(out)
}

impl KeysFinder {
    /// Where the words of the best `open` conversion of `reading` start (character
    /// positions of the reading).
    fn starts_of(&self, reading: &str) -> Option<Vec<usize>> {
        let mut rt = self.rt.lock().unwrap_or_else(|e| e.into_inner());
        let conv = rt.engine.open("", reading, K).ok()?;
        let path = &conv.candidates().first()?.path;
        Some(path.iter().map(|&e| conv.edge_info(e).0).collect())
    }
}

impl EnglishFinder for KeysFinder {
    fn word_starts(&self, reading: &str) -> Option<Vec<usize>> {
        let cache = self.starts.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, hit)) = cache.iter().find(|(r, _)| r == reading) {
            return hit.clone();
        }
        drop(cache);
        let found = self.starts_of(reading);
        let mut cache = self.starts.lock().unwrap_or_else(|e| e.into_inner());
        if cache.len() >= CACHE {
            cache.pop_front();
        }
        cache.push_back((reading.to_string(), found.clone()));
        found
    }

    fn find(&self, run: &str) -> Option<Vec<EnglishSpan>> {
        let cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, hit)) = cache.iter().find(|(r, _)| r == run) {
            return hit.clone();
        }
        drop(cache);
        let found = self.lookup(run);
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        if cache.len() >= CACHE {
            cache.pop_front();
        }
        cache.push_back((run.to_string(), found.clone()));
        found
    }
}
