//! The Windows per-user paths: settings in the roaming application data
//! folder, data in the local one, and the module's own directory. Nothing is
//! created: the paths are only compared with what Windows reports.

#![cfg(windows)]

use std::path::PathBuf;

use fluentim_paths::{config_dir, config_file, data_dir, module_dir};

fn env_dir(var: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(var).unwrap_or_else(|| panic!("{var} is not set")))
}

fn same(a: &std::path::Path, b: &std::path::Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

#[test]
fn settings_roam_and_data_stays_local() {
    let config = config_dir().expect("config_dir");
    assert!(config.is_absolute(), "{}", config.display());
    assert!(same(&config, &env_dir("APPDATA").join("fluentim")), "{}", config.display());
    assert_eq!(config_file(), Some(config.join("config.txt")));

    let data = data_dir().expect("data_dir");
    assert!(same(&data, &env_dir("LOCALAPPDATA").join("fluentim")), "{}", data.display());
}

#[test]
fn module_dir_is_the_directory_of_this_test_executable() {
    // The test links fluentim-paths statically, so the module is the EXE.
    let exe = std::env::current_exe().unwrap();
    let dir = module_dir().expect("module_dir");
    assert!(same(&dir, exe.parent().unwrap()), "{} vs {}", dir.display(), exe.display());
}
