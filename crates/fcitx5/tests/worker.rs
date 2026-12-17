//! Judgments run on the worker thread and come back to the
//! input machine (no dictionary, no model: a mock judge).
//! The judge is replaced without blocking the caller or the judgments.

use std::sync::mpsc::{Receiver, channel};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fluentim_input::{InputMachine, JudgeTicket, Key, SpanKind};
use fluentim_rule::{Judge, Request, Response, RuleConfig, SegmentView, SpanCandidate};
use sweet_fcitx5::worker::JudgeWorker;

const TIMEOUT: Duration = Duration::from_secs(10);

/// Waits a little, then cuts the reading with a fixed word list (longest
/// match); unmatched characters are one held segment each. Every word clears
/// the default threshold. Records the readings it judged.
struct SlowMock {
    words: Vec<(&'static str, &'static str)>,
    delay: Duration,
    /// Blocks the first judgment until released (to queue requests behind it).
    gate: Option<Receiver<()>>,
    judged: Arc<Mutex<Vec<String>>>,
}

impl SlowMock {
    fn new(words: &[(&'static str, &'static str)]) -> SlowMock {
        SlowMock {
            words: words.to_vec(),
            delay: Duration::from_millis(20),
            gate: None,
            judged: Arc::default(),
        }
    }

    fn segments(&self, reading: &str) -> Vec<SegmentView> {
        let mut out = Vec::new();
        let mut at = 0;
        while at < reading.len() {
            let rest = &reading[at..];
            let word = self.words.iter().filter(|(r, _)| rest.starts_with(r)).max_by_key(|(r, _)| r.len());
            let (len, surface, margin) = match word {
                Some((r, s)) => (r.len(), s.to_string(), 5.0),
                None => {
                    let c = rest.chars().next().unwrap();
                    (c.len_utf8(), c.to_string(), 0.0)
                }
            };
            out.push(SegmentView {
                start: at,
                end: at + len,
                reading: reading[at..at + len].to_string(),
                surface,
                margin,
                agree: true,
                homophone_gap: 10.0,
                unknown: false,
                candidates: Vec::new(),
                unconstrained_differs: None,
            });
            at += len;
        }
        out
    }
}

impl Judge for SlowMock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        if let Some(gate) = self.gate.take() {
            let _ = gate.recv_timeout(TIMEOUT);
        }
        std::thread::sleep(self.delay);
        self.judged.lock().unwrap().push(req.reading.to_string());
        Ok(Response {
            segments: self.segments(req.reading),
            draft: Vec::new(),
            fallback_used: false,
            surviving_candidates: 1,
            memo: false,
            elapsed: self.delay,
            length_bound: false,
        })
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        Ok(self.segments(reading).into_iter().map(|s| SpanCandidate { start: s.start, end: s.end, surface: s.surface }).collect())
    }
}

fn words() -> Vec<(&'static str, &'static str)> {
    vec![
        ("きょう", "今日"),
        ("は", "は"),
        ("いい", "良い"),
        ("てんき", "天気"),
        ("です", "です"),
        ("ね", "ね"),
    ]
}

fn type_keys(m: &mut InputMachine, keys: &str) {
    for c in keys.chars() {
        assert!(m.handle(Key::Char(c)), "{c}");
    }
}

/// Submits the machine's ticket; the completion stores the result and
/// "notifies" through the channel, as the addon's callback does.
fn submit(w: &JudgeWorker, m: &InputMachine, results: &std::sync::mpsc::Sender<(JudgeTicket, Response)>) -> JudgeTicket {
    let ticket = m.judge_ticket().expect("a reading to judge");
    let tx = results.clone();
    w.submit(ticket.clone(), move |t, r| {
        let _ = tx.send((t, r));
    });
    ticket
}

/// Main loop: judge, wait for the notification, apply, until nothing is left
/// to judge.
fn settle(w: &JudgeWorker, m: &mut InputMachine) {
    let (tx, rx) = channel();
    for _ in 0..64 {
        if m.judge_ticket().is_none() {
            return;
        }
        submit(w, m, &tx);
        let (t, r) = rx.recv_timeout(TIMEOUT).expect("judgment notified");
        assert!(m.apply_judgment(&t, &r));
    }
    panic!("judging did not settle");
}

