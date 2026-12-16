//! Mitsume in the evaluation: the runtime wrapper lives in
//! [`fluentim_mitsume`] (M008 T001) and is re-exported here; this module
//! keeps only the pins baked into `.#eval` at build time.

use std::path::PathBuf;

pub use fluentim_mitsume::{
    BUNDLE_FILES, Converted, DagEdge, IME_THREADS_MAX, Mitsume, MitsumeSegment, THREADS_ENV, cpu_features, ime_threads,
};

/// The mitsume-v1-nano bundle baked into `.#eval`; `None` in other builds.
pub fn default_bundle_dir() -> Option<PathBuf> {
    option_env!("FLUENTIM_EVAL_MITSUME_DIR").map(PathBuf::from)
}

/// The pinned mitsume-engine commit (40 hex) baked into `.#eval`; `"unknown"`
/// in other builds.
pub fn engine_commit() -> &'static str {
    option_env!("FLUENTIM_EVAL_MITSUME_ENGINE").unwrap_or("unknown")
}

/// The pinned mitsume-v1-nano revision (40 hex) baked into `.#eval`;
/// `"unknown"` in other builds.
pub fn model_revision() -> &'static str {
    option_env!("FLUENTIM_EVAL_MITSUME_MODEL").unwrap_or("unknown")
}
