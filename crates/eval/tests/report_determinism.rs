//! E1 (held-out): "Every non-latency number is printed with a fixed number of
//! decimal places (rates as percentages with 2 decimals, distribution
//! summaries with 3) and computed in a fixed iteration order, so two runs are
//! byte-identical."
//!
//! Builds the full report twice from a mock judge on a small fixed subset —
//! a Mitsume header, a data section, the quality sections (typing, conversion,
//! distributions) judged synchronously, and a latency section with the peak
//! resident memory (measured, not compared: INTENT C1) — and
//! compares the bytes up to `== latency ==`; then checks every rate has two
//! decimals and every distribution summary three.

mod support;

use std::time::Duration;

use fluentim_eval::cli::Options;
use fluentim_eval::corpus::ajimee::AjimeeItem;
use fluentim_eval::corpus::build_line;
use fluentim_eval::corpus::mozc::MozcRow;
use fluentim_eval::report::{Section, render};
use fluentim_eval::subset::Subset;
use fluentim_eval::{Corpora, compare, latency, memory, mitsume_header_with, quality_sections};
use fluentim_rule::{Judge, Request, Response, SpanCandidate};
use support::TableJudge;

/// TableJudge with margins and homophone gaps that vary by character, some
/// below the threshold, some infinite, so the distributions are not flat.
struct Varied(TableJudge);

impl Judge for Varied {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        let mut r = self.0.judge(req)?;
        for s in &mut r.segments {
            let c = s.reading.chars().next().unwrap() as u32;
            s.margin = if c % 7 == 0 { f64::INFINITY } else { 1.0 + (c % 11) as f64 * 0.731 };
            s.homophone_gap = if c % 5 == 0 { f64::INFINITY } else { (c % 13) as f64 * 0.417 };
        }
        Ok(r)
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        self.0.draft(reading)
    }
}

fn line(id: &str, pieces: &[(&str, &str)]) -> fluentim_eval::corpus::TypedLine {
    let p: Vec<(String, String)> = pieces.iter().map(|(g, r)| (g.to_string(), r.to_string())).collect();
    build_line(id, &p).unwrap()
}

fn corpora() -> Corpora {
    Corpora {
        typing_corpus: "fixture",
        lines: vec![
            line("l1", &[("今日は", "きょうは"), ("いい", "いい"), ("天気", "てんき"), ("です", "です"), ("。", "。")]),
            line("l2", &[("あさ", "あさ"), ("木", "き"), ("を", "を"), ("見た", "みた")]),
            line("l3", &[("さくら", "さくら"), ("が", "が"), ("さいた", "さいた")]),
        ],
        ajimee: vec![
            AjimeeItem { index: "1".into(), context: "前".into(), reading: "きた".into(), expected: vec!["木た".into()] },
            AjimeeItem { index: "2".into(), context: "".into(), reading: "あめ".into(), expected: vec!["雨".into()] },
            AjimeeItem { index: "3".into(), context: "".into(), reading: "x".into(), expected: vec!["x".into()] },
        ],
        mozc: vec![
            MozcRow { file: "oss".into(), label: "a".into(), key: "きた".into(), value: "木た".into(), command: "Conversion Expected".into() },
            MozcRow { file: "oss".into(), label: "a".into(), key: "あめ".into(), value: ".*雨.*".into(), command: "Conversion Match".into() },
            MozcRow { file: "regression".into(), label: "b".into(), key: "あめ".into(), value: "飴".into(), command: "Conversion Not Match".into() },
            MozcRow { file: "regression".into(), label: "b".into(), key: "あめ".into(), value: "雨".into(), command: "Prediction Expected".into() },
        ],
    }
}

/// The options of the fixture report: the default run (`--engine mitsume
/// --adapter ime`, the only engine since the zenz path was removed in M008
/// T011) on the smoke subset with one latency pass.
fn options() -> Options {
    Options { subset: Subset::Smoke, latency_passes: 1, ..Options::default() }
}

fn report() -> String {
    let o = options();
    let mut data = Section::new("data");
    data.line("fixture lines: 3");
    let mut sections = vec![mitsume_header_with(&o, "fixture"), data];
    let mut judge = Varied(TableJudge::new(&[('き', "木"), ('て', "天")]));
    // The IME's default settings.
    let cfg = o.input_config();
    sections.extend(quality_sections(&mut judge, cfg, &corpora()).unwrap());
    let mut fresh = Varied(TableJudge::new(&[('き', "木")]));
    let pass = latency::pass(&mut fresh, cfg, &corpora().lines).unwrap();
    assert!(!pass.is_empty());
    sections.push(latency::section(&[0, 1], &[pass], memory::peak_resident_mib().unwrap()));
    render(&sections)
}

fn before_latency(r: &str) -> &str {
    &r[..r.find("== latency ==\n").expect("a latency section")]
}

#[test]
fn two_runs_are_byte_identical_up_to_latency() {
    let (a, b) = (report(), report());
    assert_eq!(before_latency(&a).as_bytes(), before_latency(&b).as_bytes());
    assert!(compare::diff(&a, &b).is_empty());
    // Sections in the contract's order, latency last.
    let names: Vec<&str> = a.lines().filter(|l| l.starts_with("== ")).collect();
    assert_eq!(
        names,
        ["== header ==", "== data ==", "== typing ==", "== conversion ==", "== distributions ==", "== latency =="]
    );
    // Peak resident memory only in the latency section.
    let mem = regex::Regex::new(r"(?m)^peak resident memory: [0-9]+ MiB$").unwrap();
    assert!(!mem.is_match(before_latency(&a)));
    assert!(mem.is_match(&a[a.find("== latency ==").unwrap()..]));
    assert_eq!(memory::parse_vm_hwm_kb("VmRSS:\t 1 kB\nVmHWM:\t  229376 kB\n"), Some(229376));
}

