//! The recorder of one input context: the machine's events
//! as records, written through a `fluentim_log::Writer` on a temporary directory.
//!
//! - E5・E19 (criterion SC1): events are written in the order given, with the
//!   Interface contract's mapping; a focus out or click with an empty preedit writes
//!   one boundary without the machine.
//! - E6 (held-out, user ruling, INTENT): 「`log = off` の後は新しい行が増えず、既存の
//!   ファイルの中身・大きさ・更新時刻・権限が変わらない。`log = on` に戻すと、その日の
//!   ファイルに追記を続ける」.
//! - E9 (held-out, user ruling, INTENT): 「欄の種類が途中で変わったとき
//!   （`CapabilityChangedEvent`）、記録の可否をその時点で引き直す。記録しない側に変わったら、
//!   そのコンテキストでまだ書いていない分（流す前の打鍵など）は捨てる。記録する側に変わった
//!   後の事象だけを書く」.
//! - E12 (held-out, user ruling, INTENT): 「英語として流した語は、既定で文字数だけを
//!   残し、表記も打鍵も残さない。そのため打鍵はそのコンテキストで流すまで手元に貯め、流した
//!   文節と一緒に書く。`log_english = on` で表記と打鍵を残す」.
//!
//! No environment variable is changed; every test has its own directory, so the tests
//! run in parallel. The texts are made-up neutral words.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use fluentim_input::{BoundaryCause, FlushPiece, FlushTrigger, InputConfig, InputMachine, Key, LogEvent};
use fluentim_log::{Cause, EditAction, Event, Record, Trigger, Writer, file_name_for, parse_line};
use fluentim_fcitx5::LogSettings;
use fluentim_fcitx5::logging::{CAP_PASSWORD, ContextInfo, Recorder, next_ctx};

/// A fixed event time (2026-11-30 03:00 UTC): every write goes to one daily file.
const T: u64 = 1_796_000_000_000;

/// A fresh directory path under the system's temporary directory (not created).
struct TempLog(PathBuf);

