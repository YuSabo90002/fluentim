; The Windows installer of fluentim (Inno Setup 6), made on Windows by
; .github/workflows/release.yml from the files of `nix build .#windows-payload`:
;   ISCC.exe /DAppVersion=<version> /DPayloadDir=<windows-payload> installer\fluentim.iss
;
; - Every version has its own folder, {app}\<version>: applications keep the
;   DLL and the dictionary open, so files of another version are never
;   overwritten. The older folders are deleted after the installation, or at
;   the next restart when they are in use.
; - The COM class is written here as registry values. fluentim-setup.exe does
;   the rest: register / unregister (the TSF profile and its categories, as
;   administrator) and enable / disable (the user's list of input methods).
; - The MSI of 0.2.1 and earlier is uninstalled first: it has the same CLSID, and
;   uninstalling it later would remove the registration of this version.

#ifndef AppVersion
  #error Pass /DAppVersion=<the fluentim version>
#endif
#ifndef PayloadDir
  #error Pass /DPayloadDir=<the output of .#windows-payload>
#endif
#define AppGuid "{F6CD92D8-5406-4D50-9D11-F6F195BF9DC9}"
#define Clsid "{8E94B71F-B0A3-4403-9E50-304EA1E45BC4}"

[Setup]
; Fixed for every version: Windows finds the installed fluentim by it.
AppId={{#AppGuid}
AppName=fluentim
AppVersion={#AppVersion}
AppPublisher=fluentim
AppPublisherURL=https://github.com/YuSabo90002/fluentim
VersionInfoVersion={#AppVersion}
DefaultDirName={commonpf64}\fluentim
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=admin
; x64os, not x64compatible: the DLL is not made for ARM64 Windows.
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0
; Applications that have the text service loaded keep running.
CloseApplications=no
SolidCompression=yes
OutputBaseFilename=fluentim-{#AppVersion}-x64-setup
SetupIconFile={#PayloadDir}\fluentim.ico
UninstallDisplayName=fluentim
UninstallDisplayIcon={app}\{#AppVersion}\fluentim-setup.exe

[Languages]
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"

[Messages]
FinishedLabel=[name] のインストールが完了しました。Windows キーを押しながら Space キーを押して、fluentim を選びます。一覧に出ないときは、サインインし直してください。
FinishedLabelNoIcons=[name] のインストールが完了しました。Windows キーを押しながら Space キーを押して、fluentim を選びます。一覧に出ないときは、サインインし直してください。

[Files]
Source: "{#PayloadDir}\app\*"; DestDir: "{app}\{#AppVersion}"; Flags: recursesubdirs ignoreversion restartreplace uninsrestartdelete

[Icons]
Name: "{commonprograms}\fluentim の設定"; Filename: "{app}\{#AppVersion}\fluentim-settings.exe"; WorkingDir: "{app}\{#AppVersion}"

[Registry]
Root: HKLM64; Subkey: "SOFTWARE\Classes\CLSID\{{#Clsid}"; ValueType: string; ValueData: "fluentim"; Flags: uninsdeletekey
Root: HKLM64; Subkey: "SOFTWARE\Classes\CLSID\{{#Clsid}\InprocServer32"; ValueType: string; ValueData: "{app}\{#AppVersion}\fluentim-tsf-{#AppVersion}.dll"
Root: HKLM64; Subkey: "SOFTWARE\Classes\CLSID\{{#Clsid}\InprocServer32"; ValueType: string; ValueName: "ThreadingModel"; ValueData: "Apartment"

[Code]
const
  // The UpgradeCode of every fluentim MSI (0.2.1 and earlier).
  MsiUpgradeCode = '{294BAE73-C695-4433-A60E-F094D84B747D}';
  UninstallKey = 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{#AppGuid}_is1';

var
  RegisterFailed: Boolean;

function MsiEnumRelatedProducts(UpgradeCode: String; Reserved, Index: DWORD; ProductCode: String): DWORD;
  external 'MsiEnumRelatedProductsW@msi.dll stdcall setuponly';

function SetupExe: String;
begin
  Result := ExpandConstant('{app}\{#AppVersion}\fluentim-setup.exe');
end;

// A newer version is not replaced by an older one.
function InitializeSetup: Boolean;
var
  Installed: String;
  Old, New: Int64;
begin
  Result := True;
  if RegQueryStringValue(HKLM64, UninstallKey, 'DisplayVersion', Installed) and
     StrToVersion(Installed, Old) and StrToVersion('{#AppVersion}', New) and
     (ComparePackedVersion(Old, New) > 0) then
  begin
    SuppressibleMsgBox('より新しい版の fluentim（' + Installed + '）が入っています。古い版を入れるときは、先にアンインストールしてください。',
      mbError, MB_OK, IDOK);
    Result := False;
  end;
end;

// Uninstalls the MSI version, if any. A non-empty result stops the setup.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Codes: array of String;
  Code: String;
  Count, I, ExitCode: Integer;
begin
  Result := '';
  Count := 0;
  repeat
    Code := StringOfChar(' ', 39);
    if MsiEnumRelatedProducts(MsiUpgradeCode, 0, Count, Code) <> 0 then
      break;
    SetArrayLength(Codes, Count + 1);
    Codes[Count] := Copy(Code, 1, 38);
    Count := Count + 1;
  until False;
  for I := 0 to Count - 1 do
  begin
    Log('Uninstalling the MSI version ' + Codes[I]);
    if not Exec(ExpandConstant('{sys}\msiexec.exe'), '/x ' + Codes[I] + ' /qn /norestart', '',
                SW_HIDE, ewWaitUntilTerminated, ExitCode) then
      ExitCode := -1;
    Log('msiexec exit code ' + IntToStr(ExitCode));
    // 3010: done, files in use go at the restart. 1605: not installed any more.
    if (ExitCode <> 0) and (ExitCode <> 3010) and (ExitCode <> 1605) then
    begin
      Result := '前の版の fluentim（MSI）をアンインストールできませんでした（msiexec の終了コード ' +
        IntToStr(ExitCode) + '）。「インストールされているアプリ」から外してから、もう一度実行してください。';
      exit;
    end;
  end;
end;

// Deletes a folder; what is in use is deleted at the next restart.
procedure DeleteTreeOrAtRestart(Dir: String);
var
  Rec: TFindRec;
begin
  if DelTree(Dir, True, True, True) then
    exit;
  if FindFirst(Dir + '\*', Rec) then
  try
    repeat
      if (Rec.Name <> '.') and (Rec.Name <> '..') then
        if Rec.Attributes and FILE_ATTRIBUTE_DIRECTORY <> 0 then
          DeleteTreeOrAtRestart(Dir + '\' + Rec.Name)
        else
          RestartReplace(Dir + '\' + Rec.Name, '');
    until not FindNext(Rec);
  finally
    FindClose(Rec);
  end;
  RestartReplace(Dir, '');
end;

procedure DeleteOtherVersions;
var
  Rec: TFindRec;
  App: String;
  Version: Int64;
begin
  App := ExpandConstant('{app}');
  if FindFirst(App + '\*', Rec) then
  try
    repeat
      if (Rec.Attributes and FILE_ATTRIBUTE_DIRECTORY <> 0) and
         (Rec.Name <> '{#AppVersion}') and StrToVersion(Rec.Name, Version) then
      try
        DeleteTreeOrAtRestart(App + '\' + Rec.Name);
      except
        Log('Could not delete ' + Rec.Name + ': ' + GetExceptionMessage);
      end;
    until not FindNext(Rec);
  finally
    FindClose(Rec);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  ExitCode: Integer;
begin
  if CurStep <> ssPostInstall then
    exit;
  RegisterFailed := not Exec(SetupExe, 'register', '', SW_HIDE, ewWaitUntilTerminated, ExitCode) or (ExitCode <> 0);
  if RegisterFailed then
  begin
    SuppressibleMsgBox('fluentim を入力方式として登録できませんでした。もう一度インストールしてください。', mbError, MB_OK, IDOK);
    exit;
  end;
  // As the user who started setup, not the administrator who approved it.
  if not ExecAsOriginalUser(SetupExe, 'enable', '', SW_HIDE, ewWaitUntilTerminated, ExitCode) or (ExitCode <> 0) then
    Log('enable failed: ' + IntToStr(ExitCode));
  DeleteOtherVersions;
end;

// Not 0 when the registration failed, for silent installs.
function GetCustomSetupExitCode: Integer;
begin
  Result := 0;
  if RegisterFailed then
    Result := 100;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ExitCode: Integer;
begin
  if CurUninstallStep <> usUninstall then
    exit;
  Exec(SetupExe, 'disable', '', SW_HIDE, ewWaitUntilTerminated, ExitCode);
  Exec(SetupExe, 'unregister', '', SW_HIDE, ewWaitUntilTerminated, ExitCode);
end;
