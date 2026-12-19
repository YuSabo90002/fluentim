//! The Windows rules of the learned histories (`LearnStore`) and the absent
//! input log: the learn directory is `%LOCALAPPDATA%\fluentim\learn`, a
//! directory the store creates has a protected DACL allowing only SYSTEM and
//! the user, and nothing is written into a directory or over a file whose DACL
//! allows a broad group. The input log never writes.
//!
//! Every test runs under its own directory in the temporary folder.

#![cfg(windows)]

use std::ffi::{OsStr, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use fluentim_log::{Event, FORMAT_VERSION, LearnStore, Record, WriteError, Writer, learn_dir, log_dir};
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW,
    SDDL_REVISION_1, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION, AclSizeInformation, DACL_SECURITY_INFORMATION, GetAce,
    GetAclInformation, GetSecurityDescriptorControl, PSECURITY_DESCRIPTOR, SE_DACL_PROTECTED, SECURITY_ATTRIBUTES,
};
use windows_sys::Win32::Storage::FileSystem::{CreateDirectoryW, CreateFileW, CREATE_NEW, FILE_ATTRIBUTE_NORMAL};
use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_WRITE, INVALID_HANDLE_VALUE};

static SEQ: AtomicUsize = AtomicUsize::new(0);

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

/// A fresh directory in the temporary folder (default DACL), removed on drop.
struct Tmp(PathBuf);

impl Tmp {
    fn new() -> Tmp {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let p = std::env::temp_dir().join(format!(
            "fluentim-windows-store-{}-{}-{nanos}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir(&p).unwrap();
        assert!(!fluentim_log::inside_git_repo(&p));
        Tmp(p)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn security_attributes(sddl: &str) -> (SECURITY_ATTRIBUTES, PSECURITY_DESCRIPTOR) {
    let s = wide(OsStr::new(sddl));
    let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    let ok = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(s.as_ptr(), SDDL_REVISION_1, &mut sd, std::ptr::null_mut())
    };
    assert_ne!(ok, 0, "SDDL {sddl}");
    let sa = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: sd,
        bInheritHandle: 0,
    };
    (sa, sd)
}

/// Creates the directory `p` with the DACL `sddl`.
fn dir_with(p: &Path, sddl: &str) {
    let (sa, sd) = security_attributes(sddl);
    let ok = unsafe { CreateDirectoryW(wide(p.as_os_str()).as_ptr(), &sa) };
    unsafe { LocalFree(sd) };
    assert_ne!(ok, 0, "CreateDirectoryW {}", p.display());
}

/// Creates the empty file `p` with the DACL `sddl`.
fn file_with(p: &Path, sddl: &str) {
    let (sa, sd) = security_attributes(sddl);
    let h = unsafe {
        CreateFileW(
            wide(p.as_os_str()).as_ptr(),
            GENERIC_WRITE,
            0,
            &sa,
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        )
    };
    unsafe { LocalFree(sd) };
    assert_ne!(h, INVALID_HANDLE_VALUE, "CreateFileW {}", p.display());
    unsafe { CloseHandle(h) };
}

/// Whether the DACL of `p` is protected, and the string SIDs of its allow
/// entries.
fn dacl_of(p: &Path) -> (bool, Vec<String>) {
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    let err = unsafe {
        GetNamedSecurityInfoW(
            wide(p.as_os_str()).as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut dacl,
            std::ptr::null_mut(),
            &mut sd,
        )
    };
    assert_eq!(err, 0, "GetNamedSecurityInfoW {}", p.display());
    assert!(!dacl.is_null());
    let mut control = 0u16;
    let mut revision = 0u32;
    assert_ne!(unsafe { GetSecurityDescriptorControl(sd, &mut control, &mut revision) }, 0);
    let mut info = ACL_SIZE_INFORMATION::default();
    assert_ne!(
        unsafe {
            GetAclInformation(
                dacl,
                (&mut info as *mut ACL_SIZE_INFORMATION).cast(),
                size_of::<ACL_SIZE_INFORMATION>() as u32,
                AclSizeInformation,
            )
        },
        0
    );
    let mut sids = Vec::new();
    for i in 0..info.AceCount {
        let mut ace: *mut c_void = std::ptr::null_mut();
        assert_ne!(unsafe { GetAce(dacl, i, &mut ace) }, 0);
        let header = unsafe { *(ace as *const ACE_HEADER) };
        assert_eq!(header.AceType, 0, "only allow entries");
        let sid = unsafe { std::ptr::addr_of_mut!((*(ace as *mut ACCESS_ALLOWED_ACE)).SidStart) }.cast();
        let mut s: *mut u16 = std::ptr::null_mut();
        assert_ne!(unsafe { ConvertSidToStringSidW(sid, &mut s) }, 0);
        let mut n = 0;
        while unsafe { *s.add(n) } != 0 {
            n += 1;
        }
        sids.push(String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(s, n) }));
        unsafe { LocalFree(s.cast()) };
    }
    unsafe { LocalFree(sd) };
    (control & SE_DACL_PROTECTED != 0, sids)
}

