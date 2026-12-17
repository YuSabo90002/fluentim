//! `--ablation` (M008 T006, INTENT E4, N6): for each hold condition, the
//! typing replay with only that condition off; the shared-inference replay
//! (one exact-input judgment cache per line, owner correction "推論を使い回す
//! 形に直して") equals a fresh replay of every condition, on a fixture judge
//! whose segments trip every condition and on the IME's Mitsume judge
//! (`fluentim_mitsume::ImeJudge`, bundle `FLUENTIM_TEST_MITSUME_IME`, the
//! installed `share/fluentim/mitsume-v1-nano` of `.#fluentim`; panics when
//! unset). Line format and order.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use fluentim_eval::cli::Options;
use fluentim_eval::corpus::{TypedLine, build_line};
use fluentim_eval::sweep::{self, CONDITIONS};
use fluentim_eval::typing::Totals;
use fluentim_rule::{Judge, Request, Response, SegmentView, SpanCandidate};

/// Serialises the tests that run Mitsume.
static MODEL: Mutex<()> = Mutex::new(());

fn line(id: &str, pieces: &[(&str, &str)]) -> TypedLine {
    let p: Vec<(String, String)> = pieces.iter().map(|(g, r)| (g.to_string(), r.to_string())).collect();
    build_line(id, &p).unwrap()
}

fn lines() -> Vec<TypedLine> {
    vec![
        line(
            "a1",
            &[
                ("今日", "きょう"),
                ("は", "は"),
                ("とても", "とても"),
                ("いい", "いい"),
                ("天気", "てんき"),
                ("な", "な"),
                ("ので", "ので"),
                ("公園", "こうえん"),
                ("に", "に"),
                ("行き", "いき"),
                ("ます", "ます"),
                ("。", "。"),
            ],
        ),
        line(
            "a2",
            &[
                ("学校", "がっこう"),
                ("に", "に"),
                ("行って", "いって"),
                ("、", "、"),
                ("友達", "ともだち"),
                ("と", "と"),
                ("会った", "あった"),
                ("。", "。"),
            ],
        ),
    ]
}

/// One segment per character, decided by margin, but: a segment read こ is a
/// close homophone (gap 0.5), one read と disagrees with the unconstrained
/// path, and one read て is an unknown word. Every condition switched off
/// therefore changes the replay.
struct TripJudge {
    calls: u64,
}

impl Judge for TripJudge {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.calls += 1;
        let segments = req
            .reading
            .char_indices()
            .map(|(start, c)| {
                let end = start + c.len_utf8();
                SegmentView {
                    start,
                    end,
                    reading: c.to_string(),
                    surface: c.to_string(),
                    margin: 10.0,
                    agree: c != 'と',
                    homophone_gap: if c == 'こ' { 0.5 } else { 10.0 },
                    unknown: c == 'て',
                    candidates: vec![SpanCandidate { start, end, surface: c.to_string() }],
                    unconstrained_differs: None,
                    marginal: 0.0,
                }
            })
            .collect();
        Ok(Response {
            segments,
            draft: Vec::new(),
            fallback_used: false,
            surviving_candidates: 1,
            memo: false,
            elapsed: Duration::ZERO,
            length_bound: false,
        })
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        Ok(reading
            .char_indices()
            .map(|(start, c)| SpanCandidate { start, end: start + c.len_utf8(), surface: c.to_string() })
            .collect())
    }
}

fn lines_of(totals: &[Totals]) -> Vec<String> {
    sweep::ablation_section(totals).lines
}

