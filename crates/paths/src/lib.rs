//! Per-user file locations of fluentim.
//!
//! - Linux and other Unix systems (the XDG Base Directory rule): each directory
//!   is `$VAR/fluentim` when the environment variable `$VAR` holds an absolute
//!   path, otherwise `$HOME/<default>/fluentim`; `None` when neither applies.
//!   Only `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `HOME` are read.
//! - Windows: the known folders, never an environment variable. Settings
//!   roam with the user (`FOLDERID_RoamingAppData`, `%APPDATA%\fluentim`);
//!   data stays on the machine (`FOLDERID_LocalAppData`,
//!   `%LOCALAPPDATA%\fluentim`). [`module_dir`] names the directory of the
//!   module (DLL or EXE) this code is linked into, where the installed bundle
//!   is looked up.
//!
//! This crate creates, writes and removes nothing; it only names paths and
//! reads a file's modification time.

#[cfg(not(windows))]
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::SystemTime;

#[cfg(windows)]
mod windows;

/// The directory name under every base directory.
const NAME: &str = "fluentim";

/// `<base>/fluentim`, where `<base>` is `xdg` when it is an absolute path and
/// otherwise `home` joined with `default`.
#[cfg(not(windows))]
fn resolve(xdg: Option<OsString>, home: Option<OsString>, default: &str) -> Option<PathBuf> {
    let base = match xdg.map(PathBuf::from) {
        Some(p) if p.is_absolute() => p,
        _ => PathBuf::from(home?).join(default),
    };
    Some(base.join(NAME))
}

/// The settings directory: `$XDG_CONFIG_HOME/fluentim`, default
/// `~/.config/fluentim` (Windows: `%APPDATA%\fluentim`).
#[cfg(not(windows))]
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

/// The words the user registered: `words.tsv` in [`config_dir`].
pub fn words_file() -> Option<PathBuf> {
    Some(config_dir()?.join("words.tsv"))
}

/// The settings directory (Windows): `fluentim` in the roaming application
/// data folder.
#[cfg(windows)]
pub fn config_dir() -> Option<PathBuf> {
    Some(windows::roaming_app_data()?.join(NAME))
}

/// The per-user data directory (Windows): `fluentim` in the local
/// application data folder. The learned histories live under it.
#[cfg(windows)]
pub fn data_dir() -> Option<PathBuf> {
    Some(windows::local_app_data()?.join(NAME))
}

/// The directory of the module (the DLL or EXE) this code is linked into;
/// `None` when Windows cannot tell.
#[cfg(windows)]
pub fn module_dir() -> Option<PathBuf> {
    windows::module_dir()
}

/// The per-user data directory: `$XDG_DATA_HOME/fluentim`, default
/// `~/.local/share/fluentim`.
#[cfg(not(windows))]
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