#[test]
fn judgment_from_the_worker_updates_the_preedit_and_flushes_by_the_rule() {
    let w = JudgeWorker::new(SlowMock::new(&words()));
    let mut m = InputMachine::new(RuleConfig::default());
    type_keys(&mut m, "kyouhaii");
    assert_eq!(m.preedit().text, "〔きょうはいい〕", "before the judgment: hiragana in 〔〕");
    settle(&w, &mut m);
    let p = m.preedit();
    assert_eq!(p.text, "今日は良い", "after the judgment: decided surfaces");
    assert!(p.spans.iter().all(|s| s.2 == SpanKind::Decided), "{p:?}");
    assert_eq!(m.take_commit(), "", "three segments: nothing has three to its right yet");

    // 今日/は/良い/天気/です: 今日 has は・良い・天気 to its right besides the last
    // (eng counting, hold 3), so it flushes.
    for part in ["tenki", "desu"] {
        type_keys(&mut m, part);
        settle(&w, &mut m);
    }
    assert_eq!(m.take_commit(), "今日");
    assert_eq!(m.preedit().text, "は良い天気です");
}

#[test]
fn a_result_for_an_older_reading_is_dropped() {
    let w = JudgeWorker::new(SlowMock::new(&words()));
    let mut m = InputMachine::new(RuleConfig::default());
    let (tx, rx) = channel();
    type_keys(&mut m, "kyouha");
    submit(&w, &m, &tx);
    // The reading changes while the judgment runs.
    type_keys(&mut m, "ii");
    let (t, r) = rx.recv_timeout(TIMEOUT).expect("judgment notified");
    assert_eq!(t.reading, "きょうは");
    assert!(!m.apply_judgment(&t, &r), "stale result must be dropped");
    assert_eq!(m.preedit().text, "〔きょうはいい〕");
    assert!(m.judge_ticket().is_some(), "the current reading still needs a judgment");
    settle(&w, &mut m);
    assert_eq!(m.preedit().text, "今日は良い");
}

#[test]
fn only_the_latest_request_is_judged() {
    let (release, gate) = channel();
    let mut mock = SlowMock::new(&words());
    mock.gate = Some(gate);
    let judged = Arc::clone(&mock.judged);
    let w = JudgeWorker::new(mock);
    let mut m = InputMachine::new(RuleConfig::default());
    let (tx, rx) = channel();

    // The first request occupies the worker until released.
    type_keys(&mut m, "kyou");
    let first = submit(&w, &m, &tx);
    std::thread::sleep(Duration::from_millis(100));
    // Two more requests queue behind it; the second replaces the first.
    type_keys(&mut m, "ha");
    let superseded = submit(&w, &m, &tx);
    type_keys(&mut m, "ii");
    let latest = submit(&w, &m, &tx);
    release.send(()).unwrap();

    let (t1, _) = rx.recv_timeout(TIMEOUT).unwrap();
    assert_eq!(t1, first);
    let (t2, r2) = rx.recv_timeout(TIMEOUT).unwrap();
    assert_eq!(t2, latest);
    assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "no other result arrives");
    assert!(!judged.lock().unwrap().contains(&superseded.reading));
    assert!(m.apply_judgment(&t2, &r2));
    assert_eq!(m.preedit().text, "今日は良い");
}

#[test]
fn a_failed_judgment_is_dropped_and_input_goes_on() {
    struct Failing;
    impl Judge for Failing {
        fn judge(&mut self, _: &Request<'_>) -> anyhow::Result<Response> {
            anyhow::bail!("no model")
        }
        fn draft(&mut self, _: &str) -> anyhow::Result<Vec<SpanCandidate>> {
            Ok(Vec::new())
        }
    }
    let w = JudgeWorker::new(Failing);
    let mut m = InputMachine::new(RuleConfig::default());
    let (tx, rx) = channel();
    type_keys(&mut m, "kana");
    submit(&w, &m, &tx);
    assert!(rx.recv_timeout(Duration::from_millis(300)).is_err());
    type_keys(&mut m, "n");
    assert_eq!(m.preedit().text, "〔かな〕n");
    m.commit_all();
    assert_eq!(m.take_commit(), "かなん");
}

