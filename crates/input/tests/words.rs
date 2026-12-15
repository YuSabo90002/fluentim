//! fluentim's own English word lookup over the SCOWL list only
//! (`fluentim_input::words`).

use fluentim_input::kana::to_hiragana;
use fluentim_input::words::{index_word, is_known_word, split_words};

#[test]
fn listed_words_are_known_in_any_case() {
    for w in ["made", "kite", "test", "time", "hello", "Test", "HELLO"] {
        assert!(is_known_word(w), "{w}");
    }
}

/// These came only from the dropped english.tsv / tech_terms.tsv / vrchat.tsv.
#[test]
fn dropped_table_spellings_are_not_known() {
    for w in ["ime", "IME", "ubuntu", "Ubuntu", "api", "API", "", "a", "helloo"] {
        assert!(!is_known_word(w), "{w}");
    }
}

#[test]
fn reading_index_maps_readings_to_words() {
    assert_eq!(index_word("てst"), Some("test"));
    assert_eq!(index_word("ぶsy"), Some("busy"));
    assert_eq!(index_word("これ"), None);
    // The final consonant doubled by the next word's first key.
    assert_eq!(index_word("てsっ"), Some("test"));
}

#[test]
fn letter_runs_join_across_little_kana() {
    let raw = "kyouhasystemctl";
    let reading = to_hiragana(raw);
    assert_eq!(reading, "きょうはsysてmctl");
    assert_eq!(split_words(raw, &reading), vec![("sysてmctl".to_string(), "systemctl".to_string())]);
    // One run alone, or runs far apart, are not joined.
    assert!(split_words("kinoutest", &to_hiragana("kinoutest")).is_empty());
    let raw = "bxkaisyanox";
    assert!(split_words(raw, &to_hiragana(raw)).is_empty());
}
