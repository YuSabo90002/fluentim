//! `fluentim-setup.exe`: what the installer runs besides copying files and
//! writing the COM class's registry rows.
//!
//! - `register`: the input processor profile and its categories (as the
//!   machine: a deferred custom action without impersonation).
//! - `unregister`: removes them.
//! - `enable` / `disable`: adds the profile to / removes it from the input
//!   methods of the user who runs it (an impersonated custom action).
//!
//! The DLL is `fluentim-tsf-<version>.dll` next to this executable. The exit
//! code is 0 on success, 1 on failure and 2 for a wrong argument.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use std::os::windows::ffi::OsStrExt;
    use std::process::ExitCode;

    use fluentim_tsf::setup;

    let dll = || -> windows_core::Result<Vec<u16>> {
        let exe = std::env::current_exe().map_err(|_| windows_core::Error::from_thread())?;
        let path = exe.with_file_name(format!("fluentim-tsf-{}.dll", env!("CARGO_PKG_VERSION")));
        if !path.is_file() {
            return Err(windows::Win32::Foundation::ERROR_FILE_NOT_FOUND.to_hresult().into());
        }
        Ok(path.as_os_str().encode_wide().collect())
    };
    let result = match std::env::args().nth(1).as_deref() {
        Some("register") => dll().and_then(|d| setup::register_profile(&d)),
        Some("unregister") => setup::unregister_profile(),
        Some("enable") => setup::enable_for_user(),
        Some("disable") => setup::disable_for_user(),
        _ => return ExitCode::from(2),
    };
    if result.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("fluentim-setup runs on Windows only");
    std::process::exit(2);
}