impl TempLog {
    fn new(name: &str) -> TempLog {
        static N: AtomicU32 = AtomicU32::new(0);
        let p = std::env::temp_dir().join(format!(
            "fluentim-log-recorder-{}-{}-{name}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&p);
        TempLog(p)
    }

    /// The log directory the writer creates.
    fn dir(&self) -> PathBuf {
        self.0.join("fluentim").join("log")
    }

    fn writer(&self) -> Writer {
        Writer::at(self.dir())
    }

    fn file(&self) -> PathBuf {
        self.dir().join(file_name_for(T))
    }

    fn records(&self) -> Vec<Record> {
        match std::fs::read_to_string(self.file()) {
            Ok(text) => text.lines().map(|l| parse_line(l).expect("a record")).collect(),
            Err(_) => Vec::new(),
        }
    }
}

impl Drop for TempLog {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn piece(surface: &str, reading: &str, keys: &str, english: bool, trigger: FlushTrigger) -> LogEvent {
    LogEvent::Flush(FlushPiece {
        surface: surface.into(),
        reading: reading.into(),
        keys: keys.into(),
        english,
        trigger,
    })
}

fn app() -> ContextInfo {
    ContextInfo { program: "org.example.editor".into(), frontend: "dbus".into(), capabilities: 0 }
}

/// The default settings with `log = on` (the default is off).
fn on() -> LogSettings {
    LogSettings { log: true, ..LogSettings::default() }
}

/// A recorder that records (decided with `log = on` and the other defaults, empty preedit).
fn recording(ctx: u64, w: &mut Writer) -> Recorder {
    let mut r = Recorder::new(ctx);
    r.decide(&on(), &app(), false, w, T);
    assert!(r.allowed());
    r
}

fn events(recs: &[Record]) -> Vec<Event> {
    recs.iter().map(|r| r.event.clone()).collect()
}

fn flush(surface: Option<&str>, reading: Option<&str>, keys: Option<&str>, chars: u32, english: bool, trigger: Trigger) -> Event {
    Event::Flush {
        surface: surface.map(Into::into),
        reading: reading.map(Into::into),
        keys: keys.map(Into::into),
        chars,
        english,
        forced: trigger.forced(),
        trigger,
    }
}

/// Every event of the machine, in an order a context could see them.
fn every_event() -> Vec<LogEvent> {
    vec![
        piece("今日は", "きょうは", "kyouha", false, FlushTrigger::Judgment),
        piece("雨。", "あめ。", "ame.", false, FlushTrigger::Period),
        piece("、", "、", ",", false, FlushTrigger::Punct),
        piece("晴れ", "はれ", "hare", false, FlushTrigger::EnglishSpace),
        piece("test ", "test", "test", true, FlushTrigger::EnglishSpace),
        LogEvent::EditEnter,
        LogEvent::EditEnd { reading: String::new() },
        LogEvent::EditCancel,
        LogEvent::Reselect { before: "雨".into(), after: "飴".into(), english: false },
        piece("飴", "あめ", "ame", false, FlushTrigger::Candidate),
        piece("です", "です", "desu", false, FlushTrigger::Approve),
        piece("ね", "ね", "ne", false, FlushTrigger::Limit),
        piece("よ", "よ", "yo", false, FlushTrigger::Enter),
        LogEvent::Boundary(BoundaryCause::Enter),
        LogEvent::PassBackspace,
        piece("森", "もり", "mori", false, FlushTrigger::Move),
        LogEvent::Boundary(BoundaryCause::Move),
        piece("川", "かわ", "kawa", false, FlushTrigger::CommitAll),
        LogEvent::Boundary(BoundaryCause::CommitAll),
    ]
}

fn assert_same_file(path: &Path, before: &(Vec<u8>, u64, std::time::SystemTime, u32)) {
    let meta = std::fs::metadata(path).unwrap();
    let now = (std::fs::read(path).unwrap(), meta.len(), meta.modified().unwrap(), meta.permissions().mode());
    assert_eq!(&now, before);
}

fn snapshot(path: &Path) -> (Vec<u8>, u64, std::time::SystemTime, u32) {
    let meta = std::fs::metadata(path).unwrap();
    (std::fs::read(path).unwrap(), meta.len(), meta.modified().unwrap(), meta.permissions().mode())
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    v.sort();
    v
}

// --- E5・E19: the mapping and the order --------------------------------------------

#[test]
fn e5_events_are_written_in_order_with_the_contract_mapping() {
    let t = TempLog::new("mapping");
    let mut w = t.writer();
    let mut r = recording(42, &mut w);
    r.record(every_event(), Cause::Focus, true, false, &mut w, T);
    let recs = t.records();
    assert!(recs.iter().all(|x| x.ctx == 42 && x.t == T && x.v == 1));
    assert_eq!(
        events(&recs),
        vec![
            flush(Some("今日は"), Some("きょうは"), Some("kyouha"), 3, false, Trigger::Judgment),
            flush(Some("雨。"), Some("あめ。"), Some("ame."), 2, false, Trigger::Period),
            flush(Some("、"), Some("、"), Some(","), 1, false, Trigger::Punct),
            flush(Some("晴れ"), Some("はれ"), Some("hare"), 2, false, Trigger::EnglishSpace),
            flush(Some("test "), Some("test"), Some("test"), 5, true, Trigger::EnglishSpace),
            Event::Edit { action: EditAction::Enter },
            Event::Edit { action: EditAction::End },
            Event::Edit { action: EditAction::Cancel },
            Event::Reselect { before: Some("雨".into()), after: Some("飴".into()), english: false },
            flush(Some("飴"), Some("あめ"), Some("ame"), 1, false, Trigger::Candidate),
            flush(Some("です"), Some("です"), Some("desu"), 2, false, Trigger::Approve),
            flush(Some("ね"), Some("ね"), Some("ne"), 1, false, Trigger::Limit),
            flush(Some("よ"), Some("よ"), Some("yo"), 1, false, Trigger::Enter),
            Event::Boundary { cause: Cause::Enter },
            Event::Backspace,
            flush(Some("森"), Some("もり"), Some("mori"), 1, false, Trigger::Move),
            Event::Boundary { cause: Cause::Move },
            flush(Some("川"), Some("かわ"), Some("kawa"), 1, false, Trigger::Focus),
            Event::Boundary { cause: Cause::Focus },
        ]
    );
    // forced follows the trigger.
    for rec in &recs {
        if let Event::Flush { forced, trigger, .. } = &rec.event {
            assert_eq!(*forced, trigger.forced());
        }
    }
}

#[test]
fn e5_commit_all_stands_for_focus_click_or_ime_off() {
    for (cause, trigger) in [(Cause::Focus, Trigger::Focus), (Cause::Click, Trigger::Click), (Cause::ImeOff, Trigger::ImeOff)] {
        let t = TempLog::new("commit-all");
        let mut w = t.writer();
        let mut r = recording(7, &mut w);
        r.record(
            vec![piece("川", "かわ", "kawa", false, FlushTrigger::CommitAll), LogEvent::Boundary(BoundaryCause::CommitAll)],
            cause,
            false,
            false,
            &mut w,
            T,
        );
        assert_eq!(
            events(&t.records()),
            vec![flush(Some("川"), Some("かわ"), Some("kawa"), 1, false, trigger), Event::Boundary { cause }],
            "{cause:?}"
        );
        assert!(trigger.forced());
    }
}

#[test]
fn e5_empty_focus_out_and_click_write_one_boundary_without_the_machine() {
    let t = TempLog::new("empty-boundary");
    let mut w = t.writer();
    let mut r = recording(9, &mut w);
    r.boundary(Cause::Focus, &mut w, T);
    r.boundary(Cause::Click, &mut w, T);
    assert_eq!(
        events(&t.records()),
        vec![Event::Boundary { cause: Cause::Focus }, Event::Boundary { cause: Cause::Click }]
    );
}

#[test]
fn e5_contexts_keep_their_own_numbers() {
    let t = TempLog::new("ctx");
    let mut w = t.writer();
    let (a, b) = (next_ctx(), next_ctx());
    assert_ne!(a, b);
    // Process start (ms) × 1000 + sequence: same start, different sequence.
    assert_eq!(a / 1000, b / 1000);
    assert!(a / 1000 > 1_700_000_000_000, "a UTC millisecond start time: {a}");
    let mut ra = recording(a, &mut w);
    let mut rb = recording(b, &mut w);
    ra.record(vec![piece("山", "やま", "yama", false, FlushTrigger::Judgment)], Cause::Focus, false, true, &mut w, T);
    rb.record(vec![piece("海", "うみ", "umi", false, FlushTrigger::Judgment)], Cause::Focus, false, true, &mut w, T);
    ra.record(vec![LogEvent::Boundary(BoundaryCause::Enter)], Cause::Focus, false, false, &mut w, T);
    let recs = t.records();
    assert_eq!(recs.iter().map(|r| r.ctx).collect::<Vec<_>>(), vec![a, b, a]);
    assert_eq!(ra.ctx(), a);
    assert_eq!(rb.ctx(), b);
}

#[test]
fn e19_the_records_carry_no_deleted_text() {
    let t = TempLog::new("backspace");
    let mut w = t.writer();
    let mut r = recording(1, &mut w);
    r.record(vec![LogEvent::PassBackspace, LogEvent::PassBackspace], Cause::Focus, false, false, &mut w, T);
    let text = std::fs::read_to_string(t.file()).unwrap();
    assert_eq!(text.lines().count(), 2);
    for line in text.lines() {
        let rec = parse_line(line).unwrap();
        assert_eq!(rec.event, Event::Backspace);
        assert!(!line.contains("surface") && !line.contains("keys"), "{line}");
    }
}

// --- E12: English pieces ---------------------------------------------------------------

#[test]
fn e12_english_keeps_only_its_length_by_default() {
    let t = TempLog::new("english-off");
    let mut w = t.writer();
    let mut r = recording(3, &mut w);
    r.record(
        vec![
            piece("今日は", "きょうは", "kyouha", false, FlushTrigger::EnglishSpace),
            piece("GitHub ", "GitHub", "GitHub", true, FlushTrigger::EnglishSpace),
            LogEvent::Reselect { before: "まで".into(), after: "made".into(), english: true },
            piece("made", "made", "made", true, FlushTrigger::Candidate),
            LogEvent::Reselect { before: "雨".into(), after: "飴".into(), english: false },
        ],
        Cause::Focus,
        false,
        true,
        &mut w,
        T,
    );
    assert_eq!(
        events(&t.records()),
        vec![
            flush(Some("今日は"), Some("きょうは"), Some("kyouha"), 3, false, Trigger::EnglishSpace),
            flush(None, None, None, 7, true, Trigger::EnglishSpace),
            Event::Reselect { before: None, after: None, english: true },
            flush(None, None, None, 4, true, Trigger::Candidate),
            Event::Reselect { before: Some("雨".into()), after: Some("飴".into()), english: false },
        ]
    );
    let text = std::fs::read_to_string(t.file()).unwrap();
    assert!(!text.contains("GitHub") && !text.contains("made"), "no spelling or keystroke in the file");
    assert!(text.contains(r#""surface":null"#) && text.contains(r#""keys":null"#));
}

#[test]
fn e12_log_english_on_keeps_spelling_and_keystrokes() {
    let t = TempLog::new("english-on");
    let mut w = t.writer();
    let mut r = recording(3, &mut w);
    r.record(
        vec![
            piece("GitHub ", "GitHub", "GitHub", true, FlushTrigger::EnglishSpace),
            LogEvent::Reselect { before: "まで".into(), after: "made".into(), english: true },
        ],
        Cause::Focus,
        true,
        true,
        &mut w,
        T,
    );
    assert_eq!(
        events(&t.records()),
        vec![
            flush(Some("GitHub "), Some("GitHub"), Some("GitHub"), 7, true, Trigger::EnglishSpace),
            Event::Reselect { before: Some("まで".into()), after: Some("made".into()), english: true },
        ]
    );
}

#[test]
fn e12_nothing_is_written_before_the_flush() {
    let t = TempLog::new("english-held");
    let mut w = t.writer();
    let mut r = recording(5, &mut w);
    // The real state machine: an English word typed and still in the preedit.
    let mut m = InputMachine::with_config(InputConfig::default());
    for c in "test".chars() {
        assert!(m.handle(Key::Char(c)));
        let evs = m.take_log_events();
        assert!(evs.is_empty(), "{evs:?}");
        r.record(evs, Cause::Focus, false, m.is_active(), &mut w, T);
    }
    assert!(m.is_active());
    assert!(!t.dir().exists(), "no directory or file while the word is in the preedit");
    // The flush writes the piece, its length only.
    r.record(vec![piece("test ", "test", "test", true, FlushTrigger::EnglishSpace)], Cause::Focus, false, false, &mut w, T);
    assert_eq!(events(&t.records()), vec![flush(None, None, None, 5, true, Trigger::EnglishSpace)]);
}

// --- E6: log = off -----------------------------------------------------------------------

#[test]
fn e6_log_off_leaves_the_files_as_they_are_and_on_appends() {
    let t = TempLog::new("off");
    let mut w = t.writer();
    let mut r = recording(11, &mut w);
    r.record(vec![piece("山", "やま", "yama", false, FlushTrigger::Judgment)], Cause::Focus, false, true, &mut w, T);
    r.record(vec![LogEvent::Boundary(BoundaryCause::Enter)], Cause::Focus, false, false, &mut w, T);
    let file = t.file();
    let before = snapshot(&file);
    let listing = entries(&t.dir());
    let root = entries(&t.0);
    assert_eq!(before.3 & 0o777, 0o600);

    // log = off: nothing whatever is given.
    let off = LogSettings { log: false, ..LogSettings::default() };
    r.decide(&off, &app(), false, &mut w, T);
    assert!(!r.allowed());
    std::thread::sleep(std::time::Duration::from_millis(20));
    r.record(every_event(), Cause::Focus, false, false, &mut w, T);
    r.record(every_event(), Cause::Click, true, true, &mut w, T + 86_400_000);
    r.boundary(Cause::Focus, &mut w, T);
    r.boundary(Cause::Click, &mut w, T + 86_400_000);
    r.decide(&off, &app(), true, &mut w, T);
    assert_same_file(&file, &before);
    assert_eq!(entries(&t.dir()), listing, "no new file");
    assert_eq!(entries(&t.0), root, "no new directory");

    // A fresh writer (as a new process) with log = off touches nothing either.
    let mut fresh = Recorder::new(12);
    fresh.decide(&off, &app(), false, &mut w, T);
    fresh.record(every_event(), Cause::Focus, false, false, &mut w, T);
    assert_same_file(&file, &before);

    // log = on again: appended to the same day's file, earlier lines unchanged.
    r.decide(&on(), &app(), false, &mut w, T);
    r.record(vec![piece("海", "うみ", "umi", false, FlushTrigger::Judgment)], Cause::Focus, false, true, &mut w, T);
    let after = std::fs::read(&file).unwrap();
    assert!(after.starts_with(&before.0), "earlier lines unchanged");
    let added: Vec<Record> = String::from_utf8(after[before.0.len()..].to_vec())
        .unwrap()
        .lines()
        .map(|l| parse_line(l).unwrap())
        .collect();
    assert_eq!(
        events(&added),
        vec![
            Event::Boundary { cause: Cause::Gate },
            flush(Some("海"), Some("うみ"), Some("umi"), 1, false, Trigger::Judgment),
        ]
    );
    assert_eq!(entries(&t.dir()), listing, "still one daily file");
    assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
}

#[test]
fn e6_log_off_from_the_start_creates_nothing() {
    let t = TempLog::new("off-start");
    let mut w = t.writer();
    let mut r = Recorder::new(13);
    r.decide(&LogSettings { log: false, ..LogSettings::default() }, &app(), false, &mut w, T);
    r.record(every_event(), Cause::Focus, true, false, &mut w, T);
    r.boundary(Cause::Focus, &mut w, T);
    assert!(!t.0.exists(), "no directory is created");
}

// --- E9: the field changes its kind ------------------------------------------------------

fn password() -> ContextInfo {
    ContextInfo { capabilities: CAP_PASSWORD, ..app() }
}

#[test]
fn e9_off_drops_everything_and_on_writes_a_gate_then_only_new_input() {
    let t = TempLog::new("gate");
    let mut w = t.writer();
    let mut r = recording(21, &mut w);
    r.record(vec![piece("山", "やま", "yama", false, FlushTrigger::Judgment)], Cause::Focus, false, true, &mut w, T);
    let before = std::fs::read(t.file()).unwrap();

    // The field becomes a password field while a preedit is shown.
    r.decide(&on(), &password(), true, &mut w, T);
    assert!(!r.allowed());
    r.record(
        vec![
            piece("秘密", "ひみつ", "himitsu", false, FlushTrigger::Judgment),
            LogEvent::Reselect { before: "秘密".into(), after: "ひみつ".into(), english: false },
            piece("ひみつ", "ひみつ", "himitsu", false, FlushTrigger::Enter),
            LogEvent::Boundary(BoundaryCause::Enter),
            LogEvent::PassBackspace,
        ],
        Cause::Focus,
        false,
        true,
        &mut w,
        T,
    );
    assert_eq!(std::fs::read(t.file()).unwrap(), before, "nothing written while off");

    // Back to a normal field with a preedit typed while it was off.
    r.decide(&on(), &app(), true, &mut w, T);
    assert!(r.allowed() && r.skipping());
    // Its flushes, reselections and edits are dropped; boundaries and BackSpace are not.
    r.record(
        vec![
            piece("秘", "ひ", "hi", false, FlushTrigger::Judgment),
            LogEvent::EditEnter,
            LogEvent::Reselect { before: "密".into(), after: "蜜".into(), english: false },
            piece("蜜", "みつ", "mitsu", false, FlushTrigger::Enter),
            LogEvent::EditEnd { reading: String::new() },
        ],
        Cause::Focus,
        false,
        true,
        &mut w,
        T,
    );
    r.record(vec![LogEvent::Boundary(BoundaryCause::Enter), LogEvent::PassBackspace], Cause::Focus, false, false, &mut w, T);
    assert!(!r.skipping(), "the preedit was empty once");
    // Input typed after that is written.
    r.record(vec![piece("海", "うみ", "umi", false, FlushTrigger::Judgment)], Cause::Focus, false, true, &mut w, T);
    let after = std::fs::read(t.file()).unwrap();
    assert!(after.starts_with(&before));
    let added: Vec<Event> = String::from_utf8(after[before.len()..].to_vec())
        .unwrap()
        .lines()
        .map(|l| parse_line(l).unwrap().event)
        .collect();
    assert_eq!(
        added,
        vec![
            Event::Boundary { cause: Cause::Gate },
            Event::Boundary { cause: Cause::Enter },
            Event::Backspace,
            flush(Some("海"), Some("うみ"), Some("umi"), 1, false, Trigger::Judgment),
        ]
    );
    let text = String::from_utf8(after).unwrap();
    assert!(!text.contains("ひみつ") && !text.contains("himitsu") && !text.contains("mitsu"));
}

#[test]
fn e9_on_with_an_empty_preedit_writes_at_once() {
    let mut out: Vec<Record> = Vec::new();
    let mut r = Recorder::new(22);
    r.decide(&on(), &app(), false, &mut out, T);
    assert!(out.is_empty(), "the first decision writes no gate");
    r.decide(&on(), &ContextInfo { capabilities: fluentim_fcitx5::logging::CAP_SENSITIVE, ..app() }, false, &mut out, T);
    r.decide(&on(), &ContextInfo { capabilities: fluentim_fcitx5::logging::CAP_TERMINAL, ..app() }, false, &mut out, T);
    r.decide(&on(), &app(), false, &mut out, T);
    assert!(!r.skipping());
    r.record(vec![piece("海", "うみ", "umi", false, FlushTrigger::Judgment)], Cause::Focus, false, true, &mut out, T);
    assert_eq!(
        events(&out),
        vec![Event::Boundary { cause: Cause::Gate }, flush(Some("海"), Some("うみ"), Some("umi"), 1, false, Trigger::Judgment)]
    );
    // Staying on writes no second gate.
    r.decide(&on(), &app(), true, &mut out, T);
    assert_eq!(out.len(), 2);
}

#[test]
fn e9_a_preedit_emptied_without_a_boundary_ends_the_skip() {
    let mut out: Vec<Record> = Vec::new();
    let mut r = Recorder::new(23);
    r.decide(&on(), &password(), true, &mut out, T);
    r.decide(&on(), &app(), true, &mut out, T);
    assert!(r.skipping());
    // A judgment flushes the rest of the old preedit and leaves it empty.
    r.record(vec![piece("秘密", "ひみつ", "himitsu", false, FlushTrigger::Judgment)], Cause::Focus, false, false, &mut out, T);
    assert!(!r.skipping());
    r.record(vec![piece("海", "うみ", "umi", false, FlushTrigger::Judgment)], Cause::Focus, false, true, &mut out, T);
    assert_eq!(
        events(&out),
        vec![Event::Boundary { cause: Cause::Gate }, flush(Some("海"), Some("うみ"), Some("umi"), 1, false, Trigger::Judgment)]
    );
}

#[test]
fn n5_a_failing_writer_never_panics() {
    // A log directory that cannot be created (its parent is a file).
    let t = TempLog::new("fail");
    std::fs::create_dir_all(&t.0).unwrap();
    std::fs::write(t.0.join("fluentim"), b"").unwrap();
    let mut w = t.writer();
    let mut r = recording(31, &mut w);
    r.record(every_event(), Cause::Focus, false, false, &mut w, T);
    r.boundary(Cause::Focus, &mut w, T);
    assert_eq!(w.warnings().len(), 1, "one warning only");
    assert!(!w.warnings()[0].contains("今日は"));
}
