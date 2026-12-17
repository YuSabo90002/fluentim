//! Command-line options.

use std::path::PathBuf;

use crate::subset::Subset;

pub const DEFAULT_SEED: u64 = 20261211;
pub const DEFAULT_THREADS: usize = 8;
pub const DEFAULT_LATENCY_PASSES: usize = 3;

pub const USAGE: &str = "usage: fluentim-eval [--engine mitsume] [--adapter ime] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--quality-threads <n>] [--latency-passes <n>] [--threshold-nats <x>] [--strong-nats <y>] [--judgment margin|marginal] [--rho <r0>,<r1>,<r2>,<r3>] [--hold <h>] [--typing-split test|dev] [--data <dir>] [--mitsume-assets <dir>] [--curves] [--calibration <params file>] [--slices] [--ablation] [--compare <file>] | fluentim-eval --calibrate [--seed <u64>] [--threads <n>] [--quality-threads <n>] [--threshold-nats <x>] [--strong-nats <y>] [--hold <h>] [--data <dir>] [--mitsume-assets <dir>] | fluentim-eval --engine mitsume [--adapter ime] --subset full --typing-split dev --sweep --reference <dev report> [--seed <u64>] [--threads <n>] [--quality-threads <n>] [--hold <h>] [--data <dir>] [--mitsume-assets <dir>] | fluentim-eval --against <quality baseline> --latency-against <latency baseline> --report <report> | fluentim-eval --versus <zenz report> --report <mitsume report> | fluentim-eval --composer-check <previous report> --latency-old <old composer report> --report <own composer report> | fluentim-eval --default-check <previous default report> --baseline <recorded baseline> --report <mitsume report>";

/// The converter a run evaluates (`--engine`). With no `--engine` a run is
/// `--engine mitsume --adapter ime` (the IME's default converter since M008
/// T010). `--engine zenz` (the earlier dictionary's candidates scored by zenz
/// on the own runtime, the IME's previous default) was removed in M008 T011 and is a
/// usage error; a recorded `args:` without `--engine` or with `--engine
/// zenz` is a zenz report, a read-only record ([`crate::compare`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EngineChoice {
    /// The pinned mitsume-v1-nano ([`crate::mitsume`]): the only engine.
    #[default]
    Mitsume,
}

impl EngineChoice {
    /// `mitsume`.
    pub fn label(self) -> &'static str {
        match self {
            EngineChoice::Mitsume => "mitsume",
        }
    }
}

/// The usage error of `--engine zenz` (removed in M008 T011).
pub const ZENZ_REMOVED: &str = "--engine zenz was removed in M008 (zenz reports are read-only records); expected mitsume";

/// What judges a Mitsume run (`--adapter`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Adapter {
    /// `--engine mitsume` without `--adapter`: the M006 adapter
    /// ([`crate::mitsume_judge::MitsumeJudge`], bundle without `english.dat`,
    /// homophone gap always infinite). Every report whose `args:` has
    /// `--engine mitsume` and no `--adapter` was judged by it.
    M006,
    /// `--adapter ime`, and the default with no `--engine`:
    /// [`fluentim_mitsume::ImeJudge`], the IME's Mitsume judge (fixed spans,
    /// English spellings, carried homophone gap), on the installed bundle.
    #[default]
    Ime,
}

/// The quality pass's Mitsume thread count a report without
/// `--quality-threads` in its `args:` was judged at (every report made
/// before M008 T001).
pub const RECORDED_QUALITY_THREADS: usize = 1;

/// The options that only apply to `--adapter ime`; with the M006 adapter
/// (`--engine mitsume` without `--adapter`) each is a usage error.
pub const IME_ONLY: [&str; 1] = ["--strong-nats"];

/// The flags that take no value.
pub const FLAGS: [&str; 5] = ["--curves", "--slices", "--ablation", "--sweep", "--calibrate"];

/// The options `--calibrate` refuses (usage errors), besides a non-zero
/// `--latency-passes`: the calibration always replays the UD GSD train
/// sample and the dev split with the margin judgment as its reference.
pub const CALIBRATE_REFUSES: [&str; 10] = [
    "--typing-split",
    "--curves",
    "--calibration",
    "--compare",
    "--sweep",
    "--reference",
    "--slices",
    "--ablation",
    "--judgment",
    "--rho",
];

/// The UD GSD split the typing replay types (`--typing-split`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypingSplit {
    Test,
    Dev,
}