/// The worker judges with `judge_spelled`, and the
/// ticket's English spellings reach the judge unchanged.
#[test]
fn the_ticket_spellings_reach_the_judge_through_judge_spelled() {
    type Seen = Arc<Mutex<Vec<(String, Vec<SpanCandidate>)>>>;
    struct Spelled {
        inner: SlowMock,
        seen: Seen,
    }
    impl Judge for Spelled {
        fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
            self.inner.judge(req)
        }
        fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
            self.inner.draft(reading)
        }
        fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
            self.seen.lock().unwrap().push((req.reading.to_string(), spellings.to_vec()));
            self.inner.judge(req)
        }
    }
    let seen = Seen::default();
    let w = JudgeWorker::new(Spelled { inner: SlowMock::new(&words()), seen: Arc::clone(&seen) });
    let (tx, rx) = channel();

    // A word readable both ways carries its typed spelling.
    let mut m = InputMachine::new(RuleConfig::default());
    type_keys(&mut m, "Made");
    let ticket = submit(&w, &m, &tx);
    assert!(!ticket.spellings.is_empty(), "the ticket has an English spelling: {ticket:?}");
    assert_eq!(ticket.spellings, vec![SpanCandidate { start: 0, end: "まで".len(), surface: "Made".into() }], "typed case");
    let (t, _) = rx.recv_timeout(TIMEOUT).expect("judgment notified");
    assert_eq!(t, ticket);
    {
        let seen = seen.lock().unwrap();
        let (reading, spellings) = seen.last().expect("judge_spelled was called");
        assert_eq!(reading, &ticket.reading);
        assert_eq!(spellings, &ticket.spellings, "the spellings arrive unchanged");
    }

    // Without English words the spellings are empty, still via judge_spelled.
    let mut m = InputMachine::new(RuleConfig::default());
    type_keys(&mut m, "kyouhaii");
    let ticket = submit(&w, &m, &tx);
    assert!(ticket.spellings.is_empty());
    let _ = rx.recv_timeout(TIMEOUT).expect("judgment notified");
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2, "every judgment goes through judge_spelled");
    assert_eq!(seen[1], (ticket.reading.clone(), Vec::new()));
}

/// A mock judge that records which judge (by name) judged which reading.
struct Named {
    name: &'static str,
    inner: SlowMock,
    log: Arc<Mutex<Vec<(&'static str, String)>>>,
}

impl Judge for Named {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.log.lock().unwrap().push((self.name, req.reading.to_string()));
        self.inner.judge(req)
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        self.inner.draft(reading)
    }
}

