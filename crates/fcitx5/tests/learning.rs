//! Local learning in the fcitx5 layer (issue #4), with no model: which
//! commits are learned and how strongly ([`learning::Tracker`]), the learning
//! gate (the input log's, with `learn`), and the worker's learn queue and
//! saving (a mock judge).

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fluentim_fcitx5::config::parse_config;
use fluentim_fcitx5::learning::Tracker;
use fluentim_fcitx5::logging::{CAP_PASSWORD, CAP_TERMINAL, ContextInfo, Recorder};
use fluentim_fcitx5::worker::{JudgeWorker, SAVE_IDLE};
use fluentim_input::{BoundaryCause, FlushPiece, FlushTrigger, LogEvent};
use fluentim_rule::{Commit, CommitPiece, Judge, Learned, Request, Response, SpanCandidate};

fn flush(reading: &str, surface: &str) -> LogEvent {
    LogEvent::Flush(FlushPiece {
        surface: surface.into(),
        reading: reading.into(),
        keys: String::new(),
        english: false,
        trigger: FlushTrigger::Judgment,
    })
}

fn english(word: &str) -> LogEvent {
    LogEvent::Flush(FlushPiece {
        surface: format!("{word} "),
        reading: word.into(),
        keys: word.into(),
        english: true,
        trigger: FlushTrigger::EnglishSpace,
    })
}

fn piece(reading: &str, surface: &str, chosen: bool) -> CommitPiece {
    CommitPiece { reading: reading.into(), surface: surface.into(), chosen }
}

#[test]
fn every_flushed_piece_is_learned_and_a_boundary_ends_the_commit() {
    let mut t = Tracker::default();
    let commits = t.commits(&[
        flush("きょうは", "今日は"),
        flush("あめ", "雨"),
        LogEvent::Boundary(BoundaryCause::Enter),
        flush("ねこ", "猫"),
    ]);
    assert_eq!(
        commits,
        vec![
            Commit { pieces: vec![piece("きょうは", "今日は", false), piece("あめ", "雨", false)] },
            Commit { pieces: vec![piece("ねこ", "猫", false)] },
        ]
    );
}

#[test]
fn a_reselected_candidate_is_chosen_and_english_words_are_not_learned() {
    let mut t = Tracker::default();
    let commits = t.commits(&[
        LogEvent::Reselect { before: "記者".into(), after: "汽車".into(), english: false },
        flush("きしゃ", "汽車"),
        flush("で", "で"),
        english("test"),
        // An English reselection marks nothing.
        LogEvent::Reselect { before: "made".into(), after: "まで".into(), english: true },
        flush("まで", "まで"),
    ]);
    assert_eq!(
        commits,
        vec![Commit {
            pieces: vec![piece("きしゃ", "汽車", true), piece("で", "で", false), piece("まで", "まで", false)]
        }]
    );
}

#[test]
fn the_range_fixed_in_edit_mode_is_chosen_once() {
    let mut t = Tracker::default();
    let commits = t.commits(&[
        LogEvent::EditEnter,
        LogEvent::EditEnd { reading: "かいました".into() },
        flush("かいました", "買いました"),
        flush("かいました", "買いました"),
    ]);
    assert_eq!(
        commits,
        vec![Commit { pieces: vec![piece("かいました", "買いました", true), piece("かいました", "買いました", false)] }]
    );
    // An edit ended by flushing everything (no reading) marks nothing; a
    // boundary forgets a fixed range not yet flushed.
    let commits = t.commits(&[
        LogEvent::EditEnd { reading: String::new() },
        flush("ねこ", "ねこ"),
        LogEvent::EditEnd { reading: "いぬ".into() },
        LogEvent::Boundary(BoundaryCause::Move),
        flush("いぬ", "犬"),
    ]);
    assert_eq!(
        commits,
        vec![Commit { pieces: vec![piece("ねこ", "ねこ", false)] }, Commit { pieces: vec![piece("いぬ", "犬", false)] }]
    );
}

fn app(caps: u64) -> ContextInfo {
    ContextInfo { program: "org.example.editor".into(), frontend: "dbus".into(), capabilities: caps }
}