/// The string SID of the current user, from the DACL of a directory the store
/// created (the entry that is not SYSTEM).
fn not_system(sids: &[String]) -> Vec<&String> {
    sids.iter().filter(|s| s.as_str() != "S-1-5-18").collect()
}

#[test]
fn learn_dir_is_local_app_data_and_there_is_no_log_dir() {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
    let learn = learn_dir().expect("learn_dir");
    assert_eq!(
        learn.to_string_lossy().to_lowercase(),
        local.join("fluentim").join("learn").to_string_lossy().to_lowercase()
    );
    assert_eq!(log_dir(), None);
}

#[test]
fn the_input_log_never_writes() {
    let t = Tmp::new();
    let rec = Record { v: FORMAT_VERSION, t: 0, ctx: 1, event: Event::Backspace };
    assert_eq!(Writer::at_default().append(&rec), Err(WriteError::NoDir));
    assert_eq!(Writer::at(t.0.join("log")).append(&rec), Err(WriteError::NoDir));
    assert!(!t.0.join("log").exists());
}

#[test]
fn a_created_directory_allows_only_system_and_the_user() {
    let t = Tmp::new();
    let dir = t.0.join("fluentim").join("learn");
    let mut store = LearnStore::at(dir.clone());
    store.save("history.txt", "a\n").unwrap();
    assert_eq!(store.read("history.txt").as_deref(), Some("a\n"));
    let (protected, sids) = dacl_of(&dir);
    assert!(protected, "the DACL is protected (no inherited entries)");
    assert_eq!(sids.len(), 2, "{sids:?}");
    assert!(sids.iter().any(|s| s == "S-1-5-18"), "SYSTEM: {sids:?}");
    let user = not_system(&sids);
    assert_eq!(user.len(), 1, "{sids:?}");
    assert!(user[0].starts_with("S-1-5-21-"), "a user SID: {sids:?}");
    // The file inherits the same two entries.
    let (_, file_sids) = dacl_of(&dir.join("history.txt"));
    let mut a = file_sids.clone();
    let mut b = sids.clone();
    a.sort();
    b.sort();
    assert_eq!(a, b);
    // Saving again replaces the file whole.
    store.save("history.txt", "b\n").unwrap();
    assert_eq!(store.read("history.txt").as_deref(), Some("b\n"));
    assert!(store.warnings().is_empty());
}

#[test]
fn a_directory_open_to_a_broad_group_is_refused() {
    for (name, sid) in [("Everyone", "WD"), ("Users", "BU"), ("Authenticated Users", "AU"), ("Guests", "BG")] {
        let t = Tmp::new();
        let dir = t.0.join("learn");
        dir_with(&dir, &format!("D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;OW)(A;OICI;FR;;;{sid})"));
        let mut store = LearnStore::at(dir.clone());
        assert_eq!(store.save("history.txt", "a\n"), Err(WriteError::Permissions), "{name}");
        assert!(!dir.join("history.txt").exists(), "{name}");
        assert_eq!(store.warnings().len(), 1, "{name}");
    }
}

#[test]
fn a_file_open_to_a_broad_group_is_not_replaced() {
    let t = Tmp::new();
    let dir = t.0.join("learn");
    let mut store = LearnStore::at(dir.clone());
    store.save("input.txt", "x\n").unwrap();
    let open = dir.join("history.txt");
    file_with(&open, "D:P(A;;FA;;;SY)(A;;FA;;;OW)(A;;FR;;;WD)");
    assert_eq!(store.save("history.txt", "a\n"), Err(WriteError::Permissions));
    assert_eq!(std::fs::read(&open).unwrap(), b"");
}

#[test]
fn names_with_a_directory_part_are_refused() {
    let t = Tmp::new();
    let mut store = LearnStore::at(t.0.join("learn"));
    for name in [r"..\x.txt", r"sub\x.txt", "C:x.txt", "a/b.txt"] {
        assert!(store.save(name, "a").is_err(), "{name}");
        assert_eq!(store.read(name), None, "{name}");
    }
}

#[test]
fn the_lock_holds_the_files_for_one_holder_at_a_time() {
    let t = Tmp::new();
    let dir = t.0.join("fluentim").join("learn");
    let mut store = LearnStore::at(dir.clone());
    let held = store.lock().unwrap();
    // The directory the lock created has the store's DACL.
    let (protected, sids) = dacl_of(&dir);
    assert!(protected && sids.len() == 2, "{sids:?}");
    let (tx, rx) = std::sync::mpsc::channel();
    let d = dir.clone();
    let other = std::thread::spawn(move || {
        let mut s = LearnStore::at(d);
        tx.send(s.lock().is_ok()).unwrap();
    });
    assert!(rx.recv_timeout(std::time::Duration::from_millis(300)).is_err(), "waits while held");
    drop(held);
    assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(3)), Ok(true), "gets it once let go");
    other.join().unwrap();
    // A directory open to a broad group is not locked.
    let open = t.0.join("open");
    dir_with(&open, "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;OW)(A;OICI;FR;;;WD)");
    assert_eq!(LearnStore::at(open).lock().map(|_| ()), Err(WriteError::Permissions));
}
