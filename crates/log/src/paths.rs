//! Where the input log and the learned histories live. Creates nothing.
//!
//! - Unix: reads only `XDG_STATE_HOME` and `HOME`.
//! - Windows: there is no input log ([`log_dir`] is `None`); the learned
//!   histories live in `%LOCALAPPDATA%\fluentim\learn` (`fluentim-paths`,
//!   the known folder, no environment variable).

use std::path::{Path, PathBuf};

/// `$XDG_STATE_HOME/fluentim/log` when `XDG_STATE_HOME` is absolute, otherwise
/// `$HOME/.local/state/fluentim/log`; `None` when neither applies (the same XDG
/// Base Directory rule as `fluentim-paths`). Always `None` on Windows: the
/// Windows build has no input log.
pub fn log_dir() -> Option<PathBuf> {
    #[cfg(not(windows))]
    {
        Some(state_dir()?.join("log"))
    }
    #[cfg(windows)]
    {
        None
    }
}

/// `$XDG_STATE_HOME/fluentim/learn` (or `$HOME/.local/state/fluentim/learn`),
/// the learned histories of local learning; `None` as for [`log_dir`].
#[cfg(not(windows))]
pub fn learn_dir() -> Option<PathBuf> {
    Some(state_dir()?.join("learn"))
}

/// `%LOCALAPPDATA%\fluentim\learn`, the learned histories of local
/// learning (one pair shared by every application of the user).
#[cfg(windows)]
pub fn learn_dir() -> Option<PathBuf> {
    Some(fluentim_paths::data_dir()?.join("learn"))
}

/// `$XDG_STATE_HOME/fluentim` when `XDG_STATE_HOME` is absolute, otherwise
/// `$HOME/.local/state/fluentim`.
#[cfg(not(windows))]
fn state_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))?;
    Some(base.join("fluentim"))
}

/// Whether `path` (made absolute against the current directory when relative)
/// or any of its ancestors contains an entry named `.git` (directory or file).
/// `path` need not exist; only existing ancestors can contain one. Runs no
/// external command.
pub fn inside_git_repo(path: &Path) -> bool {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        match std::env::current_dir() {
            Ok(cwd) => cwd.join(path),
            // Cannot tell where we are: treat as inside so nothing is written.
            Err(_) => return true,
        }
    };
    abs.ancestors()
        .any(|dir| std::fs::symlink_metadata(dir.join(".git")).is_ok())
}
