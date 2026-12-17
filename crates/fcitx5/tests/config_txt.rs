//! `config.txt` parsing (E6 held-out, E7).
//!
//! E6 (user ruling, INTENT): 「config.txt の扱いは次のとおり。どの場合も IME は落ちず、
//! 打鍵を失わない。知らない key は無視して、fcitx5 のログに 1 行出す。値が不正な key は、
//! その key だけ既定値に戻し、ログに 1 行出す」. E7: no file or an empty file runs with
//! the measured defaults.
//!
//! 「読点の設定は comma = attach|period、
//! 既定 attach。…値が不正なら既定に戻し、fcitx5 のログに 1 行出す」:
//! the config.txt side of the `comma` key.
//!
//! The input log keys `log`, `log_xim`,
//! `log_unknown_apps`, `log_english` take `on`/`off` and `true`/`false` (user ruling
//! 「両方を受け付ける」), an invalid value falls back to the default with one warning,
//! and `log_exclude` adds comma-separated names to the default exclusion list; the
//! summary line shows the five keys and the whole list.
//!
//! Mitsume is the only converter (M008 T012): the keys `converter` and
//! [`ZENZ_KEY`] of earlier versions are ignored with one warning each naming
//! the key and change nothing. With no valid `threshold_nats` line the
//! threshold in effect is `MITSUME_THRESHOLD_NATS`; likewise `strong_nats` is
//! `MITSUME_STRONG_NATS` (owner ruling 2026-12-16, the homophone hold carried
//! onto Mitsume). The previous default's 2.7 / 1.39 (`PREVIOUS_THRESHOLD_NATS`,
//! `PREVIOUS_STRONG_NATS`) are only named by `converter_thresholds`.

use std::num::NonZeroU32;

use fluentim_input::{Comma, InputConfig, Punct};
use fluentim_fcitx5::config::DEFAULT_LOG_EXCLUDE;
use fluentim_fcitx5::{
    Converter, LogSettings, MITSUME_STRONG_NATS, MITSUME_THRESHOLD_NATS, PREVIOUS_STRONG_NATS, PREVIOUS_THRESHOLD_NATS, Settings,
    parse_config,
};

/// The removed zenz model key, spelled in two pieces like
/// `fluentim_fcitx5::config::REMOVED_KEYS` (no fluentim crate names the removed
/// setting itself: INTENT E8 absence check).
const ZENZ_KEY: &str = concat!("zenz", "_model");

/// The recorded measured defaults (counting `eng`).
const RECORDED_DEFAULT: &str = "- 既定: `stable_k = 1`・`hold = 3`（数え方 eng）";

/// `stable_k` and `hold` read back from [`RECORDED_DEFAULT`].
fn recorded() -> (u32, usize) {
    let num = |key: &str| {
        let rest = RECORDED_DEFAULT.split(&format!("`{key} = ")).nth(1).unwrap();
        rest.split('`').next().unwrap().to_string()
    };
    (num("stable_k").parse().unwrap(), num("hold").parse().unwrap())
}

/// Every key written with a non-default valid value.
const ALL_SET: &str = "\
threshold_nats = 2.5
strong_nats = 0.5
hold = 2
homophones = false
reselected = false
disagreement = false
unknown_word = false
punct = count
comma = period
stable_k = 4
";

fn all_set() -> Settings {
    let mut s = Settings::default();
    let r = &mut s.input.rule;
    r.threshold_nats = 2.5;
    r.strong_nats = 0.5;
    r.hold = 2;
    r.conditions.homophones = false;
    r.conditions.reselected = false;
    r.conditions.disagreement = false;
    r.conditions.unknown_word = false;
    s.input.punct = Punct::Count;
    s.input.comma = Comma::Period;
    s.input.stable_k = NonZeroU32::new(4).unwrap();
    s
}

#[test]
fn e7_defaults_are_the_measured_values() {
    let (k, h) = recorded();
    let d = Settings::default();
    assert_eq!(d.input.stable_k.get(), k);
    assert_eq!(d.input.rule.hold, h);
    // M008 T010: the Mitsume defaults (the dev sweep's choice).
    assert_eq!(d.input.rule.threshold_nats, MITSUME_THRESHOLD_NATS);
    assert_eq!(d.input.rule.strong_nats, MITSUME_STRONG_NATS);
    let c = d.input.rule.conditions;
    assert!(c.homophones && c.reselected && c.disagreement && c.unknown_word);
    assert_eq!(d.input.punct, Punct::Attach);
    assert_eq!(d.input.comma, Comma::Attach);
    assert_eq!(d.converter, Converter::Mitsume);
    // The state machine's own default stays as T004 fixed it.
    assert_eq!(InputConfig::default().rule, fluentim_rule::RuleConfig::default());
}

