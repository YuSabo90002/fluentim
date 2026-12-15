//! `--equality` (INTENT SC1, E1–E5): the report format on a stub line set and
//! stub tables with stub composers and classifiers (a reading difference, a
//! round-trip difference, an explained and an unexplained class difference, a
//! start-only difference, counts per table), the run extraction and spelling
//! match, the usage errors (exit 2) and determinism.

use std::process::Command as Process;

use fluentim_eval::cli::{Command, parse};
use fluentim_eval::equality::{self, Class, CorpusLines, Input, Line, Side, Table};
use fluentim_input::WordClass;

/// Old stub composer: every key as typed, nothing pending.
fn old_state(keys: &str, _flush: bool) -> (String, String) {
    (keys.to_string(), String::new())
}

/// Own stub composer: like the old one, but `q` becomes `Q`.
fn own_state(keys: &str, _flush: bool) -> (String, String) {
    (keys.replace('q', "Q"), String::new())
}

/// Old stub classes: `foo` is Both; a run ending in `zap` is English from that `zap`.
fn old_word(run: &str) -> Class {
    let lc = run.to_ascii_lowercase();
    if lc == "foo" {
        Some((0, WordClass::Both))
    } else if lc.ends_with("zap") {
        Some((lc.len() - 3, WordClass::English))
    } else {
        None
    }
}

/// Own stub classes: `foo` is nothing, `bar` is English, a `zap` run starts one key later.
fn own_word(run: &str) -> Class {
    let lc = run.to_ascii_lowercase();
    if lc == "bar" {
        Some((0, WordClass::English))
    } else if lc.ends_with("zap") {
        Some((lc.len() - 2, WordClass::English))
    } else {
        None
    }
}

const OLD: Side = Side { state: old_state, english_word: old_word };
const OWN: Side = Side { state: own_state, english_word: own_word };

fn line(keys: &str, reading: &str) -> Line {
    Line { keys: keys.to_string(), reading: reading.to_string() }
}

fn input() -> Input {
    Input {
        corpora: vec![
            CorpusLines {
                name: "c1".into(),
                lines: vec![
                    line("foo", "foo"),
                    line("a,bar", "a,bar"),
                    // Round-trips only through the old composer: reading and round trip differ.
                    line("aq", "aq"),
                    // Round-trips only through the own composer: outside the old line set.
                    line("xq", "xQ"),
                    line("zzap", "zzap"),
                ],
            },
            CorpusLines { name: "c2".into(), lines: vec![line("foo", "foo"), line("foo", "foo")] },
        ],
        tables: vec![
            Table { name: "english.tsv".into(), spellings: vec!["Foo".into()] },
            Table { name: "tech_terms.tsv".into(), spellings: vec!["ZAP".into(), "Foo".into()] },
            Table { name: "vrchat.tsv".into(), spellings: vec!["Qux".into()] },
        ],
        probes: vec!["q".into(), "a".into()],
    }
}

const EXPECTED_BODY: &str = "\
== corpora ==
c1: lines 5, round-trip old 4, round-trip own 4, round-trip differs 2, reading differs 1, runs 13, class differs 2, start differs 1
c2: lines 2, round-trip old 2, round-trip own 2, round-trip differs 0, reading differs 0, runs 6, class differs 2, start differs 0
total: round-trip differs 2, reading differs 1, class differs 4, start differs 1, unexplained 1
== corpus differences ==
by table: english.tsv 3, tech_terms.tsv 4, vrchat.tsv 0, unexplained 1
c1\tbar\told none\town English@0\tunexplained\t1
c1\tfoo\told Both@0\town none\tenglish.tsv:Foo,tech_terms.tsv:Foo\t1
c1\tzzap\told English@1\town English@2\ttech_terms.tsv:ZAP\t1
c2\tfoo\told Both@0\town none\tenglish.tsv:Foo,tech_terms.tsv:Foo\t2
== table spellings ==
english.tsv: spellings 1, class differs 1, start differs 0
Foo\tFoo\told Both@0\town none
tech_terms.tsv: spellings 2, class differs 1, start differs 1
ZAP\tZAP\told English@0\town English@1
Foo\tFoo\told Both@0\town none
vrchat.tsv: spellings 1, class differs 0, start differs 0
== composer corner cases ==
q\told q|\town Q|\tdiffers
q flush\told q|\town Q|\tdiffers
a\told a|\town a|\tsame
a flush\told a|\town a|\tsame
";

