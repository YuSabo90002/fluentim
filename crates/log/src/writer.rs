//! Appending records to the daily files, and saving the learned histories of
//! local learning ([`LearnStore`]). The only place in fluentim that creates or
//! writes files.
//!
//! Who may open the files ([`access`]):
//! - Unix: directories are created 0700 and files 0600; an existing directory
//!   or file readable by group or others is never written.
//! - Windows: a directory is created with a protected DACL that allows only
//!   the user and SYSTEM (its files inherit it); an existing directory or file
//!   whose DACL allows a broad group (Everyone, Users, Authenticated Users,
//!   Guests, Anonymous, Interactive, Network, Batch, Local, All Application
//!   Packages), or that has no DACL at all, is never written. There is no
//!   input log on Windows: [`Writer`] never writes there.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{Record, inside_git_repo, learn_dir, log_dir};
#[cfg(unix)]
use crate::to_line;

/// Why a record was not written.
#[derive(Debug, PartialEq, Eq)]
pub enum WriteError {
    /// No log directory could be resolved.
    NoDir,
    /// The log directory lies inside a git repository.
    InsideGit,
    /// The existing log directory or daily file is accessible by group or others.
    Permissions,
    /// An I/O failure.
    Io(std::io::ErrorKind),
}

impl WriteError {
    fn reason(&self) -> String {
        match self {
            WriteError::NoDir => "置き場が決まらない（XDG_STATE_HOME も HOME もない）".to_owned(),
            WriteError::InsideGit => "置き場が git のリポジトリの中にある".to_owned(),
            WriteError::Permissions => format!("置き場か日ごとのファイルが{}", access::OPEN),
            WriteError::Io(kind) => format!("書き込みに失敗した（{kind}）"),
        }
    }
}

/// Appends records under one log directory. Failures never panic; the first
/// one per writer prints one warning line to stderr (path and reason only).
#[derive(Debug)]
pub struct Writer {
    dir: Option<PathBuf>,
    warnings: Vec<String>,
}

impl Writer {
    /// Writes under [`log_dir`] (nothing when it is `None`). The only
    /// constructor fluentim's product code uses.
    pub fn at_default() -> Writer {
        Writer {
            dir: log_dir(),
            warnings: Vec::new(),
        }
    }

    /// Writes under `dir` (tests).
    pub fn at(dir: PathBuf) -> Writer {
        Writer {
            dir: Some(dir),
            warnings: Vec::new(),
        }
    }

    /// The log directory, if any.
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// Warning lines this writer has printed (at most one).
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// Appends `rec` as one line to `dir/file_name_for(rec.t)` in one write.
    pub fn append(&mut self, rec: &Record) -> Result<(), WriteError> {
        let result = match &self.dir {
            None => Err(WriteError::NoDir),
            Some(dir) => append_to(dir, rec),
        };
        if let Err(e) = &result
            && self.warnings.is_empty()
        {
            let place = match &self.dir {
                Some(d) => d.display().to_string(),
                None => "(なし)".to_owned(),
            };
            let line = format!("fluentim: 入力ログ: {place} に書きません: {}", e.reason());
            eprintln!("{line}");
            self.warnings.push(line);
        }
        result
    }
}

fn io(e: std::io::Error) -> WriteError {
    WriteError::Io(e.kind())
}

#[cfg(unix)]
fn append_to(dir: &Path, rec: &Record) -> Result<(), WriteError> {
    use std::os::unix::fs::PermissionsExt;
    ensure_dir(dir)?;

    let path = dir.join(file_name_for(rec.t));
    let mut file = access::private(OpenOptions::new().append(true).create(true))
        .open(&path)
        .map_err(io)?;
    // Checked on the open file: an existing file keeps its own mode.
    let mode = file.metadata().map_err(io)?.permissions().mode();
    if mode & 0o077 != 0 {
        return Err(WriteError::Permissions);
    }
    // One O_APPEND write of the whole line, so lines from several writers never
    // interleave.
    file.write_all(to_line(rec).as_bytes()).map_err(io)
}

/// No input log outside Unix: nothing is ever written.
#[cfg(not(unix))]
fn append_to(_dir: &Path, _rec: &Record) -> Result<(), WriteError> {
    Err(WriteError::NoDir)
}

