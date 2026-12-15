//! English / Japanese word classes on fluentim's own pieces: the composer of
//! [`crate::kana`] and the SCOWL-only word lookup of [`crate::words`]. The rules and
//! contracts are those of [`crate::classify`] and [`crate::english_word`] (the
//! shared core in `english.rs`); only the reading, the known-word test and the word
//! split differ, so `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` are not read.

use crate::english::{Words, classify_with, english_word_with};
use crate::{WordClass, kana, words};

const OWN: Words = Words { read: kana::to_hiragana, is_known_word: words::is_known_word, split_words: words::split_words };

/// [`crate::classify`] with the own composer and the SCOWL list only.
pub fn classify(keys: &str) -> WordClass {
    classify_with(&OWN, keys)
}

/// [`crate::english_word`] with the own composer and the SCOWL list only.
pub fn english_word(run: &str) -> Option<(usize, WordClass)> {
    english_word_with(&OWN, run)
}
