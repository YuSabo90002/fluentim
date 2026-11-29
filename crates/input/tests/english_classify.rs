//! sekkai M007 SC1, E1, E13, N3: the three word classes, from the lowercase spelling of
//! the keystrokes only.

use sekkai_input::{WordClass, classify};

fn variants(word: &str) -> Vec<String> {
    let mut first = word.to_string();
    if let Some(c) = first.get_mut(..1) {
        c.make_ascii_uppercase();
    }
    let alternating: String =
        word.chars().enumerate().map(|(i, c)| if i % 2 == 0 { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() }).collect();
    vec![word.to_string(), word.to_ascii_lowercase(), word.to_ascii_uppercase(), first, alternating]
}

/// sekkai M007 E1 (held-out): (a) letters left after romaji: English, listed or not,
/// short words and proper names included.
#[test]
fn letters_left_after_romaji_are_english() {
    for word in ["test", "desk", "the", "is", "of", "GitHub"] {
        for v in variants(word) {
            assert_eq!(classify(&v), WordClass::English, "{v}");
        }
    }
}

/// sekkai M007 E1 (held-out): (b) listed words that romaji reads without letters (the
/// small kana rows too: hello -> へっぉ) are readable both ways.
#[test]
fn listed_words_read_as_romaji_are_both() {
    for word in ["made", "kite", "time", "hello"] {
        for v in variants(word) {
            assert_eq!(classify(&v), WordClass::Both, "{v}");
        }
    }
}

/// sekkai M007 E1 (held-out), E13: (c) everything else is Japanese, one letter (a, I)
/// and short romaji (ka, no) included.
#[test]
fn other_words_are_japanese() {
    for word in ["kyou", "hon", "ka", "no", "a", "I"] {
        for v in variants(word) {
            assert_eq!(classify(&v), WordClass::Japanese, "{v}");
        }
    }
}

/// sekkai M007 E5, N3: the case never changes the class.
#[test]
fn case_does_not_change_the_class() {
    for word in ["test", "the", "github", "made", "hello", "kyou", "a", "x86-64", "kyouhatest"] {
        let class = classify(word);
        for v in variants(word) {
            assert_eq!(classify(&v), class, "{v}");
        }
    }
}
