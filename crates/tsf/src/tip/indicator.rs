//! The input mode indicator: a language bar button (`GUID_LBI_INPUTMODE`)
//! that Windows shows in the taskbar next to the language, "あ" while the
//! keyboard is open and "A" while it is closed. A left click toggles the
//! thread's open/close compartment, which the text service follows as it
//! follows the toggle keys. A right click shows a menu that opens the settings
//! app.
//!
//! The text service adds one per thread at activation, tells it every change
//! of the open state ([`Indicator::set_open`]) and removes it at deactivation.

use std::cell::{Cell, RefCell};

use windows::Win32::Foundation::{E_INVALIDARG, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateCompatibleDC, CreateDIBSection, CreateFontW,
    DIB_RGB_COLORS, DT_CENTER, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, GdiFlush,
    HGDIOBJ, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::System::Variant::VT_I4;
use windows::Win32::UI::TextServices::{
    GUID_LBI_INPUTMODE, ITfCompartment, ITfLangBarItem_Impl, ITfLangBarItemButton, ITfLangBarItemButton_Impl,
    ITfLangBarItemSink, ITfMenu, ITfSource, ITfSource_Impl, TF_LANGBARITEMINFO, TF_LBI_CLK_LEFT, TF_LBI_CLK_RIGHT, TF_LBI_ICON,
    TF_LBI_STYLE_BTN_BUTTON, TF_LBI_STYLE_SHOWNINTRAY, TF_LBI_TEXT, TF_LBI_TOOLTIP, TfLBIClick,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, GetSystemMetrics, HICON, ICONINFO, SM_CXSMICON};
use windows_core::{BOOL, BSTR, ComObject, GUID, HRESULT, IUnknown, Interface, Ref, Result, implement, w};

use super::service::atom_variant;
use super::sta::Sta;
use crate::guids::CLSID;
use crate::mode;

/// The cookie of the one sink an indicator takes.
const COOKIE: u32 = 1;
const CONNECT_E_NOCONNECTION: HRESULT = HRESULT(0x8004_0200_u32 as i32);
const CONNECT_E_ADVISELIMIT: HRESULT = HRESULT(0x8004_0201_u32 as i32);

struct State {
    open: Cell<bool>,
    sink: RefCell<Option<ITfLangBarItemSink>>,
    /// The thread's open/close compartment and the client id to set it with.
    openclose: ITfCompartment,
    client: u32,
}

#[implement(ITfLangBarItemButton, ITfSource)]
pub struct Indicator {
    st: Sta<State>,
}

impl Indicator {
    pub fn new(openclose: ITfCompartment, client: u32, open: bool) -> ComObject<Indicator> {
        super::object_created();
        ComObject::new(Indicator {
            st: Sta::new(State { open: Cell::new(open), sink: RefCell::new(None), openclose, client }),
        })
    }

    /// Shows `open` when it changed.
    pub fn set_open(&self, open: bool) {
        if self.st.open.replace(open) == open {
            return;
        }
        let sink = self.st.sink.borrow().clone();
        if let Some(s) = sink {
            // SAFETY: the sink TSF advised on this item.
            let _ = unsafe { s.OnUpdate(TF_LBI_ICON | TF_LBI_TEXT | TF_LBI_TOOLTIP) };
        }
    }
}

impl Drop for Indicator {
    fn drop(&mut self) {
        super::object_destroyed();
    }
}

fn bstr(s: &str) -> BSTR {
    BSTR::from(s)
}

/// The taskbar is light (dark text) when Windows says so; dark otherwise.
fn light_taskbar() -> bool {
    let mut value = 0u32;
    let mut size = 4u32;
    // SAFETY: a DWORD buffer and its size.
    let e = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut _),
            Some(&mut size),
        )
    };
    e.is_ok() && value != 0
}

