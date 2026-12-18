#!/usr/bin/env bash
# 一致確認プローブの出力の形の検査（held-out E4: 比べるのは各読みの候補の表記と順だけで、
# 点数は比べる部分に入らない）。VM は使わない。
#   - 本物の Linux 版プローブ（.#parity-probe）を .#mitsume-v1-nano で走らせる
#   - `== compared ==` の行がちょうど 1 つある
#   - 比べる部分の行は `reading <n>: context … reading …` と `  candidate <i>: <表記>` だけ
#   - 候補の番号は読みごとに 0 から 1 ずつ増える
#   - どの行にも `score` の語も、8 桁の 16 進の欄もない
#   - 読み 0..9 がこの順に 1 回ずつ現れる
#   - 点数のような見出しの行だけが違う 2 つの出力は parity-check.sh --compare で identical
# 作業ファイルは mktemp -d の下に置き、終わりに消す。
#
# 使い方: bash scripts/tests/parity-format-test.sh
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CHECK="$REPO/scripts/vm/parity-check.sh"

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-parity-format-test.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

n=0
failures=0
pass() { echo "ok   $1"; }
fail() {
  echo "FAIL $1"
  failures=$((failures + 1))
}

if ! paths="$(cd "$REPO" && nix build --no-link --print-out-paths .#parity-probe .#mitsume-v1-nano)"; then
  echo "parity-format-test: nix build failed"
  exit 1
fi
mapfile -t outs <<<"$paths"
real="$WORK/real.txt"
if ! "${outs[0]}/bin/fluentim-parity-probe" "${outs[1]}" >"$real"; then
  echo "parity-format-test: the probe failed"
  exit 1
fi

# 1. 印がちょうど 1 つ
n=$((n + 1))
marks="$(LC_ALL=C grep -a -c -x -F '== compared ==' "$real")"
if [ "$marks" = "1" ]; then pass "one compared marker"; else fail "compared marker count $marks, want 1"; fi

sed -n '/^== compared ==$/,$p' "$real" | tail -n +2 >"$WORK/compared.txt"

# 2. 比べる部分は読みの行と候補の行だけ
n=$((n + 1))
bad="$(grep -a -v -E '^(reading [0-9]+: context ".*" reading ".*"|  candidate [0-9]+: .*)$' "$WORK/compared.txt")"
if [ -z "$bad" ] && [ -s "$WORK/compared.txt" ]; then
  pass "compared section holds only reading and candidate lines"
else
  fail "compared section has other lines:"
  printf '%s\n' "$bad" | sed 's/^/    /'
fi

# 3. 候補の番号は読みごとに 0 から
n=$((n + 1))
if awk '
  /^reading / { want = 0; next }
  /^  candidate / { split($2, a, ":"); if (a[1] != want) { bad = 1 }; want++ }
  END { exit bad }' "$WORK/compared.txt"; then
  pass "candidate indices count from 0 within each reading"
else
  fail "candidate indices are not 0, 1, 2 … within a reading"
fi

# 4. 点数がどこにもない
n=$((n + 1))
if LC_ALL=C grep -a -n -i 'score' "$real" >"$WORK/score.txt" ||
  LC_ALL=C grep -a -n -E '(^|[^0-9A-Fa-f])[0-9A-Fa-f]{8}([^0-9A-Fa-f]|$)' "$real" >>"$WORK/score.txt"; then
  fail "a score-like field appears:"
  sed 's/^/    /' "$WORK/score.txt"
else
  pass "no score or 8-hex-digit field anywhere"
fi

# 5. 読み 0..9 がこの順に
n=$((n + 1))
order="$(sed -n -E 's/^reading ([0-9]+): .*/\1/p' "$WORK/compared.txt" | paste -sd' ')"
if [ "$order" = "0 1 2 3 4 5 6 7 8 9" ]; then
  pass "readings 0..9 in order"
else
  fail "readings appear as '$order', want '0 1 2 3 4 5 6 7 8 9'"
fi

# 6. 点数のような見出しの行だけが違う 2 つの出力は identical
n=$((n + 1))
sed '/^k: 5$/a score: 3f800000' "$real" >"$WORK/scored.txt"
if ! grep -q '^score: 3f800000$' "$WORK/scored.txt"; then
  fail "could not build the score-header fixture"
elif out="$(bash "$CHECK" --compare "$real" "$WORK/scored.txt")" &&
  printf '%s\n' "$out" | grep -qx 'parity-check: identical (10 readings)'; then
  pass "a score-like header line does not change the comparison"
else
  fail "header-only difference did not compare identical:"
  printf '%s\n' "${out:-}" | sed 's/^/    /'
fi

if [ "$failures" -ne 0 ]; then
  echo "parity-format-test: $failures of $n cases failed"
  exit 1
fi
echo "parity-format-test: all $n cases passed"
