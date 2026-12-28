//! `edit`: one key changes, everything else in the text stays.

use fluentim_config::edit::{remove_key, set_key};
use fluentim_config::{KEYS, Settings, parse_config};

const TEXT: &str = "\
# my settings
hold = 1          # flush early
  comma=period

foo = bar
not a setting
hold = 2 # this one wins
";

/// A valid value that is not the default, for each key.
fn other_value(key: &str) -> &'static str {
    match key {
        "judgment" => "marginal",
        "threshold_nats" => "2.5",
        "strong_nats" => "0.5",
        "hold" => "4",
        "homophones" | "reselected" | "disagreement" | "unknown_word" => "false",
        "punct" => "count",
        "comma" => "period",
        "stable_k" => "3",
        "learn" => "off",
        "log" | "log_xim" | "log_unknown_apps" | "log_english" | "edit" => "on",
        "log_exclude" => "myapp, 日本語アプリ",
        "pending" => "bracket",
        _ => panic!("no value for {key}"),
    }
}

#[test]
fn replaces_only_the_value_in_effect() {
    assert_eq!(set_key(TEXT, "hold", "4").unwrap(), TEXT.replace("hold = 2 #", "hold = 4 #"));
    assert_eq!(set_key(TEXT, "comma", "attach").unwrap(), TEXT.replace("comma=period", "comma=attach"));
}

#[test]
fn adds_a_missing_key_at_the_end() {
    assert_eq!(set_key(TEXT, "learn", "off").unwrap(), format!("{TEXT}learn = off\n"));
    assert_eq!(set_key("", "learn", "off").unwrap(), "learn = off\n");
    assert_eq!(set_key("hold = 1", "learn", "off").unwrap(), "hold = 1\nlearn = off\n");
    assert_eq!(set_key("# learn = on\n", "learn", "off").unwrap(), "# learn = on\nlearn = off\n");
}

#[test]
fn keeps_windows_line_endings() {
    let text = "hold = 1\r\nlearn = on\r\n";
    assert_eq!(set_key(text, "hold", "2").unwrap(), "hold = 2\r\nlearn = on\r\n");
    assert_eq!(set_key(text, "edit", "on").unwrap(), "hold = 1\r\nlearn = on\r\nedit = on\r\n");
    assert_eq!(remove_key(text, "hold"), "learn = on\r\n");
}

#[test]
fn fills_and_empties_a_value() {
    assert_eq!(set_key("log_exclude =# none\n", "log_exclude", "a").unwrap(), "log_exclude = a # none\n");
    assert_eq!(set_key("log_exclude = \n", "log_exclude", "a").unwrap(), "log_exclude = a\n");
    assert_eq!(set_key("log_exclude = a\n", "log_exclude", "").unwrap(), "log_exclude = \n");
    assert_eq!(set_key("", "log_exclude", "").unwrap(), "log_exclude =\n");
}

#[test]
fn removes_every_line_of_the_key() {
    assert_eq!(remove_key(TEXT, "hold"), "# my settings\n  comma=period\n\nfoo = bar\nnot a setting\n");
    assert_eq!(remove_key(TEXT, "learn"), TEXT);
}

#[test]
fn refuses_what_the_file_cannot_hold() {
    for (key, value) in [("hold", "9"), ("learn", "maybe"), ("foo", "1"), ("converter", "x"), ("log_exclude", "a#b"), ("log_exclude", "a\nlog = on")] {
        assert!(set_key(TEXT, key, value).is_err(), "{key} = {value:?}");
    }
}

/// The parser reads back what was set, and no other key moves.
#[test]
fn every_key_round_trips() {
    let every: String = KEYS.iter().map(|k| format!("{k} = {}  # note\n", other_value(k))).collect();
    for text in ["", TEXT, &every] {
        let (before, warnings) = parse_config(text);
        for key in KEYS {
            let mut want = parse_config(&format!("{key} = {}", other_value(key))).0;
            let changed = set_key(text, key, other_value(key)).unwrap();
            let (after, w) = parse_config(&changed);
            assert_eq!(after.value(key), want.value(key), "{key}");
            assert_eq!(w, warnings, "{key}");
            want = parse_config(&remove_key(&changed, key)).0;
            assert_eq!(want.value(key), Settings::default().value(key), "{key}");
            for other in KEYS.iter().filter(|k| *k != key) {
                assert_eq!(after.value(other), before.value(other), "{key} moved {other}");
                assert_eq!(want.value(other), before.value(other), "removing {key} moved {other}");
            }
        }
    }
}