impl TypingSplit {
    /// `test` or `dev`.
    pub fn label(self) -> &'static str {
        match self {
            TypingSplit::Test => "test",
            TypingSplit::Dev => "dev",
        }
    }
}

/// The IME's default judgment thresholds (`threshold_nats`, `strong_nats`):
/// the Mitsume ones since M008 T010 ([`fluentim_fcitx5::MITSUME_THRESHOLD_NATS`],
/// [`fluentim_fcitx5::MITSUME_STRONG_NATS`]).
pub fn ime_thresholds() -> (f64, f64) {
    let r = fluentim_fcitx5::Settings::default().input.rule;
    (r.threshold_nats, r.strong_nats)
}

/// The thresholds a run uses when the command line does not set them: with
/// `--adapter ime` the IME's Mitsume ones ([`fluentim_fcitx5::MITSUME_THRESHOLD_NATS`],
/// [`fluentim_fcitx5::MITSUME_STRONG_NATS`]); with the M006 adapter the IME's
/// previous default ones ([`fluentim_fcitx5::PREVIOUS_THRESHOLD_NATS`],
/// [`fluentim_fcitx5::PREVIOUS_STRONG_NATS`], the IME's default before M008
/// T010).
pub fn default_thresholds(engine: EngineChoice, adapter: Adapter) -> (f64, f64) {
    let converter = match (engine, adapter) {
        (EngineChoice::Mitsume, Adapter::Ime) => fluentim_fcitx5::Converter::Mitsume,
        _ => fluentim_fcitx5::Converter::Previous,
    };
    fluentim_fcitx5::converter_thresholds(converter)
}

/// The `hold` a report without `--hold` in its `args:` was replayed at
/// (every report made before M006 T002).
pub const RECORDED_HOLD: usize = 3;

/// The IME's default `hold` (the decided input segments a leading segment
/// needs to its right before the implicit flush).
pub fn ime_hold() -> usize {
    fluentim_fcitx5::Settings::default().input.rule.hold
}

/// The cut-off judgment a report without `--judgment` in its `args:` was
/// replayed with (every report made before M010): `--compare` reruns such a
/// report with the margin judgment, whatever the current default.
pub const RECORDED_JUDGMENT: fluentim_rule::Judgment = fluentim_rule::Judgment::Margin;

/// The IME's default cut-off judgment and marginal-judgment thresholds
/// (`judgment`, `rho`).
pub fn ime_judgment() -> (fluentim_rule::Judgment, [f64; 4]) {
    let r = fluentim_fcitx5::Settings::default().input.rule;
    (r.judgment, r.rho)
}

/// `--judgment`'s value: `margin` or `marginal`.
pub fn judgment_label(j: fluentim_rule::Judgment) -> &'static str {
    match j {
        fluentim_rule::Judgment::Margin => "margin",
        fluentim_rule::Judgment::Marginal => "marginal",
    }
}