/// Makes sure `dir` can be written: outside every git repository, a directory
/// closed to everyone but the user ([`access::closed`]), created so when
/// missing ([`access::create_dir`]).
fn ensure_dir(dir: &Path) -> Result<(), WriteError> {
    if inside_git_repo(dir) {
        return Err(WriteError::InsideGit);
    }
    match std::fs::metadata(dir) {
        Ok(meta) => {
            if !meta.is_dir() {
                return Err(WriteError::Io(std::io::ErrorKind::NotADirectory));
            }
            if !access::closed(dir, &meta).map_err(io)? {
                return Err(WriteError::Permissions);
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            access::create_dir(dir).map_err(io)?;
        }
        Err(e) => return Err(io(e)),
    }
    Ok(())
}

/// Saves and reads the learned histories of local learning, one file per
/// history, under one directory ([`learn_dir`] in the product). The same rules
/// as the input log: the directory is created 0700 and files 0600, nothing is
/// written inside a git repository or into a directory or file open to group or
/// others. A file is replaced whole or not at all (a temporary file beside it,
/// renamed over it). Failures never panic; the first one prints one warning
/// line (path and reason only).
///
/// Several processes may share the files (Windows: every app runs its own
/// text service): [`LearnStore::lock`] holds them for one process at a time.
#[derive(Debug, Clone)]
pub struct LearnStore {
    dir: Option<PathBuf>,
    warnings: Vec<String>,
}

impl LearnStore {
    /// Under [`learn_dir`]. The only constructor fluentim's product code uses.
    pub fn at_default() -> LearnStore {
        LearnStore { dir: learn_dir(), warnings: Vec::new() }
    }

    /// Under `dir` (tests).
    pub fn at(dir: PathBuf) -> LearnStore {
        LearnStore { dir: Some(dir), warnings: Vec::new() }
    }

    /// The directory, if any.
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// Warning lines printed (at most one).
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// The text of the file `name`; `None` when there is no such file or it
    /// cannot be read as UTF-8.
    pub fn read(&self, name: &str) -> Option<String> {
        if !plain_name(name) {
            return None;
        }
        std::fs::read_to_string(self.dir.as_ref()?.join(name)).ok()
    }

    /// Replaces the file `name` (a plain file name) with `text`.
    pub fn save(&mut self, name: &str, text: &str) -> Result<(), WriteError> {
        let result = match &self.dir {
            None => Err(WriteError::NoDir),
            Some(_) if !plain_name(name) => Err(WriteError::Io(std::io::ErrorKind::InvalidInput)),
            Some(dir) => replace_file(dir, name, text),
        };
        self.warn(&result);
        result
    }

    /// Holds the files for this process alone until the guard is dropped: an
    /// exclusive lock on `.lock` in the directory (created like [`save`]'s),
    /// which every process using this waits for, up to [`LOCK_WAIT`].
    ///
    /// [`save`]: LearnStore::save
    pub fn lock(&mut self) -> Result<LearnLock, WriteError> {
        let result = match &self.dir {
            None => Err(WriteError::NoDir),
            Some(dir) => lock_dir(dir),
        };
        self.warn(&result);
        result
    }

    /// Prints the first failure.
    fn warn<T>(&mut self, result: &Result<T, WriteError>) {
        if let Err(e) = result
            && self.warnings.is_empty()
        {
            let place = match &self.dir {
                Some(d) => d.display().to_string(),
                None => "(なし)".to_owned(),
            };
            let reason = match e {
                WriteError::Permissions => format!("置き場かファイルが{}", access::OPEN),
                other => other.reason(),
            };
            let line = format!("fluentim: 学習: {place} に書きません: {reason}");
            eprintln!("{line}");
            self.warnings.push(line);
        }
    }
}

/// How long [`LearnStore::lock`] waits for another process to let go.
pub const LOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// The files held by one process ([`LearnStore::lock`]); dropping it lets go.
#[derive(Debug)]
pub struct LearnLock {
    _file: std::fs::File,
}

fn lock_dir(dir: &Path) -> Result<LearnLock, WriteError> {
    ensure_dir(dir)?;
    let file = access::private(OpenOptions::new().read(true).write(true).create(true).truncate(false))
        .open(dir.join(".lock"))
        .map_err(io)?;
    let start = std::time::Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(LearnLock { _file: file }),
            Err(std::fs::TryLockError::WouldBlock) if start.elapsed() < LOCK_WAIT => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(std::fs::TryLockError::WouldBlock) => return Err(WriteError::Io(std::io::ErrorKind::TimedOut)),
            Err(std::fs::TryLockError::Error(e)) => return Err(io(e)),
        }
    }
}

/// A name with no directory part (neither `/` nor `\` nor a drive's `:`),
/// not hidden.
fn plain_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', ':', '\0'])
}

fn replace_file(dir: &Path, name: &str, text: &str) -> Result<(), WriteError> {
    ensure_dir(dir)?;
    let path = dir.join(name);
    match std::fs::metadata(&path) {
        Ok(meta) if !access::closed(&path, &meta).map_err(io)? => return Err(WriteError::Permissions),
        Ok(meta) if !meta.is_file() => return Err(WriteError::Io(std::io::ErrorKind::InvalidInput)),
        _ => {}
    }
    let temporary = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let written = access::private(OpenOptions::new().write(true).create(true).truncate(true))
        .open(&temporary)
        .and_then(|mut f| {
            f.write_all(text.as_bytes())?;
            f.sync_all()
        })
        .and_then(|()| std::fs::rename(&temporary, &path));
    if let Err(e) = written {
        let _ = std::fs::remove_file(&temporary);
        return Err(io(e));
    }
    Ok(())
}