#[test]
fn rates_have_two_decimals_and_summaries_three() {
    let r = report();
    let body = before_latency(&r);
    let pct = regex::Regex::new(r"[0-9]+(\.[0-9]+)?%").unwrap();
    let pct2 = regex::Regex::new(r"^[0-9]+\.[0-9]{2}%$").unwrap();
    let mut rates = 0;
    for m in pct.find_iter(body) {
        assert!(pct2.is_match(m.as_str()), "rate without two decimals: {}", m.as_str());
        rates += 1;
    }
    assert!(rates >= 10, "{rates} rates in\n{body}");
    let summary = regex::Regex::new(
        r"^(margin|homophone gap): count [0-9]+, min -?[0-9]+\.[0-9]{3}, p10 -?[0-9]+\.[0-9]{3}, p50 -?[0-9]+\.[0-9]{3}, p90 -?[0-9]+\.[0-9]{3}, max -?[0-9]+\.[0-9]{3}$",
    )
    .unwrap();
    let summaries: Vec<&str> = body.lines().filter(|l| l.starts_with("margin:") || l.starts_with("homophone gap:")).collect();
    assert_eq!(summaries.len(), 2);
    for l in &summaries {
        assert!(summary.is_match(l), "summary without three decimals: {l}");
    }
    // The fixture has infinite margins and gaps: counted apart, not summarised.
    assert!(body.lines().any(|l| l.starts_with("margin non-finite: ") && !l.starts_with("margin non-finite: 0 ")));
    let flush = regex::Regex::new(r"^keystrokes until flush: mean [0-9]+\.[0-9]{3}, p50 [0-9]+\.[0-9]{3}, p95 [0-9]+\.[0-9]{3}$").unwrap();
    assert!(body.lines().any(|l| flush.is_match(l)));
    // Latency: milliseconds with two decimals.
    let ms = regex::Regex::new(r"^judgment p95: [0-9]+\.[0-9]{2} ms$").unwrap();
    assert!(r.lines().any(|l| ms.is_match(l)));
    assert!(r.contains("\npasses: 1\n") && r.contains("\nthreads: 2\n") && r.contains("\ncpus: 0-1\n"));
}

#[test]
fn compare_ignores_the_header_and_latency_and_reports_a_changed_line() {
    let a = report();
    let header_changed = a.replacen("machine: ", "machine: other ", 1);
    assert!(compare::diff(&a, &header_changed).is_empty());
    let latency_changed = a.replacen("passes: 1", "passes: 9", 1);
    assert!(compare::diff(&a, &latency_changed).is_empty());
    let memory_changed = regex::Regex::new(r"peak resident memory: [0-9]+ MiB").unwrap().replace(&a, "peak resident memory: 99999 MiB");
    assert!(compare::diff(&a, &memory_changed).is_empty());
    let body_changed = a.replacen("hold rate: ", "hold rate: 1", 1);
    let d = compare::diff(&a, &body_changed);
    assert_eq!(d.len(), 2);
    assert!(d[0].starts_with("-hold rate: ") && d[1].starts_with("+hold rate: 1"));
    assert_eq!(compare::recorded_args(&a).unwrap(), options().canonical_args());
    assert!(compare::recorded_args(&a).unwrap().starts_with("--engine mitsume --adapter ime --subset smoke "));
}

#[test]
fn the_header_names_the_runtime_after_the_emulation_line() {
    let a = report();
    assert!(a.contains("\nemulation: none\nruntime: mitsume\nmodel: mitsume-v1-nano\n"), "{a}");
    assert!(a.contains("\nmitsume backend: fixture\n"), "{a}");
    assert!(compare::ensure_own(&a).is_ok());
    // The fixture report reruns as a Mitsume report with its recorded args.
    let o = compare::rerun_options(&a, &Options::default()).unwrap();
    assert_eq!(o, Options { latency_passes: 0, ..options() });
    // A zenz report (`runtime: own`) is a read-only record: refused.
    let zenz = a.replace("runtime: mitsume", "runtime: own");
    assert!(format!("{:#}", compare::rerun_options(&zenz, &Options::default()).unwrap_err()).contains("removed in M008"));
    // The mock judge's quality sections have no length-bound or golden
    // lines.
    assert!(!a.contains("length-bound holds:") && !a.contains("== golden =="));
}

#[test]
fn latency_formats_milliseconds_and_cpu_lists() {
    assert_eq!(latency::ms2(Duration::from_micros(12_345)), "12.35");
    assert_eq!(latency::ms2(Duration::ZERO), "0.00");
    assert_eq!(latency::cpu_list(&[0, 1, 2, 3, 6, 8, 9]), "0-3,6,8-9");
    let d: Vec<Duration> = (1..=100).map(Duration::from_millis).collect();
    assert_eq!(latency::percentile(&d, 50), Duration::from_millis(50));
    assert_eq!(latency::percentile(&d, 95), Duration::from_millis(95));
}
