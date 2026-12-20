# The Windows icon (fluentim.ico) made from the logo (docs/logo): 16, 20 and
# 24 px from the small icon, which has thicker lines and one wave, and 32 to
# 256 px from the icon. The text service DLL and fluentim-setup.exe carry it as
# their first icon resource (crates/tsf/build.rs; the input processor profile
# shows it), and the MSI as the icon of "Installed apps".
{ pkgs }:

let
  logo = ../docs/logo;
in
pkgs.runCommand "fluentim-icon-windows"
  {
    nativeBuildInputs = [
      pkgs.librsvg
      pkgs.imagemagick
    ];
  }
  ''
    mkdir -p "$out" work
    for n in 16 20 24; do
      rsvg-convert -w $n -h $n ${logo}/fluentim-icon-small.svg -o work/$n.png
    done
    for n in 32 40 48 64 256; do
      rsvg-convert -w $n -h $n ${logo}/fluentim-icon.svg -o work/$n.png
    done
    # No time chunks: the same logo gives the same bytes.
    magick -define png:exclude-chunks=date,time \
      work/16.png work/20.png work/24.png work/32.png work/40.png work/48.png work/64.png work/256.png \
      "$out/fluentim.ico"
  ''