#[cfg(unix)]
unsafe extern "C" {
    /// POSIX `tzset` from the C library (the `libc` crate does not declare it
    /// for this target). glibc's `localtime_r` does not re-read `TZ` by itself.
    safe fn tzset();
}

/// `YYYY-MM-DD.jsonl` for the local-time date of `t_ms` (UTC milliseconds),
/// following `TZ`.
#[cfg(unix)]
pub fn file_name_for(t_ms: u64) -> String {
    let secs = (t_ms / 1000) as libc::time_t;
    tzset();
    // SAFETY: localtime_r writes only into the zeroed `tm` we own, from a valid
    // `time_t` we own.
    let local = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&secs, &mut tm).is_null() {
            None
        } else {
            Some((
                i64::from(tm.tm_year) + 1900,
                tm.tm_mon as u32 + 1,
                tm.tm_mday as u32,
            ))
        }
    };
    let (y, m, d) = local.unwrap_or_else(|| civil_from_days((t_ms / 86_400_000) as i64));
    format!("{y:04}-{m:02}-{d:02}.jsonl")
}

/// UTC date for days since 1970-01-01 (fallback when localtime_r fails).
#[cfg(unix)]
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

/// Who may open fluentim's directories and files (Unix modes).
#[cfg(unix)]
mod access {
    use std::fs::{DirBuilder, Metadata, OpenOptions};
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
    use std::path::Path;

    /// The end of the warning when a directory or file is too open.
    pub const OPEN: &str = "グループ・他人に開かれた権限になっている（0700・0600 にしてください）";

    /// Whether `meta` (of `_path`) is closed to group and others.
    pub fn closed(_path: &Path, meta: &Metadata) -> std::io::Result<bool> {
        Ok(meta.permissions().mode() & 0o077 == 0)
    }

    /// Creates `dir` and its missing parents 0700.
    pub fn create_dir(dir: &Path) -> std::io::Result<()> {
        DirBuilder::new().recursive(true).mode(0o700).create(dir)
    }

    /// A new file is created 0600.
    pub fn private(o: &mut OpenOptions) -> &mut OpenOptions {
        o.mode(0o600)
    }
}

