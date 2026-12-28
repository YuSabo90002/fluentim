# installer-check.ps1 — Windows のインストーラーを実際に入れて、登録と後始末を確かめる。
#
#   pwsh scripts/installer-check.ps1 -Setup <setup.exe> -Payload <windows-payload> -OldMsi <0.2.1 以前の MSI>
#
# 使い捨ての Windows（GitHub Actions の windows ランナー）で、管理者として走らせる。順に:
#   1. 入れる: ファイルが Payload と同じ、スタートメニューの設定アプリ、COM のキー、TSF のプロファイル、利用者の入力方式の一覧
#   2. ほかの版のフォルダーを置いて入れ直す: それが消え、1 と同じ状態になる
#   3. より新しい版が入っていることにして入れる: 断る
#   4. 外す: 登録とファイルが残らない
#   5. MSI を入れてから入れる: MSI が外れ、1 と同じ状態になる。最後に外す
# 打って確かめるのは scripts/vm/setup-check.sh（VM）。
param(
  [Parameter(Mandatory)] [string] $Setup,
  [Parameter(Mandatory)] [string] $Payload,
  [Parameter(Mandatory)] [string] $OldMsi
)
$ErrorActionPreference = 'Stop'

$clsid = '{8E94B71F-B0A3-4403-9E50-304EA1E45BC4}'
$profileGuid = '{7F5D71C5-964B-4342-9DD1-84D25E62765A}'
$clsidKey = "HKLM:\SOFTWARE\Classes\CLSID\$clsid"
$tipKey = "HKLM:\SOFTWARE\Microsoft\CTF\TIP\$clsid"
$userKey = 'HKCU:\Control Panel\International\User Profile'
$uninstallRoot = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
$target = Join-Path $env:ProgramFiles 'fluentim'
$Setup = (Resolve-Path $Setup).Path
$OldMsi = (Resolve-Path $OldMsi).Path
$app = (Resolve-Path (Join-Path $Payload 'app')).Path
if ((Split-Path $Setup -Leaf) -notmatch '^fluentim-(\d+\.\d+\.\d+)-x64-setup\.exe$') { throw "unexpected name: $Setup" }
$version = $Matches[1]
$log = Join-Path ([IO.Path]::GetTempPath()) 'fluentim-setup.log'

