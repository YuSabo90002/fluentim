//! Appending records to the daily files, and saving the learned histories of
//! local learning ([`LearnStore`]). The only place in fluentim that creates or
//! writes files.

use std::fs::{DirBuilder, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::{Record, inside_git_repo, learn_dir, log_dir, to_line};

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
            WriteError::Permissions => {
                "置き場か日ごとのファイルがグループ・他人に開かれた権限になっている（0700・0600 にしてください）"
                    .to_owned()
            }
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

fn open_mode_ok(mode: u32) -> bool {
    mode & 0o077 == 0
}

fn append_to(dir: &Path, rec: &Record) -> Result<(), WriteError> {
    ensure_dir(dir)?;

    let path = dir.join(file_name_for(rec.t));
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(&path)
        .map_err(io)?;
    // Checked on the open file: an existing file keeps its own mode.
    let mode = file.metadata().map_err(io)?.permissions().mode();
    if !open_mode_ok(mode) {
        return Err(WriteError::Permissions);
    }
    // One O_APPEND write of the whole line, so lines from several writers never
    // interleave.
    file.write_all(to_line(rec).as_bytes()).map_err(io)
}

/// Makes sure `dir` can be written: outside every git repository, a directory
/// closed to group and others, created 0700 when missing.
fn ensure_dir(dir: &Path) -> Result<(), WriteError> {
    if inside_git_repo(dir) {
        return Err(WriteError::InsideGit);
    }
    match std::fs::metadata(dir) {
        Ok(meta) => {
            if !meta.is_dir() {
                return Err(WriteError::Io(std::io::ErrorKind::NotADirectory));
            }
            if !open_mode_ok(meta.permissions().mode()) {
                return Err(WriteError::Permissions);
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)
                .map_err(io)?;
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
#[derive(Debug)]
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
        if let Err(e) = &result
            && self.warnings.is_empty()
        {
            let place = match &self.dir {
                Some(d) => d.display().to_string(),
                None => "(なし)".to_owned(),
            };
            let reason = match e {
                WriteError::Permissions => {
                    "置き場かファイルがグループ・他人に開かれた権限になっている（0700・0600 にしてください）".to_owned()
                }
                other => other.reason(),
            };
            let line = format!("fluentim: 学習: {place} に書きません: {reason}");
            eprintln!("{line}");
            self.warnings.push(line);
        }
        result
    }
}

/// A name with no directory part, not hidden.
fn plain_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains('/') && !name.contains('\0')
}

fn replace_file(dir: &Path, name: &str, text: &str) -> Result<(), WriteError> {
    ensure_dir(dir)?;
    let path = dir.join(name);
    match std::fs::metadata(&path) {
        Ok(meta) if !open_mode_ok(meta.permissions().mode()) => return Err(WriteError::Permissions),
        Ok(meta) if !meta.is_file() => return Err(WriteError::Io(std::io::ErrorKind::InvalidInput)),
        _ => {}
    }
    let temporary = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let written = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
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

unsafe extern "C" {
    /// POSIX `tzset` from the C library (the `libc` crate does not declare it
    /// for this target). glibc's `localtime_r` does not re-read `TZ` by itself.
    safe fn tzset();
}

/// `YYYY-MM-DD.jsonl` for the local-time date of `t_ms` (UTC milliseconds),
/// following `TZ`.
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
