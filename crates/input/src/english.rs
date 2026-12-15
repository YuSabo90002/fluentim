//! English / Japanese word classes.
//!
//! Only the judging functions of [`sweet_engine::english`] are used
//! ([`is_known_word`], [`split_words`]): no typo correction and no learning.
//! The class depends on the lowercase spelling of the
//! keystrokes only, never on their case or on a modifier.
//!
//! The rules live in a private core over a [`Words`] backend: [`classify`] and
//! [`english_word`] use sweet-engine's composer and word lookup, and
//! [`crate::own_english`] uses fluentim's own ([`crate::kana`], [`crate::words`]).

use sweet_engine::english::{is_known_word, split_words};
use sweet_engine::romaji::Composer;

/// The pieces the word-class rules read: the flushed reading of lowercase keys, the
/// known-word test and the word split.
pub(crate) struct Words {
    pub(crate) read: fn(&str) -> String,
    pub(crate) is_known_word: fn(&str) -> bool,
    pub(crate) split_words: fn(&str, &str) -> Vec<(String, String)>,
}

/// The sweet-engine backend.
const OLD: Words = Words { read, is_known_word, split_words };

/// The class of one word of keystrokes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordClass {
    /// Romaji leaves ASCII letters in the reading.
    English,
    /// Romaji reads every letter, and the word list has the spelling (made, kite).
    Both,
    /// Anything else (kyou, ka, a, I).
    Japanese,
}

/// The reading of `keys` typed in lowercase, unfinished romaji resolved as on a flush
/// (`n` -> ん, other letters as typed).
fn read(keys: &str) -> String {
    let mut c = Composer::new();
    c.push_str(&keys.to_ascii_lowercase());
    c.flush();
    c.kana().to_string()
}

fn has_letters(s: &str) -> bool {
    s.bytes().any(|b| b.is_ascii_alphabetic())
}

/// Classifies one word of keystrokes (ASCII letters, digits, `-`; any case): `English`
/// when ASCII letters are left after romaji, otherwise `Both` when
/// [`is_known_word`] has it, otherwise `Japanese`. The case does not change the result.
pub fn classify(keys: &str) -> WordClass {
    classify_with(&OLD, keys)
}

pub(crate) fn classify_with(w: &Words, keys: &str) -> WordClass {
    if has_letters(&(w.read)(&keys.to_ascii_lowercase())) {
        WordClass::English
    } else if (w.is_known_word)(keys) {
        WordClass::Both
    } else {
        WordClass::Japanese
    }
}

/// Most kana read before the first leftover letter for which the whole run is the
/// English segment (`is`, `of`, `kak`).
const SHORT_KANA: usize = 2;

/// The English segment at the end of one letter run: the byte offset
/// in `run` where its keystrokes start, and its class (`English` or `Both`).
///
/// With letters left after romaji: the whole run when at most [`SHORT_KANA`] kana are
/// read before the first leftover letter; otherwise the trailing word, a listed word
/// ([`is_known_word`]) or a word of [`split_words`], cut where the part before it reads
/// without letters (`kyouhatest` -> 6); without one, the smallest such tail
/// (`kyouhaxyz` -> 6). Without leftover letters: `(0, Both)` when the whole run is
/// `Both`, otherwise `None` (no listed word is cut out of a run: `dekite`).
pub fn english_word(run: &str) -> Option<(usize, WordClass)> {
    english_word_with(&OLD, run)
}

pub(crate) fn english_word_with(w: &Words, run: &str) -> Option<(usize, WordClass)> {
    let read = w.read;
    let lc = run.to_ascii_lowercase();
    let reading = read(&lc);
    let Some(first) = reading.char_indices().find(|(_, c)| c.is_ascii_alphabetic()).map(|(i, _)| i) else {
        return (classify_with(w, run) == WordClass::Both).then_some((0, WordClass::Both));
    };
    if reading[..first].chars().count() <= SHORT_KANA {
        return Some((0, WordClass::English));
    }
    // Cuts (the start too) whose left part reads without letters and whose two parts,
    // read alone, give the reading of the run: the tail holds every leftover letter.
    let cuts: Vec<usize> = (0..lc.len())
        .filter(|&p| lc.is_char_boundary(p))
        .filter(|&p| {
            let pre = read(&lc[..p]);
            !has_letters(&pre) && format!("{pre}{}", read(&lc[p..])) == reading
        })
        .collect();
    let known = cuts.iter().rev().copied().find(|&p| (w.is_known_word)(&lc[p..]));
    let split = || {
        (w.split_words)(&lc, &reading)
            .into_iter()
            .filter_map(|(_, keys)| lc.strip_suffix(keys.as_str()).map(str::len))
            .find(|p| cuts.contains(p))
    };
    let at = known.or_else(split).or_else(|| cuts.last().copied()).unwrap_or(0);
    Some((at, WordClass::English))
}
