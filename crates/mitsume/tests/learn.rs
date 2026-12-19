//! Local learning with the real engine (issue #4; needs
//! `FLUENTIM_TEST_MITSUME`): a candidate the user chose becomes the first
//! choice for the same reading, learning off brings the unlearned conversion
//! back (and on brings the learned one back), and the saved histories load
//! into a fresh judge with the same effect. Nothing is written to disk here.

use fluentim_mitsume::ImeJudge;
use fluentim_mitsume::learn::{HISTORY_FILE, INPUT_HISTORY_FILE};
use fluentim_rule::{Commit, CommitPiece, Judge, Request};

fn mitsume_bundle() -> std::path::PathBuf {
    match std::env::var_os("FLUENTIM_TEST_MITSUME") {
        Some(p) => std::path::PathBuf::from(p),
        None => panic!(
            "FLUENTIM_TEST_MITSUME is not set: set it to the Mitsume bundle \
             ($(nix build .#mitsume-v1-nano --no-link --print-out-paths))"
        ),
    }
}

static MODEL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn first(j: &mut ImeJudge, reading: &str) -> (String, Vec<String>) {
    let req = Request { left_context: "", reading, fixed: &[], right_context: 3, detect: false, cut: None };
    let r = j.judge(&req).unwrap();
    assert_eq!(r.segments.len(), 1, "{reading} is one segment: {:?}", r.segments);
    let s = &r.segments[0];
    (s.surface.clone(), s.candidates.iter().filter(|c| c.end == reading.len()).map(|c| c.surface.clone()).collect())
}

fn chose(reading: &str, surface: &str) -> Commit {
    Commit { pieces: vec![CommitPiece { reading: reading.into(), surface: surface.into(), chosen: true }] }
}

#[test]
fn a_chosen_candidate_is_learned_kept_while_off_and_saved() {
    let _g = MODEL.lock().unwrap_or_else(|e| e.into_inner());
    let bundle = mitsume_bundle();
    let mut j = ImeJudge::open(&bundle, 1).unwrap();
    // A reading with homophones: learn the first other full-span candidate.
    let reading = "きしゃ";
    let (before, cands) = first(&mut j, reading);
    let other = cands.iter().find(|c| **c != before).cloned().expect("a second candidate");
    assert_eq!(j.take_learned(), None, "nothing learned yet");

    j.learn(&chose(reading, &other));
    let (after, _) = first(&mut j, reading);
    assert_eq!(after, other, "the chosen candidate comes first ({before} before)");
    let files = j.take_learned().expect("learned");
    assert_eq!(files.iter().map(|f| f.0).collect::<Vec<_>>(), [HISTORY_FILE, INPUT_HISTORY_FILE]);
    assert!(files[0].1.contains(&format!("{reading}\t{other}\t")), "{}", files[0].1);
    assert_eq!(j.take_learned(), None, "nothing new since");

    // Off: converts as before learning, learns nothing; on: the learned one again.
    j.set_learning(false);
    assert_eq!(first(&mut j, reading).0, before);
    j.learn(&chose(reading, &before));
    assert_eq!(j.take_learned(), None);
    j.set_learning(true);
    assert_eq!(first(&mut j, reading).0, other);

    // The saved texts load into a fresh judge with the same effect.
    let mut fresh = ImeJudge::open(&bundle, 1).unwrap();
    assert_eq!(first(&mut fresh, reading).0, before);
    let warnings = fresh.load_learned(Some(&files[0].1), Some(&files[1].1));
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(first(&mut fresh, reading).0, other);
    assert!(fresh.learned_sizes().0 >= 1);

    // A broken file starts that history empty, with one warning.
    let mut broken = ImeJudge::open(&bundle, 1).unwrap();
    let warnings = broken.load_learned(Some("not\ta\thistory\n"), None);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(first(&mut broken, reading).0, before);
}

