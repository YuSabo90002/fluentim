#!/usr/bin/env bash
# Windows 版のインストーラー（installer/fluentim.iss）を VM で入れ、打ち、外して確かめる。
#
#   bash scripts/vm/setup-check.sh <fluentim-<版>-x64-setup.exe>
#     setup.exe は GitHub Actions（.github/workflows/release.yml）が作る。下書きの Release か
#     Actions の成果物 dist-windows からダウンロードしておく（docs/release.md）。
#     リポジトリのルートで走らせる。順に:
#     1. scripts/vm/preflight.sh（失敗したら止まる）
#     2. 開発用の登録（scripts/vm/tsf-check.sh が C:\Program Files\fluentim-dev に置いたもの）を
#        外す: FluentimDisable、regsvr32 /u、フォルダーを消す（使用中のファイルは残り、使われなく
#        なってから消える）
#     3. setup.exe /VERYSILENT で入れる（記録は VM の %USERPROFILE%\fluentim-dev\setup\install.log）。
#        前の版（MSI でも）が入っていれば、その上から入る
#     4. 入ったことを確かめる: ファイル、COM のキー（InprocServer32 が入れた DLL）、
#        TSF のプロファイル、利用者の入力方式の一覧
#     5. tsf-check.sh の tsf_type で Notepad と Edge に打つ（読み戻しが日本語になること）。
#        tsf_start で、fluentim で起動したメモ帳がオンで始まり、Alt+` で切り替わることを確かめる
#     6. unins000.exe /VERYSILENT で外し（uninstall.log）、COM のキー・プロファイル・利用者の一覧から
#        消えたことを確かめる。フォルダーが残ればそのファイルを出す（使用中の DLL は再起動で消える）
#
# 結果: setup-check: ok、0。だめなら setup-check: FAIL <理由>（記録の末尾も出す）、1。
# 環境変数は tsf-check.sh と同じ（FLUENTIM_VM_SSH、FLUENTIM_TSF_KEYS、FLUENTIM_TSF_WAIT_MS、
# FLUENTIM_TSF_TARGETS）。
set -uo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TAG=setup-check
# shellcheck source=tsf-check.sh
. "$HERE/tsf-check.sh"

CLSID='{8E94B71F-B0A3-4403-9E50-304EA1E45BC4}'
PROFILE='{7F5D71C5-964B-4342-9DD1-84D25E62765A}'
TARGET='C:\Program Files\fluentim'
MSTAGE='fluentim-dev\setup'
MSTAGE_SCP='fluentim-dev/setup'
CLSID_KEY="HKLM\\SOFTWARE\\Classes\\CLSID\\$CLSID"
TIP_KEY="HKLM\\SOFTWARE\\Microsoft\\CTF\\TIP\\$CLSID"
USER_KEY='HKCU\Control Panel\International\User Profile'

# インストーラーの記録の末尾を出す。
show_log() {
  spike_ssh "powershell -NoProfile -Command \"Get-Content -Tail 40 \$env:USERPROFILE\\$MSTAGE\\$1\"" | sed "s/^/$TAG: $1: /"
}

# 鍵があれば present、なければ absent。
key_state() {
  spike_ssh "reg query \"$1\" >nul 2>&1 && echo present || echo absent" | tr -d ' '
}

# 利用者の入力方式の一覧に fluentim があれば present。
user_state() {
  spike_ssh "reg query \"$USER_KEY\" /s | findstr /i /c:\"0411:$CLSID$PROFILE\" >nul && echo present || echo absent" | tr -d ' '
}

