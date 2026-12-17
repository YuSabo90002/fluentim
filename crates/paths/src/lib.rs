//! Per-user file locations of fluentim (XDG Base Directory rule, Linux only).
//!
//! Each directory is `$VAR/fluentim` when the environment variable `$VAR`
//! holds an absolute path, otherwise `$HOME/<default>/fluentim`; `None` when
//! neither applies. Only `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `HOME` are
//! read. This crate creates, writes and removes nothing; it only names paths
//! and reads a file's modification time.

use std::ffi::OsString;
use std::path::PathBuf;
use std::time::SystemTime;

/// The directory name under every base directory.
const NAME: &str = "fluentim";

/// `<base>/fluentim`, where `<base>` is `xdg` when it is an absolute path and
/// otherwise `home` joined with `default`.
fn resolve(xdg: Option<OsString>, home: Option<OsString>, default: &str) -> Option<PathBuf> {
    let base = match xdg.map(PathBuf::from) {
        Some(p) if p.is_absolute() => p,
        _ => PathBuf::from(home?).join(default),
    };
    Some(base.join(NAME))
}

/// The settings directory: `$XDG_CONFIG_HOME/fluentim`, default
/// `~/.config/fluentim`.
pub fn config_dir() -> Option<PathBuf> {
    resolve(
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::var_os("HOME"),
        ".config",
    )
}

/// The settings file: `config.txt` in [`config_dir`].
pub fn config_file() -> Option<PathBuf> {
    Some(config_dir()?.join("config.txt"))
}

/// The per-user data directory: `$XDG_DATA_HOME/fluentim`, default
/// `~/.local/share/fluentim`.
pub fn data_dir() -> Option<PathBuf> {
    resolve(
        std::env::var_os("XDG_DATA_HOME"),
        std::env::var_os("HOME"),
        ".local/share",
    )
}

/// The last modification time of `path`; `None` when there is no path or it
/// cannot be read.
pub fn modified(path: Option<PathBuf>) -> Option<SystemTime> {
    std::fs::metadata(path?).and_then(|m| m.modified()).ok()
}
