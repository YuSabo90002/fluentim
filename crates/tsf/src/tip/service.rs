//! The text service: one per UI thread that activates it. It owns one
//! [`Session`] (the neutral flow), keeps the composition it started, and
//! writes every change into the document through an edit session.
//!
//! - Keys: `OnTestKeyDown` takes a key when [`keys::would_take`] says so;
//!   `OnKeyDown` runs the machine, writes the change synchronously and reports
//!   the key eaten only when the machine consumed it (Enter and the moving
//!   keys flush and then reach the application).
//! - Judgments: the worker wakes a message-only window of this thread, which
//!   applies the result and writes the change through an asynchronous edit
//!   session on the context of the composition.
//! - Open and closed: the session's direct-input switch and the thread's
//!   keyboard open/close compartment follow each other (the toggle keys of the
//!   table set the compartment, also with Alt: a Japanese layout makes
//!   Alt+Hankaku/Zenkaku the Kanji key with Alt). Activation opens both; a close before any document of the
//!   thread has the focus (Windows closes an app that starts with fluentim as
//!   its input method) is undone.
//! - Focus moving to another document, deactivation and a composition the
//!   application ends all commit the preedit.
//! - The sensitive-field gate ([`crate::field`]): the first key in a context
//!   reads its facts (compartments, input scopes, window) and hands the
//!   session the field; a sensitive one is never learned, and in a
//!   keyboard-disabled or empty context every key passes through. A focus
//!   change reads them again at the next key.
//! - Learning: the files other processes share are read and written
//!   ([`fluentim_core::sync_learning`]) at activation, when a document of
//!   this thread gains or loses the focus, and at deactivation. An app in an
//!   AppContainer never learns.
//! - Candidate mode: after writing a change the edit session places the
//!   candidate window ([`candidate::Popup`]) under the target's text extent,
//!   or hides it; a click on a candidate selects it as cycling does.
//! - The engine is opened on a background thread when a document of this
//!   thread has the focus (at activation or later), not merely because TSF
//!   activated the text service in a thread (it does so in explorer and other
//!   processes that never take text). Until it is open, and when the bundle is
//!   missing or fails its check, every key passes through.

use std::cell::RefCell;

use fluentim_core::{Input, RESULT_CONSUMED, RESULT_MODE_CHANGED, Session};
use fluentim_log::Cause;
use windows::Win32::Foundation::{LPARAM, RECT, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::{VARIANT, VT_I4};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, GetKeyboardLayout, GetKeyboardState, ToUnicodeEx};
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, GUID_PROP_ATTRIBUTE, IEnumTfDisplayAttributeInfo, ITfCategoryMgr, ITfComposition,
    ITfCompartment, ITfCompartmentEventSink, ITfCompartmentEventSink_Impl, ITfCompartmentMgr, ITfCompositionSink,
    ITfCompositionSink_Impl, GUID_COMPARTMENT_KEYBOARD_OPENCLOSE, ITfContext, ITfContextComposition, ITfDisplayAttributeInfo,
    ITfDisplayAttributeProvider, ITfDisplayAttributeProvider_Impl, ITfDocumentMgr, ITfEditSession, ITfEditSession_Impl,
    ITfInsertAtSelection, ITfKeyEventSink, ITfLangBarItemButton, ITfLangBarItemMgr, ITfKeyEventSink_Impl, ITfKeystrokeMgr, ITfRange, ITfSource,
    ITfTextInputProcessor_Impl, ITfTextInputProcessorEx, ITfTextInputProcessorEx_Impl, ITfThreadMgr,
    ITfThreadMgrEventSink, ITfThreadMgrEventSink_Impl, TF_AE_NONE, TF_ANCHOR_END, TF_ANCHOR_START,
    TF_ES_ASYNCDONTCARE, TF_ES_READWRITE, TF_ES_SYNC, TF_IAS_QUERYONLY, TF_SELECTION, TF_SELECTIONSTYLE,
};
use windows_core::{BOOL, ComObject, GUID, IUnknownImpl, Interface, Ref, Result, implement};

use super::display::{AttributeEnum, AttributeInfo, guid};
use super::guard::guarded;
use super::sta::Sta;
use super::candidate::{self, Placement};
use super::indicator::Indicator;
use super::{bundle, field, wake};
use crate::keys::{self, MOD_ALT, MOD_CTRL, MOD_SHIFT};
use crate::text::{Look, Render};

