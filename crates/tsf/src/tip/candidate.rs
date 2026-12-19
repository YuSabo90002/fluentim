//! The candidate window of candidate mode.
//!
//! - [`CandidateUi`] is the `ITfCandidateListUIElement` behind the window:
//!   the text service hands it to the thread's `ITfUIElementMgr`
//!   (`BeginUIElement`, `UpdateUIElement`, `EndUIElement`). An application
//!   that draws candidates itself answers that the text service must not
//!   show its own window (and can say so again through `Show`); it then
//!   reads the candidates from the element.
//! - [`Popup`] owns the element and the window: an owned, inactive, topmost
//!   tool window of this thread (it never takes the focus: a click selects a
//!   candidate and the application keeps the keyboard). It goes under the
//!   target of candidate mode, or above it when there is no room below.
//! - What it shows is [`CandidateView`]: the reading of the selected
//!   candidate's range (and the page when there is more than one), then the
//!   rows of the page holding the selected candidate, without labels, the
//!   selected one highlighted.
//! - UI Automation sees the window as a list with the AutomationId
//!   `IME_Candidate_Window` (what screen readers look for); its name is the
//!   selected candidate.

use std::cell::{Cell, RefCell};
use std::mem::ManuallyDrop;
use std::sync::Once;

use windows::Win32::Foundation::{E_FAIL, E_INVALIDARG, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWFRAME, COLOR_WINDOWTEXT,
    ClientToScreen, CreateFontIndirectW, DeleteObject, EndPaint, FillRect, FrameRect, GetDC, GetMonitorInfoW,
    GetSysColor, GetSysColorBrush, GetTextExtentPoint32W, GetTextMetricsW, HDC, HFONT, HGDIOBJ, InvalidateRect,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect, PAINTSTRUCT, ReleaseDC, SelectObject, SetBkMode,
    SetTextColor, TEXTMETRICW, TRANSPARENT, TextOutW,
};
use windows::Win32::System::Variant::{VARIANT, VT_BSTR, VT_I4};
use windows::Win32::UI::Accessibility::{
    IRawElementProviderSimple, IRawElementProviderSimple_Impl, ProviderOptions, ProviderOptions_ServerSideProvider,
    ProviderOptions_UseComThreading, UIA_AutomationIdPropertyId, UIA_ControlTypePropertyId, UIA_ListControlTypeId,
    UIA_PATTERN_ID, UIA_PROPERTY_ID, UiaHostProviderFromHwnd, UiaReturnRawElementProvider, UiaRootObjectId,
};
use windows::Win32::UI::TextServices::{
    ITfCandidateListUIElement, ITfCandidateListUIElement_Impl, ITfDocumentMgr, ITfThreadMgr, ITfUIElement,
    ITfUIElement_Impl, ITfUIElementMgr, TF_CLUIE_COUNT, TF_CLUIE_CURRENTPAGE, TF_CLUIE_DOCUMENTMGR,
    TF_CLUIE_PAGEINDEX, TF_CLUIE_SELECTION, TF_CLUIE_STRING,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GUITHREADINFO, GWLP_HWNDPARENT, GetGUIThreadInfo, GetWindowRect,
    HWND_TOPMOST, MA_NOACTIVATE, NONCLIENTMETRICSW, RegisterClassW, SPI_GETNONCLIENTMETRICS, SWP_HIDEWINDOW,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SetWindowLongPtrW, SetWindowPos, SetWindowTextW, SystemParametersInfoW, WM_GETOBJECT,
    WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_PAINT, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows_core::{BOOL, BSTR, ComObject, GUID, HSTRING, IUnknown, Interface, Result, implement, w};

use super::service::TextService;
use super::sta::Sta;
use crate::candidates::CandidateView;
use crate::guids;

const CLASS: windows_core::PCWSTR = w!("fluentim.candidate");
const AUTOMATION_ID: &str = "IME_Candidate_Window";

struct UiState {
    view: CandidateView,
    /// The text service may show its own window (the application's answer
    /// to `BeginUIElement`, then to `Show`).
    show: bool,
    doc: Option<ITfDocumentMgr>,
    /// `TF_CLUIE_*` changed since the application last asked.
    flags: u32,
    /// The window (0 before it is created).
    hwnd: isize,
}

#[implement(ITfCandidateListUIElement)]
pub struct CandidateUi {
    st: Sta<RefCell<UiState>>,
}

impl CandidateUi {
    fn new() -> CandidateUi {
        CandidateUi {
            st: Sta::new(RefCell::new(UiState {
                view: CandidateView::default(),
                show: true,
                doc: None,
                flags: 0,
                hwnd: 0,
            })),
        }
    }
}

impl ITfUIElement_Impl for CandidateUi_Impl {
    fn GetDescription(&self) -> Result<BSTR> {
        Ok(BSTR::from("候補"))
    }

    fn GetGUID(&self) -> Result<GUID> {
        Ok(guids::CANDIDATE_UI)
    }

    fn Show(&self, bshow: BOOL) -> Result<()> {
        let hwnd = {
            let mut st = self.st.borrow_mut();
            st.show = bshow.as_bool();
            (!st.show).then_some(st.hwnd)
        };
        if let Some(h) = hwnd.filter(|&h| h != 0) {
            hide_window(h);
        }
        Ok(())
    }

    fn IsShown(&self) -> Result<BOOL> {
        Ok(BOOL::from(self.st.borrow().show))
    }
}

impl ITfCandidateListUIElement_Impl for CandidateUi_Impl {
    fn GetUpdatedFlags(&self) -> Result<u32> {
        Ok(std::mem::take(&mut self.st.borrow_mut().flags))
    }

    fn GetDocumentMgr(&self) -> Result<ITfDocumentMgr> {
        self.st.borrow().doc.clone().ok_or_else(|| E_FAIL.into())
    }

    fn GetCount(&self) -> Result<u32> {
        Ok(self.st.borrow().view.items.len() as u32)
    }

    fn GetSelection(&self) -> Result<u32> {
        Ok(self.st.borrow().view.cursor as u32)
    }

    fn GetString(&self, uindex: u32) -> Result<BSTR> {
        let st = self.st.borrow();
        let item = st.view.items.get(uindex as usize).ok_or(windows_core::Error::from(E_INVALIDARG))?;
        Ok(BSTR::from(item.as_str()))
    }

    fn GetPageIndex(&self, pindex: *mut u32, usize: u32, pupagecnt: *mut u32) -> Result<()> {
        if pupagecnt.is_null() {
            return Err(E_INVALIDARG.into());
        }
        let starts = self.st.borrow().view.page_starts();
        // SAFETY: TSF passes a writable count and, when not null, `usize` slots.
        unsafe {
            *pupagecnt = starts.len() as u32;
            if !pindex.is_null() {
                for (i, s) in starts.iter().take(usize as usize).enumerate() {
                    *pindex.add(i) = *s;
                }
            }
        }
        Ok(())
    }

    fn SetPageIndex(&self, _pindex: *const u32, _upagecnt: u32) -> Result<()> {
        // The pages are fixed (PAGE_SIZE rows each, as in fcitx5).
        Ok(())
    }

    fn GetCurrentPage(&self) -> Result<u32> {
        Ok(self.st.borrow().view.page() as u32)
    }
}

/// Where the window goes: the screen rectangle of the target (`None` when the
/// application has no layout for it), the window of the document (the owner)
/// and its document manager.
pub struct Placement {
    pub anchor: Option<RECT>,
    pub owner: isize,
    pub doc: Option<ITfDocumentMgr>,
}

/// The candidate window of one text service.
pub struct Popup {
    ui: ComObject<CandidateUi>,
    /// The id from `BeginUIElement` while the list is shown.
    id: Option<u32>,
    window: Option<Window>,
}

impl Popup {
    pub fn new() -> Popup {
        Popup { ui: ComObject::new(CandidateUi::new()), id: None, window: None }
    }

    /// Shows `view` (a new list, or a change of the shown one).
    pub fn show(&mut self, tm: Option<&ITfThreadMgr>, service: &ComObject<TextService>, view: CandidateView, place: Placement) {
        {
            let mut st = self.ui.st.borrow_mut();
            let mut flags = TF_CLUIE_SELECTION | TF_CLUIE_CURRENTPAGE;
            if st.view.items != view.items || self.id.is_none() {
                flags |= TF_CLUIE_COUNT | TF_CLUIE_STRING | TF_CLUIE_PAGEINDEX;
            }
            if self.id.is_none() {
                flags |= TF_CLUIE_DOCUMENTMGR;
            }
            st.flags |= flags;
            st.view = view;
            st.doc = place.doc.clone();
        }
        let mgr = tm.and_then(|t| t.cast::<ITfUIElementMgr>().ok());
        match (self.id, mgr) {
            (Some(id), Some(m)) => {
                // SAFETY: the element manager of this thread and our id.
                let _ = unsafe { m.UpdateUIElement(id) };
            }
            (None, Some(m)) => {
                let list: ITfCandidateListUIElement = self.ui.to_interface();
                let Ok(element) = list.cast::<ITfUIElement>() else { return };
                let mut show = BOOL(1);
                let mut id = 0u32;
                // SAFETY: our element and out pointers we own.
                match unsafe { m.BeginUIElement(&element, &mut show, &mut id) } {
                    Ok(()) => {
                        self.id = Some(id);
                        self.ui.st.borrow_mut().show = show.as_bool();
                    }
                    Err(_) => self.ui.st.borrow_mut().show = true,
                }
            }
            _ => self.ui.st.borrow_mut().show = true,
        }
        if !self.ui.st.borrow().show {
            if let Some(w) = &self.window {
                hide_window(w.hwnd);
            }
            return;
        }
        if self.window.is_none() {
            match Window::new(place.owner, self.ui.clone(), service.clone()) {
                Ok(w) => {
                    self.ui.st.borrow_mut().hwnd = w.hwnd;
                    self.window = Some(w);
                }
                Err(_) => return,
            }
        }
        if let Some(w) = &self.window {
            let view = self.ui.st.borrow().view.clone();
            w.place(&view, place.anchor, place.owner);
        }
    }

    /// Hides the window and ends the element (nothing happens when hidden).
    pub fn hide(&mut self, tm: Option<&ITfThreadMgr>) {
        if let Some(w) = &self.window {
            hide_window(w.hwnd);
        }
        if let Some(id) = self.id.take()
            && let Some(m) = tm.and_then(|t| t.cast::<ITfUIElementMgr>().ok())
        {
            // SAFETY: the element manager of this thread and our id.
            let _ = unsafe { m.EndUIElement(id) };
        }
        let mut st = self.ui.st.borrow_mut();
        st.view = CandidateView::default();
        st.doc = None;
    }

    /// Hides everything and destroys the window (deactivation).
    pub fn close(&mut self, tm: Option<&ITfThreadMgr>) {
        self.hide(tm);
        self.ui.st.borrow_mut().hwnd = 0;
        self.window = None;
    }
}

fn hide_window(hwnd: isize) {
    // SAFETY: a window of this thread.
    unsafe {
        let _ = SetWindowPos(
            HWND(hwnd as _),
            None,
            0,
            0,
            0,
            0,
            SWP_HIDEWINDOW | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
    }
}

/// The window's own layout, from the last placement (for painting and clicks).
#[derive(Clone, Copy, Default)]
struct Metrics {
    pad: i32,
    line: i32,
    text: i32,
}

struct Entry {
    hwnd: isize,
    ui: ComObject<CandidateUi>,
    service: ComObject<TextService>,
    metrics: Cell<Metrics>,
}

thread_local! {
    /// The candidate windows of this thread.
    static WINDOWS: RefCell<Vec<std::rc::Rc<Entry>>> = const { RefCell::new(Vec::new()) };
}

fn entry(hwnd: isize) -> Option<std::rc::Rc<Entry>> {
    WINDOWS.with(|w| w.borrow().iter().find(|e| e.hwnd == hwnd).cloned())
}

struct Window {
    hwnd: isize,
    owner: Cell<isize>,
}

impl Window {
    fn new(owner: isize, ui: ComObject<CandidateUi>, service: ComObject<TextService>) -> Result<Window> {
        static CLASS_ONCE: Once = Once::new();
        CLASS_ONCE.call_once(|| {
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: super::instance().into(),
                lpszClassName: CLASS,
                ..Default::default()
            };
            // SAFETY: a class structure with a static name and procedure.
            unsafe { RegisterClassW(&class) };
        });
        // SAFETY: the class registered above; an owned popup that never activates.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                CLASS,
                w!(""),
                WS_POPUP,
                0,
                0,
                0,
                0,
                (owner != 0).then_some(HWND(owner as _)),
                None,
                Some(super::instance().into()),
                None,
            )?
        };
        let key = hwnd.0 as isize;
        WINDOWS.with(|w| {
            w.borrow_mut().push(std::rc::Rc::new(Entry { hwnd: key, ui, service, metrics: Cell::default() }))
        });
        Ok(Window { hwnd: key, owner: Cell::new(owner) })
    }

    /// Sizes the window for `view`, puts it under `anchor` and shows it.
    fn place(&self, view: &CandidateView, anchor: Option<RECT>, owner: isize) {
        let hwnd = HWND(self.hwnd as _);
        if owner != self.owner.get() {
            // SAFETY: changes the owner of our own popup.
            unsafe { SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner) };
            self.owner.set(owner);
        }
        let selected: HSTRING = view.items.get(view.cursor).map(String::as_str).unwrap_or("").into();
        // SAFETY: our window; the name UI Automation reads.
        let _ = unsafe { SetWindowTextW(hwnd, &selected) };
        let (w, h, metrics) = measure(hwnd, view);
        if let Some(e) = entry(self.hwnd) {
            e.metrics.set(metrics);
        }
        let anchor = anchor.filter(|r| r.right > r.left || r.bottom > r.top).or_else(|| fallback_anchor(owner));
        let Some(a) = anchor else { return };
        // SAFETY: plain queries and our window.
        unsafe {
            let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let work = if GetMonitorInfoW(MonitorFromRect(&a, MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() {
                mi.rcWork
            } else {
                RECT { left: a.left, top: a.top, right: a.left + w, bottom: a.bottom + h + 2 }
            };
            let x = a.left.min(work.right - w).max(work.left);
            let mut y = a.bottom + 2;
            if y + h > work.bottom {
                y = a.top - h - 2;
            }
            let y = y.max(work.top);
            let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            let _ = InvalidateRect(Some(hwnd), None, true);
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let key = self.hwnd;
        // Take the entry out first and drop it after the list is released.
        let removed = WINDOWS.with(|w| {
            let mut w = w.borrow_mut();
            w.iter().position(|e| e.hwnd == key).map(|i| w.remove(i))
        });
        drop(removed);
        // SAFETY: the window created in `new` on this thread; disconnects the
        // UI Automation providers handed out for it first.
        unsafe {
            let h = HWND(key as _);
            UiaReturnRawElementProvider(h, WPARAM(0), LPARAM(0), None::<&IRawElementProviderSimple>);
            let _ = DestroyWindow(h);
        }
    }
}

/// Where the target is when the application gives no layout: the caret of
/// the thread, else the bottom left of the document's window.
fn fallback_anchor(owner: isize) -> Option<RECT> {
    // SAFETY: plain queries of this thread's state.
    unsafe {
        let mut gui = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        if GetGUIThreadInfo(0, &mut gui).is_ok() && !gui.hwndCaret.is_invalid() {
            let r = gui.rcCaret;
            let mut tl = POINT { x: r.left, y: r.top };
            let mut br = POINT { x: r.right, y: r.bottom };
            if ClientToScreen(gui.hwndCaret, &mut tl).as_bool() && ClientToScreen(gui.hwndCaret, &mut br).as_bool() {
                return Some(RECT { left: tl.x, top: tl.y, right: br.x.max(tl.x + 1), bottom: br.y });
            }
        }
        if owner != 0 {
            let mut r = RECT::default();
            if GetWindowRect(HWND(owner as _), &mut r).is_ok() {
                return Some(RECT { left: r.left, top: r.bottom - 1, right: r.left + 1, bottom: r.bottom });
            }
        }
    }
    None
}

/// The font: the message font, a quarter larger, with a Japanese face.
fn font() -> HFONT {
    let mut m = NONCLIENTMETRICSW { cbSize: size_of::<NONCLIENTMETRICSW>() as u32, ..Default::default() };
    // SAFETY: a structure of the size given.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            m.cbSize,
            Some(&mut m as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok();
    let mut lf = m.lfMessageFont;
    lf.lfHeight = if ok && lf.lfHeight != 0 { lf.lfHeight * 5 / 4 } else { -20 };
    let face: Vec<u16> = "Yu Gothic UI".encode_utf16().collect();
    lf.lfFaceName = [0; 32];
    lf.lfFaceName[..face.len()].copy_from_slice(&face);
    // SAFETY: a filled LOGFONTW.
    unsafe { CreateFontIndirectW(&lf) }
}

/// Runs `f` with the font selected into `hdc`.
fn with_font<T>(hdc: HDC, f: impl FnOnce() -> T) -> T {
    let font = font();
    // SAFETY: our font into a DC we hold; restored and deleted after `f`.
    unsafe {
        let old = SelectObject(hdc, HGDIOBJ(font.0));
        let r = f();
        SelectObject(hdc, old);
        let _ = DeleteObject(HGDIOBJ(font.0));
        r
    }
}

fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// The window size for `view` and its layout.
fn measure(hwnd: HWND, view: &CandidateView) -> (i32, i32, Metrics) {
    // SAFETY: the DC of our window, released below.
    let hdc = unsafe { GetDC(Some(hwnd)) };
    let (width, text) = with_font(hdc, || {
        let mut tm = TEXTMETRICW::default();
        // SAFETY: the DC with our font.
        unsafe {
            let _ = GetTextMetricsW(hdc, &mut tm);
        }
        let mut width = 0;
        let lines = std::iter::once(view.header()).chain(view.page_items().map(|i| view.items[i].clone()));
        for s in lines {
            let mut size = SIZE::default();
            // SAFETY: the DC with our font.
            unsafe {
                let _ = GetTextExtentPoint32W(hdc, &utf16(&s), &mut size);
            }
            width = width.max(size.cx);
        }
        (width, tm.tmHeight.max(1))
    });
    // SAFETY: the DC from GetDC above.
    unsafe { ReleaseDC(Some(hwnd), hdc) };
    let pad = (text / 4).max(2);
    let line = text + text / 3;
    let rows = view.page_items().len() as i32 + 1;
    let w = (width + 4 * pad).max(text * 5);
    let h = rows * line + 2 * pad;
    (w, h, Metrics { pad, line, text })
}

fn paint(hwnd: HWND, e: &Entry) {
    let view = e.ui.st.borrow().view.clone();
    let m = e.metrics.get();
    let mut ps = PAINTSTRUCT::default();
    // SAFETY: WM_PAINT of our window; every GDI object is ours or a system brush.
    unsafe {
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut client = RECT::default();
        let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut client);
        FillRect(hdc, &client, GetSysColorBrush(COLOR_WINDOW));
        with_font(hdc, || {
            SetBkMode(hdc, TRANSPARENT);
            let offset = (m.line - m.text) / 2;
            SetTextColor(hdc, windows::Win32::Foundation::COLORREF(GetSysColor(COLOR_GRAYTEXT)));
            let _ = TextOutW(hdc, 2 * m.pad, m.pad + offset, &utf16(&view.header()));
            for (row, i) in view.page_items().enumerate() {
                let top = m.pad + m.line * (row as i32 + 1);
                let color = if i == view.cursor {
                    let r = RECT { left: m.pad, top, right: client.right - m.pad, bottom: top + m.line };
                    FillRect(hdc, &r, GetSysColorBrush(COLOR_HIGHLIGHT));
                    COLOR_HIGHLIGHTTEXT
                } else {
                    COLOR_WINDOWTEXT
                };
                SetTextColor(hdc, windows::Win32::Foundation::COLORREF(GetSysColor(color)));
                let _ = TextOutW(hdc, 2 * m.pad, top + offset, &utf16(&view.items[i]));
            }
        });
        FrameRect(hdc, &client, GetSysColorBrush(COLOR_WINDOWFRAME));
        let _ = EndPaint(hwnd, &ps);
    }
}

/// The candidate under a click at `y` (client coordinates).
fn clicked(e: &Entry, y: i32) -> Option<usize> {
    let m = e.metrics.get();
    if m.line <= 0 || y < m.pad + m.line {
        return None;
    }
    let row = ((y - m.pad) / m.line - 1) as usize;
    e.ui.st.borrow().view.item_at_row(row)
}

extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let key = hwnd.0 as isize;
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_PAINT => {
            if let Some(e) = entry(key) {
                let _ = super::guard::guarded(|| {
                    paint(hwnd, &e);
                    Ok(())
                });
                return LRESULT(0);
            }
        }
        WM_LBUTTONUP => {
            if let Some(e) = entry(key) {
                let y = ((lparam.0 >> 16) & 0xffff) as u16 as i16 as i32;
                if let Some(i) = clicked(&e, y) {
                    let service = e.service.clone();
                    drop(e);
                    service.on_candidate_click(i);
                }
                return LRESULT(0);
            }
        }
        WM_GETOBJECT if lparam.0 as i32 == UiaRootObjectId => {
            let provider: IRawElementProviderSimple = UiaProvider { hwnd: key }.into();
            // SAFETY: answers WM_GETOBJECT of our window with our provider.
            return unsafe { UiaReturnRawElementProvider(hwnd, wparam, lparam, &provider) };
        }
        _ => {}
    }
    // SAFETY: the default procedure for everything else.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// UI Automation: the window is a list named by its window text (the
