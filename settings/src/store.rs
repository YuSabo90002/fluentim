//! What the window shows: `config.txt` and `words.tsv` as last read. Every change goes to the file at once.

use std::path::PathBuf;

use fluentim_config::words::{UserWord, add_word, parse_words, remove_word, replace_word};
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
    words_path: Option<PathBuf>,
    /// The words the user registered, in the file's order.
    pub words: Vec<UserWord>,
    /// Lines of `words.tsv` that cannot be used.
    pub words_skipped: usize,
    /// Why the words cannot be changed.
    pub words_locked: Option<String>,
}

/// A change of the registered words.
pub enum Change<'a> {
    Add(&'a UserWord),
    Replace(&'a UserWord, &'a UserWord),
    Remove(&'a UserWord),
}

impl Global for Store {}

impl Store {
    pub fn new(path: Option<PathBuf>, words_path: Option<PathBuf>) -> Self {
        let mut store = Store {
            path,
            settings: Settings::default(),
            locked: None,
            error: None,
            words_path,
            words: Vec::new(),
            words_skipped: 0,
            words_locked: None,
        };
        store.reload();
        store
    }

    pub fn path(&self) -> Option<&PathBuf> {
        self.path.as_ref()
    }

    /// Reads the files again (they may have been edited elsewhere).
    pub fn reload(&mut self) {
        self.reload_settings();
        self.reload_words();
    }

    fn reload_words(&mut self) {
        let Some(path) = &self.words_path else {
            self.words_locked = Some("単語のファイルの場所が分かりません".to_string());
            return;
        };
        let contents = file::read(path);
        self.show_words(&contents.text);
        self.words_locked = contents.locked;
    }

    fn show_words(&mut self, text: &str) {
        let (words, warnings) = parse_words(text);
        self.words = words;
        self.words_skipped = warnings.len();
    }

    /// Makes one change in `words.tsv` as it is now. An error says why it was
    /// not saved.
    pub fn change_words(&mut self, change: Change) -> Result<(), String> {
        let Some(path) = &self.words_path else { return Err("単語のファイルの場所が分かりません".to_string()) };
        let saved = file::update(path, |text| match change {
            Change::Add(word) => add_word(text, word),
            Change::Replace(old, new) => replace_word(text, old, new),
            Change::Remove(word) => Ok(remove_word(text, word)),
        });
        match saved {
            Ok(text) => {
                self.show_words(&text);
                Ok(())
            }
            Err(e) => {
                self.reload_words();
                Err(e)
            }
        }
    }

    fn reload_settings(&mut self) {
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