struct State {
    thread_mgr: Option<ITfThreadMgr>,
    client: u32,
    thread_sink: u32,
    /// The thread's keyboard open/close compartment (the Kanji key changes
    /// it) and our sink on it.
    openclose: Option<ITfCompartment>,
    openclose_sink: u32,
    session: Session,
    composition: Option<ITfComposition>,
    /// The context of the last key event (where the composition lives).
    context: Option<ITfContext>,
    wake: Option<wake::Window>,
    /// Atoms of the display attributes (input, focused).
    atoms: [u32; 3],
    /// The `TF_TMF_*` flags of activation.
    thread_flags: u32,
    /// The context whose field the session has (`None`: read again at the
    /// next key).
    field_context: Option<ITfContext>,
    /// The process's executable.
    program: String,
    /// The field takes no input method ([`crate::field::Facts::no_input`]).
    no_input: bool,
    /// A document of this thread has had the focus since the activation.
    /// Before that, the keyboard is closed only by Windows itself (an app
    /// that starts with fluentim as its input method is closed right after
    /// the activation), never by a person: such a close is undone, so that
    /// fluentim starts open in every app.
    focused: bool,
    /// The input mode indicator in the taskbar ("あ" or "A").
    indicator: Option<ComObject<Indicator>>,
}

#[implement(
    ITfTextInputProcessorEx,
    ITfKeyEventSink,
    ITfThreadMgrEventSink,
    ITfCompositionSink,
    ITfCompartmentEventSink,
    ITfDisplayAttributeProvider
)]
pub struct TextService {
    st: Sta<RefCell<State>>,
    popup: Sta<RefCell<candidate::Popup>>,
}

impl TextService {
    pub fn new() -> TextService {
        super::object_created();
        TextService {
            st: Sta::new(RefCell::new(State {
                thread_mgr: None,
                client: 0,
                thread_sink: 0,
                openclose: None,
                openclose_sink: 0,
                session: Session::new(),
                composition: None,
                context: None,
                wake: None,
                atoms: [0; 3],
                thread_flags: 0,
                field_context: None,
                program: String::new(),
                no_input: false,
                focused: false,
                indicator: None,
            })),
            popup: Sta::new(RefCell::new(candidate::Popup::new())),
        }
    }
}

impl Drop for TextService {
    fn drop(&mut self) {
        super::object_destroyed();
    }
}

/// Opens the engine on a background thread once per process, after the
/// bundle passed its check.
fn start_engine() {
    if !super::engine_is_started() && bundle::check() {
        super::engine_started();
        fluentim_core::preload();
    }
}

/// The modifier state of the keyboard (`MOD_*`).
fn modifiers() -> u32 {
    // SAFETY: GetKeyState only reads this thread's keyboard state.
    let down = |vk: i32| unsafe { GetKeyState(vk) } < 0;
    let mut m = 0;
    if down(0x10) {
        m |= MOD_SHIFT;
    }
    if down(0x11) {
        m |= MOD_CTRL;
    }
    if down(0x12) {
        m |= MOD_ALT;
    }
    m
}

/// The character `vk` types with the current keyboard state, without changing
/// that state (no dead-key side effects).
fn character(vk: u16, lparam: LPARAM) -> Option<char> {
    let mut state = [0u8; 256];
    // SAFETY: a 256-byte buffer we own.
    unsafe { GetKeyboardState(&mut state).ok()? };
    let scan = ((lparam.0 >> 16) & 0xff) as u32;
    let mut buf = [0u16; 8];
    // SAFETY: buffers we own; flag 0x4 keeps the keyboard state unchanged.
    let n = unsafe { ToUnicodeEx(vk as u32, scan, &state, &mut buf, 0x4, Some(GetKeyboardLayout(0))) };
    if n != 1 {
        return None;
    }
    char::from_u32(buf[0] as u32)
}

impl TextService_Impl {
    /// The key event as the machine sees it; `None` while the engine is not
    /// open (or the bundle is missing): every key passes through then.
    fn input(&self, wparam: WPARAM, lparam: LPARAM) -> Option<(Input, bool)> {
        if !matches!(fluentim_core::worker_state(), Some(Some(_))) {
            // A key reached this thread before any focus event did.
            start_engine();
            return None;
        }
        let vk = wparam.0 as u16;
        let st = self.st.borrow();
        if st.no_input {
            return None;
        }
        let active = st.session.machine().is_active();
        let input = keys::translate(vk, character(vk, lparam), modifiers(), active);
        Some((input, keys::would_take(input, st.session.is_open(), active)))
    }