#[test]
fn report_format_counts_and_explanations() {
    let text = equality::render(&input(), &OLD, &OWN, 1);
    assert!(text.starts_with("== composer equality ==\n"), "{text}");
    let body = &text[text.find("== corpora ==").expect("corpora section")..];
    assert_eq!(body, EXPECTED_BODY);
    let order: Vec<&str> = text.lines().filter(|l| l.starts_with("== ")).collect();
    assert_eq!(
        order,
        ["== composer equality ==", "== corpora ==", "== corpus differences ==", "== table spellings ==", "== composer corner cases =="]
    );
    // No commit, machine or timing line.
    for word in ["commit", "machine", "seconds", " ms"] {
        assert!(!text.contains(word), "{word} in {text}");
    }
}

#[test]
fn report_is_deterministic() {
    let a = equality::render(&input(), &OLD, &OWN, 1);
    let b = equality::render(&input(), &OLD, &OWN, 1);
    let c = equality::render(&input(), &OLD, &OWN, 4);
    assert_eq!(a, b);
    assert_eq!(a, c);
}

#[test]
fn tail_run_is_the_english_tail_run() {
    assert_eq!(equality::tail_run("kyouhatest"), Some("kyouhatest"));
    assert_eq!(equality::tail_run("a,ba"), Some("ba"));
    assert_eq!(equality::tail_run("a,"), None);
    assert_eq!(equality::tail_run("12-3"), None);
    assert_eq!(equality::tail_run("x.12ab"), Some("ab"));
    assert_eq!(equality::tail_run("z-ka"), Some("z-ka"));
}

#[test]
fn spellings_match_with_optional_separators() {
    assert!(equality::types_spelling("VS Code", "vscode"));
    assert!(equality::types_spelling("M.2", "m2"));
    assert!(equality::types_spelling("Wi-Fi", "wi-fi"));
    assert!(equality::types_spelling("GitHub", "github"));
    assert!(!equality::types_spelling("GitHub", "githubs"));
    assert!(!equality::types_spelling("C#", "c"));
    let text = "# header\nGoogle\tグーグル\nぶいちゃ\tx\nGoogle\t\nC#\n\nVS Code\t\n";
    assert_eq!(equality::table_spellings(text, 0), ["Google", "C#", "VS Code"]);
    let terms = "# h\nあいえむいー\tIME\t2300\nあいえむい\tIME\t3000\nぶいちゃ\tぶいちゃ\t2500\n";
    assert_eq!(equality::table_spellings(terms, 1), ["IME"]);
}

#[test]
fn the_real_tables_have_ascii_spellings() {
    let tables = equality::dropped_tables();
    let names: Vec<&str> = tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["english.tsv", "tech_terms.tsv", "vrchat.tsv"]);
    for t in &tables {
        assert!(!t.spellings.is_empty(), "{}", t.name);
        assert!(t.spellings.iter().all(|s| s.is_ascii()), "{}", t.name);
    }
}

#[test]
fn equality_takes_only_data() {
    let args = |a: &[&str]| parse(a.iter().map(|s| s.to_string()));
    match args(&["--equality"]) {
        Ok(Command::Run(o)) => assert!(o.equality && o.data.is_none()),
        other => panic!("{other:?}"),
    }
    match args(&["--equality", "--data", "/d"]) {
        Ok(Command::Run(o)) => assert!(o.equality && o.data.is_some()),
        other => panic!("{other:?}"),
    }
    for bad in [
        &["--equality", "--subset", "full"][..],
        &["--equality", "--threads", "2"],
        &["--assets", "/a", "--equality"],
        &["--equality", "--curves"],
        &["--equality", "--compare", "x.txt"],
        &["--equality=1"],
    ] {
        assert!(args(bad).is_err(), "{bad:?}");
    }
    assert!(fluentim_eval::cli::USAGE.contains("| fluentim-eval --equality [--data <dir>]"));
}

#[test]
fn usage_errors_exit_2() {
    for bad in [&["--equality", "--subset", "full"][..], &["--equality", "--threads", "2"], &["--equality=x"]] {
        let out = Process::new(env!("CARGO_BIN_EXE_fluentim-eval")).args(bad).output().expect("run fluentim-eval");
        assert_eq!(out.status.code(), Some(2), "{bad:?}");
        assert!(out.stdout.is_empty(), "{bad:?}");
    }
}
