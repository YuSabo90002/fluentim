#!/usr/bin/env bash
# Windows 版の文字入力サービス（docs/windows-plan.md の M003）を VM に入れ、Notepad で打って確かめる。
#
#   bash scripts/vm/tsf-check.sh [.#tsf-windows の出力。既定は nix build で作る]
#     リポジトリのルートで走らせる。順に:
#     1. scripts/vm/preflight.sh（失敗したら止まる。VM へ何も写さない）
#     2. .#tsf-windows を nix build --no-link で作る（引数があればそれを使う）
#     3. DLL の中身のハッシュ（sha256 の先頭 12 文字）ごとのフォルダー
#        C:\Program Files\fluentim-dev\<hash>\ に fluentim-tsf-<hash>.dll と mitsume-v1-nano を置く。
#        TSF はセッションの多くのプロセス（explorer など）に DLL を読み込み、エンジンは辞書を
#        開いたままにするので、読み込まれている古い DLL と辞書には触らない。辞書とモデルは
#        VM の %USERPROFILE%\fluentim-dev\tsf\mitsume-v1-nano に一度だけ写し、そこから写す。
#     4. regsvr32 /s で登録し（HKLM の COM・プロファイル・分類）、rundll32 <dll>,FluentimEnable で
#        利用者の入力方式に足す。使っていない古い DLL は消せたら消す。
#     5. typing-spike-helper.ps1 -Mode ime をその場限りの対話型タスクで走らせる: 自分で開いた
#        Notepad（と Edge）で fluentim をセッションの入力方式にし、エンジンを待ち、キーを
#        SendInput で打ち、UI Automation で読み戻し、保存せずに閉じ、入力方式を元に戻す。
#
# 結果: 読み戻しが空でなく ASCII の英字を含まなければ tsf-check: ok と記録の項目を出し、0。
#       それ以外は tsf-check: FAIL <理由>、1。
#
# scripts/vm/msi-check.sh はこのファイルを source して tsf_type を使う。
#
# 環境変数:
#   FLUENTIM_VM_SSH       ssh の宛先（既定 fluentim-vm）
#   FLUENTIM_TSF_KEYS     打つキー（既定 "kyouhaiitenkidesu\n"。\n は Enter、\b は Backspace）
#   FLUENTIM_TSF_WAIT_MS  入力方式を切り替えてから打ち始めるまでの待ち（既定 8000）
#   FLUENTIM_TSF_TARGETS  打つ先（既定 "notepad edge"。edge は新しいプロファイルの Edge で
#                         data: のページの textarea に打ち、終わるとそのプロファイルのプロセスだけを
#                         終わらせてプロファイルを消す）
#   FLUENTIM_TYPING_SPIKE_TIMEOUT  結果を待つ秒数（既定 120）
set -uo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=typing-spike.sh
. "$HERE/typing-spike.sh"

KEYS="${FLUENTIM_TSF_KEYS:-kyouhaiitenkidesu\\n}"
WAIT_MS="${FLUENTIM_TSF_WAIT_MS:-8000}"
INSTALL='C:\Program Files\fluentim-dev'
STAGE='fluentim-dev\tsf'        # 利用者のプロファイルの下（cmd.exe 向け）
STAGE_SCP='fluentim-dev/tsf'
RDIR='fluentim-dev\tsf-check'
SCP_OPTS=(-q -o BatchMode=yes -o PasswordAuthentication=no -o LogLevel=ERROR)
TAG="${TAG:-tsf-check}"
TARGETS="${FLUENTIM_TSF_TARGETS:-notepad edge}"

fail() {
  echo "$TAG: FAIL $*"
  exit 1
}

# tsf_type <ローカルの作業 dir> <読み込まれるはずの DLL の名前> <notepad|edge>
#   その場限りの対話型タスクで typing-spike-helper.ps1 -Mode ime を走らせ、記録を出し、
#   読み戻しが空でなく ASCII の英字を含まないことを確かめる（だめなら fail）。
#   呼び出し側は spike_task_delete と spike_remote_cleanup を EXIT の trap に置くこと。
tsf_type() {
  local tmp="$1" name="$2" target="$3"
  echo "$TAG: typing into $target"
  spike_ssh "if exist $RDIR\\notepad.pid del /q $RDIR\\notepad.pid $RDIR\\notepad.file" >/dev/null
  spike_ssh "if not exist $RDIR mkdir $RDIR" >/dev/null
  printf '%s' "$KEYS" >"$tmp/ime-keys.txt"
  scp "${SCP_OPTS[@]}" "$tmp/ime-keys.txt" "$SPIKE_DEST:${RDIR//\\//}/ime-keys.txt" </dev/null || fail "scp of the keys failed"
  local result="$tmp/result.txt"
  spike_task_run "$RDIR" "$result" -Mode ime -Target "$target" -WaitMs "$WAIT_MS" || fail "$SPIKE_ERR"

  while IFS= read -r line; do
    [ -n "$line" ] && printf '%s: %s\n' "$TAG" "$line"
  done <"$result"
  local status readback loaded text
  status="$(spike_field status "$result")"
  readback="$(spike_field readback "$result")"
  loaded="$(spike_field dll_loaded "$result")"
  [ "$status" = "typed" ] || fail "status $status"
  [ "$loaded" = "$name" ] || fail "$target did not load $name (dll_loaded: $loaded)"
  # 読み戻しの改行は \r・\n と書かれている。
  text="$(printf '%s' "$readback" | sed 's/\\[rnt]//g')"
  [ -n "$text" ] || fail "empty readback"
  if printf '%s' "$text" | grep -q '[A-Za-z]'; then
    fail "readback \"$readback\" still has ASCII letters"
  fi
}

