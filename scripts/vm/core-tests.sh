#!/usr/bin/env bash
# 中立の crate の Windows 版のテスト（docs/windows-plan.md の M002）。.#core-windows が作る
# fluentim-core・fluentim-log・fluentim-paths のテストの実行ファイルを VM で走らせる。
# 学習のフォルダーの DACL（自分と SYSTEM だけ、広いグループのあるフォルダー・ファイルには
# 書かない）、既知フォルダー、モジュールの場所、入力ログを書かないことを VM の上で確かめる。
#
#   bash scripts/vm/core-tests.sh [.#core-windows の出力。既定は nix build で作る]
#     リポジトリのルートで走らせる。順に:
#     1. scripts/vm/preflight.sh（失敗したらその出力を出して 1 で終わる。VM へ何も写さない）
#     2. .#core-windows を nix build --no-link で作る（引数があればそれを使う）
#     3. bin/*.exe を VM の %USERPROFILE%\fluentim-dev\core-tests\ に scp で写す
#     4. VM で 1 つずつ走らせ、出力を mktemp -d の下に受ける（リポジトリの中には書かない）
#   テストは VM の %TEMP% の下に自分のフォルダーを作り、終わると消す。学習のフォルダー
#   （%LOCALAPPDATA%\fluentim\learn）は名前を比べるだけで作らない。
#
# 結果: すべて通れば core-tests: ok (<N> executables, <M> tests)、0。
#       どれかが落ちればその出力を出して core-tests: NG <name>、1。
#
# 環境変数: FLUENTIM_VM_SSH（ssh の宛先、既定 fluentim-vm）。preflight.sh の環境変数もそのまま渡る。
set -uo pipefail

DEST="${FLUENTIM_VM_SSH:-fluentim-vm}"
REMOTE_DIR='fluentim-dev\core-tests'       # VM の利用者のプロファイルの下（cmd.exe 向け）
REMOTE_SCP_DIR='fluentim-dev/core-tests'   # 同じ場所（scp の相対パス）
SSH_OPTS=(-o BatchMode=yes -o PasswordAuthentication=no -o KbdInteractiveAuthentication=no -o ConnectTimeout=10)

if [ "$#" -gt 1 ]; then
  echo "usage: core-tests.sh [CORE_WINDOWS_OUTPUT]" >&2
  exit 2
fi

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO" || exit 1

# ssh・scp がなければ Nix で用意し直して走らせる（一度だけ）。
if ! command -v ssh >/dev/null 2>&1 || ! command -v scp >/dev/null 2>&1; then
  if [ -z "${FLUENTIM_CORE_TESTS_NIX:-}" ] && command -v nix >/dev/null 2>&1; then
    export FLUENTIM_CORE_TESTS_NIX=1
    exec nix shell nixpkgs#openssh --command bash "${BASH_SOURCE[0]}" "$@"
  fi
fi

# 1. preflight
pre="$(bash scripts/vm/preflight.sh 2>&1)"
ps=$?
printf '%s\n' "$pre"
if [ "$ps" -ne 0 ]; then
  echo "core-tests: NG preflight failed (nothing copied)"
  exit 1
fi

# 2. ビルド
if [ "$#" -eq 1 ]; then
  OUTPUT="$1"
else
  echo "core-tests: building .#core-windows"
  if ! OUTPUT="$(nix build --no-link --print-out-paths .#core-windows)"; then
    echo "core-tests: NG nix build failed"
    exit 1
  fi
fi
mapfile -t exes < <(find -L "$OUTPUT/bin" -maxdepth 1 -name '*.exe' -type f | sort)
if [ "${#exes[@]}" -eq 0 ]; then
  echo "core-tests: NG no test executables in $OUTPUT/bin"
  exit 1
fi

OUT="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-core-tests.XXXXXX")"
echo "core-tests: outputs in $OUT"

remote() {
  ssh "${SSH_OPTS[@]}" "$DEST" "$@" </dev/null
}

# 3. VM へ写す
if ! remote "if not exist \"%USERPROFILE%\\$REMOTE_DIR\" mkdir \"%USERPROFILE%\\$REMOTE_DIR\"" >"$OUT/ssh-mkdir.log" 2>&1; then
  cat "$OUT/ssh-mkdir.log"
  echo "core-tests: NG cannot create $REMOTE_DIR on the VM"
  exit 1
fi
for exe in "${exes[@]}"; do
  name="$(basename "$exe")"
  if ! scp -q "${SSH_OPTS[@]}" "$exe" "$DEST:$REMOTE_SCP_DIR/$name" </dev/null; then
    echo "core-tests: NG scp of $name failed"
    exit 1
  fi
done
echo "core-tests: copied ${#exes[@]} executables"

# 4. 1 つずつ走らせる
total=0
for exe in "${exes[@]}"; do
  name="$(basename "$exe")"
  remote "cd /d \"%USERPROFILE%\\$REMOTE_DIR\" && $name --test-threads=1" >"$OUT/$name.txt" 2>&1
  s=$?
  # libtest の最後の行: test result: ok. N passed; …
  passed="$(tr -d '\r' <"$OUT/$name.txt" | sed -nE 's/^test result: ok\. ([0-9]+) passed.*/\1/p' | tail -n1)"
  if [ "$s" -ne 0 ] || [ -z "$passed" ]; then
    tr -d '\r' <"$OUT/$name.txt"
    echo "core-tests: NG $name (exit $s)"
    exit 1
  fi
  echo "core-tests: $name: $passed passed"
  total=$((total + passed))
done
echo "core-tests: ok (${#exes[@]} executables, $total tests)"
