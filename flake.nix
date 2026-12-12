{
  description = "fluentim: implicit-commit Japanese input method (fcitx5 addon on Linux), derived from Sweet IME";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/0dc498bfe49baeb18b0f9891e800b53bb2603193";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAllSystems (
        pkgs:
        let
          rev = self.rev or self.dirtyRev or "unknown";
        in
        rec {
          fluentim = pkgs.callPackage ./nix/package.nix { };
          default = fluentim;
          eval-data = pkgs.callPackage ./nix/eval-data.nix { };
          eval = pkgs.callPackage ./nix/eval.nix {
            evalData = eval-data;
            inherit fluentim rev;
          };
        }
        # The aarch64 quality baseline: fluentim-eval cross-built for
        # aarch64-linux and run under Nix's qemu-aarch64 user emulation, with
        # the same eval-data, .#fluentim assets and reading sample as .#eval.
        # No host binfmt registration is needed.
        // nixpkgs.lib.optionalAttrs (pkgs.stdenv.hostPlatform.system == "x86_64-linux") {
          eval-aarch64 = pkgs.callPackage ./nix/eval.nix {
            evalData = self.packages.x86_64-linux.eval-data;
            fluentim = self.packages.x86_64-linux.fluentim;
            inherit rev;
            aarch64Cross = pkgs.pkgsCross.aarch64-multiplatform;
            qemuUser = pkgs.qemu-user;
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
        // nixpkgs.lib.optionalAttrs (system == "x86_64-linux") {
          eval-aarch64 = {
            type = "app";
            program = "${self.packages.${system}.eval-aarch64}/bin/fluentim-eval-aarch64";
            meta.description = "fluentim-eval for aarch64 under qemu-aarch64 user emulation";
          };
        }
      );

      overlays.default = final: _prev: {
        fluentim = final.callPackage ./nix/package.nix { };
      };

      devShells = forAllSystems (pkgs: {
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
          SWEET_TEST_DBUS_CONFIG = "${pkgs.dbus}/share/dbus-1/session.conf";
          FCITX_ADDON_DIRS = "${pkgs.fcitx5}/lib/fcitx5";
          XDG_DATA_DIRS = "${pkgs.fcitx5}/share:/usr/local/share:/usr/share";
        };
      });
    };
}
