//! The per-context flow, for any frontend.
//!
//! One [`Session`] per input context; its state is a
//! [`fluentim_input::InputMachine`]. The frontend maps each key event to an
//! [`Input`] and calls [`Session::process_key`]. After every call that
//! changes the state ([`Session::take_dirty`]) the frontend reads the machine
//! ([`Session::machine_mut`]: the commit text, the preedit, the candidates).
//!
//! Judgments run on one worker thread shared by every session in the process
//! ([`worker()`]: a [`JudgeWorker`] over one [`fluentim_mitsume::ImeJudge`]).
//! When a result is ready, the session's [`Notifier`] is called on the worker
//! thread; the frontend then calls [`Session::apply_live`] on its main thread,
//! which applies it with [`InputMachine::apply_judgment`] (a result for an
//! older reading is dropped).
//!
//! The judge is the only converter (M008 T012): the embedded Mitsume engine
//! (fluentim-mitsume, statically linked with its ggml) with the bundle
//! `mitsume-v1-nano` ([`mitsume_dirs`]), opened once at
//! [`fluentim_mitsume::ime_threads`] threads without converting anything.
//! Only one Mitsume engine exists in the process, so two engines never judge
//! at the same time. Mitsume converts only through its public reading
//! conversion; no user lexicon is fed. The per-user paths come from
//! `fluentim-paths` (read-only).
//!
//! Local learning (issue #4, [`crate::learning`]): with `learn = on` (the
//! default), what the user commits where the input log's gate (with `learn` in
//! place of `log`) allows it goes to the worker ([`JudgeWorker::learn`]), which
//! keeps it in the engine's confirmed history and input history. The histories
//! are read once when the judge is built and saved by
//! `fluentim_log::LearnStore` on the worker thread after a quiet moment, under
//! the store's lock, merged with what other processes saved meanwhile
//! (`fluentim_mitsume::merge`). A frontend whose processes share the files
//! (Windows) also calls [`sync_learning`] when it gains or loses the focus.
//! Everything stays on this machine.
//!
//! Settings come from `config.txt` ([`crate::config`]). Each session compares
//! the file's mtime with the one it last read at the start of every key event
//! and reads it again when it differs (also on the first key): the machine
//! gets the new values through [`InputMachine::set_config`] (the preedit is
//! neither flushed nor cleared; the next judgment uses them). Every read
//! prints the values in effect on one line and each warning on its own line.
//! The words the user registered (`words.tsv` beside it, [`crate::config::words`])
//! are read the same way, once for the whole process.
//!
//! The input log: after every call that changes the state the session drains
//! the machine's events ([`InputMachine::take_log_events`]) and hands them to
//! its [`Recorder`], which records them only when
//! [`crate::logging::should_record`] allows it for the session's
//! [`FieldInfo`] (given by the frontend through [`Session::set_field`]) and
//! the log keys of `config.txt`. The log keys last read by any session apply
//! to every session; while `config.txt` has changed since that read, nothing
//! is recorded. A failed write never changes what the call returns.
//!
//! The left context is the machine's own commit log; the document's
//! surrounding text is neither read nor rewritten. This crate writes no file
//! itself: the input log and the learned histories go through `fluentim-log`.
//! It prints only the asset loading results and the settings (keys, values
//! and application names, never typed text) to stderr.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

use fluentim_input::{InputMachine, JudgeTicket, Key};
use fluentim_log::{Cause, LearnStore, Record, Writer};
use fluentim_paths as paths;
use fluentim_rule::Response;

use crate::config::words::parse_words;
use crate::config::{LogSettings, Pending, Settings, parse_config};
use crate::learning;
use crate::logging::{self, FieldInfo, Recorder, Sink};
use crate::worker::JudgeWorker;
use fluentim_rule::LearnedFiles;

/// The key was taken by the IME.
pub const RESULT_CONSUMED: u32 = 1;
/// The IME was switched on or off.
pub const RESULT_MODE_CHANGED: u32 = 2;

/// The frontend's view of a key event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// The application gets the key.
    Pass,
    /// The IME takes the key and does nothing (a key the table has no action
    /// for while the preedit is not empty: nothing flushes, nothing is lost).
    Swallow,
    /// Switch direct input off or on (`None` toggles).
    Toggle(Option<bool>),
    Key(Key),
}

/// Wakes the frontend when a judgment is ready. Called on the worker thread,
/// under a lock that [`Session::set_notifier`] also takes, so once that call
/// has replaced it the old notifier is never called again.
pub type Notifier = Box<dyn Fn() + Send + Sync>;

/// The Mitsume bundle's directory name under the data directories.
const MITSUME_DIR: &str = "mitsume-v1-nano";
/// The judge key of Mitsume in [`JudgeWorker::with_key`].
const MITSUME_KEY: &str = "mitsume";

