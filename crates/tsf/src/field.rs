//! The sensitive-field gate of the text service: what it saw about the
//! focused field, turned into the [`FieldInfo`] the session's log and
//! learning gates read. A sensitive field is never learned (nor recorded).
//!
//! Sensitive:
//! - no focused context, or one TSF marks as keyboard-disabled or empty
//!   (`GUID_COMPARTMENT_KEYBOARD_DISABLED`, `GUID_COMPARTMENT_EMPTYCONTEXT`);
//! - an input scope of a secret ([`SECRET_SCOPES`]: password, private,
//!   numeric password, PINs);
//! - an `Edit` control with `ES_PASSWORD`;
//! - a thread in secure mode (the sign-in and other secure desktops) or a
//!   console window (`TF_TMF_SECUREMODE`, `TF_TMF_CONSOLE`).
//!
//! A keyboard-disabled or empty context also gets no input at all
//! ([`Facts::no_input`]): keys pass through, nothing is composed or shown.
//!
//! The application is the process's executable; the default exclusion list
//! (`fluentim_core::config::DEFAULT_LOG_EXCLUDE`) holds the Windows terminals
//! and password managers too. Apps in an AppContainer neither read nor write
//! the learned files at all (`fluentim_core::forbid_learning`).

use fluentim_core::logging::FieldInfo;

/// `InputScope` values of secret fields (InputScope.h): `IS_PASSWORD` 31,
/// `IS_PRIVATE` 61, `IS_NUMERIC_PASSWORD` 63, `IS_NUMERIC_PIN` 64,
/// `IS_ALPHANUMERIC_PIN` 65, `IS_ALPHANUMERIC_PIN_SET` 66.
pub const SECRET_SCOPES: [i32; 6] = [31, 61, 63, 64, 65, 66];

/// `TF_TMF_SECUREMODE`: the thread manager runs in secure mode.
pub const TMF_SECUREMODE: u32 = 0x2;
/// `TF_TMF_CONSOLE`: the thread manager serves a console window.
pub const TMF_CONSOLE: u32 = 0x40;

/// What the text service saw about the focused field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// A context has the focus.
    pub context: bool,
    /// Its `GUID_COMPARTMENT_KEYBOARD_DISABLED` is set.
    pub keyboard_disabled: bool,
    /// Its `GUID_COMPARTMENT_EMPTYCONTEXT` is set.
    pub empty_context: bool,
    /// The input scopes at its selection.
    pub scopes: Vec<i32>,
    /// Its window is an `Edit` control with `ES_PASSWORD`.
    pub password_edit: bool,
    /// The `TF_TMF_*` flags the text service was activated with.
    pub thread_flags: u32,
}

impl Facts {
    /// Whether nothing typed in this field may be learned or recorded.
    pub fn sensitive(&self) -> bool {
        !self.context
            || self.keyboard_disabled
            || self.empty_context
            || self.password_edit
            || self.scopes.iter().any(|s| SECRET_SCOPES.contains(s))
            || self.thread_flags & (TMF_SECUREMODE | TMF_CONSOLE) != 0
    }

    /// Whether the field takes no input method at all: TSF marks its context
    /// keyboard-disabled or empty (Edge's password inputs are both). Every
    /// key passes through to the application there.
    pub fn no_input(&self) -> bool {
        self.keyboard_disabled || self.empty_context
    }

    /// The field as the session's gates see it, in `program`.
    pub fn info(&self, program: &str) -> FieldInfo {
        FieldInfo { program: program.to_string(), sensitive: self.sensitive(), xim: false }
    }
}