    /// Takes what changed in the machine since the last render.
    fn take_render(&self) -> Option<Render> {
        let mut st = self.st.borrow_mut();
        if !st.session.take_dirty() {
            return None;
        }
        let pending = st.session.pending();
        let m = st.session.machine_mut();
        let commit = m.take_commit();
        let candidates = m.candidates();
        Some(Render::new(&commit, &m.preedit(), candidates.as_ref(), pending))
    }

    /// Writes `render` into `ctx` through an edit session.
    fn request(&self, ctx: &ITfContext, render: Render, sync: bool) -> Result<()> {
        let client = self.st.borrow().client;
        let session: ITfEditSession = EditSession { service: self.to_object(), context: Sta::new(ctx.clone()), render }.into();
        let flags = TF_ES_READWRITE | if sync { TF_ES_SYNC } else { TF_ES_ASYNCDONTCARE };
        // SAFETY: a context of this thread and an edit session object.
        unsafe { ctx.RequestEditSession(client, &session, flags)?.ok()? };
        Ok(())
    }

    /// Writes what changed, if anything, into the composition's context.
    fn flush_to(&self, ctx: Option<ITfContext>, sync: bool) -> Result<()> {
        let Some(render) = self.take_render() else { return Ok(()) };
        match ctx {
            Some(c) => self.request(&c, render, sync),
            None => Ok(()),
        }
    }

    /// Hands the session the field of `ctx` when it is not the one it has.
    fn read_field(&self, ctx: &ITfContext) {
        let (client, flags, program) = {
            let st = self.st.borrow();
            if st.field_context.as_ref().is_some_and(|c| c.as_raw() == ctx.as_raw()) {
                return;
            }
            (st.client, st.thread_flags, st.program.clone())
        };
        let facts = field::facts(client, Some(ctx), flags);
        let mut st = self.st.borrow_mut();
        st.session.set_field(facts.info(&program));
        st.no_input = facts.no_input();
        st.field_context = Some(ctx.clone());
    }

    /// Commits the preedit (focus moved away, deactivation).
    fn commit_preedit(&self, cause: Cause) -> Result<()> {
        let ctx = self.st.borrow().context.clone();
        self.st.borrow_mut().session.boundary(cause);
        if ctx.is_none() {
            self.hide_candidates();
        }
        self.flush_to(ctx, false)
    }

    /// A candidate was clicked (on this thread, from the candidate window).
    pub fn on_candidate_click(&self, index: usize) {
        let _ = guarded(|| {
            let changed = self.st.borrow_mut().session.select_candidate(index);
            if !changed {
                return Ok(());
            }
            let ctx = self.st.borrow().context.clone();
            self.flush_to(ctx, false)
        });
    }

    /// Writes whether the session is open into the open/close compartment.
    fn publish_open(&self) {
        let (c, client, open) = {
            let st = self.st.borrow();
            (st.openclose.clone(), st.client, st.session.is_open())
        };
        if let Some(c) = c {
            // SAFETY: the compartment of this thread's manager.
            let _ = unsafe { c.SetValue(client, &atom_variant(open as u32)) };
        }
        self.show_mode();
    }

    /// The indicator shows whether the session is open.
    fn show_mode(&self) {
        let (indicator, open) = {
            let st = self.st.borrow();
            (st.indicator.clone(), st.session.is_open())
        };
        if let Some(i) = indicator {
            i.set_open(open);
        }
    }

    /// The open/close compartment changed: the session follows it (closing
    /// commits the preedit).
    fn on_openclose(&self) -> Result<()> {
        let Some(c) = self.st.borrow().openclose.clone() else { return Ok(()) };
        // SAFETY: the compartment of this thread's manager; a VT_I4 holds lVal.
        let open = unsafe {
            let v = c.GetValue()?;
            let inner = &v.Anonymous.Anonymous;
            if inner.vt == VT_I4 { inner.Anonymous.lVal != 0 } else { false }
        };
        if !open && !self.st.borrow().focused && self.st.borrow().session.is_open() {
            self.publish_open();
            return Ok(());
        }
        let ctx = {
            let mut st = self.st.borrow_mut();
            if st.session.is_open() == open {
                return Ok(());
            }
            st.session.set_open(open);
            st.context.clone()
        };
        self.show_mode();
        if ctx.is_none() {
            self.hide_candidates();
        }
        self.flush_to(ctx, false)
    }

