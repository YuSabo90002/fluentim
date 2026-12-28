# The settings app (settings/, GPUI) for Windows x86_64, with the toolchain of
# the text service (nix/windows-toolchain.nix). docs/settings-ui-plan.md.
{
  pkgs,
  rustPlatform,
  windowsToolchain,
  icon,
}:

let
  inherit (pkgs) lib;
  inherit ((lib.importTOML ../Cargo.toml).workspace.package) version;
  # The icon (GPUI takes the window's from resource 1) and the VERSIONINFO, with
  # the values of crates/tsf/build.rs.
  resources = pkgs.writeText "fluentim-settings.rc" ''
    1 ICON "${icon}/fluentim.ico"
    1 VERSIONINFO
    FILEVERSION ${lib.replaceStrings [ "." ] [ "," ] version},0
    PRODUCTVERSION ${lib.replaceStrings [ "." ] [ "," ] version},0
    FILEFLAGSMASK 0x3F
    FILEFLAGS 0x0
    FILEOS 0x40004
    FILETYPE 1
    FILESUBTYPE 0x0
    BEGIN
      BLOCK "StringFileInfo"
      BEGIN
        BLOCK "040904B0"
        BEGIN
          VALUE "CompanyName", "fluentim\0"
          VALUE "FileDescription", "fluentim の設定\0"
          VALUE "FileVersion", "${version}\0"
          VALUE "InternalName", "fluentim-settings.exe\0"
          VALUE "LegalCopyright", "MIT License\0"
          VALUE "OriginalFilename", "fluentim-settings.exe\0"
          VALUE "ProductName", "fluentim\0"
          VALUE "ProductVersion", "${version}\0"
        END
      END
      BLOCK "VarFileInfo"
      BEGIN
        VALUE "Translation", 0x409, 1200
      END
    END
  '';
in
pkgs.stdenv.mkDerivation {
  pname = "fluentim-settings-windows";
  inherit version;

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
    res="$NIX_BUILD_TOP/fluentim-settings.res"
    ${windowsToolchain.tools}/bin/llvm-rc /nologo /no-preprocess /c 65001 /fo "$res" ${resources}
    (cd settings && cargo rustc --release --locked --offline -- -C link-arg="$res")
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