/// `--rho <r0>,<r1>,<r2>,<r3>`: exactly four finite values of at least 0.
fn rho(v: &str) -> Result<[f64; 4], UsageError> {
    let bad = || UsageError(format!("--rho: expected four finite numbers of at least 0 separated by commas, got {v}"));
    let parts: Vec<&str> = v.split(',').collect();
    if parts.len() != 4 {
        return Err(bad());
    }
    let mut out = [0.0; 4];
    for (o, p) in out.iter_mut().zip(parts) {
        let x: f64 = p.trim().parse().map_err(|_| bad())?;
        if !x.is_finite() || x < 0.0 {
            return Err(bad());
        }
        *o = x;
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// The converter evaluated (`--engine`).
    pub engine: EngineChoice,
    /// The Mitsume bundle directory (`--mitsume-assets`); `None` means
    /// [`crate::mitsume::default_bundle_dir`]. Not part of `args:`.
    pub mitsume_assets: Option<PathBuf>,
    /// The replay's and latency passes' `threshold_nats` (`--threshold-nats`).
    pub threshold_nats: f64,
    /// The replay's and latency passes' `strong_nats` (`--strong-nats`).
    pub strong_nats: f64,
    /// The replay's and latency passes' `hold` (`--hold`), 1..=4
    /// ([`fluentim_rule::check_hold`]).
    pub hold: usize,
    /// The replay's and latency passes' cut-off judgment (`--judgment`);
    /// always the margin judgment with the M006 adapter.
    pub judgment: fluentim_rule::Judgment,
    /// The marginal judgment's thresholds by right-context depth 0, 1, 2, ≥3
    /// (`--rho`, only with the marginal judgment).
    pub rho: [f64; 4],
    /// The UD GSD split of the typing replay (`--typing-split`); `Dev` only
    /// with the full subset.
    pub typing_split: TypingSplit,
    pub subset: Subset,
    pub seed: u64,
    pub threads: usize,
    /// The ggml thread count of the Mitsume instance that runs the quality
    /// passes (and `--curves`) (`--quality-threads`, Mitsume only); 1 by
    /// default.
    pub quality_threads: usize,
    pub latency_passes: usize,
    pub data: Option<PathBuf>,
    pub compare: Option<PathBuf>,
    /// `--curves`: print the `== curves ==` section ([`crate::cutoff`]).
    pub curves: bool,
    /// `--calibration <params file>`: with `--curves` and `--adapter ime`,
    /// the calibration parameter file whose fit and `chosen:` line the IME
    /// curves use ([`crate::calibrate::read_params`]). As given on the
    /// command line (part of `args:`).
    pub calibration: Option<PathBuf>,
    /// `--calibrate`: print the calibration parameter file instead of a
    /// report ([`crate::calibrate`]).
    pub calibrate: bool,
    /// The Mitsume judge (`--adapter`, Mitsume only).
    pub adapter: Adapter,
    /// `--slices`: print the `== slices ==` section ([`crate::slices`]).
    pub slices: bool,
    /// `--ablation`: print the `== ablation ==` section ([`crate::sweep`]).
    pub ablation: bool,
    /// `--sweep --reference <file>`: the dev-split threshold sweep
    /// ([`crate::sweep`]) against the reference report `<file>` instead of a
    /// report.
    pub sweep: Option<PathBuf>,
    /// `--against`, `--latency-against`, `--report`: compare three reports
    /// instead of running ([`crate::against`]).
    pub against: Option<Against>,
    /// `--versus`, `--report`: compare a committed zenz report (a read-only
    /// record) and a Mitsume report instead
    /// of running ([`crate::versus`]).
    pub versus: Option<Versus>,
    /// `--composer-check`, `--latency-old`, `--report`: check the own
    /// composer build's report instead of running
    /// ([`crate::composer_check`]).
    pub composer_check: Option<ComposerCheck>,
    /// `--default-check`, `--baseline`, `--report`: check that Mitsume may
    /// be the default instead of running ([`crate::default_check`]).
    pub default_check: Option<DefaultCheck>,
}

/// The three files of `--default-check <previous default report>
/// --baseline <recorded baseline> --report <mitsume report>`.
#[derive(Clone, Debug, PartialEq)]
pub struct DefaultCheck {
    pub previous: PathBuf,
    pub baseline: PathBuf,
    pub mitsume: PathBuf,
}

/// The three files of `--composer-check <previous report> --latency-old
/// <old composer report> --report <own composer report>`.
#[derive(Clone, Debug, PartialEq)]
pub struct ComposerCheck {
    pub previous: PathBuf,
    pub old: PathBuf,
    pub own: PathBuf,
}

/// The two files of `--versus <zenz report> --report <mitsume report>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Versus {
    pub zenz: PathBuf,
    pub mitsume: PathBuf,
}

/// The three files of `--against <quality> --latency-against <latency>
/// --report <report>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Against {
    pub quality: PathBuf,
    pub latency: PathBuf,
    pub report: PathBuf,
}

impl Default for Options {
    /// The options of a run with no arguments: `--engine mitsume --adapter
    /// ime` at the IME's default thresholds.
    fn default() -> Self {
        Self {
            engine: EngineChoice::Mitsume,
            mitsume_assets: None,
            threshold_nats: ime_thresholds().0,
            strong_nats: ime_thresholds().1,
            hold: ime_hold(),
            judgment: ime_judgment().0,
            rho: ime_judgment().1,
            typing_split: TypingSplit::Test,
            subset: Subset::Full,
            seed: DEFAULT_SEED,
            threads: DEFAULT_THREADS,
            quality_threads: RECORDED_QUALITY_THREADS,
            latency_passes: DEFAULT_LATENCY_PASSES,
            data: None,
            compare: None,
            curves: false,
            calibration: None,
            calibrate: false,
            adapter: Adapter::Ime,
            slices: false,
            ablation: false,
            sweep: None,
            against: None,
            versus: None,
            composer_check: None,
            default_check: None,
        }
    }
}

