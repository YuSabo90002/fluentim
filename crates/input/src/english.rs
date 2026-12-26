//! English / Japanese word classes on fluentim's own pieces: the romaji composer of
//! [`crate::kana`] and the SCOWL-only word lookup of [`crate::words`]
//! ([`is_known_word`], [`split_words`]): no typo correction and no learning, and no
//! other word table (`english.tsv`, `tech_terms.tsv`, `vrchat.tsv` are not read).
//! The class depends on the lowercase spelling of the
//! keystrokes only, never on their case or on a modifier.

use crate::kana::to_hiragana;
use crate::words::{is_known_word, split_words};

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
    to_hiragana(&keys.to_ascii_lowercase())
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

/// One English segment of a letter run that an [`EnglishFinder`] found: the byte range
/// `[start, end)` of its keystrokes in the run, and how the word is written
/// (`Google` for `google`) when the finder knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnglishSpan {
    pub start: usize,
    pub end: usize,
    pub surface: Option<String>,
}

/// Finds the English segments of a letter run (keystrokes: ASCII letters, with digits
/// and `-` between them, starting with a letter; the last ones may be unresolved
/// romaji), anywhere in the run, not only at its end (`googletokeiyakusuru` ->
/// `google`). The spans are ascending and do not overlap. `None` leaves the run to the
/// built-in rule ([`english_word`]).
///
/// The input machine asks it for every letter run it looks at, several times per
/// keystroke with the same run, so an implementation should keep its recent answers.
pub trait EnglishFinder: Send + Sync {
    fn find(&self, run: &str) -> Option<Vec<EnglishSpan>>;
}
