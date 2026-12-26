//! C entry points and the ownership contract for pointers passed to fcitx5.

use std::ffi::{CStr, c_char, c_void};

use fluentim_log::Cause;

use super::{FluentimContext, NotifyFn, logging, logging::ContextInfo, worker};

unsafe fn ctx<'a>(p: *mut FluentimContext) -> &'a mut FluentimContext {
    unsafe { &mut *p }
}

fn guard<T>(default: T, f: impl FnOnce() -> T) -> T {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(default)
}

/// Opens the default converter's judge now (the embedded Mitsume with the
/// mitsume-v1-nano bundle) and starts the judgment worker; returns whether
/// the bundle was found and opened. Mitsume is the only converter; nothing
/// else is loaded.
#[unsafe(no_mangle)]
pub extern "C" fn fluentim_init() -> bool {
    guard(false, || worker().is_some())
}

#[unsafe(no_mangle)]
pub extern "C" fn fluentim_context_new() -> *mut FluentimContext {
    guard(std::ptr::null_mut(), || {
        Box::into_raw(Box::new(FluentimContext::new()))
    })
}

/// # Safety
/// `p` comes from `fluentim_context_new` and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_context_free(p: *mut FluentimContext) {
    if p.is_null() {
        return;
    }
    let c = unsafe { Box::from_raw(p) };
    c.session.set_notifier(None);
}

/// Sets the callback run on the worker thread when a judgment is ready.
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_context_set_notify(
    p: *mut FluentimContext,
    f: Option<NotifyFn>,
    user: *mut c_void,
) {
    let c = unsafe { ctx(p) };
    let user = user as usize;
    c.session
        .set_notifier(f.map(|f| -> fluentim_core::Notifier { Box::new(move || f(user as *mut c_void)) }));
}

/// Handles a key press. `sym` is an X keysym, `unicode` the character it
/// types (0 if none), `mods` a combination of `MOD_*`. Returns `RESULT_*`
/// flags.
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_process_key(
    p: *mut FluentimContext,
    sym: u32,
    unicode: u32,
    mods: u32,
) -> u32 {
    let c = unsafe { ctx(p) };
    guard(0, || c.process_key(sym, unicode, mods))
}

/// Main thread, after the notify callback: applies the latest judgment.
/// Returns whether the state changed (the frontend then reads the snapshot).
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_apply_live(p: *mut FluentimContext) -> bool {
    let c = unsafe { ctx(p) };
    guard(false, || c.apply_live())
}

/// Picks entry `index` (absolute) of the candidate list: it becomes the
/// selected candidate, as cycling does (nothing flushes). Returns whether the
/// state changed (the frontend then reads the snapshot).
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_select_candidate(p: *mut FluentimContext, index: u32) -> bool {
    let c = unsafe { ctx(p) };
    guard(false, || c.select_candidate(index as usize))
}

/// Commits whatever is shown (focus lost, reset).
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_commit_all(p: *mut FluentimContext) {
    let c = unsafe { ctx(p) };
    guard((), || c.commit_all())
}

/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_reset(p: *mut FluentimContext) {
    let c = unsafe { ctx(p) };
    guard((), || c.reset())
}

/// The input context's application name (`InputContext::program()`, empty when
/// unknown), frontend name (`frontendName()`) and capability flags: whether its
/// events are recorded in the input log is decided again.
/// Called when the context is created, on activation, before every key event and
/// when its capabilities change.
///
/// # Safety
/// `p` is a live context; `program` and `frontend` are NUL-terminated or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_context_set_info(
    p: *mut FluentimContext,
    program: *const c_char,
    frontend: *const c_char,
    capabilities: u64,
) {
    let c = unsafe { ctx(p) };
    let text = |s: *const c_char| {
        if s.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned()
        }
    };
    let info = ContextInfo { program: text(program), frontend: text(frontend), capabilities };
    guard((), || c.session.set_field(logging::Field::field(&info)))
}

/// Focus left the context (`deactivate`), called with or without a preedit: a
/// preedit is committed as `fluentim_commit_all` does; without one only the
/// boundary is recorded. Returns whether anything was
/// committed (the frontend then reads the snapshot).
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_focus_out(p: *mut FluentimContext) -> bool {
    let c = unsafe { ctx(p) };
    guard(false, || c.boundary(Cause::Focus))
}

/// The context was reset (a click elsewhere in the text), with or without a
/// preedit; as `fluentim_focus_out`, recorded as a click.
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_click(p: *mut FluentimContext) -> bool {
    let c = unsafe { ctx(p) };
    guard(false, || c.boundary(Cause::Click))
}

/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_is_active(p: *mut FluentimContext) -> bool {
    unsafe { ctx(p) }.session.machine().is_active()
}

/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_is_open(p: *mut FluentimContext) -> bool {
    unsafe { ctx(p) }.session.is_open()
}

/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_set_open(p: *mut FluentimContext, open: bool) {
    let c = unsafe { ctx(p) };
    guard((), || c.set_open(open))
}

/// Kept for the C ABI and ignored: the left context is the machine's own
/// commit log, never the document's text.
///
/// # Safety
/// `p` is a live context; `text` is NUL-terminated or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_set_left_context(p: *mut FluentimContext, text: *const c_char) {
    let _ = (p, text);
}

/// Text to commit (empty if none). Taken by the last state change.
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_commit_text(p: *mut FluentimContext) -> *const c_char {
    unsafe { ctx(p) }.snap.commit.as_ptr()
}

/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_preedit_text(p: *mut FluentimContext) -> *const c_char {
    unsafe { ctx(p) }.snap.preedit.as_ptr()
}

/// Caret position in bytes.
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_preedit_caret(p: *mut FluentimContext) -> u32 {
    unsafe { ctx(p) }.snap.caret
}

/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_preedit_span_count(p: *mut FluentimContext) -> u32 {
    unsafe { ctx(p) }.snap.spans.len() as u32
}

/// Span `i`: byte range and attribute (`FLUENTIM_SPAN_FOCUSED` for the target of
/// candidate mode and the segment being edited in edit mode, `FLUENTIM_SPAN_INPUT`
/// otherwise).
///
/// # Safety
/// `p` is a live context; the out pointers are valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_preedit_span(
    p: *mut FluentimContext,
    i: u32,
    start: *mut u32,
    end: *mut u32,
    attr: *mut u32,
) {
    let c = unsafe { ctx(p) };
    let (s, e, a) = c.snap.spans.get(i as usize).copied().unwrap_or_default();
    unsafe {
        *start = s;
        *end = e;
        *attr = a;
    }
}

/// Number of candidates (0: no list). Every candidate is returned; the
/// frontend pages them.
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_candidate_count(p: *mut FluentimContext) -> u32 {
    unsafe { ctx(p) }.snap.candidates.len() as u32
}

/// Candidate `i` (absolute), empty when out of range.
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_candidate(p: *mut FluentimContext, i: u32) -> *const c_char {
    let c = unsafe { ctx(p) };
    c.snap
        .candidates
        .get(i as usize)
        .map_or(c"".as_ptr(), |s| s.as_ptr())
}

/// The selected candidate (absolute), or -1 without candidates.
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_candidate_cursor(p: *mut FluentimContext) -> i32 {
    unsafe { ctx(p) }.snap.cursor
}

/// Reading of the selected candidate's range (hiragana, no marks), shown as
/// is through `setAuxDown`; empty without candidates.
///
/// # Safety
/// `p` is a live context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fluentim_candidate_aux(p: *mut FluentimContext) -> *const c_char {
    unsafe { ctx(p) }.snap.aux.as_ptr()
}
