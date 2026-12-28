//! Ends the input method's composition when a text field loses the focus.
//!
//! On Windows GPUI leaves it running, and what is typed next, in any field,
//! continues it (longbridge/gpui-kit#4181). The field keeps the text it shows.

/// Call it outside a borrow of the `App`: Windows sends the window messages
/// before this returns.
#[cfg(windows)]
pub fn cancel_composition() {
    use windows_sys::Win32::UI::Input::Ime::{CPS_CANCEL, ImmGetContext, ImmNotifyIME, ImmReleaseContext, NI_COMPOSITIONSTR};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetFocus;

    // SAFETY: plain calls on this thread's focused window; a null window has no context.
    unsafe {
        let window = GetFocus();
        let context = ImmGetContext(window);
        if !context.is_null() {
            ImmNotifyIME(context, NI_COMPOSITIONSTR, CPS_CANCEL, 0);
            ImmReleaseContext(window, context);
        }
    }
}

#[cfg(not(windows))]
pub fn cancel_composition() {}