    fn hide_candidates(&self) {
        let tm = self.st.borrow().thread_mgr.clone();
        self.popup.borrow_mut().hide(tm.as_ref());
    }

    /// Shows the candidates of `render` under the target in `preedit` (the
    /// composition's preedit range), or hides the window.
    fn place_candidates(&self, ec: u32, ctx: &ITfContext, render: &Render, preedit: Option<&ITfRange>) {
        let (Some(view), Some(range)) = (render.candidates.clone(), preedit) else {
            self.hide_candidates();
            return;
        };
        let (a, b) = render.anchor();
        // SAFETY: TSF objects of this thread inside the edit session `ec`.
        let place = unsafe {
            let view_ = ctx.GetActiveView().ok();
            let mut anchor = None;
            if let (Some(v), Ok(r)) = (&view_, sub_range(ec, range, a, b)) {
                let mut rect = RECT::default();
                let mut clipped = BOOL(0);
                if v.GetTextExt(ec, &r, &mut rect, &mut clipped).is_ok() {
                    anchor = Some(rect);
                }
            }
            let owner = view_.and_then(|v| v.GetWnd().ok()).map_or(0, |h| h.0 as isize);
            Placement { anchor, owner, doc: ctx.GetDocumentMgr().ok() }
        };
        let tm = self.st.borrow().thread_mgr.clone();
        self.popup.borrow_mut().show(tm.as_ref(), &self.to_object(), view, place);
    }

    /// The worker has a judgment (on this thread, from the wake window).
    pub fn on_live(&self) {
        let _ = guarded(|| {
            let changed = self.st.borrow_mut().session.apply_live();
            if !changed {
                return Ok(());
            }
            let ctx = self.st.borrow().context.clone();
            self.flush_to(ctx, false)
        });
    }

    /// Writes `render` in edit cookie `ec`, then shows or hides the
    /// candidate window.
    fn apply(&self, ec: u32, ctx: &ITfContext, render: &Render) -> Result<()> {
        let preedit = self.write(ec, ctx, render);
        self.place_candidates(ec, ctx, render, preedit.as_ref().ok().and_then(Option::as_ref));
        preedit.map(|_| ())
    }

    /// Writes `render` in edit cookie `ec`: the composition's text becomes the
    /// commit and the preedit; the commit is moved out of the composition
    /// (or the composition ends when the preedit is empty). Returns the
    /// preedit's range (`None` when there is no preedit).
    fn write(&self, ec: u32, ctx: &ITfContext, render: &Render) -> Result<Option<ITfRange>> {
        let sink: ITfCompositionSink = self.to_interface();
        let existing = self.st.borrow().composition.clone();
        if existing.is_none() && render.is_empty() {
            return Ok(None);
        }
        let mut full = render.commit.clone();
        full.extend_from_slice(&render.preedit);
        // SAFETY (all calls below): TSF objects of this thread inside the edit
        // session `ec`.
        unsafe {
            let (composition, range) = match existing {
                Some(c) => {
                    let r = c.GetRange()?;
                    (Some(c), r)
                }
                None => {
                    let insert: ITfInsertAtSelection = ctx.cast()?;
                    let r = insert.InsertTextAtSelection(ec, TF_IAS_QUERYONLY, &[])?;
                    if render.preedit.is_empty() {
                        (None, r)
                    } else {
                        let cc: ITfContextComposition = ctx.cast()?;
                        let c = cc.StartComposition(ec, &r, &sink)?;
                        let r = c.GetRange()?;
                        self.st.borrow_mut().composition = Some(c.clone());
                        (Some(c), r)
                    }
                }
            };
            range.SetText(ec, 0, &full)?;
            let property = ctx.GetProperty(&GUID_PROP_ATTRIBUTE)?;
            let _ = property.Clear(ec, &range);
            if render.preedit.is_empty() {
                if let Some(c) = composition {
                    c.EndComposition(ec)?;
                }
                self.st.borrow_mut().composition = None;
                let end = range.Clone()?;
                end.Collapse(ec, TF_ANCHOR_END)?;
                select(ec, ctx, end)?;
                return Ok(None);
            }
            let preedit = range.Clone()?;
            if !render.commit.is_empty() {
                let mut moved = 0;
                preedit.ShiftStart(ec, render.commit.len() as i32, &mut moved, std::ptr::null())?;
                let composition = composition.expect("a preedit always has a composition");
                if composition.ShiftStart(ec, &preedit).is_err() {
                    // The application refuses a partial commit: end the
                    // composition (the commit stays) and start one over the preedit.
                    composition.EndComposition(ec)?;
                    let cc: ITfContextComposition = ctx.cast()?;
                    let c = cc.StartComposition(ec, &preedit, &sink)?;
                    self.st.borrow_mut().composition = Some(c);
                }
            }
            let atoms = self.st.borrow().atoms;
            for &(a, b, look) in &render.spans {
                let r = sub_range(ec, &preedit, a, b)?;
                let atom = atoms[look.index()];
                property.SetValue(ec, &r, &atom_variant(atom))?;
            }
            select(ec, ctx, sub_range(ec, &preedit, render.caret, render.caret)?)?;
            Ok(Some(preedit))
        }
    }
}

