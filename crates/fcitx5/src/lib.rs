//! C ABI over the sekkai input machine, used by the fcitx5 addon (`cpp/`).
//!
//! One `SweetContext` per input context; its state is a
//! [`sekkai_input::InputMachine`] (sekkai M001 SC4). The frontend feeds key
//! events with X keysyms. After every call that changes the state the
//! frontend reads the snapshot (commit text, preedit) through the getters;
//! returned strings stay valid until the next call on the same context.
//!
//! Judgments run on one worker thread shared by every input context
//! ([`worker::JudgeWorker`] over one [`sekkai_rule::Engine`]). When a result
//! is ready, the notify callback is called on the worker thread; the frontend
//! then calls `sweet_apply_live` on its main thread, which applies it with
//! [`InputMachine::apply_judgment`] (a result for an older reading is dropped).
//!
//! The left context is the machine's own commit log; the document's
//! surrounding text is neither read nor rewritten. This crate writes no files
//! (sekkai M001 N4) and prints only the asset loading result to stderr.

use std::ffi::{CString, c_void};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use sekkai_input::{InputMachine, JudgeTicket};
use sekkai_rule::{Engine, EngineOptions, Response, RuleConfig};
use sweet_engine::{Dictionary, paths};

mod ffi;
mod keysym;
pub mod worker;

pub use ffi::*;
pub use keysym::{Input, translate};
use worker::JudgeWorker;

pub const MOD_SHIFT: u32 = 1;
pub const MOD_CTRL: u32 = 2;
pub const MOD_ALT: u32 = 4;

pub const RESULT_CONSUMED: u32 = 1;
/// The IME was switched on or off.
pub const RESULT_MODE_CHANGED: u32 = 2;

/// Preedit span attribute of the C ABI: every span is input (underlined, no
/// highlight; the state is shown by the characters, sekkai M001 SC4).
const SPAN_INPUT: u32 = 0;

const MODEL_DIR: &str = "zenz-v3.1-xsmall";

/// Where the system dictionary is looked up, first match wins.
fn dictionary_paths() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(p) = std::env::var("SEKKAI_DICT") {
        v.push(PathBuf::from(p));
    }
    if let Some(dir) = option_env!("SEKKAI_DATADIR") {
        v.push(PathBuf::from(dir).join("system.dict"));
    }
    if let Some(d) = paths::data_dir() {
        v.push(d.join("system.dict"));
    }
    let dirs = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    for d in dirs.split(':').filter(|d| !d.is_empty()) {
        v.push(PathBuf::from(d).join("sekkai").join("system.dict"));
    }
    v
}

/// Where the zenz model is looked up, first one that loads wins.
fn model_paths() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(p) = std::env::var("SEKKAI_ZENZ") {
        v.push(PathBuf::from(p));
    }
    if let Some(dir) = option_env!("SEKKAI_DATADIR") {
        v.push(PathBuf::from(dir).join(MODEL_DIR));
    }
    if let Some(d) = paths::data_dir() {
        v.push(d.join(MODEL_DIR));
    }
    v
}

/// Finds the assets and loads the engine. Prints one line about the result
/// (paths only, never typed text).
fn load_engine() -> Option<Engine> {
    let Some(dict) = dictionary_paths().into_iter().find(|p| Dictionary::open(p).is_ok()) else {
        eprintln!("sekkai: system.dict not found");
        return None;
    };
    let found = model_paths()
        .into_iter()
        .filter(|m| m.exists())
        .find_map(|m| Engine::load(&dict, &m, EngineOptions::default()).ok().map(|e| (m, e)));
    let Some((model, engine)) = found else {
        eprintln!("sekkai: zenz model not found");
        return None;
    };
    eprintln!("sekkai: zenz model loaded from {} (system.dict: {})", show(&model), show(&dict));
    Some(engine)
}

fn show(p: &Path) -> String {
    p.display().to_string()
}

/// The judgment worker shared by every input context in the process; `None`
/// when the assets are missing (keys then pass through).
pub fn worker() -> Option<&'static JudgeWorker> {
    static WORKER: OnceLock<Option<JudgeWorker>> = OnceLock::new();
    WORKER.get_or_init(|| load_engine().map(JudgeWorker::new)).as_ref()
}

type NotifyFn = extern "C" fn(*mut c_void);

struct Notify {
    f: NotifyFn,
    user: usize,
}

/// Shared with the worker: the latest judgment and how to wake the frontend.
#[derive(Default)]
struct LiveShared {
    result: Mutex<Option<(JudgeTicket, Response)>>,
    notify: Mutex<Option<Notify>>,
}

#[derive(Default)]
struct Snapshot {
    commit: CString,
    preedit: CString,
    caret: u32,
    spans: Vec<(u32, u32, u32)>,
    candidates: Vec<CString>,
    cursor: i32,
    page_start: u32,
    total: u32,
    kind: u32,
}

pub struct SweetContext {
    machine: InputMachine,
    open: bool,
    /// Generation of the last submitted ticket (no duplicate requests).
    requested: Option<u64>,
    live: Arc<LiveShared>,
    snap: Snapshot,
}

impl SweetContext {
    fn new() -> Self {
        Self {
            machine: InputMachine::new(RuleConfig::default()),
            open: true,
            requested: None,
            live: Arc::default(),
            snap: Snapshot::default(),
        }
    }

    fn process_key(&mut self, sym: u32, unicode: u32, mods: u32) -> u32 {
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
                return RESULT_CONSUMED | if changed { RESULT_MODE_CHANGED } else { 0 };
            }
            Input::Key(k) => k,
        };
        if worker().is_none() || !self.open {
            return 0;
        }
        let consumed = self.machine.handle(key);
        self.snapshot();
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
            *shared.result.lock().unwrap_or_else(|e| e.into_inner()) = Some((ticket, resp));
            shared.notify_ready();
        });
    }

    /// Main thread, after the notify callback: applies the latest judgment.
    fn apply_live(&mut self) -> bool {
        let r = self.live.result.lock().unwrap_or_else(|e| e.into_inner()).take();
        let Some((ticket, resp)) = r else {
            return false;
        };
        if !self.machine.apply_judgment(&ticket, &resp) {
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
    }

    fn reset(&mut self) {
        self.machine.reset();
        self.snapshot();
    }

    fn set_open(&mut self, open: bool) {
        if !open {
            self.machine.commit_all();
        }
        self.open = open;
        self.snapshot();
    }

    /// Captures the machine state for the getters (takes the commit text).
    fn snapshot(&mut self) {
        let cs = |s: &str| CString::new(s.replace('\0', "")).unwrap_or_default();
        let s = &mut self.snap;
        s.commit = cs(&self.machine.take_commit());
        let p = self.machine.preedit();
        s.preedit = cs(&p.text);
        s.caret = p.caret as u32;
        s.spans = p.spans.iter().map(|&(a, b, _)| (a as u32, b as u32, SPAN_INPUT)).collect();
        // No candidate list in M001 (sekkai M003).
        s.candidates.clear();
        s.cursor = -1;
        s.page_start = 0;
        s.total = 0;
        s.kind = 0;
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
