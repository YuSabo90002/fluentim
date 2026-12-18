#!/usr/bin/env bash
# scripts/vm/parity-check.sh --compare の検査（held-out E3: UTF-8・LF だけ・BOM なし、
# バイト単位の比較で正規化しない。CRLF や BOM の違いは不一致）。VM は使わない。
#   - 同じ出力                                  → 0、identical (2 readings)
#   - Windows 側の比べる部分が CRLF               → MISMATCH
#   - Windows 側全体が CRLF（印の行も \r\n）       → 1、NG no compared section in windows
#   - 比べる部分の頭に UTF-8 BOM                  → MISMATCH reading 0
#   - 候補の表記を 1 つ変えた                     → MISMATCH reading 1
#   - 候補の順を入れ替えた                        → MISMATCH reading 1
#   - 見出し（cpu features・backend）だけ違う       → identical
#   - Windows 側に cpu features の行がない         → NG no cpu features line
#   - 印がない                                    → NG no compared section in linux
#   - 末尾の \n がない                            → MISMATCH
# preflight が失敗したら（compose ファイルがない）1 で終わり、scp を一度も呼ばず、
# リポジトリに何も書かない（AC4）。最後に本物の Linux 版プローブを .#mitsume-v1-nano で走らせ、
# 出力に \r がなく、BOM で始まらないことを確かめる。
# 作業ファイルは mktemp -d の下に置き、終わりに消す。
#
# 使い方: bash scripts/tests/parity-compare-test.sh
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CHECK="$REPO/scripts/vm/parity-check.sh"

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-parity-compare-test.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

n=0
failures=0

# expect NAME WANT-EXIT WANT-TEXT LINUX WINDOWS: --compare の終了状態と出力に WANT-TEXT の行があるか。
expect() {
  local name="$1" want="$2" text="$3" out s
  n=$((n + 1))
  out="$(bash "$CHECK" --compare "$4" "$5" 2>&1)"
  s=$?
  if [ "$s" -ne "$want" ]; then
    echo "FAIL $name: exit $s, want $want"
    printf '%s\n' "$out" | sed 's/^/    /'
    failures=$((failures + 1))
  elif ! printf '%s\n' "$out" | grep -qxF -- "$text"; then
    echo "FAIL $name: no line '$text'"
    printf '%s\n' "$out" | sed 's/^/    /'
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
}

header() {
  printf 'tool: fluentim-parity-probe\ncpu features: %s\nbackend: %s\nthreads: 1\nk: 5\n== compared ==\n' "$1" "$2"
}
body() {
  printf 'reading 0: context "" reading "きょうはいいてんきですね"\n'
  printf '  candidate 0: 今日はいい天気ですね\n'
  printf '  candidate 1: 今日は良い天気ですね\n'
  printf 'reading 1: context "今日は" reading "いいてんきですね"\n'
  printf '  candidate 0: いい天気ですね\n'
  printf '  candidate 1: 良い天気ですね\n'
}

L="$WORK/linux.txt"
{ header 'avx+avx2+f16c+fma' 'ggml-cpu(1t)'; body; } >"$L"

{ header 'avx+avx2+f16c+fma' 'ggml-cpu(1t)'; body; } >"$WORK/same.txt"
expect identical 0 'parity-check: identical (2 readings)' "$L" "$WORK/same.txt"

{ header 'avx+avx2+f16c+fma' 'ggml-cpu(1t)'; body | sed 's/$/\r/'; } >"$WORK/crlf.txt"
expect crlf-compared 1 'parity-check: MISMATCH reading 0' "$L" "$WORK/crlf.txt"

{ header 'avx+avx2+f16c+fma' 'ggml-cpu(1t)'; body; } | sed 's/$/\r/' >"$WORK/crlf-all.txt"
expect crlf-whole-file 1 'parity-check: NG no compared section in windows' "$L" "$WORK/crlf-all.txt"

{ header 'avx+avx2+f16c+fma' 'ggml-cpu(1t)'; printf '\xef\xbb\xbf'; body; } >"$WORK/bom.txt"
expect bom 1 'parity-check: MISMATCH reading 0' "$L" "$WORK/bom.txt"

# reading 0 の candidate 1 も「良い」を含むので、reading 1 の行だけを変える。
{ header 'avx+avx2+f16c+fma' 'ggml-cpu(1t)'; body | sed '6s/良い/善い/'; } >"$WORK/changed.txt"
expect changed-candidate 1 'parity-check: MISMATCH reading 1' "$L" "$WORK/changed.txt"

