//! The settings file `$XDG_CONFIG_HOME/sekkai/config.txt` (sekkai M005 SC4).
//!
//! One `key = value` per line; `#` starts a comment that runs to the end of
//! the line; blank lines are skipped. The first `=` splits the key from the
//! value and both are trimmed. When a key appears twice, the later line wins.
//!
//! [`parse_config`] is a pure function from the file's text to the settings
//! and the warnings; it reads no file (the addon reads the file, sekkai M005
//! N4). An unknown key is ignored with one warning, and a key whose value is
//! invalid falls back to its default with one warning while the other keys
//! keep their values (sekkai M005 E6). An empty text gives
//! [`Settings::default`] (E7). Warnings name the line number and the key and
//! never contain typed text.
//!
//! The defaults of `stable_k` and `hold` are the ones measured in tacitype
//! (`docs/public-corpus.md`, section 「数え方の比較（M005）」:
//! 「sekkai の既定: `stable_k = 1`・`hold = 3`（E5 の (1)）」). The others are
//! threshold 3.0, strong 1.39, all hold conditions on, `punct = attach`,
//! `comma = attach` (sekkai M006 E8) and `zenz_model = xsmall`. `sekkai_rule::RuleConfig::default()` is left as is;
//! the defaults live in this layer.

use std::num::NonZeroU32;

use sekkai_input::{Comma, InputConfig, Punct, parse_comma};
use sekkai_rule::{Conditions, RuleConfig, check_hold, check_nats, parse_punct, parse_stable_k};

use crate::ZenzModel;

/// The `stable_k` default measured in tacitype (E5 (1): counting `eng`).
pub const DEFAULT_STABLE_K: NonZeroU32 = NonZeroU32::MIN;
/// The `hold` default measured in tacitype (E5 (1)).
pub const DEFAULT_HOLD: usize = 3;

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
    "zenz_model",
];

/// What `config.txt` sets: the state machine's configuration and the zenz model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub input: InputConfig,
    pub zenz_model: ZenzModel,
}

impl Default for Settings {
    /// The measured defaults (see the module documentation).
    fn default() -> Self {
        Settings {
            input: InputConfig {
                rule: RuleConfig {
                    threshold_nats: 3.0,
                    strong_nats: 1.39,
                    hold: DEFAULT_HOLD,
                    // Not a key of config.txt; the value the rule has always used.
                    right_context: 3,
                    conditions: Conditions { homophones: true, reselected: true, disagreement: true, unknown_word: true },
                },
                punct: Punct::Attach,
                comma: Comma::Attach,
                stable_k: DEFAULT_STABLE_K,
            },
            zenz_model: ZenzModel::Xsmall,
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
            "zenz_model" => self.zenz_model.key().to_string(),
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
                    .map_err(|_| format!("1 以上 {} 以下の整数でなければなりません（{value:?}）", sekkai_rule::HOLD_MAX))
                    .and_then(check_hold)?
            }
            "homophones" => r.conditions.homophones = flag(value)?,
            "reselected" => r.conditions.reselected = flag(value)?,
            "disagreement" => r.conditions.disagreement = flag(value)?,
            "unknown_word" => r.conditions.unknown_word = flag(value)?,
            "punct" => self.input.punct = parse_punct(value)?,
            "comma" => self.input.comma = parse_comma(value)?,
            "stable_k" => self.input.stable_k = parse_stable_k(value)?,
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
            "zenz_model" => self.zenz_model = d.zenz_model,
            _ => {}
        }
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

/// Parses the text of `config.txt`: the settings (defaults for keys not
/// written or written with an invalid value) and one warning per skipped line
/// or invalid value. Never panics.
pub fn parse_config(text: &str) -> (Settings, Vec<String>) {
    let mut settings = Settings::default();
    let mut warnings = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let line = raw.split_once('#').map_or(raw, |(before, _)| before).trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            warnings.push(format!("config.txt:{n}: `=` のない行を飛ばしました"));
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        match settings.set(key, value) {
            Ok(true) => {}
            Ok(false) => warnings.push(format!("config.txt:{n}: 知らない key {} を無視しました", show_key(key))),
            Err(e) => {
                settings.reset(key);
                let d = Settings::default().value(key).unwrap_or_default();
                warnings.push(format!("config.txt:{n}: key {} の値が不正なので既定値 {d} にしました: {e}", show_key(key)));
            }
        }
    }
    (settings, warnings)
}
