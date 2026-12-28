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
# scripts/vm/setup-check.sh と scripts/vm/edit-check.sh はこのファイルを source して使う。
#
# 環境変数:
#   FLUENTIM_VM_SSH       ssh の宛先（既定 fluentim-vm）
#   FLUENTIM_TSF_KEYS     打つキー（既定 "kyouhaiitenkidesu\n"。\n は Enter、\b は Backspace、
#                         \J・\K は Ctrl+J・Ctrl+K、\L・\R・\U・\D は矢印、\E は Escape、
#                         \Z は半角/全角、\A は US キーボードの Alt+`（スキャンコードで送る）、
#                         \Q は漢字、\M は無変換、\H は変換、\w は 2 秒待つ、
#                         \C は候補の窓の最後の行をクリック、\S は画面を screen-N.png に保存。
#                         \X はタスクバーの「あ/A」の右クリックのメニューから設定アプリを開いて閉じる
#                         （最後に置く。settings-check.sh が使う）。
#                         \J・\K・矢印・\E・\H・\C の後は候補の窓を cand_N に記録する）
#   FLUENTIM_TSF_WAIT_MS  入力方式を切り替えてから打ち始めるまでの待ち（既定 8000）
#   FLUENTIM_TSF_TARGETS  打つ先（既定 "notepad edge"。edge は新しいプロファイルの Edge で
#                         data: のページの textarea に打ち、終わるとそのプロファイルのプロセスだけを
#                         終わらせてプロファイルを消す。edgepw は同じ Edge のパスワード欄で、
#                         読み戻しは空になる）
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

# tsf_run <ローカルの作業 dir> <読み込まれるはずの DLL の名前> <notepad|edge> [打つキー] [api|start]
#   その場限りの対話型タスクで typing-spike-helper.ps1 -Mode ime を走らせて記録を出し、
#   打ち終わったことと DLL が読み込まれたことを確かめる（だめなら fail）。記録は
#   <作業 dir>/result.txt に残る。キーを省くと KEYS。start は、打つ先を起動する前に fluentim を
#   セッションの入力方式にする（打つ先は fluentim で起動する）。省くと api（起動してから切り替える）。
#   呼び出し側は spike_task_delete と spike_remote_cleanup を EXIT の trap に置くこと。
tsf_run() {
  local tmp="$1" name="$2" target="$3" keys="${4:-$KEYS}" via="${5:-api}"
  echo "$TAG: typing into $target"
  spike_ssh "if exist $RDIR\\notepad.pid del /q $RDIR\\notepad.pid $RDIR\\notepad.file" >/dev/null
  spike_ssh "if not exist $RDIR mkdir $RDIR" >/dev/null
  printf '%s' "$keys" >"$tmp/ime-keys.txt"
  scp "${SCP_OPTS[@]}" "$tmp/ime-keys.txt" "$SPIKE_DEST:${RDIR//\\//}/ime-keys.txt" </dev/null || fail "scp of the keys failed"
  local result="$tmp/result.txt"
  spike_task_run "$RDIR" "$result" -Mode ime -Target "$target" -WaitMs "$WAIT_MS" -Via "$via" || fail "$SPIKE_ERR"

  while IFS= read -r line; do
    [ -n "$line" ] && printf '%s: %s\n' "$TAG" "$line"
  done <"$result"
  local status loaded
  status="$(spike_field status "$result")"
  loaded="$(spike_field dll_loaded "$result")"
  [ "$status" = "typed" ] || fail "status $status"
  [ "$loaded" = "$name" ] || fail "$target did not load $name (dll_loaded: $loaded)"
}

# 記録の読み戻しの値から、改行の書き方（\r・\n・\t）を外した文字列。
tsf_text() {
  printf '%s' "$1" | sed 's/\\[rnt]//g'
}

# tsf_start <ローカルの作業 dir> <読み込まれるはずの DLL の名前>
#   fluentim で起動したメモ帳がオンで始まること、US キーボードの Alt+` でオフとオンが切り替わり、
#   オフにするとき打ちかけを確定することを確かめる（「今日」、改行、オフで kyou、オンで「今日」）。
tsf_start() {
  local tmp="$1" name="$2"
  tsf_run "$tmp" "$name" notepad 'kyou\w\A\w\nkyou\w\A\wkyou\n' start
  local text
  text="$(tsf_text "$(spike_field readback "$tmp/result.txt")")"
  [ "$text" = "今日kyou今日" ] || fail "started with fluentim: readback \"$text\" is not 今日kyou今日"
}