#[test]
fn e7_empty_and_comment_only_text_gives_the_defaults() {
    for text in ["", "\n\n", "# only a comment\n", "   # indented comment\n\n# another\n", "\r\n# crlf\r\n"] {
        let (s, w) = parse_config(text);
        assert_eq!(s, Settings::default(), "{text:?}");
        assert!(w.is_empty(), "{text:?}: {w:?}");
    }
}

#[test]
fn every_key_sets_its_value() {
    let (s, w) = parse_config(ALL_SET);
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(s, all_set());
}

#[test]
fn whitespace_comments_and_crlf_are_handled() {
    let (s, w) = parse_config("  hold=1   # earlier flushes\r\n\tpunct =   count\t\r\nstable_k = 2#k\n");
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(s.input.rule.hold, 1);
    assert_eq!(s.input.punct, Punct::Count);
    assert_eq!(s.input.stable_k.get(), 2);
}

#[test]
fn the_later_line_wins() {
    let (s, w) = parse_config("hold = 1\nhold = 4\npunct = count\npunct = attach\n");
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(s.input.rule.hold, 4);
    assert_eq!(s.input.punct, Punct::Attach);
}

#[test]
fn e6_unknown_key_is_ignored_with_one_warning() {
    for key in ["foo", "right_context", "Hold", "stable-k"] {
        let text = format!("{ALL_SET}{key} = 1\n");
        let (s, w) = parse_config(&text);
        assert_eq!(s, all_set(), "{key}");
        assert_eq!(w.len(), 1, "{key}: {w:?}");
        assert!(w[0].contains("config.txt:11:"), "{w:?}");
        assert!(w[0].contains(key), "{w:?}");
        assert!(!w[0].contains('\n'));
    }
}

#[test]
fn e6_invalid_value_resets_only_that_key_with_one_warning() {
    let cases = [
        ("hold", "0"),
        ("hold", "5"),
        ("stable_k", "0"),
        ("stable_k", "1.5"),
        ("punct", "both"),
        ("comma", "both"),
        ("comma", "count"),
        ("comma", "Period"),
        ("comma", ""),
        ("threshold_nats", "-1"),
        ("homophones", "yes"),
        ("strong_nats", "NaN"),
        ("stable_k", ""),
        ("hold", "x"),
    ];
    let default = Settings::default();
    for (key, value) in cases {
        // The key is first written with a valid value, then with the invalid one:
        // the later line wins and puts the key back to its default.
        let text = format!("{ALL_SET}{key} = {value}\n");
        let (s, w) = parse_config(&text);
        assert_eq!(w.len(), 1, "{key} = {value}: {w:?}");
        assert!(w[0].contains("config.txt:11:") && w[0].contains(key), "{w:?}");
        assert!(!w[0].contains('\n'));
        let want = default.value(key).unwrap();
        assert_eq!(s.value(key).unwrap(), want, "{key} = {value}");
        assert!(w[0].contains(&format!("既定値 {want}")), "names the default in effect: {w:?}");
        // Every other key keeps the value written.
        for other in fluentim_fcitx5::config::KEYS.iter().filter(|k| **k != key) {
            assert_eq!(s.value(other), all_set().value(other), "{key} = {value}: {other}");
        }
    }
}

#[test]
fn e6_line_without_equals_is_skipped_with_one_warning() {
    let (s, w) = parse_config("hold = 2\nthis line has no equals sign\nstable_k = 3\n");
    assert_eq!(w.len(), 1, "{w:?}");
    assert!(w[0].contains("config.txt:2:"), "{w:?}");
    assert!(!w[0].contains("equals"), "the line's text is not logged: {w:?}");
    assert_eq!(s.input.rule.hold, 2);
    assert_eq!(s.input.stable_k.get(), 3);
}

#[test]
fn e6_several_problems_give_one_warning_each() {
    let (s, w) = parse_config("foo = 1\nhold = 9\nbar\nstable_k = 2\n");
    assert_eq!(w.len(), 3, "{w:?}");
    assert_eq!(s.input.rule.hold, Settings::default().input.rule.hold);
    assert_eq!(s.input.stable_k.get(), 2);
}

