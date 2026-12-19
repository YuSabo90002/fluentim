#!/usr/bin/env bash
# check-windows-output.sh — the Windows parity probe output imports only
# Windows system DLLs and redistributes no Microsoft SDK/MSVC files
# (INTENT SC1, E1, N3).
#
# Usage:
#   scripts/check-windows-output.sh OUT
#       OUT is `nix build .#parity-probe-windows` output. Checks:
#       - OUT holds exactly bin/fluentim-parity-probe.exe and licence texts
#         share/licenses/*.txt (no *.dll, *.lib, *.h, *.pdb or other file);
#       - no output file mentions the licence-acceptance flag
#         (microsoftVisualStudioLicenseAccepted stays a build-time flag);
#       - the .exe is a PE32+ x86-64 (COFF-x86-64) executable;
#       - every DLL in its import table ships in C:\Windows\System32 on
#         Windows 10/11 (the allowlist below, case-insensitive). Any
#         VCRUNTIME*, MSVCP*, ucrtbase*, api-ms-win-crt-*, libstdc++*,
#         libgcc*, libwinpthread*, mcfgthread* or unlisted DLL fails (the
#         CRT and STL must be linked statically).
#   scripts/check-windows-output.sh --imports FILE
#       Checks only an import list, one DLL name per line (FILE `-` reads
#       stdin); used by scripts/tests/check-windows-output-test.sh.
#
# Output: one `import: <dll>` line per import, then `check-windows-output: ok`
# (exit 0) or one `check-windows-output: NG <reason>` line per problem
# (exit 1). Wrong usage: a usage line on stderr, exit 2.
#
# llvm-readobj comes from PATH, or else from the repository flake's pinned
# nixpkgs (`nix build --inputs-from <repo> nixpkgs#llvmPackages.llvm`), so the
# script works from a fresh checkout.

set -uo pipefail

usage() {
  echo "usage: check-windows-output.sh OUT | check-windows-output.sh --imports FILE" >&2
  exit 2
}

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
EXE_REL="bin/fluentim-parity-probe.exe"
FLAG_WORD="microsoftVisualStudioLicenseAccepted"

problems=()
ng() { problems+=("$1"); }

# DLLs present in C:\Windows\System32 on Windows 10 and 11 (lowercase), plus
# the api-ms-win-core-* API sets (checked by pattern below).
SYSTEM_DLLS=(
  kernel32.dll kernelbase.dll ntdll.dll
  user32.dll gdi32.dll advapi32.dll
  ole32.dll oleaut32.dll combase.dll
  shell32.dll shlwapi.dll
  bcrypt.dll bcryptprimitives.dll crypt32.dll secur32.dll
  ws2_32.dll userenv.dll dbghelp.dll version.dll
  msctf.dll uxtheme.dll comctl32.dll
  rpcrt4.dll setupapi.dll powrprof.dll
  uiautomationcore.dll
)

is_system_dll() {
  local d="${1,,}" s
  case "$d" in
    api-ms-win-core-*.dll) return 0 ;;
  esac
  for s in "${SYSTEM_DLLS[@]}"; do
    [ "$d" = "$s" ] && return 0
  done
  return 1
}

check_import() {
  local name="$1" d="${1,,}"
  echo "import: $name"
  case "$d" in
    vcruntime*) ng "$name: MSVC C++ runtime DLL (link the CRT statically)" ; return ;;
    msvcp*) ng "$name: MSVC C++ standard library DLL (link the STL statically)" ; return ;;
    ucrtbase*) ng "$name: Universal CRT DLL (link the CRT statically)" ; return ;;
    api-ms-win-crt-*) ng "$name: Universal CRT API set (link the CRT statically)" ; return ;;
    libstdc++*) ng "$name: GNU C++ runtime DLL" ; return ;;
    libgcc*) ng "$name: GNU GCC runtime DLL" ; return ;;
    libwinpthread*) ng "$name: winpthreads DLL" ; return ;;
    mcfgthread*) ng "$name: mcfgthread DLL" ; return ;;
  esac
  if ! is_system_dll "$name"; then
    ng "$name: not a Windows System32 DLL on the allowlist"
  fi
}

