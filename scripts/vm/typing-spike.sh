#!/usr/bin/env bash
# 打鍵経路の試作（Linux から SSH で VM の Notepad に本物の仮想キーで打ち、UI Automation で読み戻す）。
#
# 流れ:
#   1. scripts/vm/preflight.sh を走らせ、失敗なら止まる。
#   2. 補助の台本 scripts/vm/typing-spike-helper.ps1 を VM の利用者のプロファイルの
#      fluentim-dev\typing-spike\ に写す。
#   3. その場限りの対話型スケジュールタスクを作る（名前は fluentim-typing-spike-<乱数>、
#      /it・/ru はログオン中の利用者・パスワードは渡さない・一度だけの起動時刻は今日の 0:00 で
#      もう過ぎているので自分では二度と動かない）。schtasks /run で起こす。
#   4. 結果のファイルを SSH で待ち（既定 120 秒）、写し戻す。
#   5. どの終わり方（成功・失敗・時間切れ・割り込み）でも、タスクを消し、補助の Notepad が
#      残っていれば終わらせ、VM の台本と結果のファイルを消す（trap）。
#
# 出力: 成功なら `typing-spike: readback "fluentim 123"` と記録した項目を
# `typing-spike: <項目>: <値>` で出し、0 で終わる。それ以外は
# `typing-spike: FAIL <理由>` を出して 1 で終わる。
#
# リポジトリのルートから引数なしで実行する:
#   bash scripts/vm/typing-spike.sh
# 環境変数:
#   FLUENTIM_VM_SSH                 ssh の宛先（既定 fluentim-vm）
#   FLUENTIM_TYPING_SPIKE_TIMEOUT   結果を待つ秒数（既定 120）
#
# scripts/tests/typing-spike-cleanup-test.sh はこのファイルを source して spike_* 関数を使う。
# 秘密（パスワード）は扱わない。schtasks にパスワードの引数は渡さない。
set -uo pipefail

SPIKE_DEST="${FLUENTIM_VM_SSH:-fluentim-vm}"
SPIKE_TIMEOUT="${FLUENTIM_TYPING_SPIKE_TIMEOUT:-120}"
SPIKE_PREFIX="fluentim-typing-spike-"
SPIKE_SSH_OPTS=(-n -o BatchMode=yes -o PasswordAuthentication=no -o KbdInteractiveAuthentication=no -o ConnectTimeout=10 -o LogLevel=ERROR)
SPIKE_HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# VM の cmd.exe でコマンドを走らせ、出力を UTF-8・LF にして返す。
spike_ssh() {
  ssh "${SPIKE_SSH_OPTS[@]}" "$SPIKE_DEST" "$1" 2>&1 | iconv -f CP932 -t UTF-8 -c | tr -d '\r'
  return "${PIPESTATUS[0]}"
}

# spike_task_run <リモートの dir（プロファイルからの相対、\ 区切り）> <ローカルの結果ファイル> [台本の引数...]
#   台本を dir に写し、その場限りの対話型タスクで走らせ、結果を写し戻し、タスクを消す。
#   失敗なら理由を SPIKE_ERR に置いて 1 を返す。サブシェルで呼ばないこと（タスクを呼び出し側の
#   trap でも消せるよう、SPIKE_TASK・SPIKE_RDIR に名前を置く）。
spike_task_run() {
  local rdir="$1" local_result="$2"
  shift 2
  local rdir_fwd="${rdir//\\//}"
  SPIKE_TASK="${SPIKE_PREFIX}$(od -An -N6 -tx1 /dev/urandom | tr -d ' \n')"
  SPIKE_RDIR="$rdir"

  SPIKE_ERR=""
  spike_ssh "if not exist $rdir mkdir $rdir" >/dev/null || { SPIKE_ERR="remote mkdir failed"; return 1; }
  spike_ssh "del /q $rdir\\result.txt $rdir\\result.tmp 2>nul" >/dev/null
  if ! scp -q -o BatchMode=yes -o PasswordAuthentication=no -o LogLevel=ERROR \
      "$SPIKE_HERE/typing-spike-helper.ps1" "$SPIKE_DEST:$rdir_fwd/typing-spike-helper.ps1" </dev/null; then
    SPIKE_ERR="scp of the helper failed"
    return 1
  fi

  local tr="powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File %USERPROFILE%\\$rdir\\typing-spike-helper.ps1 $*"
  local out
  if [ "${#tr}" -gt 261 ]; then
    SPIKE_ERR="task command longer than schtasks allows (${#tr} > 261 characters)"
    return 1
  fi
  # /it: ログオン中の利用者のセッションでだけ動く。パスワードは渡さない（保存されない）。
  # /sc once /st 00:00: 今日の 0:00（もう過ぎた）に一度だけ。自分では起動しない。
  out="$(spike_ssh "schtasks /create /tn $SPIKE_TASK /tr \"$tr\" /sc once /st 00:00 /ru %COMPUTERNAME%\\%USERNAME% /it /f")"
  if ! printf '%s\n' "$out" | grep -q "$SPIKE_TASK"; then
    SPIKE_ERR="schtasks /create failed: $(printf '%s' "$out" | tr '\n' ' ')"
    return 1
  fi
  out="$(spike_ssh "schtasks /run /tn $SPIKE_TASK")" || { SPIKE_ERR="schtasks /run failed: $(printf '%s' "$out" | tr '\n' ' ')"; return 1; }

  local waited=0
  while [ "$waited" -lt "$SPIKE_TIMEOUT" ]; do
    if spike_ssh "if exist $rdir\\result.txt (echo present) else (echo absent)" | grep -qx present; then
      break
    fi
    sleep 2
    waited=$((waited + 2))
  done
  if [ "$waited" -ge "$SPIKE_TIMEOUT" ]; then
    SPIKE_ERR="timeout: no result after ${SPIKE_TIMEOUT}s"
    return 1
  fi
  if ! scp -q -o BatchMode=yes -o PasswordAuthentication=no -o LogLevel=ERROR \
      "$SPIKE_DEST:$rdir_fwd/result.txt" "$local_result" </dev/null; then
    SPIKE_ERR="scp of the result failed"
    return 1
  fi
  spike_task_delete
  return 0
}

