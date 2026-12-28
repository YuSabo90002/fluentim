# The settings app (settings/, GPUI) for Windows x86_64, with the toolchain of
# the text service (nix/windows-toolchain.nix). docs/settings-ui-plan.md.
{
  pkgs,
  rustPlatform,
  windowsToolchain,
}:

let
  inherit (pkgs) lib;
in
pkgs.stdenv.mkDerivation {
  pname = "fluentim-settings-windows";
  version = (lib.importTOML ../Cargo.toml).workspace.package.version;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
      ../settings
    ];
  };
  cargoRoot = "settings";
  cargoDeps = rustPlatform.importCargoLock { lockFile = ../settings/Cargo.lock; };

  nativeBuildInputs = [
    windowsToolchain.rust
    windowsToolchain.tools
    rustPlatform.cargoSetupHook
    pkgs.vkd3d
  ];

  env = windowsToolchain.cargoEnv // {
    CARGO_TARGET_DIR = "target";
    CARGO_NET_OFFLINE = "true";
  };

  # GPUI compiles its shaders with fxc.exe, which runs only on Windows, or
  # takes them compiled. The names, entry points and profiles are those of the
  # build.rs of gpui_renderer_d3d11.
  buildPhase = ''
    runHook preBuild
    hlsl="$(echo "$NIX_BUILD_TOP"/cargo-vendor-dir/gpui_renderer_d3d11-*/src/shaders.hlsl)"
    export GPUI_SHADERS_DIR="$NIX_BUILD_TOP/shaders"
    mkdir "$GPUI_SHADERS_DIR"
    for module in quad opaque_quad shadow path_tile underline monochrome_sprite subpixel_sprite polychrome_sprite; do
      for stage in vertex:vs fragment:ps; do
        vkd3d-compiler -x hlsl -b dxbc-tpf -p "''${stage#*:}_4_1" -e "''${module}_''${stage%:*}" \
          -o "$GPUI_SHADERS_DIR/''${module}_''${stage#*:}.cso" "$hlsl"
      done
    done
    (cd settings && cargo build --release --locked --offline)
    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall
    install -Dm755 settings/target/x86_64-pc-windows-msvc/release/fluentim-settings.exe "$out/bin/fluentim-settings.exe"
    runHook postInstall
  '';

  dontFixup = true;

  disallowedReferences = [
    windowsToolchain.sdk
    windowsToolchain.rust
    windowsToolchain.tools
  ];

  meta = {
    description = "The settings app of fluentim for Windows";
    license = lib.licenses.mit;
    platforms = [ "x86_64-linux" ];
  };
}
