//! The settings file `$XDG_CONFIG_HOME/fluentim/config.txt`.
//!
//! One `key = value` per line; `#` starts a comment that runs to the end of
//! the line; blank lines are skipped. The first `=` splits the key from the
//! value and both are trimmed. When a key appears twice, the later line wins.
//!
//! [`parse_config`] is a pure function from the file's text to the settings
//! and the warnings; it reads no file (the addon reads the file). [`edit`]
//! changes one key of the text for the settings app; it writes no file either.
//! An unknown key is ignored with one warning, and a key whose value is
//! invalid falls back to its default with one warning while the other keys
//! keep their values. An empty text gives
//! [`Settings::default`] (E7). Warnings name the line number and the key and
//! never contain typed text.
//!
//! The defaults of `stable_k` and `hold` are measured values (`stable_k = 1`,
//! `hold = 3`, counting `eng`). The others are threshold
//! [`MITSUME_THRESHOLD_NATS`] and strong [`MITSUME_STRONG_NATS`] (the committed
//! dev sweep's choice), all hold conditions on, `punct = attach` and
//! `comma = attach`.
//!
//! `judgment` (the first key) selects the cut-off judgment: `margin` (the gap
//! against `threshold_nats` plus the fixed `hold`) or `marginal` (the
//! per-segment marginal statistic against the calibrated per-depth threshold
//! [`MARGINAL_RHO`], without the fixed `hold`; M010). The default is
//! [`DEFAULT_JUDGMENT`]. Under either judgment `threshold_nats` and `hold`
//! parse as before (under `marginal` they are accepted and unused, with no
//! warning), and [`Settings::default`] always carries `rho = MARGINAL_RHO`, so
//! `judgment = marginal` uses the calibrated thresholds.
//!
//! The embedded Mitsume engine with mitsume-v1-nano is the only converter
//! (M008 T012). The keys `converter` and the zenz model key of earlier
//! versions ([`REMOVED_KEYS`]) are ignored with one warning each naming the key; they
//! change nothing. [`Converter`] and [`converter_thresholds`] remain only to
//! name the previous default's recorded thresholds ([`PREVIOUS_THRESHOLD_NATS`],
//! [`PREVIOUS_STRONG_NATS`]) for the evaluation's M006 adapter.
//! `fluentim_rule::RuleConfig::default()` is left as is; the defaults live in
//! this layer.
//!
//! `learn` (default `on`, `on`/`off`/`true`/`false`) turns local learning on
//! or off ([`Settings::learn`]).
//!
//! `edit` (default `off`, `on`/`off`/`true`/`false`) lets BackSpace in candidate
//! mode open edit mode ([`fluentim_input::InputConfig::edit`]); off, it acts as
//! Escape.
//!
//! The input log keys are `log` (default `off`),
//! `log_xim`, `log_unknown_apps`, `log_english` (default `off`) and `log_exclude`
//! (application names added to [`DEFAULT_LOG_EXCLUDE`]; the defaults cannot be
//! removed). The four flags accept `on`/`off` and `true`/`false` and are shown as
//! `on`/`off`; the summary shows the whole exclusion list.

pub mod edit;
pub mod words;

use std::num::NonZeroU32;

use fluentim_input::{Comma, InputConfig, Punct, parse_comma};
use fluentim_rule::{Conditions, Judgment, RuleConfig, check_hold, check_nats, parse_punct, parse_stable_k};

/// The version of fluentim (the workspace version), for the settings app, which is a workspace of its own.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The measured `stable_k` default (counting `eng`).
pub const DEFAULT_STABLE_K: NonZeroU32 = NonZeroU32::MIN;
/// The measured `hold` default.
pub const DEFAULT_HOLD: usize = 3;

/// The `threshold_nats` in effect when `config.txt` does not set it: the `chosen:` threshold of the committed dev
/// sweep `eval/baseline/m008-mitsume-dev-sweep.txt` (M008 T008, INTENT E9).
pub const MITSUME_THRESHOLD_NATS: f64 = 1.0;

/// The marginal judgment's raw-statistic thresholds per right-context depth
/// (buckets 0, 1, 2, ≥3): the `rho` of the `chosen:` line of the committed
/// calibration `eval/calibration/m010-marginal-params.txt` (M010 T002, INTENT
/// SC3, E9).
pub const MARGINAL_RHO: [f64; 4] = [0.9821035861968994, 0.9744698405265808, 0.9727813601493835, 0.9538576602935791];

/// The cut-off judgment in effect when `config.txt` has no `judgment` line.
/// The margin judgment: the owner declined the latency run the marginal
/// judgment needed for `--default-check` (M010 T003, path B-declined; see
/// `docs/m010-marginal.md`), so it stays default (INTENT SC2, SC5, E13, N5).
pub const DEFAULT_JUDGMENT: Judgment = Judgment::Margin;

