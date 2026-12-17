//! `--slices` (M008 T006, INTENT E3, E4, N6): the context-bearing line over
//! the judged AJIMEE items with a non-empty `context_text`, the five
//! character-class slice lines in order (the slices that read the earlier dictionary's
//! data were removed in M008 T011, INTENT E8), `not exercised (0 items)` for a slice no item exercises,
//! the membership rules, and the `args:` suffix. No model: the verdicts come
//! from a word-table judge through the quality pass.

mod support;

use fluentim_eval::cli::{self, Command, EngineChoice, Options};
use fluentim_eval::corpus::ajimee::AjimeeItem;
use fluentim_eval::corpus::build_line;
use fluentim_eval::corpus::mozc::MozcRow;
use fluentim_eval::slices::{self, SLICES};
use fluentim_eval::{Corpora, conversion, quality_pass};
use support::TableJudge;

fn item(index: &str, context: &str, reading: &str, expected: &[&str]) -> AjimeeItem {
    AjimeeItem {
        index: index.into(),
        context: context.into(),
        reading: reading.into(),
        expected: expected.iter().map(|s| s.to_string()).collect(),
    }
}

fn row(key: &str, value: &str, command: &str) -> MozcRow {
    MozcRow { file: "oss".into(), label: "x".into(), key: key.into(), value: value.into(), command: command.into() }
}

/// The table judge writes あ as 雨, め as 目, and every other character as
/// itself.
fn judge() -> TableJudge {
    TableJudge::new(&[('あ', "雨"), ('め', "目")])
}

fn corpora() -> Corpora {
    let line = build_line("l1", &[("雨".to_string(), "あ".to_string())]).unwrap();
    Corpora {
        typing_corpus: "fixture",
        lines: vec![line],
        ajimee: vec![
            // Context, exact match.
            item("1", "前の文。", "あめ", &["雨目"]),
            // Context, no exact match.
            item("2", "前の文。", "あめ", &["飴"]),
            // No context, exact match.
            item("3", "", "あめ", &["雨目"]),
            // Context but untypable (empty reading): not judged, not counted.
            item("4", "前の文。", "", &["雨"]),
            // Katakana expected, no exact match.
            item("5", "", "あめ", &["アメ"]),
        ],
        mozc: vec![
            row("あめ", "雨目", "Conversion Expected"),
            row("あめ", "アメ", "Conversion Expected"),
            // Patterns are not expected outputs.
            row("あめ", "アメ", "Conversion Match"),
            row("あめ", "アメ", "Conversion Not Match"),
        ],
    }
}

fn verdicts() -> fluentim_eval::ItemVerdicts {
    let cfg = Options::default().input_config();
    let (_, v) = quality_pass(&mut judge(), cfg, &corpora(), false, conversion::AJIMEE_CAVEAT).expect("quality pass");
    v
}

#[test]
fn verdicts_are_the_quality_pass_judgments() {
    let v = verdicts();
    assert_eq!(v.ajimee, [Some(true), Some(false), Some(true), None, Some(false)]);
    assert_eq!(v.mozc, [Some(true), Some(false), Some(false), Some(true)]);
}

#[test]
fn context_bearing_counts_judged_items_with_context_only() {
    let c = corpora();
    let v = verdicts();
    // Items 1 and 2 (item 4 is untypable, 3 and 5 have no context).
    assert_eq!(slices::context_line(&c.ajimee, &v.ajimee), "context-bearing exact match: 1/2 (50.00%)");
    // Without any context: 0/0.
    let no_context: Vec<AjimeeItem> = c.ajimee.iter().map(|i| AjimeeItem { context: String::new(), ..i.clone() }).collect();
    assert_eq!(slices::context_line(&no_context, &v.ajimee), "context-bearing exact match: 0/0 (0.00%)");
    // Every item with context: the four judged ones.
    let all: Vec<AjimeeItem> = c.ajimee.iter().map(|i| AjimeeItem { context: "文。".into(), ..i.clone() }).collect();
    assert_eq!(slices::context_line(&all, &v.ajimee), "context-bearing exact match: 2/4 (50.00%)");
}

