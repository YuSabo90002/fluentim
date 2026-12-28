# The settings app (settings/, GPUI) for Linux. docs/settings-ui-plan.md.
{
  lib,
  rustPlatform,
  pkg-config,
  patchelf,
  fontconfig,
  freetype,
  libGL,
  libxcb,
  libxkbcommon,
  vulkan-loader,
  wayland,
}:

let
  # Opened at run time, not linked.
  loaded = [
    libGL
    vulkan-loader
    wayland
  ];
in
rustPlatform.buildRustPackage {
  pname = "fluentim-settings";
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
  buildAndTestSubdir = "settings";
  cargoLock.lockFile = ../settings/Cargo.lock;

  nativeBuildInputs = [
    pkg-config
    patchelf
  ];
  buildInputs = [
    fontconfig
    freetype
    libxcb
    libxkbcommon
  ]
  ++ loaded;

  stripAllList = [ "bin" ];

  # After the fixup, which drops the paths of libraries that are not linked.
  postFixup = ''
    patchelf --add-rpath ${lib.makeLibraryPath loaded} "$out/bin/fluentim-settings"
  '';

  meta = {
    description = "The settings app of fluentim";
    license = lib.licenses.mit;
    platforms = [ "x86_64-linux" ];
    mainProgram = "fluentim-settings";
  };
}
