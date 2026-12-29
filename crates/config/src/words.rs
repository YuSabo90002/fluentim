//! The user's words `$XDG_CONFIG_HOME/fluentim/words.tsv` (beside
//! `config.txt`): reading, tab, surface, and for an adjective a tab and
//! [`ADJECTIVE`]. A blank line and one starting with `#` are skipped.
//!
//! Pure functions, as in [`crate::edit`]: [`parse_words`] for the IME, and
//! [`add_word`], [`replace_word`] and [`remove_word`] for the settings app,
//! which leave the other lines as they are. The settings app is the only
//! writer. A line that cannot be used is skipped, with one warning that names
//! its number and never its text, so one typing error does not lose the rest.

pub use fluentim_rule::UserWord;

/// The third column of an adjective.
pub const ADJECTIVE: &str = "形容詞";
/// The first line of a new file.
const HEADER: &str = "# fluentim の単語登録: 読み<タブ>単語。活用する形容詞は、後ろに <タブ>形容詞\n";
/// The engine's limits, in characters.
const MAX_READING: usize = 32;
const MAX_SURFACE: usize = 64;

/// The word as the IME uses it: trimmed, with the reading in hiragana. An
/// error (one line, without the text) when it cannot be registered.
pub fn check_word(reading: &str, surface: &str, adjective: bool) -> Result<UserWord, String> {
    let reading: String = reading
        .trim()
        .chars()
        .map(|c| match c {
            'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
            _ => c,
        })
        .collect();
    let surface = surface.trim();
    if reading.is_empty() {
        return Err("読みを入れてください".to_string());
    }
    if !reading.chars().all(|c| matches!(c, 'ぁ'..='ゖ' | 'ー')) {
        return Err("読みは、ひらがなで入れてください".to_string());
    }
    if reading.chars().count() > MAX_READING {
        return Err(format!("読みは {MAX_READING} 文字までです"));
    }
    if surface.is_empty() {
        return Err("単語を入れてください".to_string());
    }
    if surface.chars().any(char::is_control) {
        return Err("単語にタブや改行は入れられません".to_string());
    }
    if surface.chars().count() > MAX_SURFACE {
        return Err(format!("単語は {MAX_SURFACE} 文字までです"));
    }
    let inflects = |s: &str, ends: &[char]| s.strip_suffix(ends).is_some_and(|stem| !stem.is_empty());
    if adjective && !(inflects(&reading, &['い']) && inflects(surface, &['い', 'イ'])) {
        return Err("形容詞は、読みも単語も「い」で終わる形で入れてください".to_string());
    }
    Ok(UserWord { reading, surface: surface.to_string(), adjective })
}

/// The word of a line without its line ending; `None` for a blank line or a
/// comment.
fn check_line(line: &str) -> Option<Result<UserWord, String>> {
    if line.trim().is_empty() || line.starts_with('#') {
        return None;
    }
    let fields: Vec<&str> = line.split('\t').collect();
    Some(match fields[..] {
        [reading, surface] => check_word(reading, surface, false),
        [reading, surface, kind] if kind.trim().is_empty() => check_word(reading, surface, false),
        [reading, surface, kind] if kind.trim() == ADJECTIVE => check_word(reading, surface, true),
        [_, _, _] => Err(format!("3 列目に書けるのは「{ADJECTIVE}」だけです")),
        _ => Err("「読み<タブ>単語」の形ではありません".to_string()),
    })
}

/// The lines of `text`, each with its ending. Windows Notepad may put a BOM
/// before the first.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.strip_prefix('\u{feff}').unwrap_or(text).split_inclusive('\n')
}

fn word_of(line: &str) -> Option<UserWord> {
    check_line(crate::edit::without_ending(line))?.ok()
}

fn same(a: &UserWord, b: &UserWord) -> bool {
    a.reading == b.reading && a.surface == b.surface
}

/// The words in the file's order and a warning per line skipped. Of two lines
/// with the same reading and surface the first counts.
pub fn parse_words(text: &str) -> (Vec<UserWord>, Vec<String>) {
    let (mut words, mut warnings) = (Vec::new(), Vec::new());
    let mut seen = std::collections::HashSet::new();
    for (i, line) in lines(text).enumerate() {
        match check_line(crate::edit::without_ending(line)) {
            Some(Ok(word)) => {
                if seen.insert((word.reading.clone(), word.surface.clone())) {
                    words.push(word);
                }
            }
            Some(Err(e)) => warnings.push(format!("words.tsv:{}: {e}", i + 1)),
            None => {}
        }
    }
    (words, warnings)
}

fn line_of(word: &UserWord) -> String {
    let kind = if word.adjective { format!("\t{ADJECTIVE}") } else { String::new() };
    format!("{}\t{}{kind}", word.reading, word.surface)
}

/// `text` with `word` as its last line. An error when it is registered.
pub fn add_word(text: &str, word: &UserWord) -> Result<String, String> {
    if lines(text).filter_map(word_of).any(|w| same(&w, word)) {
        return Err("同じ読みと単語が、もう登録されています".to_string());
    }
    let mut out = if text.is_empty() { HEADER.to_string() } else { text.to_string() };
    let ending = if out.contains("\r\n") { "\r\n" } else { "\n" };
    if !out.ends_with('\n') {
        out.push_str(ending);
    }
    out.push_str(&line_of(word));
    out.push_str(ending);
    Ok(out)
}

/// `text` with `new` in the place of `old`. An error when `old` is gone (the
/// file was changed elsewhere) or `new` is another registered word.
pub fn replace_word(text: &str, old: &UserWord, new: &UserWord) -> Result<String, String> {
    if !same(old, new) && lines(text).filter_map(word_of).any(|w| same(&w, new)) {
        return Err("同じ読みと単語が、もう登録されています".to_string());
    }
    rewrite(text, old, Some(new)).ok_or_else(|| "直す単語が見つかりません".to_string())
}

/// `text` without `word`; as it is when the word is not there.
pub fn remove_word(text: &str, word: &UserWord) -> String {
    rewrite(text, word, None).unwrap_or_else(|| text.to_string())
}

/// Puts `new` in the first line of `old` and drops its other lines; `None`
/// when there is none.
fn rewrite(text: &str, old: &UserWord, mut new: Option<&UserWord>) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut found = false;
    for line in lines(text) {
        if !word_of(line).is_some_and(|w| same(&w, old)) {
            out.push_str(line);
            continue;
        }
        found = true;
        if let Some(new) = new.take() {
            out.push_str(&line_of(new));
            out.push_str(&line[crate::edit::without_ending(line).len()..]);
        }
    }
    found.then_some(out)
}
