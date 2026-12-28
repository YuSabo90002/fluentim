{
  description = "fluentim: implicit-commit Japanese input method (fcitx5 addon on Linux)";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/0dc498bfe49baeb18b0f9891e800b53bb2603193";

  outputs =
    { self, nixpkgs }:
    let
      # x86_64-linux only (charter correction 2026-12-12: the aarch64 target
      # and its qemu evaluation are gone).
      systems = [ "x86_64-linux" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      # The pinned Mitsume engine (with its ggml) and mitsume-v1-nano bundle,
      # built into and installed with .#fluentim (charter correction
      # 2026-12-16) and used by .#eval.
      mitsumeFor = pkgs: import ./nix/mitsume.nix {
          inherit (pkgs)
            lib
            fetchgit
            fetchurl
            runCommand
            rustPlatform
            cmake
            ;
        };
    in
    {
      packages = forAllSystems (
        pkgs:
        let
          rev = self.rev or self.dirtyRev or "unknown";
          mitsume = mitsumeFor pkgs;
          windowsToolchainFor =
            extraCompileFlags:
            import ./nix/windows-toolchain.nix { inherit nixpkgs pkgs extraCompileFlags; };
          parity = import ./nix/parity-probe.nix {
            inherit pkgs mitsume windowsToolchainFor;
          };
        in
        rec {
          fluentim = pkgs.callPackage ./nix/package.nix { };
          default = fluentim;
          # deb and rpm packages built inside the distribution's disk image
          # (docs/linux-packages-plan.md).
          # Run: nix build .#deb-ubuntu2404
          inherit (import ./nix/linux-packages.nix { inherit pkgs fluentim mitsume; }) deb-ubuntu2404 deb-ubuntu2404-check rpm-fedora43 rpm-fedora43-check;
          eval-data = pkgs.callPackage ./nix/eval-data.nix { };
          # The Mitsume bundle: config.json, vocab.json, lexicon.dict and
          # model.safetensors at the pinned revision (FLUENTIM_TEST_MITSUME;
          # .#fluentim installs the same four files with english.dat under
          # share/fluentim/mitsume-v1-nano, FLUENTIM_TEST_MITSUME_IME).
          mitsume-v1-nano = mitsume.bundle;
          # The bundle's english.dat at the pinned revision (fixed-output
          # fetch); the IME's English finder reads it.
          mitsume-english-dat = mitsume.englishDat;
          eval = pkgs.callPackage ./nix/eval.nix {
            evalData = eval-data;
            inherit fluentim rev mitsume;
          };
          # The conversion-parity probe (crates/parity) for Linux and for
          # Windows x86_64 (clang-cl, MSVC ABI, static CRT; the Microsoft
          # licence is accepted only inside nix/windows-toolchain.nix), from
          # the same `mitsume` engine and ggml sources.
          # Run: nix build .#parity-probe-windows
          #      bash scripts/check-windows-output.sh result
          parity-probe = parity.linux;
          parity-probe-windows = parity.windows;
          # The frontend-neutral crates for Windows x86_64 (same toolchain)
          # and the test executables of fluentim-core, -log and -paths.
          # Run: nix build .#core-windows
          #      bash scripts/vm/core-tests.sh result
          core-windows = import ./nix/core-windows.nix {
            inherit pkgs mitsume;
            windowsToolchain = windowsToolchainFor [ ];
          };
          # The text service DLL (TSF) for Windows x86_64 (same toolchain).
          # Run: nix build .#tsf-windows
          tsf-windows = import ./nix/tsf-windows.nix {
            inherit pkgs mitsume;
            windowsToolchain = windowsToolchainFor [ ];
            icon = icon-windows;
          };
          # The Windows icon (fluentim.ico) made from docs/logo.
          # Run: nix build .#icon-windows
          icon-windows = import ./nix/icon-windows.nix { inherit pkgs; };
          # The files of the Windows installer, as installed. setup.exe is made
          # from them by Inno Setup on Windows (.github/workflows/release.yml).
          # Run: nix build .#windows-payload
          windows-payload = import ./nix/windows-payload.nix {
            inherit pkgs fluentim;
            tsf = tsf-windows;
            icon = icon-windows;
          };
        }
      );

      apps = forAllSystems (
        pkgs:
        let
          system = pkgs.stdenv.hostPlatform.system;
        in
        {
          eval = {
            type = "app";
            program = "${self.packages.${system}.eval}/bin/fluentim-eval";
            meta.description = "fluentim-eval: offline evaluation report";
          };
        }
      );

      overlays.default = final: _prev: {
        fluentim = final.callPackage ./nix/package.nix { };
      };

      devShells = forAllSystems (
        pkgs:
        let
          system = pkgs.stdenv.hostPlatform.system;
          mitsume = mitsumeFor pkgs;
          # The Mitsume git dependency for cargo in the devShell, from the Nix
          # store instead of a network fetch: the two crates as vendored for
          # .#fluentim, with the pinned ggml at vendor/../third_party/ggml
          # where mitsume-ggml's CMake file looks for it. .cargo/config.toml
          # replaces the git source with target/nix-mitsume/vendor, which the
          # shell hook links here.
          mitsumeDevVendor = pkgs.runCommand "fluentim-mitsume-dev-vendor" { } ''
            mkdir -p "$out/vendor" "$out/third_party"
            for crate in mitsume-core-0.1.0 mitsume-ggml-0.1.0; do
              cp -rL ${self.packages.${system}.fluentim.cargoDeps}/$crate "$out/vendor/$crate"
            done
            ln -s ${mitsume.ggmlSrc} "$out/third_party/ggml"
          '';
        in
        {
        default = pkgs.mkShell {
          inputsFrom = [ self.packages.${pkgs.stdenv.hostPlatform.system}.fluentim ];
          packages = [
            pkgs.rust-analyzer
            pkgs.clippy
            pkgs.rustfmt
            pkgs.dbus
            (pkgs.python3.withPackages (p: [
              p.dbus-python
              p.pygobject3
            ]))
          ];
          FLUENTIM_TEST_DBUS_CONFIG = "${pkgs.dbus}/share/dbus-1/session.conf";
          FCITX_ADDON_DIRS = "${pkgs.fcitx5}/lib/fcitx5";
          XDG_DATA_DIRS = "${pkgs.fcitx5}/share:/usr/local/share:/usr/share";
          # The same ggml kernels as .#fluentim and .#eval (nix/mitsume.nix
          # `ggmlBuild.cflags`): AVX2, FMA and F16C, not the build host's
          # -march=native.
          NIX_ENFORCE_NO_NATIVE = "1";
          NIX_CFLAGS_COMPILE = mitsume.ggmlBuild.cflags;
          shellHook = ''
            if root="$(git rev-parse --show-toplevel 2>/dev/null)" && [ -f "$root/.cargo/config.toml" ]; then
              mkdir -p "$root/target"
              ln -sfn ${mitsumeDevVendor} "$root/target/nix-mitsume"
            fi
          '';
        };
        }
      );
    };
}
