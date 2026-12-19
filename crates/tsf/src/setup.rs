//! Registration of the text service: the COM class (`HKLM\SOFTWARE\Classes\
//! CLSID`), the Japanese input processor profile and its categories, and
//! enabling the profile for the current user (`InstallLayoutOrTip`).
//!
//! The installer writes the COM class as registry rows and runs
//! `fluentim-setup.exe` for the rest (the profile and categories as the
//! machine, enabling as the installing user). For development, the DLL's
//! `DllRegisterServer` / `DllUnregisterServer` (regsvr32) do the machine-wide
//! part and its rundll32 entry points `FluentimEnable`, `FluentimSetDefault`
//! and `FluentimDisable` the per-user part.

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HMODULE};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize};
use windows::Win32::Foundation::FreeLibrary;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW,
    RegSetValueExW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
    GUID_TFCAT_TIP_KEYBOARD, GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT, ITfCategoryMgr,
    ITfInputProcessorProfileMgr, ITfInputProcessorProfiles,
};
use windows_core::{GUID, HSTRING, PCSTR, PCWSTR, Result, s};

use crate::guids::{CLSID, LANGID, NAME, PROFILE, braced};

/// The categories the text service registers in.
const CATEGORIES: [GUID; 4] = [
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
];

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// The bytes of a REG_SZ value (UTF-16 with its NUL).
fn sz(units: &[u16]) -> Vec<u8> {
    units.iter().chain(std::iter::once(&0u16)).flat_map(|u| u.to_le_bytes()).collect()
}

fn check(e: windows::Win32::Foundation::WIN32_ERROR) -> Result<()> {
    if e == ERROR_SUCCESS { Ok(()) } else { Err(e.to_hresult().into()) }
}

/// Creates `HKLM\<path>` and sets its values (`None` is the default value).
fn set_key(path: &str, values: &[(Option<&str>, &[u16])]) -> Result<()> {
    let mut key = HKEY::default();
    let p = wide(path);
    // SAFETY: NUL-terminated strings and an out handle we own.
    check(unsafe {
        RegCreateKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(p.as_ptr()), None, PCWSTR::null(), REG_OPTION_NON_VOLATILE, KEY_WRITE, None, &mut key, None)
    })?;
    let result = values.iter().try_for_each(|(name, data)| {
        let n = name.map(wide);
        let np = n.as_ref().map_or(PCWSTR::null(), |n| PCWSTR(n.as_ptr()));
        // SAFETY: an open key and a REG_SZ payload.
        check(unsafe { RegSetValueExW(key, np, None, REG_SZ, Some(&sz(data))) })
    });
    // SAFETY: the key opened above.
    unsafe {
        let _ = RegCloseKey(key);
    }
    result
}

fn clsid_key() -> String {
    format!("SOFTWARE\\Classes\\CLSID\\{}", braced(&CLSID))
}

/// Runs `f` with COM initialized on this thread (apartment-threaded).
fn with_com<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    // SAFETY: balanced with CoUninitialize when it succeeded (S_OK or S_FALSE).
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let r = f();
    if hr.is_ok() {
        unsafe { CoUninitialize() };
    }
    r
}

/// The COM class: `HKLM\SOFTWARE\Classes\CLSID\{CLSID}` with the DLL `dll`
/// (a full path) as its apartment-threaded in-process server. The installer
/// writes the same keys as registry rows.
pub fn register_com(dll: &[u16]) -> Result<()> {
    let name: Vec<u16> = NAME.encode_utf16().collect();
    let key = clsid_key();
    set_key(&key, &[(None, &name)])?;
    let apartment: Vec<u16> = "Apartment".encode_utf16().collect();
    set_key(&format!("{key}\\InprocServer32"), &[(None, dll), (Some("ThreadingModel"), &apartment)])
}

pub fn unregister_com() -> Result<()> {
    let k = wide(&clsid_key());
    // SAFETY: a NUL-terminated key path.
    check(unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(k.as_ptr())) })
}

