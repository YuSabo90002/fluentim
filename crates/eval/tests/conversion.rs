//! Conversion accuracy on hand-computed cases: AJIMEE exact match and
//! MinCER, the three Mozc commands, and the IME request shape with the
//! 200-character left-context cut, on a mock judge (`support::TableJudge`:
//! one segment per character, `き` → 木, every other character itself).

mod support;

use fluentim_eval::conversion::{
    self, LEFT_CONTEXT_CHARS, cer, convert, edit_distance, exact_match, judge_ajimee, judge_mozc, left_context,
    min_cer, mozc_verdict,
};
use fluentim_eval::corpus::ajimee::AjimeeItem;
use fluentim_eval::corpus::mozc::MozcRow;
use support::TableJudge;

fn judge() -> TableJudge {
    TableJudge::new(&[('き', "木")])
}

fn item(index: &str, context: &str, reading: &str, expected: &[&str]) -> AjimeeItem {
    AjimeeItem {
        index: index.into(),
        context: context.into(),
        reading: reading.into(),
        expected: expected.iter().map(|s| s.to_string()).collect(),
    }
}

fn row(file: &str, key: &str, value: &str, command: &str) -> MozcRow {
    MozcRow { file: file.into(), label: "t".into(), key: key.into(), value: value.into(), command: command.into() }
}

#[test]
fn edit_distance_and_cer_count_characters() {
    assert_eq!(edit_distance("今日は", "今日わ"), 1);
    assert_eq!(edit_distance("", "あいう"), 3);
    assert_eq!(edit_distance("あいう", "あう"), 1);
    assert_eq!(edit_distance("きた", "来た"), 1);
    assert_eq!(cer("今日わ", "今日は"), 1.0 / 3.0);
    assert_eq!(cer("あい", "愛"), 2.0);
    assert_eq!(cer("", ""), 0.0);
    assert_eq!(cer("あ", ""), 1.0);
    // MinCER takes the closest expected.
    let expected = vec!["今日わ".to_string(), "今日は".to_string()];
    assert_eq!(min_cer("今日は", &expected), 0.0);
    assert_eq!(min_cer("日は", &expected), 1.0 / 3.0);
    assert!(exact_match("今日は", &expected));
    assert!(!exact_match("今日", &expected));
}

#[test]
fn the_request_has_the_ime_shape_and_the_left_context_is_cut_to_200_characters() {
    assert_eq!(LEFT_CONTEXT_CHARS, 200);
    let context = format!("{}{}", "あ".repeat(50), "い".repeat(200));
    assert_eq!(left_context(&context), "い".repeat(200));
    assert_eq!(left_context("短い"), "短い");
    assert_eq!(left_context(""), "");
    let mut j = judge();
    let out = convert(&mut j, &context, "きた", 3).unwrap();
    assert_eq!(out, "木た");
    assert_eq!(j.readings, ["きた"]);
    assert_eq!(j.shapes, [(false, Some("きた".len()))]);
    assert_eq!(j.left_contexts, ["い".repeat(200)]);
    assert_eq!(j.rights, [(3, 0)]);
}

#[test]
fn ajimee_exact_match_and_mincer_over_typable_items() {
    let items = [
        item("1", "前の文", "きた", &["木た", "来た"]),
        item("2", "", "あい", &["愛"]),
        // A Latin letter cannot be typed as a reading: excluded and counted.
        item("3", "", "abc", &["ABC"]),
    ];
    let mut j = judge();
    let t = judge_ajimee(&mut j, 3, &items).unwrap();
    assert_eq!((t.items, t.judged, t.untypable, t.exact), (3, 2, 1, 1));
    // MinCER: item 1 is 0, item 2 is 2/1 = 2; mean 1 = 100.00%.
    assert_eq!(t.cer_sum, 2.0);
    assert_eq!(j.left_contexts, ["前の文", ""]);
    let s = conversion::section(&t, &Default::default());
    assert!(s.lines.contains(&"ajimee items: 3, judged: 2, untypable: 1".to_string()));
    assert!(s.lines.contains(&"ajimee exact match: 1/2 (50.00%)".to_string()));
    assert!(s.lines.contains(&"ajimee MinCER: 100.00%".to_string()));
    assert!(s.lines.iter().any(|l| l.starts_with("ajimee caveat: ") && l.contains("Wikipedia")));
}

#[test]
fn mozc_commands_expected_match_and_not_match() {
    // Expected: equality.
    assert_eq!(mozc_verdict("Conversion Expected", "木た", "木た").unwrap(), Some(true));
    assert_eq!(mozc_verdict("Conversion Expected", "来た", "木た").unwrap(), Some(false));
    // Match: the regex matches the whole output.
    assert_eq!(mozc_verdict("Conversion Match", ".*木.*", "木た").unwrap(), Some(true));
    assert_eq!(mozc_verdict("Conversion Match", "木", "木た").unwrap(), Some(false));
    assert_eq!(mozc_verdict("Conversion Match", "来.*", "木た").unwrap(), Some(false));
    // Not Match: the regex does not match the whole output.
    assert_eq!(mozc_verdict("Conversion Not Match", ".*木.*", "木た").unwrap(), Some(false));
    assert_eq!(mozc_verdict("Conversion Not Match", ".*来.*", "木た").unwrap(), Some(true));
    // Any other command is not judged.
    assert_eq!(mozc_verdict("Prediction Expected", "木た", "木た").unwrap(), None);
    assert_eq!(mozc_verdict("Conversion Expected 9", "木た", "木た").unwrap(), None);
}

#[test]
fn mozc_rows_are_judged_per_file_and_command() {
    let rows = [
        row("oss", "きた", "木た", "Conversion Expected"),
        row("oss", "きた", "来た", "Conversion Expected"),
        row("oss", "きのう", ".*木.*", "Conversion Match"),
        row("regression", "あい", "愛", "Conversion Not Match"),
        row("regression", "きた", ".*木.*", "Conversion Not Match"),
        row("regression", "きた", "木た", "Prediction Expected"),
        row("regression", "abc", "ABC", "Conversion Expected"),
    ];
    let mut j = judge();
    let t = judge_mozc(&mut j, 3, &rows).unwrap();
    assert_eq!((t.rows, t.untypable), (7, 1));
    // Mozc rows have no context.
    assert!(j.left_contexts.iter().all(String::is_empty));
    let s = conversion::section(&Default::default(), &t);
    for want in [
        "mozc rows: 7, judged: 5, untypable: 1, other commands: 1",
        "mozc excluded command Prediction Expected: 1",
        "mozc oss Conversion Expected: 1/2 (50.00%)",
        "mozc oss Conversion Match: 1/1 (100.00%)",
        "mozc oss Conversion Not Match: 0/0 (0.00%)",
        "mozc oss accuracy: 2/3 (66.67%)",
        "mozc regression Conversion Not Match: 1/2 (50.00%)",
        "mozc regression accuracy: 1/2 (50.00%)",
        "mozc Conversion Expected: 1/2 (50.00%)",
        "mozc accuracy: 3/5 (60.00%)",
    ] {
        assert!(s.lines.contains(&want.to_string()), "missing {want:?} in {:#?}", s.lines);
    }
}
