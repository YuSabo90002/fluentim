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
//! `converter = sweet|mitsume` (default `mitsume` since M008 T010) sits right
//! before `zenz_model`; an invalid value falls back to `mitsume` with one
//! warning. With no valid `threshold_nats` line the threshold in effect is
//! the converter's: `MITSUME_THRESHOLD_NATS` by default, the previous 2.7
//! (`SWEET_THRESHOLD_NATS`) with `converter = sweet`; likewise `strong_nats`
//! is `MITSUME_STRONG_NATS` (owner ruling 2026-12-16, the homophone hold
//! carried onto Mitsume) or the previous 1.39 (`SWEET_STRONG_NATS`).

use std::num::NonZeroU32;

use fluentim_input::{Comma, InputConfig, Punct};
use sweet_fcitx5::config::DEFAULT_LOG_EXCLUDE;
use sweet_fcitx5::{
    Converter, LogSettings, MITSUME_STRONG_NATS, MITSUME_THRESHOLD_NATS, SWEET_STRONG_NATS, SWEET_THRESHOLD_NATS, Settings,
    ZenzModel, parse_config,
};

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
converter = sweet
zenz_model = small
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
    s.converter = Converter::Sweet;
    s.zenz_model = ZenzModel::Small;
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
    assert_eq!(d.zenz_model, ZenzModel::Xsmall);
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
    let (s, w) = parse_config("hold = 1\nhold = 4\nzenz_model = small\nzenz_model = xsmall\n");
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(s.input.rule.hold, 4);
    assert_eq!(s.zenz_model, ZenzModel::Xsmall);
}

#[test]
fn e6_unknown_key_is_ignored_with_one_warning() {
    for key in ["foo", "right_context", "Hold", "stable-k"] {
        let text = format!("{ALL_SET}{key} = 1\n");
        let (s, w) = parse_config(&text);
        assert_eq!(s, all_set(), "{key}");
        assert_eq!(w.len(), 1, "{key}: {w:?}");
        assert!(w[0].contains("config.txt:13:"), "{w:?}");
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
        ("zenz_model", "large"),
        ("converter", "zenz"),
        ("converter", "Mitsume"),
        ("converter", ""),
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
        assert!(w[0].contains("config.txt:13:") && w[0].contains(key), "{w:?}");
        assert!(!w[0].contains('\n'));
        // ALL_SET has `converter = sweet` (not the default since M008 T010):
        // an invalid `threshold_nats` or `strong_nats` falls back to the sweet
        // converter's default.
        let want = match key {
            "threshold_nats" => format!("{SWEET_THRESHOLD_NATS:?}"),
            "strong_nats" => format!("{SWEET_STRONG_NATS:?}"),
            _ => default.value(key).unwrap(),
        };
        assert_eq!(s.value(key).unwrap(), want, "{key} = {value}");
        assert!(w[0].contains(&format!("既定値 {want}")), "names the default in effect: {w:?}");
        // Every other key keeps the value written.
        for other in sweet_fcitx5::config::KEYS.iter().filter(|k| **k != key) {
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
    for k in sweet_fcitx5::config::KEYS {
        assert!(line.contains(&format!("{k} = ")), "{line}");
    }
    assert!(line.contains("stable_k = 1") && line.contains("hold = 3"), "{line}");
    assert!(line.contains("punct = attach") && line.contains("zenz_model = xsmall"), "{line}");
}

/// The line of the defaults in effect (the D-Bus check's `DEFAULT_LINE` without the
/// `fluentim: config: ` prefix).
const DEFAULT_SUMMARY: &str = "threshold_nats = 1.0, strong_nats = 3.0, hold = 3, homophones = true, \
reselected = true, disagreement = true, unknown_word = true, punct = attach, comma = attach, stable_k = 1, \
converter = mitsume, zenz_model = xsmall";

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
    let keys = sweet_fcitx5::config::KEYS;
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
        b"hold", b"stable_k", b"punct", b"comma", b"period", b"zenz_model", b"threshold_nats", b"homophones", b"=", b"#", b" ",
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
fn m008_log_keys_follow_zenz_model_in_order() {
    let keys = sweet_fcitx5::config::KEYS;
    assert_eq!(keys.len(), 17);
    assert_eq!(&keys[..12], &[
        "threshold_nats", "strong_nats", "hold", "homophones", "reselected", "disagreement", "unknown_word",
        "punct", "comma", "stable_k", "converter", "zenz_model",
    ]);
    assert_eq!(&keys[12..], &["log", "log_xim", "log_unknown_apps", "log_english", "log_exclude"]);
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
            for other in sweet_fcitx5::config::KEYS.iter().filter(|k| **k != key) {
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
            "zenz_model = xsmall, log = off, log_xim = on, log_unknown_apps = on, log_english = on, log_exclude = {},slack",
            DEFAULT_LOG_EXCLUDE.join(",")
        )),
        "{line}"
    );
    // The twelve keys before keep their values and order.
    assert!(line.starts_with(DEFAULT_SUMMARY), "{line}");
}