/// What the command line asks for.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Run(Options),
    Help,
}

/// A usage error (exit status 2), as one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageError(pub String);

impl std::fmt::Display for UsageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn number<T: std::str::FromStr>(opt: &str, v: &str) -> Result<T, UsageError> {
    v.parse().map_err(|_| UsageError(format!("{opt}: not a number: {v}")))
}

/// A threshold in nats: finite and at least 0 (config.txt's rule).
fn nats(opt: &str, v: &str) -> Result<f64, UsageError> {
    let x: f64 = number(opt, v)?;
    if !x.is_finite() || x < 0.0 {
        return Err(UsageError(format!("{opt}: must be a finite number of at least 0, got {v}")));
    }
    Ok(x)
}

/// Parses the arguments after the program name. `--opt value` and
/// `--opt=value` are both accepted; an option given twice keeps the last.
/// `--curves`, `--slices`, `--ablation` and `--sweep` are flags and take no
/// value. No `--engine` means `--engine mitsume --adapter ime`; `--engine
/// mitsume` without `--adapter` means the M006 adapter, as in every recorded
/// `args:`. Thresholds not given are [`default_thresholds`].
pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, UsageError> {
    let mut o = Options::default();
    let mut it = args.into_iter();
    let mut seen: Vec<String> = Vec::new();
    let (mut quality, mut latency, mut report, mut versus) = (None, None, None, None);
    let (mut composer_check, mut latency_old) = (None, None);
    let (mut default_check, mut baseline) = (None, None);
    let (mut sweep, mut reference) = (false, None);
    while let Some(arg) = it.next() {
        if arg == "-h" || arg == "--help" {
            return Ok(Command::Help);
        }
        if FLAGS.contains(&arg.as_str()) {
            match arg.as_str() {
                "--curves" => o.curves = true,
                "--slices" => o.slices = true,
                "--ablation" => o.ablation = true,
                "--calibrate" => o.calibrate = true,
                _ => sweep = true,
            }
            seen.push(arg);
            continue;
        }
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n.to_string(), Some(v.to_string())),
            _ => (arg.clone(), None),
        };
        let known = [
            "--engine",
            "--mitsume-assets",
            "--threshold-nats",
            "--strong-nats",
            "--hold",
            "--judgment",
            "--rho",
            "--typing-split",
            "--subset",
            "--seed",
            "--threads",
            "--quality-threads",
            "--latency-passes",
            "--data",
            "--compare",
            "--against",
            "--latency-against",
            "--report",
            "--versus",
            "--composer-check",
            "--latency-old",
            "--default-check",
            "--baseline",
            "--adapter",
            "--reference",
            "--calibration",
        ];
        if FLAGS.contains(&name.as_str()) {
            return Err(UsageError(format!("{name} takes no value")));
        }
        if !known.contains(&name.as_str()) {
            return Err(UsageError(format!("unknown argument: {arg}")));
        }
        seen.push(name.clone());
        let value = match inline {
            Some(v) => v,
            None => it.next().ok_or_else(|| UsageError(format!("{name} needs a value")))?,
        };
        match name.as_str() {
            "--engine" => {
                o.engine = match value.as_str() {
                    "mitsume" => EngineChoice::Mitsume,
                    "zenz" => return Err(UsageError(ZENZ_REMOVED.to_string())),
                    _ => return Err(UsageError(format!("--engine: expected mitsume, got {value}"))),
                }
            }
            "--mitsume-assets" => o.mitsume_assets = Some(PathBuf::from(value)),
            "--adapter" => {
                o.adapter = match value.as_str() {
                    "ime" => Adapter::Ime,
                    _ => return Err(UsageError(format!("--adapter: expected ime, got {value}"))),
                }
            }
            "--reference" => reference = Some(PathBuf::from(value)),
            "--threshold-nats" => o.threshold_nats = nats(&name, &value)?,
            "--strong-nats" => o.strong_nats = nats(&name, &value)?,
            "--hold" => {
                let h: usize = number(&name, &value)?;
                o.hold = fluentim_rule::check_hold(h)
                    .map_err(|_| UsageError(format!("--hold: expected 1 to {}, got {value}", fluentim_rule::HOLD_MAX)))?;
            }
            "--judgment" => {
                o.judgment = match value.as_str() {
                    "margin" => fluentim_rule::Judgment::Margin,
                    "marginal" => fluentim_rule::Judgment::Marginal,
                    _ => return Err(UsageError(format!("--judgment: expected margin or marginal, got {value}"))),
                }
            }
            "--rho" => o.rho = rho(&value)?,
            "--typing-split" => {
                o.typing_split = match value.as_str() {
                    "test" => TypingSplit::Test,
                    "dev" => TypingSplit::Dev,
                    _ => return Err(UsageError(format!("--typing-split: expected test or dev, got {value}"))),
                }
            }
            "--subset" => {
                o.subset = Subset::parse(&value).ok_or_else(|| {
                    UsageError(format!("--subset: expected full, reduced or smoke, got {value}"))
                })?
            }
            "--seed" => o.seed = number(&name, &value)?,
            "--threads" => {
                o.threads = number(&name, &value)?;
                if o.threads == 0 {
                    return Err(UsageError("--threads: must be at least 1".to_string()));
                }
            }
            "--quality-threads" => {
                o.quality_threads = number(&name, &value)?;
                if o.quality_threads == 0 {
                    return Err(UsageError("--quality-threads: must be at least 1".to_string()));
                }
            }
            "--latency-passes" => o.latency_passes = number(&name, &value)?,
            "--data" => o.data = Some(PathBuf::from(value)),
            "--compare" => o.compare = Some(PathBuf::from(value)),
            "--calibration" => o.calibration = Some(PathBuf::from(value)),
            "--against" => quality = Some(PathBuf::from(value)),
            "--latency-against" => latency = Some(PathBuf::from(value)),
            "--report" => report = Some(PathBuf::from(value)),
            "--versus" => versus = Some(PathBuf::from(value)),
            "--composer-check" => composer_check = Some(PathBuf::from(value)),
            "--latency-old" => latency_old = Some(PathBuf::from(value)),
            "--default-check" => default_check = Some(PathBuf::from(value)),
            "--baseline" => baseline = Some(PathBuf::from(value)),
            _ => unreachable!(),
        }
    }
    if default_check.is_some() || baseline.is_some() {
        let (Some(previous), Some(baseline), Some(mitsume)) = (default_check, baseline, report) else {
            return Err(UsageError("--default-check, --baseline and --report go together".to_string()));
        };
        let allowed = ["--default-check", "--baseline", "--report"];
        if let Some(other) = seen.iter().find(|n| !allowed.contains(&n.as_str())) {
            return Err(UsageError(format!("{other} cannot be used with --default-check")));
        }
        o.default_check = Some(DefaultCheck { previous, baseline, mitsume });
        return Ok(Command::Run(o));
    }
    if composer_check.is_some() || latency_old.is_some() {
        let (Some(previous), Some(old), Some(own)) = (composer_check, latency_old, report) else {
            return Err(UsageError("--composer-check, --latency-old and --report go together".to_string()));
        };
        let allowed = ["--composer-check", "--latency-old", "--report"];
        if let Some(other) = seen.iter().find(|n| !allowed.contains(&n.as_str())) {
            return Err(UsageError(format!("{other} cannot be used with --composer-check")));
        }
        o.composer_check = Some(ComposerCheck { previous, old, own });
        return Ok(Command::Run(o));
    }
    if let Some(zenz) = versus {
        let Some(mitsume) = report else {
            return Err(UsageError("--versus needs --report".to_string()));
        };
        let allowed = ["--versus", "--report", "--data"];
        if let Some(other) = seen.iter().find(|n| !allowed.contains(&n.as_str())) {
            return Err(UsageError(format!("{other} cannot be used with --versus")));
        }
        o.versus = Some(Versus { zenz, mitsume });
        return Ok(Command::Run(o));
    }
    if quality.is_some() || latency.is_some() || report.is_some() {
        let (Some(quality), Some(latency), Some(report)) = (quality, latency, report) else {
            return Err(UsageError("--against, --latency-against and --report go together".to_string()));
        };
        let allowed = ["--against", "--latency-against", "--report", "--data"];
        if let Some(other) = seen.iter().find(|n| !allowed.contains(&n.as_str())) {
            return Err(UsageError(format!("{other} cannot be used with --against")));
        }
        o.against = Some(Against { quality, latency, report });
        return Ok(Command::Run(o));
    }
    if seen.iter().any(|n| n == "--engine") && o.engine == EngineChoice::Mitsume && !seen.iter().any(|n| n == "--adapter") {
        o.adapter = Adapter::M006;
    }
    if o.adapter == Adapter::M006
        && let Some(other) = seen.iter().find(|n| IME_ONLY.contains(&n.as_str()))
    {
        return Err(UsageError(format!("{other} cannot be used with --engine mitsume without --adapter ime")));
    }
    if o.adapter == Adapter::M006 {
        if seen.iter().any(|n| n == "--judgment") && o.judgment == fluentim_rule::Judgment::Marginal {
            return Err(UsageError(
                "--judgment marginal cannot be used with --engine mitsume without --adapter ime".to_string(),
            ));
        }
        o.judgment = fluentim_rule::Judgment::Margin;
    }
    if seen.iter().any(|n| n == "--rho") && o.judgment != fluentim_rule::Judgment::Marginal {
        return Err(UsageError("--rho needs --judgment marginal".to_string()));
    }
    let (threshold, strong) = default_thresholds(o.engine, o.adapter);
    if !seen.iter().any(|n| n == "--threshold-nats") {
        o.threshold_nats = threshold;
    }
    if !seen.iter().any(|n| n == "--strong-nats") {
        o.strong_nats = strong;
    }
    if o.calibrate {
        if o.adapter != Adapter::Ime {
            return Err(UsageError("--calibrate cannot be used with --engine mitsume without --adapter ime".to_string()));
        }
        if let Some(other) = seen.iter().find(|n| CALIBRATE_REFUSES.contains(&n.as_str())) {
            return Err(UsageError(format!("{other} cannot be used with --calibrate")));
        }
        if sweep {
            return Err(UsageError("--sweep cannot be used with --calibrate".to_string()));
        }
        if seen.iter().any(|n| n == "--latency-passes") && o.latency_passes != 0 {
            return Err(UsageError("--calibrate times nothing: --latency-passes must be 0".to_string()));
        }
        if o.subset != Subset::Full {
            return Err(UsageError("--calibrate needs --subset full".to_string()));
        }
        o.latency_passes = 0;
        o.judgment = fluentim_rule::Judgment::Margin;
        o.rho = fluentim_rule::RuleConfig::default().rho;
        return Ok(Command::Run(o));
    }
    if o.calibration.is_some() && !o.curves {
        return Err(UsageError("--calibration needs --curves".to_string()));
    }
    if o.engine == EngineChoice::Mitsume && o.adapter == Adapter::Ime {
        if o.curves && o.calibration.is_none() {
            return Err(UsageError("--curves with --adapter ime needs --calibration <params file>".to_string()));
        }
    } else if o.calibration.is_some() {
        return Err(UsageError("--calibration cannot be used with --engine mitsume without --adapter ime".to_string()));
    }
    match (sweep, reference) {
        (true, Some(r)) => {
            if o.typing_split != TypingSplit::Dev {
                return Err(UsageError(
                    "--sweep needs --typing-split dev: thresholds are picked on the dev split only, never on the test split"
                        .to_string(),
                ));
            }
            for other in ["--compare", "--curves", "--calibration", "--slices", "--ablation"] {
                if seen.iter().any(|n| n == other) {
                    return Err(UsageError(format!("{other} cannot be used with --sweep")));
                }
            }
            if seen.iter().any(|n| n == "--latency-passes") && o.latency_passes != 0 {
                return Err(UsageError("--sweep times nothing: --latency-passes must be 0".to_string()));
            }
            o.latency_passes = 0;
            o.sweep = Some(r);
        }
        (true, None) => return Err(UsageError("--sweep needs --reference <dev report>".to_string())),
        (false, Some(_)) => return Err(UsageError("--reference needs --sweep".to_string())),
        (false, None) => {}
    }
    if o.typing_split == TypingSplit::Dev && o.subset != Subset::Full {
        return Err(UsageError("--typing-split dev needs --subset full".to_string()));
    }
    Ok(Command::Run(o))
}

