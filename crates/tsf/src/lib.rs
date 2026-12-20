//! The Windows text service of fluentim: a TSF text input processor over
//! [`fluentim_core::Session`].
//!
//! - [`keys`]: the virtual-key table (the same keys and actions as fcitx5's).
//! - [`text`]: what goes into the document after a change, in UTF-16 units.
//! - [`candidates`]: what the candidate window shows, paged as in fcitx5.
//! - [`field`]: the sensitive-field gate (what is never learned).
//! - [`mode`]: what the input mode indicator in the taskbar shows.
//! - `setup` (Windows only): registration (the COM class, the profile and its
//!   categories, enabling for a user), shared by the DLL and
//!   `fluentim-setup.exe`, which the installer runs.
//! - `tip` (Windows only): the COM objects, the edit sessions, the display
//!   attributes and the DLL entry points.
//!
//! The text service learns locally (one set of files in
//! `%LOCALAPPDATA%\fluentim\learn` shared by every app, merged under a lock)
//! except in sensitive fields ([`field`]) and AppContainer apps, and it opens
//! the engine on a background thread after activation: keys pass through to
//! the application until the engine is open.

pub mod candidates;
pub mod field;
pub mod keys;
pub mod mode;
pub mod text;

#[cfg(windows)]
mod guids;
#[cfg(windows)]
pub mod setup;
#[cfg(windows)]
mod tip;
