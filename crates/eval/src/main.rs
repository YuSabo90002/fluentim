use std::io::Write;
use std::process::ExitCode;

use fluentim_eval::cli::{self, Command, Options};
use fluentim_eval::compare;

fn write_out(text: &str) -> Result<(), ()> {
    let mut out = std::io::stdout().lock();
    out.write_all(text.as_bytes()).and_then(|_| out.flush()).map_err(|_| ())
}

fn error(e: anyhow::Error) -> ExitCode {
    eprintln!("fluentim-eval: error: {}", format!("{e:#}").replace('\n', " "));
    ExitCode::from(1)
}

/// `--compare`: rerun with the file's recorded args (no latency pass) and
/// compare the comparable parts.
fn compare_run(o: &Options, path: &std::path::Path) -> ExitCode {
    let old = match compare::read(path) {
        Ok(s) => s,
        Err(e) => return error(e),
    };
    // The CPU affinity is set inside `run`, from the recorded --threads,
    // before any engine loads.
    let rerun = match compare::rerun_options(&old, o).and_then(|o| fluentim_eval::run(&o)) {
        Ok(r) => r,
        Err(e) => return error(e),
    };
    let diff = compare::diff(&old, &rerun);
    let text = if diff.is_empty() { "compare: identical\n".to_string() } else { diff.join("\n") + "\n" };
    if write_out(&text).is_err() {
        eprintln!("fluentim-eval: error: cannot write the comparison");
        return ExitCode::from(1);
    }
    if diff.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn main() -> ExitCode {
    let cmd = match cli::parse(std::env::args().skip(1)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("fluentim-eval: {e} ({})", cli::USAGE);
            return ExitCode::from(2);
        }
    };
    let opts = match cmd {
        Command::Help => {
            println!("{}", cli::USAGE);
            return ExitCode::SUCCESS;
        }
        Command::Run(o) => o,
    };
    if let Some(c) = opts.default_check.clone() {
        // Exit 0 on `verdict: pass`, 1 on `fail`.
        return match fluentim_eval::default_check::run(&c.previous, &c.baseline, &c.mitsume) {
            Ok((text, pass)) => {
                if write_out(&text).is_err() {
                    eprintln!("fluentim-eval: error: cannot write the check");
                    return ExitCode::from(1);
                }
                if pass { ExitCode::SUCCESS } else { ExitCode::from(1) }
            }
            Err(e) => error(e),
        };
    }
    if let Some(c) = opts.composer_check.clone() {
        // Exit 0 on `verdict: pass`, 1 on `fail`.
        return match fluentim_eval::composer_check::run(&c.previous, &c.old, &c.own) {
            Ok((text, pass)) => {
                if write_out(&text).is_err() {
                    eprintln!("fluentim-eval: error: cannot write the check");
                    return ExitCode::from(1);
                }
                if pass { ExitCode::SUCCESS } else { ExitCode::from(1) }
            }
            Err(e) => error(e),
        };
    }
    if let Some(a) = opts.against.clone() {
        return match fluentim_eval::against::run(&a.quality, &a.latency, &a.report) {
            Ok((text, ok)) => {
                if write_out(&text).is_err() {
                    eprintln!("fluentim-eval: error: cannot write the comparison");
                    return ExitCode::from(1);
                }
                if ok { ExitCode::SUCCESS } else { ExitCode::from(1) }
            }
            Err(e) => error(e),
        };
    }
    if let Some(v) = opts.versus.clone() {
        // Informational: exit 0 whatever the verdicts are.
        return match fluentim_eval::versus::run(&v.zenz, &v.mitsume) {
            Ok(text) => {
                if write_out(&text).is_err() {
                    eprintln!("fluentim-eval: error: cannot write the comparison");
                    return ExitCode::from(1);
                }
                ExitCode::SUCCESS
            }
            Err(e) => error(e),
        };
    }
    if opts.calibrate {
        // The parameter file on stdout; exit 0, or 1 on an error.
        return match fluentim_eval::calibrate::run(&opts) {
            Ok(text) => {
                if write_out(&text).is_err() {
                    eprintln!("fluentim-eval: error: cannot write the calibration");
                    return ExitCode::from(1);
                }
                ExitCode::SUCCESS
            }
            Err(e) => error(e),
        };
    }
    if opts.sweep.is_some() {
        // Exit 0 with a chosen point, 1 with `chosen: none` or an error.
        return match fluentim_eval::run_sweep(&opts) {
            Ok((text, chosen)) => {
                if write_out(&text).is_err() {
                    eprintln!("fluentim-eval: error: cannot write the sweep");
                    return ExitCode::from(1);
                }
                if chosen { ExitCode::SUCCESS } else { ExitCode::from(1) }
            }
            Err(e) => error(e),
        };
    }
    if let Some(path) = opts.compare.clone() {
        return compare_run(&opts, &path);
    }
    match fluentim_eval::run(&opts) {
        Ok(report) => {
            if write_out(&report).is_err() {
                eprintln!("fluentim-eval: error: cannot write the report");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        Err(e) => error(e),
    }
}
