# deb and rpm packages of the fcitx5 addon for other Linux distributions
# (docs/linux-packages-plan.md, owner ruling 2026-12-28 「1a、2a」): built
# inside the distribution's own disk image (nixpkgs vmTools, a KVM VM), with
# its gcc, glibc and fcitx5, and the Nix rustc and cargo (the distribution's
# may be too old for edition 2024). The Mitsume bundle and the licence texts
# are the ones of .#fluentim, copied unchanged.
{
  pkgs,
  rustToolchain,
  fluentim,
  mitsume,
  settingsLicenses,
}:

let
  inherit (pkgs) lib vmTools;
  inherit (rustToolchain) rustPlatform;
  version = (lib.importTOML ../Cargo.toml).workspace.package.version;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../LICENSE
      ../crates
      ../settings
      ../assets/licenses
      ../docs/logo
    ];
  };

  cargoDeps = rustPlatform.importCargoLock {
    lockFile = ../Cargo.lock;
    outputHashes = mitsume.cargoOutputHashes;
  };

  # The settings app (settings/) is a Cargo workspace of its own.
  settingsCargoDeps = rustPlatform.importCargoLock { lockFile = ../settings/Cargo.lock; };

  # Builds the settings app into /tmp/root. It links the distribution's glibc,
  # so the system's graphics driver loads into it (docs/settings-ui-plan.md).
  buildSettings = ''
    mkdir -p settings/.cargo
    cat > settings/.cargo/config.toml <<EOF
    [source.crates-io]
    replace-with = "settings-vendor"
    [source.settings-vendor]
    directory = "${settingsCargoDeps}"
    EOF
    (cd settings && CARGO_TARGET_DIR=/tmp/settings-target cargo build --release --locked --offline)
    install -Dm755 /tmp/settings-target/release/fluentim-settings /tmp/root/usr/bin/fluentim-settings
    install -Dm644 settings/data/fluentim-settings.desktop -t /tmp/root/usr/share/applications
    install -Dm644 ${settingsLicenses} /tmp/root/usr/share/fluentim/licenses/settings-crates.txt
    echo "build: fluentim-settings needs:"
    ldd /tmp/root/usr/bin/fluentim-settings
  '';

  # Builds the addon with CMake into $DESTDIR (prefix /usr, the data in
  # /usr/share/fluentim, the addon where the distribution's fcitx5 loads
  # them: `libdir`). ggml's CMake file asks for -march=native (GGML_NATIVE,
  # the pinned engine is not changed); like the Nix compiler wrapper the gcc
  # wrapper here drops it, and asks for the AVX2-level kernels of .#fluentim.
  buildAddon = libdir: ''
    export HOME=/tmp/home
    mkdir -p "$HOME" /tmp/wrap
    for c in gcc g++ cc c++; do
      {
        echo '#!/bin/bash'
        echo 'args=()'
        echo 'for a in "$@"; do [ "$a" = -march=native ] || args+=("$a"); done'
        echo "exec /usr/bin/$c \"\''${args[@]}\" ${mitsume.ggmlBuild.cflags}"
      } > /tmp/wrap/$c
      chmod +x /tmp/wrap/$c
    done
    export PATH=/tmp/wrap:${rustToolchain.build}/bin:$PATH
    export CC=/tmp/wrap/gcc CXX=/tmp/wrap/g++
    export CARGO_TARGET_DIR=/tmp/cargo-target
    mkdir -p "$NIX_BUILD_TOP/third_party"
    ln -sfn ${mitsume.ggmlSrc} "$NIX_BUILD_TOP/third_party/ggml"
    echo "build: $(gcc --version | head -1); $(rustc --version); $(cmake --version | head -1)"
    cmake -S crates/fcitx5 -B /tmp/build \
      -DCMAKE_BUILD_TYPE=Release \
      -DCMAKE_INSTALL_PREFIX=/usr \
      -DCMAKE_INSTALL_LIBDIR=${libdir} \
      -DFLUENTIM_DATADIR=/usr/share/fluentim
    cmake --build /tmp/build -j"$NIX_BUILD_CORES"
    DESTDIR=/tmp/root cmake --install /tmp/build
    mkdir -p /tmp/root/usr/share/fluentim
    cp -r ${fluentim}/share/fluentim/. /tmp/root/usr/share/fluentim/
    chmod -R u+w,go+rX /tmp/root
    echo "build: fluentim.so needs:"
    ldd /tmp/root/usr/${libdir}/fcitx5/fluentim.so
  '';

  # The Debian package: the files of buildAddon (the addon stripped), the
  # copyright file Debian asks for, and Depends from dpkg-shlibdeps (the
  # libraries fluentim.so links) plus fcitx5 itself (the daemon that loads
  # it). No maintainer scripts: the hicolor icon cache is refreshed by the
  # trigger of hicolor-icon-theme.
  debPackage = ''
    strip --strip-unneeded /tmp/root/usr/lib/x86_64-linux-gnu/fcitx5/fluentim.so
    mkdir -p /tmp/root/usr/share/doc/fluentim
    {
      echo 'Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/'
      echo 'Upstream-Name: fluentim'
      echo 'Source: https://github.com/YuSabo90002/fluentim'
      echo
      echo 'Files: *'
      echo 'License: MIT'
      echo
      echo 'Comment: the model, the dictionaries and the inference engine bundled in'
      echo ' /usr/share/fluentim carry their own licences, in /usr/share/fluentim/licenses.'
      echo
      echo 'License: MIT'
      sed -e 's/^$/./' -e 's/^/ /' LICENSE
    } > /tmp/root/usr/share/doc/fluentim/copyright
    mkdir -p /tmp/shlib/debian
    printf 'Source: fluentim\n\nPackage: fluentim\nArchitecture: amd64\n' > /tmp/shlib/debian/control
    deps=$(cd /tmp/shlib && dpkg-shlibdeps -O -e/tmp/root/usr/lib/x86_64-linux-gnu/fcitx5/fluentim.so -e/tmp/root/usr/bin/fluentim-settings | sed 's/^shlibs:Depends=//')
    mkdir -p /tmp/root/DEBIAN
    {
      echo 'Package: fluentim'
      echo 'Version: ${version}'
      echo 'Architecture: amd64'
      echo 'Maintainer: fluentim <https://github.com/YuSabo90002/fluentim>'
      echo "Installed-Size: $(du -sk --exclude=DEBIAN /tmp/root | cut -f1)"
      echo "Depends: fcitx5, $deps"
      # Opened by the settings app at run time.
      echo 'Recommends: libvulkan1, mesa-vulkan-drivers, libegl1, libwayland-client0, libwayland-cursor0, libwayland-egl1'
      echo 'Section: utils'
      echo 'Priority: optional'
      echo 'Homepage: https://github.com/YuSabo90002/fluentim'
      echo 'Description: Japanese input method for fcitx5 that commits as you type'
      echo ' fluentim converts romaji to Japanese with a small local language model'
      echo ' (Mitsume) and commits the stable part of the text while you keep typing.'
    } > /tmp/root/DEBIAN/control
    echo "package: Depends: fcitx5, $deps"
    dpkg-deb --root-owner-group -Zxz --build /tmp/root /tmp/fluentim_${version}_amd64.deb
  '';

  # A fresh image with only what the package needs at run time (fcitx5) and
  # what the D-Bus harness needs (dbus, python3 with dbus and gi): the
  # package is installed with dpkg, which refuses it if a Depends is missing,
  # then the file list, ldd and the harness (crates/fcitx5/tests) are run
  # against /usr. The harness wants <pkg>/lib/fcitx5/fluentim.so and
  # <pkg>/share/fluentim: /usr/lib/fcitx5 is linked to the Debian addon
  # directory in this throw-away VM only.
  checkHarness = libdir: ''
    [ -e /usr/lib/fcitx5 ] || ln -s ${libdir}/fcitx5 /usr/lib/fcitx5
    echo "check: ldd:"
    ldd /usr/lib/fcitx5/fluentim.so | grep -iE "not found|fcitx|libc\.so" || :
    if ldd /usr/lib/fcitx5/fluentim.so | grep -q "not found"; then echo "check: missing library" >&2; exit 1; fi
    echo "check: fcitx5 $(fcitx5 --version 2>/dev/null | head -1)"
    export HOME=/tmp/home
    mkdir -p "$HOME"
    export PYTHONUNBUFFERED=1
    set -o pipefail
    timeout 2400 sh crates/fcitx5/tests/run-dbus-harness.sh /usr 2>&1 | tee /tmp/harness.log
    grep -qx "ALL PASSED" /tmp/harness.log
  '';

  common = {
    pname = "fluentim-package";
    inherit version src cargoDeps;
    nativeBuildInputs = [ rustPlatform.cargoSetupHook ];
    memSize = 6144;
    diskImageFormat = "qcow2";
    dontConfigure = true;
    dontStrip = true;
  };

  deb-ubuntu2404 = vmTools.runInLinuxImage (
    pkgs.stdenv.mkDerivation (
      common
      // {
        name = "fluentim-${version}-ubuntu2404";
        diskImage = vmTools.diskImageFuns.ubuntu2404x86_64 {
          size = 8192;
          extraPackages = [
            "build-essential"
            "cmake"
            "extra-cmake-modules"
            "pkg-config"
            "libfcitx5core-dev"
            "libfcitx5utils-dev"
            "fcitx5-modules-dev"
            "dpkg-dev"
            # The settings app.
            "libfontconfig-dev"
            "libfreetype-dev"
            "libxcb1-dev"
            "libxkbcommon-dev"
            "libxkbcommon-x11-dev"
          ];
        };
        buildPhase = buildAddon "lib/x86_64-linux-gnu" + buildSettings + debPackage;
        installPhase = ''
          mkdir -p $out
          cp /tmp/fluentim_${version}_amd64.deb $out/
          dpkg-deb --info $out/fluentim_${version}_amd64.deb
          dpkg-deb --contents $out/fluentim_${version}_amd64.deb | grep -v '/mitsume-v1-nano/.' 
        '';
      }
    )
  );

  # The Fedora package: rpmbuild packs the files of buildAddon as they are
  # (no %build), Requires from its automatic library dependencies plus fcitx5
  # itself. No debuginfo package.
  rpmPackage = ''
    mkdir -p /tmp/rpm/SPECS
    cat > /tmp/rpm/SPECS/fluentim.spec <<'SPEC'
    %global debug_package %{nil}
    %global _build_id_links none
    Name: fluentim
    Version: ${version}
    Release: 1%{?dist}
    Summary: Japanese input method for fcitx5 that commits as you type
    License: MIT
    URL: https://github.com/YuSabo90002/fluentim
    Requires: fcitx5
    # Opened by the settings app at run time.
    Recommends: vulkan-loader
    Recommends: mesa-vulkan-drivers
    Recommends: libglvnd-egl
    Recommends: libwayland-client
    Recommends: libwayland-cursor
    Recommends: libwayland-egl
    %description
    fluentim converts romaji to Japanese with a small local language model
    (Mitsume) and commits the stable part of the text while you keep typing.
    %install
    cp -a /tmp/root/. %{buildroot}/
    mkdir -p %{buildroot}%{_datadir}/licenses/fluentim
    cp %{_sourcedir}/LICENSE %{buildroot}%{_datadir}/licenses/fluentim/LICENSE
    %files
    %license %{_datadir}/licenses/fluentim/LICENSE
    %{_bindir}/fluentim-settings
    %{_datadir}/applications/fluentim-settings.desktop
    %{_libdir}/fcitx5/fluentim.so
    %{_datadir}/fcitx5/addon/fluentim.conf
    %{_datadir}/fcitx5/inputmethod/fluentim.conf
    %{_datadir}/icons/hicolor/*/apps/fluentim*.svg
    %{_datadir}/fluentim
    SPEC
    sed -i 's/^    //' /tmp/rpm/SPECS/fluentim.spec
    mkdir -p /tmp/rpm/SOURCES
    cp LICENSE /tmp/rpm/SOURCES/
    rpmbuild -bb --define "_topdir /tmp/rpm" --define "dist .fc43" /tmp/rpm/SPECS/fluentim.spec
  '';

  rpm-fedora43 = vmTools.runInLinuxImage (
    pkgs.stdenv.mkDerivation (
      common
      // {
        name = "fluentim-${version}-fedora43";
        diskImage = vmTools.diskImageFuns.fedora43x86_64 {
          size = 8192;
          extraPackages = [
            "cmake"
            "extra-cmake-modules"
            "fcitx5-devel"
            "cmake-rpm-macros"
            "binutils"
            # The settings app.
            "fontconfig-devel"
            "freetype-devel"
            "libxcb-devel"
            "libxkbcommon-devel"
            "libxkbcommon-x11-devel"
          ];
        };
        buildPhase = buildAddon "lib64" + buildSettings + rpmPackage;
        installPhase = ''
          mkdir -p $out
          cp /tmp/rpm/RPMS/x86_64/fluentim-${version}-1.fc43.x86_64.rpm $out/
          rpm -qip $out/*.rpm
          rpm -qp --requires $out/*.rpm
          rpm -qlp $out/*.rpm | grep -v '/mitsume-v1-nano/.'
        '';
      }
    )
  );
in
{
  inherit deb-ubuntu2404 rpm-fedora43;

  deb-ubuntu2404-check = vmTools.runInLinuxImage (
    pkgs.stdenv.mkDerivation {
      name = "fluentim-${version}-ubuntu2404-check";
      inherit src;
      memSize = 4096;
      diskImageFormat = "qcow2";
      dontConfigure = true;
      diskImage = vmTools.diskImageFuns.ubuntu2404x86_64 {
        size = 4096;
        extraPackages = [
          "fcitx5"
          "init-system-helpers"
          "dbus"
          "python3-dbus"
          "python3-gi"
        ];
      };
      buildPhase = ''
        dpkg -i ${deb-ubuntu2404}/fluentim_${version}_amd64.deb
        dpkg -L fluentim | grep -v '/mitsume-v1-nano/.'
      '' + checkHarness "/usr/lib/x86_64-linux-gnu";
      installPhase = ''
        mkdir -p $out
        cp /tmp/harness.log $out/
      '';
    }
  );

  rpm-fedora43-check = vmTools.runInLinuxImage (
    pkgs.stdenv.mkDerivation {
      name = "fluentim-${version}-fedora43-check";
      inherit src;
      memSize = 4096;
      diskImageFormat = "qcow2";
      dontConfigure = true;
      diskImage = vmTools.diskImageFuns.fedora43x86_64 {
        size = 4096;
        extraPackages = [
          "fcitx5"
          "dbus-daemon"
          "dbus-tools"
          "python3-dbus"
          "python3-gobject"
        ];
      };
      buildPhase = ''
        rpm -i ${rpm-fedora43}/fluentim-${version}-1.fc43.x86_64.rpm
        rpm -ql fluentim | grep -v '/mitsume-v1-nano/.'
      '' + checkHarness "/usr/lib64";
      installPhase = ''
        mkdir -p $out
        cp /tmp/harness.log $out/
      '';
    }
  );
}
