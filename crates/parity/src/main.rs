//! fluentim-parity-probe BUNDLE_DIR: prints the conversion-parity output of
//! [`fluentim_parity::render`] for the Mitsume bundle in BUNDLE_DIR.
//! Exit 0 on success, 1 on an error (message on stderr), 2 on a wrong
//! argument count.

use std::io::Write as _;
use std::path::PathBuf;

fn main() {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if args.len() != 1 {
        eprintln!("usage: fluentim-parity-probe BUNDLE_DIR");
        std::process::exit(2);
    }
    let dir = PathBuf::from(&args[0]);
    let text = match fluentim_parity::render(&dir) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("fluentim-parity-probe: {e:#}");
            std::process::exit(1);
        }
    };
    let mut stdout = std::io::stdout().lock();
    if let Err(e) = stdout.write_all(text.as_bytes()).and_then(|()| stdout.flush()) {
        eprintln!("fluentim-parity-probe: cannot write the output: {e}");
        std::process::exit(1);
    }
}
