//! English words from the SCOWL list only (`english_words.txt`, Kevin Atkinson's
//! notice in its header and in `assets/licenses/english-words.txt`).
//!
//! The list is sorted: `#` header lines, then one lowercase word of 4+ letters per
//! line. [`is_known_word`] asks whether a word is one of those lines. The reading
//! index maps the reading typing a listed word gives when its keys are not romaji
//! (`test` -> てst), and that reading with the final consonant doubled by the next
//! word's first key (`discordde` -> ぢscおrっで), to the word; the first word in
//! list order keeps a reading. Unlike the earlier upstream index, it has **no**
//! bundled-reading exclusion: no other table removes readings from it, so every
//! listed word's readings are in it.
//!
//! The index is built once per process, at its first use or by [`warm`]
//! (`InputMachine` construction calls it).

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::kana::to_hiragana;

/// The SCOWL list (size 35, US), the only copy in the repository.
const LIST: &str = include_str!("english_words.txt");

/// The word lines of [`LIST`], in list (sorted) order.
fn words() -> &'static [&'static str] {
    static WORDS: OnceLock<Vec<&'static str>> = OnceLock::new();
    WORDS.get_or_init(|| LIST.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect())
}

/// Whether the lowercased `word` is a word line of the SCOWL list (nothing else:
/// no other table is read).
pub fn is_known_word(word: &str) -> bool {
    let word = word.to_ascii_lowercase();
    words().binary_search(&word.as_str()).is_ok()
}

fn has_letters(s: &str) -> bool {
    s.bytes().any(|b| b.is_ascii_alphabetic())
}

/// The readings of one listed word whose keys are not romaji: its reading and, when
/// that ends in a consonant other than `n`, the reading with that consonant typed
/// as っ (if letters still remain).
fn readings(word: &str) -> Vec<String> {
    if word.len() < 4 || !word.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Vec::new();
    }
    let reading = to_hiragana(word);
    if !has_letters(&reading) {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(2);
    if let Some(last) = reading.chars().last().filter(|c| c.is_ascii_alphabetic() && *c != 'n') {
        let doubled = format!("{}っ", &reading[..reading.len() - last.len_utf8()]);
        if has_letters(&doubled) {
            out.push(doubled);
        }
    }
    out.insert(0, reading);
    out
}

fn index() -> &'static HashMap<String, &'static str> {
    static INDEX: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut map = HashMap::new();
        for &word in words() {
            for r in readings(word) {
                map.entry(r).or_insert(word);
            }
        }
        map
    })
}

/// Builds the reading index now if it is not built yet (a no-op afterwards).
pub(crate) fn warm() {
    index();
}

/// The listed word whose typed keys give `reading` (てst -> test), from the reading
/// index described in the module documentation.
pub fn index_word(reading: &str) -> Option<&'static str> {
    index().get(reading).copied()
}

/// Words in typed keys that romaji splits around a little kana
/// (`kyouhasystemctl` reads きょうはsysてmctl): runs of ASCII letters in `reading`
/// joined across at most two other characters between them. For each joined span
/// that the reading index does not have, returns (span, keys), where `keys` is the
/// part of `raw` that types the span (found by reading prefixes of `raw`); a span
/// whose keys cannot be found is left out.
pub fn split_words(raw: &str, reading: &str) -> Vec<(String, String)> {
    let chars: Vec<(usize, char)> = reading.char_indices().collect();
    let letter = |i: usize| chars.get(i).is_some_and(|(_, c)| c.is_ascii_alphabetic());
    let run_end = |mut i: usize| {
        while letter(i) {
            i += 1;
        }
        i
    };
    let byte = |i: usize| chars.get(i).map_or(reading.len(), |&(at, _)| at);
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !letter(i) {
            i += 1;
            continue;
        }
        let start = i;
        let mut end = run_end(i);
        let mut joined = false;
        // Join the next run while one or two other characters separate it.
        loop {
            let gap = (end..chars.len()).take(3).take_while(|&k| !letter(k)).count();
            if !(1..=2).contains(&gap) || !letter(end + gap) {
                break;
            }
            end = run_end(end + gap);
            joined = true;
        }
        if joined {
            let (from, to) = (byte(start), byte(end));
            let span = &reading[from..to];
            if index_word(span).is_none() {
                if let Some(keys) = keys_between(raw, &reading[..from], &reading[..to]) {
                    out.push((span.to_string(), keys));
                }
            }
        }
        i = end;
    }
    out
}

/// The keys of `raw` between its shortest prefix reading `before` and its shortest
/// prefix reading `upto`.
fn keys_between(raw: &str, before: &str, upto: &str) -> Option<String> {
    let prefix_reading = |text: &str| {
        (0..=raw.len()).filter(|&at| raw.is_char_boundary(at)).find(|&at| to_hiragana(&raw[..at]) == text)
    };
    let (a, b) = (prefix_reading(before)?, prefix_reading(upto)?);
    (a < b).then(|| raw[a..b].to_string())
}
