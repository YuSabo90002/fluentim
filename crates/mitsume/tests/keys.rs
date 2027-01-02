//! `keys::KeysFinder`: English segments of a letter run from the pinned
//! engine's `convert_keys` and the bundle's `english.dat` (docs/english-mixing-plan.md,
//! owner rulings 2026-12-26 「1a、2b」 and 「1」; issue #52), and the input machine with it.
//!
//! Needs `FLUENTIM_TEST_MITSUME_IME` (the installed bundle with the bundle's own
//! `english.dat`, `$(nix build .#fluentim --no-link --print-out-paths)/share/fluentim/mitsume-v1-nano`).
//! The `spans` and `chunks` tests need no model.

use std::sync::{Arc, OnceLock};

use fluentim_input::{EnglishFinder, EnglishSpan, InputMachine, Key};
use fluentim_mitsume::keys::{KeysFinder, chunks, spans};
use fluentim_rule::RuleConfig;

fn finder() -> Arc<KeysFinder> {
    static F: OnceLock<Arc<KeysFinder>> = OnceLock::new();
    F.get_or_init(|| {
        let dir = std::env::var_os("FLUENTIM_TEST_MITSUME_IME").expect(
            "FLUENTIM_TEST_MITSUME_IME is not set: set it to $(nix build .#fluentim --no-link --print-out-paths)/share/fluentim/mitsume-v1-nano",
        );
        Arc::new(KeysFinder::open(std::path::Path::new(&dir)).expect("the bundle opens with english.dat"))
    })
    .clone()
}

fn sp(start: usize, end: usize, surface: &str) -> EnglishSpan {
    EnglishSpan { start, end, surface: Some(surface.to_string()) }
}

#[test]
fn spans_are_the_english_words_in_key_order() {
    assert_eq!(spans("googletokeiyakusuru", "Googleと契約する"), Some(vec![sp(0, 6, "Google")]));
    assert_eq!(spans("githubnipushsuru", "GitHubにpushする"), Some(vec![sp(0, 6, "GitHub"), sp(8, 12, "push")]));
    assert_eq!(spans("kyouhatest", "今日はtest"), Some(vec![sp(6, 10, "test")]));
    assert_eq!(spans("kokomade", "ここまで"), Some(vec![]));
}

#[test]
fn spans_refuse_a_japanese_part_with_leftover_letters() {
    // The engine cut `commit` short: a single letter is not taken as a word.
    assert_eq!(spans("commitsitekudasai", "cおっみつぃてください"), None);
    // A Japanese part with letters left after romaji.
    assert_eq!(spans("serverniaccesssuru", "serverにアッcエッッする"), None);
    // A word that is not in the keystrokes.
    assert_eq!(spans("kyouha", "今日はxyz"), None);
}

#[test]
fn spans_allow_unfinished_romaji_at_the_end() {
    assert_eq!(spans("googletok", "Googleとk"), Some(vec![sp(0, 6, "Google")]));
}