pub(super) fn atom_variant(atom: u32) -> VARIANT {
    let mut v = VARIANT::default();
    // SAFETY: a VT_I4 variant holds its value in lVal.
    unsafe {
        let inner = &mut *v.Anonymous.Anonymous;
        inner.vt = VT_I4;
        inner.Anonymous.lVal = atom as i32;
    }
    v
}

/// `[a, b)` (UTF-16 units) of `range`.
unsafe fn sub_range(ec: u32, range: &ITfRange, a: u32, b: u32) -> Result<ITfRange> {
    let mut moved = 0;
    unsafe {
        let r = range.Clone()?;
        r.Collapse(ec, TF_ANCHOR_START)?;
        r.ShiftEnd(ec, b as i32, &mut moved, std::ptr::null())?;
        r.ShiftStart(ec, a as i32, &mut moved, std::ptr::null())?;
        Ok(r)
    }
}

unsafe fn select(ec: u32, ctx: &ITfContext, range: ITfRange) -> Result<()> {
    let sel = TF_SELECTION {
        range: std::mem::ManuallyDrop::new(Some(range)),
        style: TF_SELECTIONSTYLE { ase: TF_AE_NONE, fInterimChar: BOOL(0) },
    };
    let r = unsafe { ctx.SetSelection(ec, std::slice::from_ref(&sel)) };
    drop(std::mem::ManuallyDrop::into_inner(sel.range));
    r
}

impl ITfTextInputProcessor_Impl for TextService_Impl {
    fn Activate(&self, ptim: Ref<ITfThreadMgr>, tid: u32) -> Result<()> {
        self.ActivateEx(ptim, tid, 0)
    }

    fn Deactivate(&self) -> Result<()> {
        guarded(|| {
            let _ = self.commit_preedit(Cause::Focus);
            fluentim_core::sync_learning();
            let tm = self.st.borrow().thread_mgr.clone();
            self.popup.borrow_mut().close(tm.as_ref());
            let mut st = self.st.borrow_mut();
            st.session.set_notifier(None);
            st.wake = None;
            if let Some(tm) = st.thread_mgr.take() {
                // SAFETY: undoes the advises of ActivateEx.
                unsafe {
                    if let Ok(km) = tm.cast::<ITfKeystrokeMgr>() {
                        let _ = km.UnadviseKeyEventSink(st.client);
                    }
                    if let Ok(src) = tm.cast::<ITfSource>() {
                        let _ = src.UnadviseSink(st.thread_sink);
                    }
                    if let (Some(i), Ok(lb)) = (st.indicator.take(), tm.cast::<ITfLangBarItemMgr>()) {
                        let _ = lb.RemoveItem(&i.to_interface::<ITfLangBarItemButton>());
                    }
                    if let Some(src) = st.openclose.take().and_then(|c| c.cast::<ITfSource>().ok()) {
                        let _ = src.UnadviseSink(st.openclose_sink);
                    }
                }
            }
            st.composition = None;
            st.context = None;
            st.field_context = None;
            Ok(())
        })
    }
}