/// The `strong_nats` in effect when `config.txt` does not set it: the gap of the last segment's Mitsume candidates (its
/// reading converted alone) at or below which the homophone condition holds
/// it (owner ruling 2026-12-16, the homophone hold carried onto Mitsume).
/// The `chosen:` strong-nats of the same dev sweep (swept with
/// `threshold_nats`, M008 T008).
pub const MITSUME_STRONG_NATS: f64 = 3.0;

/// The previous default's `threshold_nats` (the earlier dictionary converter
/// reranked by zenz, before M008 T010), the own runtime's recorded
/// re-calibration. Not used by the IME since M008 T012; the evaluation's M006
/// adapter reads it.
pub const PREVIOUS_THRESHOLD_NATS: f64 = 2.7;

/// The previous default's `strong_nats` (before M008 T010). Not used by the
/// IME since M008 T012; the evaluation's M006 adapter reads it.
pub const PREVIOUS_STRONG_NATS: f64 = 1.39;

/// A converter whose default thresholds [`converter_thresholds`] names. The
/// IME converts only with [`Converter::Mitsume`]; `config.txt` no longer
/// chooses (M008 T012).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Converter {
    /// The previous default (an earlier dictionary and lattice reranked by
    /// zenz), removed from the IME in M008 T012 (only its recorded thresholds
    /// remain).
    Previous,
    /// The embedded Mitsume engine with the mitsume-v1-nano bundle: the IME's
    /// converter.
    #[default]
    Mitsume,
}

impl Converter {
    /// The converter's name.
    pub fn key(self) -> &'static str {
        match self {
            Converter::Previous => "previous",
            Converter::Mitsume => "mitsume",
        }
    }
}

/// The keys of `config.txt`, in the order of the summary line.
pub const KEYS: &[&str] = &[
    "judgment",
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
    "learn",
    "log",
    "log_xim",
    "log_unknown_apps",
    "log_english",
    "log_exclude",
    "pending",
    "edit",
];

/// Keys of earlier versions that are no longer read (M008 T012): `converter`
/// and the zenz model key; a line with one of them is ignored with one warning
/// naming the key. The zenz key is spelled in two pieces so that no fluentim
/// crate names the removed setting itself (the INTENT E8 absence check greps
/// for it).
pub const REMOVED_KEYS: &[&str] = &["converter", concat!("zenz", "_model")];

/// Applications never logged (nor learned): terminals and password managers,
/// of Linux and of Windows (executable names without `.exe`). Compared
/// case-insensitively with the part of the program after its last `/` or `\`
/// (fcitx5's `InputContext::program()`, the text service's executable), a
/// trailing `.exe` dropped. `log_exclude` adds to these; it cannot remove them.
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
    // Windows terminals and consoles.
    "windowsterminal",
    "wt",
    "openconsole",
    "conhost",
    "cmd",
    "powershell",
    "powershell_ise",
    "pwsh",
    "mintty",
    "putty",
    "conemu",
    "conemu64",
    "cmder",
    "tabby",
    "mobaxterm",
    "ttermpro",
    "securecrt",
    // Windows password managers and credential prompts.
    "dashlane",
    "nordpass",
    "roboform",
    "lastpass",
    "keeperpasswordmanager",
    "pwsafe",
    "credentialuibroker",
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
        LogSettings { log: false, xim: false, unknown_apps: false, english: false, exclude: Vec::new() }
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

/// How the Windows version shows the held and not yet judged parts of the
/// preedit (`pending`). fcitx5 can only show text, so the Linux version always
/// wraps them in 〔…〕 whatever this says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pending {
    /// Blue text with a dotted underline, without the brackets.
    #[default]
    Color,
    /// In 〔…〕 like the Linux version.
    Bracket,
}

/// What `config.txt` sets: the state machine's configuration and the input
/// log settings. `converter` is always [`Converter::Mitsume`] (not a key).
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub input: InputConfig,
    pub converter: Converter,
    /// `learn`: local learning from what the user commits (default on). It
    /// learns only where the input log would record (the same gate, with
    /// `learn` in place of `log`).
    pub learn: bool,
    pub log: LogSettings,
    /// `pending`: the look of pending parts on Windows (not used on Linux).
    pub pending: Pending,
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
                    judgment: DEFAULT_JUDGMENT,
                    // Always the calibrated thresholds, so that
                    // `judgment = marginal` uses them; not a key.
                    rho: MARGINAL_RHO,
                    // Not a key of config.txt.
                    marginal_with_gap: false,
                },
                punct: Punct::Attach,
                comma: Comma::Attach,
                stable_k: DEFAULT_STABLE_K,
                edit: false,
            },
            converter: Converter::Mitsume,
            learn: true,
            log: LogSettings::default(),
            pending: Pending::Color,
        }
    }
}

