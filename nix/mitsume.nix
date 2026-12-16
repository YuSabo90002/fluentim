# Mitsume for the IME and the evaluation: the pinned mitsume-engine source
# (with its ggml submodule) and the mitsume-v1-nano bundle, each from a
# fixed-output fetch, and the build setup of mitsume-ggml's ggml shared by
# .#fluentim (nix/package.nix) and .#eval (nix/eval.nix). By the charter
# correction of 2026-12-16 (INTENT C1 "そのまま組み込む") the pinned engine with
# its ggml is built into the fcitx5 addon and the bundle is installed with it;
# every other inference library stays out (scripts/check-inference-libs.sh).
#
# Upstream: https://github.com/sizumita/mitsume-engine (Apache-2.0; ggml MIT),
# https://huggingface.co/sizumita/mitsume-v1-nano (Apache-2.0). english.dat is
# not fetched: `englishDat` builds it from fluentim's SCOWL list with the
# pinned engine's `mitsume-english` (INTENT E7, C9; not used by the IME).
{
  lib,
  fetchgit,
  fetchurl,
  runCommand,
  # Only `englishTool`/`englishDat` need it; callers that do not use them may
  # omit it (lazy).
  rustPlatform ? null,
  # Only `ggmlBuild.nativeBuildInputs` needs it (lazy, like rustPlatform).
  cmake ? null,
}:

let
  # mitsume-engine `main` at 2026-12-14; its third_party/ggml submodule is
  # ggml-org/ggml 4b326040f9303c302abf1ab9703261be2286b167 (recorded by this
  # commit). The same hash is the importCargoLock output hash of the git
  # dependency (fetchgit with submodules, the same tree).
  engineRev = "2eb502377e1b4fcb04fdd3fa20f801dca2b86772";
  engineHash = "sha256-J583I5ILcNW1xN3nMGOXXx8NddazJam09f8FnLY78UM=";
  engineUrl = "https://github.com/sizumita/mitsume-engine";

  modelRepo = "sizumita/mitsume-v1-nano";
  modelRev = "439969321d08f1a198bb0ce77cb933d98b35bd3f";
  # SHA-256 of each file at modelRev (the two large files match their LFS oids).
  modelHashes = {
    "config.json" = "4eb058ebef9c0089b3802c73b163e7cd06eeaf9b7590e7e19475766f7349f2ca";
    "vocab.json" = "14cc2904402d95ee037070133d0964663d34145d189dbc9997950d4d8c577bb7";
    "lexicon.dict" = "d4bc2913c05dc6ef3133aea5f803853003175331b14c408ed58cc01d8feec583";
    "model.safetensors" = "1033a6026f485999dbfff62eac9aed7956bcdbcb2ab6f8a6eace09eb7d6f9a79";
  };

  engineSrc = fetchgit {
    url = engineUrl;
    rev = engineRev;
    hash = engineHash;
    fetchSubmodules = true;
  };

  modelFiles = lib.mapAttrs (
    name: sha256:
    fetchurl {
      inherit name sha256;
      url = "https://huggingface.co/${modelRepo}/resolve/${modelRev}/${name}";
    }
  ) modelHashes;

  # The bundle directory GgmlRuntime::open reads: exactly the four files,
  # unmodified (links to the fixed-output fetches).
  bundle = runCommand "mitsume-v1-nano-${builtins.substring 0 7 modelRev}" { } ''
    mkdir -p "$out"
    ${lib.concatStrings (
      lib.mapAttrsToList (name: file: ''
        ln -s ${file} "$out/${name}"
      '') modelFiles
    )}
  '';

  # The ggml tree mitsume-ggml's CMake file expects at
  # <crate>/cpp/../../../third_party/ggml, i.e. next to the vendor directory.
  ggmlSrc = "${engineSrc}/third_party/ggml";

  # How a derivation builds mitsume-ggml (its build.rs runs CMake on the
  # pinned ggml and links ggml, ggml-base, ggml-cpu and the bridge
  # statically; OpenMP, CUDA, Vulkan and Metal stay off):
  # - nativeBuildInputs: CMake for the build script;
  # - linkGgml: run before cargo builds; the vendored mitsume-ggml crate is
  #   copied alone into $NIX_BUILD_TOP/cargo-vendor-dir and its CMake file adds
  #   ggml from <crate>/cpp/../../../third_party/ggml, so the pinned ggml is
  #   linked there;
  # - cflags: NIX_CFLAGS_COMPILE. mitsume-ggml's CMake file forces
  #   GGML_NATIVE, whose -march=native the Nix compiler wrapper removes
  #   (no-native enforcement), leaving baseline x86-64 kernels. This asks for
  #   the AVX2-level kernels explicitly (the level of the own runtime's `avx2`
  #   path), independent of the build host; the result needs a CPU with AVX2,
  #   FMA and F16C.
  ggmlBuild = {
    nativeBuildInputs = [ cmake ];
    linkGgml = ''
      mkdir -p "$NIX_BUILD_TOP/third_party"
      ln -sfn ${ggmlSrc} "$NIX_BUILD_TOP/third_party/ggml"
    '';
    cflags = "-mavx -mavx2 -mfma -mf16c";
  };

  # The one fixed uniform count every SCOWL word gets in english.dat (C9: no
  # evaluation-based selection). It is >= mitsume-core's MIN_COUNT 5, so no
  # word is dropped. Its value has no effect on the IME: the IME never reads
  # english.dat (English is decided by fluentim's SCOWL classification, E5).
  englishCount = 50;

  # `mitsume-english` alone, from the pinned source with its own Cargo.lock
  # (all registry crates, vendored by fixed-output fetches; pure Rust, no
  # ggml or CMake needed).
  englishTool = rustPlatform.buildRustPackage {
    pname = "mitsume-english";
    version = "0.1.0-${builtins.substring 0 7 engineRev}";
    src = engineSrc;
    cargoLock.lockFile = "${engineSrc}/Cargo.lock";
    cargoBuildFlags = [
      "-p"
      "mitsume-tools"
      "--bin"
      "mitsume-english"
    ];
    doCheck = false;
    meta.license = lib.licenses.asl20;
  };

  # fluentim's SCOWL list (crates/input/src/english_words.txt).
  englishWords = builtins.path {
    path = ../crates/input/src/english_words.txt;
    name = "english_words.txt";
  };

  # english.dat: every non-empty, non-`#` line of the SCOWL list as
  # word<TAB>englishCount, in file order, built against the bundle's pinned
  # lexicon.dict. The output holds exactly english.dat.
  englishDat =
    runCommand "mitsume-english-dat-${builtins.substring 0 7 engineRev}"
      { nativeBuildInputs = [ englishTool ]; }
      ''
        grep -v -e '^#' -e '^$' ${englishWords} | sed 's/$/\t${toString englishCount}/' > words.tsv
        mkdir -p "$out"
        mitsume-english --dictionary ${modelFiles."lexicon.dict"} --words words.tsv --out "$out/english.dat"
      '';
in
{
  inherit
    engineRev
    engineHash
    engineUrl
    modelRepo
    modelRev
    modelHashes
    modelFiles
    engineSrc
    ggmlSrc
    ggmlBuild
    bundle
    englishCount
    englishTool
    englishDat
    ;
  # importCargoLock's outputHashes for the git dependency (one per git commit).
  cargoOutputHashes = {
    "mitsume-core-0.1.0" = engineHash;
  };
}
