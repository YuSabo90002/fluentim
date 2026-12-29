//! Reads and writes `config.txt` and `words.tsv`: the only place of the app that writes a file.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use fluentim_config::edit::{remove_key, set_key};

/// The text of the file, and why the app must not write it.
pub struct Contents {
    pub text: String,
    pub locked: Option<String>,
}

/// The file's name, for messages.
fn name(path: &Path) -> std::borrow::Cow<'_, str> {
    path.file_name().unwrap_or_default().to_string_lossy()
}

/// Reads `path`. A missing file is an empty one.
pub fn read(path: &Path) -> Contents {
    let name = name(path);
    let failed = |e: std::io::Error| Contents { text: String::new(), locked: Some(format!("{name} を読めません（{e}）")) };
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::NotFound => return Contents { text: String::new(), locked: None },
        Err(e) => return failed(e),
    };
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => return failed(e),
    };
    let (text, utf8) = match String::from_utf8(bytes) {
        Ok(text) => (text, true),
        Err(e) => (String::from_utf8_lossy(e.as_bytes()).into_owned(), false),
    };
    let locked = if meta.is_symlink() {
        // Replacing it would cut it off from what manages it.
        Some("がシンボリックリンクなので、ここでは変えられません。リンク元（Home Manager など）で変えてください")
    } else if meta.permissions().readonly() {
        Some("が読み取り専用なので、ここでは変えられません")
    } else if !utf8 {
        Some("が UTF-8 ではないので、ここでは変えられません")
    } else {
        None
    };
    Contents { text, locked: locked.map(|reason| format!("{name} {reason}")) }
}

/// Reads the file again and changes only `key`: to `value`, or back to its
/// default (no line) for `None`. Returns the new text.
pub fn change(path: &Path, key: &str, value: Option<&str>) -> Result<String, String> {
    update(path, |text| match value {
        Some(value) => set_key(text, key, value),
        None => Ok(remove_key(text, key)),
    })
}

/// Reads the file again, and writes what `edit` makes of it when that is
/// another text. Returns the new text.
pub fn update(path: &Path, edit: impl FnOnce(&str) -> Result<String, String>) -> Result<String, String> {
    let Contents { text, locked } = read(path);
    if let Some(reason) = locked {
        return Err(reason);
    }
    let new = edit(&text)?;
    if new != text {
        replace(path, &new).map_err(|e| format!("{} に書けません（{e}）", name(path)))?;
    }
    Ok(new)
}

/// Writes a temporary file beside `path` and renames it over `path`, so that
/// the IME never reads half a file.
fn replace(path: &Path, text: &str) -> std::io::Result<()> {
    let dir = path.parent().ok_or(ErrorKind::InvalidInput)?;
    fs::create_dir_all(dir)?;
    let tmp: PathBuf = dir.join(format!(".{}.{}.tmp", name(path), std::process::id()));
    let written = (|| {
        let mut file = fs::File::create(&tmp)?;
        if let Ok(meta) = fs::metadata(path) {
            file.set_permissions(meta.permissions())?;
        }
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh directory, removed at the end of the test.
    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("fluentim-settings-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Dir(dir)
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_missing_file_is_empty_and_is_made_with_its_directory() {
        let dir = Dir::new("missing");
        let path = dir.0.join("fluentim/config.txt");
        let c = read(&path);
        assert_eq!((c.text.as_str(), c.locked), ("", None));
        // Nothing to reset: no file is made.
        assert_eq!(change(&path, "hold", None).unwrap(), "");
        assert!(!path.exists());
        assert_eq!(change(&path, "hold", Some("2")).unwrap(), "hold = 2\n");
        assert_eq!(fs::read_to_string(&path).unwrap(), "hold = 2\n");
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1, "the temporary file is left");
    }

    #[test]
    fn changes_what_the_file_holds_now() {
        let dir = Dir::new("now");
        let path = dir.0.join("config.txt");
        fs::write(&path, "# mine\nhold = 1\n").unwrap();
        read(&path);
        fs::write(&path, "# mine\nhold = 1\nedit = on\n").unwrap();
        assert_eq!(change(&path, "hold", Some("4")).unwrap(), "# mine\nhold = 4\nedit = on\n");
        assert_eq!(change(&path, "hold", None).unwrap(), "# mine\nedit = on\n");
        assert!(change(&path, "hold", Some("9")).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "# mine\nedit = on\n");
    }

    #[test]
    fn updates_another_file_beside_it() {
        let dir = Dir::new("words");
        let path = dir.0.join("words.tsv");
        assert_eq!(update(&path, |text| Ok(format!("{text}a\n"))).unwrap(), "a\n");
        assert_eq!(update(&path, |text| Ok(format!("{text}b\n"))).unwrap(), "a\nb\n");
        assert_eq!(update(&path, |_| Err("no".to_string())), Err("no".to_string()));
        assert_eq!(fs::read_to_string(&path).unwrap(), "a\nb\n");
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1, "the temporary file is left");
    }

    #[test]
    fn does_not_write_a_file_that_is_not_utf8() {
        let dir = Dir::new("utf8");
        let path = dir.0.join("config.txt");
        fs::write(&path, b"hold = 1\n# \x83\x7f\n").unwrap();
        assert!(read(&path).locked.is_some());
        assert!(change(&path, "hold", Some("2")).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"hold = 1\n# \x83\x7f\n");
    }

    #[cfg(unix)]
    #[test]
    fn leaves_a_symlink_and_a_read_only_file_and_keeps_the_mode() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let dir = Dir::new("unix");
        let (real, path) = (dir.0.join("real.txt"), dir.0.join("config.txt"));
        fs::write(&real, "hold = 1\n").unwrap();
        symlink(&real, &path).unwrap();
        let c = read(&path);
        assert_eq!(c.text, "hold = 1\n");
        assert!(c.locked.is_some());
        assert!(change(&path, "hold", Some("2")).is_err());
        assert!(fs::symlink_metadata(&path).unwrap().is_symlink());

        fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
        change(&real, "hold", Some("2")).unwrap();
        assert_eq!(fs::metadata(&real).unwrap().permissions().mode() & 0o777, 0o600);

        fs::set_permissions(&real, fs::Permissions::from_mode(0o400)).unwrap();
        assert!(change(&real, "hold", Some("3")).is_err());
        assert_eq!(fs::read_to_string(&real).unwrap(), "hold = 2\n");
    }
}