// --- the converter ---------------------------------

#[test]
fn converter_key_sits_right_before_zenz_model() {
    let keys = sweet_fcitx5::config::KEYS;
    let c = keys.iter().position(|k| *k == "converter").unwrap();
    assert_eq!(keys[c + 1], "zenz_model");
    assert_eq!(Converter::default(), Converter::Mitsume);
    assert_eq!(Converter::Sweet.key(), "sweet");
    assert_eq!(Converter::Mitsume.key(), "mitsume");
    assert!(Settings::default().summary().contains("stable_k = 1, converter = mitsume, zenz_model = xsmall"));
}

#[test]
fn converter_reads_sweet_and_mitsume() {
    for (text, want) in [
        ("converter = mitsume\n", Converter::Mitsume),
        ("converter = sweet\n", Converter::Sweet),
        ("  converter=mitsume  # embedded\n", Converter::Mitsume),
        ("converter = mitsume\nconverter = sweet\n", Converter::Sweet),
    ] {
        let (s, w) = parse_config(text);
        assert!(w.is_empty(), "{text:?}: {w:?}");
        assert_eq!(s.converter, want, "{text:?}");
        assert_eq!(s.value("converter").unwrap(), want.key());
        assert!(s.summary().contains(&format!("converter = {}, zenz_model = xsmall", want.key())), "{}", s.summary());
    }
}

#[test]
fn invalid_converter_falls_back_to_mitsume_with_one_warning() {
    for value in ["zenz", "MITSUME", "both", "", "sweet mitsume"] {
        let text = format!("hold = 2\nconverter = sweet\nconverter = {value}\nstable_k = 3\n");
        let (s, w) = parse_config(&text);
        assert_eq!(w.len(), 1, "{value}: {w:?}");
        assert!(w[0].contains("config.txt:3:") && w[0].contains("converter"), "{w:?}");
        assert!(w[0].contains("既定値 mitsume"), "names the default: {w:?}");
        assert!(!w[0].contains('\n'));
        assert_eq!(s.converter, Converter::Mitsume, "{value}");
        assert_eq!(s.input.rule.threshold_nats, MITSUME_THRESHOLD_NATS, "the default converter's threshold");
        assert_eq!(s.input.rule.hold, 2);
        assert_eq!(s.input.stable_k.get(), 3);
    }
}

