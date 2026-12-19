//! The Windows text service of fluentim: a TSF text input processor over
//! [`fluentim_core::Session`].
//!
//! - [`keys`]: the virtual-key table (the same keys and actions as fcitx5's).
//! - [`text`]: what goes into the document after a change, in UTF-16 units.
//! - [`candidates`]: what the candidate window shows, paged as in fcitx5.
//! - `setup` (Windows only): registration (the COM class, the profile and its
//!   categories, enabling for a user), shared by the DLL and
//!   `fluentim-setup.exe`, which the installer runs.
//! - `tip` (Windows only): the COM objects, the edit sessions, the display
//!   attributes and the DLL entry points.
//!
//! The text service never learns (`fluentim_core::forbid_learning`) until the
//! sensitive-field gate exists (docs/windows-plan.md, M005), and it opens the
//! engine on a background thread after activation: keys pass through to the
//! application until the engine is open.

pub mod candidates;
pub mod keys;
pub mod text;

#[cfg(windows)]
mod guids;
#[cfg(windows)]
pub mod setup;
#[cfg(windows)]
mod tip;
