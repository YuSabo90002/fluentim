//! sekkai M001 SC4: judgments run on the worker thread and come back to the
//! input machine (no dictionary, no model: a mock judge).

use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sekkai_input::{InputMachine, JudgeTicket, Key, SpanKind};
use sekkai_rule::{Judge, Request, Response, RuleConfig, SegmentView, SpanCandidate};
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
    assert_eq!(m.preedit().text, "きょうはいい", "before the judgment: hiragana");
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
    assert_eq!(m.preedit().text, "きょうはいい");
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
    assert_eq!(m.preedit().text, "かなn");
    m.commit_all();
    assert_eq!(m.take_commit(), "かなん");
}
