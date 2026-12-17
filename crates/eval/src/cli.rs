//! Command-line options.

use std::path::PathBuf;

use fluentim_runtime::{Activations, KernelChoice};

use crate::subset::Subset;

pub const DEFAULT_SEED: u64 = 20261211;
pub const DEFAULT_THREADS: usize = 8;
pub const DEFAULT_LATENCY_PASSES: usize = 3;

pub const USAGE: &str = "usage: fluentim-eval [--engine zenz|mitsume] [--model xsmall|small] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--quality-threads <n>] [--latency-passes <n>] [--kernel auto|scalar] [--activations int8|f32] [--threshold-nats <x>] [--strong-nats <y>] [--hold <h>] [--typing-split test|dev] [--data <dir>] [--assets <dir>] [--mitsume-assets <dir>] [--adapter ime] [--curves] [--slices] [--ablation] [--compare <file>] | fluentim-eval --engine mitsume [--adapter ime] --subset full --typing-split dev --sweep --reference <dev report> [--seed <u64>] [--threads <n>] [--quality-threads <n>] [--hold <h>] [--data <dir>] [--mitsume-assets <dir>] | fluentim-eval --against <quality baseline> --latency-against <latency baseline> --report <report> | fluentim-eval --versus <zenz report> --report <mitsume report> | fluentim-eval --composer-check <previous report> --latency-old <old composer report> --report <own composer report> | fluentim-eval --default-check <previous default report> --baseline <recorded baseline> --report <mitsume report>";

/// The converter a run evaluates (`--engine`). With no `--engine` a run is
/// `--engine mitsume --adapter ime` (the IME's default converter since M008
/// T010); a recorded `args:` without `--engine` was a zenz run
/// ([`crate::compare`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EngineChoice {
    /// sweet-engine candidates scored by zenz on the own runtime (the IME's
    /// previous default, `converter = sweet`).
    Zenz,
    /// The pinned mitsume-v1-nano ([`crate::mitsume`]): the default.
    #[default]
    Mitsume,
}

impl EngineChoice {
    /// `zenz` or `mitsume`.
    pub fn label(self) -> &'static str {
        match self {
            EngineChoice::Zenz => "zenz",
            EngineChoice::Mitsume => "mitsume",
        }
    }
}

/// The options that only apply to Mitsume; with `--engine zenz` each is a
/// usage error.
pub const MITSUME_ONLY: [&str; 4] = ["--quality-threads", "--adapter", "--sweep", "--reference"];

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

/// The options that only apply to zenz; with `--engine mitsume` each is a
/// usage error, except `--strong-nats` with `--adapter ime`.
pub const ZENZ_ONLY: [&str; 4] = ["--kernel", "--activations", "--model", "--strong-nats"];

/// The flags that take no value.
pub const FLAGS: [&str; 4] = ["--curves", "--slices", "--ablation", "--sweep"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Xsmall,
    Small,
}

impl Model {
    pub fn label(self) -> &'static str {
        match self {
            Model::Xsmall => "xsmall",
            Model::Small => "small",
        }
    }

    /// The IME's model of the same name.
    pub fn zenz(self) -> sweet_fcitx5::ZenzModel {
        match self {
            Model::Xsmall => sweet_fcitx5::ZenzModel::Xsmall,
            Model::Small => sweet_fcitx5::ZenzModel::Small,
        }
    }

    /// The model's directory under the assets directory, as the IME names it.
    pub fn dir(self) -> &'static str {
        self.zenz().dir_name()
    }

    /// The header's `model:` value. The judge thresholds were measured on
    /// xsmall, so small is labelled uncalibrated.
    pub fn header(self) -> &'static str {
        match self {
            Model::Xsmall => "zenz-v3.1-xsmall",
            Model::Small => "zenz-v3.1-small (uncalibrated)",
        }
    }
}

/// `int8` or `f32`: the `--activations` value of `a`.
pub fn activations_label(a: Activations) -> &'static str {
    a.label()
}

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

