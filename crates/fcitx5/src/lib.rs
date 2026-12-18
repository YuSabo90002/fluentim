//! C ABI over the fluentim input machine, used by the fcitx5 addon (`cpp/`).
//!
//! One `FluentimContext` per input context; its state is a
//! [`fluentim_input::InputMachine`]. The frontend feeds key
//! events with X keysyms. After every call that changes the state the
//! frontend reads the snapshot (commit text, preedit) through the getters;
//! returned strings stay valid until the next call on the same context.
//!
//! Judgments run on one worker thread shared by every input context
//! ([`worker::JudgeWorker`] over one [`fluentim_mitsume::ImeJudge`]). When a result
//! is ready, the notify callback is called on the worker thread; the frontend
//! then calls `fluentim_apply_live` on its main thread, which applies it with
//! [`InputMachine::apply_judgment`] (a result for an older reading is dropped).
//!
//! The judge is the only converter (M008 T012): the embedded Mitsume engine
//! (fluentim-mitsume, statically linked with its ggml) with the bundle
//! `mitsume-v1-nano` ([`mitsume_paths`]), opened once at
//! [`fluentim_mitsume::ime_threads`] threads without converting anything.
//! Only one Mitsume engine exists in the process, so two engines never judge
//! at the same time. Mitsume converts only through its public reading
//! conversion; no user lexicon is fed. The per-user paths come from
//! `fluentim-paths` (read-only); the earlier dictionary converter and the zenz
//! models are gone.
//!
//! Local learning (issue #4, [`learning`]): with `learn = on` (the default),
//! what the user commits where the input log's gate (with `learn` in place of
//! `log`) allows it goes to the worker ([`JudgeWorker::learn`]), which keeps it
//! in the engine's confirmed history and input history. The histories are read
//! once when the judge is built and saved by `fluentim_log::LearnStore`
//! (`…/fluentim/learn/`, 0700/0600) on the worker thread after a quiet moment.
//! Everything stays on this machine.
//!
//! Settings come from `config.txt` ([`config`]). Each context compares the
//! file's mtime with the one it last read at the start of every key event
//! and reads it again when it differs (also on the first key): the machine
//! gets the new values through [`InputMachine::set_config`] (the preedit is
//! neither flushed nor cleared; the next judgment uses them). Every read
//! prints the values in effect on one line and each warning on its own line.
//!
//! The input log: after every call that changes the state the
//! context drains the machine's events ([`InputMachine::take_log_events`]) and
//! hands them to its [`logging::Recorder`], which records them only when
//! [`logging::should_record`] allows it for the context's application, frontend
//! and capability flags (given by the frontend through `fluentim_context_set_info`)
//! and the log keys of `config.txt`. The log keys last read by any context apply
//! to every context; while `config.txt` has changed since that read, nothing is
//! recorded. A failed write never changes what the call returns.
//!
//! The left context is the machine's own commit log; the document's
//! surrounding text is neither read nor rewritten. This crate writes no file
//! itself: the input log and the learned histories go through `fluentim-log`.
//! It prints only the asset loading results and the settings (keys,
//! values and application names, never typed text) to stderr.

use std::ffi::{CString, c_void};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

use fluentim_input::{InputMachine, JudgeTicket, SpanKind};
use fluentim_log::{Cause, LearnStore, Record, Writer};
use fluentim_rule::Response;
use fluentim_paths as paths;

pub mod config;
mod ffi;
mod keysym;
pub mod learning;
pub mod logging;
pub mod worker;

pub use config::{
    Converter, DEFAULT_JUDGMENT, LogSettings, MARGINAL_RHO, MITSUME_STRONG_NATS, MITSUME_THRESHOLD_NATS, PREVIOUS_STRONG_NATS, PREVIOUS_THRESHOLD_NATS, Settings,
    converter_thresholds, parse_config,
};
use logging::{ContextInfo, Recorder, Sink};
pub use ffi::*;
pub use keysym::{Input, translate};
use worker::JudgeWorker;

pub const MOD_SHIFT: u32 = 1;
pub const MOD_CTRL: u32 = 2;
pub const MOD_ALT: u32 = 4;

