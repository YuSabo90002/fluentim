//! Merging the learned histories of several processes
//! (`fluentim_mitsume::merge`): the file becomes disk plus what this process
//! learned since its base, and the result is text the engine reads. No model
//! is needed.

use std::path::Path;

use fluentim_mitsume::merge::{merge_history, merge_input_history};
use mitsume_core::history::History;
use mitsume_core::input_history::InputHistory;

const H: &str = "# mitsume history 1\n# reading\tsurface\tclass\tcount\tchosen\tlast committed\tbefore\tafter\n";

fn history(rows: &[&str]) -> String {
    let mut t = H.to_string();
    for r in rows {
        t.push_str(r);
        t.push('\n');
    }
    t
}

fn input(sentences: u64, rows: &[&str]) -> String {
    let mut t = format!("# mitsume input history 1\t{sentences}\n# reading\tsurface\tcount\tlast\tpos\tbefore\tafter\n");
    for r in rows {
        t.push_str(r);
        t.push('\n');
    }
    t
}

/// The rows of a merged confirmed history, as the engine reads them:
/// (reading, surface, count, chosen, last).
fn rows(text: &str) -> Vec<(String, String, u32, u32, u64)> {
    let h = History::parse(text, Path::new("history.tsv")).expect("the engine reads the merge");
    let mut v: Vec<_> = h
        .items()
        .iter()
        .map(|i| (i.reading.clone(), i.surface.clone(), i.count, i.chosen, i.last))
        .collect();
    v.sort();
    v
}

fn row(r: &str, s: &str, count: u32, chosen: u32, last: u64) -> (String, String, u32, u32, u64) {
    (r.into(), s.into(), count, chosen, last)
}

#[test]
fn an_unchanged_disk_keeps_ours() {
    let base = history(&["きしゃ\t記者\t語\t1\t0\t100\t^\t$"]);
    let ours = history(&["きしゃ\t記者\t語\t2\t1\t200\t^\t$"]);
    assert_eq!(merge_history(Some(&base), &ours, Some(&base)), ours);
    assert_eq!(merge_history(None, &ours, None), ours);
    let i = input(2, &["きしゃ\t記者\t1\t1\t1\t^\t$"]);
    assert_eq!(merge_input_history(None, &i, None), i);
}

#[test]
fn two_processes_both_keep_what_they_learned() {
    let base = history(&["きしゃ\t記者\t語\t1\t0\t100\t^\t$"]);
    // Here: 記者 once more (chosen), and 汽車 new.
    let ours = history(&["きしゃ\t記者\t語\t2\t1\t300\t^\t$", "きしゃ\t汽車\t語\t1\t1\t310\t^\t$"]);
    // Another process meanwhile: 記者 twice more, and 帰社 new.
    let disk = history(&["きしゃ\t記者\t語\t3\t0\t250\t^\t$", "きしゃ\t帰社\t語\t1\t0\t260\t^\t$"]);
    let merged = merge_history(Some(&base), &ours, Some(&disk));
    assert_eq!(
        rows(&merged),
        [row("きしゃ", "帰社", 1, 0, 260), row("きしゃ", "汽車", 1, 1, 310), row("きしゃ", "記者", 4, 1, 300)]
    );
}

#[test]
fn what_another_process_removed_stays_removed_unless_learned_here() {
    let base = history(&["あめ\t雨\t語\t5\t0\t100\t^\t$", "あめ\t飴\t語\t1\t0\t90\t^\t$"]);
    // Here: 飴 again; 雨 untouched.
    let ours = history(&["あめ\t雨\t語\t5\t0\t100\t^\t$", "あめ\t飴\t語\t2\t0\t400\t^\t$"]);
    // The file was deleted (everything forgotten).
    let merged = merge_history(Some(&base), &ours, None);
    assert_eq!(rows(&merged), [row("あめ", "飴", 1, 0, 400)]);
    // Or another process evicted 雨 and kept 飴.
    let disk = history(&["あめ\t飴\t語\t1\t0\t90\t^\t$"]);
    assert_eq!(rows(&merge_history(Some(&base), &ours, Some(&disk))), [row("あめ", "飴", 2, 0, 400)]);
}

