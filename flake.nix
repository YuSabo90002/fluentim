{
  description = "fluentim: implicit-commit Japanese input method (fcitx5 addon on Linux)";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/c4761e97a7a1219b83355ea42658cecc5f6d9b40";
  # The Rust toolchain (nix/rust-toolchain.nix sets the version).
  inputs.fenix = {
    url = "github:nix-community/fenix";
    inputs.nixpkgs.follows = "nixpkgs";
    # Only fenix's nightly rust-analyzer needs it; not used here.
    inputs.rust-analyzer-src.follows = "";
  };

  outputs =
    {
      self,
      nixpkgs,
      fenix,
    }:
    let
      # x86_64-linux only (charter correction 2026-12-12: the aarch64 target
      # and its qemu evaluation are gone).
      systems = [ "x86_64-linux" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      rustToolchainFor =
        pkgs:
        import ./nix/rust-toolchain.nix {
          fenix = fenix.packages.${pkgs.stdenv.hostPlatform.system};
          inherit (pkgs) makeRustPlatform;
        };
      # The fcitx5 addon alone (.#addon), built with that toolchain.
      addonFor =
        pkgs:
        let
          rustToolchain = rustToolchainFor pkgs;
        in
        pkgs.callPackage ./nix/package.nix {
          inherit (rustToolchain) rustPlatform;
          cargo = rustToolchain.build;
          rustc = rustToolchain.build;
        };
      # The settings app (GPUI). It loads the system's graphics driver, so its
      # glibc must not be older than the system's: on NixOS take it from the
      # overlay (the system's nixpkgs). docs/settings-ui-plan.md.
      settingsFor =
        pkgs:
        pkgs.callPackage ./nix/settings.nix {
          inherit (rustToolchainFor pkgs) rustPlatform;
          licenses = settingsLicensesFor pkgs;
        };
      settingsLicensesFor =
        pkgs:
        let
          rustToolchain = rustToolchainFor pkgs;
        in
        pkgs.callPackage ./nix/settings-licenses.nix {
          inherit (rustToolchain) rustPlatform;
          cargo = rustToolchain.build;
        };
      # What users install: the addon and the settings app in one package.
      # Separate derivations, so that work on one does not rebuild the other.
      fluentimFor =
        pkgs:
        let
          addon = addonFor pkgs;
          settings = settingsFor pkgs;
        in
        pkgs.symlinkJoin {
          pname = "fluentim";
          inherit (addon) version;
          paths = [
            addon
            settings
          ];
          passthru = { inherit addon settings; };
          meta = addon.meta // {
            mainProgram = "fluentim-settings";
          };
        };
      # The pinned Mitsume engine (with its ggml) and mitsume-v1-nano bundle,
      # built into and installed with .#fluentim (charter correction
      # 2026-12-16) and used by .#eval.
      mitsumeFor = pkgs: import ./nix/mitsume.nix {
          inherit (pkgs)
            lib
            fetchgit
            fetchurl
            runCommand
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
          rustToolchain = rustToolchainFor pkgs;
          inherit (rustToolchain) rustPlatform;
          windowsToolchainFor =
            extraCompileFlags:
            import ./nix/windows-toolchain.nix {
              inherit nixpkgs pkgs rustToolchain extraCompileFlags;
            };
          parity = import ./nix/parity-probe.nix {
            inherit pkgs rustPlatform mitsume windowsToolchainFor;
          };
        in
        rec {
          fluentim = fluentimFor pkgs;
          default = fluentim;
          # The fcitx5 addon alone, for the tests and the other packages.
          # Run: nix build .#addon
          addon = addonFor pkgs;
          # The settings app. Run: nix build .#settings
          settings = settingsFor pkgs;
          # The settings app for Windows x86_64 (same toolchain as the DLL).
          # Run: nix build .#settings-windows
          settings-windows = import ./nix/settings-windows.nix {
            inherit pkgs rustPlatform;
            windowsToolchain = windowsToolchainFor [ ];
            icon = icon-windows;
          };
          # deb and rpm packages built inside the distribution's disk image
          # (docs/linux-packages-plan.md).
          # Run: nix build .#deb-ubuntu2404
          inherit (import ./nix/linux-packages.nix { inherit pkgs rustToolchain mitsume; fluentim = addon; settingsLicenses = settingsLicensesFor pkgs; }) deb-ubuntu2404 deb-ubuntu2404-check rpm-fedora43 rpm-fedora43-check;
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
            inherit rustPlatform rev mitsume;
            fluentim = addon;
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
            inherit pkgs rustPlatform mitsume;
            windowsToolchain = windowsToolchainFor [ ];
          };
          # The text service DLL (TSF) for Windows x86_64 (same toolchain).
          # Run: nix build .#tsf-windows
          tsf-windows = import ./nix/tsf-windows.nix {
            inherit pkgs rustPlatform mitsume;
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
            inherit pkgs;
            fluentim = addon;
            tsf = tsf-windows;
            settings = settings-windows;
            settingsLicenses = settingsLicensesFor pkgs;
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
        fluentim = fluentimFor final;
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
              cp -rL ${self.packages.${system}.addon.cargoDeps}/$crate "$out/vendor/$crate"
            done
            ln -s ${mitsume.ggmlSrc} "$out/third_party/ggml"
          '';
        in
        {
        default = pkgs.mkShell {
          inputsFrom = [ self.packages.${pkgs.stdenv.hostPlatform.system}.addon ];
          packages = [
            # Before the plain toolchain of inputsFrom on PATH.
            (rustToolchainFor pkgs).dev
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