/// Files shared by several judges (as by several processes on Windows).
#[derive(Default)]
struct Disk {
    files: std::collections::HashMap<&'static str, String>,
    /// Writes fail while set.
    full: bool,
    /// Reads and locks so far.
    reads: usize,
    locks: usize,
}

impl fluentim_rule::LearnedFiles for Disk {
    fn read(&mut self, name: &str) -> Option<String> {
        self.reads += 1;
        self.files.get(name).cloned()
    }
    fn lock(&mut self) -> bool {
        self.locks += 1;
        true
    }
    fn write(&mut self, name: &'static str, text: &str) -> bool {
        if !self.full {
            self.files.insert(name, text.to_string());
        }
        !self.full
    }
}

impl Disk {
    fn sync(&mut self, j: &mut ImeJudge) {
        j.sync_learned(self);
    }
}

#[test]
fn judges_sharing_the_files_each_get_what_the_other_learned() {
    let _g = MODEL.lock().unwrap_or_else(|e| e.into_inner());
    let bundle = mitsume_bundle();
    let mut disk = Disk::default();
    let mut a = ImeJudge::open(&bundle, 1).unwrap();
    let mut b = ImeJudge::open(&bundle, 1).unwrap();
    let (kisha, kisha_cands) = first(&mut a, "きしゃ");
    let kisha2 = kisha_cands.iter().find(|c| **c != kisha).cloned().expect("a second きしゃ");
    let (kousei, kousei_cands) = first(&mut a, "こうせい");
    let kousei2 = kousei_cands.iter().find(|c| **c != kousei).cloned().expect("a second こうせい");
    // Both start from no file.
    disk.sync(&mut a);
    disk.sync(&mut b);
    assert!(disk.files.is_empty(), "nothing learned, nothing written");
    assert_eq!(disk.locks, 0, "nor locked");

    a.learn(&chose("きしゃ", &kisha2));
    b.learn(&chose("こうせい", &kousei2));
    disk.sync(&mut a);
    disk.sync(&mut b);
    // B read A's file and added its own; A reads both back.
    disk.sync(&mut a);
    for (name, j) in [("a", &mut a), ("b", &mut b)] {
        assert_eq!(first(j, "きしゃ").0, kisha2, "{name} has a's word");
        assert_eq!(first(j, "こうせい").0, kousei2, "{name} has b's word");
    }
    let history = disk.files[HISTORY_FILE].clone();
    assert!(history.contains(&format!("きしゃ\t{kisha2}\t")) && history.contains(&format!("こうせい\t{kousei2}\t")));

    // A failed write loses nothing: the next sync writes it.
    disk.full = true;
    a.learn(&chose("きしゃ", &kisha2));
    disk.sync(&mut a);
    disk.full = false;
    disk.sync(&mut a);
    let count = |h: &str| {
        h.lines()
            .find(|l| l.starts_with(&format!("きしゃ\t{kisha2}\t")))
            .and_then(|l| l.split('\t').nth(3))
            .map(|c| c.parse::<u32>().unwrap())
    };
    assert_eq!(count(&disk.files[HISTORY_FILE]), Some(2), "both commits of きしゃ, once each");
}

#[test]
fn nothing_is_read_or_written_while_off() {
    let _g = MODEL.lock().unwrap_or_else(|e| e.into_inner());
    let mut j = ImeJudge::open(&mitsume_bundle(), 1).unwrap();
    assert!(j.load_learned(None, None).is_empty());
    // Learned while on, then turned off before a sync.
    j.learn(&chose("きしゃ", "汽車"));
    j.set_learning(false);
    let mut disk = Disk::default();
    disk.sync(&mut j);
    assert_eq!((disk.reads, disk.locks, disk.files.len()), (0, 0, 0));
    // On again: what was learned is saved.
    j.set_learning(true);
    disk.sync(&mut j);
    assert!(disk.files[HISTORY_FILE].contains("きしゃ\t汽車\t"));
}