#[test]
fn mitsume_without_threshold_line_uses_the_mitsume_threshold() {
    assert_eq!(sweet_fcitx5::config::MITSUME_THRESHOLD_NATS, MITSUME_THRESHOLD_NATS);
    // No threshold line: the Mitsume default, in the rule and the summary
    // (also with no converter line: Mitsume is the default converter).
    for text in ["", "converter = mitsume\n", "hold = 2\nconverter = mitsume\n", "converter = mitsume\nzenz_model = small\n", "hold = 2\n"] {
        let (s, w) = parse_config(text);
        assert!(w.is_empty(), "{text:?}: {w:?}");
        assert_eq!(s.input.rule.threshold_nats, MITSUME_THRESHOLD_NATS, "{text:?}");
        assert!(s.summary().starts_with(&format!("threshold_nats = {MITSUME_THRESHOLD_NATS:?}, ")), "{}", s.summary());
    }
    // A threshold line wins, before or after the converter line, even when it
    // writes 2.7.
    for (text, want) in [
        ("threshold_nats = 3.5\nconverter = mitsume\n", 3.5),
        ("converter = mitsume\nthreshold_nats = 1.25\n", 1.25),
        ("converter = mitsume\nthreshold_nats = 2.7\n", 2.7),
    ] {
        let (s, w) = parse_config(text);
        assert!(w.is_empty(), "{text:?}: {w:?}");
        assert_eq!(s.input.rule.threshold_nats, want, "{text:?}");
    }
    // An invalid threshold line is no setting: the Mitsume default, named in
    // the warning, also when the converter line comes later.
    for text in ["threshold_nats = x\nconverter = mitsume\n", "converter = mitsume\nthreshold_nats = -1\n"] {
        let (s, w) = parse_config(text);
        assert_eq!(w.len(), 1, "{text:?}: {w:?}");
        assert!(w[0].contains("threshold_nats") && w[0].contains(&format!("既定値 {MITSUME_THRESHOLD_NATS:?}")), "{w:?}");
        assert_eq!(s.input.rule.threshold_nats, MITSUME_THRESHOLD_NATS, "{text:?}");
    }
    // A valid line, then an invalid one: the later line wins, back to the default.
    let (s, w) = parse_config("converter = mitsume\nthreshold_nats = 3.0\nthreshold_nats = no\n");
    assert_eq!(w.len(), 1, "{w:?}");
    assert_eq!(s.input.rule.threshold_nats, MITSUME_THRESHOLD_NATS);
    // The sweet converter (the previous default) keeps 2.7 without a
    // threshold line; an invalid one names 2.7.
    assert_eq!(SWEET_THRESHOLD_NATS, 2.7);
    for text in ["converter = sweet\n", "converter = mitsume\nconverter = sweet\n", "hold = 2\nconverter = sweet\n"] {
        let (s, w) = parse_config(text);
        assert!(w.is_empty(), "{text:?}: {w:?}");
        assert_eq!(s.input.rule.threshold_nats, SWEET_THRESHOLD_NATS, "{text:?}");
    }
    let (s, w) = parse_config("threshold_nats = x\nconverter = sweet\n");
    assert_eq!(w.len(), 1, "{w:?}");
    assert!(w[0].contains("既定値 2.7"), "{w:?}");
    assert_eq!(s.input.rule.threshold_nats, SWEET_THRESHOLD_NATS);
    // Nothing else changes with the converter (`strong_nats` follows it too,
    // checked below).
    let (s, _) = parse_config("converter = mitsume\n");
    for key in sweet_fcitx5::config::KEYS.iter().filter(|k| !["converter", "threshold_nats", "strong_nats"].contains(*k)) {
        assert_eq!(s.value(key), Settings::default().value(key), "{key}");
    }
}

