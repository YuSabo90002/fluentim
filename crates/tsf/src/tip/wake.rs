//! A message-only window per active text service: the worker thread posts to
//! it when a judgment is ready, and its window procedure (on the text
//! service's own thread) applies the judgment.

use std::cell::RefCell;
use std::sync::Once;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_MESSAGE, PostMessageW, RegisterClassW, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_APP, WNDCLASSW,
};
use windows_core::{ComObject, Result, w};

use super::service::TextService;

const CLASS: windows_core::PCWSTR = w!("fluentim.wake");
const WM_WAKE: u32 = WM_APP + 1;

thread_local! {
    /// The text services of this thread by their window.
    static SERVICES: RefCell<Vec<(isize, ComObject<TextService>)>> = const { RefCell::new(Vec::new()) };
}

pub struct Window {
    hwnd: isize,
}

impl Window {
    pub fn new(service: ComObject<TextService>) -> Result<Window> {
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
        // SAFETY: the class registered above; a message-only window.
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                CLASS,
                w!(""),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(super::instance().into()),
                None,
            )?
        };
        let key = hwnd.0 as isize;
        SERVICES.with(|s| s.borrow_mut().push((key, service)));
        Ok(Window { hwnd: key })
    }

    pub fn hwnd(&self) -> isize {
        self.hwnd
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let key = self.hwnd;
        // The service may still be borrowed by the caller: take it out first
        // and drop it after the list is released.
        let removed = SERVICES.with(|s| {
            let mut s = s.borrow_mut();
            s.iter().position(|(h, _)| *h == key).map(|i| s.remove(i))
        });
        drop(removed);
        // SAFETY: the window created in `new` on this thread.
        unsafe {
            let _ = DestroyWindow(HWND(key as _));
        }
    }
}

/// From the worker thread: wake the window `hwnd`.
pub fn post(hwnd: isize) {
    // SAFETY: posting to a window handle is safe even if it is gone.
    unsafe {
        let _ = PostMessageW(Some(HWND(hwnd as _)), WM_WAKE, WPARAM(0), LPARAM(0));
    }
}

extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_WAKE {
        let key = hwnd.0 as isize;
        let service = SERVICES.with(|s| s.borrow().iter().find(|(h, _)| *h == key).map(|(_, o)| o.clone()));
        if let Some(service) = service {
            service.on_live();
        }
        return LRESULT(0);
    }
    // SAFETY: the default procedure for everything else.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