#[test]
fn number_formats_merge_by_counter_and_format() {
    let base = history(&[]);
    let ours = history(&["\t年\t数字:半角\t1\t0\t100\t\t"]);
    let disk = history(&["\t年\t数字:半角\t2\t0\t50\t\t", "\t年\t数字:漢数字\t1\t1\t60\t\t"]);
    let merged = merge_history(Some(&base), &ours, Some(&disk));
    let h = History::parse(&merged, Path::new("history.tsv")).expect("parses");
    let mut n: Vec<_> = h.numbers().iter().map(|s| (s.counter.clone(), s.format.name(), s.count, s.last)).collect();
    n.sort();
    assert_eq!(n, [("年".to_string(), "半角", 3, 100), ("年".to_string(), "漢数字", 1, 60)]);
}

#[test]
fn bad_lines_on_disk_are_skipped() {
    let ours = history(&["きしゃ\t記者\t語\t1\t0\t100\t^\t$"]);
    let disk = format!("{H}broken line\nきしゃ\t汽車\t語\tx\t0\t1\t^\t$\nきしゃ\t帰社\t語\t1\t0\t5\t^\t$\n");
    assert_eq!(
        rows(&merge_history(None, &ours, Some(&disk))),
        [row("きしゃ", "帰社", 1, 0, 5), row("きしゃ", "記者", 1, 0, 100)]
    );
}

#[test]
fn input_sentences_recorded_here_follow_the_disks() {
    // Base: 3 sentences. Here 2 more (3 and 4); きしゃ/記者 typed in 4.
    let base = input(3, &["あめ\t雨\t1\t0\t1\t^\t$", "きしゃ\t記者\t1\t2\t1\t^\t$"]);
    let ours = input(5, &["あめ\t雨\t1\t0\t1\t^\t$", "きしゃ\t記者\t2\t4\t1\tは\t$", "ねこ\t猫\t1\t3\t1\t^\t$"]);
    // Another process: 3 more (3, 4, 5); 記者 typed in 5, いぬ new in 3; 雨 evicted.
    let disk = input(6, &["きしゃ\t記者\t3\t5\t1\t^\tが", "いぬ\t犬\t1\t3\t1\t^\t$"]);
    let merged = merge_input_history(Some(&base), &ours, Some(&disk));
    let h = InputHistory::parse(&merged, Path::new("input-history.tsv")).expect("the engine reads the merge");
    assert_eq!(h.sentences(), 8, "6 on disk and 2 here");
    let mut items: Vec<_> = h.items().into_iter().map(|i| (i.reading, i.surface, i.count, i.age, i.left)).collect();
    items.sort();
    // age = sentences - 1 - last: 記者 here in 4 → 6 + (4 - 3) = 7; 猫 in 3 → 6.
    assert_eq!(
        items,
        [
            ("いぬ".into(), "犬".into(), 1, 8 - 1 - 3, "^".into()),
            ("きしゃ".into(), "記者".into(), 4, 0, "は".into()),
            ("ねこ".into(), "猫".into(), 1, 1, "^".into()),
        ]
    );
}

#[test]
fn input_history_with_no_file_on_disk_keeps_only_whats_new_here() {
    let base = input(3, &["あめ\t雨\t1\t0\t1\t^\t$"]);
    let ours = input(4, &["あめ\t雨\t1\t0\t1\t^\t$", "ねこ\t猫\t1\t3\t1\t^\t$"]);
    let merged = merge_input_history(Some(&base), &ours, None);
    let h = InputHistory::parse(&merged, Path::new("input-history.tsv")).expect("parses");
    assert_eq!(h.sentences(), 1);
    let items: Vec<_> = h.items().into_iter().map(|i| (i.surface, i.count, i.age)).collect();
    assert_eq!(items, [("猫".to_string(), 1, 0)]);
}
