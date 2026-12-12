//! Command-line options.

use std::path::PathBuf;

use fluentim_rule::ScorerKind;
use fluentim_runtime::KernelChoice;

use crate::subset::Subset;

pub const DEFAULT_SEED: u64 = 20261211;
pub const DEFAULT_THREADS: usize = 8;
pub const DEFAULT_LATENCY_PASSES: usize = 3;

pub const USAGE: &str = "usage: fluentim-eval [--model xsmall|small] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--latency-passes <n>] [--runtime own|sweet-zenz] [--kernel auto|scalar] [--data <dir>] [--assets <dir>] [--compare <file>]";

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

/// `auto` or `scalar`: the `--kernel` value of `k`.
pub fn kernel_label(k: KernelChoice) -> &'static str {
    match k {
        KernelChoice::Auto => "auto",
        KernelChoice::Scalar => "scalar",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// The scorer the engine uses (`--runtime`; not part of `args:`).
    pub runtime: ScorerKind,
    /// The own runtime's kernel (`--kernel`); only `Auto` with sweet-zenz.
    pub kernel: KernelChoice,
    pub model: Model,
    pub subset: Subset,
    pub seed: u64,
    pub threads: usize,
    pub latency_passes: usize,
    pub data: Option<PathBuf>,
    pub assets: Option<PathBuf>,
    pub compare: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            runtime: ScorerKind::DEFAULT,
            kernel: KernelChoice::Auto,
            model: Model::Xsmall,
            subset: Subset::Full,
            seed: DEFAULT_SEED,
            threads: DEFAULT_THREADS,
            latency_passes: DEFAULT_LATENCY_PASSES,
            data: None,
            assets: None,
            compare: None,
        }
    }
}

/// What the command line asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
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

/// Parses the arguments after the program name. `--opt value` and
/// `--opt=value` are both accepted; an option given twice keeps the last.
pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, UsageError> {
    let mut o = Options::default();
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        if arg == "-h" || arg == "--help" {
            return Ok(Command::Help);
        }
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n.to_string(), Some(v.to_string())),
            _ => (arg.clone(), None),
        };
        let known = [
            "--runtime",
            "--kernel",
            "--model",
            "--subset",
            "--seed",
            "--threads",
            "--latency-passes",
            "--data",
            "--assets",
            "--compare",
        ];
        if !known.contains(&name.as_str()) {
            return Err(UsageError(format!("unknown argument: {arg}")));
        }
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
            _ => unreachable!(),
        }
    }
    if o.runtime == ScorerKind::SweetZenz && o.kernel != KernelChoice::Auto {
        return Err(UsageError("--kernel scalar needs --runtime own".to_string()));
    }
    Ok(Command::Run(o))
}

impl Options {
    /// The canonical options that reproduce the run: every option spelled
    /// out in a fixed order, without --runtime (the header's `runtime:` line
    /// names it), --data, --assets and --compare.
    pub fn canonical_args(&self) -> String {
        format!(
            "--model {} --subset {} --seed {} --threads {} --latency-passes {} --kernel {}",
            self.model.label(),
            self.subset.label(),
            self.seed,
            self.threads,
            self.latency_passes,
            kernel_label(self.kernel)
        )
    }

    /// The own runtime's options: `--threads` threads and the `--kernel`
    /// choice.
    pub fn runtime_options(&self) -> fluentim_runtime::Options {
        fluentim_runtime::Options { threads: self.threads, kernel: self.kernel }
    }
}