# タスクを止めて消す。名前の分からないものには触らない。
spike_task_delete() {
  if [ -n "${SPIKE_TASK:-}" ]; then
    spike_ssh "schtasks /end /tn $SPIKE_TASK" >/dev/null 2>&1
    spike_ssh "schtasks /delete /tn $SPIKE_TASK /f" >/dev/null 2>&1
    SPIKE_TASK=""
  fi
}

# 台本が開いたままの Notepad（notepad.pid に記録したもの）を終わらせ、リモートの dir を消す。
spike_remote_cleanup() {
  local rdir="${SPIKE_RDIR:-}"
  [ -n "$rdir" ] || return 0
  local pid
  pid="$(spike_ssh "if exist $rdir\\notepad.pid type $rdir\\notepad.pid" | tr -dc '0-9')"
  if [ -n "$pid" ]; then
    spike_ssh "taskkill /f /fi \"PID eq $pid\" /fi \"IMAGENAME eq notepad.exe\"" >/dev/null 2>&1
  fi
  spike_ssh "if exist $rdir rmdir /s /q $rdir" >/dev/null 2>&1
  SPIKE_RDIR=""
}

# 結果ファイルから項目の値を取り出す（同じ項目が何度もあれば最後のもの）。
spike_field() {
  awk -v k="$1: " 'index($0, k) == 1 { v = substr($0, length(k) + 1); found = 1 } END { if (found) print v }' "$2"
}

spike_main() {
  cd "$SPIKE_HERE/../.." || exit 1
  local tmp result
  tmp="$(mktemp -d)"
  result="$tmp/result.txt"
  SPIKE_TASK=""
  SPIKE_RDIR=""
  trap 'spike_task_delete; spike_remote_cleanup; rm -rf "$tmp"' EXIT
  trap 'exit 130' INT TERM HUP

  if ! bash scripts/vm/preflight.sh >"$tmp/preflight.log" 2>&1; then
    sed 's/^/typing-spike: /' "$tmp/preflight.log"
    echo "typing-spike: FAIL preflight failed (owner must start the VM with docs/windows-vm.md applied)"
    exit 1
  fi

  # 前の実行が強制終了で残した記録は使わない。
  spike_ssh 'if exist fluentim-dev\typing-spike\notepad.pid del /q fluentim-dev\typing-spike\notepad.pid fluentim-dev\typing-spike\notepad.file' >/dev/null
  if ! spike_task_run 'fluentim-dev\typing-spike' "$result" -Mode spike; then
    echo "typing-spike: FAIL $SPIKE_ERR"
    exit 1
  fi

  local status readback
  status="$(spike_field status "$result")"
  readback="$(spike_field readback "$result")"
  if [ "$status" = "ok" ] && [ "$readback" = "fluentim 123" ]; then
    echo "typing-spike: readback \"$readback\""
  fi
  while IFS= read -r line; do
    [ -n "$line" ] && printf 'typing-spike: %s\n' "$line"
  done <"$result"
  if [ "$status" = "ok" ] && [ "$readback" = "fluentim 123" ]; then
    exit 0
  fi
  case "$status" in
    ok | mismatch) echo "typing-spike: FAIL readback \"$readback\" is not \"fluentim 123\"" ;;
    *) echo "typing-spike: FAIL $status" ;;
  esac
  exit 1
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  spike_main "$@"
fi
