//! The settings file `$XDG_CONFIG_HOME/fluentim/config.txt`.
//!
//! One `key = value` per line; `#` starts a comment that runs to the end of
//! the line; blank lines are skipped. The first `=` splits the key from the
//! value and both are trimmed. When a key appears twice, the later line wins.
//!
//! [`parse_config`] is a pure function from the file's text to the settings
//! and the warnings; it reads no file (the addon reads the file).
//! An unknown key is ignored with one warning, and a key whose value is
//! invalid falls back to its default with one warning while the other keys
//! keep their values. An empty text gives
//! [`Settings::default`] (E7). Warnings name the line number and the key and
//! never contain typed text.
//!
//! The defaults of `stable_k` and `hold` are measured values (`stable_k = 1`,
//! `hold = 3`, counting `eng`). The others are `converter = mitsume` (M008
//! T010, after `eval/baseline/m008-default-check.txt` ended `verdict: pass`),
//! threshold [`MITSUME_THRESHOLD_NATS`] and strong [`MITSUME_STRONG_NATS`] (the
//! committed dev sweep's choice), all hold conditions on, `punct = attach`,
//! `comma = attach` and `zenz_model = xsmall`.
//!
//! `converter` chooses what converts: `mitsume` (the embedded Mitsume engine
//! with mitsume-v1-nano, the default) or `sweet` (sweet-engine with zenz, the
//! previous default, kept until its path is removed). With `converter = sweet`
//! and no valid `threshold_nats` line, the threshold in effect is the previous
//! default [`SWEET_THRESHOLD_NATS`] (the own runtime's recorded
//! re-calibration, the threshold suffix of
//! `eval/baseline/own-x86_64-xsmall.txt`'s `args:`), and with no valid
//! `strong_nats` line the strong-homophone gap is [`SWEET_STRONG_NATS`], so
//! `converter = sweet` alone gives the previous default's behaviour.
//! `fluentim_rule::RuleConfig::default()` is left as is; the defaults live in
//! this layer.
//!
//! The input log keys are `log` (default `on`),
//! `log_xim`, `log_unknown_apps`, `log_english` (default `off`) and `log_exclude`
//! (application names added to [`DEFAULT_LOG_EXCLUDE`]; the defaults cannot be
//! removed). The four flags accept `on`/`off` and `true`/`false` and are shown as
//! `on`/`off`; the summary shows the whole exclusion list.

use std::num::NonZeroU32;

use fluentim_input::{Comma, InputConfig, Punct, parse_comma};
use fluentim_rule::{Conditions, RuleConfig, check_hold, check_nats, parse_punct, parse_stable_k};

use crate::ZenzModel;

/// The measured `stable_k` default (counting `eng`).
pub const DEFAULT_STABLE_K: NonZeroU32 = NonZeroU32::MIN;
/// The measured `hold` default.
pub const DEFAULT_HOLD: usize = 3;

/// The `threshold_nats` in effect with `converter = mitsume` when
/// `config.txt` does not set it: the `chosen:` threshold of the committed dev
/// sweep `eval/baseline/m008-mitsume-dev-sweep.txt` (M008 T008, INTENT E9).
pub const MITSUME_THRESHOLD_NATS: f64 = 1.0;

/// The `strong_nats` in effect with `converter = mitsume` when `config.txt`
/// does not set it: the gap of the last segment's Mitsume candidates (its
/// reading converted alone) at or below which the homophone condition holds
/// it (owner ruling 2026-12-16, the homophone hold carried onto Mitsume).
/// The `chosen:` strong-nats of the same dev sweep (swept with
/// `threshold_nats`, M008 T008).
pub const MITSUME_STRONG_NATS: f64 = 3.0;

/// The `threshold_nats` in effect with `converter = sweet` when `config.txt`
/// does not set it: the previous default (before M008 T010), the own
/// runtime's recorded re-calibration.
pub const SWEET_THRESHOLD_NATS: f64 = 2.7;

/// The `strong_nats` in effect with `converter = sweet` when `config.txt`
/// does not set it: the previous default (before M008 T010).
pub const SWEET_STRONG_NATS: f64 = 1.39;

/// What converts the reading (`converter` in `config.txt`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Converter {
    /// sweet-engine's dictionary and lattice, reranked by zenz (`zenz_model`):
    /// the previous default, kept until its path is removed.
    Sweet,
    /// The embedded Mitsume engine with the mitsume-v1-nano bundle: the
    /// default.
    #[default]
    Mitsume,
}

