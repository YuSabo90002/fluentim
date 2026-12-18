#!/usr/bin/env bash
# The CPU-floor guard of the Windows build (INTENT SC2, held-out E2):
# - nix/windows-floor-guard.sh exits non-zero with
#   `windows-floor-guard: forbidden flag <flag>` for each forbidden flag
#   (-march=native, -mtune=native, -mavx512*, /arch:AVX512, /arch:AVX10*, and
#   the -arch: spelling), also inside a response file, and exits 0 for the real
#   floor flags (/arch:AVX2, -mavx2 -mfma -mf16c, ...);
# - the Windows parity probe built with -march=native injected into every
#   ggml/bridge compile through the same derivation
#   (`.#parity-probe-windows.marchNativeInjected`, nix/parity-probe.nix) fails,
#   and its build log has `windows-floor-guard: forbidden flag -march=native`.
#
# Usage (from the repository): bash scripts/tests/windows-floor-guard-test.sh
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="$REPO/nix/windows-floor-guard.sh"

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-windows-floor-guard-test.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

n=0
failures=0
fail() {
  printf 'FAIL %s\n' "$1" >&2
  [ -n "${2:-}" ] && printf '%s\n' "$2" >&2
  failures=$((failures + 1))
}

# forbidden FLAG...: the guard must refuse the compile line, naming FLAG[0].
forbidden() {
  n=$((n + 1))
  local flag="$1" out rc
  out="$(bash "$GUARD" /nologo /c /O2 /arch:AVX2 "$@" foo.c 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ]; then
    fail "guard accepted $*"
  elif ! printf '%s\n' "$out" | grep -qF -- "windows-floor-guard: forbidden flag $flag"; then
    fail "guard refused $* without naming $flag" "$out"
  else
    printf 'ok   refuses %s\n' "$*"
  fi
}

# allowed FLAG...: the guard must accept the compile line silently.
allowed() {
  n=$((n + 1))
  local out rc
  out="$(bash "$GUARD" "$@" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ] || [ -n "$out" ]; then
    fail "guard refused $* (exit $rc)" "$out"
  else
    printf 'ok   accepts %s\n' "$*"
  fi
}

# 1. The guard alone.
forbidden -march=native
forbidden -mtune=native
forbidden -mavx512f
forbidden -mavx512vnni
forbidden -mavx512bw
forbidden /arch:AVX512
forbidden -arch:AVX512
forbidden /arch:AVX10.1
forbidden /arch:AVX10.2
forbidden -arch:AVX10.1
forbidden -march native
rsp="$WORK/flags.rsp"
printf '/O2\n-march=native\n' > "$rsp"
n=$((n + 1))
if out="$(bash "$GUARD" /c "@$rsp" foo.c 2>&1)"; then
  fail "guard accepted -march=native in a response file"
elif ! printf '%s\n' "$out" | grep -qF 'windows-floor-guard: forbidden flag -march=native'; then
  fail "guard refused the response file without naming -march=native" "$out"
else
  printf 'ok   refuses -march=native in a response file\n'
fi

allowed /nologo /c /O2 /arch:AVX2 /DWIN32 /D_WINDOWS /EHsc -MT foo.cpp
allowed /arch:AVX2 -std:c++17 -fms-compatibility-version=19.28 foo.cpp
allowed -mavx -mavx2 -mfma -mf16c -O3 foo.c
allowed -march=x86-64-v3 foo.c
allowed /arch:AVX foo.c
allowed

# 2. The Windows build with -march=native injected must fail at the guard.
n=$((n + 1))
log="$WORK/build.log"
if (cd "$REPO" && nix build '.#parity-probe-windows.marchNativeInjected' --no-link -L) > "$log" 2>&1; then
  fail "the Windows build with -march=native injected succeeded" "$(tail -n 20 "$log")"
elif ! grep -qF 'windows-floor-guard: forbidden flag -march=native' "$log"; then
  fail "the Windows build with -march=native injected failed, but not at the guard" "$(tail -n 40 "$log")"
else
  printf 'ok   the Windows build with -march=native injected fails: %s\n' \
    "$(grep -m1 -oF 'windows-floor-guard: forbidden flag -march=native' "$log")"
fi

if [ "$failures" -ne 0 ]; then
  printf 'windows-floor-guard-test: %d / %d cases failed\n' "$failures" "$n" >&2
  exit 1
fi
printf 'windows-floor-guard-test: all %d cases passed\n' "$n"