pub const RESULT_CONSUMED: u32 = 1;
/// The IME was switched on or off.
pub const RESULT_MODE_CHANGED: u32 = 2;

/// Preedit span attributes of the C ABI. Every span is underlined; the state
/// is shown by the characters, never by marks. The target
/// of candidate mode is also highlighted.
const SPAN_INPUT: u32 = 0;
const SPAN_FOCUSED: u32 = 2;

/// The Mitsume bundle's directory name under the data directories.
const MITSUME_DIR: &str = "mitsume-v1-nano";
/// The judge key of Mitsume in [`JudgeWorker::with_key`].
const MITSUME_KEY: &str = "mitsume";

/// Where the Mitsume bundle is looked up, in order: `FLUENTIM_MITSUME`,
/// `FLUENTIM_DATADIR/mitsume-v1-nano`, the user's data directory and each
/// `XDG_DATA_DIRS` entry's `fluentim/mitsume-v1-nano`.
fn mitsume_paths() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(p) = std::env::var("FLUENTIM_MITSUME") {
        v.push(PathBuf::from(p));
    }
    if let Some(dir) = option_env!("FLUENTIM_DATADIR") {
        v.push(PathBuf::from(dir).join(MITSUME_DIR));
    }
    if let Some(d) = paths::data_dir() {
        v.push(d.join(MITSUME_DIR));
    }
    let dirs = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    for d in dirs.split(':').filter(|d| !d.is_empty()) {
        v.push(PathBuf::from(d).join("fluentim").join(MITSUME_DIR));
    }
    v
}

/// Builds the Mitsume judge ([`fluentim_mitsume::ImeJudge`]: edit-mode fixed
/// spans, English spellings as their own segments, the length bound) from the
/// bundle in `dir`, opened at [`fluentim_mitsume::ime_threads`] threads.
/// Opens only: no conversion. Also returns the thread count and whether
/// `english.dat` was loaded (the judge never uses it); `None` when the bundle
/// does not open.
fn mitsume_judge(dir: &Path) -> Option<(fluentim_mitsume::ImeJudge, usize, bool)> {
    let threads = fluentim_mitsume::ime_threads();
    let judge = fluentim_mitsume::ImeJudge::open(dir, threads).ok()?;
    let english = judge.has_english();
    Some((judge, threads, english))
}

/// Opens Mitsume from the first bundle directory that exists and opens.
/// Prints one line about the result (paths only).
fn load_mitsume() -> Option<fluentim_mitsume::ImeJudge> {
    let loaded = mitsume_paths()
        .into_iter()
        .filter(|d| d.is_dir())
        .find_map(|d| mitsume_judge(&d).map(|j| (d, j)));
    match loaded {
        Some((dir, (mut judge, threads, english))) => {
            eprintln!(
                "fluentim: {MITSUME_DIR} loaded from {} (threads: {threads}; english.dat: {})",
                show(&dir),
                if english { "yes" } else { "no" }
            );
            load_learned(&mut judge);
            Some(judge)
        }
        None => {
            eprintln!("fluentim: {MITSUME_DIR} not found");
            None
        }
    }
}

/// Reads the saved histories of local learning into `judge` and prints one
/// line with their sizes (counts only, never typed text).
fn load_learned(judge: &mut fluentim_mitsume::ImeJudge) {
    use fluentim_mitsume::learn::{HISTORY_FILE, INPUT_HISTORY_FILE};
    let store = LearnStore::at_default();
    let history = store.read(HISTORY_FILE);
    let input = store.read(INPUT_HISTORY_FILE);
    for w in judge.load_learned(history.as_deref(), input.as_deref()) {
        eprintln!("fluentim: 学習: {w}");
    }
    let (h, i) = judge.learned_sizes();
    eprintln!("fluentim: 学習: 確定の履歴 {h} 件、入力履歴 {i} 件");
}

/// Saves what the judge learned (on the worker thread).
fn learned_saver() -> impl FnMut(fluentim_rule::Learned) + Send + 'static {
    let mut store = LearnStore::at_default();
    move |files| {
        for (name, text) in files {
            // A failure is dropped (the store warns once); input goes on.
            let _ = store.save(name, &text);
        }
    }
}

fn show(p: &Path) -> String {
    p.display().to_string()
}