/// The chunks cover the keys in order and hold the input machine's own kana.
#[test]
fn chunks_are_the_input_machines_composition() {
    let cut = |keys: &str| chunks(keys).into_iter().map(|c| (keys[c.start..c.end].to_string(), c.kana)).collect::<Vec<_>>();
    let pairs = |v: &[(&str, &str)]| v.iter().map(|&(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
    assert_eq!(cut("kittenda"), pairs(&[("ki", "き"), ("t", "っ"), ("te", "て"), ("n", "ん"), ("da", "だ")]));
    assert_eq!(cut("xnya"), pairs(&[("xn", "ん"), ("ya", "や")]));
    for keys in ["githubnipushsuru", "matchakan", "serverniaccesssuru", "nn", "ky", "a1-b", "sonnna"] {
        let c = chunks(keys);
        let mut end = 0;
        for x in &c {
            assert!(x.start == end && x.end > x.start && !x.kana.is_empty(), "{keys}: {c:?}");
            end = x.end;
        }
        assert_eq!(end, keys.len(), "{keys}");
        let kana: String = c.iter().map(|x| x.kana.as_str()).collect();
        assert_eq!(kana, fluentim_input::kana::to_hiragana(keys), "{keys}");
    }
}

/// Words the conversion without the character LM missed or cut short (`disc`, `mes`),
/// written as `english.dat` lists them first.
#[test]
fn finder_finds_words_the_character_lm_tells() {
    let f = finder();
    assert_eq!(f.find("youtubedemiru"), Some(vec![sp(0, 7, "YouTube")]));
    assert_eq!(f.find("kyouhadiscorddehanasu"), Some(vec![sp(6, 13, "Discord")]));
    for (run, word) in [("messagedekakunin", "message"), ("commitsitekudasai", "commit"), ("reviewwoonegaishimasu", "review")] {
        let got = f.find(run).expect(run);
        assert_eq!(got.iter().map(|s| (s.start, s.end)).collect::<Vec<_>>(), vec![(0, word.len())], "{run}");
    }
    assert_eq!(f.find("raishuunomeetingdehappyousuru"), Some(vec![sp(9, 16, "Meeting")]));
}

#[test]
fn finder_finds_english_before_japanese() {
    let f = finder();
    assert_eq!(f.find("googletokeiyakusuru"), Some(vec![sp(0, 6, "Google")]));
    let gh = f.find("githubnipushsuru").expect("an answer");
    assert_eq!(gh.iter().map(|s| (s.start, s.end)).collect::<Vec<_>>(), vec![(0, 6), (8, 12)]);
    assert_eq!(gh[0].surface.as_deref(), Some("GitHub"));
}

#[test]
fn finder_leaves_japanese_alone() {
    let f = finder();
    for run in ["kokomade", "dekite", "madearukimasu", "kitekudasai", "watashihaimadesu", "tenisuwosuru"] {
        assert_eq!(f.find(run), Some(vec![]), "{run}");
    }
}

/// A machine with the finder after typing `keys`.
fn typed(keys: &str) -> InputMachine {
    let mut m = InputMachine::new(RuleConfig::default());
    let f: Arc<dyn EnglishFinder> = finder();
    m.set_english_finder(Some(f));
    for c in keys.chars() {
        assert!(m.handle(Key::Char(c)), "{keys:?}: {c:?} not eaten");
    }
    m
}

#[test]
fn ticket_carries_the_english_word_before_japanese() {
    let m = typed("googletokeiyakusuru");
    let t = m.judge_ticket().expect("a ticket");
    assert_eq!(t.spellings.len(), 1, "{:?}", t.spellings);
    let s = &t.spellings[0];
    assert_eq!(s.surface, "Google");
    assert_eq!(&t.reading[s.end..], "とけいやくする");
}

#[test]
fn capitals_typed_keep_the_typed_spelling() {
    let m = typed("Githubnipushsuru");
    let t = m.judge_ticket().expect("a ticket");
    assert_eq!(t.spellings.first().map(|s| s.surface.as_str()), Some("Github"), "{:?}", t.spellings);
}

#[test]
fn space_after_japanese_that_follows_english_is_a_full_width_space() {
    let mut m = typed("googletokeiyakusuru");
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "", "nothing flushes at the Space");
}

#[test]
fn space_after_a_trailing_english_word_flushes_its_written_form() {
    let mut m = typed("githubnipush");
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "GitHubにpush ");
}

#[test]
fn enter_flushes_english_before_japanese_as_written() {
    let mut m = typed("googlede");
    m.commit_all();
    assert_eq!(m.take_commit(), "Googleで");
}

#[test]
fn without_a_finder_the_built_in_rule_stays() {
    let mut m = InputMachine::new(RuleConfig::default());
    for c in "kyouhatest".chars() {
        assert!(m.handle(Key::Char(c)));
    }
    assert!(m.handle(Key::Space));
    assert_eq!(m.take_commit(), "きょうはtest ");
}

/// Types `keys` one at a time with the finder, and after each key judges the
/// reading with the bundle's judge and applies the result (judgments come back
/// while the word is still being typed, as when typing by hand), then Enter.
fn typed_judged(keys: &str) -> String {
    use fluentim_rule::Judge;
    static J: OnceLock<std::sync::Mutex<fluentim_mitsume::ImeJudge>> = OnceLock::new();
    let j = J.get_or_init(|| {
        let dir = std::env::var_os("FLUENTIM_TEST_MITSUME_IME").expect("FLUENTIM_TEST_MITSUME_IME is not set");
        let judge = fluentim_mitsume::ImeJudge::open(std::path::Path::new(&dir), fluentim_mitsume::ime_threads())
            .expect("the bundle opens");
        std::sync::Mutex::new(judge)
    });
    let mut j = j.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = InputMachine::new(RuleConfig::default());
    let f: Arc<dyn EnglishFinder> = finder();
    m.set_english_finder(Some(f));
    let mut out = String::new();
    for c in keys.chars() {
        assert!(m.handle(Key::Char(c)), "{keys:?}: {c:?} not eaten");
        while let Some(t) = m.judge_ticket() {
            let resp = j.judge_spelled(&t.request(), &t.spellings).expect("judges");
            if !m.apply_judgment(&t, &resp) {
                break;
            }
        }
        out.push_str(&m.take_commit());
    }
    // Enter flushes and then goes on to the application (false).
    assert!(!m.handle(Key::Enter));
    out.push_str(&m.take_commit());
    out
}

/// A judgment that came back while the word was still being typed (`git` -> ぎt,
/// decided) does not keep the finished word from being English (found on the
/// Windows version, 2026-12-26: `githubnipushsuru` had become ギテゅbにプshする and
/// `googletokeiyakusuru` 郷ｇェと契約する).
#[test]
fn judgments_while_typing_do_not_cut_the_english_word() {
    let got: Vec<String> =
        ["googletokeiyakusuru", "githubnipushsuru", "kyouhatest"].iter().map(|k| typed_judged(k)).collect();
    assert_eq!(got, ["Googleと契約する", "GitHubにpushする", "今日はtest"]);
}
