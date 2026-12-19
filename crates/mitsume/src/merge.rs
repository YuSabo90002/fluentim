//! Merging the learned histories of several processes (Windows: every app
//! that types runs its own copy of the text service, and all of them share one
//! set of files).
//!
//! Each process keeps the text it last read or wrote (the base). When it
//! writes, it re-reads the file under an exclusive lock and adds only what it
//! learned since the base: the file becomes `disk + (ours - base)`. So two
//! processes that learn at the same time both keep what they learned, and
//! what another process removed (a word evicted for room, a file deleted to
//! forget everything) stays removed unless this process learned it again.
//!
//! Both functions work on the engine's own TSV text (see [`crate::learn`]) and
//! give text the engine reads back; the engine then applies its own limits
//! (capacity, eviction). A line that does not parse is skipped; a disk text
//! whose header does not parse counts as no file. Nothing here touches files.

use std::collections::HashMap;

/// The confirmed history's rows: `reading surface class count chosen last left right`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct HistoryRow {
    reading: String,
    surface: String,
    class: String,
    count: u32,
    chosen: u32,
    last: u64,
    left: String,
    right: String,
}

impl HistoryRow {
    fn parse(line: &str) -> Option<HistoryRow> {
        let f: Vec<&str> = line.split('\t').collect();
        let [reading, surface, class, count, chosen, last, left, right] = f.as_slice() else { return None };
        let row = HistoryRow {
            reading: reading.to_string(),
            surface: surface.to_string(),
            class: class.to_string(),
            count: count.parse().ok()?,
            chosen: chosen.parse().ok()?,
            last: last.parse().ok()?,
            left: left.to_string(),
            right: right.to_string(),
        };
        (row.count > 0 && row.chosen <= row.count).then_some(row)
    }

    /// A word is known by reading and surface; a number format (no reading) by
    /// its counter and format.
    fn key(&self) -> (String, String, String) {
        let class = if self.reading.is_empty() { self.class.clone() } else { String::new() };
        (self.reading.clone(), self.surface.clone(), class)
    }

    fn line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            self.reading, self.surface, self.class, self.count, self.chosen, self.last, self.left, self.right
        )
    }
}

/// The comment lines at the top and the rows of a text (`None`: no text).
fn split(text: Option<&str>) -> (Vec<&str>, Vec<&str>) {
    let mut header = Vec::new();
    let mut rows = Vec::new();
    for line in text.unwrap_or("").lines() {
        let line = line.trim_end_matches('\r');
        if line.starts_with('#') && rows.is_empty() {
            header.push(line);
        } else if !line.is_empty() && !line.starts_with('#') {
            rows.push(line);
        }
    }
    (header, rows)
}

fn history_rows(text: Option<&str>) -> Vec<HistoryRow> {
    split(text).1.into_iter().filter_map(HistoryRow::parse).collect()
}

/// The confirmed history (`history.tsv`) on disk plus what this process
/// learned since `base`: counts and times chosen grow by ours minus base, the
/// last commit is the later one (with its context), and a word new here is
/// added. A word ours left as it was in `base` but `disk` no longer has stays
/// out. `None` texts are no file.
pub fn merge_history(base: Option<&str>, ours: &str, disk: Option<&str>) -> String {
    if base == disk {
        return ours.to_string();
    }
    let base_rows: HashMap<_, _> = history_rows(base).into_iter().map(|r| (r.key(), r)).collect();
    let ours_rows = history_rows(Some(ours));
    let mut out: Vec<HistoryRow> = history_rows(disk);
    let mut at: HashMap<_, usize> = HashMap::new();
    out.retain(|r| at.insert(r.key(), 0).is_none());
    for (i, r) in out.iter().enumerate() {
        at.insert(r.key(), i);
    }
    for o in ours_rows {
        let key = o.key();
        let b = base_rows.get(&key);
        let count = o.count.saturating_sub(b.map_or(0, |b| b.count));
        let chosen = o.chosen.saturating_sub(b.map_or(0, |b| b.chosen));
        let learned = count > 0 || b.is_none_or(|b| o.last > b.last);
        if !learned {
            continue;
        }
        match at.get(&key) {
            Some(&i) => {
                let d = &mut out[i];
                d.count = d.count.saturating_add(count);
                d.chosen = d.chosen.saturating_add(chosen).min(d.count);
                if o.last > d.last {
                    d.last = o.last;
                    d.left = o.left;
                    d.right = o.right;
                }
            }
            None => {
                let mut row = o;
                row.count = count.max(1);
                row.chosen = chosen.min(row.count);
                at.insert(key, out.len());
                out.push(row);
            }
        }
    }
    let (header, _) = split(Some(ours));
    let mut text = String::new();
    for h in header {
        text.push_str(h);
        text.push('\n');
    }
    for row in &out {
        text.push_str(&row.line());
    }
    text
}