impl ITfTextInputProcessorEx_Impl for TextService_Impl {
    fn ActivateEx(&self, ptim: Ref<ITfThreadMgr>, tid: u32, dwflags: u32) -> Result<()> {
        guarded(|| {
            let tm = ptim.ok()?.clone();
            // An app in an AppContainer never reads or writes the learned
            // files (before the engine opens; the whole process).
            if field::in_app_container() {
                fluentim_core::forbid_learning();
            }
            fluentim_core::sync_learning();
            // SAFETY: the thread manager of this thread.
            let focused = unsafe { tm.GetFocus() }.is_ok();
            if focused {
                start_engine();
            }
            let key_sink: ITfKeyEventSink = self.to_interface();
            let thread_sink: ITfThreadMgrEventSink = self.to_interface();
            // SAFETY: the thread manager of this thread and our own sinks.
            let (cookie, atoms) = unsafe {
                tm.cast::<ITfKeystrokeMgr>()?.AdviseKeyEventSink(tid, &key_sink, true)?;
                let cookie = tm.cast::<ITfSource>()?.AdviseSink(&ITfThreadMgrEventSink::IID, &thread_sink)?;
                let categories: ITfCategoryMgr = CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
                let mut atoms = [0u32; 3];
                for look in Look::ALL {
                    atoms[look.index()] = categories.RegisterGUID(&guid(look))?;
                }
                (cookie, atoms)
            };
            // The text service starts open, as its session does; the compartment
            // follows it, and a change of the compartment (the Kanji key)
            // switches the session.
            let openclose_sink: ITfCompartmentEventSink = self.to_interface();
            // SAFETY: the thread manager's compartment and our own sink.
            let (openclose, openclose_cookie) = unsafe {
                let c = tm.cast::<ITfCompartmentMgr>()?.GetCompartment(&GUID_COMPARTMENT_KEYBOARD_OPENCLOSE)?;
                c.SetValue(tid, &atom_variant(1))?;
                let cookie = c.cast::<ITfSource>()?.AdviseSink(&ITfCompartmentEventSink::IID, &openclose_sink)?;
                (c, cookie)
            };
            // The indicator in the taskbar; the text service works without it.
            let open = self.st.borrow().session.is_open();
            let indicator = Indicator::new(openclose.clone(), tid, open);
            // SAFETY: the thread manager's language bar and our own item.
            let added = unsafe {
                tm.cast::<ITfLangBarItemMgr>().and_then(|lb| lb.AddItem(&indicator.to_interface::<ITfLangBarItemButton>()))
            }
            .is_ok();
            let window = wake::Window::new(self.to_object())?;
            let hwnd = window.hwnd();
            let mut st = self.st.borrow_mut();
            st.openclose = Some(openclose);
            st.openclose_sink = openclose_cookie;
            st.session.set_notifier(Some(Box::new(move || wake::post(hwnd))));
            st.wake = Some(window);
            st.thread_mgr = Some(tm);
            st.client = tid;
            st.thread_sink = cookie;
            st.atoms = atoms;
            st.thread_flags = dwflags;
            st.field_context = None;
            st.program = field::program();
            st.focused = focused;
            st.indicator = added.then_some(indicator);
            Ok(())
        })
    }
}

impl ITfKeyEventSink_Impl for TextService_Impl {
    /// The text service gained or lost the keyboard foreground (another app
    /// took it, or this one got it back): the shared files are read and
    /// written, and the field is read again at the next key.
    fn OnSetFocus(&self, _fforeground: BOOL) -> Result<()> {
        guarded(|| {
            self.st.borrow_mut().field_context = None;
            fluentim_core::sync_learning();
            Ok(())
        })
    }

    fn OnTestKeyDown(&self, pic: Ref<ITfContext>, wparam: WPARAM, lparam: LPARAM) -> Result<BOOL> {
        guarded(|| {
            if let Some(ctx) = pic.as_ref() {
                self.read_field(ctx);
            }
            Ok(BOOL::from(self.input(wparam, lparam).is_some_and(|(_, take)| take)))
        })
    }

    fn OnTestKeyUp(&self, _pic: Ref<ITfContext>, _wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        Ok(BOOL(0))
    }