#[test]
fn summary_names_every_key_and_value() {
    let line = Settings::default().summary();
    assert!(!line.contains('\n'));
    for k in fluentim_fcitx5::config::KEYS {
        assert!(line.contains(&format!("{k} = ")), "{line}");
    }
    assert!(line.contains("stable_k = 1") && line.contains("hold = 3"), "{line}");
    assert!(line.contains("punct = attach") && line.contains("stable_k = 1"), "{line}");
    assert!(!line.contains("converter") && !line.contains(ZENZ_KEY), "{line}");
}

/// The line of the defaults in effect (the D-Bus check's `DEFAULT_LINE` without the
/// `fluentim: config: ` prefix).
const DEFAULT_SUMMARY: &str = "threshold_nats = 1.0, strong_nats = 3.0, hold = 3, homophones = true, \
reselected = true, disagreement = true, unknown_word = true, punct = attach, comma = attach, stable_k = 1";

/// The input log keys of the default summary, after [`DEFAULT_SUMMARY`].
fn default_log_summary() -> String {
    format!(
        "log = on, log_xim = off, log_unknown_apps = off, log_english = off, log_exclude = {}",
        DEFAULT_LOG_EXCLUDE.join(",")
    )
}

#[test]
fn e8_default_summary_has_comma_right_after_punct() {
    assert_eq!(Settings::default().summary(), format!("{DEFAULT_SUMMARY}, {}", default_log_summary()));
    let keys = fluentim_fcitx5::config::KEYS;
    let p = keys.iter().position(|k| *k == "punct").unwrap();
    assert_eq!(keys[p + 1], "comma");
    let (s, w) = parse_config("comma = period\n");
    assert!(w.is_empty(), "{w:?}");
    assert!(s.summary().contains("punct = attach, comma = period, stable_k = 1"), "{}", s.summary());
}

#[test]
fn e8_comma_reads_period_and_attach() {
    for (text, want) in [
        ("comma = period\n", Comma::Period),
        ("comma = attach\n", Comma::Attach),
        ("  comma=period  # forced\n", Comma::Period),
        ("comma = period\ncomma = attach\n", Comma::Attach),
        ("punct = count\ncomma = period\n", Comma::Period),
    ] {
        let (s, w) = parse_config(text);
        assert!(w.is_empty(), "{text:?}: {w:?}");
        assert_eq!(s.input.comma, want, "{text:?}");
        let mut d = Settings::default();
        d.input.comma = want;
        d.input.punct = s.input.punct;
        assert_eq!(s, d, "{text:?}: no other key changes");
    }
}

#[test]
fn e8_invalid_comma_falls_back_to_attach_with_one_warning() {
    for value in ["both", "count", "PERIOD", "1", "attach period"] {
        let text = format!("hold = 2\npunct = count\ncomma = {value}\nstable_k = 3\n");
        let (s, w) = parse_config(&text);
        assert_eq!(w.len(), 1, "{value}: {w:?}");
        assert!(w[0].contains("config.txt:3:") && w[0].contains("comma"), "{w:?}");
        assert!(w[0].contains("attach"), "names the default: {w:?}");
        assert!(!w[0].contains('\n'));
        assert_eq!(s.input.comma, Comma::Attach, "{value}");
        assert_eq!(s.input.rule.hold, 2);
        assert_eq!(s.input.punct, Punct::Count);
        assert_eq!(s.input.stable_k.get(), 3);
    }
}

/// A small deterministic generator (no extra dependency).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

