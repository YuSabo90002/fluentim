//! English segments of a letter run found by the pinned engine's typed-key
//! conversion with its character LM (`GgmlRuntime::convert_keys`, public; the
//! owner's plan of 2026-12-26 in `docs/english-mixing-plan.md`, rulings 「1a、2b」,
//! 「1」 and 「2」, and issue #52).
//!
//! [`KeysFinder`] opens a second runtime of the bundle with its `english.dat`
//! (one thread), for the input thread: the answer never waits for the judge, so
//! the same keys always give the same words (ruling 1a). For a letter run it asks
//! `convert_keys` for the best conversion, with the keystrokes cut into kana as
//! the input machine's own [`Composer`] cuts them ([`chunks`]). The English words
//! of that conversion, found in the keystrokes in order, are the run's English
//! segments, written as `english.dat` lists them first (`Google`, ruling 2; the
//! character LM decides where the words are, not how they are written); the rest
//! of the run is Japanese. Only the segments come from here: the judge still
//! converts the Japanese with the public `convert` and keeps each segment as its
//! spelling (INTENT C9's flow), so this never changes a kana-kanji conversion.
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
use mitsume_core::romaji::Chunk;
use mitsume_ggml::{DeviceMode, GgmlRuntime, RuntimeOptions};

/// How many recent answers are kept: the input machine asks about the same
/// runs several times per keystroke.
const CACHE: usize = 32;

/// How many whole candidates `convert_keys` keeps (only the first is read).
const K: usize = 3;

/// The English finder over `convert_keys` (see the module docs).
pub struct KeysFinder {
    rt: Mutex<GgmlRuntime>,
    cache: Mutex<VecDeque<(String, Option<Vec<EnglishSpan>>)>>,
    starts: Mutex<VecDeque<(String, Option<Vec<usize>>)>>,
}

impl KeysFinder {
    /// Opens the bundle in `dir` on one CPU thread.
    /// Refuses a bundle whose `english.dat` the runtime did not load.
    pub fn open(dir: &Path) -> anyhow::Result<KeysFinder> {
        let opts = RuntimeOptions { device: DeviceMode::Cpu, n_threads: 1, ..RuntimeOptions::default() };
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
        let mut rt = self.rt.lock().unwrap_or_else(|e| e.into_inner());
        let (candidates, _) = rt.convert_keys("", &lower, &chunks(&lower), K).ok()?;
        let mut found = spans(&lower, &candidates.first()?.text)?;
        let english = rt.engine.english()?;
        for s in &mut found {
            if let Some(written) = english.entry(&lower[s.start..s.end]).and_then(|(_, forms)| forms.first()) {
                s.surface = Some(written.clone());
            }
        }
        Some(found)
    }
}

/// Which keys of `keys` (ASCII) made which kana, as [`Composer`] composes them and
/// flushed at the end: the composition `convert_keys` takes, covering the keys in
/// order. Composed here and not with the engine's own romaji table, which differs
/// from the input machine's (`xn`, `tch`).
pub fn chunks(keys: &str) -> Vec<Chunk> {
    let mut c = Composer::new();
    let mut out: Vec<Chunk> = Vec::new();
    let mut start = 0;
    for (i, key) in keys.chars().enumerate() {
        c.push(key);
        let kana = c.take_kana();
        if !kana.is_empty() {
            let end = i + 1 - c.pending().len();
            out.push(Chunk { start, end, kana });
            start = end;
        }
    }
    c.flush();
    let kana = c.take_kana();
    if !kana.is_empty() {
        out.push(Chunk { start, end: keys.len(), kana });
    }
    out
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