/// The input history's rows: `reading surface count last pos left right`.
#[derive(Clone, Debug)]
struct InputRow {
    reading: String,
    surface: String,
    count: u32,
    last: u64,
    pos: String,
    left: String,
    right: String,
}

impl InputRow {
    fn parse(line: &str) -> Option<InputRow> {
        let f: Vec<&str> = line.split('\t').collect();
        let [reading, surface, count, last, pos, left, right] = f.as_slice() else { return None };
        pos.parse::<u8>().ok()?;
        let row = InputRow {
            reading: reading.to_string(),
            surface: surface.to_string(),
            count: count.parse().ok()?,
            last: last.parse().ok()?,
            pos: pos.to_string(),
            left: left.to_string(),
            right: right.to_string(),
        };
        (row.count > 0 && !row.reading.is_empty() && !row.surface.is_empty()).then_some(row)
    }

    fn key(&self) -> (String, String) {
        (self.reading.clone(), self.surface.clone())
    }
}

/// The input history's first line: the format and the sentences recorded.
fn input_header(line: &str) -> Option<(&str, u64)> {
    let (format, n) = line.rsplit_once('\t')?;
    Some((format, n.parse().ok()?))
}

/// The sentence count and rows of an input history (`None`: no text, or a
/// header that does not parse).
fn input_parts(text: Option<&str>) -> Option<(u64, Vec<InputRow>)> {
    let text = text?;
    let mut lines = text.lines();
    let (_, sentences) = input_header(lines.next()?.trim_end_matches('\r'))?;
    let rows = lines
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(InputRow::parse)
        .filter(|r| r.last < sentences)
        .collect();
    Some((sentences, rows))
}

/// The input history (`input-history.tsv`) on disk plus what this process
/// recorded since `base`. Sentences are numbered in one stream: the ones
/// recorded here since `base` follow the disk's, so the file counts both, and
/// each word typed here gets the number its sentence has in the merged
/// stream. Counts grow by ours minus base; a word new here is added after the
/// disk's (the stream's order). `None` texts are no file.
pub fn merge_input_history(base: Option<&str>, ours: &str, disk: Option<&str>) -> String {
    if base == disk {
        return ours.to_string();
    }
    let Some((ours_n, ours_rows)) = input_parts(Some(ours)) else { return ours.to_string() };
    let (base_n, base_rows) = input_parts(base).unwrap_or((0, Vec::new()));
    let (disk_n, mut out) = input_parts(disk).unwrap_or((0, Vec::new()));
    let base_rows: HashMap<_, _> = base_rows.into_iter().map(|r| (r.key(), r)).collect();
    let mut at: HashMap<_, usize> = HashMap::new();
    out.retain(|r| at.insert(r.key(), 0).is_none());
    for (i, r) in out.iter().enumerate() {
        at.insert(r.key(), i);
    }
    let new = ours_n.saturating_sub(base_n);
    let total = disk_n + new;
    // A sentence recorded here since base (numbered base_n..ours_n) is
    // disk_n.. in the merged stream.
    let renumber = |last: u64| (disk_n + last.saturating_sub(base_n)).min(total.saturating_sub(1));
    for o in ours_rows {
        let key = o.key();
        let b = base_rows.get(&key);
        let typed_here = o.last >= base_n && b.is_none_or(|b| o.count > b.count || o.last != b.last);
        if !typed_here || new == 0 {
            continue;
        }
        let count = o.count.saturating_sub(b.map_or(0, |b| b.count)).max(1);
        let last = renumber(o.last);
        match at.get(&key) {
            Some(&i) => {
                let d = &mut out[i];
                d.count = d.count.saturating_add(count);
                d.pos = o.pos;
                if last >= d.last {
                    d.last = last;
                    d.left = o.left;
                    d.right = o.right;
                }
            }
            None => {
                at.insert(key, out.len());
                out.push(InputRow { count, last, ..o });
            }
        }
    }
    let mut lines = ours.lines();
    let format = lines.next().and_then(|l| input_header(l.trim_end_matches('\r'))).map_or("", |h| h.0);
    let mut text = format!("{format}\t{total}\n");
    for l in lines.map(|l| l.trim_end_matches('\r')).take_while(|l| l.starts_with('#')) {
        text.push_str(l);
        text.push('\n');
    }
    for r in &out {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            r.reading, r.surface, r.count, r.last, r.pos, r.left, r.right
        ));
    }
    text
}
