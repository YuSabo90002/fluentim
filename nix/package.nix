{
  lib,
  stdenv,
  rustPlatform,
  cargo,
  rustc,
  cmake,
  pkg-config,
  fcitx5,
  fetchFromGitHub,
  fetchgit,
  fetchurl,
  runCommand,
  unzip,
  writeText,
  removeReferencesTo,
  patchelf,
}:

let
  # The pinned Mitsume engine with its ggml (charter correction 2026-12-16,
  # INTENT C1 "そのまま組み込む"): mitsume-ggml is built by the addon's cargo
  # build and linked statically into fluentim.so (ggml, ggml-base, ggml-cpu
  # and the bridge), and the mitsume-v1-nano bundle with english.dat is
  # installed under share/fluentim/mitsume-v1-nano. No other inference
  # library is built in (scripts/check-inference-libs.sh).
  mitsume = import ./mitsume.nix { inherit lib fetchgit fetchurl runCommand rustPlatform cmake; };
  # Written by fluentim: what the installed bundle is and under which licence.
  mitsumeModelNotice = writeText "mitsume-v1-nano.txt" ''
    mitsume-v1-nano (https://huggingface.co/${mitsume.modelRepo}), revision ${mitsume.modelRev}.

    Licensed under the Apache License, Version 2.0 (Apache-2.0).
    http://www.apache.org/licenses/LICENSE-2.0
    The full licence text is in mitsume-engine.txt beside this file.

    config.json, vocab.json, lexicon.dict and model.safetensors are installed
    unmodified in share/fluentim/mitsume-v1-nano.

    english.dat in the same directory is not part of the upstream bundle: it is
    built by fluentim from its SCOWL word list (english-words.txt) with the
    pinned mitsume-engine's mitsume-english, every word with the one fixed
    count ${toString mitsume.englishCount}. The IME does not use it: English
    words are decided by fluentim's own SCOWL classification.

    The engine that runs the bundle is mitsume-engine
    (${mitsume.engineUrl}), revision ${mitsume.engineRev}, Apache-2.0
    (mitsume-engine.txt), with its ggml (MIT, ggml.txt), its single-kanji
    table from Mozc (BSD-3-Clause, mitsume-single-kanji.txt) and its signs
    table from Unicode data (Unicode License v3, mitsume-signs.txt).
  '';
  installMitsume = lib.concatStrings (lib.mapAttrsToList (name: file: ''
    install -Dm644 ${file} "$out/share/fluentim/mitsume-v1-nano/${name}"
  '') mitsume.modelFiles);
  mozc = fetchFromGitHub {
    owner = "google";
    repo = "mozc";
    rev = "1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a";
    sparseCheckout = [ "src/data/dictionary_oss" ];
    hash = "sha256-mVCR2y4YQSpYNOk1NQxl/HVGD5vMqNx1fDG2lIOJpqg=";
  };
  sudachiVersion = "20261015";
  sudachiLexicons = lib.mapAttrsToList (name: hash: fetchurl {
    inherit hash;
    url = "https://sudachi.s3.ap-northeast-1.amazonaws.com/sudachidict-raw/v1/${sudachiVersion}/${name}.zip";
  }) {
    small_lex = "sha256-mBt4zcUyzgWLNMds2azTyabHccwM5SjX3pJCSyEXISU=";
    core_lex = "sha256-6awGIi8M5AGg/vmxKeYek9WeP/OVobA39JiWLuW4rYs=";
    notcore_lex = "sha256-FgctdavmoEiUeqy87P4atlogCWWp8d23zqs2Y0j6IfI=";
  };

  # zenz v3.1 models (Hugging Face format), each pinned to a revision and its
  # SHA-256 values. xsmall is the default; small can
  # be selected at run time.
  zenzModel = { size, rev, hashes }: let
    repo = "Miwa-Keita/zenz-v3.1-${size}";
  in {
    dir = "zenz-v3.1-${size}";
    files = lib.mapAttrs (name: sha256: fetchurl {
      inherit name sha256;
      url = "https://huggingface.co/${repo}/resolve/${rev}/${name}";
    }) hashes;
    license = writeText "zenz-${size}.txt" ''
      zenz-v3.1-${size} (https://huggingface.co/${repo}), revision ${rev}.

      zenz by Miwa Keita is licensed under the Creative Commons
      Attribution-ShareAlike 4.0 International License (CC BY-SA 4.0).
      https://creativecommons.org/licenses/by-sa/4.0/

      The model files are installed unmodified.
    '';
  };
  zenzXsmall = zenzModel {
    size = "xsmall";
    rev = "a728931c8b4867a53ca33d1ff3fe7360b0f15cd5";
    hashes = {
      "config.json" = "f793a49ae5da26a64d24c832e63fa0418181e91e4e3df8f5586a0156a70b93dc";
      "vocab.json" = "67fd752abb091e649a9bb08bcb2b52b27cd6e3893ff5ee6e391e5555c0a90e0f";
      "merges.txt" = "dde8cf4cc72f4d6eb7461a1c7dde6847916f0ad405395238aaf67501e2803ca7";
      "model.safetensors" = "83d614498cd4cffead7c030539e37e802559db25843e8caf7a551e8549653210";
    };
  };
  zenzSmall = zenzModel {
    size = "small";
    rev = "344612e331bf3ba752a9bfef6633c93c6b933ebb";
    hashes = {
      "config.json" = "1d8a326f5f6d20036467e37391239bf32d23e8a52c651242c6518bc5b85b17cd";
      "vocab.json" = "67fd752abb091e649a9bb08bcb2b52b27cd6e3893ff5ee6e391e5555c0a90e0f";
      "merges.txt" = "dde8cf4cc72f4d6eb7461a1c7dde6847916f0ad405395238aaf67501e2803ca7";
      "model.safetensors" = "e167291de8e276ec30c5753a58fa5de39222a3829ff3ff433d347499f17b5e8f";
    };
  };
  installZenz = m: lib.concatStrings (lib.mapAttrsToList (name: file: ''
    install -Dm644 ${file} "$out/share/fluentim/${m.dir}/${name}"
  '') m.files);
in
stdenv.mkDerivation (finalAttrs: {
  pname = "fluentim";
  version = "0.1.0";

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
      ../assets/licenses
      ../LICENSE
    ];
  };

  cargoDeps = rustPlatform.importCargoLock {
    lockFile = ../Cargo.lock;
    outputHashes = mitsume.cargoOutputHashes;
  };

  nativeBuildInputs = mitsume.ggmlBuild.nativeBuildInputs ++ [
    pkg-config
    cargo
    rustc
    rustPlatform.cargoSetupHook
    unzip
    removeReferencesTo
    patchelf
  ];
  buildInputs = [ fcitx5 ];

  cmakeDir = "../crates/fcitx5";
  cmakeFlags = [
    (lib.cmakeFeature "FLUENTIM_DATADIR" "${placeholder "out"}/share/fluentim")
  ];

  # One cargo target directory for the addon (built by CMake) and the tools;
  # the pinned ggml where mitsume-ggml's CMake file looks for it.
  preConfigure = ''
    export CARGO_TARGET_DIR="$NIX_BUILD_TOP/cargo-target"
  '' + mitsume.ggmlBuild.linkGgml;

  # The AVX2-level ggml kernels, independent of the build host (the addon
  # needs a CPU with AVX2, FMA and F16C).
  env.NIX_CFLAGS_COMPILE = mitsume.ggmlBuild.cflags;

  postBuild = ''
    (cd .. && cargo build --release --locked --offline --bin sweet-dictc)
    sudachi_dir="$NIX_BUILD_TOP/sudachidict"
    mkdir -p "$sudachi_dir"
    for zip in ${lib.escapeShellArgs (map builtins.toString sudachiLexicons)}; do
      unzip -q "$zip" -d "$sudachi_dir"
    done
    "$CARGO_TARGET_DIR/release/sweet-dictc" ${mozc}/src/data/dictionary_oss system.dict "$sudachi_dir"
  '';

  postInstall = ''
    install -Dm644 system.dict "$out/share/fluentim/system.dict"
    ${installZenz zenzXsmall}
    ${installZenz zenzSmall}
    install -Dm644 ../LICENSE "$out/share/fluentim/licenses/sweet-ime.txt"
    install -Dm644 ../assets/licenses/english-words.txt "$out/share/fluentim/licenses/english-words.txt"
    install -Dm644 ../assets/licenses/sudachidict.txt "$out/share/fluentim/licenses/sudachidict.txt"
    install -Dm644 ${mozc}/src/data/dictionary_oss/README.txt "$out/share/fluentim/licenses/dictionary-oss.txt"
    install -Dm644 ${zenzXsmall.license} "$out/share/fluentim/licenses/zenz.txt"
    install -Dm644 ${zenzSmall.license} "$out/share/fluentim/licenses/zenz-small.txt"
    ${installMitsume}
    install -Dm644 ${mitsume.englishDat}/english.dat "$out/share/fluentim/mitsume-v1-nano/english.dat"
    install -Dm644 ${mitsume.engineSrc}/LICENSE "$out/share/fluentim/licenses/mitsume-engine.txt"
    install -Dm644 ${mitsumeModelNotice} "$out/share/fluentim/licenses/mitsume-v1-nano.txt"
    install -Dm644 ${mitsume.engineSrc}/crates/mitsume-core/data/single_kanji.LICENSE "$out/share/fluentim/licenses/mitsume-single-kanji.txt"
    install -Dm644 ${mitsume.engineSrc}/crates/mitsume-core/data/signs.LICENSE "$out/share/fluentim/licenses/mitsume-signs.txt"
    install -Dm644 ${mitsume.ggmlSrc}/LICENSE "$out/share/fluentim/licenses/ggml.txt"
  '';

  # The addon is only ever loaded into a running fcitx5, which has already
  # loaded libFcitx5Core and libFcitx5Utils, so the module does not need its
  # own RUNPATH entry for fcitx5. Dropping that reference keeps fcitx5's
  # closure (systemd and the network tools it pulls in) out of fluentim's
  # runtime closure.
  postFixup = ''
    so="$out/lib/fcitx5/fluentim.so"
    rpath="$(patchelf --print-rpath "$so" | tr ':' '\n' | grep -vF '${fcitx5}' | paste -sd: -)"
    patchelf --set-rpath "$rpath" "$so"
    remove-references-to -t ${fcitx5} "$so"
  '';

  meta = {
    description = "fluentim: an implicit-commit Japanese input method (fcitx5 addon), derived from Sweet IME";
    license = lib.licenses.mit;
    platforms = lib.platforms.linux;
  };
})
