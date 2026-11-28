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
  fetchurl,
  unzip,
  writeText,
  removeReferencesTo,
  patchelf,
}:

let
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

  # zenz v3.1 xsmall (Hugging Face format), pinned to a revision. The SHA-256
  # values match tacitype's scripts/fetch-assets.sh (ZENZ_XSMALL_SHA256).
  zenzRepo = "Miwa-Keita/zenz-v3.1-xsmall";
  zenzRev = "a728931c8b4867a53ca33d1ff3fe7360b0f15cd5";
  zenzFiles = lib.mapAttrs (name: sha256: fetchurl {
    inherit name sha256;
    url = "https://huggingface.co/${zenzRepo}/resolve/${zenzRev}/${name}";
  }) {
    "config.json" = "f793a49ae5da26a64d24c832e63fa0418181e91e4e3df8f5586a0156a70b93dc";
    "vocab.json" = "67fd752abb091e649a9bb08bcb2b52b27cd6e3893ff5ee6e391e5555c0a90e0f";
    "merges.txt" = "dde8cf4cc72f4d6eb7461a1c7dde6847916f0ad405395238aaf67501e2803ca7";
    "model.safetensors" = "83d614498cd4cffead7c030539e37e802559db25843e8caf7a551e8549653210";
  };
  zenzLicense = writeText "zenz.txt" ''
    zenz-v3.1-xsmall (https://huggingface.co/${zenzRepo}), revision ${zenzRev}.

    zenz by Miwa Keita is licensed under the Creative Commons
    Attribution-ShareAlike 4.0 International License (CC BY-SA 4.0).
    https://creativecommons.org/licenses/by-sa/4.0/

    The model files are installed unmodified.
  '';
in
stdenv.mkDerivation (finalAttrs: {
  pname = "sekkai";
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

  cargoDeps = rustPlatform.importCargoLock { lockFile = ../Cargo.lock; };

  nativeBuildInputs = [
    cmake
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
    (lib.cmakeFeature "SEKKAI_DATADIR" "${placeholder "out"}/share/sekkai")
  ];

  # One cargo target directory for the addon (built by CMake) and the tools.
  preConfigure = ''
    export CARGO_TARGET_DIR="$NIX_BUILD_TOP/cargo-target"
  '';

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
    install -Dm644 system.dict "$out/share/sekkai/system.dict"
    ${lib.concatStrings (lib.mapAttrsToList (name: file: ''
      install -Dm644 ${file} "$out/share/sekkai/zenz-v3.1-xsmall/${name}"
    '') zenzFiles)}
    install -Dm644 ../LICENSE "$out/share/sekkai/licenses/sweet-ime.txt"
    install -Dm644 ../assets/licenses/english-words.txt "$out/share/sekkai/licenses/english-words.txt"
    install -Dm644 ../assets/licenses/sudachidict.txt "$out/share/sekkai/licenses/sudachidict.txt"
    install -Dm644 ${mozc}/src/data/dictionary_oss/README.txt "$out/share/sekkai/licenses/dictionary-oss.txt"
    install -Dm644 ${zenzLicense} "$out/share/sekkai/licenses/zenz.txt"
  '';

  # The addon is only ever loaded into a running fcitx5, which has already
  # loaded libFcitx5Core and libFcitx5Utils, so the module does not need its
  # own RUNPATH entry for fcitx5. Dropping that reference keeps fcitx5's
  # closure (systemd and the network tools it pulls in) out of sekkai's
  # runtime closure.
  postFixup = ''
    so="$out/lib/fcitx5/sekkai.so"
    rpath="$(patchelf --print-rpath "$so" | tr ':' '\n' | grep -vF '${fcitx5}' | paste -sd: -)"
    patchelf --set-rpath "$rpath" "$so"
    remove-references-to -t ${fcitx5} "$so"
  '';

  meta = {
    description = "sekkai: an implicit-commit Japanese input method (fcitx5 addon), derived from Sweet IME";
    license = lib.licenses.mit;
    platforms = lib.platforms.linux;
  };
})
