# What the Windows installer packs, laid out as it is installed: app/ holds the
# text service DLL (fluentim-tsf-<version>.dll), fluentim-setup.exe,
# fluentim-settings.exe (the settings app), the mitsume-v1-nano bundle and the
# licence notices; fluentim.ico is the icon of setup.exe. The installer itself is made from it on Windows by Inno Setup
# (installer/fluentim.iss, .github/workflows/release.yml).
{
  pkgs,
  tsf,
  settings,
  settingsLicenses,
  fluentim,
  icon,
}:

let
  inherit (pkgs) lib;
  version = (builtins.fromTOML (builtins.readFile ../Cargo.toml)).workspace.package.version;
  dll = "fluentim-tsf-${version}.dll";

  bundleFiles = [
    "config.json"
    "vocab.json"
    "lexicon.dict"
    "model.safetensors"
    "english.dat"
  ];
  # The licence notices of the Linux package, without its model notice
  # (which names the Linux paths and english.dat), plus fluentim's own.
  licenseFiles = [
    "english-words.txt"
    "sudachidict.txt"
    "dictionary-oss.txt"
    "mitsume-engine.txt"
    "mitsume-single-kanji.txt"
    "mitsume-signs.txt"
    "ggml.txt"
  ];

  modelNotice = pkgs.writeText "mitsume-v1-nano.txt" ''
    mitsume-v1-nano: the conversion model and lexicon of Mitsume.

    Licensed under the Apache License, Version 2.0 (Apache-2.0).
    http://www.apache.org/licenses/LICENSE-2.0
    The full licence text is in mitsume-engine.txt beside this file.

    config.json, vocab.json, lexicon.dict, model.safetensors and english.dat
    are installed unmodified in the mitsume-v1-nano folder next to the text
    service DLL. english.dat is the bundle's romaji-typed English word list,
    which the text service reads to find where English words are; its words
    and counts were taken by the authors of mitsume-v1-nano from the text the
    model was trained on (sizumita/mitsume-v1-dataset).

    The engine that runs the bundle is mitsume-engine, Apache-2.0
    (mitsume-engine.txt), with its ggml (MIT, ggml.txt), its single-kanji
    table from Mozc (BSD-3-Clause, mitsume-single-kanji.txt) and its signs
    table from Unicode data (Unicode License v3, mitsume-signs.txt). They are
    linked into the DLL.
  '';
in
pkgs.runCommand "fluentim-windows-payload-${version}" { } ''
  app="$out/app"
  mkdir -p "$app/mitsume-v1-nano" "$app/licenses"
  cp ${tsf}/bin/${dll} ${tsf}/bin/fluentim-setup.exe ${settings}/bin/fluentim-settings.exe "$app/"
  ${lib.concatMapStrings (f: "cp ${tsf}/bin/mitsume-v1-nano/${f} \"$app/mitsume-v1-nano/\"\n  ") bundleFiles}
  ${lib.concatMapStrings (f: "cp ${fluentim}/share/fluentim/licenses/${f} \"$app/licenses/\"\n  ") licenseFiles}
  cp ${modelNotice} "$app/licenses/mitsume-v1-nano.txt"
  cp ${settingsLicenses} "$app/licenses/settings-crates.txt"
  cp ${../LICENSE} "$app/licenses/fluentim.txt"
  cp ${icon}/fluentim.ico "$out/fluentim.ico"
''
