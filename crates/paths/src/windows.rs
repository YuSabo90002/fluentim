//! The Windows known folders and the module's own directory. Read-only: the
//! shell names the folders (`SHGetKnownFolderPath` without
//! `KF_FLAG_CREATE`, so nothing is created) and the loader names the module.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
    GetModuleHandleExW,
};
use windows_sys::Win32::UI::Shell::{FOLDERID_LocalAppData, FOLDERID_RoamingAppData, SHGetKnownFolderPath};
use windows_sys::core::{GUID, PWSTR};

/// The length of the NUL-terminated wide string at `p`.
///
/// # Safety
/// `p` points at a NUL-terminated UTF-16 string.
unsafe fn wide_len(p: *const u16) -> usize {
    let mut n = 0;
    while unsafe { *p.add(n) } != 0 {
        n += 1;
    }
    n
}

/// The path of the known folder `id` for the current user; `None` when the
/// shell does not name one.
fn known_folder(id: &GUID) -> Option<PathBuf> {
    let mut p: PWSTR = std::ptr::null_mut();
    // SAFETY: `id` is a valid GUID, no token (the current user), and `p`
    // receives a CoTaskMem string that is freed below in every case.
    let hr = unsafe { SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut p) };
    let path = if hr >= 0 && !p.is_null() {
        // SAFETY: on success `p` is a NUL-terminated wide string.
        let w = unsafe { std::slice::from_raw_parts(p, wide_len(p)) };
        Some(PathBuf::from(OsString::from_wide(w)))
    } else {
        None
    };
    // SAFETY: CoTaskMemFree accepts null and the string from the call above.
    unsafe { CoTaskMemFree(p as *const _) };
    path.filter(|p| p.is_absolute())
}

pub fn roaming_app_data() -> Option<PathBuf> {
    known_folder(&FOLDERID_RoamingAppData)
}

pub fn local_app_data() -> Option<PathBuf> {
    known_folder(&FOLDERID_LocalAppData)
}

/// The directory of the module that contains this function.
pub fn module_dir() -> Option<PathBuf> {
    let mut module = std::ptr::null_mut();
    let here = module_dir as *const u16;
    // SAFETY: FROM_ADDRESS takes any address inside a loaded module;
    // UNCHANGED_REFCOUNT keeps the module's reference count as it is.
    let ok = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            here,
            &mut module,
        )
    };
    if ok == 0 {
        return None;
    }
    let mut buf = vec![0u16; 260];
    loop {
        // SAFETY: `buf` holds `buf.len()` elements.
        let n = unsafe { GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) } as usize;
        if n == 0 {
            return None;
        }
        if n < buf.len() {
            let file = PathBuf::from(OsString::from_wide(&buf[..n]));
            return file.parent().map(PathBuf::from);
        }
        // Truncated: try again with a larger buffer (paths stay below 32 767).
        if buf.len() >= 32_768 {
            return None;
        }
        buf.resize(buf.len() * 2, 0);
    }
}
