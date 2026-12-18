#!/usr/bin/env bash
# scripts/vm/typing-spike.sh の確認（VM に対して実際に走らせる。INTENT E7）。
#
# 打鍵経路の試作を 1 回走らせ、次を確かめる:
#   - 0 で終わる
#   - `typing-spike: readback "fluentim 123"` の行がある
#   - 記録の readback の値が、バイトで比べてちょうど `fluentim 123`
#     （行末の改行 1 つのほかは削らない）
#   - 記録に、キーを受けたセッション・Notepad・Edge の項目がそろっている
#
# リポジトリのルートから実行する（VM が起動していて、docs/windows-vm.md の手順が済んでいること）:
#   bash scripts/tests/typing-spike-test.sh
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO" || exit 1
WORK="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-typing-spike-test.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

failed=0
ng() {
  echo "typing-spike-test: NG $*"
  failed=1
}

bash scripts/vm/typing-spike.sh >"$WORK/out.txt" 2>&1
status=$?
sed 's/^/  | /' "$WORK/out.txt"

[ "$status" -eq 0 ] || ng "typing-spike.sh の終了コードが 0 でない（$status）"
grep -qxF 'typing-spike: readback "fluentim 123"' "$WORK/out.txt" ||
  ng 'typing-spike: readback "fluentim 123" の行がない'

# 記録の readback の行から値を取り出し、バイトで比べる（その行の末尾の改行 1 つだけを除く）。
lines="$(grep -c '^typing-spike: readback: ' "$WORK/out.txt")"
if [ "$lines" -ne 1 ]; then
  ng "記録の readback の行が 1 つでない（$lines 行）"
else
  prefix='typing-spike: readback: '
  # 行（末尾の LF 1 つを含む）→ LF 1 つを落とす → 接頭辞のバイト数だけ先頭を落とす。
  grep '^typing-spike: readback: ' "$WORK/out.txt" | head -c -1 | tail -c +$((${#prefix} + 1)) >"$WORK/readback.exact"
  printf 'fluentim 123' >"$WORK/expected.bin"
  if ! cmp -s "$WORK/readback.exact" "$WORK/expected.bin"; then
    ng "読み戻しがちょうど fluentim 123 でない: $(od -An -c "$WORK/readback.exact" | tr -s ' ')"
  fi
fi

# キーを受けたセッション・Notepad・Edge の項目
for field in helper_session_id helper_session_state helper_session_protocol sessions desktop_locked \
  input_desktop windows_build notepad_pid notepad_package notepad_appcontainer notepad_host \
  notepad_closed notepad_saved edge_check edge_package edge_appcontainer edge_host; do
  value="$(grep -m1 "^typing-spike: $field: " "$WORK/out.txt" | cut -d' ' -f3-)"
  if [ -z "$value" ]; then
    ng "記録に $field がない"
  fi
done
grep -qx 'typing-spike: notepad_closed: yes' "$WORK/out.txt" || ng '補助の Notepad が閉じていない'
grep -qx 'typing-spike: notepad_saved: no' "$WORK/out.txt" || ng '補助の Notepad の文書が保存された'

if [ "$failed" -ne 0 ]; then
  echo "typing-spike-test: FAIL"
  exit 1
fi
echo "typing-spike-test: PASS"
