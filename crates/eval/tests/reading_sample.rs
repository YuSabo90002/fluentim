//! SC2: the committed hand-checked sample agrees with the current rebuild over
//! the real data, and every generated keystroke line round-trips. Needs the
//! pinned data: `FLUENTIM_EVAL_DATA=$(nix build .#eval-data --no-link
//! --print-out-paths) cargo test -p fluentim-eval --test reading_sample -- --ignored`.

use std::path::{Path, PathBuf};

use fluentim_eval::cli::Options;
use fluentim_eval::corpus::ud_gsd;
use fluentim_eval::{current_test_readings, data_section, sample};

fn data() -> PathBuf {
    PathBuf::from(std::env::var("FLUENTIM_EVAL_DATA").expect("FLUENTIM_EVAL_DATA names the eval-data directory"))
}

fn sample_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../eval/ud-gsd-reading-sample.tsv")
}

#[test]
#[ignore = "needs data"]
fn sample_matches_the_current_rebuild() {
    let data = data();
    let test = ud_gsd::load_split(&data, "test").unwrap();
    let current = current_test_readings(&test);
    let s = sample::load(&sample_file()).unwrap();
    assert_eq!(s.rows.len(), sample::SAMPLE_SIZE);
    // The rows are the seeded pick of non-excluded test sentences.
    let picked: Vec<&str> =
        sample::pick(Options::default().seed, test.lines.len()).into_iter().map(|i| test.lines[i].id.as_str()).collect();
    let ids: Vec<&str> = s.rows.iter().map(|r| r.sent_id.as_str()).collect();
    assert_eq!(ids, picked);
    for r in &s.rows {
        assert_eq!(current.get(&r.sent_id), Some(&r.rebuilt), "rebuilt column of {}", r.sent_id);
        let agree = if r.checked == r.rebuilt { "yes" } else { "no" };
        assert_eq!(r.agree, agree, "agree column of {}", r.sent_id);
    }
    let (a, n) = sample::agreement(&s, &current);
    assert_eq!(s.recorded, Some((a, n)), "recorded # agreement line");
    let text = std::fs::read_to_string(sample_file()).unwrap();
    assert!(text.lines().any(|l| l == format!("# agreement: {}", sample::agreement_text(a, n))));
}

#[test]
#[ignore = "needs data"]
fn every_keystroke_line_round_trips() {
    let section = data_section(&data(), &sample_file()).unwrap();
    let line = section.lines.iter().find(|l| l.starts_with("keystroke lines: ")).unwrap();
    assert!(line.ends_with(", round-trip failures: 0"), "{line}");
    assert_ne!(line.as_str(), "keystroke lines: 0, round-trip failures: 0");
}