setup_main() {
  if [ "$#" -ne 1 ] || [ ! -f "$1" ]; then
    echo "usage: setup-check.sh FLUENTIM_SETUP_EXE" >&2
    exit 2
  fi
  local setup setup_name version dir dll out code target f
  setup="$1"
  setup_name="$(basename "$setup")"
  version="${setup_name#fluentim-}"
  version="${version%-x64-setup.exe}"
  [ "$setup_name" = "fluentim-$version-x64-setup.exe" ] || { echo "$TAG: unexpected name: $setup_name" >&2; exit 2; }
  dir="$TARGET\\$version"
  dll="fluentim-tsf-$version.dll"
  setup="$(realpath "$setup")"
  cd "$HERE/../.." || exit 1
  tmp="$(mktemp -d)"
  tsf_traps
  tsf_preflight
  echo "$TAG: $setup_name"

  # 2. 開発用の登録を外す
  out="$(spike_ssh "if exist \"$INSTALL\" (for /r \"$INSTALL\" %f in (fluentim-tsf-*.dll) do @(rundll32 \"%f\",FluentimDisable & regsvr32 /u /s \"%f\" & echo removed %~nxf)) & if exist \"$INSTALL\" rmdir /s /q \"$INSTALL\" 2>nul")"
  [ -n "$out" ] && printf '%s\n' "$out" | sed "s/^/$TAG: dev: /"

  # 3. 入れる
  spike_ssh "if not exist $MSTAGE mkdir $MSTAGE & del /q $MSTAGE\\*.log 2>nul" >/dev/null
  scp "${SCP_OPTS[@]}" "$setup" "$SPIKE_DEST:$MSTAGE_SCP/$setup_name" </dev/null || fail "scp of setup.exe failed"
  code="$(spike_ssh "start \"\" /wait %USERPROFILE%\\$MSTAGE\\$setup_name /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=%USERPROFILE%\\$MSTAGE\\install.log & call echo %^ERRORLEVEL%" | tr -dc '0-9')"
  echo "$TAG: install exit $code"
  if [ "$code" != 0 ]; then
    show_log install.log
    fail "setup.exe exited $code"
  fi

  # 4. 入ったこと
  out="$(spike_ssh "reg query \"$CLSID_KEY\\InprocServer32\" /ve")"
  printf '%s\n' "$out" | grep -qF "$dir\\$dll" || fail "InprocServer32 is not $dir\\$dll: $out"
  [ "$(key_state "$TIP_KEY\\LanguageProfile\\0x00000411\\$PROFILE")" = present ] || { show_log install.log; fail "no TSF profile"; }
  [ "$(user_state)" = present ] || { show_log install.log; fail "fluentim is not in the user's input methods"; }
  out="$(spike_ssh "dir /b /s \"$TARGET\"")"
  printf '%s\n' "$out" | sed "s/^/$TAG: file: /"
  for f in "$dll" fluentim-setup.exe 'mitsume-v1-nano\lexicon.dict' 'licenses\ggml.txt'; do
    printf '%s\n' "$out" | grep -qiF "$dir\\$f" || fail "missing $dir\\$f"
  done
  echo "$TAG: installed"

  # 5. 打つ
  for target in $TARGETS; do
    tsf_type "$tmp" "$dll" "$target"
  done
  tsf_start "$tmp" "$dll"

  # 6. 外す
  # アンインストーラーは、終了コードを返したあとに自分のファイルとフォルダーを消す。SSH を閉じると
  # そこで止められるので、少し待ってから閉じる。
  code="$(spike_ssh "start \"\" /wait \"$TARGET\\unins000.exe\" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=%USERPROFILE%\\$MSTAGE\\uninstall.log & call echo %^ERRORLEVEL% & ping -n 9 127.0.0.1 >nul" | tr -dc '0-9')"
  echo "$TAG: uninstall exit $code"
  if [ "$code" != 0 ]; then
    show_log uninstall.log
    fail "unins000.exe exited $code"
  fi
  [ "$(key_state "$CLSID_KEY")" = absent ] || fail "COM class left after uninstall"
  [ "$(key_state "$TIP_KEY")" = absent ] || fail "TSF registration left after uninstall"
  [ "$(user_state)" = absent ] || fail "fluentim left in the user's input methods"
  out="$(spike_ssh "if exist \"$TARGET\" (dir /b /s \"$TARGET\") else (echo gone)")"
  if [ "$out" = gone ]; then
    echo "$TAG: $TARGET removed"
  else
    printf '%s\n' "$out" | sed "s/^/$TAG: left (in use, removed at restart): /"
  fi
  spike_ssh "del /q $MSTAGE\\$setup_name 2>nul" >/dev/null
  echo "$TAG: ok"
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  setup_main "$@"
fi
