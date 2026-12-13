# fluentim-eval: the offline evaluation command. A separate package so that
# .#fluentim keeps its outputs (no bin/). The paths of the pinned evaluation
# data, .#fluentim's assets (system.dict, zenz models) and the hand-checked
# reading sample, and the flake revision, are baked in at build time; the
# command reads them and fetches nothing.
#
# With `aarch64Cross` (a pkgsCross set) and `qemuUser`, the result is instead
# eval-aarch64: the same crate built for aarch64-linux, wrapped as
# bin/fluentim-eval-aarch64, which runs it under qemu-aarch64 user emulation
# (no host binfmt registration) with FLUENTIM_EVAL_EMULATION=qemu-aarch64.
# system.dict and the zenz safetensors are read with explicit little-endian
# decoding (crates/engine/src/dict.rs, crates/runtime/src/safetensors.rs), so
# the x86_64-built assets are reused unchanged.
{
  lib,
  rustPlatform,
  writeShellScriptBin,
  evalData,
  fluentim,
  rev ? "unknown",
  aarch64Cross ? null,
  qemuUser ? null,
}:

let
  sample = builtins.path {
    path = ../eval/ud-gsd-reading-sample.tsv;
    name = "ud-gsd-reading-sample.tsv";
  };
  build =
    rustPlatform:
    rustPlatform.buildRustPackage {
      pname = "fluentim-eval";
      version = "0.1.0";

      src = lib.fileset.toSource {
        root = ../.;
        fileset = lib.fileset.unions [
          ../Cargo.toml
          ../Cargo.lock
          ../crates
        ];
      };

      cargoLock.lockFile = ../Cargo.lock;
      cargoBuildFlags = [
        "-p"
        "fluentim-eval"
      ];
      # The tests need the evaluation data; they run in the devShell.
      doCheck = false;

      env = {
        FLUENTIM_EVAL_DATA_DIR = "${evalData}";
        FLUENTIM_EVAL_ASSETS_DIR = "${fluentim}/share/fluentim";
        FLUENTIM_EVAL_SAMPLE = "${sample}";
        FLUENTIM_EVAL_COMMIT = rev;
      };

      meta = {
        description = "fluentim-eval: offline evaluation of fluentim's implicit-commit judgment on pinned public corpora";
        license = lib.licenses.mit;
        platforms = lib.platforms.linux;
        mainProgram = "fluentim-eval";
      };
    };
in
if aarch64Cross == null then
  build rustPlatform
else
  let
    arm = build aarch64Cross.rustPlatform;
  in
  writeShellScriptBin "fluentim-eval-aarch64" ''
    export FLUENTIM_EVAL_EMULATION=qemu-aarch64
    exec ${qemuUser}/bin/qemu-aarch64 ${arm}/bin/fluentim-eval "$@"
  ''
