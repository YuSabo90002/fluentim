//! The input log and the learning gate, for any frontend.
//!
//! - [`should_record`] decides, per input context, whether anything is recorded
//!   (E8・E10・E11): never with `log = off`, a sensitive field ([`FieldInfo::sensitive`]:
//!   a password, sensitive, terminal or disabled field), a legacy frontend
//!   ([`FieldInfo::xim`], unless `log_xim`), an unknown application (unless
//!   `log_unknown_apps`), or an application on the exclusion list.
//! - [`Recorder`] turns the state machine's [`LogEvent`]s into
//!   [`fluentim_log::Record`]s for one input context and hands them to a [`Sink`].
//!   While recording is off for the context every event is dropped; when it comes
//!   back on, one `gate` boundary is written and the flushes of a preedit typed
//!   while it was off are dropped until the preedit is empty once (E9, N3).
//!   English pieces keep only their length unless `log_english` (E12).
//!
//! The gate sees only [`FieldInfo`], never a frontend's own flags: each
//! frontend maps what it knows about the field (fcitx5's capability flags, the
//! Windows input scopes) to it.
//!
//! This crate writes no file itself: the product's sink is
//! `fluentim_log::Writer::at_default()` (one per process, created on the first
//! record). Nothing here prints events or records (N6).

use fluentim_input::{BoundaryCause, FlushTrigger, LogEvent};
use fluentim_log::{Cause, EditAction, Event, FORMAT_VERSION, Record, Trigger, Writer};

use crate::config::LogSettings;

/// What the gate knows about an input field, in frontend-neutral terms.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldInfo {
    /// The application: a program name or path (`/` or `\` separated),
    /// empty when unknown.
    pub program: String,
    /// A field where nothing is ever recorded or learned (a password,
    /// sensitive, terminal or disabled field).
    pub sensitive: bool,
    /// The field comes through a legacy frontend recorded only with
    /// `log_xim` (fcitx5's XIM).
    pub xim: bool,
}

/// What a frontend knows about a field, seen as [`FieldInfo`].
pub trait Field {
    fn field(&self) -> FieldInfo;
}

impl Field for FieldInfo {
    fn field(&self) -> FieldInfo {
        self.clone()
    }
}

/// The application name of `program` as the exclusion list compares it: the
/// part after its last `/` or `\`, lower-cased, without a trailing `.exe`.
pub fn app_name(program: &str) -> String {
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program).to_lowercase();
    match name.strip_suffix(".exe") {
        Some(stem) if !stem.is_empty() => stem.to_string(),
        _ => name,
    }
}

/// Whether `program` is on the exclusion list (the defaults and `extra`): its
/// [`app_name`] equals the [`app_name`] of one of the names.
pub fn is_excluded(program: &str, extra: &[String]) -> bool {
    let name = app_name(program);
    if name.is_empty() {
        return false;
    }
    crate::config::DEFAULT_LOG_EXCLUDE.iter().any(|d| app_name(d) == name) || extra.iter().any(|e| app_name(e) == name)
}

/// Whether events of an input context with `info` are recorded under `s`.
pub fn should_record(s: &LogSettings, info: &impl Field) -> bool {
    let info = info.field();
    if !s.log {
        return false;
    }
    if info.sensitive {
        return false;
    }
    if info.xim && !s.xim {
        return false;
    }
    if info.program.is_empty() {
        return s.unknown_apps;
    }
    !is_excluded(&info.program, &s.exclude)
}

/// Where records go.
pub trait Sink {
    fn put(&mut self, rec: Record);
}

impl Sink for Writer {
    /// A failure is dropped: the writer warns once by itself and input goes on (N5).
    fn put(&mut self, rec: Record) {
        let _ = self.append(&rec);
    }
}

/// Collects records (tests).
impl Sink for Vec<Record> {
    fn put(&mut self, rec: Record) {
        self.push(rec);
    }
}

/// UTC milliseconds since the Unix epoch.
pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// A new input context number: the process start time (UTC ms, taken at the
/// first call) × 1000 + the sequence number in the process (from 1).
pub fn next_ctx() -> u64 {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU64, Ordering};
    static START: OnceLock<u64> = OnceLock::new();
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let start = *START.get_or_init(now_ms);
    start.saturating_mul(1000).saturating_add(SEQ.fetch_add(1, Ordering::Relaxed) + 1)
}

fn trigger(t: FlushTrigger, commit_all: Cause) -> Trigger {
    match t {
        FlushTrigger::Judgment => Trigger::Judgment,
        FlushTrigger::Period => Trigger::Period,
        FlushTrigger::Punct => Trigger::Punct,
        FlushTrigger::EnglishSpace => Trigger::EnglishSpace,
        FlushTrigger::Enter => Trigger::Enter,
        FlushTrigger::Move => Trigger::Move,
        FlushTrigger::Approve => Trigger::Approve,
        FlushTrigger::Candidate => Trigger::Candidate,
        FlushTrigger::Limit => Trigger::Limit,
        FlushTrigger::CommitAll => match commit_all {
            Cause::Click => Trigger::Click,
            Cause::ImeOff => Trigger::ImeOff,
            Cause::Enter => Trigger::Enter,
            Cause::Move => Trigger::Move,
            Cause::Focus | Cause::Gate => Trigger::Focus,
        },
    }
}

