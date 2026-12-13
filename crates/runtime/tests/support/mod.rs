//! Locates the Nix-pinned model files for the runtime's tests.
//!
//! `FLUENTIM_TEST_ASSETS` names the `share/fluentim` directory of
//! `nix build .#fluentim`. The tests never skip: an unset variable or a
//! missing file fails them with a message naming the variable.

#![allow(dead_code)]

use std::path::PathBuf;

use fluentim_runtime::{Activations, KernelChoice, Options, Runtime};

pub const ASSETS_VAR: &str = "FLUENTIM_TEST_ASSETS";

/// `$FLUENTIM_TEST_ASSETS/zenz-v3.1-<size>`, with its four files checked.
pub fn model_dir(size: &str) -> PathBuf {
    let root = std::env::var_os(ASSETS_VAR).unwrap_or_else(|| {
        panic!("{ASSETS_VAR} is not set: point it at the share/fluentim directory of `nix build .#fluentim`")
    });
    let dir = PathBuf::from(root).join(format!("zenz-v3.1-{size}"));
    for name in [
        "config.json",
        "vocab.json",
        "merges.txt",
        "model.safetensors",
    ] {
        let f = dir.join(name);
        assert!(
            f.is_file(),
            "{ASSETS_VAR}: {} is missing (expected the share/fluentim directory of `nix build .#fluentim`)",
            f.display()
        );
    }
    dir
}

/// The model with the default activations ([`Activations::Int8`]).
pub fn load(size: &str, threads: usize, kernel: KernelChoice) -> Runtime {
    load_with(size, threads, kernel, Activations::Int8)
}

pub fn load_with(
    size: &str,
    threads: usize,
    kernel: KernelChoice,
    activations: Activations,
) -> Runtime {
    Runtime::load(
        &model_dir(size),
        Options {
            threads,
            kernel,
            activations,
        },
    )
    .unwrap_or_else(|e| panic!("load zenz-v3.1-{size} ({}): {e:#}", activations.label()))
}

pub fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

pub fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}
