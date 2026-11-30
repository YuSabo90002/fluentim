//! Where the input log lives (sekkai M008 E18). Reads only `XDG_STATE_HOME`
//! and `HOME`; creates nothing.

use std::path::{Path, PathBuf};

/// `$XDG_STATE_HOME/sekkai/log` when `XDG_STATE_HOME` is absolute, otherwise
/// `$HOME/.local/state/sekkai/log`; `None` when neither applies (the same rule
/// as `xdg_dir` in sweet-engine's paths.rs).
pub fn log_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))?;
    Some(base.join("sekkai").join("log"))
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
