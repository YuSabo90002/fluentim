#!/usr/bin/env bash
# Windows 版のインストーラー（docs/windows-plan.md の M003）を VM で入れ、打ち、外して確かめる。
#
#   bash scripts/vm/msi-check.sh [.#msi-windows の出力。既定は nix build で作る]
#     リポジトリのルートで走らせる。順に:
#     1. scripts/vm/preflight.sh（失敗したら止まる）
#     2. .#msi-windows を nix build --no-link で作る（引数があればそれを使う）
#     3. 開発用の登録（scripts/vm/tsf-check.sh が C:\Program Files\fluentim-dev に置いたもの）を
#        外す: FluentimDisable、regsvr32 /u、フォルダーを消す（使用中のファイルは残り、使われなく
#        なってから消える）
#     4. msiexec /i /qn で入れる（記録は VM の %USERPROFILE%\fluentim-dev\msi\install.log）
#     5. 入ったことを確かめる: ファイル、COM のキー（InprocServer32 が入れた DLL）、
#        TSF のプロファイル、利用者の入力方式の一覧
#     6. tsf-check.sh の tsf_type で Notepad と Edge に打つ（読み戻しが日本語になること）。
#        tsf_start で、fluentim で起動したメモ帳がオンで始まり、Alt+` で切り替わることを確かめる
#     7. msiexec /x /qn で外し（uninstall.log）、COM のキー・プロファイル・利用者の一覧から
#        消えたことを確かめる。フォルダーが残ればそのファイルを出す（使用中の DLL は再起動で消える）
#
# 結果: msi-check: ok、0。だめなら msi-check: FAIL <理由>（msiexec の記録の末尾も出す）、1。
# 環境変数は tsf-check.sh と同じ（FLUENTIM_VM_SSH、FLUENTIM_TSF_KEYS、FLUENTIM_TSF_WAIT_MS、
# FLUENTIM_TSF_TARGETS）。
set -uo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TAG=msi-check
# shellcheck source=tsf-check.sh
. "$HERE/tsf-check.sh"

CLSID='{8E94B71F-B0A3-4403-9E50-304EA1E45BC4}'
PROFILE='{7F5D71C5-964B-4342-9DD1-84D25E62765A}'
TARGET='C:\Program Files\fluentim'
MSTAGE='fluentim-dev\msi'
MSTAGE_SCP='fluentim-dev/msi'
CLSID_KEY="HKLM\\SOFTWARE\\Classes\\CLSID\\$CLSID"
TIP_KEY="HKLM\\SOFTWARE\\Microsoft\\CTF\\TIP\\$CLSID"
USER_KEY='HKCU\Control Panel\International\User Profile'

# msiexec の記録（UTF-16）の末尾を出す。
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

msi_main() {
  cd "$HERE/../.." || exit 1
  if [ "$#" -gt 1 ]; then
    echo "usage: msi-check.sh [MSI_WINDOWS_OUTPUT]" >&2
    exit 2
  fi
  tmp="$(mktemp -d)"
  tsf_traps
  tsf_preflight

  local OUTPUT msi msi_name version dll out code
  if [ "$#" -eq 1 ]; then
    OUTPUT="$1"
  else
    echo "$TAG: building .#msi-windows"
    OUTPUT="$(nix build --no-link --print-out-paths .#msi-windows)" || fail "nix build failed"
  fi
  msi="$(find -L "$OUTPUT" -maxdepth 1 -name 'fluentim-*-x64.msi' -type f | head -n1)"
  [ -n "$msi" ] || fail "no MSI in $OUTPUT"
  msi_name="$(basename "$msi")"
  version="${msi_name#fluentim-}"
  version="${version%-x64.msi}"
  dll="fluentim-tsf-$version.dll"
  echo "$TAG: msi $msi_name"

  # 3. 開発用の登録を外す
  out="$(spike_ssh "if exist \"$INSTALL\" (for /r \"$INSTALL\" %f in (fluentim-tsf-*.dll) do @(rundll32 \"%f\",FluentimDisable & regsvr32 /u /s \"%f\" & echo removed %~nxf)) & if exist \"$INSTALL\" rmdir /s /q \"$INSTALL\" 2>nul")"
  [ -n "$out" ] && printf '%s\n' "$out" | sed "s/^/$TAG: dev: /"

  # 4. 入れる
  spike_ssh "if not exist $MSTAGE mkdir $MSTAGE & del /q $MSTAGE\\*.log 2>nul" >/dev/null
  scp "${SCP_OPTS[@]}" "$msi" "$SPIKE_DEST:$MSTAGE_SCP/$msi_name" </dev/null || fail "scp of the MSI failed"
  code="$(spike_ssh "start \"\" /wait msiexec /i %USERPROFILE%\\$MSTAGE\\$msi_name /qn /norestart /l*v %USERPROFILE%\\$MSTAGE\\install.log & call echo %^ERRORLEVEL%" | tr -dc '0-9')"
  echo "$TAG: install exit $code"
  if [ "$code" != 0 ] && [ "$code" != 3010 ]; then
    show_log install.log
    fail "msiexec /i exited $code"
  fi

  # 5. 入ったこと
  out="$(spike_ssh "reg query \"$CLSID_KEY\\InprocServer32\" /ve")"
  printf '%s\n' "$out" | grep -qF "$TARGET\\$dll" || fail "InprocServer32 is not $TARGET\\$dll: $out"
  [ "$(key_state "$TIP_KEY\\LanguageProfile\\0x00000411\\$PROFILE")" = present ] || { show_log install.log; fail "no TSF profile"; }
  [ "$(user_state)" = present ] || { show_log install.log; fail "fluentim is not in the user's input methods"; }
  out="$(spike_ssh "dir /b /s \"$TARGET\"")"
  printf '%s\n' "$out" | sed "s/^/$TAG: file: /"
  for f in "$dll" fluentim-setup.exe 'mitsume-v1-nano\lexicon.dict' 'licenses\ggml.txt'; do
    printf '%s\n' "$out" | grep -qiF "$TARGET\\$f" || fail "missing $TARGET\\$f"
  done
  echo "$TAG: installed"

  # 6. 打つ
  local target
  for target in $TARGETS; do
    tsf_type "$tmp" "$dll" "$target"
  done
  tsf_start "$tmp" "$dll"

  # 7. 外す
  code="$(spike_ssh "start \"\" /wait msiexec /x %USERPROFILE%\\$MSTAGE\\$msi_name /qn /norestart /l*v %USERPROFILE%\\$MSTAGE\\uninstall.log & call echo %^ERRORLEVEL%" | tr -dc '0-9')"
  echo "$TAG: uninstall exit $code"
  if [ "$code" != 0 ] && [ "$code" != 3010 ]; then
    show_log uninstall.log
    fail "msiexec /x exited $code"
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
  spike_ssh "del /q $MSTAGE\\$msi_name 2>nul" >/dev/null
  echo "$TAG: ok"
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  msi_main "$@"
fi