impl Converter {
    /// The value in `config.txt` and log lines.
    pub fn key(self) -> &'static str {
        match self {
            Converter::Sweet => "sweet",
            Converter::Mitsume => "mitsume",
        }
    }
}

/// The keys of `config.txt`, in the order of the summary line.
pub const KEYS: &[&str] = &[
    "threshold_nats",
    "strong_nats",
    "hold",
    "homophones",
    "reselected",
    "disagreement",
    "unknown_word",
    "punct",
    "comma",
    "stable_k",
    "converter",
    "zenz_model",
    "log",
    "log_xim",
    "log_unknown_apps",
    "log_english",
    "log_exclude",
];

/// Applications never logged: terminals and password managers.
/// Compared case-insensitively with the part of `InputContext::program()` after
/// its last `/`. `log_exclude` adds to these; it cannot remove them.
pub const DEFAULT_LOG_EXCLUDE: &[&str] = &[
    // Terminals.
    "foot",
    "footclient",
    "kitty",
    "alacritty",
    "wezterm",
    "wezterm-gui",
    "org.wezfurlong.wezterm",
    "konsole",
    "org.kde.konsole",
    "gnome-terminal",
    "gnome-terminal-server",
    "org.gnome.terminal",
    "org.gnome.console",
    "kgx",
    "xterm",
    "uxterm",
    "urxvt",
    "rxvt",
    "ghostty",
    "com.mitchellh.ghostty",
    "xfce4-terminal",
    "tilix",
    "com.gexperts.tilix",
    "terminator",
    "terminology",
    "contour",
    "blackbox",
    "com.raggesilver.blackbox",
    "ptyxis",
    "org.gnome.ptyxis",
    // Password managers.
    "keepassxc",
    "org.keepassxc.keepassxc",
    "keepass",
    "keepass2",
    "bitwarden",
    "1password",
    "seahorse",
    "org.gnome.seahorse.application",
    "kwalletmanager5",
    "kwalletmanager",
    "enpass",
    "proton-pass",
];

/// The input log settings of `config.txt`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogSettings {
    /// `log`: record at all.
    pub log: bool,
    /// `log_xim`: also record input contexts of the XIM frontend.
    pub xim: bool,
    /// `log_unknown_apps`: also record input contexts without an application name.
    pub unknown_apps: bool,
    /// `log_english`: keep the spelling and keystrokes of English pieces.
    pub english: bool,
    /// `log_exclude`: application names added to [`DEFAULT_LOG_EXCLUDE`], as written.
    pub exclude: Vec<String>,
}

impl Default for LogSettings {
    fn default() -> Self {
        LogSettings { log: true, xim: false, unknown_apps: false, english: false, exclude: Vec::new() }
    }
}

impl LogSettings {
    /// The whole exclusion list, lower-cased: the defaults, then the added names
    /// not already in it.
    pub fn exclusion_list(&self) -> Vec<String> {
        let mut v: Vec<String> = DEFAULT_LOG_EXCLUDE.iter().map(|s| s.to_lowercase()).collect();
        for name in &self.exclude {
            let name = name.to_lowercase();
            if !v.contains(&name) {
                v.push(name);
            }
        }
        v
    }
}

/// What `config.txt` sets: the state machine's configuration, the converter,
/// the zenz model and the input log settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub input: InputConfig,
    pub converter: Converter,
    pub zenz_model: ZenzModel,
    pub log: LogSettings,
}

impl Default for Settings {
    /// The measured defaults (see the module documentation).
    fn default() -> Self {
        Settings {
            input: InputConfig {
                rule: RuleConfig {
                    threshold_nats: MITSUME_THRESHOLD_NATS,
                    strong_nats: MITSUME_STRONG_NATS,
                    hold: DEFAULT_HOLD,
                    // Not a key of config.txt; the value the rule has always used.
                    right_context: 3,
                    conditions: Conditions { homophones: true, reselected: true, disagreement: true, unknown_word: true },
                },
                punct: Punct::Attach,
                comma: Comma::Attach,
                stable_k: DEFAULT_STABLE_K,
            },
            converter: Converter::Mitsume,
            zenz_model: ZenzModel::Xsmall,
            log: LogSettings::default(),
        }
    }
}

