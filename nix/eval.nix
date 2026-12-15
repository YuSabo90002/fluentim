# fluentim-eval: the offline evaluation command. A separate package so that
# .#fluentim keeps its outputs (no bin/). The paths of the pinned evaluation
# data, .#fluentim's assets (system.dict, zenz models), the hand-checked
# reading sample and the Mitsume bundle, the flake revision and the Mitsume
# pins are baked in at build time; the command reads them and fetches nothing.
#
# Mitsume (mitsume-engine with its ggml) is built here and only here (INTENT
# C1): bin/fluentim-eval and bin/fluentim-mitsume-probe.
{
  lib,
  rustPlatform,
  cmake,
  evalData,
  fluentim,
  mitsume,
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

  cargoLock = {
    lockFile = ../Cargo.lock;
    outputHashes = mitsume.cargoOutputHashes;
  };
  cargoBuildFlags = [
    "-p"
    "fluentim-eval"
  ];
  # The tests need the evaluation data; they run in the devShell.
  doCheck = false;

  # mitsume-ggml's build script runs CMake itself; the CMake setup hook must
  # not configure the workspace.
  nativeBuildInputs = [ cmake ];
  dontUseCmakeConfigure = true;

  # The vendored mitsume-ggml crate is copied alone into
  # $NIX_BUILD_TOP/cargo-vendor-dir, and its CMake file adds ggml from
  # <crate>/cpp/../../../third_party/ggml: provide the pinned ggml there.
  preBuild = ''
    mkdir -p "$NIX_BUILD_TOP/third_party"
    ln -sfn ${mitsume.ggmlSrc} "$NIX_BUILD_TOP/third_party/ggml"
  '';

  env = {
    FLUENTIM_EVAL_DATA_DIR = "${evalData}";
    FLUENTIM_EVAL_ASSETS_DIR = "${fluentim}/share/fluentim";
    FLUENTIM_EVAL_SAMPLE = "${sample}";
    FLUENTIM_EVAL_COMMIT = rev;
    FLUENTIM_EVAL_MITSUME_DIR = "${mitsume.bundle}";
    FLUENTIM_EVAL_MITSUME_ENGINE = mitsume.engineRev;
    FLUENTIM_EVAL_MITSUME_MODEL = mitsume.modelRev;
    # mitsume-ggml's CMake file forces GGML_NATIVE, whose -march=native the
    # Nix compiler wrapper removes (no-native enforcement), leaving baseline
    # x86-64 kernels. Ask for the AVX2-level kernels explicitly (the level of
    # the own runtime's `avx2` path), independent of the build host.
    NIX_CFLAGS_COMPILE = "-mavx -mavx2 -mfma -mf16c";
  };

  meta = {
    description = "fluentim-eval: offline evaluation of fluentim's implicit-commit judgment on pinned public corpora";
    license = lib.licenses.mit;
    platforms = [ "x86_64-linux" ];
    mainProgram = "fluentim-eval";
  };
}