# 台本が時間切れなどで閉じられなかった Edge（notepad.file に記録した自分のプロファイルの
# プロセスだけ）を終わらせ、プロファイルを消す。
tsf_edge_cleanup() {
  local rdir="${SPIKE_RDIR:-}"
  [ -n "$rdir" ] || return 0
  local profile
  profile="$(spike_ssh "if exist $rdir\\notepad.file type $rdir\\notepad.file")"
  case "$profile" in
    *\\fluentim-edge-*) ;;
    *) return 0 ;;
  esac
  spike_ssh "powershell -NoProfile -Command \"Get-CimInstance Win32_Process | Where-Object { \$_.Name -eq 'msedge.exe' -and \$_.CommandLine -like '*$profile*' } | ForEach-Object { Stop-Process -Id \$_.ProcessId -Force }; Start-Sleep 1; Remove-Item -LiteralPath '$profile' -Recurse -Force -ErrorAction SilentlyContinue\"" >/dev/null 2>&1
  spike_ssh "del /q $rdir\\notepad.pid $rdir\\notepad.file 2>nul" >/dev/null
}

# 前の段の終わり方によらず、VM の作業 dir とタスクを片付ける。
tsf_traps() {
  SPIKE_TASK=""
  SPIKE_RDIR=""
  trap 'spike_task_delete; tsf_edge_cleanup; spike_remote_cleanup; rm -rf "$tmp"' EXIT
  trap 'exit 130' INT TERM HUP
}

tsf_preflight() {
  if ! bash scripts/vm/preflight.sh >"$tmp/preflight.log" 2>&1; then
    sed "s/^/$TAG: /" "$tmp/preflight.log"
    fail "preflight failed (nothing copied)"
  fi
}

tsf_main() {
  cd "$HERE/../.." || exit 1
  if [ "$#" -gt 1 ]; then
    echo "usage: tsf-check.sh [TSF_WINDOWS_OUTPUT]" >&2
    exit 2
  fi
  tmp="$(mktemp -d)"
  tsf_traps

  # 1. preflight
  tsf_preflight

  # 2. ビルド
  local OUTPUT
  if [ "$#" -eq 1 ]; then
    OUTPUT="$1"
  else
    echo "tsf-check: building .#tsf-windows"
    OUTPUT="$(nix build --no-link --print-out-paths .#tsf-windows)" || fail "nix build failed"
  fi
  local src_dll name dll out
  src_dll="$(find -L "$OUTPUT/bin" -maxdepth 1 -name 'fluentim-tsf-*.dll' -type f | head -n1)"
  [ -n "$src_dll" ] || fail "no DLL in $OUTPUT/bin"
  local hash
  hash="$(sha256sum "$src_dll" | cut -c1-12)"
  name="fluentim-tsf-$hash.dll"
  dll="$INSTALL\\$hash\\$name"
  echo "tsf-check: dll $name"

  # 3. 置く
  local dir="$INSTALL\\$hash"
  # cmd の if は後ろの & の先まで含むので、それぞれを括弧で閉じる。
  spike_ssh "(if not exist $STAGE\\mitsume-v1-nano mkdir $STAGE\\mitsume-v1-nano) & (if not exist \"$dir\\mitsume-v1-nano\" mkdir \"$dir\\mitsume-v1-nano\")" >/dev/null ||
    fail "remote mkdir failed"
  scp "${SCP_OPTS[@]}" "$src_dll" "$SPIKE_DEST:$STAGE_SCP/$name" </dev/null || fail "scp of the DLL failed"
  out="$(spike_ssh "move /y $STAGE\\$name \"$dir\\$name\" >nul && echo moved")"
  printf '%s\n' "$out" | grep -qx moved || fail "move into $dir failed: $out"
  local f b want have
  for f in "$OUTPUT"/bin/mitsume-v1-nano/*; do
    b="$(basename "$f")"
    want="$(stat -L -c %s "$f")"
    have="$(spike_ssh "for %I in ($STAGE\\mitsume-v1-nano\\$b) do @echo %~zI" | tr -dc '0-9')"
    if [ "$have" != "$want" ]; then
      echo "$TAG: copying mitsume-v1-nano/$b ($want bytes)"
      scp "${SCP_OPTS[@]}" "$f" "$SPIKE_DEST:$STAGE_SCP/mitsume-v1-nano/$b" </dev/null || fail "scp of $b failed"
    fi
    out="$(spike_ssh "copy /y $STAGE\\mitsume-v1-nano\\$b \"$dir\\mitsume-v1-nano\\$b\" >nul && echo copied")"
    printf '%s\n' "$out" | grep -qx copied || fail "copy of $b failed: $out"
  done

  # 4. 登録
  out="$(spike_ssh "regsvr32 /s \"$dll\" && echo registered")"
  printf '%s\n' "$out" | grep -qx registered || fail "regsvr32 failed: $out"
  out="$(spike_ssh "rundll32 \"$dll\",FluentimEnable && echo enabled")"
  printf '%s\n' "$out" | grep -qx enabled || fail "FluentimEnable failed: $out"
  # 古いフォルダーは消せるだけ消す（使用中のファイルは残り、使われなくなってから消える）。
  spike_ssh "for /d %d in (\"$INSTALL\\*\") do @if /i not \"%~nxd\"==\"$hash\" rmdir /s /q \"%d\" 2>nul" >/dev/null
  spike_ssh "del /q \"$INSTALL\\fluentim-tsf-*.dll\" 2>nul" >/dev/null
  echo "tsf-check: registered"

  # 5. 打つ
  local target
  for target in $TARGETS; do
    tsf_type "$tmp" "$name" "$target"
  done
  echo "tsf-check: ok"
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tsf_main "$@"
fi