impl Options {
    /// The canonical options that reproduce the run: every option spelled
    /// out in a fixed order, without --data, --mitsume-assets and --compare.
    ///
    /// With the M006 adapter (`--engine mitsume` without `--adapter`): `--engine mitsume --subset <s> --seed <n>
    /// --threads <t> --latency-passes <l> --threshold-nats <x>`, then
    /// `--quality-threads <q>` when `q` is not 1, then `--hold <h>` when
    /// `hold` is not 3, then `--typing-split dev` for the dev split.
    ///
    /// With `--adapter ime`: `--engine mitsume --adapter ime --subset <s>
    /// --seed <n> --threads <t> --latency-passes <l> --threshold-nats <x>
    /// --strong-nats <y>`, then the same optional options as above.
    ///
    /// With the marginal judgment, ` --judgment marginal --rho
    /// <r0>,<r1>,<r2>,<r3>` (each `{:?}`) comes after `--strong-nats` and
    /// `--quality-threads` and before `--hold` and `--typing-split`; the
    /// margin judgment adds nothing ([`RECORDED_JUDGMENT`]).
    ///
    /// Either adapter: ` --curves` comes after them when `--curves` is on
    /// (with `--adapter ime` followed by ` --calibration <file>`, the file as
    /// given), then ` --slices` and ` --ablation` when on. A `--sweep` command is
    /// [`Options::sweep_command`], not an `args:` line.
    pub fn canonical_args(&self) -> String {
        let adapter = if self.adapter == Adapter::Ime { " --adapter ime" } else { "" };
        let mut args = format!(
            "--engine {}{adapter} --subset {} --seed {} --threads {} --latency-passes {} --threshold-nats {:?}",
            self.engine.label(),
            self.subset.label(),
            self.seed,
            self.threads,
            self.latency_passes,
            self.threshold_nats
        );
        if self.adapter == Adapter::Ime {
            args.push_str(&format!(" --strong-nats {:?}", self.strong_nats));
        }
        if self.quality_threads != RECORDED_QUALITY_THREADS {
            args.push_str(&format!(" --quality-threads {}", self.quality_threads));
        }
        if self.judgment == fluentim_rule::Judgment::Marginal {
            let [r0, r1, r2, r3] = self.rho;
            args.push_str(&format!(" --judgment marginal --rho {r0:?},{r1:?},{r2:?},{r3:?}"));
        }
        self.push_hold_and_split(&mut args);
        self.push_curves(&mut args);
        args
    }

