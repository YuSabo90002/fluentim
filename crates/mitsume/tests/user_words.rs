//! The words the user registered, with the real engine (needs
//! `FLUENTIM_TEST_MITSUME`).

use fluentim_mitsume::ImeJudge;
use fluentim_mitsume::learn::HISTORY_FILE;
use fluentim_rule::{Commit, CommitPiece, Judge, Request, UserWord};

fn text(j: &mut ImeJudge, reading: &str) -> String {
    let req = Request { left_context: "", reading, fixed: &[], right_context: 3, detect: false, cut: None };
    j.judge(&req).unwrap().segments.iter().map(|s| s.surface.as_str()).collect()
}

fn word(reading: &str, surface: &str, adjective: bool) -> UserWord {
    UserWord { reading: reading.into(), surface: surface.into(), adjective }
}

#[test]
fn registered_words_convert_until_they_are_removed() {
    let bundle = std::env::var_os("FLUENTIM_TEST_MITSUME").expect("FLUENTIM_TEST_MITSUME is not set (the Mitsume bundle)");
    let mut j = ImeJudge::open(bundle.as_ref(), 1).unwrap();
    let readings = ["りょくがせんとたたかう", "めろくて", "りんごをたべる"];
    let before = readings.map(|r| text(&mut j, r));
    assert_ne!(before[0], "緑牙仙と戦う");

    let words = [word("りょくがせん", "緑牙仙", false), word("めろい", "メロい", true), word("りん", "凛音", false)];
    j.set_user_words(&words);
    let with = ["緑牙仙と戦う", "メロくて", "りんごを食べる"];
    assert_eq!(readings.map(|r| text(&mut j, r)), with);
    // They are no learned data.
    j.set_learning(false);
    assert_eq!(readings.map(|r| text(&mut j, r)), with);
    j.set_learning(true);

    // Committing a word does not put it into the saved history, so that
    // removing it is enough.
    for _ in 0..3 {
        j.learn(&Commit { pieces: vec![CommitPiece { reading: "りょくがせん".into(), surface: "緑牙仙".into(), chosen: true }] });
    }
    let files = j.take_learned().unwrap();
    let history = &files.iter().find(|f| f.0 == HISTORY_FILE).unwrap().1;
    assert!(!history.contains("緑牙仙"), "{history}");
    j.set_user_words(&[]);
    assert!(!text(&mut j, readings[0]).contains("緑牙仙"));
    assert_eq!(text(&mut j, readings[1]), before[1]);
}

#[test]
fn of_two_words_with_one_reading_the_chosen_one_comes_first() {
    let bundle = std::env::var_os("FLUENTIM_TEST_MITSUME").expect("FLUENTIM_TEST_MITSUME is not set (the Mitsume bundle)");
    let mut j = ImeJudge::open(bundle.as_ref(), 1).unwrap();
    let words = [word("りょくがせん", "緑牙仙", false), word("りょくがせん", "緑雅仙", false)];
    j.set_user_words(&words);
    let first = text(&mut j, "りょくがせん");
    let other = words.iter().find(|w| w.surface != first).unwrap().surface.clone();
    for _ in 0..3 {
        j.learn(&Commit { pieces: vec![CommitPiece { reading: "りょくがせん".into(), surface: other.clone(), chosen: true }] });
    }
    assert_eq!(text(&mut j, "りょくがせん"), other);
    // Another word registered meanwhile does not forget the choice.
    j.set_user_words(&[words[0].clone(), words[1].clone(), word("りん", "凛音", false)]);
    assert_eq!(text(&mut j, "りょくがせん"), other);
}
