use std::io::Write;
use std::process::ExitCode;

use fluentim_eval::cli::{self, Command};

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
    match fluentim_eval::run(&opts) {
        Ok(report) => {
            let mut out = std::io::stdout().lock();
            if out.write_all(report.as_bytes()).and_then(|_| out.flush()).is_err() {
                eprintln!("fluentim-eval: error: cannot write the report");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("fluentim-eval: error: {}", format!("{e:#}").replace('\n', " "));
            ExitCode::from(1)
        }
    }
}