/// The judgment worker shared by every input context in the process, with
/// the Mitsume judge; `None` when the bundle is missing (keys then pass
/// through).
pub fn worker() -> Option<&'static JudgeWorker> {
    static WORKER: OnceLock<Option<JudgeWorker>> = OnceLock::new();
    WORKER
        .get_or_init(|| {
            load_mitsume().map(|j| {
                let w = JudgeWorker::with_key(MITSUME_KEY, j);
                w.set_saver(learned_saver());
                w
            })
        })
        .as_ref()
}

type NotifyFn = extern "C" fn(*mut c_void);

struct Notify {
    f: NotifyFn,
    user: usize,
}

/// Shared with the worker: the latest judgment (with the epoch of the judge
/// that made it) and how to wake the frontend.
#[derive(Default)]
struct LiveShared {
    result: Mutex<Option<(JudgeTicket, Response, u64)>>,
    notify: Mutex<Option<Notify>>,
}

#[derive(Default)]
struct Snapshot {
    commit: CString,
    preedit: CString,
    caret: u32,
    spans: Vec<(u32, u32, u32)>,
    /// Every candidate of candidate mode (empty otherwise).
    candidates: Vec<CString>,
    /// The selected candidate (absolute), -1 without candidates.
    cursor: i32,
    /// Reading of the selected candidate's range, for `setAuxDown`.
    aux: CString,
}

pub struct FluentimContext {
    machine: InputMachine,
    open: bool,
    /// Generation of the last submitted ticket (no duplicate requests).
    requested: Option<u64>,
    live: Arc<LiveShared>,
    snap: Snapshot,
    /// mtime of `config.txt` when it was last read (inner `None`: no file);
    /// `None` before the first read.
    config_stamp: Option<Option<SystemTime>>,
    /// The application, frontend and capability flags from the frontend.
    info: ContextInfo,
    /// The input log of this context.
    recorder: Recorder,
    /// The learning gate of this context (the log's, with `learn`).
    learner: Recorder,
    /// Which commits of this context are learned.
    tracker: learning::Tracker,
}

/// The input log state shared by every context in the process.
#[derive(Default)]
struct LogShared {
    /// The log keys last read from `config.txt`; `None` before the first read.
    settings: Option<LogSettings>,
    /// The learning gate from that read ([`Settings::learn_gate`]).
    learn: Option<LogSettings>,
    /// mtime of `config.txt` at that read.
    stamp: Option<Option<SystemTime>>,
    /// The process's writer, created on the first record.
    writer: Option<Writer>,
}

fn log_shared() -> std::sync::MutexGuard<'static, LogShared> {
    static SHARED: OnceLock<Mutex<LogShared>> = OnceLock::new();
    SHARED.get_or_init(Mutex::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// The product's sink: the process's writer, only while `config.txt` is the one
/// last read (its mtime unchanged). Checked once per batch.
struct ProcessSink {
    fresh: Option<bool>,
}

impl ProcessSink {
    fn new() -> Self {
        ProcessSink { fresh: None }
    }
}

impl Sink for ProcessSink {
    fn put(&mut self, rec: Record) {
        let mut g = log_shared();
        let fresh = *self
            .fresh
            .get_or_insert_with(|| g.stamp == Some(paths::modified(paths::config_file())));
        if !fresh || !g.settings.as_ref().is_some_and(|s| s.log) {
            return;
        }
        // A failure is dropped (fluentim-log warns once); input goes on (N5).
        let _ = g.writer.get_or_insert_with(Writer::at_default).append(&rec);
    }
}

/// Runs a log step; a panic in it never reaches the input path (N5).
fn quietly(f: impl FnOnce()) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
}