/// selected candidate) with the AutomationId screen readers look for.
#[implement(IRawElementProviderSimple)]
struct UiaProvider {
    hwnd: isize,
}

fn bstr_variant(s: &str) -> VARIANT {
    let mut v = VARIANT::default();
    // SAFETY: a VT_BSTR variant owns its BSTR (the caller frees it).
    unsafe {
        let inner = &mut *v.Anonymous.Anonymous;
        inner.vt = VT_BSTR;
        inner.Anonymous.bstrVal = ManuallyDrop::new(BSTR::from(s));
    }
    v
}

fn i4_variant(n: i32) -> VARIANT {
    let mut v = VARIANT::default();
    // SAFETY: a VT_I4 variant holds its value in lVal.
    unsafe {
        let inner = &mut *v.Anonymous.Anonymous;
        inner.vt = VT_I4;
        inner.Anonymous.lVal = n;
    }
    v
}

impl IRawElementProviderSimple_Impl for UiaProvider_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(ProviderOptions(ProviderOptions_ServerSideProvider.0 | ProviderOptions_UseComThreading.0))
    }

    fn GetPatternProvider(&self, _patternid: UIA_PATTERN_ID) -> Result<IUnknown> {
        // No pattern: a null provider with S_OK.
        Err(windows_core::Error::empty())
    }

    fn GetPropertyValue(&self, propertyid: UIA_PROPERTY_ID) -> Result<VARIANT> {
        // Everything else comes from the host (the window: its text is the name).
        Ok(if propertyid == UIA_AutomationIdPropertyId {
            bstr_variant(AUTOMATION_ID)
        } else if propertyid == UIA_ControlTypePropertyId {
            i4_variant(UIA_ListControlTypeId.0)
        } else {
            VARIANT::default()
        })
    }

    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        // SAFETY: our window handle.
        unsafe { UiaHostProviderFromHwnd(HWND(self.hwnd as _)) }
    }
}
