//! The frontend-neutral core of fluentim.
//!
//! Everything a frontend needs that does not depend on its input framework:
//!
//! - [`config`]: `config.txt` and [`Settings`];
//! - [`worker`]: the judgment worker thread ([`worker::JudgeWorker`]);
//! - [`learning`]: which commits local learning learns ([`learning::Tracker`]);
//! - [`logging`]: the input log and learning gate over neutral field
//!   information ([`logging::FieldInfo`]) and the [`logging::Recorder`];
//! - [`session`]: the per-context flow ([`Session`]) over one process-wide
//!   worker with the Mitsume judge.
//!
//! A frontend (fluentim-fcitx5; later the Windows TSF text service) maps its
//! keys to [`Input`], its field information to [`logging::FieldInfo`], reads
//! the [`Session`]'s machine for what to show, and wakes its own main thread
//! when a judgment is ready. Nothing here depends on an operating system or
//! an input framework.

pub mod learning;
pub mod logging;
pub mod session;
pub mod worker;

pub use fluentim_config as config;
pub use fluentim_config::{
    Converter, DEFAULT_JUDGMENT, LogSettings, MARGINAL_RHO, MITSUME_STRONG_NATS, MITSUME_THRESHOLD_NATS, PREVIOUS_STRONG_NATS, PREVIOUS_THRESHOLD_NATS, Pending, Settings,
    converter_thresholds, parse_config,
};
pub use session::{Input, Notifier, RESULT_CONSUMED, RESULT_MODE_CHANGED, Session, forbid_learning, mitsume_dirs, preload, sync_learning, worker, worker_state};