    /// Appends ` --curves` (and ` --calibration <file>`), ` --slices` and
    /// ` --ablation` when on, in that order.
    fn push_curves(&self, args: &mut String) {
        if self.curves {
            args.push_str(" --curves");
            if let Some(c) = &self.calibration {
                args.push_str(&format!(" --calibration {}", c.display()));
            }
        }
        if self.slices {
            args.push_str(" --slices");
        }
        if self.ablation {
            args.push_str(" --ablation");
        }
    }

    /// The arguments of a `--sweep` run in canonical order:
    /// [`Options::canonical_args`] followed by `--sweep --reference <file>`
    /// (the file as given). `fluentim-eval <this>` reruns the sweep.
    pub fn sweep_command(&self) -> Option<String> {
        let r = self.sweep.as_ref()?;
        Some(format!("{} --sweep --reference {}", self.canonical_args(), r.display()))
    }

    /// The arguments of a `--calibrate` run in canonical order:
    /// [`Options::canonical_args`] (the margin judgment, `--latency-passes
    /// 0`) followed by ` --calibrate`. `fluentim-eval <this>` reprints the
    /// parameter file byte for byte.
    pub fn calibrate_command(&self) -> Option<String> {
        self.calibrate.then(|| format!("{} --calibrate", self.canonical_args()))
    }

    /// Appends ` --hold <h>` when `hold` is not 3, then ` --typing-split dev`
    /// for the dev split.
    fn push_hold_and_split(&self, args: &mut String) {
        if self.hold != RECORDED_HOLD {
            args.push_str(&format!(" --hold {}", self.hold));
        }
        if self.typing_split == TypingSplit::Dev {
            args.push_str(" --typing-split dev");
        }
    }

    /// The IME's input settings with this run's judgment thresholds,
    /// `hold`, cut-off judgment and `rho`.
    pub fn input_config(&self) -> fluentim_input::InputConfig {
        let mut cfg = fluentim_fcitx5::Settings::default().input;
        cfg.rule.threshold_nats = self.threshold_nats;
        cfg.rule.strong_nats = self.strong_nats;
        cfg.rule.hold = self.hold;
        cfg.rule.judgment = self.judgment;
        cfg.rule.rho = self.rho;
        cfg
    }
}