check_import_list() {
  local line n=0
  while IFS= read -r line || [ -n "$line" ]; do
    line="${line%$'\r'}"
    line="$(printf '%s' "$line" | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//')"
    [ -z "$line" ] && continue
    check_import "$line"
    n=$((n + 1))
  done
  [ "$n" -gt 0 ] || ng "no import found"
}

readobj() {
  if command -v llvm-readobj >/dev/null 2>&1; then
    llvm-readobj "$@"
    return
  fi
  local llvm
  if ! llvm="$(nix build --no-link --print-out-paths --inputs-from "$REPO" 'nixpkgs#llvmPackages.llvm' 2>/dev/null | head -n 1)" || [ -z "$llvm" ]; then
    echo "check-windows-output: cannot provide llvm-readobj (nix build nixpkgs#llvmPackages.llvm)" >&2
    return 3
  fi
  "$llvm/bin/llvm-readobj" "$@"
}

finish() {
  if [ "${#problems[@]}" -eq 0 ]; then
    echo "check-windows-output: ok"
    exit 0
  fi
  local p
  for p in "${problems[@]}"; do
    echo "check-windows-output: NG $p"
  done
  exit 1
}

[ "$#" -ge 1 ] || usage

if [ "$1" = "--imports" ]; then
  [ "$#" -eq 2 ] || usage
  if [ "$2" = "-" ]; then
    check_import_list
  elif [ -f "$2" ]; then
    check_import_list < "$2"
  else
    echo "check-windows-output: no such import list: $2" >&2
    exit 2
  fi
  finish
fi

[ "$#" -eq 1 ] || usage
OUT="$1"
[ -d "$OUT" ] || { echo "check-windows-output: not a directory: $OUT" >&2; exit 2; }

# 1. The output tree: the .exe and licence texts only (N3).
while IFS= read -r -d '' f; do
  rel="${f#"$OUT"/}"
  if [ -L "$f" ]; then
    ng "$rel: symbolic link in the output"
    continue
  fi
  [ -f "$f" ] || { ng "$rel: not a regular file"; continue; }
  case "$rel" in
    "$EXE_REL") ;;
    share/licenses/*/*) ng "$rel: unexpected file in share/licenses" ;;
    share/licenses/*.txt) ;;
    *.dll | *.DLL | *.lib | *.LIB | *.h | *.H | *.hpp | *.pdb | *.PDB | *.exp | *.obj | *.a)
      ng "$rel: Microsoft SDK/MSVC or build file in the output" ;;
    *) ng "$rel: file outside the allowed list (bin/fluentim-parity-probe.exe, share/licenses/*.txt)" ;;
  esac
done < <(find "$OUT" -mindepth 1 \( -type f -o -type l \) -print0 | sort -z)

# 2. The licence acceptance stays a build-time flag.
if grep -rlF -- "$FLAG_WORD" "$OUT" >/dev/null 2>&1; then
  while IFS= read -r f; do
    ng "${f#"$OUT"/}: mentions $FLAG_WORD"
  done < <(grep -rlF -- "$FLAG_WORD" "$OUT")
fi

# 3. The executable and its imports.
EXE="$OUT/$EXE_REL"
if [ ! -f "$EXE" ]; then
  ng "$EXE_REL: missing"
  finish
fi
if ! headers="$(readobj --file-headers "$EXE" 2>&1)"; then
  ng "$EXE_REL: llvm-readobj --file-headers failed: $(printf '%s' "$headers" | head -n 1)"
  finish
fi
format="$(printf '%s\n' "$headers" | sed -n 's/^Format: //p' | head -n 1)"
echo "format: $format"
[ "$format" = "COFF-x86-64" ] || ng "$EXE_REL: not a PE32+ x86-64 executable (format: ${format:-unknown})"
printf '%s\n' "$headers" | grep -q 'IMAGE_FILE_EXECUTABLE_IMAGE' || ng "$EXE_REL: not an executable image"
if ! imports="$(readobj --coff-imports "$EXE" 2>&1)"; then
  ng "$EXE_REL: llvm-readobj --coff-imports failed"
  finish
fi
check_import_list < <(printf '%s\n' "$imports" | sed -n 's/^[[:space:]]*Name: //p')
finish
