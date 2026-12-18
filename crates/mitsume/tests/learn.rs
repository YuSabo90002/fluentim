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