/// An icon of `text`, the size of a small icon, in the taskbar's text colour.
fn icon(text: &str) -> Result<HICON> {
    // SAFETY: GDI objects created here and freed before returning (the icon
    // copies the bitmaps).
    unsafe {
        let n = GetSystemMetrics(SM_CXSMICON).max(16);
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: n,
            biHeight: -n,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let color = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let dc = CreateCompatibleDC(None);
        let old = SelectObject(dc, HGDIOBJ(color.0));
        let font = CreateFontW(-(n * 7 / 8), 0, 0, 0, 600, 0, 0, 0, Default::default(), Default::default(),
            Default::default(), Default::default(), 0, w!("Yu Gothic UI"));
        let old_font = SelectObject(dc, HGDIOBJ(font.0));
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, windows::Win32::Foundation::COLORREF(0x00ff_ffff));
        let mut rect = RECT { left: 0, top: 0, right: n, bottom: n };
        let mut units: Vec<u16> = text.encode_utf16().collect();
        DrawTextW(dc, &mut units, &mut rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        let _ = GdiFlush();
        let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (n * n) as usize);
        mode::tint(pixels, if light_taskbar() { 0x000000 } else { 0xffffff });
        SelectObject(dc, old_font);
        let _ = DeleteObject(HGDIOBJ(font.0));
        SelectObject(dc, old);
        let _ = DeleteDC(dc);
        let mask = CreateBitmap(n, n, 1, 1, None);
        let made = CreateIconIndirect(&ICONINFO { fIcon: BOOL(1), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color });
        let _ = DeleteObject(HGDIOBJ(mask.0));
        let _ = DeleteObject(HGDIOBJ(color.0));
        made
    }
}

impl ITfLangBarItem_Impl for Indicator_Impl {
    fn GetInfo(&self, pinfo: *mut TF_LANGBARITEMINFO) -> Result<()> {
        let mut info = TF_LANGBARITEMINFO {
            clsidService: CLSID,
            guidItem: GUID_LBI_INPUTMODE,
            dwStyle: TF_LBI_STYLE_BTN_BUTTON | TF_LBI_STYLE_SHOWNINTRAY,
            ulSort: 0,
            szDescription: [0; 32],
        };
        for (d, u) in info.szDescription.iter_mut().zip("fluentim 入力モード".encode_utf16()) {
            *d = u;
        }
        // SAFETY: TSF passes a buffer for one TF_LANGBARITEMINFO.
        unsafe { pinfo.as_mut() }.map(|p| *p = info).ok_or_else(|| E_INVALIDARG.into())
    }

    fn GetStatus(&self) -> Result<u32> {
        Ok(0)
    }

    fn Show(&self, _fshow: BOOL) -> Result<()> {
        Ok(())
    }

    fn GetTooltipString(&self) -> Result<BSTR> {
        Ok(bstr(mode::tooltip(self.st.open.get())))
    }
}

impl ITfLangBarItemButton_Impl for Indicator_Impl {
    fn OnClick(&self, click: TfLBIClick, pt: &POINT, _prcarea: *const RECT) -> Result<()> {
        if click == TF_LBI_CLK_RIGHT {
            return super::settings::menu(*pt);
        }
        if click != TF_LBI_CLK_LEFT {
            return Ok(());
        }
        let st = &self.st;
        // SAFETY: the thread's compartment; a VT_I4 holds lVal.
        unsafe {
            let v = st.openclose.GetValue()?;
            let inner = &v.Anonymous.Anonymous;
            let open = inner.vt == VT_I4 && inner.Anonymous.lVal != 0;
            st.openclose.SetValue(st.client, &atom_variant(!open as u32))?;
        }
        Ok(())
    }

    fn InitMenu(&self, _pmenu: Ref<ITfMenu>) -> Result<()> {
        Ok(())
    }

    fn OnMenuSelect(&self, _wid: u32) -> Result<()> {
        Ok(())
    }

    fn GetIcon(&self) -> Result<HICON> {
        icon(mode::letter(self.st.open.get()))
    }

    fn GetText(&self) -> Result<BSTR> {
        Ok(bstr(mode::letter(self.st.open.get())))
    }
}

impl ITfSource_Impl for Indicator_Impl {
    fn AdviseSink(&self, riid: *const GUID, punk: Ref<IUnknown>) -> Result<u32> {
        // SAFETY: TSF passes a valid IID pointer.
        if unsafe { riid.as_ref() } != Some(&ITfLangBarItemSink::IID) {
            return Err(CONNECT_E_NOCONNECTION.into());
        }
        let mut sink = self.st.sink.borrow_mut();
        if sink.is_some() {
            return Err(CONNECT_E_ADVISELIMIT.into());
        }
        *sink = Some(punk.ok()?.cast::<ITfLangBarItemSink>()?);
        Ok(COOKIE)
    }

    fn UnadviseSink(&self, dwcookie: u32) -> Result<()> {
        if dwcookie != COOKIE || self.st.sink.borrow_mut().take().is_none() {
            return Err(CONNECT_E_NOCONNECTION.into());
        }
        Ok(())
    }
}
