# fluentim-eval: the offline evaluation command. A separate package so that
# .#fluentim keeps its outputs (no bin/). The paths of the pinned evaluation
# data, .#fluentim's assets (system.dict, zenz models), the hand-checked
# reading sample, the Mitsume bundle and the installed IME Mitsume bundle
# (`--adapter ime`), the flake revision and the Mitsume pins are baked in at
# build time; the command reads them and fetches nothing.
#
# Mitsume (mitsume-engine with its ggml) is built here with the same setup as
# .#fluentim's addon (`mitsume.ggmlBuild`, nix/mitsume.nix):
# bin/fluentim-eval and bin/fluentim-mitsume-probe.
{
  lib,
  rustPlatform,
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
  nativeBuildInputs = mitsume.ggmlBuild.nativeBuildInputs;
  dontUseCmakeConfigure = true;

  # The pinned ggml where mitsume-ggml's CMake file looks for it.
  preBuild = mitsume.ggmlBuild.linkGgml;

  env = {
    FLUENTIM_EVAL_DATA_DIR = "${evalData}";
    FLUENTIM_EVAL_ASSETS_DIR = "${fluentim}/share/fluentim";
    FLUENTIM_EVAL_SAMPLE = "${sample}";
    FLUENTIM_EVAL_COMMIT = rev;
    # The M006 adapter's bundle (no english.dat), so its reports reproduce.
    FLUENTIM_EVAL_MITSUME_DIR = "${mitsume.bundle}";
    # `--adapter ime`: the installed IME bundle (with english.dat).
    FLUENTIM_EVAL_MITSUME_IME_DIR = "${fluentim}/share/fluentim/mitsume-v1-nano";
    FLUENTIM_EVAL_MITSUME_ENGINE = mitsume.engineRev;
    FLUENTIM_EVAL_MITSUME_MODEL = mitsume.modelRev;
    # The AVX2-level ggml kernels, independent of the build host
    # (nix/mitsume.nix `ggmlBuild.cflags`).
    NIX_CFLAGS_COMPILE = mitsume.ggmlBuild.cflags;
  };

  meta = {
    description = "fluentim-eval: offline evaluation of fluentim's implicit-commit judgment on pinned public corpora";
    license = lib.licenses.mit;
    platforms = [ "x86_64-linux" ];
    mainProgram = "fluentim-eval";
  };
}