#[test]
fn mitsume_without_strong_line_uses_the_mitsume_strong_nats() {
    assert_eq!(sweet_fcitx5::config::MITSUME_STRONG_NATS, MITSUME_STRONG_NATS);
    // No strong_nats line: the Mitsume default, in the rule and the summary.
    for text in ["converter = mitsume\n", "hold = 2\nconverter = mitsume\n", "converter = mitsume\nthreshold_nats = 2.5\n"] {
        let (s, w) = parse_config(text);
        assert!(w.is_empty(), "{text:?}: {w:?}");
        assert_eq!(s.input.rule.strong_nats, MITSUME_STRONG_NATS, "{text:?}");
        assert!(s.summary().contains(&format!("strong_nats = {MITSUME_STRONG_NATS:?}, ")), "{}", s.summary());
    }
    // A strong_nats line wins, before or after the converter line.
    for (text, want) in [
        ("strong_nats = 0.5\nconverter = mitsume\n", 0.5),
        ("converter = mitsume\nstrong_nats = 2.25\n", 2.25),
    ] {
        let (s, w) = parse_config(text);
        assert!(w.is_empty(), "{text:?}: {w:?}");
        assert_eq!(s.input.rule.strong_nats, want, "{text:?}");
    }
    // An invalid strong_nats line is no setting: the Mitsume default, named in
    // the warning, also when the converter line comes later.
    for text in ["strong_nats = x\nconverter = mitsume\n", "converter = mitsume\nstrong_nats = -1\n"] {
        let (s, w) = parse_config(text);
        assert_eq!(w.len(), 1, "{text:?}: {w:?}");
        assert!(w[0].contains("strong_nats") && w[0].contains(&format!("既定値 {MITSUME_STRONG_NATS:?}")), "{w:?}");
        assert_eq!(s.input.rule.strong_nats, MITSUME_STRONG_NATS, "{text:?}");
    }
    // A valid line, then an invalid one: the later line wins, back to the default.
    let (s, w) = parse_config("converter = mitsume\nstrong_nats = 3.0\nstrong_nats = no\n");
    assert_eq!(w.len(), 1, "{w:?}");
    assert_eq!(s.input.rule.strong_nats, MITSUME_STRONG_NATS);
    // No converter line: the default converter, Mitsume.
    assert_eq!(parse_config("").0.input.rule.strong_nats, MITSUME_STRONG_NATS);
    // The sweet converter keeps its own (previous) default, 1.39; an invalid
    // line names it.
    assert_eq!(SWEET_STRONG_NATS, 1.39);
    for text in ["converter = sweet\n", "converter = mitsume\nconverter = sweet\n"] {
        let (s, _) = parse_config(text);
        assert_eq!(s.input.rule.strong_nats, SWEET_STRONG_NATS, "{text:?}");
    }
    let (s, w) = parse_config("converter = sweet\nstrong_nats = -1\n");
    assert_eq!(w.len(), 1, "{w:?}");
    assert!(w[0].contains("既定値 1.39"), "{w:?}");
    assert_eq!(s.input.rule.strong_nats, SWEET_STRONG_NATS);
}

/// M008 T010: `converter = sweet` alone gives the previous default (the
/// summary of the IME's defaults before the flip), and only the converter,
/// `threshold_nats` and `strong_nats` differ from the new defaults.
#[test]
fn converter_sweet_alone_gives_the_previous_defaults() {
    const PREVIOUS: &str = "threshold_nats = 2.7, strong_nats = 1.39, hold = 3, homophones = true, \
reselected = true, disagreement = true, unknown_word = true, punct = attach, comma = attach, stable_k = 1, \
converter = sweet, zenz_model = xsmall";
    let (s, w) = parse_config("converter = sweet\n");
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(s.summary(), format!("{PREVIOUS}, {}", default_log_summary()));
    for key in sweet_fcitx5::config::KEYS.iter().filter(|k| !["converter", "threshold_nats", "strong_nats"].contains(*k)) {
        assert_eq!(s.value(key), Settings::default().value(key), "{key}");
    }
    assert_eq!(sweet_fcitx5::converter_thresholds(Converter::Sweet), (SWEET_THRESHOLD_NATS, SWEET_STRONG_NATS));
    assert_eq!(sweet_fcitx5::converter_thresholds(Converter::Mitsume), (MITSUME_THRESHOLD_NATS, MITSUME_STRONG_NATS));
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