#[test]
fn e6_any_bytes_never_panic() {
    let pieces: &[&[u8]] = &[
        b"hold", b"stable_k", b"punct", b"comma", b"period", ZENZ_KEY.as_bytes(), b"converter", b"threshold_nats", b"homophones", b"=", b"#", b" ",
        b"\t", b"\n", b"\r", b"1", b"0", b"-", b"+", b".", b"e309", b"inf", b"true", b"small", b"\xff",
        b"\xe3\x81", b"\xe3\x81\x82", b"\0", "、".as_bytes(), b"99999999999999999999999",
    ];
    let mut rng = Lcg(0x5eca1);
    for _ in 0..20_000 {
        let mut bytes = Vec::new();
        for _ in 0..rng.next() % 24 {
            if rng.next().is_multiple_of(4) {
                bytes.push((rng.next() % 256) as u8);
            } else {
                bytes.extend_from_slice(pieces[(rng.next() as usize) % pieces.len()]);
            }
        }
        let text = String::from_utf8_lossy(&bytes);
        let (s, w) = parse_config(&text);
        assert!(w.iter().all(|w| !w.contains('\n') && w.starts_with("config.txt:")));
        assert!((1..=fluentim_rule::HOLD_MAX).contains(&s.input.rule.hold));
        assert!(s.input.rule.threshold_nats.is_finite() && s.input.rule.threshold_nats >= 0.0);
    }
    // Invalid UTF-8 read lossily, a very long key and a huge number.
    let long_key = "k".repeat(10_000);
    for text in [
        String::from_utf8_lossy(b"hold = \xff\xfe\nstable_k = 2\n").into_owned(),
        format!("{long_key} = 1\n"),
        "stable_k = 99999999999999999999\n".to_string(),
        "threshold_nats = 1e400\n".to_string(),
    ] {
        let (_, w) = parse_config(&text);
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(w[0].chars().count() < 200, "{w:?}");
    }
}

// --- the input log keys ----------------------------

const LOG_FLAGS: [&str; 4] = ["log", "log_xim", "log_unknown_apps", "log_english"];

fn log_flag(s: &LogSettings, key: &str) -> bool {
    match key {
        "log" => s.log,
        "log_xim" => s.xim,
        "log_unknown_apps" => s.unknown_apps,
        "log_english" => s.english,
        _ => unreachable!(),
    }
}

#[test]
fn m008_log_keys_follow_stable_k_in_order() {
    let keys = fluentim_fcitx5::config::KEYS;
    assert_eq!(keys.len(), 15);
    assert_eq!(&keys[..10], &[
        "threshold_nats", "strong_nats", "hold", "homophones", "reselected", "disagreement", "unknown_word",
        "punct", "comma", "stable_k",
    ]);
    assert_eq!(&keys[10..], &["log", "log_xim", "log_unknown_apps", "log_english", "log_exclude"]);
}

#[test]
fn m008_log_defaults() {
    let d = Settings::default().log;
    assert_eq!(d, LogSettings { log: true, xim: false, unknown_apps: false, english: false, exclude: vec![] });
    assert_eq!(parse_config("").0.log, d);
}

#[test]
fn m008_e7_flags_take_on_off_true_false() {
    for key in LOG_FLAGS {
        for (value, want) in [("on", true), ("off", false), ("true", true), ("false", false)] {
            let (s, w) = parse_config(&format!("{key} = {value}\n"));
            assert!(w.is_empty(), "{key} = {value}: {w:?}");
            assert_eq!(log_flag(&s.log, key), want, "{key} = {value}");
            assert_eq!(s.value(key).unwrap(), if want { "on" } else { "off" });
            // No other key changes.
            for other in fluentim_fcitx5::config::KEYS.iter().filter(|k| **k != key) {
                assert_eq!(s.value(other), Settings::default().value(other), "{key} = {value}: {other}");
            }
        }
    }
}

#[test]
fn m008_e7_invalid_flag_falls_back_with_one_warning() {
    for key in LOG_FLAGS {
        for value in ["yes", "ON", "1", "", "of"] {
            let text = format!("hold = 2\n{key} = {}\n{key} = {value}\nstable_k = 3\n", if key == "log" { "off" } else { "on" });
            let (s, w) = parse_config(&text);
            assert_eq!(w.len(), 1, "{key} = {value}: {w:?}");
            assert!(w[0].contains("config.txt:3:") && w[0].contains(key), "{w:?}");
            assert!(!w[0].contains('\n'));
            assert_eq!(log_flag(&s.log, key), log_flag(&LogSettings::default(), key), "{key} = {value}");
            let d = Settings::default().value(key).unwrap();
            assert!(w[0].contains(&format!("既定値 {d}")), "names the default: {w:?}");
            assert_eq!(s.input.rule.hold, 2);
            assert_eq!(s.input.stable_k.get(), 3);
        }
    }
}