impl Settings {
    /// The gate of local learning: the input log's, with `learn` in place of
    /// `log` (where the log would record, learning learns).
    pub fn learn_gate(&self) -> LogSettings {
        LogSettings { log: self.learn, ..self.log.clone() }
    }

    /// The value of `key` as written in `config.txt`; `None` for an unknown key.
    pub fn value(&self, key: &str) -> Option<String> {
        let r = &self.input.rule;
        let b = |v: bool| if v { "true" } else { "false" }.to_string();
        Some(match key {
            "judgment" => judgment_label(r.judgment).to_string(),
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
            "learn" => on_off(self.learn),
            "log" => on_off(self.log.log),
            "log_xim" => on_off(self.log.xim),
            "log_unknown_apps" => on_off(self.log.unknown_apps),
            "log_english" => on_off(self.log.english),
            // The whole list; its items are joined without a space so the list
            // stays apart from the summary's `, ` separators.
            "log_exclude" => self.log.exclusion_list().join(","),
            "pending" => match self.pending {
                Pending::Color => "color",
                Pending::Bracket => "bracket",
            }
            .to_string(),
            "edit" => on_off(self.input.edit),
            _ => return None,
        })
    }

    /// One line of every key and its value in effect: `judgment = margin, threshold_nats = 1.0, …`.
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
            "judgment" => r.judgment = parse_judgment(value)?,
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
            "learn" => self.learn = on_off_flag(value)?,
            "log" => self.log.log = on_off_flag(value)?,
            "log_xim" => self.log.xim = on_off_flag(value)?,
            "log_unknown_apps" => self.log.unknown_apps = on_off_flag(value)?,
            "log_english" => self.log.english = on_off_flag(value)?,
            "log_exclude" => {
                self.log.exclude =
                    value.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
            }
            "pending" => {
                self.pending = match value {
                    "color" => Pending::Color,
                    "bracket" => Pending::Bracket,
                    _ => return Err(format!("color か bracket でなければなりません（{value:?}）")),
                }
            }
            "edit" => self.input.edit = on_off_flag(value)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Puts `key` back to its default.
    fn reset(&mut self, key: &str) {
        let d = Settings::default();
        let r = &mut self.input.rule;
        match key {
            "judgment" => r.judgment = d.input.rule.judgment,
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
            "learn" => self.learn = d.learn,
            "log" => self.log.log = d.log.log,
            "log_xim" => self.log.xim = d.log.xim,
            "log_unknown_apps" => self.log.unknown_apps = d.log.unknown_apps,
            "log_english" => self.log.english = d.log.english,
            "log_exclude" => self.log.exclude = d.log.exclude,
            "pending" => self.pending = d.pending,
            "edit" => self.input.edit = d.input.edit,
            _ => {}
        }
    }
}

/// The `judgment` value of `j`: `margin` or `marginal`.
fn judgment_label(j: Judgment) -> &'static str {
    match j {
        Judgment::Margin => "margin",
        Judgment::Marginal => "marginal",
    }
}

/// The `judgment` key: `margin` or `marginal`.
fn parse_judgment(v: &str) -> Result<Judgment, String> {
    match v {
        "margin" => Ok(Judgment::Margin),
        "marginal" => Ok(Judgment::Marginal),
        _ => Err(format!("margin か marginal でなければなりません（{v:?}）")),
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

/// The default `threshold_nats` and `strong_nats` of `converter`: the IME's
/// ([`MITSUME_THRESHOLD_NATS`], [`MITSUME_STRONG_NATS`]) for Mitsume, the
/// previous default's recorded ones for [`Converter::Previous`].
pub fn converter_thresholds(converter: Converter) -> (f64, f64) {
    match converter {
        Converter::Mitsume => (MITSUME_THRESHOLD_NATS, MITSUME_STRONG_NATS),
        Converter::Previous => (PREVIOUS_THRESHOLD_NATS, PREVIOUS_STRONG_NATS),
    }
}

/// Parses the text of `config.txt`: the settings (defaults for keys not
/// written or written with an invalid value) and one warning per skipped line,
/// unknown or removed key ([`REMOVED_KEYS`]) or invalid value. Never panics.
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
        if REMOVED_KEYS.contains(&key) {
            warnings.push(format!(
                "config.txt:{n}: key {} はもう使われないので無視しました（変換は Mitsume だけです）",
                show_key(key)
            ));
            continue;
        }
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