/// The Japanese input processor profile (its icon from `dll`) and the
/// categories of the text service.
pub fn register_profile(dll: &[u16]) -> Result<()> {
    let name: Vec<u16> = NAME.encode_utf16().collect();
    with_com(|| {
        // SAFETY: COM is initialized; the GUIDs and strings outlive the calls.
        unsafe {
            let profiles: ITfInputProcessorProfileMgr = CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
            profiles.RegisterProfile(&CLSID, LANGID, &PROFILE, &name, dll, 0, HKL::default(), 0, true, 0)?;
            let categories: ITfCategoryMgr = CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
            for c in &CATEGORIES {
                categories.RegisterCategory(&CLSID, c, &CLSID)?;
            }
        }
        Ok(())
    })
}

/// Removes the categories and the profile (every category is tried), then
/// the text service's whole key under `HKLM\SOFTWARE\Microsoft\CTF\TIP`:
/// unregistering the profile and the categories leaves their empty keys.
pub fn unregister_profile() -> Result<()> {
    let first = with_com(|| {
        // SAFETY: as in register_profile.
        unsafe {
            let categories: ITfCategoryMgr = CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
            for c in &CATEGORIES {
                let _ = categories.UnregisterCategory(&CLSID, c, &CLSID);
            }
            let profiles: ITfInputProcessorProfileMgr = CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
            let r = profiles.UnregisterProfile(&CLSID, LANGID, &PROFILE, 0);
            let old: ITfInputProcessorProfiles = CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
            let _ = old.Unregister(&CLSID);
            r
        }
    });
    let k = wide(&format!("SOFTWARE\\Microsoft\\CTF\\TIP\\{}", braced(&CLSID)));
    // SAFETY: a NUL-terminated key path.
    let e = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(k.as_ptr())) };
    let second = if e == ERROR_FILE_NOT_FOUND { Ok(()) } else { check(e) };
    first.and(second)
}

/// `0411:{CLSID}{PROFILE}`, the form `InstallLayoutOrTip` takes.
fn layout_or_tip() -> HSTRING {
    HSTRING::from(format!("{:04X}:{}{}", LANGID, braced(&CLSID), braced(&PROFILE)))
}

/// Calls `name` (`InstallLayoutOrTip` or `SetDefaultLayoutOrTip`) from
/// input.dll with the profile and `flags`.
fn input_dll(name: PCSTR, flags: u32) -> Result<()> {
    type Call = unsafe extern "system" fn(PCWSTR, u32) -> windows_core::BOOL;
    // SAFETY: input.dll is a system DLL; the procedure has the documented
    // signature `BOOL (LPCWSTR, DWORD)`.
    unsafe {
        let lib: HMODULE = LoadLibraryW(windows_core::w!("input.dll"))?;
        let r = match GetProcAddress(lib, name) {
            Some(p) => {
                let call: Call = std::mem::transmute(p);
                let s = layout_or_tip();
                if call(PCWSTR(s.as_ptr()), flags).as_bool() { Ok(()) } else { Err(windows_core::Error::from_thread()) }
            }
            None => Err(windows_core::Error::from_thread()),
        };
        let _ = FreeLibrary(lib);
        r
    }
}

/// `ILOT_UNINSTALL`.
const ILOT_UNINSTALL: u32 = 0x1;

/// Adds the profile to the current user's input methods.
pub fn enable_for_user() -> Result<()> {
    input_dll(s!("InstallLayoutOrTip"), 0)
}

/// Removes the profile from the current user's input methods.
pub fn disable_for_user() -> Result<()> {
    input_dll(s!("InstallLayoutOrTip"), ILOT_UNINSTALL)
}

/// Makes the profile the current user's default input method.
pub fn set_default_for_user() -> Result<()> {
    input_dll(s!("SetDefaultLayoutOrTip"), 0)
}

