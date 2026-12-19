# The frontend-neutral crates (fluentim-rule, -input, -mitsume, -core, -log,
# -paths) built for Windows x86_64 with the M001 toolchain
# (nix/windows-toolchain.nix: clang-cl, MSVC ABI, static CRT), plus the test
# executables of fluentim-core, fluentim-log and fluentim-paths, to be run on
# the Windows VM (scripts/vm/core-tests.sh). docs/windows-plan.md, M002.
#
# The output holds only bin/<test name>.exe; the libraries are built (and
# fail the derivation if they do not compile) but not installed.
{
  pkgs,
  mitsume,
  windowsToolchain,
}:

let
  inherit (pkgs) lib rustPlatform;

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

  # The crates built here; the tests of the last three run on the VM.
  libraries = [
    "fluentim-rule"
    "fluentim-input"
    "fluentim-mitsume"
  ];
  tested = [
    "fluentim-core"
    "fluentim-log"
    "fluentim-paths"
  ];
  packageFlags = names: lib.concatMapStringsSep " " (n: "-p ${n}") names;
in
pkgs.stdenv.mkDerivation {
  pname = "fluentim-core-windows";
  version = "0.1.0";
  inherit src cargoDeps;

  nativeBuildInputs = [
    pkgs.cmake
    pkgs.ninja
    pkgs.jq
    windowsToolchain.rust
    rustPlatform.cargoSetupHook
  ];
  # cmake and ninja are for mitsume-ggml's build script.
  dontUseCmakeConfigure = true;
  dontUseNinjaBuild = true;
  dontUseNinjaInstall = true;
  dontUseNinjaCheck = true;

  env = windowsToolchain.cargoEnv // {
    CARGO_TARGET_DIR = "target";
    CARGO_NET_OFFLINE = "true";
  };

  postPatch = windowsToolchain.patchMitsumeGgml;

  buildPhase = ''
    runHook preBuild
    ${mitsume.ggmlBuild.linkGgml}
    cargo build --release --locked --offline ${packageFlags (libraries ++ tested)}
    cargo test --release --locked --offline --no-run --message-format=json \
      ${packageFlags tested} > tests.json
    runHook postBuild
  '';

  # One executable per test target: <package>-<target>.exe.
  installPhase = ''
    runHook preInstall
    mkdir -p "$out/bin"
    jq -r 'select(.reason == "compiler-artifact" and .profile.test and .executable != null)
           | [.package_id, .target.name, .executable] | @tsv' tests.json |
      while IFS=$'\t' read -r id name exe; do
        pkg="$(printf '%s' "$id" | sed -E 's|.*#||; s|@.*||')"
        install -Dm755 "$exe" "$out/bin/$pkg-$name.exe"
      done
    ls "$out/bin"
    runHook postInstall
  '';

  dontFixup = true;

  disallowedReferences = [
    windowsToolchain.sdk
    windowsToolchain.rust
    windowsToolchain.tools
  ];

  meta = {
    description = "fluentim's frontend-neutral crates for Windows and their test executables";
    license = lib.licenses.mit;
    platforms = [ "x86_64-linux" ];
  };
}
