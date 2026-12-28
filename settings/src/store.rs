//! The settings shown by the window: what `config.txt` held when it was last
//! read. Every change goes to the file at once.

use std::path::PathBuf;

use fluentim_config::{Settings, parse_config};
use gpui_kit::{App, Global};

use crate::file;

pub struct Store {
    path: Option<PathBuf>,
    pub settings: Settings,
    /// Why nothing can be changed.
    pub locked: Option<String>,
    /// Why the last change was not saved.
    pub error: Option<String>,
}

impl Global for Store {}

impl Store {
    pub fn new(path: Option<PathBuf>) -> Self {
        let mut store = Store { path, settings: Settings::default(), locked: None, error: None };
        store.reload();
        store
    }

    pub fn path(&self) -> Option<&PathBuf> {
        self.path.as_ref()
    }

    /// Reads the file again (it may have been edited elsewhere).
    pub fn reload(&mut self) {
        let Some(path) = &self.path else {
            self.locked = Some("設定ファイルの場所が分かりません".to_string());
            return;
        };
        let contents = file::read(path);
        self.settings = parse_config(&contents.text).0;
        self.locked = contents.locked;
    }

    /// Whether `key` has another value than its default.
    pub fn is_changed(&self, key: &str) -> bool {
        self.settings.value(key) != Settings::default().value(key)
    }

    fn change(&mut self, key: &str, value: Option<&str>) {
        let Some(path) = &self.path else { return };
        match file::change(path, key, value) {
            Ok(text) => {
                self.settings = parse_config(&text).0;
                self.error = None;
            }
            Err(e) => {
                self.reload();
                self.error = Some(e);
            }
        }
    }
}

/// Writes `key = value`, or removes the key for `None`, and shows the result.
pub fn change(key: &str, value: Option<&str>, cx: &mut App) {
    cx.global_mut::<Store>().change(key, value);
    cx.refresh_windows();
}