function Assert([bool] $ok, [string] $what) {
  if (-not $ok) {
    if (Test-Path $log) { Get-Content $log -Tail 80 | Write-Host }
    throw "installer-check: FAIL $what"
  }
  Write-Host "ok: $what"
}
function Run([string] $file, [string[]] $arguments) {
  (Start-Process -FilePath $file -ArgumentList $arguments -Wait -PassThru).ExitCode
}
function Install { Run $Setup @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$log`"") }
# "Installed apps" の fluentim（MSI とインストーラーのどちらも）。
function Entries {
  @(Get-ChildItem $uninstallRoot | Get-ItemProperty | Where-Object { $_.PSObject.Properties['DisplayName'] -and $_.DisplayName -eq 'fluentim' })
}
function UserHasProfile {
  $names = @(Get-Item $userKey; Get-ChildItem $userKey -Recurse) | ForEach-Object { $_.GetValueNames() }
  [bool] ($names -like "0411:$clsid$profileGuid")
}
$shortcut = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\fluentim の設定.lnk'
# WScript.Shell は名前をシステムの文字コードで扱い、英語の Windows では日本語の名前の .lnk を読めない。写して読む。
function ShortcutTarget {
  $copy = Join-Path ([IO.Path]::GetTempPath()) 'fluentim-shortcut.lnk'
  Copy-Item $shortcut $copy -Force
  (New-Object -ComObject WScript.Shell).CreateShortcut($copy).TargetPath
  Remove-Item $copy
}
function AssertInstalled([string] $when) {
  $dir = Join-Path $target $version
  Assert (Test-Path $shortcut) "${when}: the Start menu has the settings app"
  $opens = ShortcutTarget
  Assert ($opens -eq "$dir\fluentim-settings.exe") "${when}: the Start menu entry opens '$opens'"
  $server = Get-Item "$clsidKey\InprocServer32"
  Assert ($server.GetValue('') -eq "$dir\fluentim-tsf-$version.dll") "${when}: InprocServer32 is the installed DLL"
  Assert ($server.GetValue('ThreadingModel') -eq 'Apartment') "${when}: ThreadingModel"
  Assert (Test-Path "$tipKey\LanguageProfile\0x00000411\$profileGuid") "${when}: TSF profile"
  Assert (UserHasProfile) "${when}: the user's input methods have fluentim"
  $want = Get-ChildItem $app -Recurse -File | ForEach-Object { "$([IO.Path]::GetRelativePath($app, $_.FullName)) $((Get-FileHash $_.FullName).Hash)" }
  $have = Get-ChildItem $dir -Recurse -File | ForEach-Object { "$([IO.Path]::GetRelativePath($dir, $_.FullName)) $((Get-FileHash $_.FullName).Hash)" }
  Assert (-not (Compare-Object $want $have)) "${when}: the installed files are the payload"
  $entries = Entries
  Assert ($entries.Count -eq 1 -and $entries[0].DisplayVersion -eq $version -and $entries[0].PSChildName -like '*_is1') "${when}: one entry in Installed apps, $version"
}
function Uninstall([string] $when) {
  $exe = (Entries)[0].UninstallString.Trim('"')
  $code = Run $exe @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')
  Assert ($code -eq 0) "${when}: uninstall exit $code"
  # 外すプログラム自身のファイルは、終わった少し後に消える。
  for ($i = 0; $i -lt 30 -and (Test-Path $target); $i++) { Start-Sleep 1 }
  Assert (-not (Test-Path $clsidKey)) "${when}: COM class removed"
  Assert (-not (Test-Path $tipKey)) "${when}: TSF registration removed"
  Assert (-not (UserHasProfile)) "${when}: removed from the user's input methods"
  Assert ((Entries).Count -eq 0) "${when}: no entry in Installed apps"
  Assert (-not (Test-Path $shortcut)) "${when}: the Start menu entry removed"
  if (Test-Path $target) { Get-ChildItem $target -Recurse | ForEach-Object { Write-Host "left: $($_.FullName)" } }
  Assert (-not (Test-Path $target)) "${when}: $target removed"
}

Assert ((Entries).Count -eq 0) 'fluentim is not installed at the start'

$code = Install
Assert ($code -eq 0) "install exit $code"
AssertInstalled 'install'

$other = Join-Path $target '0.0.1\mitsume-v1-nano'
New-Item -ItemType Directory $other | Out-Null
Set-Content (Join-Path $other 'config.json') 'old'
$code = Install
Assert ($code -eq 0) "reinstall exit $code"
AssertInstalled 'reinstall'
Assert (-not (Test-Path (Join-Path $target '0.0.1'))) 'reinstall: the folder of the other version is deleted'

$entry = Join-Path $uninstallRoot (Entries)[0].PSChildName
Set-ItemProperty $entry DisplayVersion '99.0.0'
$code = Install
Set-ItemProperty $entry DisplayVersion $version
Assert ($code -ne 0) "refuses to replace a newer version (exit $code)"
Uninstall 'uninstall'

$code = Run 'msiexec.exe' @('/i', "`"$OldMsi`"", '/qn', '/norestart')
Assert ($code -eq 0) "MSI install exit $code"
Assert ((Entries).Count -eq 1) 'the MSI is installed'
$code = Install
Assert ($code -eq 0) "install over the MSI exit $code"
AssertInstalled 'over the MSI'
Assert (-not (Test-Path (Join-Path $target 'fluentim-setup.exe'))) 'over the MSI: the files of the MSI are gone'
Uninstall 'uninstall after the MSI'
Write-Host 'installer-check: ok'