type JudgeLog = Arc<Mutex<Vec<(&'static str, String)>>>;

fn named(name: &'static str, log: &JudgeLog) -> Named {
    Named { name, inner: SlowMock::new(&words()), log: Arc::clone(log) }
}

fn wait_until(what: &str, cond: impl Fn() -> bool) {
    let start = Instant::now();
    while !cond() {
        assert!(start.elapsed() < TIMEOUT, "timed out waiting: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Judges the machine's current reading and returns who judged it and the
/// worker's epoch seen inside the completion (as the addon records it).
fn judge_once(w: &Arc<JudgeWorker>, m: &InputMachine, log: &JudgeLog) -> (&'static str, u64) {
    let (tx, rx) = channel();
    let ticket = m.judge_ticket().expect("a reading to judge");
    let wk = Arc::clone(w);
    w.submit(ticket.clone(), move |t, r| {
        let _ = tx.send((t, r, wk.epoch()));
    });
    let (t, _, epoch) = rx.recv_timeout(TIMEOUT).expect("judgment notified");
    assert_eq!(t, ticket);
    let by = log.lock().unwrap().iter().rev().find(|(_, r)| *r == ticket.reading).expect("judged").0;
    (by, epoch)
}

#[test]
fn replace_returns_at_once_the_old_judge_serves_until_the_new_one_is_loaded() {
    let log = JudgeLog::default();
    let w = Arc::new(JudgeWorker::with_key("xsmall", named("xsmall", &log)));
    let mut m = InputMachine::new(RuleConfig::default());

    // The load waits until released: `replace` must return before that.
    let (release, gate) = channel::<()>();
    let new = named("small", &log);
    let load_done = Arc::new(AtomicBool::new(false));
    let done = Arc::clone(&load_done);
    let started = Instant::now();
    assert!(w.replace("small", move || {
        let _ = gate.recv_timeout(TIMEOUT);
        done.store(true, Ordering::SeqCst);
        Some(new)
    }));
    assert!(started.elapsed() < Duration::from_secs(1), "replace returned without waiting");
    assert!(!load_done.load(Ordering::SeqCst), "replace returned before the load finished");
    assert_eq!(w.loading(), Some("small"));

    // While loading: the old judge judges, the epoch is unchanged.
    type_keys(&mut m, "kyouha");
    assert_eq!(judge_once(&w, &m, &log), ("xsmall", 0));
    // Asking for the model being loaded does nothing.
    assert!(!w.replace("small", || -> Option<Named> { panic!("must not load twice") }));

    release.send(()).unwrap();
    wait_until("the swap", || w.epoch() == 1);
    assert_eq!(w.current(), "small");
    assert_eq!(w.loading(), None);

    // After the swap: the new judge judges, with the new epoch.
    type_keys(&mut m, "ii");
    assert_eq!(judge_once(&w, &m, &log), ("small", 1));

    // Asking for the model in use does nothing.
    let called = Arc::new(AtomicBool::new(false));
    let c = Arc::clone(&called);
    assert!(!w.replace("small", move || -> Option<Named> {
        c.store(true, Ordering::SeqCst);
        None
    }));
    std::thread::sleep(Duration::from_millis(50));
    assert!(!called.load(Ordering::SeqCst));
    assert_eq!(w.epoch(), 1);
}

#[test]
fn a_failed_or_panicking_load_keeps_the_old_judge_and_the_worker_running() {
    let log = JudgeLog::default();
    let w = Arc::new(JudgeWorker::with_key("xsmall", named("xsmall", &log)));
    let mut m = InputMachine::new(RuleConfig::default());

    assert!(w.replace("small", || -> Option<Named> { None }));
    wait_until("the failed load", || w.loading().is_none());
    type_keys(&mut m, "kyou");
    assert_eq!(judge_once(&w, &m, &log), ("xsmall", 0));

    assert!(w.replace("small", || -> Option<Named> { panic!("model file is broken") }));
    wait_until("the panicking load", || w.loading().is_none());
    type_keys(&mut m, "ha");
    assert_eq!(judge_once(&w, &m, &log), ("xsmall", 0));
    assert_eq!(w.current(), "xsmall");
    assert_eq!(w.epoch(), 0);

    // A later load still works.
    let new = named("small", &log);
    assert!(w.replace("small", move || Some(new)));
    wait_until("the swap", || w.epoch() == 1);
    type_keys(&mut m, "ii");
    assert_eq!(judge_once(&w, &m, &log), ("small", 1));
}

#[test]
fn asking_for_the_judge_in_use_while_loading_cancels_the_load() {
    let log = JudgeLog::default();
    let w = Arc::new(JudgeWorker::with_key("xsmall", named("xsmall", &log)));
    let mut m = InputMachine::new(RuleConfig::default());
    let (release, gate) = channel::<()>();
    let new = named("small", &log);
    assert!(w.replace("small", move || {
        let _ = gate.recv_timeout(TIMEOUT);
        Some(new)
    }));
    assert!(w.replace("xsmall", || -> Option<Named> { panic!("the judge in use is not reloaded") }));
    assert_eq!(w.loading(), None);
    release.send(()).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(w.epoch(), 0, "the cancelled load is dropped");
    type_keys(&mut m, "kyou");
    assert_eq!(judge_once(&w, &m, &log), ("xsmall", 0));
}

/// Records the entry and exit of every `judge` call of every judge it is
/// shared with, and the most calls ever inside `judge` at once.
#[derive(Default)]
struct Overlap {
    inside: std::sync::atomic::AtomicUsize,
    most: std::sync::atomic::AtomicUsize,
    /// (judge name, entry, exit) of every call, in exit order.
    calls: Mutex<Vec<(&'static str, Instant, Instant)>>,
}

/// A mock judge that takes its time inside `judge` and reports to [`Overlap`].
struct Timed {
    name: &'static str,
    inner: SlowMock,
    overlap: Arc<Overlap>,
}

impl Judge for Timed {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        let entry = Instant::now();
        let now = self.overlap.inside.fetch_add(1, Ordering::SeqCst) + 1;
        self.overlap.most.fetch_max(now, Ordering::SeqCst);
        let r = self.inner.judge(req);
        self.overlap.inside.fetch_sub(1, Ordering::SeqCst);
        self.overlap.calls.lock().unwrap().push((self.name, entry, Instant::now()));
        r
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        self.inner.draft(reading)
    }
}

/// E6 (INTENT, owner ruling "IME の設定で繰り返し同じ・同時実行しない"): across a
/// `replace` from one judge to another (the converter switch: from Mitsume,
/// the judge at start since M008 T010, to `converter = sweet` with xsmall), no
/// two `judge` calls overlap in time, and every result after the swap comes
/// from the new judge.
#[test]
fn e6_judge_calls_never_overlap_across_a_replace() {
    let overlap = Arc::new(Overlap::default());
    let timed = |name| {
        let mut inner = SlowMock::new(&words());
        inner.delay = Duration::from_millis(15);
        Timed { name, inner, overlap: Arc::clone(&overlap) }
    };
    let w = Arc::new(JudgeWorker::with_key("mitsume", timed("old")));
    let (tx, rx) = channel::<(&'static str, u64, String)>();
    let readings = ["きょう", "きょうは", "きょうはい", "きょうはいい", "きょうはいいて", "きょうはいいてん"];

    // Keep the worker busy with requests (each submitted after the previous
    // result) while the new judge loads and swaps in.
    let submit_one = |reading: &str| {
        let mut m = InputMachine::new(RuleConfig::default());
        let keys = match reading {
            "きょう" => "kyou",
            "きょうは" => "kyouha",
            "きょうはい" => "kyouhai",
            "きょうはいい" => "kyouhaii",
            "きょうはいいて" => "kyouhaiite",
            _ => "kyouhaiiten",
        };
        type_keys(&mut m, keys);
        let ticket = m.judge_ticket().expect("a reading to judge");
        let tx = tx.clone();
        let wk = Arc::clone(&w);
        let reading = ticket.reading.clone();
        w.submit(ticket, move |_, _| {
            let _ = tx.send(("", wk.epoch(), reading));
        });
    };
    submit_one(readings[0]);
    let (release, gate) = channel::<()>();
    let new = timed("new");
    assert!(w.replace("xsmall", move || {
        let _ = gate.recv_timeout(TIMEOUT);
        Some(new)
    }));
    let mut results = Vec::new();
    for (i, reading) in readings.iter().enumerate().skip(1) {
        results.push(rx.recv_timeout(TIMEOUT).expect("judgment notified"));
        if i == 2 {
            // The load finishes while judgments are being asked for.
            release.send(()).unwrap();
        }
        submit_one(reading);
        std::thread::sleep(Duration::from_millis(5));
    }
    results.push(rx.recv_timeout(TIMEOUT).expect("judgment notified"));
    wait_until("the swap", || w.epoch() == 1);
    // One more after the swap is certain.
    submit_one("きょうはいいてん");
    results.push(rx.recv_timeout(TIMEOUT).expect("judgment notified"));
    assert_eq!(w.current(), "xsmall");

    assert_eq!(overlap.most.load(Ordering::SeqCst), 1, "two judge calls ran at the same time");
    let calls = overlap.calls.lock().unwrap().clone();
    assert_eq!(calls.len(), results.len(), "{calls:?}");
    for pair in calls.windows(2) {
        assert!(pair[0].2 <= pair[1].1, "a call started before the previous one ended: {pair:?}");
    }
    // Calls in order: the old judge, then only the new one.
    let names: Vec<&str> = calls.iter().map(|c| c.0).collect();
    let first_new = names.iter().position(|n| *n == "new").expect("the new judge judged");
    assert!(first_new > 0, "the old judge judged before the swap: {names:?}");
    assert!(names[first_new..].iter().all(|n| *n == "new"), "every call after the swap is the new judge's: {names:?}");
    // Every result with the new epoch was judged by the new judge, in order.
    for (i, (_, epoch, _)) in results.iter().enumerate() {
        assert_eq!(*epoch == 1, names[i] == "new", "result {i}: epoch {epoch}, judged by {}", names[i]);
    }
}

#[test]
fn zenz_model_names() {
    use sweet_fcitx5::ZenzModel;
    assert_eq!(ZenzModel::default(), ZenzModel::Xsmall);
    assert_eq!(ZenzModel::Xsmall.dir_name(), "zenz-v3.1-xsmall");
    assert_eq!(ZenzModel::Small.dir_name(), "zenz-v3.1-small");
    assert_eq!(ZenzModel::Xsmall.key(), "xsmall");
    assert_eq!(ZenzModel::Small.key(), "small");
    // The public entry points a config reload calls.
    let _: fn(ZenzModel) = sweet_fcitx5::select_model;
    let _: fn(sweet_fcitx5::Converter, ZenzModel) = sweet_fcitx5::select_converter;
    // The judge at start is the default converter's (M008 T010): Mitsume.
    assert_eq!(sweet_fcitx5::Settings::default().converter, sweet_fcitx5::Converter::Mitsume);
}

/// Finding only (not part of Verify): with `FLUENTIM_TEST_PKG=<nix out>`, loads
/// the installed small model with the installed dictionary and prints the
/// load time.
#[test]
fn small_model_loads_from_the_package_when_given() {
    let Ok(pkg) = std::env::var("FLUENTIM_TEST_PKG") else { return };
    let share = std::path::Path::new(&pkg).join("share/fluentim");
    let start = Instant::now();
    let engine = fluentim_rule::Engine::load(
        &share.join("system.dict"),
        &share.join("zenz-v3.1-small"),
        fluentim_rule::EngineOptions::default(),
    );
    assert!(engine.is_ok(), "small loads");
    eprintln!("finding: zenz-v3.1-small loaded in {} ms", start.elapsed().as_millis());
}