/// The thresholds a report without `--threshold-nats`/`--strong-nats` in
/// its `args:` was judged at (every report made before T004).
pub const RECORDED_THRESHOLD_NATS: f64 = 3.0;
pub const RECORDED_STRONG_NATS: f64 = 1.39;

/// The IME's default judgment thresholds (`threshold_nats`, `strong_nats`):
/// the Mitsume ones since M008 T010 ([`sweet_fcitx5::MITSUME_THRESHOLD_NATS`],
/// [`sweet_fcitx5::MITSUME_STRONG_NATS`]).
pub fn ime_thresholds() -> (f64, f64) {
    let r = sweet_fcitx5::Settings::default().input.rule;
    (r.threshold_nats, r.strong_nats)
}

/// The thresholds a run uses when the command line does not set them: with
/// `--adapter ime` the IME's Mitsume ones ([`sweet_fcitx5::MITSUME_THRESHOLD_NATS`],
/// [`sweet_fcitx5::MITSUME_STRONG_NATS`]); with `--engine zenz` and the M006
/// adapter the IME's `converter = sweet` ones
/// ([`sweet_fcitx5::SWEET_THRESHOLD_NATS`], [`sweet_fcitx5::SWEET_STRONG_NATS`],
/// the IME's default before M008 T010).
pub fn default_thresholds(engine: EngineChoice, adapter: Adapter) -> (f64, f64) {
    let converter = match (engine, adapter) {
        (EngineChoice::Mitsume, Adapter::Ime) => sweet_fcitx5::Converter::Mitsume,
        _ => sweet_fcitx5::Converter::Sweet,
    };
    sweet_fcitx5::converter_thresholds(converter)
}

/// The `hold` a report without `--hold` in its `args:` was replayed at
/// (every report made before M006 T002).
pub const RECORDED_HOLD: usize = 3;

/// The IME's default `hold` (the decided input segments a leading segment
/// needs to its right before the implicit flush).
pub fn ime_hold() -> usize {
    sweet_fcitx5::Settings::default().input.rule.hold
}

