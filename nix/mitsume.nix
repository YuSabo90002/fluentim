# Mitsume for the evaluation only (INTENT C1 "評価だけ先に許可"): the pinned
# mitsume-engine source (with its ggml submodule) and the mitsume-v1-nano
# bundle, each from a fixed-output fetch. Nothing here may reach .#fluentim's
# outputs; .#fluentim only needs `engineHash` so that importCargoLock can
# vendor the git dependency named in the shared Cargo.lock.
#
# Upstream: https://github.com/sizumita/mitsume-engine (Apache-2.0; ggml MIT),
# https://huggingface.co/sizumita/mitsume-v1-nano (Apache-2.0). english.dat is
# not fetched (no recorded source; the engine runs without it).
{
  lib,
  fetchgit,
  fetchurl,
  runCommand,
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
in
{
  inherit
    engineRev
    engineHash
    engineUrl
    modelRev
    engineSrc
    ggmlSrc
    bundle
    ;
  # importCargoLock's outputHashes for the git dependency (one per git commit).
  cargoOutputHashes = {
    "mitsume-core-0.1.0" = engineHash;
  };
}
