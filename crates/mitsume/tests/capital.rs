//! Capitals mark English (owner ruling 2026-12-28 「2」, docs/capital-english-plan.md):
//! the example table typed one key at a time with the bundle's finder and judge, as in
//! `keys.rs`, then Enter.
//!
//! Needs `FLUENTIM_TEST_MITSUME_IME` (see `keys.rs`).

use std::sync::{Arc, OnceLock};

use fluentim_input::{EnglishFinder, InputMachine, Key};
use fluentim_mitsume::keys::KeysFinder;
use fluentim_rule::RuleConfig;

fn finder() -> Arc<KeysFinder> {
    static F: OnceLock<Arc<KeysFinder>> = OnceLock::new();
    F.get_or_init(|| {
        let dir = std::env::var_os("FLUENTIM_TEST_MITSUME_IME").expect("FLUENTIM_TEST_MITSUME_IME is not set");
        Arc::new(KeysFinder::open(std::path::Path::new(&dir)).expect("the bundle opens with english.dat"))
    })
    .clone()
}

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
    assert!(!m.handle(Key::Enter));
    out.push_str(&m.take_commit());
    out
}

/// The ASCII words of `text`, in order.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// (keys, the English words expected in the flushed text, in order).
const TABLE: &[(&str, &[&str])] = &[
    // A single capital and Japanese
    ("MsaizunoTshatsu", &["M", "T"]),
    ("kyouhaMsaizu", &["M"]),
    ("Tshatsuwokau", &["T"]),
    ("yabaiTshatuyasann", &["T"]),
    ("Bkyuugurume", &["B"]),
    ("Xnitoukousuru", &["X"]),
    ("Xnotoukou", &["X"]),
    ("kyouhaXnitoukousuru", &["X"]),
    ("Xkaratoukousuru", &["X"]),
    ("Xhatanosii", &["X"]),
    ("Xwohiraku", &["X"]),
    ("Ynitoukousuru", &["Y"]),
    ("Nnitoukousuru", &["N"]),
    ("kyouhaA", &["A"]),
    ("I", &["I"]),
    // Capitalized words stay English
    ("Kyouha", &["Kyou"]),
    ("Tokyo", &["Tokyo"]),
    ("Takahashi", &["Takahashi"]),
    ("Satoshi", &["Satoshi"]),
    ("Kinoshita", &["Kinoshita"]),
    ("Nakano", &["Nakano"]),
    ("Plan", &["Plan"]),
    ("Snake", &["Snake"]),
    ("KeyBoard", &["KeyBoard"]),
    ("HTTPserver", &["HTTPserver"]),
    // A capitalized word, then Japanese from a particle
    ("Takahashiha", &["Takahashi"]),
    ("Satoshiha", &["Satoshi"]),
    ("Kinoshitadesu", &["Kinoshita"]),
    ("Nakanonisumu", &["Nakano"]),
    ("Tanakaga", &["Tanaka"]),
    ("Tanakagahashitta", &["Tanaka"]),
    ("Takahashihahashitta", &["Takahashi"]),
    ("Satoshinohon", &["Satoshi"]),
    ("Tanakatoikimasu", &["Tanaka"]),
    ("Kyouhaiitenki", &["Kyou"]),
    ("Tokyonisumu", &["Tokyo"]),
    ("Tokyonoshatsu", &["Tokyo"]),
    ("Githubdekaku", &["Github"]),
    ("Googlewotsukau", &["Google"]),
    ("McAfeeto", &["McAfee"]),
    ("PlanBdeiku", &["PlanB"]),
    ("TypeAnohou", &["TypeA"]),
    // Capitals, then Japanese
    ("AInituite", &["AI"]),
    ("AIdekiru", &["AI"]),
    ("OKdesu", &["OK"]),
    ("GPTnituite", &["GPT"]),
    ("OpenAIno", &["OpenAI"]),
    // Lowercase as before
    ("kyouhatest", &["test"]),
    ("googletokeiyakusuru", &["Google"]),
    ("githubnipushsuru", &["GitHub", "push"]),
    ("takahashi", &[]),
    ("toukyounisumu", &[]),
    // Not the spelling of 東京 (`toukyou`): the English word, as `tokyoha` was before.
    ("tokyonisumu", &["TOKYO"]),
];

/// Every row of [`TABLE`] flushes its English words and nothing else in letters.
///
/// Not yet (docs/capital-english-plan.md, 「実装したもの」): `Anisiyouka` and
/// `Agatanohito` stay `Anisiyouka` and `Agataの人` (the conversion reads 兄 and 県, so
/// no word starts after the `A`), and `TSyu-za-` is `tシューザー` (`s` and `yu` compose
/// to しゅ, so there is no clean cut after `TS`).
#[test]
fn capitals_mark_english() {
    let bad: Vec<String> = TABLE
        .iter()
        .filter_map(|(keys, want)| {
            let got = typed_judged(keys);
            (words(&got) != *want).then(|| format!("{keys} -> {got} (want {want:?})"))
        })
        .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}