#[test]
fn shared_equals_fresh_on_a_fixture_judge() {
    let cfg = Options::default().input_config();
    let lines = lines();
    let mut a = TripJudge { calls: 0 };
    let (fresh, rf) = sweep::ablation(&mut a, cfg, &lines, false).expect("fresh");
    let mut b = TripJudge { calls: 0 };
    let (shared, rs) = sweep::ablation(&mut b, cfg, &lines, true).expect("shared");
    assert_eq!(fresh, shared);
    assert_eq!(rf.reused, 0);
    assert!(rs.reused > 0, "the shared replay reused judgments: {rs:?}");
    assert!(b.calls < a.calls, "fewer real judgments with sharing ({} vs {})", b.calls, a.calls);
    // The conditions do bite on this fixture: not all four lines are equal.
    let l = lines_of(&shared);
    assert!(l.iter().any(|x| x.split_once(": ").unwrap().1 != l[0].split_once(": ").unwrap().1), "{l:?}");
    // And each line equals a fresh full replay with only that condition off.
    for (name, t) in CONDITIONS.iter().zip(&shared) {
        let off = sweep::condition_off(cfg, name);
        let mut j = TripJudge { calls: 0 };
        let one = fluentim_eval::typing::replay_lines(&mut j, off, &lines).expect("replay");
        assert_eq!(&one, t, "{name}");
    }
}

#[test]
fn line_format_and_order() {
    let cfg = Options::default().input_config();
    let (totals, _) = sweep::ablation(&mut TripJudge { calls: 0 }, cfg, &lines(), true).expect("ablation");
    let s = sweep::ablation_section(&totals);
    assert_eq!(s.name, "ablation");
    assert_eq!(CONDITIONS, ["homophones", "reselected", "disagreement", "unknown_word"]);
    let re = regex::Regex::new(
        r"^(homophones|reselected|disagreement|unknown_word) off: wrong-commit rate [0-9]+\.[0-9]{2}%, hold rate [0-9]+\.[0-9]{2}%, keystrokes until flush mean [0-9]+\.[0-9]{3}$",
    )
    .unwrap();
    assert_eq!(s.lines.len(), 4);
    for (l, name) in s.lines.iter().zip(CONDITIONS) {
        assert!(l.starts_with(&format!("{name} off: ")), "{l}");
        assert!(re.is_match(l), "{l}");
    }
    // Only the one flag is off.
    for name in CONDITIONS {
        let c = sweep::condition_off(cfg, name).rule.conditions;
        let off = [c.homophones, c.reselected, c.disagreement, c.unknown_word].iter().filter(|b| !**b).count();
        assert_eq!(off, 1, "{name}");
    }
}

fn ime_bundle() -> PathBuf {
    match std::env::var_os("FLUENTIM_TEST_MITSUME_IME") {
        Some(p) => PathBuf::from(p),
        None => panic!(
            "FLUENTIM_TEST_MITSUME_IME is not set: point it at the share/fluentim/mitsume-v1-nano directory of `nix build .#fluentim`"
        ),
    }
}

#[test]
fn shared_equals_fresh_on_the_ime_mitsume_judge() {
    let _lock = MODEL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = ime_bundle();
    let o = Options {
        engine: fluentim_eval::cli::EngineChoice::Mitsume,
        adapter: fluentim_eval::cli::Adapter::Ime,
        threshold_nats: fluentim_fcitx5::MITSUME_THRESHOLD_NATS,
        strong_nats: fluentim_fcitx5::MITSUME_STRONG_NATS,
        ..Options::default()
    };
    let cfg = o.input_config();
    let lines = lines();
    let (fresh, _) = {
        let mut j = fluentim_eval::mitsume::ImeJudge::open(&dir, 1).expect("open ImeJudge");
        sweep::ablation(&mut j, cfg, &lines, false).expect("fresh")
    };
    let (shared, r) = {
        let mut j = fluentim_eval::mitsume::ImeJudge::open(&dir, 1).expect("open ImeJudge");
        sweep::ablation(&mut j, cfg, &lines, true).expect("shared")
    };
    assert_eq!(lines_of(&fresh), lines_of(&shared));
    assert_eq!(fresh, shared);
    assert!(r.reused > 0, "{r:?}");
}
