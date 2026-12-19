//! Daily files by local date, 0700/0600
//! creation, refusing open permissions with one warning, whole-line appends.
//!
//! Every test runs under temporary directories (outside any repository) and
//! never resolves the author's real log directory. `TZ` is process-wide, so
//! every test that reaches `file_name_for` holds `LOCK` (cargo runs tests in
//! parallel threads).

// The Unix rules (XDG directories, 0700/0600 modes); the Windows rules are in
// their own test files.
#![cfg(unix)]

use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use fluentim_log::{
    Event, FORMAT_VERSION, Record, Trigger, WriteError, Writer, file_name_for, parse_line,
};

static LOCK: Mutex<()> = Mutex::new(());
static SEQ: AtomicUsize = AtomicUsize::new(0);

fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A fresh empty directory under the system temporary directory.
struct Tmp(PathBuf);

impl Tmp {
    fn new() -> Tmp {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = std::env::temp_dir().join(format!(
            "fluentim-log-writer-{}-{}-{nanos}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::DirBuilder::new().mode(0o700).create(&p).unwrap();
        assert!(
            !fluentim_log::inside_git_repo(&p),
            "temp dir must be outside git"
        );
        Tmp(p)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn set_tz(tz: &str) {
    // SAFETY: every test in this binary that reads TZ holds LOCK.
    unsafe { std::env::set_var("TZ", tz) };
}

/// Points glibc at the system time zone database when `TZDIR` is unset (a Nix
/// glibc does not look in /usr/share/zoneinfo or NixOS's /etc/zoneinfo by
/// itself). Fails when no database has `Asia/Tokyo`, rather than silently
/// testing UTC.
fn ensure_tzdir() {
    if std::env::var_os("TZDIR").is_some_and(|d| Path::new(&d).join("Asia/Tokyo").exists()) {
        return;
    }
    let dir = ["/usr/share/zoneinfo", "/etc/zoneinfo", "/usr/lib/zoneinfo"]
        .into_iter()
        .find(|d| Path::new(d).join("Asia/Tokyo").exists())
        .expect("no time zone database with Asia/Tokyo (set TZDIR)");
    // SAFETY: as in set_tz.
    unsafe { std::env::set_var("TZDIR", dir) };
}

const SURFACE: &str = "秘密の表記";
const KEYS: &str = "himitsunohyouki";

fn flush(t: u64) -> Record {
    Record {
        v: FORMAT_VERSION,
        t,
        ctx: 1_796_000_000_000_001,
        event: Event::Flush {
            surface: Some(SURFACE.into()),
            reading: Some("ひみつのひょうき".into()),
            keys: Some(KEYS.into()),
            chars: 5,
            english: false,
            forced: false,
            trigger: Trigger::Judgment,
        },
    }
}

fn mode(p: &Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

fn lines(p: &Path) -> Vec<Record> {
    std::fs::read_to_string(p)
        .unwrap()
        .split_inclusive('\n')
        .map(|l| parse_line(l).unwrap())
        .collect()
}

// 2026-11-30T14:59:59.999Z and one millisecond later.
const BEFORE: u64 = 1_796_050_799_999;
const AFTER: u64 = BEFORE + 1;

#[test]
fn daily_file_follows_local_date_of_the_event() {
    let _g = lock();
    ensure_tzdir();

    // A POSIX rule string needs no database: same answer as Asia/Tokyo.
    set_tz("JST-9");
    assert_eq!(file_name_for(BEFORE), "2026-11-30.jsonl");
    assert_eq!(file_name_for(AFTER), "2026-12-01.jsonl");

    set_tz("Asia/Tokyo");
    assert_eq!(file_name_for(BEFORE), "2026-11-30.jsonl");
    assert_eq!(file_name_for(AFTER), "2026-12-01.jsonl");
    let tmp = Tmp::new();
    let dir = tmp.0.join("tokyo");
    let mut w = Writer::at(dir.clone());
    w.append(&flush(BEFORE)).unwrap();
    w.append(&flush(AFTER)).unwrap();
    let a = lines(&dir.join("2026-11-30.jsonl"));
    let b = lines(&dir.join("2026-12-01.jsonl"));
    assert_eq!(a.len(), 1);
    assert_eq!(b.len(), 1);
    assert_eq!(a[0].t, BEFORE);
    assert_eq!(b[0].t, AFTER);
    assert_eq!(a[0], flush(BEFORE));

    set_tz("UTC");
    assert_eq!(file_name_for(BEFORE), "2026-11-30.jsonl");
    assert_eq!(file_name_for(AFTER), "2026-11-30.jsonl");
    let dir = tmp.0.join("utc");
    let mut w = Writer::at(dir.clone());
    w.append(&flush(BEFORE)).unwrap();
    w.append(&flush(AFTER)).unwrap();
    let all = lines(&dir.join("2026-11-30.jsonl"));
    assert_eq!(
        all.iter().map(|r| r.t).collect::<Vec<_>>(),
        vec![BEFORE, AFTER]
    );
    assert!(!dir.join("2026-12-01.jsonl").exists());
    assert!(w.warnings().is_empty());
}

#[test]
fn creates_missing_directories_0700_and_file_0600() {
    let _g = lock();
    set_tz("UTC");
    let tmp = Tmp::new();
    let dir = tmp.0.join("state").join("fluentim").join("log");
    let mut w = Writer::at(dir.clone());
    assert_eq!(w.dir(), Some(dir.as_path()));
    w.append(&flush(BEFORE)).unwrap();
    assert_eq!(mode(&tmp.0.join("state")), 0o700);
    assert_eq!(mode(&tmp.0.join("state/fluentim")), 0o700);
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(&dir.join("2026-11-30.jsonl")), 0o600);
    // Appending again keeps the modes and adds the line.
    w.append(&flush(AFTER)).unwrap();
    assert_eq!(mode(&dir.join("2026-11-30.jsonl")), 0o600);
    assert_eq!(lines(&dir.join("2026-11-30.jsonl")).len(), 2);
}

fn assert_warning_has_no_content(w: &Writer) {
    assert_eq!(w.warnings().len(), 1);
    let msg = &w.warnings()[0];
    assert!(msg.starts_with("fluentim: 入力ログ:"), "{msg}");
    assert!(!msg.contains(SURFACE));
    assert!(!msg.contains(KEYS));
    assert!(!msg.contains('\n'));
}

#[test]
fn open_directory_is_refused_without_change_and_warned_once() {
    let _g = lock();
    set_tz("UTC");
    let tmp = Tmp::new();
    let dir = tmp.0.join("log");
    std::fs::DirBuilder::new().mode(0o755).create(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();

    let mut w = Writer::at(dir.clone());
    assert_eq!(w.append(&flush(BEFORE)), Err(WriteError::Permissions));
    assert_eq!(w.append(&flush(AFTER)), Err(WriteError::Permissions));
    assert_eq!(mode(&dir), 0o755);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    assert_warning_has_no_content(&w);
}

#[test]
fn open_file_is_refused_without_change_and_warned_once() {
    let _g = lock();
    set_tz("UTC");
    let tmp = Tmp::new();
    let dir = tmp.0.join("log");
    std::fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let file = dir.join("2026-11-30.jsonl");
    std::fs::write(&file, b"").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();

    let mut w = Writer::at(dir.clone());
    assert_eq!(w.append(&flush(BEFORE)), Err(WriteError::Permissions));
    assert_eq!(w.append(&flush(AFTER)), Err(WriteError::Permissions));
    assert_eq!(mode(&file), 0o644);
    assert_eq!(std::fs::metadata(&file).unwrap().len(), 0);
    assert_warning_has_no_content(&w);

    // A different (fresh) writer warns once again; the file stays untouched.
    let mut w2 = Writer::at(dir.clone());
    assert_eq!(w2.append(&flush(BEFORE)), Err(WriteError::Permissions));
    assert_eq!(w2.warnings().len(), 1);
    assert_eq!(std::fs::metadata(&file).unwrap().len(), 0);
}

#[test]
fn successful_appends_do_not_warn() {
    let _g = lock();
    set_tz("UTC");
    let tmp = Tmp::new();
    let mut w = Writer::at(tmp.0.join("log"));
    for i in 0..10 {
        w.append(&flush(BEFORE + i)).unwrap();
    }
    assert!(w.warnings().is_empty());
}

#[test]
fn interleaved_writers_never_split_lines() {
    let _g = lock();
    set_tz("UTC");
    let tmp = Tmp::new();
    let dir = tmp.0.join("log");
    const PER_THREAD: usize = 2000;
    const THREADS: u64 = 4;
    let handles: Vec<_> = (0..THREADS)
        .map(|n| {
            let dir = dir.clone();
            std::thread::spawn(move || {
                let mut w = Writer::at(dir);
                // A long surface so each line spans several KB.
                let long = "あ".repeat(1000 + n as usize * 100);
                for i in 0..PER_THREAD {
                    let mut r = flush(BEFORE);
                    r.ctx = n;
                    if let Event::Flush { surface, chars, .. } = &mut r.event {
                        *surface = Some(format!("{long}{i}"));
                        *chars = i as u32;
                    }
                    w.append(&r).unwrap();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let all = lines(&dir.join("2026-11-30.jsonl"));
    assert_eq!(all.len(), PER_THREAD * THREADS as usize);
    // Each writer's lines keep their order.
    for n in 0..THREADS {
        let seq: Vec<u32> = all
            .iter()
            .filter(|r| r.ctx == n)
            .map(|r| match &r.event {
                Event::Flush { chars, .. } => *chars,
                _ => panic!(),
            })
            .collect();
        assert_eq!(seq, (0..PER_THREAD as u32).collect::<Vec<_>>());
    }
}
