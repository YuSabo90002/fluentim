# The Rust toolchain of every output and of the devShell: the official release
# below, from fenix (the flake input). The version is set here and nowhere
# else. To change it, set `version` and the `sha256` of the manifest:
#   nix store prefetch-file https://static.rust-lang.org/dist/channel-rust-<version>.toml
#
# - build: rustc, cargo and the Linux standard library. No rust-src here: with
#   it in the sysroot, rustc writes the store paths of the standard library's
#   sources into the binaries;
# - windows: build with the x86_64-pc-windows-msvc standard library
#   (nix/windows-toolchain.nix); windowsComponents are the packages it joins;
# - dev: build with clippy, rustfmt, rust-analyzer and rust-src (the devShell);
# - rustPlatform: nixpkgs' rustPlatform with `build`.
{
  # fenix's package set for the build system.
  fenix,
  makeRustPlatform,
}:

let
  version = "1.101.0";

  # builtins.fetchurl, not fenix's toolchainOf: that one reads the manifest
  # out of a derivation (import from derivation).
  manifest = builtins.fetchurl {
    url = "https://static.rust-lang.org/dist/channel-rust-${version}.toml";
    sha256 = "sha256-t1CsQqHaN+T3yycrJ5JtzP14MqXFAuxXBqS7nG4fRB8=";
  };

  host = fenix.fromManifestFile manifest;
  windowsStd = (fenix.targets.x86_64-pc-windows-msvc.fromManifestFile manifest).rust-std;

  buildComponents = [
    host.rustc-unwrapped
    host.cargo
    host.rust-std
  ];
  windowsComponents = buildComponents ++ [ windowsStd ];

  build = fenix.combine buildComponents;
in
{
  inherit build windowsComponents;

  windows = fenix.combine windowsComponents;

  dev = fenix.combine (
    buildComponents
    ++ [
      host.clippy-unwrapped
      host.rustfmt
      host.rust-analyzer
      host.rust-src
    ]
  );

  rustPlatform = makeRustPlatform {
    cargo = build;
    rustc = build;
  };
}
