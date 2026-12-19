//! The input log of the fcitx5 layer: fcitx5's capability flags mapped to the
//! core's neutral field information.
//!
//! The gate and the recorder live in [`fluentim_core::logging`] and are
//! re-exported here. [`ContextInfo`] is what fcitx5 tells about an input
//! context; as a [`Field`] it is a [`FieldInfo`]: any one of [`CAP_NO_LOG`] makes the
//! field sensitive, and the `xim` frontend is the legacy frontend recorded
//! only with `log_xim`.

pub use fluentim_core::logging::*;

/// `fcitx::CapabilityFlag::Password`.
pub const CAP_PASSWORD: u64 = 1 << 3;
/// `fcitx::CapabilityFlag::Terminal`.
pub const CAP_TERMINAL: u64 = 1 << 32;
/// `fcitx::CapabilityFlag::Sensitive`.
pub const CAP_SENSITIVE: u64 = 1 << 36;
/// `fcitx::CapabilityFlag::Disable`.
pub const CAP_DISABLE: u64 = 1 << 40;
/// Any one of these flags stops recording (`testAny`, not `test(PasswordOrSensitive)`).
pub const CAP_NO_LOG: u64 = CAP_PASSWORD | CAP_TERMINAL | CAP_SENSITIVE | CAP_DISABLE;

/// What fcitx5 tells about an input context.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContextInfo {
    /// `InputContext::program()` (empty when unknown).
    pub program: String,
    /// `InputContext::frontendName()`.
    pub frontend: String,
    /// `InputContext::capabilityFlags()` as an integer.
    pub capabilities: u64,
}

impl Field for ContextInfo {
    fn field(&self) -> FieldInfo {
        FieldInfo {
            program: self.program.clone(),
            sensitive: self.capabilities & CAP_NO_LOG != 0,
            xim: self.frontend == "xim",
        }
    }
}