fn cause(c: BoundaryCause, commit_all: Cause) -> Cause {
    match c {
        BoundaryCause::Enter => Cause::Enter,
        BoundaryCause::Move => Cause::Move,
        BoundaryCause::CommitAll => commit_all,
    }
}

/// Maps one machine event to its record event (`log_english` off: English
/// pieces keep only their length).
pub fn map_event(ev: LogEvent, commit_all: Cause, log_english: bool) -> Event {
    match ev {
        LogEvent::Flush(p) => {
            let t = trigger(p.trigger, commit_all);
            let chars = u32::try_from(p.surface.chars().count()).unwrap_or(u32::MAX);
            let keep = !p.english || log_english;
            Event::Flush {
                surface: keep.then_some(p.surface),
                reading: keep.then_some(p.reading),
                keys: keep.then_some(p.keys),
                chars,
                english: p.english,
                forced: t.forced(),
                trigger: t,
            }
        }
        LogEvent::Reselect { before, after, english } => {
            let keep = !english || log_english;
            Event::Reselect { before: keep.then_some(before), after: keep.then_some(after), english }
        }
        LogEvent::EditEnter => Event::Edit { action: EditAction::Enter },
        LogEvent::EditEnd { .. } => Event::Edit { action: EditAction::End },
        LogEvent::EditCancel => Event::Edit { action: EditAction::Cancel },
        LogEvent::PassBackspace => Event::Backspace,
        LogEvent::Boundary(c) => Event::Boundary { cause: cause(c, commit_all) },
    }
}

/// The recorder of one input context.
#[derive(Debug)]
pub struct Recorder {
    ctx: u64,
    /// Whether events are recorded; `None` before the first decision.
    allowed: Option<bool>,
    /// Drop flushes, reselections and edits until the preedit is empty once
    /// (it holds keystrokes typed while recording was off).
    skip: bool,
}

impl Recorder {
    pub fn new(ctx: u64) -> Self {
        Recorder { ctx, allowed: None, skip: false }
    }

    /// The input context number written in every record.
    pub fn ctx(&self) -> u64 {
        self.ctx
    }

    /// Whether events are recorded now.
    pub fn allowed(&self) -> bool {
        self.allowed == Some(true)
    }

    /// Whether flushes are dropped until the preedit is empty.
    pub fn skipping(&self) -> bool {
        self.skip
    }

    fn write(&self, sink: &mut dyn Sink, event: Event, now: u64) {
        sink.put(Record { v: FORMAT_VERSION, t: now, ctx: self.ctx, event });
    }

    /// Decides again whether events are recorded. Coming back on writes one `gate`
    /// boundary; with `preedit_active` the flushes of that preedit are dropped
    /// until it is empty once. Going off drops every later event.
    pub fn set_allowed(&mut self, allowed: bool, preedit_active: bool, sink: &mut dyn Sink, now: u64) {
        let before = self.allowed.replace(allowed);
        match (before, allowed) {
            (Some(false), true) => {
                self.skip = preedit_active;
                self.write(sink, Event::Boundary { cause: Cause::Gate }, now);
            }
            // The first decision: a preedit typed before it was never seen as
            // allowed, so it is not written either.
            (None, true) => self.skip = preedit_active,
            (_, false) => self.skip = false,
            (Some(true), true) => {}
        }
    }

    /// [`should_record`] then [`Recorder::set_allowed`].
    pub fn decide(&mut self, s: &LogSettings, info: &impl Field, preedit_active: bool, sink: &mut dyn Sink, now: u64) {
        self.set_allowed(should_record(s, info), preedit_active, sink, now);
    }

    /// Writes the machine's `events` (in order). `commit_all` names what a
    /// `commit_all` stood for (focus, click, IME off); `preedit_active` is the
    /// machine's state after the events.
    pub fn record(
        &mut self,
        events: Vec<LogEvent>,
        commit_all: Cause,
        log_english: bool,
        preedit_active: bool,
        sink: &mut dyn Sink,
        now: u64,
    ) {
        for ev in self.pass(events, preedit_active) {
            self.write(sink, map_event(ev, commit_all, log_english), now);
        }
    }

    /// The machine's `events` that are recorded, in order (what
    /// [`Recorder::record`] writes): nothing while recording is off, and no
    /// flush, reselection or edit of a preedit typed while it was off.
    /// `preedit_active` is the machine's state after the events. Local
    /// learning learns from what passes its own recorder.
    pub fn pass(&mut self, events: Vec<LogEvent>, preedit_active: bool) -> Vec<LogEvent> {
        if !self.allowed() {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(events.len());
        for ev in events {
            match ev {
                LogEvent::Boundary(_) => {
                    // The preedit is empty after every boundary.
                    self.skip = false;
                }
                LogEvent::PassBackspace => {}
                _ if self.skip => continue,
                _ => {}
            }
            out.push(ev);
        }
        if !preedit_active {
            self.skip = false;
        }
        out
    }

    /// A boundary without the machine (focus out or click with an empty preedit).
    pub fn boundary(&mut self, cause: Cause, sink: &mut dyn Sink, now: u64) {
        if !self.allowed() {
            return;
        }
        self.skip = false;
        self.write(sink, Event::Boundary { cause }, now);
    }
}
