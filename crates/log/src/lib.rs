//! fluentim's input log: record types, the log directory, and the writer.
//!
//! - Location: `$XDG_STATE_HOME/fluentim/log/` (or `$HOME/.local/state/fluentim/log/`
//!   when `XDG_STATE_HOME` is unset, empty or relative), outside every git
//!   repository; nothing is written when the resolved directory lies inside one.
//!   See [`log_dir`] and [`inside_git_repo`].
//! - Format: JSON Lines, one [`Record`] per line, one file per local-time day
//!   of the event (`YYYY-MM-DD.jsonl`). Directories are created
//!   0700 and files 0600; an existing directory or file readable by group or
//!   others is never written. Unix only: the Windows build has no input log.
//! - Windows: only the learned histories, under `%LOCALAPPDATA%\fluentim\learn`,
//!   in a directory with a protected DACL (the user and SYSTEM); a directory or
//!   file that a broad group may open is never written.
//! - This crate is the only fluentim crate allowed to write files; the fcitx5,
//!   input and rule crates keep their write ban.
//! - [`parse_line`] is the single read-back entry point, for tools outside the
//!   addon; fluentim's fcitx5, input and rule crates never read the log
//!   back. Local learning does not use the log: [`LearnStore`] keeps the
//!   learned histories in their own files under `…/fluentim/learn/`.

mod paths;
mod writer;

pub use paths::{inside_git_repo, learn_dir, log_dir};
pub use writer::{LOCK_WAIT, LearnLock, LearnStore, WriteError, Writer};
#[cfg(unix)]
pub use writer::file_name_for;

/// Version of the line format written in every record's `v`.
pub const FORMAT_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Record {
    /// Format version, FORMAT_VERSION.
    pub v: u32,
    /// Event time: UTC milliseconds since the Unix epoch.
    pub t: u64,
    /// Input context number: process start time (UTC ms) × 1000 + the input
    /// context's sequence number within the process (from 1).
    pub ctx: u64,
    #[serde(flatten)]
    pub event: Event,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// An input context boundary (paragraph end for import-log).
    Boundary {
        cause: Cause,
    },
    /// One flushed piece. surface/reading/keys are None only for an English piece
    /// recorded as its length (log_english = off).
    Flush {
        surface: Option<String>,
        reading: Option<String>,
        keys: Option<String>,
        /// Characters (Unicode scalar values) of the flushed surface, always set.
        chars: u32,
        english: bool,
        forced: bool,
        trigger: Trigger,
    },
    /// A candidate other than the judged one was flushed. None when either side is
    /// an English spelling and log_english = off.
    Reselect {
        before: Option<String>,
        after: Option<String>,
        english: bool,
    },
    Edit {
        action: EditAction,
    },
    /// One BackSpace passed to the application with an empty preedit (no content).
    Backspace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    Focus,
    Click,
    ImeOff,
    Enter,
    Move,
    Gate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    Judgment,
    Period,
    Punct,
    EnglishSpace,
    Enter,
    Move,
    Focus,
    Click,
    ImeOff,
    Approve,
    Candidate,
    Limit,
}

impl Trigger {
    /// Whether this trigger is a forced flush (anything but the judgment and
    /// the punctuation / English-space flushes).
    pub fn forced(self) -> bool {
        match self {
            Trigger::Judgment | Trigger::Period | Trigger::Punct | Trigger::EnglishSpace => false,
            Trigger::Enter
            | Trigger::Move
            | Trigger::Focus
            | Trigger::Click
            | Trigger::ImeOff
            | Trigger::Approve
            | Trigger::Candidate
            | Trigger::Limit => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditAction {
    Enter,
    End,
    Cancel,
}

/// One JSON object followed by exactly one `\n`; no other newline (newlines in
/// strings are escaped by JSON). Strings are kept as given (no normalization).
pub fn to_line(rec: &Record) -> String {
    // Serializing these plain types cannot fail (string keys, no maps with
    // non-string keys, no custom serializers).
    let mut line = serde_json::to_string(rec).expect("a Record always serializes");
    line.push('\n');
    line
}

/// Why a log line could not be read back.
#[derive(Debug)]
pub enum ParseError {
    /// Not JSON, or not a record (including a line cut short by a crash).
    Json(serde_json::Error),
    /// A record of another format version.
    Version(u32),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Json(e) => write!(f, "not a log record: {e}"),
            ParseError::Version(v) => {
                write!(
                    f,
                    "unsupported log format version {v} (expected {FORMAT_VERSION})"
                )
            }
        }
    }
}

impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ParseError::Json(e) => Some(e),
            ParseError::Version(_) => None,
        }
    }
}

/// Reads one log line (a trailing `\n` or `\r\n` is optional). The only
/// read-back entry point; never used by fluentim itself.
pub fn parse_line(line: &str) -> Result<Record, ParseError> {
    let line = line.strip_suffix('\n').unwrap_or(line);
    let line = line.strip_suffix('\r').unwrap_or(line);

    #[derive(serde::Deserialize)]
    struct Version {
        v: u32,
    }
    let Version { v } = serde_json::from_str(line).map_err(ParseError::Json)?;
    if v != FORMAT_VERSION {
        return Err(ParseError::Version(v));
    }
    serde_json::from_str(line).map_err(ParseError::Json)
}
