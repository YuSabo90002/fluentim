//! Temporary (T003 deletes it): the own composer and word classes against
//! sweet-engine's.
//!
//! - `fluentim_input::kana::Composer` against `sweet_engine::romaji::Composer` with
//!   the default table: `kana()` and `pending()` after every key and after `flush`
//!   (on a clone at every step), over every key string up to a bound.
//! - `fluentim_input::own_english::{classify, english_word}` against
//!   `fluentim_input::{classify, english_word}` over every SCOWL word and a set of
//!   mixed runs; a difference is allowed only where a spelling of the dropped
//!   `english.tsv`, `tech_terms.tsv` or `vrchat.tsv` is the whole run or the English
//!   segment that the old or the own path cuts out of it (`aging`: the old path cuts
//!   `ng`, an english.tsv spelling).

use fluentim_input::kana::Composer as Own;
use fluentim_input::{WordClass, own_english};
use sweet_engine::romaji::Composer as Old;

const ENGLISH_TSV: &str = include_str!("../../engine/src/english.tsv");
const TECH_TSV: &str = include_str!("../../engine/src/tech_terms.tsv");
const VRCHAT_TSV: &str = include_str!("../../engine/src/vrchat.tsv");
const SCOWL: &str = include_str!("../src/english_words.txt");

/// Depth-first over every key string up to `depth` keys from `alphabet`, comparing
/// both composers after each key and, on clones, after `flush`. Returns the number
/// of strings checked.
fn walk(old: &Old, own: &Own, keys: &mut String, alphabet: &[char], depth: usize) -> usize {
    let (mut fo, mut fn_) = (old.clone(), own.clone());
    fo.flush();
    fn_.flush();
    assert_eq!((fo.kana(), fo.pending()), (fn_.kana(), fn_.pending()), "flush after {keys:?}");
    if depth == 0 {
        return 1;
    }
    let mut n = 1;
    for &k in alphabet {
        let (mut o, mut w) = (old.clone(), own.clone());
        o.push(k);
        w.push(k);
        keys.push(k);
        assert_eq!((o.kana(), o.pending()), (w.kana(), w.pending()), "after {keys:?}");
        n += walk(&o, &w, keys, alphabet, depth - 1);
        keys.pop();
    }
    n
}

fn check(alphabet: &str, depth: usize) -> usize {
    let alphabet: Vec<char> = alphabet.chars().collect();
    walk(&Old::new(), &Own::new(), &mut String::new(), &alphabet, depth)
}

#[test]
fn composer_matches_on_every_short_key_string() {
    let n = check("abcdefghijklmnopqrstuvwxyz0123456789-',.[]/~!?", 3);
    assert_eq!(n, 1 + 46 + 46 * 46 + 46 * 46 * 46);
}

#[test]
fn composer_matches_on_longer_strings_of_tricky_keys() {
    check("kntsyhaiuo'1.,z-", 5);
    check("nxltwvcqjdfgu", 5);
    check("KNtYA0１５,.", 4);
}

#[test]
fn composer_matches_on_every_scowl_word() {
    for w in words() {
        let (mut o, mut n) = (Old::new(), Own::new());
        o.push_str(w);
        n.push_str(w);
        assert_eq!((o.kana(), o.pending()), (n.kana(), n.pending()), "{w}");
        o.flush();
        n.flush();
        assert_eq!(o.kana(), n.kana(), "{w}");
    }
}

fn words() -> impl Iterator<Item = &'static str> {
    SCOWL.lines().filter(|l| !l.is_empty() && !l.starts_with('#'))
}

/// Typed keys of the dropped tables' ASCII spellings, lowercase, without the
/// separators a typist may leave out.
fn dropped_keys() -> Vec<String> {
    let english = ENGLISH_TSV.lines().filter_map(|l| l.split('\t').next());
    let terms = TECH_TSV.lines().chain(VRCHAT_TSV.lines()).filter_map(|l| l.split('\t').nth(1));
    let mut out: Vec<String> = english
        .chain(terms)
        .filter(|s| !s.starts_with('#') && s.is_ascii() && s.bytes().any(|b| b.is_ascii_alphabetic()))
        .map(|s| s.chars().filter(|c| !matches!(c, ' ' | '.' | '-' | '_')).collect::<String>().to_ascii_lowercase())
        .collect();
    out.sort();
    out.dedup();
    out
}

type Classes = (WordClass, Option<(usize, WordClass)>);

/// Whether a dropped spelling explains a difference: the run is one (its class), or
/// the English segment the old or the own path cuts out of the run is one.
fn explained(run: &str, old: Classes, own: Classes, dropped: &[String]) -> bool {
    let lc = run.to_ascii_lowercase();
    let tails = [old.1, own.1].into_iter().flatten().map(|(at, _)| &lc[at..]);
    let segments: Vec<&str> = std::iter::once(lc.as_str()).chain(tails).collect();
    dropped.iter().any(|k| segments.contains(&k.as_str()))
}

/// Compares the classes of `run`; returns whether they differ (only allowed when a
/// dropped spelling explains it).
fn compare(run: &str, dropped: &[String]) -> bool {
    let old = (fluentim_input::classify(run), fluentim_input::english_word(run));
    let own = (own_english::classify(run), own_english::english_word(run));
    if old == own {
        return false;
    }
    assert!(explained(run, old, own, dropped), "{run}: old {old:?}, own {own:?}");
    true
}

#[test]
fn classes_match_on_every_scowl_word() {
    let dropped = dropped_keys();
    let differ: Vec<&str> = words().filter(|w| compare(w, &dropped)).collect();
    eprintln!("SCOWL words whose class differs (dropped tables): {}, e.g. {:?}", differ.len(), &differ[..differ.len().min(20)]);
}

#[test]
fn classes_match_on_mixed_runs() {
    let dropped = dropped_keys();
    let fixed = [
        "kyouhatest", "kyouhaxyz", "kyouhasystemctl", "dekite", "kak", "is", "of", "kinoutest",
        "watashihagithubwotukau", "konnnichiha", "made", "kite", "hello", "desk", "testnobest",
        "ubuntunitsuite", "imewotukau", "apiwoyobu", "vrchatdeasobu", "googledesu", "bxkaisyanox",
        "sushi", "kon'ya", "n1", "5.5", "Test", "KyouHaTEST",
    ];
    let mut runs: Vec<String> = fixed.iter().map(|s| s.to_string()).collect();
    let sample: Vec<String> = words()
        .step_by(37)
        .map(str::to_string)
        .chain(dropped.iter().filter(|k| k.bytes().all(|b| b.is_ascii_alphanumeric())).cloned())
        .collect();
    for w in sample {
        runs.push(w.to_string());
        runs.push(format!("kyouha{w}"));
        runs.push(format!("{w}desu"));
        runs.push(format!("watashiha{w}wo"));
    }
    let differ = runs.iter().filter(|r| compare(r, &dropped)).count();
    eprintln!("mixed runs: {} checked, {differ} differ (dropped tables)", runs.len());
}
