#!/usr/bin/env bash
# 変換の一致確認（INTENT SC4・E3・E4）。Linux 版と Windows 版の一致確認プローブ
# （.#parity-probe・.#parity-probe-windows）を同じ束（.#mitsume-v1-nano）で動かし、
# 行 `== compared ==` より後ろのバイト列が同じかを cmp で比べる。
#
#   bash scripts/vm/parity-check.sh
#     リポジトリのルートで走らせる。順に:
#     1. scripts/vm/preflight.sh（失敗したらその出力を出して 1 で終わる。VM へ何も写さない）
#     2. 3 つの出力を nix build --no-link で作る
#     3. .exe と束の 4 ファイルを VM の %USERPROFILE%\fluentim-dev\parity\ に scp で写す
#        （束のファイルは VM 側の SHA-256 が同じなら写さない）
#     4. VM で Windows 版を走らせ、標準出力をそのままのバイト列でローカルのファイルに受ける
#     5. Linux 版をストアの束で走らせ、もう 1 つのファイルに受ける
#     6. 下の比較を行う
#     2 つの出力は mktemp -d の下に残し、その場所を表示する（リポジトリの中には書かない）。
#
#   bash scripts/vm/parity-check.sh --compare LINUX_OUTPUT WINDOWS_OUTPUT
#     ビルドも VM も使わず、2 つのファイルで比較と cpu features の確認だけを行う。
#
# 比較: 各ファイルの最初の行 `== compared ==`（直後が \n）より後ろの全バイトを cmp で比べる。
# 改行・BOM・Unicode の正規化・空白の整理はしない（CRLF や BOM の違いも不一致）。
#   - 印がない           → parity-check: NG no compared section in <linux|windows>、1
#   - Windows 側の印より前に `cpu features: ` の行がない
#                        → parity-check: NG no cpu features line、1
#   - 不一致             → parity-check: MISMATCH reading <n> と、最初に違う行を両側から 1 行ずつ、1
#   - 一致               → parity-check: identical (<N> readings)、0
# Windows 側の cpu features の行は parity-check: vm cpu features: … としてそのまま出す。
#
# 環境変数: FLUENTIM_VM_SSH（ssh の宛先、既定 fluentim-vm）。preflight.sh の環境変数もそのまま渡る。
set -uo pipefail

MARK='== compared =='
DEST="${FLUENTIM_VM_SSH:-fluentim-vm}"
REMOTE_DIR='fluentim-dev\parity'          # VM の利用者のプロファイルの下（cmd.exe 向け）
REMOTE_SCP_DIR='fluentim-dev/parity'      # 同じ場所（scp の相対パス）
BUNDLE_FILES=(config.json vocab.json lexicon.dict model.safetensors)
SSH_OPTS=(-o BatchMode=yes -o PasswordAuthentication=no -o KbdInteractiveAuthentication=no -o ConnectTimeout=10)