/// Where the Mitsume bundle is looked up, in order: `FLUENTIM_MITSUME`, then
/// on Unix `FLUENTIM_DATADIR/mitsume-v1-nano` (set when the frontend is
/// built), the user's data directory and each `XDG_DATA_DIRS` entry's
/// `fluentim/mitsume-v1-nano`; on Windows only `mitsume-v1-nano` beside the
/// module (the text service DLL) this code is linked into, so a text service
/// loaded into every application opens the bundle that was installed with it.
pub fn mitsume_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(p) = std::env::var("FLUENTIM_MITSUME") {
        v.push(PathBuf::from(p));
    }
    #[cfg(not(windows))]
    {
        if let Some(dir) = option_env!("FLUENTIM_DATADIR") {
            v.push(PathBuf::from(dir).join(MITSUME_DIR));
        }
        if let Some(d) = paths::data_dir() {
            v.push(d.join(MITSUME_DIR));
        }
        let dirs = std::env::var_os("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        for d in std::env::split_paths(&dirs).filter(|d| !d.as_os_str().is_empty()) {
            v.push(d.join("fluentim").join(MITSUME_DIR));
        }
    }
    #[cfg(windows)]
    if let Some(d) = paths::module_dir() {
        v.push(d.join(MITSUME_DIR));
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

/// The English finder over the bundle's `english.dat`
/// ([`fluentim_mitsume::keys::KeysFinder`]), opened with the judge from the
/// same bundle; `None` when it does not open (the input machines then use
/// their built-in rule only).
static FINDER: OnceLock<Option<Arc<dyn fluentim_input::EnglishFinder>>> = OnceLock::new();

/// The English finder, once [`worker`] has opened (never blocks).
fn english_finder() -> Option<Arc<dyn fluentim_input::EnglishFinder>> {
    FINDER.get().cloned().flatten()
}

/// Opens the English finder of the bundle in `dir` and prints one line
/// about the result (paths only).
fn load_finder(dir: &Path) {
    let finder = match fluentim_mitsume::keys::KeysFinder::open(dir) {
        Ok(f) => Some(Arc::new(f) as Arc<dyn fluentim_input::EnglishFinder>),
        Err(e) => {
            eprintln!("fluentim: English finder not opened: {e:#}");
            None
        }
    };
    let _ = FINDER.set(finder);
}

/// Opens Mitsume from the first bundle directory that exists and opens, and
/// the English finder from the same directory.
/// Prints one line about the result (paths only).
fn load_mitsume() -> Option<fluentim_mitsume::ImeJudge> {
    let loaded = mitsume_dirs()
        .into_iter()
        .filter(|d| d.is_dir())
        .find_map(|d| mitsume_judge(&d).map(|j| (d, j)));
    match loaded {
        Some((dir, (mut judge, threads, english))) => {
            eprintln!(
                "fluentim: {MITSUME_DIR} loaded from {} (threads: {threads}; english.dat: {})",
                dir.display(),
                if english { "yes" } else { "no" }
            );
            if learning_allowed() {
                load_learned(&mut judge);
            }
            load_finder(&dir);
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

/// `words.tsv` as last given to the worker, for the whole process: its mtime
/// (inner `None`: no file; outer: not read yet).
static WORDS_STAMP: Mutex<Option<Option<SystemTime>>> = Mutex::new(None);

/// Gives the worker the words of `words.tsv` when its mtime differs from the
/// last read. A file that cannot be read now keeps the words in use and is
/// tried again when it changes. Prints counts and line numbers, never a word.
fn reload_words(worker: &JudgeWorker) {
    let path = paths::words_file();
    let stamp = paths::modified(path.clone());
    let mut last = WORDS_STAMP.lock().unwrap_or_else(|e| e.into_inner());
    let first = last.is_none();
    if *last == Some(stamp) {
        return;
    }
    *last = Some(stamp);
    let (words, warnings) = match path.map(std::fs::read) {
        Some(Ok(bytes)) => parse_words(&String::from_utf8_lossy(&bytes)),
        Some(Err(e)) if e.kind() != std::io::ErrorKind::NotFound => {
            eprintln!("fluentim: words.tsv を読めません: {}", e.kind());
            return;
        }
        // No file at the start is the usual case: nothing to say.
        _ if first => return,
        _ => Default::default(),
    };
    for w in &warnings {
        eprintln!("fluentim: {w}");
    }
    eprintln!("fluentim: 単語登録: {} 語", words.len());
    worker.set_user_words(words);
}

/// The learned histories' files (on the worker thread): read at any time,
/// written under the store's lock. Several processes may share them
/// (Windows).
struct SharedFiles {
    store: LearnStore,
    held: Option<fluentim_log::LearnLock>,
}

impl LearnedFiles for SharedFiles {
    fn read(&mut self, name: &str) -> Option<String> {
        self.store.read(name)
    }
    fn lock(&mut self) -> bool {
        // A failure warns once (the store) and leaves what was learned in
        // memory for the next try.
        if self.held.is_none() {
            self.held = self.store.lock().ok();
        }
        self.held.is_some()
    }
    fn write(&mut self, name: &'static str, text: &str) -> bool {
        self.held.is_some() && self.store.save(name, text).is_ok()
    }
}

impl crate::worker::LearnStore for SharedFiles {
    fn release(&mut self) {
        self.held = None;
    }
}

/// Whether local learning may run in this process at all (see
/// [`forbid_learning`]).
static LEARNING_ALLOWED: AtomicBool = AtomicBool::new(true);

/// Turns local learning off for the whole process, whatever `config.txt`
/// says: the saved histories are neither read nor written and nothing is
/// learned. Call it before the first [`worker`] call. The Windows text
/// service does so in an AppContainer process.
pub fn forbid_learning() {
    LEARNING_ALLOWED.store(false, Ordering::SeqCst);
}

fn learning_allowed() -> bool {
    LEARNING_ALLOWED.load(Ordering::SeqCst)
}

/// Asks the worker (when open) to read what other processes saved and save
/// what was learned here, now, on its thread. Never blocks; nothing happens
/// while learning is forbidden ([`forbid_learning`]).
pub fn sync_learning() {
    if learning_allowed()
        && let Some(Some(w)) = worker_state()
    {
        w.sync();
    }
}

static WORKER: OnceLock<Option<JudgeWorker>> = OnceLock::new();

/// The judgment worker shared by every session in the process, with the
/// Mitsume judge; `None` when the bundle is missing (keys then pass through).
/// The first call opens the engine and blocks until it is open.
pub fn worker() -> Option<&'static JudgeWorker> {
    WORKER
        .get_or_init(|| {
            load_mitsume().map(|j| {
                let w = JudgeWorker::with_key(MITSUME_KEY, j);
                if learning_allowed() {
                    w.set_store(SharedFiles { store: LearnStore::at_default(), held: None });
                } else {
                    w.set_learning(false);
                }
                w
            })
        })
        .as_ref()
}

/// Whether [`worker`] has finished opening: `Some(w)` once it has (with
/// `None` inside when the bundle is missing), `None` while it has not.
/// Never blocks.
pub fn worker_state() -> Option<Option<&'static JudgeWorker>> {
    WORKER.get().map(Option::as_ref)
}

/// Opens the worker on a new thread (nothing happens when it is open or
/// opening). A frontend that must not block its thread calls this and passes
/// keys on until [`worker_state`] says the worker is open.
pub fn preload() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if WORKER.get().is_some() || STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = std::thread::Builder::new().name("fluentim-open".into()).spawn(|| {
        let _ = std::panic::catch_unwind(worker);
    });
}

/// Shared with the worker: the latest judgment (with the epoch of the judge
/// that made it) and how to wake the frontend.
#[derive(Default)]
struct LiveShared {
    result: Mutex<Option<(JudgeTicket, Response, u64)>>,
    notify: Mutex<Option<Notifier>>,
}

impl LiveShared {
    fn notify_ready(&self) {
        // Keep the notifier alive while a replacement waits on the lock.
        let n = self.notify.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = n.as_ref() {
            n();
        }
    }
}

/// The input log state shared by every session in the process.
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

/// The state of one input context.
pub struct Session {
    machine: InputMachine,
    open: bool,
    /// The machine changed since the frontend last looked
    /// ([`Session::take_dirty`]).
    dirty: bool,
    /// Generation of the last submitted ticket (no duplicate requests).
    requested: Option<u64>,
    live: Arc<LiveShared>,
    /// mtime of `config.txt` when it was last read (inner `None`: no file);
    /// `None` before the first read.
    config_stamp: Option<Option<SystemTime>>,
    /// What the frontend told about the field.
    info: FieldInfo,
    /// The input log of this session.
    recorder: Recorder,
    /// The learning gate of this session (the log's, with `learn`).
    learner: Recorder,
    /// Which commits of this session are learned.
    tracker: learning::Tracker,
    /// `pending` of the last read of `config.txt`.
    pending: Pending,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Self {
            machine: InputMachine::with_config(Settings::default().input),
            open: true,
            dirty: false,
            requested: None,
            live: Arc::default(),
            config_stamp: None,
            info: FieldInfo::default(),
            recorder: Recorder::new(logging::next_ctx()),
            learner: Recorder::new(0),
            tracker: learning::Tracker::default(),
            pending: Pending::default(),
        }
    }

    /// How the Windows version shows pending parts (`pending` of `config.txt`).
    pub fn pending(&self) -> Pending {
        self.pending
    }

    /// The input machine (what to show).
    pub fn machine(&self) -> &InputMachine {
        &self.machine
    }

    /// The input machine, to take the commit text.
    pub fn machine_mut(&mut self) -> &mut InputMachine {
        &mut self.machine
    }

    /// Whether direct input is off (`false`) or the IME converts (`true`).
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether the machine changed since the last call (the frontend then
    /// reads the commit text, the preedit and the candidates again).
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// Replaces how the frontend is woken when a judgment is ready (`None`:
    /// never). Waits for a notifier running on the worker thread.
    pub fn set_notifier(&self, n: Option<Notifier>) {
        *self.live.notify.lock().unwrap_or_else(|e| e.into_inner()) = n;
    }

    /// What the frontend knows about the field: whether this session is
    /// recorded and learned is decided again.
    pub fn set_field(&mut self, info: FieldInfo) {
        self.info = info;
        let active = self.machine.is_active();
        self.refresh_gate(active);
    }

    /// Decides again whether this session is recorded, under the log keys last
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
            // Another session may have read new log keys meanwhile; a session
            // coming back on here drops what its preedit held (conservative).
            self.refresh_gate(true);
            if events.is_empty() {
                return;
            }
            let active = self.machine.is_active();
            let learned = self.learner.pass(events.clone(), active);
            self.recorder.record(events, commit_all, english, active, &mut ProcessSink::new(), logging::now_ms());
            let commits = self.tracker.commits(&learned);
            if learning_allowed()
                && let Some(w) = worker()
            {
                w.learn(commits);
            }
        });
    }

    /// Focus out (`cause = Focus`) or a click (`Click`): with a preedit it is
    /// committed as before; without one the machine is not called and only the
    /// boundary is recorded. Returns whether anything changed.
    pub fn boundary(&mut self, cause: Cause) -> bool {
        if self.machine.is_active() {
            self.machine.commit_all();
            self.dirty = true;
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
        self.pending = settings.pending;
        // From this key on, the new log keys decide (every session).
        {
            let mut g = log_shared();
            g.learn = Some(settings.learn_gate());
            g.settings = Some(settings.log);
            g.stamp = Some(stamp);
        }
        if let Some(w) = worker() {
            w.set_learning(settings.learn && learning_allowed());
        }
        let active = self.machine.is_active();
        self.refresh_gate(active);
    }

    /// A key press. `translate` maps it to an [`Input`], given whether the
    /// preedit is not empty (after `config.txt` was read again). Returns
    /// [`RESULT_CONSUMED`] and [`RESULT_MODE_CHANGED`] bits.
    pub fn process_key(&mut self, translate: impl FnOnce(bool) -> Input) -> u32 {
        self.reload_config();
        if let Some(w) = worker() {
            reload_words(w);
        }
        let key = match translate(self.machine.is_active()) {
            Input::Pass => return 0,
            Input::Swallow => return RESULT_CONSUMED,
            Input::Toggle(t) => {
                let new = t.unwrap_or(!self.open);
                if !new {
                    self.machine.commit_all();
                }
                let changed = new != self.open;
                self.open = new;
                self.dirty = true;
                self.log_after(Cause::ImeOff);
                return RESULT_CONSUMED | if changed { RESULT_MODE_CHANGED } else { 0 };
            }
            Input::Key(k) => k,
        };
        if worker().is_none() || !self.open {
            return 0;
        }
        if !self.machine.has_english_finder()
            && let Some(f) = english_finder()
        {
            self.machine.set_english_finder(Some(f));
        }
        let consumed = self.machine.handle(key);
        self.dirty = true;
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

    /// Main thread, after the notifier: applies the latest judgment. Returns
    /// whether the machine changed.
    pub fn apply_live(&mut self) -> bool {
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
        self.dirty = true;
        // A flush changes the reading, which needs a new judgment.
        self.request_judgment();
        true
    }

    /// Commits the whole preedit (focus moved away).
    pub fn commit_all(&mut self) {
        self.machine.commit_all();
        self.dirty = true;
        self.log_after(Cause::Focus);
    }

    /// Drops the preedit (a click).
    pub fn reset(&mut self) {
        self.machine.reset();
        self.dirty = true;
        self.log_after(Cause::Click);
    }

    /// Switches direct input off (`false`, committing the preedit) or on.
    pub fn set_open(&mut self, open: bool) {
        if !open {
            self.machine.commit_all();
        }
        self.open = open;
        self.dirty = true;
        self.log_after(Cause::ImeOff);
    }

    /// A candidate was clicked: it becomes the selected one (nothing flushes).
    /// Returns whether the machine changed.
    pub fn select_candidate(&mut self, index: usize) -> bool {
        let changed = self.machine.select_candidate(index);
        self.log_after(Cause::Focus);
        if !changed {
            return false;
        }
        self.dirty = true;
        true
    }
}
