//! Changes one key in the text of `config.txt` and leaves the rest as the user
//! wrote it: comments, blank lines, order, unknown keys and line endings.
//!
//! Pure functions from text to text; the settings app reads and writes the
//! file. They read a line as [`crate::parse_config`] does.

use crate::Settings;

/// The key and the byte range of the trimmed value of a line without its line
/// ending; `None` for a blank line, a comment or a line without `=`.
fn key_value(line: &str) -> Option<(&str, std::ops::Range<usize>)> {
    let code = line.split_once('#').map_or(line, |(before, _)| before);
    let eq = code.find('=')?;
    let value = &code[eq + 1..];
    let start = eq + 1 + (value.len() - value.trim_start().len());
    Some((code[..eq].trim(), start..start + value.trim().len()))
}

/// `line` without its `\n` or `\r\n`.
pub(crate) fn without_ending(line: &str) -> &str {
    let line = line.strip_suffix('\n').unwrap_or(line);
    line.strip_suffix('\r').unwrap_or(line)
}

/// `text` with `key` set to `value`. The value is replaced in the last line of
/// the key (the one in effect); a key not written yet is added as a last line.
/// An error (one line) for an unknown key and for a value the key cannot hold.
pub fn set_key(text: &str, key: &str, value: &str) -> Result<String, String> {
    let value = value.trim();
    if value.contains(['#', '\n', '\r']) {
        return Err("# と改行は書けません".to_string());
    }
    if !Settings::default().set(key, value)? {
        return Err(format!("知らない key {key:?} です"));
    }
    let mut at = 0;
    let mut last = None;
    for line in text.split_inclusive('\n') {
        if let Some((k, range)) = key_value(without_ending(line))
            && k == key
        {
            last = Some(at + range.start..at + range.end);
        }
        at += line.len();
    }
    let mut out = text.to_string();
    match last {
        Some(range) => {
            // `key =value` and `key=value` stay as written; an empty value
            // before a comment keeps a space on both sides.
            let mut new = value.to_string();
            if range.is_empty() && !value.is_empty() {
                if text[..range.start].ends_with('=') {
                    new.insert(0, ' ');
                }
                if text[range.end..].starts_with('#') {
                    new.push(' ');
                }
            }
            out.replace_range(range, &new);
        }
        None => {
            let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
            if !out.is_empty() && !out.ends_with('\n') {
                out.push_str(ending);
            }
            out.push_str(format!("{key} = {value}").trim_end());
            out.push_str(ending);
        }
    }
    Ok(out)
}

/// `text` without the lines of `key`, so that its default is in effect.
pub fn remove_key(text: &str, key: &str) -> String {
    text.split_inclusive('\n')
        .filter(|line| key_value(without_ending(line)).is_none_or(|(k, _)| k != key))
        .collect()
}
