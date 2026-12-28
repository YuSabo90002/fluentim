//! Opens the settings app, `fluentim-settings.exe` next to the DLL, from the
//! menu of the taskbar's mode indicator. The one place of the text service that
//! starts a process (scripts/check-privacy.sh).

use std::os::windows::ffi::OsStrExt;

use windows::Win32::Foundation::{CloseHandle, POINT};
use windows::Win32::System::Threading::{CREATE_UNICODE_ENVIRONMENT, CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW};
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, MF_STRING, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu,
};
use windows_core::{PCWSTR, PWSTR, Result, w};

const OPEN: usize = 1;

/// Shows the menu at `pt` and does what was chosen. The menu runs a message
/// loop: the caller holds no borrow.
pub fn menu(pt: POINT) -> Result<()> {
    // SAFETY: the menu is made and destroyed here; the focused window of this
    // thread, whose input the text service serves, owns it.
    let chosen = unsafe {
        let menu = CreatePopupMenu()?;
        let shown = AppendMenuW(menu, MF_STRING, OPEN, w!("fluentim の設定…"))
            .map(|()| TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, pt.x, pt.y, None, GetFocus(), None));
        let _ = DestroyMenu(menu);
        shown?
    };
    if chosen.0 as usize == OPEN { open() } else { Ok(()) }
}

/// Starts the app. It fails in an application that may not start a program
/// (a sandboxed one); nothing is shown then.
fn open() -> Result<()> {
    let Some(dir) = fluentim_paths::module_dir() else { return Ok(()) };
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain([0]).collect::<Vec<u16>>();
    let exe = dir.join("fluentim-settings.exe");
    let mut command = std::ffi::OsString::from("\"");
    command.push(&exe);
    command.push("\"");
    let (exe, mut command, dir) = (wide(exe.as_os_str()), wide(&command), wide(dir.as_os_str()));
    let startup = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
    let mut process = PROCESS_INFORMATION::default();
    // SAFETY: NUL-terminated strings that outlive the call, a writable command
    // line, and handles closed here. No handle is inherited.
    unsafe {
        CreateProcessW(
            PCWSTR(exe.as_ptr()),
            Some(PWSTR(command.as_mut_ptr())),
            None,
            None,
            false,
            CREATE_UNICODE_ENVIRONMENT,
            None,
            PCWSTR(dir.as_ptr()),
            &startup,
            &mut process,
        )?;
        let _ = CloseHandle(process.hThread);
        let _ = CloseHandle(process.hProcess);
    }
    Ok(())
}
