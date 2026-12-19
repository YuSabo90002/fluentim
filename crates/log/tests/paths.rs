//! The log directory resolves like `fluentim-paths` (the XDG Base Directory
//! rule), and nothing is written inside a git repository.
//!
//! The environment is process-wide (and `append` reads `TZ`), so every test
//! holds `LOCK`.
//! `HOME` and `XDG_STATE_HOME` point at temporary directories; the resolved
//! paths are only compared, never created.

// The Unix rules (XDG directories, 0700/0600 modes); the Windows rules are in
// their own test files.
#![cfg(unix)]

use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use fluentim_log::{Event, FORMAT_VERSION, Record, WriteError, Writer, inside_git_repo, log_dir};

static LOCK: Mutex<()> = Mutex::new(());
static SEQ: AtomicUsize = AtomicUsize::new(0);

fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

struct Tmp(PathBuf);

impl Tmp {
    fn new() -> Tmp {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = std::env::temp_dir().join(format!(
            "fluentim-log-paths-{}-{}-{nanos}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::DirBuilder::new().mode(0o700).create(&p).unwrap();
        Tmp(p)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// SAFETY for the env calls below: every test in this binary that touches the
/// environment holds LOCK.
fn set(var: &str, value: Option<&str>) {
    match value {
        Some(v) => unsafe { std::env::set_var(var, v) },
        None => unsafe { std::env::remove_var(var) },
    }
}

#[test]
fn log_dir_follows_xdg_state_home_then_home() {
    let _g = lock();
    let home = Tmp::new();
    let state = Tmp::new();
    let home_s = home.0.to_str().unwrap().to_owned();
    let state_s = state.0.to_str().unwrap().to_owned();
    let fallback = home.0.join(".local/state/fluentim/log");

    // Absolute XDG_STATE_HOME wins.
    set("HOME", Some(&home_s));
    set("XDG_STATE_HOME", Some(&state_s));
    assert_eq!(log_dir(), Some(state.0.join("fluentim/log")));
    set("XDG_STATE_HOME", Some("/abs"));
    assert_eq!(log_dir(), Some(PathBuf::from("/abs/fluentim/log")));

    // Relative, empty or unset XDG_STATE_HOME falls back to HOME.
    set("XDG_STATE_HOME", Some("relative/state"));
    assert_eq!(log_dir(), Some(fallback.clone()));
    set("XDG_STATE_HOME", Some(""));
    assert_eq!(log_dir(), Some(fallback.clone()));
    set("XDG_STATE_HOME", None);
    assert_eq!(log_dir(), Some(fallback.clone()));

    // XDG_STATE_HOME absolute without HOME still resolves.
    set("HOME", None);
    set("XDG_STATE_HOME", Some(&state_s));
    assert_eq!(log_dir(), Some(state.0.join("fluentim/log")));

    // Neither.
    set("XDG_STATE_HOME", None);
    assert_eq!(log_dir(), None);
    let mut w = Writer::at_default();
    assert_eq!(w.dir(), None);
    let rec = Record {
        v: FORMAT_VERSION,
        t: 1,
        ctx: 1,
        event: Event::Backspace,
    };
    assert_eq!(w.append(&rec), Err(WriteError::NoDir));
    assert_eq!(w.warnings().len(), 1);

    // log_dir never creates anything.
    set("HOME", Some(&home_s));
    set("XDG_STATE_HOME", Some(&state_s));
    let _ = log_dir();
    assert_eq!(std::fs::read_dir(&home.0).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(&state.0).unwrap().count(), 0);
    assert_eq!(
        Writer::at_default().dir(),
        Some(state.0.join("fluentim/log").as_path())
    );
}

#[test]
fn nothing_is_written_inside_a_git_repository() {
    let _g = lock();
    let tmp = Tmp::new();
    assert!(!inside_git_repo(&tmp.0));
    let repo = tmp.0.join("repo");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&repo)
        .unwrap();
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(repo.join(".git"))
        .unwrap();

    let dir = repo.join("state/fluentim/log");
    // Answers from existing ancestors even though `dir` does not exist.
    assert!(!dir.exists());
    assert!(inside_git_repo(&dir));
    assert!(inside_git_repo(&repo));
    assert!(!inside_git_repo(&tmp.0.join("elsewhere/fluentim/log")));

    let mut w = Writer::at(dir.clone());
    let rec = Record {
        v: FORMAT_VERSION,
        t: 1,
        ctx: 1,
        event: Event::Backspace,
    };
    assert_eq!(w.append(&rec), Err(WriteError::InsideGit));
    assert_eq!(w.append(&rec), Err(WriteError::InsideGit));
    assert_eq!(w.warnings().len(), 1);
    // Neither the directory nor any file was created.
    assert!(!repo.join("state").exists());
    let entries: Vec<_> = std::fs::read_dir(&repo)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from(".git")]);
}

#[test]
fn a_git_file_also_counts_and_is_checked_on_every_append() {
    let _g = lock();
    let tmp = Tmp::new();
    let outer = tmp.0.join("outer");
    let dir = outer.join("log");
    let mut w = Writer::at(dir.clone());
    let rec = Record {
        v: FORMAT_VERSION,
        t: 1,
        ctx: 1,
        event: Event::Backspace,
    };
    w.append(&rec).unwrap();
    let before: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(before.len(), 1);
    let len = std::fs::metadata(&before[0]).unwrap().len();

    // A `.git` file (worktree / submodule form) placed afterwards stops writing.
    std::fs::write(outer.join(".git"), b"gitdir: elsewhere\n").unwrap();
    assert!(inside_git_repo(&dir));
    assert_eq!(w.append(&rec), Err(WriteError::InsideGit));
    assert_eq!(std::fs::metadata(&before[0]).unwrap().len(), len);
}

#[test]
fn relative_paths_are_resolved_against_the_current_directory() {
    let _g = lock();
    // The test process runs inside the fluentim checkout (a git work tree or a
    // linked worktree with a `.git` file), so a relative path is inside one.
    let cwd = std::env::current_dir().unwrap();
    if cwd.ancestors().any(|d| d.join(".git").exists()) {
        assert!(inside_git_repo(std::path::Path::new("some/relative/dir")));
    }
}