#[test]
fn section_lines_format_order_and_zero_item_slices() {
    let c = corpora();
    let v = verdicts();
    let s = slices::section(&c.ajimee, &v.ajimee, &c.mozc, &v.mozc);
    assert_eq!(s.name, "slices");
    assert_eq!(s.lines.len(), 1 + SLICES.len());
    assert!(s.lines[0].starts_with("context-bearing exact match: "));
    for (line, name) in s.lines[1..].iter().zip(SLICES) {
        assert!(line.starts_with(&format!("slice {name}: ")), "{line}");
        let rest = &line[format!("slice {name}: ").len()..];
        let ok = rest == "not exercised (0 items)"
            || regex::Regex::new(r"^ajimee [0-9]+/[0-9]+, mozc [0-9]+/[0-9]+$").unwrap().is_match(rest);
        assert!(ok, "{line}");
    }
    // Katakana: item 5 (AJIMEE, not matched) and the Expected row アメ (Mozc,
    // failed); the Match and Not Match rows are not members.
    assert!(s.lines.contains(&"slice katakana: ajimee 0/1, mozc 0/1".to_string()), "{:?}", s.lines);
    // The kanji numeral 目? No: 目 is not a numeral; nothing has a number.
    assert!(s.lines.contains(&"slice numbers: not exercised (0 items)".to_string()), "{:?}", s.lines);
    assert!(!s.lines.iter().any(|l| l.contains(".tsv") || l.contains("phrases") || l.contains("katakana-names")), "{:?}", s.lines);
    // Long vowels: none here either.
    assert!(s.lines.contains(&"slice long-vowels: not exercised (0 items)".to_string()), "{:?}", s.lines);
}

#[test]
fn the_names_are_the_five_character_classes_in_order() {
    assert_eq!(SLICES, ["numbers", "english-spellings", "long-vowels", "katakana", "width"]);
}

#[test]
fn membership_rules() {
    use slices::member;
    assert!(member("numbers", "3個"));
    assert!(member("numbers", "３個"));
    assert!(member("numbers", "三つ"));
    assert!(!member("numbers", "雨"));
    assert!(member("english-spellings", "GitHubに"));
    assert!(member("english-spellings", "ＩＭＥ"));
    assert!(!member("english-spellings", "雨"));
    assert!(member("long-vowels", "ちょーだい"));
    assert!(!member("long-vowels", "ちょうだい"));
    assert!(member("katakana", "アメ"));
    assert!(!member("katakana", "ー"));
    assert!(member("width", "ＡＢＣ"));
    assert!(!member("width", "ABC"));
    // The removed slices (the earlier dictionary's phrases and tables) match nothing.
    for (name, expected) in [
        ("release-phrases", "v1.2出たね"),
        ("greeting-phrases", "こんにちは。"),
        ("katakana-names", "アマゾンで買う"),
        ("casual-phrases", "もうそろ帰る"),
    ] {
        assert!(!member(name, expected), "{name}");
    }
}

fn opts(v: &[&str]) -> Result<Command, cli::UsageError> {
    cli::parse(v.iter().map(|s| s.to_string()))
}

#[test]
fn slices_and_ablation_flags_end_the_args() {
    // The default run (`--engine mitsume --adapter ime`).
    let Ok(Command::Run(o)) = opts(&["--slices", "--subset", "reduced"]) else { panic!() };
    assert!(o.slices && !o.ablation);
    assert!(o.canonical_args().ends_with(&format!(" --strong-nats {:?} --slices", cli::ime_thresholds().1)), "{}", o.canonical_args());
    let Ok(Command::Run(o)) = opts(&["--ablation", "--engine", "mitsume", "--slices", "--curves"]) else { panic!() };
    assert_eq!(o.engine, EngineChoice::Mitsume);
    assert!(o.canonical_args().ends_with(" --curves --slices --ablation"), "{}", o.canonical_args());
    // Absent: earlier args unchanged.
    let Ok(Command::Run(o)) = opts(&["--subset", "reduced"]) else { panic!() };
    assert!(!o.canonical_args().contains("--slices") && !o.canonical_args().contains("--ablation"));
    assert!(opts(&["--slices=1"]).is_err());
}
