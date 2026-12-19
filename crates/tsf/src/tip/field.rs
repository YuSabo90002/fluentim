//! Reading the facts of [`crate::field`] from TSF and Win32: the focused
//! context's compartments and input scopes, its window, the process's
//! executable and whether it runs in an AppContainer.

use std::cell::RefCell;

use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TokenIsAppContainer};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::System::Variant::{VT_I4, VT_UNKNOWN};
use windows::Win32::UI::TextServices::{
    GUID_COMPARTMENT_EMPTYCONTEXT, GUID_COMPARTMENT_KEYBOARD_DISABLED, GUID_PROP_INPUTSCOPE, ITfCompartmentMgr,
    ITfContext, ITfEditSession, ITfEditSession_Impl, ITfInputScope, InputScope, TF_DEFAULT_SELECTION, TF_ES_READ,
    TF_ES_SYNC, TF_SELECTION,
};
use windows::Win32::UI::WindowsAndMessaging::{ES_PASSWORD, GWL_STYLE, GetClassNameW, GetWindowLongW};
use windows_core::{ComObject, GUID, Interface, IUnknown, Result, implement};

use super::guard::guarded;
use super::sta::Sta;
use crate::field::Facts;

/// The facts of `ctx` (`None`: no focused context), activated with
/// `thread_flags`; `client` is the text service's client id. A fact that
/// cannot be read counts as absent, except the input scopes: a context whose
/// edit session for reading them fails is treated as a secret one.
pub fn facts(client: u32, ctx: Option<&ITfContext>, thread_flags: u32) -> Facts {
    let Some(ctx) = ctx else { return Facts { thread_flags, ..Facts::default() } };
    Facts {
        context: true,
        keyboard_disabled: compartment(ctx, &GUID_COMPARTMENT_KEYBOARD_DISABLED),
        empty_context: compartment(ctx, &GUID_COMPARTMENT_EMPTYCONTEXT),
        scopes: scopes(client, ctx).unwrap_or_else(|| vec![crate::field::SECRET_SCOPES[0]]),
        password_edit: password_edit(ctx),
        thread_flags,
    }
}

/// Whether the context's compartment `id` holds a nonzero number.
fn compartment(ctx: &ITfContext, id: &GUID) -> bool {
    // SAFETY: a context of this thread; a VT_I4 holds lVal.
    unsafe {
        let Ok(c) = ctx.cast::<ITfCompartmentMgr>().and_then(|m| m.GetCompartment(id)) else { return false };
        let Ok(v) = c.GetValue() else { return false };
        let inner = &v.Anonymous.Anonymous;
        inner.vt == VT_I4 && inner.Anonymous.lVal != 0
    }
}

/// Whether the context's window is an `Edit` control with `ES_PASSWORD`.
fn password_edit(ctx: &ITfContext) -> bool {
    // SAFETY: a context of this thread; the window handle is only queried.
    unsafe {
        let Ok(hwnd) = ctx.GetActiveView().and_then(|v| v.GetWnd()) else { return false };
        if hwnd == HWND::default() {
            return false;
        }
        let mut name = [0u16; 16];
        let n = GetClassNameW(hwnd, &mut name) as usize;
        let edit = String::from_utf16_lossy(&name[..n.min(name.len())]).eq_ignore_ascii_case("edit");
        edit && GetWindowLongW(hwnd, GWL_STYLE) as u32 & ES_PASSWORD as u32 != 0
    }
}

/// The input scopes at the context's selection, read in a synchronous
/// read-only edit session (`None`: the session failed). An application that
/// gives no input scope property, or no value for it, has no scopes.
fn scopes(client: u32, ctx: &ITfContext) -> Option<Vec<i32>> {
    let session = ComObject::new(ScopeSession { context: Sta::new(ctx.clone()), found: Sta::new(RefCell::new(None)) });
    let s: ITfEditSession = session.to_interface();
    // SAFETY: a context of this thread and an edit session object.
    let done = unsafe { ctx.RequestEditSession(client, &s, TF_ES_READ | TF_ES_SYNC) };
    match done {
        Ok(hr) if hr.is_ok() => session.found.borrow_mut().take(),
        _ => None,
    }
}

#[implement(ITfEditSession)]
struct ScopeSession {
    context: Sta<ITfContext>,
    found: Sta<RefCell<Option<Vec<i32>>>>,
}

impl ITfEditSession_Impl for ScopeSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        guarded(|| {
            // SAFETY: the read cookie TSF gives for this session, on its thread.
            let scopes = unsafe { read_scopes(ec, &self.context)? };
            *self.found.borrow_mut() = Some(scopes);
            Ok(())
        })
    }
}

unsafe fn read_scopes(ec: u32, ctx: &ITfContext) -> Result<Vec<i32>> {
    unsafe {
        let mut sel = [TF_SELECTION::default()];
        let mut fetched = 0;
        ctx.GetSelection(ec, TF_DEFAULT_SELECTION, &mut sel, &mut fetched)?;
        let range = std::mem::ManuallyDrop::into_inner(std::mem::take(&mut sel[0].range));
        let Some(range) = range.filter(|_| fetched == 1) else { return Ok(Vec::new()) };
        // The input scope is the application's property; an application
        // that gives none, or no value for it (Notepad: E_FAIL), has no
        // scopes.
        let Ok(prop) = ctx.GetAppProperty(&GUID_PROP_INPUTSCOPE) else { return Ok(Vec::new()) };
        let Ok(v) = prop.GetValue(ec, &range) else { return Ok(Vec::new()) };
        let inner = &v.Anonymous.Anonymous;
        if inner.vt != VT_UNKNOWN {
            return Ok(Vec::new());
        }
        let Some(unknown): Option<&IUnknown> = inner.Anonymous.punkVal.as_ref() else { return Ok(Vec::new()) };
        let scope: ITfInputScope = unknown.cast()?;
        let mut list: *mut InputScope = std::ptr::null_mut();
        let mut count = 0u32;
        scope.GetInputScopes(&mut list, &mut count)?;
        let found = if list.is_null() {
            Vec::new()
        } else {
            let v = std::slice::from_raw_parts(list, count as usize).iter().map(|s| s.0).collect();
            CoTaskMemFree(Some(list as *const _));
            v
        };
        Ok(found)
    }
}

/// The path of the process's executable (empty when it cannot be read).
pub fn program() -> String {
    let mut buf = vec![0u16; 1024];
    loop {
        // SAFETY: our own buffer; no module handle means the executable.
        let n = unsafe { GetModuleFileNameW(None, &mut buf) } as usize;
        if n == 0 {
            return String::new();
        }
        if n < buf.len() {
            return String::from_utf16_lossy(&buf[..n]);
        }
        if buf.len() >= 32 * 1024 {
            return String::new();
        }
        buf.resize(buf.len() * 2, 0);
    }
}

/// Whether the process runs in an AppContainer (its token says so; a token
/// that cannot be read counts as one).
pub fn in_app_container() -> bool {
    // SAFETY: our own process token, closed below; a u32 out value.
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return true;
        }
        let mut is = 0u32;
        let mut len = 0u32;
        let r = GetTokenInformation(
            token,
            TokenIsAppContainer,
            Some(&mut is as *mut u32 as *mut _),
            std::mem::size_of::<u32>() as u32,
            &mut len,
        );
        let _ = CloseHandle(token);
        r.is_err() || is != 0
    }
}
