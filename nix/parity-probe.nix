# The conversion-parity probe `fluentim-parity-probe` (crates/parity) for
# Linux and Windows x86_64, from the same pinned engine and ggml sources
# (`mitsume`, one `mitsumeFor pkgs` value in flake.nix) and the same
# Cargo.lock. Program SYNTHESIS § Conversion-parity check: both builds
# convert PROBE_READINGS at 1 ggml thread with MXCSR 0x1F80; their output is
# compared byte for byte from `== compared ==` on.
#
# - linux: built like nix/eval.nix (`mitsume.ggmlBuild`, AVX2/FMA/F16C
#   kernels);
# - windows: clang-cl / MSVC ABI with static CRT (nix/windows-toolchain.nix);
#   the output holds only bin/fluentim-parity-probe.exe and the licence texts
#   of mitsume-engine and ggml under share/licenses/
#   (scripts/check-windows-output.sh). `windowsToolchainFor flags` gives the
#   toolchain with `flags` added to every C/C++ compile (none for the real
#   output); `passthru.withCompileFlags` builds the same derivation with
#   such flags and `passthru.marchNativeInjected` is it with `-march=native`,
#   which the CPU-floor guard must reject (INTENT E2,
#   scripts/tests/windows-floor-guard-test.sh).
{
  pkgs,
  mitsume,
  windowsToolchainFor,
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

  installLicences = ''
    install -Dm644 ${mitsume.engineSrc}/LICENSE "$out/share/licenses/mitsume-engine.txt"
    install -Dm644 ${mitsume.ggmlSrc}/LICENSE "$out/share/licenses/ggml.txt"
  '';

  meta = {
    description = "fluentim-parity-probe: Mitsume conversion-parity probe";
    license = lib.licenses.mit;
    mainProgram = "fluentim-parity-probe";
  };

  linux = rustPlatform.buildRustPackage {
    pname = "fluentim-parity-probe";
    version = "0.1.0";
    inherit src;
    cargoLock = {
      lockFile = ../Cargo.lock;
      outputHashes = mitsume.cargoOutputHashes;
    };
    cargoBuildFlags = [
      "-p"
      "fluentim-parity"
    ];
    # The test needs the bundle; it runs in the devShell.
    doCheck = false;
    # mitsume-ggml's build script runs CMake itself.
    nativeBuildInputs = mitsume.ggmlBuild.nativeBuildInputs;
    dontUseCmakeConfigure = true;
    preBuild = mitsume.ggmlBuild.linkGgml;
    env.NIX_CFLAGS_COMPILE = mitsume.ggmlBuild.cflags;
    postInstall = installLicences;
    meta = meta // {
      platforms = [ "x86_64-linux" ];
    };
  };

  windowsWith = extraCompileFlags: let
    windowsToolchain = windowsToolchainFor extraCompileFlags;
  in pkgs.stdenv.mkDerivation {
    pname = "fluentim-parity-probe-windows";
    version = "0.1.0";
    inherit src cargoDeps;

    nativeBuildInputs = [
      pkgs.cmake
      pkgs.ninja
      windowsToolchain.rust
      rustPlatform.cargoSetupHook
    ];
    # cmake and ninja are for mitsume-ggml's build script, not for this
    # derivation's own configure.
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
      cargo build --release --locked --offline -p fluentim-parity --bin fluentim-parity-probe
      runHook postBuild
    '';

    installPhase = ''
      runHook preInstall
      install -Dm755 target/${windowsToolchain.target}/release/fluentim-parity-probe.exe \
        "$out/bin/fluentim-parity-probe.exe"
      ${installLicences}
      runHook postInstall
    '';

    # A PE file: nothing to patch or strip with the Linux tools.
    dontFixup = true;

    # The output must not keep the SDK (INTENT N3) or the toolchain alive.
    disallowedReferences = [
      windowsToolchain.sdk
      windowsToolchain.rust
      windowsToolchain.tools
    ];

    passthru = {
      inherit windowsToolchain;
      withCompileFlags = flags: windowsWith (extraCompileFlags ++ flags);
      marchNativeInjected = windowsWith (extraCompileFlags ++ [ "-march=native" ]);
    };

    meta = meta // {
      platforms = [ "x86_64-linux" ];
    };
  };

  windows = windowsWith [ ];
in
{
  inherit linux windows;
}
