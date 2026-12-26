//! C ABI over the fluentim input machine, used by the fcitx5 addon (`cpp/`).
//!
//! One `FluentimContext` per input context: a [`fluentim_core::Session`] (the
//! frontend-neutral flow: the input machine, `config.txt`, the judgment
//! worker, the input log and local learning) plus what the C ABI shows. This
//! crate keeps only what belongs to fcitx5: the X keysym table ([`translate`]),
//! the C entry points, and the mapping of fcitx5's capability flags to the
//! neutral field information ([`logging::ContextInfo`]). The core's modules
//! are re-exported under their former paths ([`config`], [`worker`],
//! [`learning`], [`logging`]).
//!
//! The frontend feeds key events with X keysyms. After every call that
//! changes the state the frontend reads the snapshot (commit text, preedit)
//! through the getters; returned strings stay valid until the next call on the
//! same context. When a judgment is ready, the notify callback is called on
//! the worker thread; the frontend then calls `fluentim_apply_live` on its
//! main thread.
//!
//! This crate writes no file itself and prints nothing itself; see
//! [`fluentim_core::session`] for what the core prints and writes.

use std::ffi::{CString, c_void};

use fluentim_core::Session;
use fluentim_input::SpanKind;

pub use fluentim_core::{config, learning, worker};
mod ffi;
mod keysym;
pub mod logging;

pub use config::{
    Converter, DEFAULT_JUDGMENT, LogSettings, MARGINAL_RHO, MITSUME_STRONG_NATS, MITSUME_THRESHOLD_NATS, PREVIOUS_STRONG_NATS, PREVIOUS_THRESHOLD_NATS, Settings,
    converter_thresholds, parse_config,
};
pub use ffi::*;
pub use fluentim_core::{RESULT_CONSUMED, RESULT_MODE_CHANGED};
pub use keysym::{Input, translate};

pub const MOD_SHIFT: u32 = 1;
pub const MOD_CTRL: u32 = 2;
pub const MOD_ALT: u32 = 4;

/// Preedit span attributes of the C ABI. Every span is underlined; the state
/// is shown by the characters, never by marks. The target
/// of candidate mode is also highlighted.
const SPAN_INPUT: u32 = 0;
const SPAN_FOCUSED: u32 = 2;

type NotifyFn = extern "C" fn(*mut c_void);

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
    session: Session,
    snap: Snapshot,
}

impl FluentimContext {
    fn new() -> Self {
        Self { session: Session::new(), snap: Snapshot::default() }
    }

    /// Captures the machine state for the getters (takes the commit text)
    /// when it changed since the last capture.
    fn refresh(&mut self) {
        if self.session.take_dirty() {
            self.snapshot();
        }
    }

    fn process_key(&mut self, sym: u32, unicode: u32, mods: u32) -> u32 {
        // The commit text of an earlier call was already shown.
        self.snap.commit = CString::default();
        let r = self.session.process_key(|active| translate(sym, unicode, mods, active));
        self.refresh();
        r
    }

    fn apply_live(&mut self) -> bool {
        let r = self.session.apply_live();
        self.refresh();
        r
    }

    fn select_candidate(&mut self, index: usize) -> bool {
        let r = self.session.select_candidate(index);
        self.refresh();
        r
    }

    fn boundary(&mut self, cause: fluentim_log::Cause) -> bool {
        let r = self.session.boundary(cause);
        self.refresh();
        r
    }

    fn commit_all(&mut self) {
        self.session.commit_all();
        self.refresh();
    }

    fn reset(&mut self) {
        self.session.reset();
        self.refresh();
    }

    fn set_open(&mut self, open: bool) {
        self.session.set_open(open);
        self.refresh();
    }

    /// Captures the machine state for the getters (takes the commit text).
    fn snapshot(&mut self) {
        let cs = |s: &str| CString::new(s.replace('\0', "")).unwrap_or_default();
        let machine = self.session.machine_mut();
        let s = &mut self.snap;
        s.commit = cs(&machine.take_commit());
        let p = machine.preedit();
        s.preedit = cs(&p.text);
        s.caret = p.caret as u32;
        s.spans = p
            .spans
            .iter()
            .map(|&(a, b, kind)| {
                let attr = if matches!(kind, SpanKind::Selected | SpanKind::Editing) { SPAN_FOCUSED } else { SPAN_INPUT };
                (a as u32, b as u32, attr)
            })
            .collect();
        // The candidate window shows the candidates and the
        // selected candidate's range.
        match machine.candidates() {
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
}
