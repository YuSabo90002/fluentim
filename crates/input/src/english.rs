//! English / Japanese word classes (sekkai M007 SC1, E1, E2, E13).
//!
//! Only the judging functions of [`sweet_engine::english`] are used
//! ([`is_known_word`], [`split_words`]): no typo correction and no learning
//! (sekkai M007 N1, N2). The class depends on the lowercase spelling of the
//! keystrokes only, never on their case or on a modifier (sekkai M007 E5, N3).

use sweet_engine::english::{is_known_word, split_words};
use sweet_engine::romaji::Composer;

/// The class of one word of keystrokes (sekkai M007 E1).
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
    if has_letters(&read(keys)) {
        WordClass::English
    } else if is_known_word(keys) {
        WordClass::Both
    } else {
        WordClass::Japanese
    }
}

/// Most kana read before the first leftover letter for which the whole run is the
/// English segment (sekkai M007 E2, INTENT Corrections C5: `is`, `of`, `kak`).
const SHORT_KANA: usize = 2;

/// The English segment at the end of one letter run (sekkai M007 E2): the byte offset
/// in `run` where its keystrokes start, and its class (`English` or `Both`).
///
/// With letters left after romaji: the whole run when at most [`SHORT_KANA`] kana are
/// read before the first leftover letter; otherwise the trailing word, a listed word
/// ([`is_known_word`]) or a word of [`split_words`], cut where the part before it reads
/// without letters (`kyouhatest` -> 6); without one, the smallest such tail
/// (`kyouhaxyz` -> 6). Without leftover letters: `(0, Both)` when the whole run is
/// `Both`, otherwise `None` (no listed word is cut out of a run: `dekite`).
pub fn english_word(run: &str) -> Option<(usize, WordClass)> {
    let lc = run.to_ascii_lowercase();
    let reading = read(&lc);
    let Some(first) = reading.char_indices().find(|(_, c)| c.is_ascii_alphabetic()).map(|(i, _)| i) else {
        return (classify(run) == WordClass::Both).then_some((0, WordClass::Both));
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
    let known = cuts.iter().rev().copied().find(|&p| is_known_word(&lc[p..]));
    let split = || {
        split_words(&lc, &reading)
            .into_iter()
            .filter_map(|(_, keys)| lc.strip_suffix(keys.as_str()).map(str::len))
            .find(|p| cuts.contains(p))
    };
    let at = known.or_else(split).or_else(|| cuts.last().copied()).unwrap_or(0);
    Some((at, WordClass::English))
}
