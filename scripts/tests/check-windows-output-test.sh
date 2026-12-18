#!/usr/bin/env bash
# scripts/check-windows-output.sh accepts the built Windows parity probe and
# rejects what INTENT E1 and N3 forbid (held-out E1):
# - the real output OUT (`nix build .#parity-probe-windows`) passes;
# - import lists with one of VCRUNTIME140.dll, MSVCP140.dll, ucrtbase.dll,
#   api-ms-win-crt-runtime-l1-1-0.dll, libstdc++-6.dll, libgcc_s_seh-1.dll
#   or an unlisted DLL fail, naming that DLL; a list of System32 DLLs passes;
# - copies of OUT with an extra .dll, .lib or .h file, an unexpected file,
#   or a file mentioning the licence-acceptance flag fail;
# - no argument prints the usage and exits 2.
# Copies live in mktemp -d and are removed on exit.
#
# Usage: bash scripts/tests/check-windows-output-test.sh OUT
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CHECK="$REPO/scripts/check-windows-output.sh"

if [ "$#" -ne 1 ] || [ ! -d "$1" ]; then
  echo "usage: check-windows-output-test.sh OUT (the .#parity-probe-windows output)" >&2
  exit 2
fi
OUT="$1"

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-check-windows-output-test.XXXXXX")"
trap 'chmod -R u+w "$WORK" 2>/dev/null; rm -rf "$WORK"' EXIT

# llvm-readobj once for all cases (the check would otherwise provide it per run).
if ! command -v llvm-readobj >/dev/null 2>&1; then
  llvm="$(nix build --no-link --print-out-paths --inputs-from "$REPO" 'nixpkgs#llvmPackages.llvm' | head -n 1)"
  export PATH="$llvm/bin:$PATH"
fi

n=0
failures=0

# expect NAME WANT-EXIT WANT-TEXT COMMAND...: runs COMMAND, checks its exit
# status and (when WANT-TEXT is non-empty) that its output has WANT-TEXT.
expect() {
  local name="$1" want="$2" text="$3"
  shift 3
  n=$((n + 1))
  local out rc
  out="$("$@" 2>&1)"
  rc=$?
  if [ "$rc" -ne "$want" ]; then
    printf 'FAIL %s: exit %d, want %d\n%s\n' "$name" "$rc" "$want" "$out" >&2
    failures=$((failures + 1))
    return
  fi
  if [ -n "$text" ] && ! printf '%s\n' "$out" | grep -qF -- "$text"; then
    printf 'FAIL %s: output lacks %s\n%s\n' "$name" "$text" "$out" >&2
    failures=$((failures + 1))
    return
  fi
  printf 'ok   %s\n' "$name"
}

# 1. The real output.
expect "built probe passes" 0 "check-windows-output: ok" bash "$CHECK" "$OUT"
expect "built probe is PE32+ x86-64" 0 "format: COFF-x86-64" bash "$CHECK" "$OUT"

# 2. Import-list fixtures.
good="$WORK/good.txt"
printf '%s\n' KERNEL32.dll ntdll.dll ADVAPI32.dll bcryptprimitives.dll api-ms-win-core-synch-l1-2-0.dll USER32.dll ole32.dll OLEAUT32.dll bcrypt.dll > "$good"
expect "System32 import list passes" 0 "check-windows-output: ok" bash "$CHECK" --imports "$good"
for dll in VCRUNTIME140.dll MSVCP140.dll ucrtbase.dll api-ms-win-crt-runtime-l1-1-0.dll libstdc++-6.dll libgcc_s_seh-1.dll fluentim-unlisted.dll; do
  f="$WORK/imports-$dll.txt"
  { printf '%s\n' KERNEL32.dll "$dll" ntdll.dll; } > "$f"
  expect "import $dll fails" 1 "check-windows-output: NG $dll" bash "$CHECK" --imports "$f"
done
# Case-insensitive, and from stdin.
expect "lowercase vcruntime140.dll fails (stdin)" 1 "check-windows-output: NG vcruntime140.dll" \
  bash -c 'printf "kernel32.dll\nvcruntime140.dll\n" | bash "$1" --imports -' _ "$CHECK"
: > "$WORK/empty.txt"
expect "empty import list fails" 1 "check-windows-output: NG no import found" bash "$CHECK" --imports "$WORK/empty.txt"

# 3. Output trees.
copy_out() {
  local dst="$WORK/$1"
  cp -R "$OUT" "$dst"
  chmod -R u+w "$dst"
  printf '%s\n' "$dst"
}
t="$(copy_out extra-dll)"; : > "$t/bin/VCRUNTIME140.dll"
expect "extra .dll in the output fails" 1 "check-windows-output: NG bin/VCRUNTIME140.dll" bash "$CHECK" "$t"
t="$(copy_out extra-lib)"; mkdir -p "$t/lib"; : > "$t/lib/libcmt.lib"
expect "extra .lib in the output fails" 1 "check-windows-output: NG lib/libcmt.lib" bash "$CHECK" "$t"
t="$(copy_out extra-h)"; mkdir -p "$t/include"; : > "$t/include/windows.h"
expect "extra .h in the output fails" 1 "check-windows-output: NG include/windows.h" bash "$CHECK" "$t"
t="$(copy_out extra-pdb)"; : > "$t/bin/fluentim-parity-probe.pdb"
expect "extra .pdb in the output fails" 1 "check-windows-output: NG bin/fluentim-parity-probe.pdb" bash "$CHECK" "$t"
t="$(copy_out extra-other)"; : > "$t/README"
expect "unlisted file in the output fails" 1 "check-windows-output: NG README" bash "$CHECK" "$t"
t="$(copy_out flag-word)"; echo "microsoftVisualStudioLicenseAccepted = true" > "$t/share/licenses/notes.txt"
expect "licence-acceptance flag in the output fails" 1 "mentions microsoftVisualStudioLicenseAccepted" bash "$CHECK" "$t"
t="$(copy_out no-exe)"; rm "$t/bin/fluentim-parity-probe.exe"
expect "missing .exe fails" 1 "check-windows-output: NG bin/fluentim-parity-probe.exe: missing" bash "$CHECK" "$t"

# 4. Usage.
expect "no argument exits 2" 2 "usage:" bash "$CHECK"

if [ "$failures" -ne 0 ]; then
  printf 'check-windows-output-test: %d / %d cases failed\n' "$failures" "$n" >&2
  exit 1
fi
printf 'check-windows-output-test: all %d cases passed\n' "$n"