impl Settings {
    /// The value of `key` as written in `config.txt`; `None` for an unknown key.
    pub fn value(&self, key: &str) -> Option<String> {
        let r = &self.input.rule;
        let b = |v: bool| if v { "true" } else { "false" }.to_string();
        Some(match key {
            "threshold_nats" => format!("{:?}", r.threshold_nats),
            "strong_nats" => format!("{:?}", r.strong_nats),
            "hold" => r.hold.to_string(),
            "homophones" => b(r.conditions.homophones),
            "reselected" => b(r.conditions.reselected),
            "disagreement" => b(r.conditions.disagreement),
            "unknown_word" => b(r.conditions.unknown_word),
            "punct" => match self.input.punct {
                Punct::Attach => "attach",
                Punct::Count => "count",
            }
            .to_string(),
            "comma" => match self.input.comma {
                Comma::Attach => "attach",
                Comma::Period => "period",
            }
            .to_string(),
            "stable_k" => self.input.stable_k.to_string(),
            "converter" => self.converter.key().to_string(),
            "zenz_model" => self.zenz_model.key().to_string(),
            "log" => on_off(self.log.log),
            "log_xim" => on_off(self.log.xim),
            "log_unknown_apps" => on_off(self.log.unknown_apps),
            "log_english" => on_off(self.log.english),
            // The whole list; its items are joined without a space so the list
            // stays apart from the summary's `, ` separators.
            "log_exclude" => self.log.exclusion_list().join(","),
            _ => return None,
        })
    }