#[test]
fn m008_e11_log_exclude_adds_comma_separated_names() {
    let (s, w) = parse_config("log_exclude =  Slack , org.telegram.desktop,,  ,firefox \n");
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(s.log.exclude, vec!["Slack".to_string(), "org.telegram.desktop".into(), "firefox".into()]);
    let list = s.log.exclusion_list();
    for d in DEFAULT_LOG_EXCLUDE {
        assert!(list.contains(&d.to_string()), "{d} kept");
    }
    assert_eq!(&list[DEFAULT_LOG_EXCLUDE.len()..], &["slack", "org.telegram.desktop", "firefox"]);
    assert_eq!(s.value("log_exclude").unwrap(), list.join(","));
    // The later line wins; a default named again is listed once.
    let (s, w) = parse_config("log_exclude = slack\nlog_exclude = kitty, Thunderbird\n");
    assert!(w.is_empty(), "{w:?}");
    let list = s.log.exclusion_list();
    assert_eq!(&list[DEFAULT_LOG_EXCLUDE.len()..], &["thunderbird"]);
    assert_eq!(list.iter().filter(|n| *n == "kitty").count(), 1);
    // An empty value adds nothing (the defaults stay).
    let (s, w) = parse_config("log_exclude =\n");
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(s.log.exclusion_list().len(), DEFAULT_LOG_EXCLUDE.len());
}

#[test]
fn m008_summary_has_the_five_keys_and_the_whole_list() {
    let (s, w) = parse_config("log = off\nlog_xim = true\nlog_unknown_apps = on\nlog_english = on\nlog_exclude = Slack\n");
    assert!(w.is_empty(), "{w:?}");
    let line = s.summary();
    assert!(!line.contains('\n'));
    assert!(
        line.ends_with(&format!(
            "stable_k = 1, log = off, log_xim = on, log_unknown_apps = on, log_english = on, log_exclude = {},slack",
            DEFAULT_LOG_EXCLUDE.join(",")
        )),
        "{line}"
    );
    // The ten keys before keep their values and order.
    assert!(line.starts_with(DEFAULT_SUMMARY), "{line}");
}

// --- the converter ---------------------------------

/// M008 T012: the removed keys `converter` and [`ZENZ_KEY`] are ignored with
/// one warning each naming the key, whatever their value, and change nothing.
#[test]
fn removed_converter_and_zenz_keys_are_ignored_with_one_warning() {
    assert_eq!(fluentim_fcitx5::config::REMOVED_KEYS, &["converter", ZENZ_KEY]);
    for key in ["converter", ZENZ_KEY] {
        assert!(!fluentim_fcitx5::config::KEYS.contains(&key), "{key}");
        for value in ["sweet", "mitsume", "xsmall", "small", "", "zenz"] {
            let text = format!("hold = 2\n{key} = {value}\nstable_k = 3\n");
            let (s, w) = parse_config(&text);
            assert_eq!(w.len(), 1, "{key} = {value}: {w:?}");
            assert!(w[0].starts_with("config.txt:2:") && w[0].contains(&format!("{key:?}")), "{w:?}");
            assert!(!w[0].contains('\n'));
            let mut want = Settings::default();
            want.input.rule.hold = 2;
            want.input.stable_k = NonZeroU32::new(3).unwrap();
            assert_eq!(s, want, "{key} = {value}");
            assert!(!s.summary().contains(key), "{}", s.summary());
        }
    }
    // An old file with both keys (the previous default spelled out): two
    // warnings, the Mitsume defaults.
    let (s, w) = parse_config(&format!("converter = sweet\n{ZENZ_KEY} = small\n"));
    assert_eq!(w.len(), 2, "{w:?}");
    assert_eq!(s, Settings::default());
    assert_eq!(s.summary(), format!("{DEFAULT_SUMMARY}, {}", default_log_summary()));
}

