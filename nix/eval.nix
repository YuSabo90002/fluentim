# fluentim-eval: the offline evaluation command. A separate package so that
# .#fluentim keeps its outputs (no bin/). The paths of the pinned evaluation
# data, .#fluentim's assets (system.dict, zenz models) and the hand-checked
# reading sample, and the flake revision, are baked in at build time; the
# command reads them and fetches nothing.
{
  lib,
  rustPlatform,
  evalData,
  fluentim,
  rev ? "unknown",
}:

let
  sample = builtins.path {
    path = ../eval/ud-gsd-reading-sample.tsv;
    name = "ud-gsd-reading-sample.tsv";
  };
in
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
}