    /// One line of every key and its value in effect: `threshold_nats = 3.0, …`.
    pub fn summary(&self) -> String {
        KEYS.iter()
            .map(|k| format!("{k} = {}", self.value(k).unwrap_or_default()))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Sets `key` from `value`. `Ok(false)` for an unknown key; an error
    /// (one line) when the value is invalid, leaving the setting unchanged.
    fn set(&mut self, key: &str, value: &str) -> Result<bool, String> {
        let r = &mut self.input.rule;
        let nats = |v: &str| {
            v.parse::<f64>()
                .map_err(|_| format!("数でなければなりません（{v:?}）"))
                .and_then(check_nats)
        };
        let flag = |v: &str| match v {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(format!("true か false でなければなりません（{v:?}）")),
        };
        match key {
            "threshold_nats" => r.threshold_nats = nats(value)?,
            "strong_nats" => r.strong_nats = nats(value)?,
            "hold" => {
                r.hold = value
                    .parse::<usize>()
                    .map_err(|_| format!("1 以上 {} 以下の整数でなければなりません（{value:?}）", fluentim_rule::HOLD_MAX))
                    .and_then(check_hold)?
            }
            "homophones" => r.conditions.homophones = flag(value)?,
            "reselected" => r.conditions.reselected = flag(value)?,
            "disagreement" => r.conditions.disagreement = flag(value)?,
            "unknown_word" => r.conditions.unknown_word = flag(value)?,
            "punct" => self.input.punct = parse_punct(value)?,
            "comma" => self.input.comma = parse_comma(value)?,
            "stable_k" => self.input.stable_k = parse_stable_k(value)?,
            "log" => self.log.log = on_off_flag(value)?,
            "log_xim" => self.log.xim = on_off_flag(value)?,
            "log_unknown_apps" => self.log.unknown_apps = on_off_flag(value)?,
            "log_english" => self.log.english = on_off_flag(value)?,
            "log_exclude" => {
                self.log.exclude =
                    value.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
            }
            "converter" => {
                self.converter = match value {
                    "sweet" => Converter::Sweet,
                    "mitsume" => Converter::Mitsume,
                    _ => return Err(format!("sweet か mitsume でなければなりません（{value:?}）")),
                }
            }
            "zenz_model" => {
                self.zenz_model = match value {
                    "xsmall" => ZenzModel::Xsmall,
                    "small" => ZenzModel::Small,
                    _ => return Err(format!("xsmall か small でなければなりません（{value:?}）")),
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Puts `key` back to its default.
    fn reset(&mut self, key: &str) {
        let d = Settings::default();
        let r = &mut self.input.rule;
        match key {
            "threshold_nats" => r.threshold_nats = d.input.rule.threshold_nats,
            "strong_nats" => r.strong_nats = d.input.rule.strong_nats,
            "hold" => r.hold = d.input.rule.hold,
            "homophones" => r.conditions.homophones = d.input.rule.conditions.homophones,
            "reselected" => r.conditions.reselected = d.input.rule.conditions.reselected,
            "disagreement" => r.conditions.disagreement = d.input.rule.conditions.disagreement,
            "unknown_word" => r.conditions.unknown_word = d.input.rule.conditions.unknown_word,
            "punct" => self.input.punct = d.input.punct,
            "comma" => self.input.comma = d.input.comma,
            "stable_k" => self.input.stable_k = d.input.stable_k,
            "converter" => self.converter = d.converter,
            "zenz_model" => self.zenz_model = d.zenz_model,
            "log" => self.log.log = d.log.log,
            "log_xim" => self.log.xim = d.log.xim,
            "log_unknown_apps" => self.log.unknown_apps = d.log.unknown_apps,
            "log_english" => self.log.english = d.log.english,
            "log_exclude" => self.log.exclude = d.log.exclude,
            _ => {}
        }
    }
}

fn on_off(v: bool) -> String {
    if v { "on" } else { "off" }.to_string()
}

/// A flag of the input log keys: `on`/`off` and `true`/`false`.
fn on_off_flag(v: &str) -> Result<bool, String> {
    match v {
        "on" | "true" => Ok(true),
        "off" | "false" => Ok(false),
        _ => Err(format!("on・off・true・false のどれかでなければなりません（{v:?}）")),
    }
}

/// Keeps a key from the file printable on one log line (escapes control
/// characters, shortens very long keys).
fn show_key(key: &str) -> String {
    const MAX: usize = 40;
    let short: String = key.chars().take(MAX).collect();
    let mut s = format!("{short:?}");
    if key.chars().count() > MAX {
        s.push('…');
    }
    s
}

/// The `threshold_nats` and `strong_nats` in effect under `converter` when
/// `config.txt` does not set them.
pub fn converter_thresholds(converter: Converter) -> (f64, f64) {
    match converter {
        Converter::Mitsume => (MITSUME_THRESHOLD_NATS, MITSUME_STRONG_NATS),
        Converter::Sweet => (SWEET_THRESHOLD_NATS, SWEET_STRONG_NATS),
    }
}

/// The default of `key` under `converter`: `threshold_nats` and
/// `strong_nats` are [`converter_thresholds`], every other default is
/// [`Settings::default`]'s.
fn default_value(key: &str, converter: Converter) -> String {
    let (threshold, strong) = converter_thresholds(converter);
    match key {
        "threshold_nats" => format!("{threshold:?}"),
        "strong_nats" => format!("{strong:?}"),
        _ => Settings::default().value(key).unwrap_or_default(),
    }
}

/// Parses the text of `config.txt`: the settings (defaults for keys not
/// written or written with an invalid value) and one warning per skipped line
/// or invalid value. With no valid `threshold_nats` or `strong_nats` line,
/// the value is the converter's ([`converter_thresholds`]): the Mitsume
/// values by default, the previous 2.7 / 1.39 with `converter = sweet`.
/// Never panics.
pub fn parse_config(text: &str) -> (Settings, Vec<String>) {
    let mut settings = Settings::default();
    // One entry per warning; an invalid value's default is named once the
    // converter (which may come later in the file) is known.
    let mut warnings: Vec<Result<String, (usize, String, String)>> = Vec::new();
    // Whether the last `threshold_nats` line set a valid value.
    let mut threshold_set = false;
    // Whether the last `strong_nats` line set a valid value.
    let mut strong_set = false;
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let line = raw.split_once('#').map_or(raw, |(before, _)| before).trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            warnings.push(Ok(format!("config.txt:{n}: `=` のない行を飛ばしました")));
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        match settings.set(key, value) {
            Ok(true) => {
                if key == "threshold_nats" {
                    threshold_set = true;
                }
                if key == "strong_nats" {
                    strong_set = true;
                }
            }
            Ok(false) => warnings.push(Ok(format!("config.txt:{n}: 知らない key {} を無視しました", show_key(key)))),
            Err(e) => {
                settings.reset(key);
                if key == "threshold_nats" {
                    threshold_set = false;
                }
                if key == "strong_nats" {
                    strong_set = false;
                }
                warnings.push(Err((n, key.to_string(), e)));
            }
        }
    }
    let (threshold, strong) = converter_thresholds(settings.converter);
    if !threshold_set {
        settings.input.rule.threshold_nats = threshold;
    }
    if !strong_set {
        settings.input.rule.strong_nats = strong;
    }
    let converter = settings.converter;
    let warnings = warnings
        .into_iter()
        .map(|w| {
            w.unwrap_or_else(|(n, key, e)| {
                let d = default_value(&key, converter);
                format!("config.txt:{n}: key {} の値が不正なので既定値 {d} にしました: {e}", show_key(&key))
            })
        })
        .collect();
    (settings, warnings)
}
