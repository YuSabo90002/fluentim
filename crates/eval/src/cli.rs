//! Command-line options.

use std::path::PathBuf;

use fluentim_rule::ScorerKind;
use fluentim_runtime::{Activations, KernelChoice};

use crate::subset::Subset;

pub const DEFAULT_SEED: u64 = 20261211;
pub const DEFAULT_THREADS: usize = 8;
pub const DEFAULT_LATENCY_PASSES: usize = 3;

pub const USAGE: &str = "usage: fluentim-eval [--model xsmall|small] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--latency-passes <n>] [--runtime own|sweet-zenz] [--kernel auto|scalar] [--activations int8|f32] [--threshold-nats <x>] [--strong-nats <y>] [--typing-split test|dev] [--score-delta] [--data <dir>] [--assets <dir>] [--compare <file>] | fluentim-eval --against <quality baseline> --latency-against <latency baseline> --report <report>";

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

/// The IME's default judgment thresholds (`threshold_nats`, `strong_nats`).
pub fn ime_thresholds() -> (f64, f64) {
    let r = sweet_fcitx5::Settings::default().input.rule;
    (r.threshold_nats, r.strong_nats)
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
    /// The scorer the engine uses (`--runtime`; not part of `args:`).
    pub runtime: ScorerKind,
    /// The own runtime's kernel (`--kernel`); only `Auto` with sweet-zenz.
    pub kernel: KernelChoice,
    /// The own runtime's activations (`--activations`); only `Int8` with
    /// sweet-zenz.
    pub activations: Activations,
    /// The replay's and latency passes' `threshold_nats` (`--threshold-nats`).
    pub threshold_nats: f64,
    /// The replay's and latency passes' `strong_nats` (`--strong-nats`).
    pub strong_nats: f64,
    /// The UD GSD split of the typing replay (`--typing-split`); `Dev` only
    /// with the full subset.
    pub typing_split: TypingSplit,
    pub model: Model,
    pub subset: Subset,
    pub seed: u64,
    pub threads: usize,
    pub latency_passes: usize,
    pub data: Option<PathBuf>,
    pub assets: Option<PathBuf>,
    pub compare: Option<PathBuf>,
    /// `--score-delta`: the `== score delta ==` section (own runtime only).
    pub score_delta: bool,
    /// `--against`, `--latency-against`, `--report`: compare three reports
    /// instead of running ([`crate::against`]).
    pub against: Option<Against>,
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
    fn default() -> Self {
        Self {
            runtime: ScorerKind::DEFAULT,
            kernel: KernelChoice::Auto,
            activations: Activations::Int8,
            threshold_nats: ime_thresholds().0,
            strong_nats: ime_thresholds().1,
            typing_split: TypingSplit::Test,
            model: Model::Xsmall,
            subset: Subset::Full,
            seed: DEFAULT_SEED,
            threads: DEFAULT_THREADS,
            latency_passes: DEFAULT_LATENCY_PASSES,
            data: None,
            assets: None,
            compare: None,
            score_delta: false,
            against: None,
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
pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, UsageError> {
    let mut o = Options::default();
    let mut it = args.into_iter();
    let mut seen: Vec<String> = Vec::new();
    let (mut quality, mut latency, mut report) = (None, None, None);
    while let Some(arg) = it.next() {
        if arg == "-h" || arg == "--help" {
            return Ok(Command::Help);
        }
        if arg == "--score-delta" {
            o.score_delta = true;
            seen.push(arg);
            continue;
        }
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n.to_string(), Some(v.to_string())),
            _ => (arg.clone(), None),
        };
        let known = [
            "--runtime",
            "--kernel",
            "--activations",
            "--threshold-nats",
            "--strong-nats",
            "--typing-split",
            "--model",
            "--subset",
            "--seed",
            "--threads",
            "--latency-passes",
            "--data",
            "--assets",
            "--compare",
            "--against",
            "--latency-against",
            "--report",
        ];
        if !known.contains(&name.as_str()) {
            return Err(UsageError(format!("unknown argument: {arg}")));
        }
        seen.push(name.clone());
        let value = match inline {
            Some(v) => v,
            None => it.next().ok_or_else(|| UsageError(format!("{name} needs a value")))?,
        };
        match name.as_str() {
            "--runtime" => {
                o.runtime = ScorerKind::parse(&value)
                    .ok_or_else(|| UsageError(format!("--runtime: expected own or sweet-zenz, got {value}")))?
            }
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
            "--latency-passes" => o.latency_passes = number(&name, &value)?,
            "--data" => o.data = Some(PathBuf::from(value)),
            "--assets" => o.assets = Some(PathBuf::from(value)),
            "--compare" => o.compare = Some(PathBuf::from(value)),
            "--against" => quality = Some(PathBuf::from(value)),
            "--latency-against" => latency = Some(PathBuf::from(value)),
            "--report" => report = Some(PathBuf::from(value)),
            _ => unreachable!(),
        }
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
    if o.score_delta && o.runtime != ScorerKind::Own {
        return Err(UsageError("--score-delta needs --runtime own".to_string()));
    }
    if o.runtime == ScorerKind::SweetZenz && o.kernel != KernelChoice::Auto {
        return Err(UsageError("--kernel scalar needs --runtime own".to_string()));
    }
    if o.runtime == ScorerKind::SweetZenz && o.activations != Activations::Int8 {
        return Err(UsageError("--activations f32 needs --runtime own".to_string()));
    }
    if o.typing_split == TypingSplit::Dev && o.subset != Subset::Full {
        return Err(UsageError("--typing-split dev needs --subset full".to_string()));
    }
    Ok(Command::Run(o))
}

impl Options {
    /// The canonical options that reproduce the run: every option spelled
    /// out in a fixed order, without --runtime (the header's `runtime:` line
    /// names it), --data, --assets and --compare. With the own runtime the
    /// kernel is followed by `--activations <int8|f32>`; sweet-zenz reports
    /// have none. `--threshold-nats <x> --strong-nats <y>` follow when the
    /// thresholds are not 3.0 / 1.39, then `--typing-split dev` for the dev
    /// split, and `--score-delta` last when given.
    pub fn canonical_args(&self) -> String {
        let mut args = format!(
            "--model {} --subset {} --seed {} --threads {} --latency-passes {} --kernel {}",
            self.model.label(),
            self.subset.label(),
            self.seed,
            self.threads,
            self.latency_passes,
            kernel_label(self.kernel)
        );
        if self.runtime == ScorerKind::Own {
            args.push_str(" --activations ");
            args.push_str(activations_label(self.activations));
        }
        if (self.threshold_nats, self.strong_nats) != (RECORDED_THRESHOLD_NATS, RECORDED_STRONG_NATS) {
            args.push_str(&format!(" --threshold-nats {:?} --strong-nats {:?}", self.threshold_nats, self.strong_nats));
        }
        if self.typing_split == TypingSplit::Dev {
            args.push_str(" --typing-split dev");
        }
        if self.score_delta {
            args.push_str(" --score-delta");
        }
        args
    }

    /// The own runtime's options: `--threads` threads, the `--kernel` choice
    /// and the `--activations` mode.
    pub fn runtime_options(&self) -> fluentim_runtime::Options {
        fluentim_runtime::Options { threads: self.threads, kernel: self.kernel, activations: self.activations }
    }

    /// The IME's input settings with this run's judgment thresholds.
    pub fn input_config(&self) -> fluentim_input::InputConfig {
        let mut cfg = sweet_fcitx5::Settings::default().input;
        cfg.rule.threshold_nats = self.threshold_nats;
        cfg.rule.strong_nats = self.strong_nats;
        cfg
    }
}
