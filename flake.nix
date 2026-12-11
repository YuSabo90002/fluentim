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
      packages = forAllSystems (pkgs: rec {
        fluentim = pkgs.callPackage ./nix/package.nix { };
        default = fluentim;
        eval-data = pkgs.callPackage ./nix/eval-data.nix { };
        eval = pkgs.callPackage ./nix/eval.nix {
          evalData = eval-data;
          inherit fluentim;
          rev = self.rev or self.dirtyRev or "unknown";
        };
      });

      apps = forAllSystems (pkgs: {
        eval = {
          type = "app";
          program = "${self.packages.${pkgs.stdenv.hostPlatform.system}.eval}/bin/fluentim-eval";
          meta.description = "fluentim-eval: offline evaluation report";
        };
      });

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