# tsf_type <ローカルの作業 dir> <読み込まれるはずの DLL の名前> <notepad|edge>
#   tsf_run で KEYS を打ち、読み戻しが空でなく ASCII の英字を含まないことを確かめる。
tsf_type() {
  local tmp="$1" name="$2" target="$3"
  tsf_run "$tmp" "$name" "$target"
  local readback text
  readback="$(spike_field readback "$tmp/result.txt")"
  # 読み戻しの改行は \r・\n と書かれている。
  text="$(tsf_text "$readback")"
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

  tsf_install "$@"

  # 5. 打つ
  local target
  for target in $TARGETS; do
    tsf_type "$tmp" "$TSF_NAME" "$target"
  done
  tsf_start "$tmp" "$TSF_NAME"
  echo "tsf-check: ok"
}

# tsf_install [.#tsf-windows の出力]
#   2〜4（ビルド、置く、登録）。登録した DLL の名前を TSF_NAME に入れる。
tsf_install() {
  # 2. ビルド
  local OUTPUT
  if [ "$#" -eq 1 ]; then
    OUTPUT="$1"
  else
    echo "$TAG: building .#tsf-windows"
    OUTPUT="$(nix build --no-link --print-out-paths .#tsf-windows)" || fail "nix build failed"
  fi
  local src_dll name dll out
  src_dll="$(find -L "$OUTPUT/bin" -maxdepth 1 -name 'fluentim-tsf-*.dll' -type f | head -n1)"
  [ -n "$src_dll" ] || fail "no DLL in $OUTPUT/bin"
  local hash
  hash="$(sha256sum "$src_dll" | cut -c1-12)"
  name="fluentim-tsf-$hash.dll"
  dll="$INSTALL\\$hash\\$name"
  echo "$TAG: dll $name"

  # 3. 置く
  local dir="$INSTALL\\$hash"
  # cmd の if は後ろの & の先まで含むので、それぞれを括弧で閉じる。
  spike_ssh "(if not exist $STAGE\\mitsume-v1-nano mkdir $STAGE\\mitsume-v1-nano) & (if not exist \"$dir\\mitsume-v1-nano\" mkdir \"$dir\\mitsume-v1-nano\")" >/dev/null ||
    fail "remote mkdir failed"
  # 同じハッシュの DLL がもう置いてあれば（読み込まれていて上書きできないことがある）そのまま使う。
  out="$(spike_ssh "if exist \"$dir\\$name\" (echo present) else (echo absent)" | tr -d '\r ')"
  if [ "$out" != present ]; then
    scp "${SCP_OPTS[@]}" "$src_dll" "$SPIKE_DEST:$STAGE_SCP/$name" </dev/null || fail "scp of the DLL failed"
    out="$(spike_ssh "move /y $STAGE\\$name \"$dir\\$name\" >nul && echo moved")"
    printf '%s\n' "$out" | grep -qx moved || fail "move into $dir failed: $out"
  fi
  local f b want have
  for f in "$OUTPUT"/bin/mitsume-v1-nano/*; do
    b="$(basename "$f")"
    want="$(stat -L -c %s "$f")"
    have="$(spike_ssh "for %I in ($STAGE\\mitsume-v1-nano\\$b) do @echo %~zI" | tr -dc '0-9')"
    if [ "$have" != "$want" ]; then
      echo "$TAG: copying mitsume-v1-nano/$b ($want bytes)"
      scp "${SCP_OPTS[@]}" "$f" "$SPIKE_DEST:$STAGE_SCP/mitsume-v1-nano/$b" </dev/null || fail "scp of $b failed"
    fi
    have="$(spike_ssh "for %I in (\"$dir\\mitsume-v1-nano\\$b\") do @echo %~zI" | tr -dc '0-9')"
    [ "$have" = "$want" ] && continue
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
  echo "$TAG: registered"
  TSF_NAME="$name"
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tsf_main "$@"
fi
