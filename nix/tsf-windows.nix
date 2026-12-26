# The text service DLL (crates/tsf, a TSF text input processor) for Windows
# x86_64 with the M001 toolchain (nix/windows-toolchain.nix: clang-cl, MSVC
# ABI, static CRT). docs/windows-plan.md, M003.
#
# The output is the install layout: bin/fluentim-tsf-<version>.dll (the
# version is in the filename so that a new build can be registered while an
# application still has the old one loaded), bin/fluentim-setup.exe (what the
# installer runs to register the profile and enable it for the user; both
# carry a VERSIONINFO resource and the logo's icon, nix/icon-windows.nix) and bin/mitsume-v1-nano/ (the four
# bundle files, found next to the DLL). The DLL checks the bundle's file sizes,
# recorded here at build time, before the engine reads it.
{
  pkgs,
  mitsume,
  windowsToolchain,
  icon,
}:

let
  inherit (pkgs) lib rustPlatform;
  # The workspace version: the DLL's file name and VERSIONINFO.
  version = (builtins.fromTOML (builtins.readFile ../Cargo.toml)).workspace.package.version;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
    ];
  };

  cargoDeps = rustPlatform.importCargoLock {
    lockFile = ../Cargo.lock;
    outputHashes = mitsume.cargoOutputHashes;
  };
  bundleFiles = [
    "config.json"
    "vocab.json"
    "lexicon.dict"
    "model.safetensors"
  ];
in
pkgs.stdenv.mkDerivation {
  pname = "fluentim-tsf-windows";
  inherit version src cargoDeps;

  nativeBuildInputs = [
    pkgs.cmake
    pkgs.ninja
    windowsToolchain.rust
    rustPlatform.cargoSetupHook
  ];
  dontUseCmakeConfigure = true;
  dontUseNinjaBuild = true;
  dontUseNinjaInstall = true;
  dontUseNinjaCheck = true;

  env = windowsToolchain.cargoEnv // {
    CARGO_TARGET_DIR = "target";
    CARGO_NET_OFFLINE = "true";
    # crates/tsf/build.rs compiles the VERSIONINFO resources with it.
    FLUENTIM_RC = "${windowsToolchain.tools}/bin/llvm-rc";
    # ...and their icon (the logo).
    FLUENTIM_ICON = "${icon}/fluentim.ico";
  };

  postPatch = windowsToolchain.patchMitsumeGgml;

  buildPhase = ''
    runHook preBuild
    ${mitsume.ggmlBuild.linkGgml}
    FLUENTIM_BUNDLE_SIZES="$(for f in ${lib.concatStringsSep " " bundleFiles}; do
      printf '%s=%s,' "$f" "$(stat -L -c %s ${mitsume.bundle}/$f)"
    done)english.dat=$(stat -L -c %s ${mitsume.englishDat}/english.dat)"
    export FLUENTIM_BUNDLE_SIZES
    echo "bundle sizes: $FLUENTIM_BUNDLE_SIZES"
    cargo build --release --locked --offline -p fluentim-tsf
    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall
    install -Dm644 target/x86_64-pc-windows-msvc/release/fluentim_tsf.dll \
      "$out/bin/fluentim-tsf-${version}.dll"
    install -Dm755 target/x86_64-pc-windows-msvc/release/fluentim-setup.exe "$out/bin/fluentim-setup.exe"
    for f in ${lib.concatStringsSep " " bundleFiles}; do
      install -Dm644 ${mitsume.bundle}/$f "$out/bin/mitsume-v1-nano/$f"
    done
    # The bundle's own english.dat (unmodified), for the English finder.
    install -Dm644 ${mitsume.englishDat}/english.dat "$out/bin/mitsume-v1-nano/english.dat"
    runHook postInstall
  '';

  dontFixup = true;

  disallowedReferences = [
    windowsToolchain.sdk
    windowsToolchain.rust
    windowsToolchain.tools
  ];

  meta = {
    description = "fluentim's Windows text service (TSF) DLL";
    license = lib.licenses.mit;
    platforms = [ "x86_64-linux" ];
  };
}