{ header 'avx+avx2+f16c+fma' 'ggml-cpu(1t)'; body | sed -n '1,4p'; printf '  candidate 0: 良い天気ですね\n  candidate 1: いい天気ですね\n'; } >"$WORK/order.txt"
expect swapped-order 1 'parity-check: MISMATCH reading 1' "$L" "$WORK/order.txt"

{ header 'avx+avx2+avx512f+avx512vnni+f16c+fma' 'ggml-cpu(1t)+direct(avx512)'; body; } >"$WORK/header.txt"
expect header-only 0 'parity-check: identical (2 readings)' "$L" "$WORK/header.txt"
expect header-only-cpu-line 0 'parity-check: vm cpu features: avx+avx2+avx512f+avx512vnni+f16c+fma' "$L" "$WORK/header.txt"

{ header 'x' 'ggml-cpu(1t)' | grep -v '^cpu features: '; body; } >"$WORK/nocpu.txt"
expect no-cpu-features 1 'parity-check: NG no cpu features line' "$L" "$WORK/nocpu.txt"

{ header 'avx+avx2+f16c+fma' 'ggml-cpu(1t)' | grep -v '^== compared ==$'; body; } >"$WORK/nomark.txt"
expect no-marker-linux 1 'parity-check: NG no compared section in linux' "$WORK/nomark.txt" "$L"

{ header 'avx+avx2+f16c+fma' 'ggml-cpu(1t)'; body | head -c -1; } >"$WORK/nolf.txt"
expect missing-final-lf 1 'parity-check: MISMATCH reading 1' "$L" "$WORK/nolf.txt"

# AC4: preflight が失敗したら 1 で終わり、何も写さない（ssh・scp・ss は呼ばれたら記録するだけの代役）。
n=$((n + 1))
stub="$WORK/stub"
mkdir -p "$stub"
for c in ssh scp ss; do
  printf '#!/usr/bin/env bash\necho "%s $*" >>"%s/calls"\nexit 255\n' "$c" "$WORK" >"$stub/$c"
  chmod +x "$stub/$c"
done
before="$(git -C "$REPO" status --porcelain --untracked-files=all)"
out="$(PATH="$stub:$PATH" FLUENTIM_VM_COMPOSE="$WORK/no-such-compose.yml" bash "$CHECK" 2>&1)"
s=$?
after="$(git -C "$REPO" status --porcelain --untracked-files=all)"
if [ "$s" -ne 1 ]; then
  echo "FAIL preflight-fails: exit $s, want 1"
  printf '%s\n' "$out" | sed 's/^/    /'
  failures=$((failures + 1))
elif ! printf '%s\n' "$out" | grep -qxF 'parity-check: NG preflight failed (nothing copied)' ||
  ! printf '%s\n' "$out" | grep -q '^vm-preflight: NG '; then
  echo "FAIL preflight-fails: missing NG lines"
  printf '%s\n' "$out" | sed 's/^/    /'
  failures=$((failures + 1))
elif grep -q '^scp ' "$WORK/calls" 2>/dev/null; then
  echo "FAIL preflight-fails: scp was called"
  failures=$((failures + 1))
elif [ "$before" != "$after" ]; then
  echo "FAIL preflight-fails: the repository changed"
  failures=$((failures + 1))
else
  echo "ok   preflight-fails"
fi

# 本物の Linux 版プローブの出力: \r がなく、BOM で始まらない。
n=$((n + 1))
if ! paths="$(cd "$REPO" && nix build --no-link --print-out-paths .#parity-probe .#mitsume-v1-nano)"; then
  echo "FAIL real-probe: nix build failed"
  failures=$((failures + 1))
else
  mapfile -t outs <<<"$paths"
  real="$WORK/real.txt"
  if ! "${outs[0]}/bin/fluentim-parity-probe" "${outs[1]}" >"$real"; then
    echo "FAIL real-probe: the probe failed"
    failures=$((failures + 1))
  elif LC_ALL=C grep -q $'\r' "$real"; then
    echo "FAIL real-probe: output has \\r"
    failures=$((failures + 1))
  elif [ "$(head -c3 "$real" | od -An -tx1 | sed 's/ //g')" = "efbbbf" ]; then
    echo "FAIL real-probe: output starts with a BOM"
    failures=$((failures + 1))
  elif ! bash "$CHECK" --compare "$real" "$real" | grep -qx 'parity-check: identical (10 readings)'; then
    echo "FAIL real-probe: does not compare identical to itself with 10 readings"
    failures=$((failures + 1))
  else
    echo "ok   real-probe (no \\r, no BOM, 10 readings)"
  fi
fi

if [ "$failures" -ne 0 ]; then
  echo "parity-compare-test: $failures of $n cases failed"
  exit 1
fi
echo "parity-compare-test: all $n cases passed"