    fn OnKeyDown(&self, pic: Ref<ITfContext>, wparam: WPARAM, lparam: LPARAM) -> Result<BOOL> {
        guarded(|| {
            let Some((input, true)) = self.input(wparam, lparam) else {
                return Ok(BOOL(0));
            };
            let ctx = pic.ok()?.clone();
            self.read_field(&ctx);
            let result = {
                let mut st = self.st.borrow_mut();
                st.context = Some(ctx.clone());
                st.session.process_key(|_| input)
            };
            self.flush_to(Some(ctx), true)?;
            if result & RESULT_MODE_CHANGED != 0 {
                self.publish_open();
            }
            Ok(BOOL::from(result & RESULT_CONSUMED != 0))
        })
    }

    fn OnKeyUp(&self, _pic: Ref<ITfContext>, _wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        Ok(BOOL(0))
    }

    fn OnPreservedKey(&self, _pic: Ref<ITfContext>, _rguid: *const GUID) -> Result<BOOL> {
        Ok(BOOL(0))
    }
}

impl ITfThreadMgrEventSink_Impl for TextService_Impl {
    fn OnInitDocumentMgr(&self, _pdim: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnUninitDocumentMgr(&self, _pdim: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnSetFocus(&self, pdimfocus: Ref<ITfDocumentMgr>, _pdimprevfocus: Ref<ITfDocumentMgr>) -> Result<()> {
        guarded(|| {
            if !pdimfocus.is_null() {
                start_engine();
                self.st.borrow_mut().focused = true;
            }
            let r = self.commit_preedit(Cause::Focus);
            self.st.borrow_mut().field_context = None;
            fluentim_core::sync_learning();
            r
        })
    }

    fn OnPushContext(&self, _pic: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }

    fn OnPopContext(&self, _pic: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }
}

impl ITfCompartmentEventSink_Impl for TextService_Impl {
    fn OnChange(&self, rguid: *const GUID) -> Result<()> {
        guarded(|| {
            // SAFETY: TSF passes a valid GUID pointer.
            match unsafe { rguid.as_ref() } {
                Some(g) if *g == GUID_COMPARTMENT_KEYBOARD_OPENCLOSE => self.on_openclose(),
                _ => Ok(()),
            }
        })
    }
}

impl ITfCompositionSink_Impl for TextService_Impl {
    /// The application ended the composition (a click elsewhere, for example):
    /// the preedit is committed in place of what the composition shows.
    fn OnCompositionTerminated(&self, ecwrite: u32, pcomposition: Ref<ITfComposition>) -> Result<()> {
        guarded(|| {
            let ours = self.st.borrow_mut().composition.take();
            self.hide_candidates();
            let Some(composition) = ours else { return Ok(()) };
            let render = {
                let mut st = self.st.borrow_mut();
                st.session.commit_all();
                let _ = st.session.take_dirty();
                let commit = st.session.machine_mut().take_commit();
                Render { commit: commit.encode_utf16().collect(), ..Render::default() }
            };
            let c = pcomposition.ok().map(|c| c.clone()).unwrap_or(composition);
            // SAFETY: the write cookie TSF gives for this notification.
            unsafe {
                let range = c.GetRange()?;
                range.SetText(ecwrite, 0, &render.commit)?;
                if let Ok(ctx) = range.GetContext() {
                    if let Ok(p) = ctx.GetProperty(&GUID_PROP_ATTRIBUTE) {
                        let _ = p.Clear(ecwrite, &range);
                    }
                }
            }
            Ok(())
        })
    }
}

impl ITfDisplayAttributeProvider_Impl for TextService_Impl {
    fn EnumDisplayAttributeInfo(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        Ok(AttributeEnum::new())
    }

    fn GetDisplayAttributeInfo(&self, guid: *const GUID) -> Result<ITfDisplayAttributeInfo> {
        guarded(|| {
            // SAFETY: TSF passes a valid GUID pointer.
            let g = unsafe { guid.as_ref() }.ok_or(windows::Win32::Foundation::E_INVALIDARG)?;
            AttributeInfo::of(g).ok_or_else(|| windows::Win32::Foundation::E_INVALIDARG.into())
        })
    }
}

#[implement(ITfEditSession)]
struct EditSession {
    service: ComObject<TextService>,
    context: Sta<ITfContext>,
    render: Render,
}

impl ITfEditSession_Impl for EditSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        guarded(|| self.service.apply(ec, &self.context, &self.render))
    }
}
