# The Windows installer: a per-machine x64 MSI built with msitools' wixl
# (docs/windows-plan.md, M003). It installs into
# %ProgramFiles%\fluentim the text service DLL (fluentim-tsf-<version>.dll),
# fluentim-setup.exe, the mitsume-v1-nano bundle and the licence notices.
#
# - The COM class (HKLM\SOFTWARE\Classes\CLSID\{CLSID}, InprocServer32 =
#   the DLL, apartment-threaded) is written as registry rows, so Windows
#   Installer removes it on uninstall.
# - fluentim-setup.exe register / unregister: the input processor profile and
#   its categories (deferred custom actions without impersonation, as the
#   machine).
# - fluentim-setup.exe enable / disable: the profile in the input methods of
#   the user who installs / uninstalls (deferred, impersonated). Other users
#   add it in Settings.
#
# The MSI is not signed (SmartScreen warns; docs/windows-install.md).
{
  pkgs,
  tsf,
  fluentim,
  icon,
}:

let
  inherit (pkgs) lib;
  version = (builtins.fromTOML (builtins.readFile ../Cargo.toml)).workspace.package.version;
  clsid = "{8E94B71F-B0A3-4403-9E50-304EA1E45BC4}";
  # Fixed for every version: a newer MSI replaces an older one.
  upgradeCode = "294BAE73-C695-4433-A60E-F094D84B747D";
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

  # msitools 0.106 of the pinned nixpkgs is not in the binary cache, and its
  # own test suite (msibuild, a tool not used here) fails when it is built
  # from source; wixl is used without that check. What wixl writes is checked
  # by its tables (scripts/check-msi.sh) and by installing it on the VM
  # (scripts/vm/msi-check.sh).
  msitools = pkgs.msitools.overrideAttrs { doCheck = false; };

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

  id = name: lib.replaceStrings [ "-" "." ] [ "_" "_" ] name;
  fileComponent = dir: name: ''
    <Component Id="C_${dir}_${id name}" Guid="*" Win64="yes">
      <File Id="F_${dir}_${id name}" Name="${name}" Source="${dir}/${name}" KeyPath="yes"/>
    </Component>
  '';

  wxs = pkgs.writeText "fluentim.wxs" ''
    <?xml version="1.0" encoding="utf-8"?>
    <Wix xmlns="http://schemas.microsoft.com/wix/2006/wi">
      <Product Id="*" Name="fluentim" Language="1033" Version="${version}"
               Manufacturer="fluentim" UpgradeCode="${upgradeCode}">
        <Package InstallerVersion="500" Compressed="yes" InstallScope="perMachine"
                 Description="fluentim Japanese input" Comments="Japanese input method (TSF text service)"/>
        <Media Id="1" Cabinet="fluentim.cab" EmbedCab="yes"/>
        <MajorUpgrade AllowSameVersionUpgrades="yes"
                      DowngradeErrorMessage="A newer version of fluentim is already installed."/>
        <!-- Every file is copied, also over the same file of the version being
             replaced: costing runs before the older version is removed
             (RemoveExistingProducts below), and a file it skipped as already
             there would be missing afterwards (fluentim-setup.exe: error
             2753, 1603). The files are fluentim's own. -->
        <Property Id="REINSTALLMODE" Value="amus"/>
        <!-- The icon of fluentim in "Installed apps" (the logo). -->
        <Icon Id="fluentim.ico" SourceFile="fluentim.ico"/>
        <Property Id="ARPPRODUCTICON" Value="fluentim.ico"/>

        <Directory Id="TARGETDIR" Name="SourceDir">
          <Directory Id="ProgramFiles64Folder">
            <Directory Id="INSTALLDIR" Name="fluentim">
              <Component Id="C_dll" Guid="*" Win64="yes">
                <File Id="TsfDll" Name="${dll}" Source="bin/${dll}" KeyPath="yes"/>
                <RegistryKey Root="HKLM" Key="SOFTWARE\Classes\CLSID\${clsid}">
                  <RegistryValue Type="string" Value="fluentim"/>
                </RegistryKey>
                <RegistryKey Root="HKLM" Key="SOFTWARE\Classes\CLSID\${clsid}\InprocServer32">
                  <RegistryValue Type="string" Value="[#TsfDll]"/>
                  <RegistryValue Type="string" Name="ThreadingModel" Value="Apartment"/>
                </RegistryKey>
              </Component>
              <Component Id="C_setup" Guid="*" Win64="yes">
                <File Id="SetupExe" Name="fluentim-setup.exe" Source="bin/fluentim-setup.exe" KeyPath="yes"/>
              </Component>
              <Directory Id="BUNDLEDIR" Name="mitsume-v1-nano">
                ${lib.concatMapStrings (fileComponent "bundle") bundleFiles}
              </Directory>
              <Directory Id="LICENSEDIR" Name="licenses">
                ${lib.concatMapStrings (fileComponent "licenses") (licenseFiles ++ [ "mitsume-v1-nano.txt" "fluentim.txt" ])}
              </Directory>
            </Directory>
          </Directory>
        </Directory>

        <Feature Id="Main" Level="1">
          <ComponentRef Id="C_dll"/>
          <ComponentRef Id="C_setup"/>
          ${lib.concatMapStrings (f: ''<ComponentRef Id="C_bundle_${id f}"/>'') bundleFiles}
          ${lib.concatMapStrings (f: ''<ComponentRef Id="C_licenses_${id f}"/>'') (licenseFiles ++ [ "mitsume-v1-nano.txt" "fluentim.txt" ])}
        </Feature>

        <CustomAction Id="RegisterProfile" FileKey="SetupExe" ExeCommand="register"
                      Execute="deferred" Impersonate="no" Return="check"/>
        <CustomAction Id="EnableForUser" FileKey="SetupExe" ExeCommand="enable"
                      Execute="deferred" Impersonate="yes" Return="ignore"/>
        <CustomAction Id="DisableForUser" FileKey="SetupExe" ExeCommand="disable"
                      Execute="deferred" Impersonate="yes" Return="ignore"/>
        <CustomAction Id="UnregisterProfile" FileKey="SetupExe" ExeCommand="unregister"
                      Execute="deferred" Impersonate="no" Return="ignore"/>

        <InstallExecuteSequence>
          <!-- The older version goes first (its uninstall disables and
               unregisters the same CLSID and profile), as WiX's default
               afterInstallValidate; wixl would otherwise place it after
               the new registration. -->
          <RemoveExistingProducts Sequence="1450"/>
          <Custom Action="DisableForUser" After="InstallInitialize">REMOVE~="ALL"</Custom>
          <Custom Action="UnregisterProfile" After="DisableForUser">REMOVE~="ALL"</Custom>
          <Custom Action="RegisterProfile" After="WriteRegistryValues">NOT REMOVE~="ALL"</Custom>
          <Custom Action="EnableForUser" After="RegisterProfile">NOT REMOVE~="ALL"</Custom>
        </InstallExecuteSequence>
      </Product>
    </Wix>
  '';
in
pkgs.runCommand "fluentim-msi-${version}"
  {
    nativeBuildInputs = [ msitools ];
    # scripts/check-windows-tsf.sh reads the MSI's tables and files with it.
    passthru = { inherit msitools; };
  }
  ''
    mkdir -p work/bin work/bundle work/licenses
    cd work
    cp ${tsf}/bin/${dll} ${tsf}/bin/fluentim-setup.exe bin/
    ${lib.concatMapStrings (f: "cp ${tsf}/bin/mitsume-v1-nano/${f} bundle/\n") bundleFiles}
    ${lib.concatMapStrings (f: "cp ${fluentim}/share/fluentim/licenses/${f} licenses/\n") licenseFiles}
    cp ${modelNotice} licenses/mitsume-v1-nano.txt
    cp ${../LICENSE} licenses/fluentim.txt
    cp ${icon}/fluentim.ico fluentim.ico
    wixl --arch x64 -o fluentim.msi ${wxs}
    install -Dm644 fluentim.msi "$out/fluentim-${version}-x64.msi"
  ''
