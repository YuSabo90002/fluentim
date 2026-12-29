//! The per-user paths stay exactly where M008 put them (INTENT SC3, E7, N3):
//! `config.txt`, the data directory and the input log directory under unset,
//! absolute and relative `XDG_*` variables. The environment is process-wide,
//! so everything runs in one test function. Nothing is created: the paths are
//! only compared.

// The Unix rules (XDG directories, 0700/0600 modes); the Windows rules are in
// their own test files.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use fluentim_paths::{config_dir, config_file, data_dir, modified, words_file};

const VARS: [&str; 3] = ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"];

/// SAFETY for the env calls: this binary has one test function, so nothing
/// else reads the environment at the same time.
fn set(var: &str, value: Option<&Path>) {
    match value {
        Some(v) => unsafe { std::env::set_var(var, v) },
        None => unsafe { std::env::remove_var(var) },
    }
}

/// `config.txt`, the data directory and the input log directory.
fn resolved() -> (Option<PathBuf>, Option<PathBuf>, Option<PathBuf>) {
    (config_file(), data_dir(), fluentim_log::log_dir())
}

fn under(base: &Path, suffix: &str) -> Option<PathBuf> {
    Some(PathBuf::from(format!("{}/{suffix}", base.display())))
}

#[test]
fn per_user_paths_are_the_m008_paths() {
    let home = std::env::temp_dir().join(format!("fluentim-paths-home-{}", std::process::id()));
    set("HOME", Some(&home));

    // XDG variables unset: the defaults under HOME.
    for v in VARS {
        set(v, None);
    }
    assert_eq!(
        resolved(),
        (
            under(&home, ".config/fluentim/config.txt"),
            under(&home, ".local/share/fluentim"),
            under(&home, ".local/state/fluentim/log"),
        )
    );
    assert_eq!(config_dir(), under(&home, ".config/fluentim"));
    assert_eq!(words_file(), under(&home, ".config/fluentim/words.tsv"));

    // Absolute XDG variables: `<x>/fluentim`.
    let x = std::env::temp_dir().join(format!("fluentim-paths-xdg-{}", std::process::id()));
    for v in VARS {
        set(v, Some(&x));
    }
    assert_eq!(
        resolved(),
        (
            under(&x, "fluentim/config.txt"),
            under(&x, "fluentim"),
            under(&x, "fluentim/log")
        )
    );
    assert_eq!(config_dir(), under(&x, "fluentim"));

    // Relative (and empty) XDG variables are ignored: back to HOME.
    for rel in ["relative/xdg", ""] {
        for v in VARS {
            set(v, Some(Path::new(rel)));
        }
        assert_eq!(
            resolved(),
            (
                under(&home, ".config/fluentim/config.txt"),
                under(&home, ".local/share/fluentim"),
                under(&home, ".local/state/fluentim/log"),
            )
        );
    }

    // No HOME and no absolute XDG variable: no path at all.
    for v in VARS {
        set(v, None);
    }
    set("HOME", None);
    assert_eq!(resolved(), (None, None, None));
    assert_eq!(config_dir(), None);

    // `modified` reads only a file's time; a missing path or no path is None.
    assert_eq!(modified(None), None);
    assert_eq!(modified(Some(home.join("missing/config.txt"))), None);
    assert!(
        modified(Some(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")
        ))
        .is_some()
    );
}