/// Reads `config.txt`: the settings and the warnings. A missing file gives the
/// defaults; one that cannot be read gives the defaults and one warning.
fn read_settings(path: Option<&Path>) -> (Settings, Vec<String>) {
    let Some(path) = path else {
        return (Settings::default(), Vec::new());
    };
    match std::fs::read(path) {
        Ok(bytes) => parse_config(&String::from_utf8_lossy(&bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Settings::default(), Vec::new()),
        Err(e) => (Settings::default(), vec![format!("config.txt を読めないので既定値で動きます: {}", e.kind())]),
    }
}

impl FluentimContext {
    fn new() -> Self {
        Self {
            machine: InputMachine::with_config(Settings::default().input),
            open: true,
            requested: None,
            live: Arc::default(),
            snap: Snapshot::default(),
            config_stamp: None,
            info: ContextInfo::default(),
            recorder: Recorder::new(logging::next_ctx()),
            learner: Recorder::new(0),
            tracker: learning::Tracker::default(),
        }
    }

    /// The frontend's application name, frontend name and capability flags:
    /// whether this context is recorded is decided again.
    fn set_info(&mut self, info: ContextInfo) {
        self.info = info;
        let active = self.machine.is_active();
        self.refresh_gate(active);
    }

    /// Decides again whether this context is recorded, under the log keys last
    /// read in the process (nothing before the first read).
    fn refresh_gate(&mut self, preedit_active: bool) {
        quietly(|| {
            let (settings, learn) = {
                let g = log_shared();
                (g.settings.clone(), g.learn.clone())
            };
            let Some(s) = settings else { return };
            self.recorder.decide(&s, &self.info, preedit_active, &mut ProcessSink::new(), logging::now_ms());
            if let Some(l) = learn {
                // The learning recorder writes nothing anywhere.
                self.learner.decide(&l, &self.info, preedit_active, &mut Vec::new(), 0);
            }
        });
    }

    /// Drains the machine's events and records them; `commit_all` names what a
    /// `commit_all` in them stood for. Always drains, recorded or not.
    fn log_after(&mut self, commit_all: Cause) {
        let events = self.machine.take_log_events();
        quietly(|| {
            let english = log_shared().settings.as_ref().is_some_and(|s| s.english);
            // Another context may have read new log keys meanwhile; a context
            // coming back on here drops what its preedit held (conservative).
            self.refresh_gate(true);
            if events.is_empty() {
                return;
            }
            let active = self.machine.is_active();
            let learned = self.learner.pass(events.clone(), active);
            self.recorder.record(events, commit_all, english, active, &mut ProcessSink::new(), logging::now_ms());
            let commits = self.tracker.commits(&learned);
            if let Some(w) = worker() {
                w.learn(commits);
            }
        });
    }

    /// Focus out (`cause = Focus`) or a click (`Click`): with a preedit it is
    /// committed as before; without one the machine is not called and only the
    /// boundary is recorded. Returns whether anything changed.
    fn boundary(&mut self, cause: Cause) -> bool {
        if self.machine.is_active() {
            self.machine.commit_all();
            self.snapshot();
            self.log_after(cause);
            true
        } else {
            quietly(|| {
                self.refresh_gate(false);
                self.recorder.boundary(cause, &mut ProcessSink::new(), logging::now_ms());
                self.tracker.boundary();
            });
            false
        }
    }

    /// Reads `config.txt` again when its mtime differs from the last read
    /// (or on the first call).
    fn reload_config(&mut self) {
        let path = paths::config_file();
        let stamp = paths::modified(path.clone());
        if self.config_stamp == Some(stamp) {
            return;
        }
        self.config_stamp = Some(stamp);
        let (settings, warnings) = read_settings(path.as_deref());
        for w in &warnings {
            eprintln!("fluentim: {w}");
        }
        eprintln!("fluentim: config: {}", settings.summary());
        // Nothing flushes; the next judgment uses the values.
        self.machine.set_config(settings.input);
        // From this key on, the new log keys decide (every context).
        {
            let mut g = log_shared();
            g.learn = Some(settings.learn_gate());
            g.settings = Some(settings.log);
            g.stamp = Some(stamp);
        }
        if let Some(w) = worker() {
            w.set_learning(settings.learn);
        }
        let active = self.machine.is_active();
        self.refresh_gate(active);
    }

    fn process_key(&mut self, sym: u32, unicode: u32, mods: u32) -> u32 {
        self.reload_config();
        // The commit text of an earlier call was already shown.
        self.snap.commit = CString::default();
        let key = match translate(sym, unicode, mods, self.machine.is_active()) {
            Input::Pass => return 0,
            Input::Swallow => return RESULT_CONSUMED,
            Input::Toggle(t) => {
                let new = t.unwrap_or(!self.open);
                if !new {
                    self.machine.commit_all();
                }
                let changed = new != self.open;
                self.open = new;
                self.snapshot();
                self.log_after(Cause::ImeOff);
                return RESULT_CONSUMED | if changed { RESULT_MODE_CHANGED } else { 0 };
            }
            Input::Key(k) => k,
        };
        if worker().is_none() || !self.open {
            return 0;
        }
        let consumed = self.machine.handle(key);
        self.snapshot();
        self.log_after(Cause::Focus);
        self.request_judgment();
        if consumed { RESULT_CONSUMED } else { 0 }
    }

    /// Hands the current reading to the worker unless it is already judged or
    /// requested.
    fn request_judgment(&mut self) {
        let Some(ticket) = self.machine.judge_ticket() else {
            return;
        };
        if self.requested == Some(ticket.generation) {
            return;
        }
        let Some(w) = worker() else { return };
        self.requested = Some(ticket.generation);
        let shared = Arc::downgrade(&self.live);
        w.submit(ticket, move |ticket, resp| {
            let Some(shared) = shared.upgrade() else {
                return;
            };
            // On the worker thread: the epoch of the judge that just ran.
            let epoch = w.epoch();
            *shared.result.lock().unwrap_or_else(|e| e.into_inner()) = Some((ticket, resp, epoch));
            shared.notify_ready();
        });
    }

    /// Main thread, after the notify callback: applies the latest judgment.
    fn apply_live(&mut self) -> bool {
        let r = self.live.result.lock().unwrap_or_else(|e| e.into_inner()).take();
        let Some((ticket, resp, epoch)) = r else {
            return false;
        };
        if worker().is_some_and(|w| w.epoch() != epoch) {
            // Judged by the model used before a switch: judge it again.
            self.requested = None;
            self.request_judgment();
            return false;
        }
        let applied = self.machine.apply_judgment(&ticket, &resp);
        self.log_after(Cause::Focus);
        if !applied {
            return false;
        }
        self.snapshot();
        // A flush changes the reading, which needs a new judgment.
        self.request_judgment();
        true
    }

    fn commit_all(&mut self) {
        self.machine.commit_all();
        self.snapshot();
        self.log_after(Cause::Focus);
    }

    fn reset(&mut self) {
        self.machine.reset();
        self.snapshot();
        self.log_after(Cause::Click);
    }

    fn set_open(&mut self, open: bool) {
        if !open {
            self.machine.commit_all();
        }
        self.open = open;
        self.snapshot();
        self.log_after(Cause::ImeOff);
    }

    /// Captures the machine state for the getters (takes the commit text).
    fn snapshot(&mut self) {
        let cs = |s: &str| CString::new(s.replace('\0', "")).unwrap_or_default();
        let s = &mut self.snap;
        s.commit = cs(&self.machine.take_commit());
        let p = self.machine.preedit();
        s.preedit = cs(&p.text);
        s.caret = p.caret as u32;
        s.spans = p
            .spans
            .iter()
            .map(|&(a, b, kind)| {
                let attr = if kind == SpanKind::Selected { SPAN_FOCUSED } else { SPAN_INPUT };
                (a as u32, b as u32, attr)
            })
            .collect();
        // The candidate window shows the candidates and the
        // selected candidate's range.
        match self.machine.candidates() {
            Some(c) => {
                s.candidates = c.items.iter().map(|i| cs(i)).collect();
                s.cursor = i32::try_from(c.cursor).unwrap_or(-1);
                s.aux = cs(&c.range);
            }
            None => {
                s.candidates.clear();
                s.cursor = -1;
                s.aux = CString::default();
            }
        }
    }

    /// A candidate was clicked: it becomes the selected one (nothing flushes).
    fn select_candidate(&mut self, index: usize) -> bool {
        let changed = self.machine.select_candidate(index);
        self.log_after(Cause::Focus);
        if !changed {
            return false;
        }
        self.snapshot();
        true
    }
}

impl LiveShared {
    fn notify_ready(&self) {
        // Keep the callback alive while context destruction waits on the lock.
        let n = self.notify.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = n.as_ref() {
            (n.f)(n.user as *mut c_void);
        }
    }
}
