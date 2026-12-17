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
  # Mozc's dictionary_oss notice (its README.txt with the IPAdic and Okinawa
  # dictionary licences). Only the notice is taken from this checkout: the
  # Mozc words the package carries are those in mitsume-v1-nano's
  # lexicon.dict, built upstream; fluentim builds no dictionary.
  mozcRev = "1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a";
  mozc = fetchFromGitHub {
    owner = "google";
    repo = "mozc";
    rev = mozcRev;
    sparseCheckout = [ "src/data/dictionary_oss" ];
    hash = "sha256-mVCR2y4YQSpYNOk1NQxl/HVGD5vMqNx1fDG2lIOJpqg=";
  };
  # Written by fluentim, followed by Mozc's README.txt unchanged.
  mozcNoticeHead = writeText "dictionary-oss-head.txt" ''
    Mozc dictionary (dictionary_oss, https://github.com/google/mozc)

    fluentim ships Mitsume's lexicon (share/fluentim/mitsume-v1-nano/lexicon.dict,
    see mitsume-v1-nano.txt), which the authors of mitsume-v1-nano built from
    Mozc's open source dictionary (dictionary_oss) and SudachiDict
    (sudachidict.txt). fluentim installs that lexicon unmodified and builds no
    dictionary of its own. The notice of Mozc's dictionary_oss follows
    unchanged (src/data/dictionary_oss/README.txt of Mozc, revision
    ${mozcRev}).

    -------------------------------------------------------------------------------

  '';
  mozcNotice = runCommand "dictionary-oss.txt" { } ''
    cat ${mozcNoticeHead} ${mozc}/src/data/dictionary_oss/README.txt > "$out"
  '';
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
    removeReferencesTo
    patchelf
  ];
  buildInputs = [ fcitx5 ];

  cmakeDir = "../crates/fcitx5";
  cmakeFlags = [
    (lib.cmakeFeature "FLUENTIM_DATADIR" "${placeholder "out"}/share/fluentim")
  ];

  # One cargo target directory for the addon (built by CMake); the pinned ggml where mitsume-ggml's CMake file looks for it.
  preConfigure = ''
    export CARGO_TARGET_DIR="$NIX_BUILD_TOP/cargo-target"
  '' + mitsume.ggmlBuild.linkGgml;

  # The AVX2-level ggml kernels, independent of the build host (the addon
  # needs a CPU with AVX2, FMA and F16C).
  env.NIX_CFLAGS_COMPILE = mitsume.ggmlBuild.cflags;

  postInstall = ''
    install -Dm644 ../LICENSE "$out/share/fluentim/licenses/sweet-ime.txt"
    install -Dm644 ../assets/licenses/english-words.txt "$out/share/fluentim/licenses/english-words.txt"
    install -Dm644 ../assets/licenses/sudachidict.txt "$out/share/fluentim/licenses/sudachidict.txt"
    install -Dm644 ${mozcNotice} "$out/share/fluentim/licenses/dictionary-oss.txt"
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
