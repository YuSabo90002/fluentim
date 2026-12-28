# The licence notices of the crates built into the settings app (settings/),
# for Linux and Windows, in one text file: crates with the same text share it.
{
  lib,
  stdenvNoCC,
  rustPlatform,
  cargo,
  python3,
}:

stdenvNoCC.mkDerivation {
  name = "fluentim-settings-licenses.txt";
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
    rustPlatform.cargoSetupHook
    cargo
    python3
  ];
  buildPhase = ''
    cd settings
    for target in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do
      cargo tree --locked --offline -e normal --target "$target" --prefix none -f '{p}' | cut -d' ' -f1,2
    done | sort -u > built.txt
    cargo metadata --locked --offline --format-version 1 > metadata.json
    python3 -I ${./settings-licenses.py} built.txt metadata.json > licenses.txt
  '';
  installPhase = "cp licenses.txt $out";
}
