#!/usr/bin/env bash
# scripts/vm/typing-spike.sh の後片付けと「開いていない窓に打たない」ことの確認
# （VM に対して実際に走らせる。INTENT E8・N2）。
#
#   1. 試作を 1 回走らせた後:
#      - schtasks /query に fluentim-typing-spike- で始まるタスクがない
#      - 補助が記録した PID の Notepad が残っていない、文書は保存されていない、
#        Notepad のセッション復元の状態に補助の一時ファイルが残っていない
#      - VM の fluentim-dev\typing-spike に台本・結果のファイルがない
#   2. このテストが別のその場限りの対話型タスク（同じ N2 の決まり。終わったら消す）で
#      Notepad を自分で開き、試作をもう一度走らせて、1 で終わり
#      `refused: notepad already running` を出すこと、その Notepad の UI Automation の
#      文字が空のまま（何も打たれていない）であることを確かめる。
#   3. 自分で開いた Notepad を閉じる（どの終わり方でも trap で閉じる）。
#
# タスクの作り方は scripts/vm/typing-spike.sh の spike_task_run を使う（source する）。
#
# リポジトリのルートから実行する（VM が起動していて、docs/windows-vm.md の手順が済んでいること）:
#   bash scripts/tests/typing-spike-cleanup-test.sh
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO" || exit 1
# shellcheck source=scripts/vm/typing-spike.sh
source scripts/vm/typing-spike.sh

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-typing-spike-cleanup-test.XXXXXX")"
TEST_RDIR='fluentim-dev\typing-spike-test'
OWN_PID=""

failed=0
ng() {
  echo "typing-spike-cleanup-test: NG $*"
  failed=1
}

# このテストが開いた Notepad を閉じ、タスクと VM の作業場所を消す。
cleanup() {
  spike_task_delete
  if [ -n "$OWN_PID" ]; then
    if spike_task_run "$TEST_RDIR" "$WORK/close.txt" -Mode close -NotepadPid "$OWN_PID"; then
      sed 's/^/  | close: /' "$WORK/close.txt"
      [ "$(spike_field notepad_closed "$WORK/close.txt")" = yes ] || ng "自分で開いた Notepad（PID $OWN_PID）が閉じない"
    else
      ng "自分で開いた Notepad を閉じるタスクが失敗した: $SPIKE_ERR"
    fi
    spike_task_delete
    OWN_PID=""
  fi
  SPIKE_RDIR="$TEST_RDIR"
  spike_remote_cleanup
}
trap 'cleanup; rm -rf "$WORK"' EXIT
trap 'exit 130' INT TERM HUP

no_spike_task() {
  local tasks
  tasks="$(spike_ssh 'schtasks /query /fo csv /nh' | grep -i "$SPIKE_PREFIX")"
  [ -z "$tasks" ] || ng "$1: 試作のタスクが残っている: $tasks"
}

no_remote_files() {
  local listing
  listing="$(spike_ssh 'if exist fluentim-dev\typing-spike (dir /b /a-d fluentim-dev\typing-spike) else (echo no-dir)')"
  if [ "$listing" != "no-dir" ] && printf '%s\n' "$listing" | grep -qiE 'typing-spike-helper\.ps1|result\.(txt|tmp)|notepad\.pid'; then
    ng "$1: fluentim-dev\\typing-spike にファイルが残っている: $(printf '%s' "$listing" | tr '\n' ' ')"
  fi
}

# --- 1. 普通に 1 回走らせた後の片付け ---
echo "typing-spike-cleanup-test: run 1 (own notepad)"
bash scripts/vm/typing-spike.sh >"$WORK/run1.txt" 2>&1
status=$?
sed 's/^/  | /' "$WORK/run1.txt"
[ "$status" -eq 0 ] || ng "1 回目の typing-spike.sh が 0 で終わらない（$status）"

no_spike_task "1 回目の後"
no_remote_files "1 回目の後"
pid="$(grep -m1 '^typing-spike: notepad_pid: ' "$WORK/run1.txt" | cut -d' ' -f3 | tr -dc '0-9')"
if [ -z "$pid" ]; then
  ng "1 回目の記録に notepad_pid がない"