/// Who may open fluentim's directories and files (Windows DACLs).
#[cfg(windows)]
mod access {
    use std::ffi::{OsStr, c_void};
    use std::fs::{Metadata, OpenOptions};
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LocalFree};
    use windows_sys::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW,
        SDDL_REVISION_1, SE_FILE_OBJECT,
    };
    use windows_sys::Win32::Security::{
        ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION, AclSizeInformation, DACL_SECURITY_INFORMATION,
        GetAce, GetAclInformation, GetTokenInformation, IsWellKnownSid, PSECURITY_DESCRIPTOR, PSID,
        SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser, WELL_KNOWN_SID_TYPE, WinAnonymousSid,
        WinAuthenticatedUserSid, WinBatchSid, WinBuiltinAnyPackageSid, WinBuiltinGuestsSid, WinBuiltinUsersSid,
        WinInteractiveSid, WinLocalSid, WinNetworkSid, WinWorldSid,
    };
    use windows_sys::Win32::Storage::FileSystem::CreateDirectoryW;
    use windows_sys::Win32::System::SystemServices::ACCESS_ALLOWED_ACE_TYPE;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    /// The end of the warning when a directory or file is too open.
    pub const OPEN: &str = "広いグループ（Everyone・Users など）に開かれている（自分と SYSTEM だけにしてください）";

    /// Groups that make a directory or file too open when an allow entry
    /// names them.
    const BROAD: [WELL_KNOWN_SID_TYPE; 10] = [
        WinWorldSid,
        WinAnonymousSid,
        WinAuthenticatedUserSid,
        WinBuiltinUsersSid,
        WinBuiltinGuestsSid,
        WinInteractiveSid,
        WinNetworkSid,
        WinBatchSid,
        WinLocalSid,
        WinBuiltinAnyPackageSid,
    ];

    fn wide(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    /// Frees a `LocalAlloc` block when dropped.
    struct Local(*mut c_void);

    impl Drop for Local {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: the block came from a call that allocates with LocalAlloc.
                unsafe { LocalFree(self.0) };
            }
        }
    }

    /// Whether `path`'s DACL allows no broad group (and exists).
    pub fn closed(path: &Path, _meta: &Metadata) -> std::io::Result<bool> {
        let name = wide(path.as_os_str());
        let mut dacl: *mut ACL = std::ptr::null_mut();
        let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        // SAFETY: `name` is NUL-terminated; the out pointers are ours.
        let err = unsafe {
            GetNamedSecurityInfoW(
                name.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut dacl,
                std::ptr::null_mut(),
                &mut sd,
            )
        };
        if err != 0 {
            return Err(std::io::Error::from_raw_os_error(err as i32));
        }
        let _sd = Local(sd);
        if dacl.is_null() {
            // No DACL: everyone has full access.
            return Ok(false);
        }
        let mut info = ACL_SIZE_INFORMATION::default();
        // SAFETY: `dacl` points into `sd`; `info` is the size class's struct.
        if unsafe {
            GetAclInformation(
                dacl,
                (&mut info as *mut ACL_SIZE_INFORMATION).cast(),
                size_of::<ACL_SIZE_INFORMATION>() as u32,
                AclSizeInformation,
            )
        } == 0
        {
            return Err(std::io::Error::last_os_error());
        }
        for i in 0..info.AceCount {
            let mut ace: *mut c_void = std::ptr::null_mut();
            // SAFETY: `i` is below the ACE count of `dacl`.
            if unsafe { GetAce(dacl, i, &mut ace) } == 0 {
                return Err(std::io::Error::last_os_error());
            }
            // SAFETY: every ACE starts with an ACE_HEADER.
            let header = unsafe { *(ace as *const ACE_HEADER) };
            if u32::from(header.AceType) != ACCESS_ALLOWED_ACE_TYPE {
                continue;
            }
            // SAFETY: an ACCESS_ALLOWED_ACE's SID starts at `SidStart`.
            let sid: PSID = unsafe { std::ptr::addr_of_mut!((*(ace as *mut ACCESS_ALLOWED_ACE)).SidStart) }.cast();
            // SAFETY: `sid` is a valid SID inside the ACE.
            if BROAD.iter().any(|&t| unsafe { IsWellKnownSid(sid, t) } != 0) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The string form (`S-1-5-…`) of the process user's SID.
    fn user_sid() -> std::io::Result<String> {
        let mut token: HANDLE = std::ptr::null_mut();
        // SAFETY: the pseudo handle of this process and an out pointer we own.
        if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let result = (|| {
            let mut len = 0u32;
            // SAFETY: a size query (null buffer, zero length).
            unsafe { GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut len) };
            if len == 0 {
                return Err(std::io::Error::last_os_error());
            }
            // u64 elements keep the TOKEN_USER aligned.
            let mut buf = vec![0u64; (len as usize).div_ceil(8)];
            // SAFETY: `buf` holds at least `len` bytes.
            if unsafe { GetTokenInformation(token, TokenUser, buf.as_mut_ptr().cast(), len, &mut len) } == 0 {
                return Err(std::io::Error::last_os_error());
            }
            // SAFETY: the buffer now holds a TOKEN_USER.
            let sid = unsafe { (*(buf.as_ptr() as *const TOKEN_USER)).User.Sid };
            let mut s: *mut u16 = std::ptr::null_mut();
            // SAFETY: `sid` points into `buf`; `s` receives a LocalAlloc string.
            if unsafe { ConvertSidToStringSidW(sid, &mut s) } == 0 {
                return Err(std::io::Error::last_os_error());
            }
            let _s = Local(s.cast());
            let mut n = 0;
            // SAFETY: `s` is NUL-terminated.
            while unsafe { *s.add(n) } != 0 {
                n += 1;
            }
            // SAFETY: `n` elements before the NUL.
            Ok(String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(s, n) }))
        })();
        // SAFETY: the token handle opened above.
        unsafe { CloseHandle(token) };
        result
    }

    /// Creates the missing parents of `dir` (they inherit their parent's DACL)
    /// and `dir` itself with a protected DACL that allows only SYSTEM and the
    /// user, inherited by everything created in it.
    pub fn create_dir(dir: &Path) -> std::io::Result<()> {
        if let Some(parent) = dir.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let sddl = wide(OsStr::new(&format!("D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;{})", user_sid()?)));
        let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        // SAFETY: `sddl` is NUL-terminated; `sd` receives a LocalAlloc block.
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut sd,
                std::ptr::null_mut(),
            )
        } == 0
        {
            return Err(std::io::Error::last_os_error());
        }
        let _sd = Local(sd);
        let sa = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        let name = wide(dir.as_os_str());
        // SAFETY: `name` is NUL-terminated and `sa` outlives the call.
        if unsafe { CreateDirectoryW(name.as_ptr(), &sa) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    /// A new file inherits its directory's DACL.
    pub fn private(o: &mut OpenOptions) -> &mut OpenOptions {
        o
    }
}