/// The learning gate: with the defaults (`learn = on`, `log = off`) a normal
/// field is learned while nothing is logged; password and terminal fields,
/// excluded applications and `learn = off` learn nothing.
#[test]
fn the_learning_gate_is_the_log_gate_with_learn() {
    let (defaults, _) = parse_config("");
    assert!(!defaults.log.log, "the log is off by default");
    let events = || vec![flush("あめ", "雨"), LogEvent::Boundary(BoundaryCause::Enter)];
    let learned = |settings: &fluentim_fcitx5::config::Settings, info: ContextInfo| {
        let mut r = Recorder::new(0);
        r.decide(&settings.learn_gate(), &info, false, &mut Vec::new(), 0);
        r.pass(events(), false)
    };
    assert_eq!(learned(&defaults, app(0)), events());
    assert!(learned(&defaults, app(CAP_PASSWORD)).is_empty());
    assert!(learned(&defaults, app(CAP_TERMINAL)).is_empty());
    assert!(learned(&defaults, ContextInfo { program: "kitty".into(), ..app(0) }).is_empty());
    let (off, _) = parse_config("learn = off\nlog = on\n");
    assert!(learned(&off, app(0)).is_empty());
}

/// A preedit typed while learning was off (a password field) is not learned
/// after the field becomes a normal one, until the preedit is empty once.
#[test]
fn a_preedit_typed_while_off_is_not_learned() {
    let (s, _) = parse_config("");
    let mut r = Recorder::new(0);
    r.decide(&s.learn_gate(), &app(CAP_PASSWORD), true, &mut Vec::new(), 0);
    r.decide(&s.learn_gate(), &app(0), true, &mut Vec::new(), 0);
    assert!(r.pass(vec![flush("ひみつ", "秘密")], false).is_empty());
    assert_eq!(r.pass(vec![flush("うみ", "海")], false), vec![flush("うみ", "海")]);
}

/// Records learn calls; `take_learned` gives the commits learned so far.
#[derive(Default)]
struct LearnMock {
    learned: Vec<Commit>,
    on: bool,
    dirty: bool,
    calls: Arc<Mutex<Vec<String>>>,
}

impl Judge for LearnMock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.calls.lock().unwrap().push(format!("judge {}", req.reading));
        anyhow::bail!("not used")
    }
    fn draft(&mut self, _reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        Ok(Vec::new())
    }
    fn learn(&mut self, commit: &Commit) {
        self.calls.lock().unwrap().push(format!("learn {}", commit.pieces[0].reading));
        if self.on {
            self.learned.push(commit.clone());
            self.dirty = true;
        }
    }
    fn set_learning(&mut self, on: bool) {
        self.calls.lock().unwrap().push(format!("set {on}"));
        self.on = on;
    }
    fn take_learned(&mut self) -> Option<Learned> {
        if !std::mem::take(&mut self.dirty) {
            return None;
        }
        let text: String = self.learned.iter().map(|c| format!("{}\n", c.pieces[0].reading)).collect();
        Some(vec![("history.tsv", text)])
    }
}

fn commit(reading: &str) -> Commit {
    Commit { pieces: vec![piece(reading, reading, false)] }
}

/// The learn queue keeps every item in order (judgment requests are dropped
/// when replaced, learning is not), and what was learned reaches the saver
/// once the queue has been quiet for `SAVE_IDLE`.
#[test]
fn the_worker_learns_in_order_and_saves_after_a_quiet_moment() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let w = JudgeWorker::new(LearnMock { calls: Arc::clone(&calls), ..LearnMock::default() });
    let (tx, rx) = channel();
    w.set_saver(move |files: Learned| tx.send(files).unwrap());
    w.set_learning(true);
    w.learn(vec![commit("あ"), commit("い")]);
    w.learn(vec![commit("う")]);
    let saved = rx.recv_timeout(SAVE_IDLE + Duration::from_secs(10)).expect("saved after the quiet moment");
    assert_eq!(saved, vec![("history.tsv", "あ\nい\nう\n".to_string())]);
    assert_eq!(*calls.lock().unwrap(), ["set true", "learn あ", "learn い", "learn う"]);
    // Off: learned nothing, saved nothing.
    w.set_learning(false);
    w.learn(vec![commit("え")]);
    assert!(rx.recv_timeout(SAVE_IDLE + Duration::from_secs(2)).is_err(), "nothing to save while off");
}

/// `sync` saves at once, without waiting for the quiet moment, after the
/// learning queued before it.
#[test]
fn sync_saves_at_once() {
    let w = JudgeWorker::new(LearnMock::default());
    let (tx, rx) = channel();
    w.set_saver(move |files: Learned| tx.send(files).unwrap());
    w.set_learning(true);
    w.learn(vec![commit("か")]);
    w.sync();
    let saved = rx.recv_timeout(SAVE_IDLE / 2).expect("saved before the quiet moment");
    assert_eq!(saved, vec![("history.tsv", "か\n".to_string())]);
    // Nothing new: a sync saves nothing.
    w.sync();
    assert!(rx.recv_timeout(SAVE_IDLE + Duration::from_secs(1)).is_err());
}