elif spike_ssh "tasklist /fi \"PID eq $pid\" /fi \"IMAGENAME eq notepad.exe\" /fo csv /nh" | grep -qi notepad; then
  ng "補助が開いた Notepad（PID $pid）が残っている"
fi
grep -qx 'typing-spike: notepad_saved: no' "$WORK/run1.txt" || ng "補助の Notepad の文書が保存された"
# none: タブを閉じて保存しなかった。removed …: 終わらせたあと、補助のタブの復元用の状態だけを消した。
grep -qxE 'typing-spike: notepad_restore_state_left: (none|removed .+)' "$WORK/run1.txt" ||
  ng "Notepad のセッション復元の状態に補助のタブが残っている"

# --- 2. 既に開いている Notepad には打たない ---
echo "typing-spike-cleanup-test: open a notepad owned by this test"
if ! spike_task_run "$TEST_RDIR" "$WORK/open.txt" -Mode open; then
  ng "Notepad を開くタスクが失敗した: $SPIKE_ERR"
  echo "typing-spike-cleanup-test: FAIL"
  exit 1
fi
OWN_PID="$(spike_field notepad_pid "$WORK/open.txt" | tr -dc '0-9')"
sed 's/^/  | open: /' "$WORK/open.txt"
if [ "$(spike_field status "$WORK/open.txt")" != ok ] || [ -z "$OWN_PID" ]; then
  ng "Notepad を開けなかった"
  echo "typing-spike-cleanup-test: FAIL"
  exit 1
fi
[ -z "$(spike_field text "$WORK/open.txt")" ] || ng "開いた直後の Notepad が空でない"

echo "typing-spike-cleanup-test: run 2 (notepad already running)"
bash scripts/vm/typing-spike.sh >"$WORK/run2.txt" 2>&1
status=$?
sed 's/^/  | /' "$WORK/run2.txt"
[ "$status" -eq 1 ] || ng "Notepad があるのに typing-spike.sh が 1 で終わらない（$status）"
grep -qx 'typing-spike: FAIL refused: notepad already running' "$WORK/run2.txt" ||
  ng "typing-spike: FAIL refused: notepad already running の行がない"
grep -qx 'typing-spike: typed: no' "$WORK/run2.txt" || ng "断ったのに typed: no でない"

if spike_task_run "$TEST_RDIR" "$WORK/read.txt" -Mode read -NotepadPid "$OWN_PID"; then
  sed 's/^/  | read: /' "$WORK/read.txt"
  if [ "$(spike_field status "$WORK/read.txt")" != ok ]; then
    ng "自分の Notepad の文字を読めない"
  elif [ -n "$(spike_field text "$WORK/read.txt")" ]; then
    ng "自分の Notepad に文字が打たれている: $(spike_field text "$WORK/read.txt")"
  fi
else
  ng "自分の Notepad を読むタスクが失敗した: $SPIKE_ERR"
fi
spike_task_delete
no_spike_task "2 回目の後"
no_remote_files "2 回目の後"

# --- 3. 自分の Notepad を閉じ、最後にもう一度確かめる ---
cleanup
no_spike_task "最後"
if spike_ssh 'if exist fluentim-dev\typing-spike-test (echo present) else (echo absent)' | grep -qx present; then
  ng "fluentim-dev\\typing-spike-test が残っている"
fi
if [ -f "$WORK/close.txt" ]; then
  spike_field notepad_restore_state_left "$WORK/close.txt" | grep -qxE 'none|removed .+' ||
    ng "このテストの Notepad のタブがセッション復元の状態に残っている"
  grep -qx 'notepad_saved: no' "$WORK/close.txt" || ng "このテストの Notepad の文書が保存された"
fi

if [ "$failed" -ne 0 ]; then
  echo "typing-spike-cleanup-test: FAIL"
  exit 1
fi
echo "typing-spike-cleanup-test: PASS"
