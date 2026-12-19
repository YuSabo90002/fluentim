//! `LearnStore` (local learning, issue #4): the learned histories are saved
//! under one directory with the input log's rules — created 0700 and 0600,
//! never inside a git repository, never into a directory or file open to group
//! or others — and each file is replaced whole.
//!
//! Every test runs under a temporary directory outside any repository.

// The Unix rules (XDG directories, 0700/0600 modes); the Windows rules are in
// their own test files.
#![cfg(unix)]

use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use fluentim_log::{LearnStore, WriteError};

static SEQ: AtomicUsize = AtomicUsize::new(0);

/// A fresh empty directory under the system temporary directory.
struct Tmp(PathBuf);

impl Tmp {
    fn new() -> Tmp {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let p = std::env::temp_dir().join(format!(
            "fluentim-learn-store-{}-{}-{nanos}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::DirBuilder::new().mode(0o700).create(&p).unwrap();
        assert!(!fluentim_log::inside_git_repo(&p), "temp dir must be outside git");
        Tmp(p)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn mode(p: &std::path::Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

#[test]
fn save_creates_0700_and_0600_and_replaces_the_file_whole() {
    let t = Tmp::new();
    let dir = t.0.join("state").join("fluentim").join("learn");
    let mut s = LearnStore::at(dir.clone());
    assert_eq!(s.read("history.tsv"), None);
    s.save("history.tsv", "first\n").unwrap();
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(&dir.join("history.tsv")), 0o600);
    assert_eq!(s.read("history.tsv").as_deref(), Some("first\n"));
    s.save("history.tsv", "second\n").unwrap();
    assert_eq!(s.read("history.tsv").as_deref(), Some("second\n"));
    // Only the file: no temporary file is left beside it.
    let names: Vec<String> =
        std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(names, vec!["history.tsv".to_string()]);
    assert!(s.warnings().is_empty());
}

#[test]
fn open_permissions_are_refused_with_one_warning() {
    let t = Tmp::new();
    let dir = t.0.join("learn");
    std::fs::DirBuilder::new().mode(0o755).create(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut s = LearnStore::at(dir.clone());
    assert_eq!(s.save("history.tsv", "x\n"), Err(WriteError::Permissions));
    assert_eq!(s.save("history.tsv", "x\n"), Err(WriteError::Permissions));
    assert_eq!(s.warnings().len(), 1, "{:?}", s.warnings());
    assert!(s.warnings()[0].starts_with("fluentim: 学習: "));
    assert!(!dir.join("history.tsv").exists());

    // An existing file open to others is not replaced.
    let t = Tmp::new();
    let dir = t.0.join("learn");
    std::fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    std::fs::write(dir.join("history.tsv"), "kept\n").unwrap();
    std::fs::set_permissions(dir.join("history.tsv"), std::fs::Permissions::from_mode(0o644)).unwrap();
    let mut s = LearnStore::at(dir.clone());
    assert_eq!(s.save("history.tsv", "new\n"), Err(WriteError::Permissions));
    assert_eq!(std::fs::read_to_string(dir.join("history.tsv")).unwrap(), "kept\n");
}

#[test]
fn nothing_is_written_inside_a_git_repository() {
    let t = Tmp::new();
    std::fs::create_dir(t.0.join(".git")).unwrap();
    let dir = t.0.join("learn");
    let mut s = LearnStore::at(dir.clone());
    assert_eq!(s.save("history.tsv", "x\n"), Err(WriteError::InsideGit));
    assert!(!dir.exists());
}

#[test]
fn only_plain_file_names() {
    let t = Tmp::new();
    let mut s = LearnStore::at(t.0.join("learn"));
    for name in ["", ".hidden", "../escape", "a/b"] {
        assert!(s.save(name, "x\n").is_err(), "{name:?}");
        assert_eq!(s.read(name), None, "{name:?}");
    }
    assert!(!t.0.join("escape").exists());
}

#[test]
fn the_default_place_is_under_the_state_directory() {
    // Read-only: resolves the path without creating anything.
    if let Some(d) = fluentim_log::learn_dir() {
        assert!(d.ends_with("fluentim/learn"), "{}", d.display());
        assert_eq!(d.parent(), fluentim_log::log_dir().as_deref().and_then(|l| l.parent()));
    }
}

#[test]
fn the_lock_holds_the_files_for_one_holder_at_a_time() {
    let t = Tmp::new();
    let dir = t.0.join("learn");
    let mut s = LearnStore::at(dir.clone());
    let held = s.lock().unwrap();
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(&dir.join(".lock")), 0o600);
    // Another holder (its own open file, as another process has) waits.
    let (tx, rx) = std::sync::mpsc::channel();
    let d = dir.clone();
    let other = std::thread::spawn(move || {
        let mut s = LearnStore::at(d);
        let lock = s.lock();
        tx.send(lock.is_ok()).unwrap();
    });
    assert!(rx.recv_timeout(std::time::Duration::from_millis(300)).is_err(), "waits while held");
    drop(held);
    assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(3)), Ok(true), "gets it once let go");
    other.join().unwrap();
    // A directory open to others is not locked (nor written).
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(s.lock().map(|_| ()), Err(WriteError::Permissions));
}