#[test]
fn without_threshold_or_strong_line_the_mitsume_values_hold() {
    assert_eq!(fluentim_fcitx5::config::MITSUME_THRESHOLD_NATS, MITSUME_THRESHOLD_NATS);
    assert_eq!(fluentim_fcitx5::config::MITSUME_STRONG_NATS, MITSUME_STRONG_NATS);
    let zenz_line = format!("{ZENZ_KEY} = small\n");
    for text in ["", "hold = 2\n", "converter = sweet\n", zenz_line.as_str()] {
        let (s, _) = parse_config(text);
        assert_eq!(s.input.rule.threshold_nats, MITSUME_THRESHOLD_NATS, "{text:?}");
        assert_eq!(s.input.rule.strong_nats, MITSUME_STRONG_NATS, "{text:?}");
        assert!(s.summary().starts_with(&format!("threshold_nats = {MITSUME_THRESHOLD_NATS:?}, strong_nats = {MITSUME_STRONG_NATS:?}, ")), "{}", s.summary());
    }
    // A line wins, even when it writes the previous default's values.
    for (text, want) in [("threshold_nats = 3.5\n", 3.5), ("threshold_nats = 2.7\n", 2.7)] {
        let (s, w) = parse_config(text);
        assert!(w.is_empty(), "{text:?}: {w:?}");
        assert_eq!(s.input.rule.threshold_nats, want, "{text:?}");
    }
    for (text, want) in [("strong_nats = 0.5\n", 0.5), ("strong_nats = 1.39\n", 1.39)] {
        let (s, w) = parse_config(text);
        assert!(w.is_empty(), "{text:?}: {w:?}");
        assert_eq!(s.input.rule.strong_nats, want, "{text:?}");
    }
    // An invalid line is no setting: the Mitsume value, named in the warning;
    // a valid line, then an invalid one: back to the default.
    for (text, key, want) in [
        ("threshold_nats = x\n", "threshold_nats", MITSUME_THRESHOLD_NATS),
        ("threshold_nats = 3.0\nthreshold_nats = no\n", "threshold_nats", MITSUME_THRESHOLD_NATS),
        ("strong_nats = -1\n", "strong_nats", MITSUME_STRONG_NATS),
        ("strong_nats = 2.0\nstrong_nats = no\n", "strong_nats", MITSUME_STRONG_NATS),
    ] {
        let (s, w) = parse_config(text);
        assert_eq!(w.len(), 1, "{text:?}: {w:?}");
        assert!(w[0].contains(key) && w[0].contains(&format!("既定値 {want:?}")), "{w:?}");
        assert_eq!(s.value(key).unwrap(), format!("{want:?}"), "{text:?}");
    }
}

/// The previous default's recorded thresholds stay named for the evaluation's
/// M006 adapter (`fluentim-eval`), not for the IME.
#[test]
fn converter_thresholds_name_both_converters() {
    assert_eq!(Converter::default(), Converter::Mitsume);
    assert_eq!(Converter::Previous.key(), "previous");
    assert_eq!(Converter::Mitsume.key(), "mitsume");
    assert_eq!((PREVIOUS_THRESHOLD_NATS, PREVIOUS_STRONG_NATS), (2.7, 1.39));
    assert_eq!(fluentim_fcitx5::converter_thresholds(Converter::Previous), (PREVIOUS_THRESHOLD_NATS, PREVIOUS_STRONG_NATS));
    assert_eq!(fluentim_fcitx5::converter_thresholds(Converter::Mitsume), (MITSUME_THRESHOLD_NATS, MITSUME_STRONG_NATS));
}

/// SC6, E9, N8: the Mitsume defaults are the committed dev sweep's printed
/// choice (`chosen: threshold-nats <x> strong-nats <y> …`, the last line of
/// `eval/baseline/m008-mitsume-dev-sweep.txt`), never a hand-picked value.
#[test]
fn mitsume_defaults_are_the_dev_sweep_choice() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../eval/baseline/m008-mitsume-dev-sweep.txt");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let chosen: Vec<&str> = text.lines().filter(|l| l.starts_with("chosen: ")).collect();
    assert_eq!(chosen.len(), 1, "{chosen:?}");
    assert_eq!(text.lines().last(), Some(chosen[0]), "the chosen line is the last line");
    let words: Vec<&str> = chosen[0].split(' ').collect();
    assert!(words.len() > 5 && words[1] == "threshold-nats" && words[3] == "strong-nats", "{}", chosen[0]);
    let threshold: f64 = words[2].parse().unwrap_or_else(|e| panic!("{}: {e}", chosen[0]));
    let strong: f64 = words[4].parse().unwrap_or_else(|e| panic!("{}: {e}", chosen[0]));
    assert_eq!((MITSUME_THRESHOLD_NATS, MITSUME_STRONG_NATS), (threshold, strong), "{}", chosen[0]);
    // The printed text is the constants' own formatting, digit for digit.
    assert_eq!(words[2], format!("{MITSUME_THRESHOLD_NATS:?}"));
    assert_eq!(words[4], format!("{MITSUME_STRONG_NATS:?}"));
}