/// `auto` or `scalar`: the `--kernel` value of `k`.
pub fn kernel_label(k: KernelChoice) -> &'static str {
    match k {
        KernelChoice::Auto => "auto",
        KernelChoice::Scalar => "scalar",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// The converter evaluated (`--engine`).
    pub engine: EngineChoice,
    /// The Mitsume bundle directory (`--mitsume-assets`); `None` means
    /// [`crate::mitsume::default_bundle_dir`]. Not part of `args:`.
    pub mitsume_assets: Option<PathBuf>,
    /// The own runtime's kernel (`--kernel`).
    pub kernel: KernelChoice,
    /// The own runtime's activations (`--activations`).
    pub activations: Activations,
    /// The replay's and latency passes' `threshold_nats` (`--threshold-nats`).
    pub threshold_nats: f64,
    /// The replay's and latency passes' `strong_nats` (`--strong-nats`).
    pub strong_nats: f64,
    /// The replay's and latency passes' `hold` (`--hold`), 1..=4
    /// ([`fluentim_rule::check_hold`]).
    pub hold: usize,
    /// The UD GSD split of the typing replay (`--typing-split`); `Dev` only
    /// with the full subset.
    pub typing_split: TypingSplit,
    pub model: Model,
    pub subset: Subset,
    pub seed: u64,
    pub threads: usize,
    /// The ggml thread count of the Mitsume instance that runs the quality
    /// passes (and `--curves`) (`--quality-threads`, Mitsume only); 1 by
    /// default.
    pub quality_threads: usize,
    pub latency_passes: usize,
    pub data: Option<PathBuf>,
    pub assets: Option<PathBuf>,
    pub compare: Option<PathBuf>,
    /// `--curves`: print the `== curves ==` section ([`crate::cutoff`]).
    pub curves: bool,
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
    /// `--versus`, `--report`: compare a zenz and a Mitsume report instead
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
            kernel: KernelChoice::Auto,
            activations: Activations::Int8,
            threshold_nats: ime_thresholds().0,
            strong_nats: ime_thresholds().1,
            hold: ime_hold(),
            typing_split: TypingSplit::Test,
            model: Model::Xsmall,
            subset: Subset::Full,
            seed: DEFAULT_SEED,
            threads: DEFAULT_THREADS,
            quality_threads: RECORDED_QUALITY_THREADS,
            latency_passes: DEFAULT_LATENCY_PASSES,
            data: None,
            assets: None,
            compare: None,
            curves: false,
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
            "--kernel",
            "--activations",
            "--threshold-nats",
            "--strong-nats",
            "--hold",
            "--typing-split",
            "--model",
            "--subset",
            "--seed",
            "--threads",
            "--quality-threads",
            "--latency-passes",
            "--data",
            "--assets",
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
                    "zenz" => EngineChoice::Zenz,
                    "mitsume" => EngineChoice::Mitsume,
                    _ => return Err(UsageError(format!("--engine: expected zenz or mitsume, got {value}"))),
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
            "--kernel" => {
                o.kernel = match value.as_str() {
                    "auto" => KernelChoice::Auto,
                    "scalar" => KernelChoice::Scalar,
                    _ => return Err(UsageError(format!("--kernel: expected auto or scalar, got {value}"))),
                }
            }
            "--activations" => {
                o.activations = match value.as_str() {
                    "int8" => Activations::Int8,
                    "f32" => Activations::F32,
                    _ => return Err(UsageError(format!("--activations: expected int8 or f32, got {value}"))),
                }
            }
            "--threshold-nats" => o.threshold_nats = nats(&name, &value)?,
            "--strong-nats" => o.strong_nats = nats(&name, &value)?,
            "--hold" => {
                let h: usize = number(&name, &value)?;
                o.hold = fluentim_rule::check_hold(h)
                    .map_err(|_| UsageError(format!("--hold: expected 1 to {}, got {value}", fluentim_rule::HOLD_MAX)))?;
            }
            "--typing-split" => {
                o.typing_split = match value.as_str() {
                    "test" => TypingSplit::Test,
                    "dev" => TypingSplit::Dev,
                    _ => return Err(UsageError(format!("--typing-split: expected test or dev, got {value}"))),
                }
            }
            "--model" => {
                o.model = match value.as_str() {
                    "xsmall" => Model::Xsmall,
                    "small" => Model::Small,
                    _ => return Err(UsageError(format!("--model: expected xsmall or small, got {value}"))),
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
            "--assets" => o.assets = Some(PathBuf::from(value)),
            "--compare" => o.compare = Some(PathBuf::from(value)),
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
        let allowed = ["--versus", "--report", "--data", "--assets"];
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
        let allowed = ["--against", "--latency-against", "--report", "--data", "--assets"];
        if let Some(other) = seen.iter().find(|n| !allowed.contains(&n.as_str())) {
            return Err(UsageError(format!("{other} cannot be used with --against")));
        }
        o.against = Some(Against { quality, latency, report });
        return Ok(Command::Run(o));
    }
    if seen.iter().any(|n| n == "--engine") && o.engine == EngineChoice::Mitsume && !seen.iter().any(|n| n == "--adapter") {
        o.adapter = Adapter::M006;
    }
    if o.engine == EngineChoice::Mitsume {
        let allowed = |n: &str| o.adapter == Adapter::Ime && n == "--strong-nats";
        if let Some(other) = seen.iter().find(|n| ZENZ_ONLY.contains(&n.as_str()) && !allowed(n)) {
            return Err(UsageError(format!("{other} cannot be used with --engine mitsume")));
        }
    } else if let Some(other) = seen.iter().find(|n| MITSUME_ONLY.contains(&n.as_str())) {
        return Err(UsageError(format!("{other} needs --engine mitsume")));
    }
    let (threshold, strong) = default_thresholds(o.engine, o.adapter);
    if !seen.iter().any(|n| n == "--threshold-nats") {
        o.threshold_nats = threshold;
    }
    if !seen.iter().any(|n| n == "--strong-nats") {
        o.strong_nats = strong;
    }
    if o.engine == EngineChoice::Mitsume && o.adapter == Adapter::Ime {
        if o.curves {
            return Err(UsageError("--curves cannot be used with --adapter ime".to_string()));
        }
    }
    match (sweep, reference) {
        (true, Some(r)) => {
            if o.typing_split != TypingSplit::Dev {
                return Err(UsageError(
                    "--sweep needs --typing-split dev: thresholds are picked on the dev split only, never on the test split"
                        .to_string(),
                ));
            }
            for other in ["--compare", "--curves", "--slices", "--ablation"] {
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
    /// out in a fixed order, without --data, --assets and --compare. A zenz
    /// run starts with `--engine zenz` (since M008 T010; a recorded `args:`
    /// without `--engine` is a zenz run, [`crate::compare`]), then `--model`
    /// … and the kernel, followed by `--activations <int8|f32>`.
    /// `--threshold-nats <x> --strong-nats <y>` follow when the thresholds
    /// are not 3.0 / 1.39, then `--hold <h>` when `hold` is not 3, then
    /// `--typing-split dev` for the dev split.
    ///
    /// With `--engine mitsume`: `--engine mitsume --subset <s> --seed <n>
    /// --threads <t> --latency-passes <l> --threshold-nats <x>`, then
    /// `--quality-threads <q>` when `q` is not 1, then `--hold <h>` when
    /// `hold` is not 3, then `--typing-split dev` for the dev split (the M006
    /// adapter, `--engine mitsume` without `--adapter`).
    ///
    /// With `--adapter ime`: `--engine mitsume --adapter ime --subset <s>
    /// --seed <n> --threads <t> --latency-passes <l> --threshold-nats <x>
    /// --strong-nats <y>`, then the same optional options as above.
    ///
    /// Either engine: ` --curves` comes after them when `--curves` is on,
    /// then ` --slices` and ` --ablation` when on. A `--sweep` command is
    /// [`Options::sweep_command`], not an `args:` line.
    pub fn canonical_args(&self) -> String {
        if self.engine == EngineChoice::Mitsume {
            let adapter = if self.adapter == Adapter::Ime { " --adapter ime" } else { "" };
            let mut args = format!(
                "--engine mitsume{adapter} --subset {} --seed {} --threads {} --latency-passes {} --threshold-nats {:?}",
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
            self.push_hold_and_split(&mut args);
            self.push_curves(&mut args);
            return args;
        }
        let mut args = format!(
            "--engine zenz --model {} --subset {} --seed {} --threads {} --latency-passes {} --kernel {}",
            self.model.label(),
            self.subset.label(),
            self.seed,
            self.threads,
            self.latency_passes,
            kernel_label(self.kernel)
        );
        args.push_str(" --activations ");
        args.push_str(activations_label(self.activations));
        if (self.threshold_nats, self.strong_nats) != (RECORDED_THRESHOLD_NATS, RECORDED_STRONG_NATS) {
            args.push_str(&format!(" --threshold-nats {:?} --strong-nats {:?}", self.threshold_nats, self.strong_nats));
        }
        self.push_hold_and_split(&mut args);
        self.push_curves(&mut args);
        args
    }

    /// Appends ` --curves`, ` --slices` and ` --ablation` when on, in that
    /// order.
    fn push_curves(&self, args: &mut String) {
        if self.curves {
            args.push_str(" --curves");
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

    /// The own runtime's options: `--threads` threads, the `--kernel` choice
    /// and the `--activations` mode.
    pub fn runtime_options(&self) -> fluentim_runtime::Options {
        fluentim_runtime::Options { threads: self.threads, kernel: self.kernel, activations: self.activations }
    }

    /// The IME's input settings with this run's judgment thresholds and
    /// `hold`.
    pub fn input_config(&self) -> fluentim_input::InputConfig {
        let mut cfg = sweet_fcitx5::Settings::default().input;
        cfg.rule.threshold_nats = self.threshold_nats;
        cfg.rule.strong_nats = self.strong_nats;
        cfg.rule.hold = self.hold;
        cfg
    }
}
