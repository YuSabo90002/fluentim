//! The per-user directories are `fluentim`'s own, never Sweet IME's and never
//! the folder of the product's former name.
//!
//! Every case that changes the environment lives in one test function, so
//! parallel tests in this binary cannot see a half-changed environment.

use std::path::PathBuf;

use sweet_engine::paths;

#[test]
fn config_and_data_dirs_are_under_fluentim() {
    let root = std::env::temp_dir().join(format!("fluentim-paths-test-{}", std::process::id()));
    let config = root.join("config");
    let data = root.join("data");
    let home = root.join("home");

    // SAFETY: this is the only test in this binary that touches the environment.
    unsafe {
        std::env::set_var("XDG_CONFIG_HOME", &config);
        std::env::set_var("XDG_DATA_HOME", &data);
        std::env::set_var("HOME", &home);
    }
    assert_eq!(paths::config_dir(), Some(config.join("fluentim")));
    assert_eq!(paths::data_dir(), Some(data.join("fluentim")));
    assert_eq!(paths::config_file(), Some(config.join("fluentim").join("config.txt")));

    // Unset or relative XDG variables fall back to $HOME.
    unsafe {
        std::env::remove_var("XDG_CONFIG_HOME");
        std::env::set_var("XDG_DATA_HOME", "relative/data");
    }
    assert_eq!(paths::config_dir(), Some(home.join(".config/fluentim")));
    assert_eq!(paths::data_dir(), Some(home.join(".local/share/fluentim")));

    // Nothing points at Sweet IME's directories.
    for p in [paths::config_dir(), paths::data_dir()].into_iter().flatten() {
        let s = p.to_string_lossy();
        assert!(!s.contains("sweet-ime") && !s.contains("SweetIME"), "{s}");
    }
    assert_ne!(paths::config_dir(), Some(PathBuf::from(&home).join(".config/sweet-ime")));

    // Nothing points at the folder of the former product name, with the XDG
    // variables unset or relative (above) and set again.
    let former = concat!("sek", "kai"); // former product name
    let check = || {
        let all = [paths::config_dir(), paths::data_dir(), paths::config_file()];
        for p in all.into_iter().flatten() {
            let names: Vec<_> = p.components().map(|c| c.as_os_str().to_owned()).collect();
            assert!(names.iter().any(|n| n == "fluentim"), "{}", p.display());
            assert!(!names.iter().any(|n| n == former), "{}", p.display());
            assert!(!p.to_string_lossy().contains(former), "{}", p.display());
        }
    };
    check();
    unsafe {
        std::env::set_var("XDG_CONFIG_HOME", &config);
        std::env::set_var("XDG_DATA_HOME", &data);
    }
    check();
}
