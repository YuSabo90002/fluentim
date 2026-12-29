//! English / Japanese word classes on fluentim's own pieces: the romaji composer of
//! [`crate::kana`] and the SCOWL-only word lookup of [`crate::words`]
//! ([`is_known_word`], [`split_words`]): no typo correction and no learning, and no
//! other word table (`english.tsv`, `tech_terms.tsv`, `vrchat.tsv` are not read).
//! The class depends on the lowercase spelling of the
//! keystrokes only, never on their case or on a modifier; capitals mark English on
//! their own ([`capital_spans`]).

use crate::kana::{Composer, to_hiragana};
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

/// Readings a Japanese part after a capitalized word starts with (particles, and
/// `です` `する` after a noun).
const PARTICLES: [&str; 15] = ["は", "が", "を", "に", "で", "の", "へ", "と", "も", "や", "から", "まで", "より", "です", "する"];

/// Without word starts from the conversion, fewest kana of a Japanese part after a
/// capitalized word that is not a particle alone (`Tokyo|nisumu`; not `Taka|hashi`).
const PARTICLE_REST: usize = 3;

/// The kana of `keys`, with unfinished romaji at the end resolved unless
/// `open`.
fn kana_of(keys: &str, open: bool) -> String {
    let mut c = Composer::new();
    c.push_str(keys);
    if !open {
        c.flush();
    }
    c.kana().to_string()
}

/// The English words that capitals mark in one letter run (owner ruling 2026-12-28
/// 「2」, docs/capital-english-plan.md): byte ranges of `run`, ascending, apart.
///
/// A word starts at a capital at the head of the run or right after a lowercase letter,
/// a digit or `-` (`Kyouha`, `kyouhaA`), and runs up to the next such capital. It ends
/// earlier where Japanese starts again:
///
/// - right after two or more capitals (`AI|nituite`, `OK|desu`);
/// - unless the whole word is a listed English word (`Plan`, `Snake`): right after a
///   single capital that does not compose with the next key (`M|saizu`, `T|shatsu`,
///   `X|nitoukou`, `N|nitoukou`);
///   right after a single capital that follows an English word, before a particle
///   (`TypeA|nohou`); at the end of a lowercase English word of `english` that starts
///   with the capital, before a particle (`Github|nipushsuru`); or before a particle where the best conversion of the word's
///   reading (`word_starts`) starts a word (`Takahashi|ha`, `Tanaka|gahashitta`; not
///   `Ki|noshita`, 木下). Without word starts: the first place where only a particle
///   is left, else the first particle followed by at least [`PARTICLE_REST`] kana.
///
/// `english` are the run's English words found from its lowercase spelling, as byte
/// ranges. The Japanese part must have no capital and, apart from those words, read
/// without leftover letters. Words that meet are one word (`Key` + `Board`). With `open`, the run's end may be
/// unfinished romaji.
pub fn capital_spans(
    run: &str,
    open: bool,
    english: &[(usize, usize)],
    word_starts: &dyn Fn(&str) -> Option<Vec<usize>>,
) -> Vec<(usize, usize)> {
    let b = run.as_bytes();
    let starts: Vec<usize> = (0..b.len())
        .filter(|&i| {
            b[i].is_ascii_uppercase()
                && (i == 0 || b[i - 1].is_ascii_lowercase() || b[i - 1].is_ascii_digit() || b[i - 1] == b'-')
        })
        .collect();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (k, &s) in starts.iter().enumerate() {
        let t = starts.get(k + 1).copied().unwrap_or(b.len());
        let open = open && t == b.len();
        let typed = &run[s..t];
        let lc = typed.to_ascii_lowercase();
        // The kana of the Japanese part from `p` up to the next lowercase English word
        // (`english`), when it is not empty, has no capital, and it and the Japanese
        // between the later English words read without leftover letters.
        let rest = |p: usize| -> Option<String> {
            if run[s + p..t].bytes().any(|c| c.is_ascii_uppercase()) {
                return None;
            }
            let mut gaps = Vec::new();
            let mut at = s + p;
            for &(a, z) in english.iter().filter(|&&(a, _)| a >= s + p && a < t) {
                gaps.push((at, a));
                at = z.min(t);
            }
            gaps.push((at, t));
            let mut first = None;
            for (a, z) in gaps.iter().copied().filter(|(a, z)| a < z || *a == s + p) {
                let kana = kana_of(&run[a..z].to_ascii_lowercase(), open && z == t);
                if (a == s + p && kana.is_empty()) || has_letters(&kana) {
                    return None;
                }
                first.get_or_insert(kana);
            }
            first
        };
        let caps = b[s..t].iter().take_while(|c| c.is_ascii_uppercase()).count();
        let end = if caps == lc.len() {
            t
        } else if caps >= 2 && rest(caps).is_some() {
            s + caps
        } else if is_known_word(&lc) {
            t
        } else if caps == 1
            && (lc.starts_with("nn") || to_hiragana(typed).starts_with(|c: char| c.is_ascii_alphabetic()))
            && rest(1).is_some()
        {
            s + 1
        } else {
            // Cuts before a particle: (cut, the particle alone is left, kana left with
            // unfinished romaji resolved).
            let cuts: Vec<(usize, bool, usize)> = (caps.max(1)..lc.len())
                .filter(|&p| lc.is_char_boundary(p))
                .filter_map(|p| {
                    let kana = rest(p)?;
                    let q = PARTICLES.iter().find(|q| kana.starts_with(**q))?;
                    Some((p, kana == *q, to_hiragana(&lc[p..]).chars().count()))
                })
                .collect();
            let after_word = out.last().is_some_and(|l| l.1 == s);
            let listed = english.iter().find(|&&(a, z)| a == s && z < t).map(|&(_, z)| z - s);
            let cut = if after_word && caps == 1 && cuts.iter().any(|c| c.0 == 1) {
                Some(1)
            } else if let Some(z) = listed.filter(|&z| cuts.iter().any(|c| c.0 == z)) {
                Some(z)
            } else if let Some(words) = word_starts(&kana_of(typed, open)) {
                cuts.iter().find(|c| words.contains(&kana_of(&typed[..c.0], false).chars().count())).map(|c| c.0)
            } else {
                cuts.iter().find(|c| c.1).or_else(|| cuts.iter().find(|c| c.2 >= PARTICLE_REST)).map(|c| c.0)
            };
            cut.map_or(t, |p| s + p)
        };
        match out.last_mut() {
            Some(last) if last.1 == s => last.1 = end,
            _ => out.push((s, end)),
        }
    }
    out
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

    /// Where the words of the best conversion of `reading` (hiragana, maybe with
    /// letters left as typed) start, as character positions; `None` when it cannot
    /// tell. [`capital_spans`] cuts a capitalized word at a particle only where a word
    /// starts (`Takahashi|ha`, not `Taka|hashiha`).
    fn word_starts(&self, _reading: &str) -> Option<Vec<usize>> {
        None
    }
}
