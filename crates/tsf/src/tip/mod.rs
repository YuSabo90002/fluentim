//! The COM side of the text service and the DLL's entry points.

mod bundle;
mod candidate;
mod display;
mod field;
mod guard;
mod indicator;
mod service;
mod settings;
mod sta;
mod wake;

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicPtr, Ordering};

use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_POINTER, HINSTANCE, HMODULE, HWND, S_FALSE, S_OK,
};
use windows::Win32::System::Com::{IClassFactory, IClassFactory_Impl};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows_core::{BOOL, GUID, HRESULT, IUnknown, Interface, PCSTR, Ref, Result, implement};

use crate::setup;
use guard::guarded;
use service::TextService;

static INSTANCE: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static OBJECTS: AtomicIsize = AtomicIsize::new(0);
static LOCKS: AtomicIsize = AtomicIsize::new(0);
/// The engine was started: its threads keep running, so the DLL stays loaded.
static ENGINE: AtomicBool = AtomicBool::new(false);

pub(crate) fn instance() -> HMODULE {
    HMODULE(INSTANCE.load(Ordering::SeqCst))
}

pub(crate) fn object_created() {
    OBJECTS.fetch_add(1, Ordering::SeqCst);
}

pub(crate) fn object_destroyed() {
    OBJECTS.fetch_sub(1, Ordering::SeqCst);
}

pub(crate) fn engine_started() {
    ENGINE.store(true, Ordering::SeqCst);
}

pub(crate) fn engine_is_started() -> bool {
    ENGINE.load(Ordering::SeqCst)
}

#[unsafe(no_mangle)]
extern "system" fn DllMain(instance: HINSTANCE, reason: u32, _reserved: *mut c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        INSTANCE.store(instance.0, Ordering::SeqCst);
    }
    BOOL(1)
}

#[implement(IClassFactory)]
struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(&self, outer: Ref<IUnknown>, riid: *const GUID, object: *mut *mut c_void) -> Result<()> {
        guarded(|| {
            if object.is_null() {
                return Err(E_POINTER.into());
            }
            // SAFETY: a writable out pointer.
            unsafe { *object = std::ptr::null_mut() };
            if !outer.is_null() {
                return Err(CLASS_E_NOAGGREGATION.into());
            }
            let service: IUnknown = TextService::new().into();
            // SAFETY: riid and object come from the caller.
            unsafe { service.query(riid, object).ok() }
        })
    }

    fn LockServer(&self, lock: BOOL) -> Result<()> {
        LOCKS.fetch_add(if lock.as_bool() { 1 } else { -1 }, Ordering::SeqCst);
        Ok(())
    }
}

#[unsafe(no_mangle)]
unsafe extern "system" fn DllGetClassObject(clsid: *const GUID, iid: *const GUID, object: *mut *mut c_void) -> HRESULT {
    guarded(|| {
        if object.is_null() || clsid.is_null() {
            return Err(E_POINTER.into());
        }
        // SAFETY: checked for null above.
        unsafe { *object = std::ptr::null_mut() };
        if unsafe { *clsid } != crate::guids::CLSID {
            return Err(CLASS_E_CLASSNOTAVAILABLE.into());
        }
        let factory: IClassFactory = Factory.into();
        // SAFETY: iid and object come from the caller.
        unsafe { factory.query(iid, object).ok() }
    })
    .into()
}

#[unsafe(no_mangle)]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    if ENGINE.load(Ordering::SeqCst) || OBJECTS.load(Ordering::SeqCst) > 0 || LOCKS.load(Ordering::SeqCst) > 0 {
        S_FALSE
    } else {
        S_OK
    }
}

/// The full path of this DLL.
fn module_path() -> Result<Vec<u16>> {
    let mut buf = vec![0u16; 32_768];
    // SAFETY: the module handle saved in DllMain and a buffer we own.
    let n = unsafe { GetModuleFileNameW(Some(instance()), &mut buf) } as usize;
    if n == 0 || n >= buf.len() {
        return Err(windows_core::Error::from_thread());
    }
    buf.truncate(n);
    Ok(buf)
}

#[unsafe(no_mangle)]
extern "system" fn DllRegisterServer() -> HRESULT {
    guarded(|| {
        let dll = module_path()?;
        setup::register_com(&dll)?;
        setup::register_profile(&dll)
    })
    .into()
}

#[unsafe(no_mangle)]
extern "system" fn DllUnregisterServer() -> HRESULT {
    guarded(|| {
        let first = setup::unregister_profile();
        setup::unregister_com().and(first)
    })
    .into()
}

/// `rundll32 <dll>,FluentimEnable`: adds the profile to the current user's
/// input methods.
#[unsafe(no_mangle)]
extern "system" fn FluentimEnable(_hwnd: HWND, _instance: HINSTANCE, _cmd: PCSTR, _show: i32) {
    let _ = guarded(setup::enable_for_user);
}

/// `rundll32 <dll>,FluentimDisable`: removes the profile from the current
/// user's input methods.
#[unsafe(no_mangle)]
extern "system" fn FluentimDisable(_hwnd: HWND, _instance: HINSTANCE, _cmd: PCSTR, _show: i32) {
    let _ = guarded(setup::disable_for_user);
}

/// `rundll32 <dll>,FluentimSetDefault`: makes the profile the current user's
/// default input method (the automatic checks use it).
#[unsafe(no_mangle)]
extern "system" fn FluentimSetDefault(_hwnd: HWND, _instance: HINSTANCE, _cmd: PCSTR, _show: i32) {
    let _ = guarded(setup::set_default_for_user);
}