# section FILE OUT: FILE の最初の行 `== compared ==\n` より後ろのバイトを OUT に書く。印がなければ 1。
section() {
  local file="$1" out="$2" off
  off="$(LC_ALL=C grep -a -b -m1 -x -F -- "$MARK" "$file" | head -n1 | cut -d: -f1)"
  [ -n "$off" ] || return 1
  # 印の行は \n で終わっていなければならない（ファイル末尾で切れていない）。
  local after=$((off + ${#MARK} + 1))
  [ "$(tail -c +"$after" "$file" | head -c1 | od -An -tx1 | sed 's/ //g')" = "0a" ] || return 1
  tail -c +"$((after + 1))" "$file" >"$out"
}

# show LINE: 見えない違い（\r・BOM）が分かるように 1 行を出す。
show() {
  LC_ALL=C sed -e 's/\r/\\r/g' -e 's/\xef\xbb\xbf/\\xEF\\xBB\\xBF/g'
}

# compare LINUX WINDOWS: 比較と cpu features の確認。終了状態を返す。
compare() {
  local f s
  for f in "$1" "$2"; do
    if [ ! -r "$f" ]; then
      echo "parity-check: NG cannot read $f"
      return 1
    fi
  done
  work="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-parity-compare.XXXXXX")"
  compare_in "$1" "$2"
  s=$?
  rm -rf "$work"
  return "$s"
}

# compare_in LINUX WINDOWS: compare の本体（作業場所は $work）。
compare_in() {
  local linux="$1" windows="$2"

  if ! section "$linux" "$work/linux"; then
    echo "parity-check: NG no compared section in linux"
    return 1
  fi
  if ! section "$windows" "$work/windows"; then
    echo "parity-check: NG no compared section in windows"
    return 1
  fi

  # Windows 側の見出し（印より前）にある cpu features の行
  local cpu
  cpu="$(LC_ALL=C awk -v m="$MARK" '$0 == m { exit } /^cpu features: / { print; exit }' "$windows")"
  if [ -z "$cpu" ]; then
    echo "parity-check: NG no cpu features line"
    return 1
  fi
  echo "parity-check: vm $cpu"

  local out
  out="$(LC_ALL=C cmp -- "$work/linux" "$work/windows" 2>&1)"
  local s=$?
  if [ "$s" -eq 0 ]; then
    local n
    n="$(LC_ALL=C grep -a -c -E '^reading [0-9]+: ' "$work/linux")"
    echo "parity-check: identical ($n readings)"
    return 0
  fi
  if [ "$s" -ne 1 ]; then
    echo "parity-check: NG cmp failed: $out"
    return 1
  fi

  # 最初に違うバイト（1 起点）を出し、その行番号を数える。
  local byte line
  if [[ "$out" =~ differ:\ (char|byte)\ ([0-9]+) ]]; then
    byte="${BASH_REMATCH[2]}"
  elif [[ "$out" =~ EOF\ on\ .*\ after\ (char|byte)\ ([0-9]+) ]]; then
    byte=$((BASH_REMATCH[2] + 1))
  elif [[ "$out" =~ EOF\ on\ .*\ which\ is\ empty ]]; then
    byte=1
  else
    byte=1
  fi
  line=$(($(head -c "$((byte - 1))" "$work/linux" | wc -l) + 1))

  # その行を含む読み（行番号 line 以前で最後の `reading <n>:` 行）。Linux 側になければ Windows 側。
  local reading
  reading="$(LC_ALL=C awk -v l="$line" 'NR > l { exit } match($0, /^reading [0-9]+: /) { r = substr($0, 9, RLENGTH - 10) } END { print r }' "$work/linux")"
  if [ -z "$reading" ]; then
    reading="$(LC_ALL=C awk -v l="$line" 'NR > l { exit } match($0, /^reading [0-9]+: /) { r = substr($0, 9, RLENGTH - 10) } END { print r }' "$work/windows")"
  fi
  echo "parity-check: MISMATCH reading ${reading:-?}"
  echo "parity-check:   linux   line $line: $(sed -n "${line}p" "$work/linux" | show)"
  echo "parity-check:   windows line $line: $(sed -n "${line}p" "$work/windows" | show)"
  return 1
}

if [ "${1:-}" = "--compare" ]; then
  if [ "$#" -ne 3 ]; then
    echo "usage: parity-check.sh [--compare LINUX_OUTPUT WINDOWS_OUTPUT]" >&2
    exit 2
  fi
  compare "$2" "$3"
  exit $?
fi
if [ "$#" -ne 0 ]; then
  echo "usage: parity-check.sh [--compare LINUX_OUTPUT WINDOWS_OUTPUT]" >&2
  exit 2
fi

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO" || exit 1

# ssh・scp がなければ Nix で用意し直して走らせる（一度だけ）。
if ! command -v ssh >/dev/null 2>&1 || ! command -v scp >/dev/null 2>&1; then
  if [ -z "${FLUENTIM_PARITY_CHECK_NIX:-}" ] && command -v nix >/dev/null 2>&1; then
    export FLUENTIM_PARITY_CHECK_NIX=1
    exec nix shell nixpkgs#openssh --command bash "${BASH_SOURCE[0]}"
  fi
fi

# 1. preflight
pre="$(bash scripts/vm/preflight.sh 2>&1)"
ps=$?
printf '%s\n' "$pre"
if [ "$ps" -ne 0 ]; then
  echo "parity-check: NG preflight failed (nothing copied)"
  exit 1
fi

# 2. ビルド
echo "parity-check: building .#parity-probe .#parity-probe-windows .#mitsume-v1-nano"
if ! paths="$(nix build --no-link --print-out-paths .#parity-probe .#parity-probe-windows .#mitsume-v1-nano)"; then
  echo "parity-check: NG nix build failed"
  exit 1
fi
mapfile -t outs <<<"$paths"
LINUX_PROBE="${outs[0]}/bin/fluentim-parity-probe"
WINDOWS_PROBE="${outs[1]}/bin/fluentim-parity-probe.exe"
BUNDLE="${outs[2]}"
for f in "$LINUX_PROBE" "$WINDOWS_PROBE"; do
  if [ ! -f "$f" ]; then
    echo "parity-check: NG missing $f"
    exit 1
  fi
done
for f in "${BUNDLE_FILES[@]}"; do
  if [ ! -r "$BUNDLE/$f" ]; then
    echo "parity-check: NG missing bundle file $BUNDLE/$f"
    exit 1
  fi
done

OUT="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-parity-check.XXXXXX")"
echo "parity-check: outputs in $OUT"

# 3. VM へ写す
remote() {
  ssh "${SSH_OPTS[@]}" "$DEST" "$@" </dev/null
}
if ! remote "if not exist \"%USERPROFILE%\\$REMOTE_DIR\\bundle\" mkdir \"%USERPROFILE%\\$REMOTE_DIR\\bundle\"" >"$OUT/ssh-mkdir.log" 2>&1; then
  cat "$OUT/ssh-mkdir.log"
  echo "parity-check: NG cannot create $REMOTE_DIR on the VM"
  exit 1
fi

# VM 側の束のハッシュ（ファイル名 → 小文字の SHA-256）
remote "cd /d \"%USERPROFILE%\\$REMOTE_DIR\\bundle\" && powershell -NoProfile -NonInteractive -Command \"Get-ChildItem -File | ForEach-Object { (Get-FileHash -Algorithm SHA256 -LiteralPath \$_.FullName).Hash.ToLower() + ' ' + \$_.Name }\"" \
  >"$OUT/remote-hashes.txt" 2>"$OUT/ssh-hash.log"
declare -A remote_hash=()
while read -r h name; do
  name="${name%$'\r'}"
  [ -n "${name:-}" ] && remote_hash["$name"]="$h"
done <"$OUT/remote-hashes.txt"

for f in "${BUNDLE_FILES[@]}"; do
  local_hash="$(sha256sum <"$BUNDLE/$f" | cut -d' ' -f1)"
  if [ "${remote_hash[$f]:-}" = "$local_hash" ]; then
    echo "parity-check: bundle $f unchanged on the VM ($local_hash)"
    continue
  fi
  echo "parity-check: copying bundle $f ($local_hash)"
  # scp はシンボリックリンクの先の中身を送る。
  if ! scp -q "${SSH_OPTS[@]}" "$BUNDLE/$f" "$DEST:$REMOTE_SCP_DIR/bundle/$f" </dev/null; then
    echo "parity-check: NG scp of $f failed"
    exit 1
  fi
done
echo "parity-check: copying fluentim-parity-probe.exe"
if ! scp -q "${SSH_OPTS[@]}" "$WINDOWS_PROBE" "$DEST:$REMOTE_SCP_DIR/fluentim-parity-probe.exe" </dev/null; then
  echo "parity-check: NG scp of fluentim-parity-probe.exe failed"
  exit 1
fi

# 4. VM で走らせる（標準出力をそのままのバイト列で受ける）
echo "parity-check: running the Windows probe on $DEST"
remote "cd /d \"%USERPROFILE%\\$REMOTE_DIR\" && fluentim-parity-probe.exe bundle" \
  >"$OUT/windows.txt" 2>"$OUT/windows.stderr"
ws=$?
if [ "$ws" -ne 0 ]; then
  cat "$OUT/windows.stderr"
  echo "parity-check: NG Windows probe exited $ws"
  exit 1
fi

# 5. Linux で走らせる
echo "parity-check: running the Linux probe"
"$LINUX_PROBE" "$BUNDLE" >"$OUT/linux.txt" 2>"$OUT/linux.stderr"
ls=$?
if [ "$ls" -ne 0 ]; then
  cat "$OUT/linux.stderr"
  echo "parity-check: NG Linux probe exited $ls"
  exit 1
fi
echo "parity-check: linux output $OUT/linux.txt ($(wc -c <"$OUT/linux.txt") bytes)"
echo "parity-check: windows output $OUT/windows.txt ($(wc -c <"$OUT/windows.txt") bytes)"

# 6. 比較
compare "$OUT/linux.txt" "$OUT/windows.txt"
exit $?
