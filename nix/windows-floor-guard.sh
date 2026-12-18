#!/usr/bin/env bash
# windows-floor-guard: the CPU-floor guard of the Windows build (INTENT SC2,
# E2). The clang-cl wrappers of nix/windows-toolchain.nix run it with the
# arguments exactly as CMake passes them to every Windows ggml and bridge
# C/C++ compile (configure-time try-compiles included), before clang-cl sees
# them. The Windows outputs must run on any CPU with AVX2, FMA and F16C, so a
# native-arch flag or an AVX-512/AVX10 flag must never reach a compile:
#
#   -march=native  -mtune=native  -mavx512*  /arch:AVX512*  /arch:AVX10*
#
# (also the `-arch:` spelling clang-cl accepts for `/arch:`, and the
# `-march native` / `-mtune native` two-argument forms).
#
# Usage: windows-floor-guard.sh [COMPILER-ARGUMENT...]
# Exit 0 when no argument is forbidden; otherwise exit 1 with
# `windows-floor-guard: forbidden flag <flag>` on stderr for the first one.
# Response files (@file) are read one level deep, as clang-cl would.

set -u
set -f  # no globbing: arguments and response-file words are checked as text

forbidden() {
  case "$1" in
    -march=native | -mtune=native | -mcpu=native) return 0 ;;
    -mavx512*) return 0 ;;
    /arch:AVX512* | -arch:AVX512* | /arch:AVX10* | -arch:AVX10*) return 0 ;;
  esac
  return 1
}

check() {
  local prev="" a
  for a in "$@"; do
    if forbidden "$a"; then
      printf 'windows-floor-guard: forbidden flag %s\n' "$a" >&2
      return 1
    fi
    if [ "$a" = native ] && { [ "$prev" = -march ] || [ "$prev" = -mtune ]; }; then
      printf 'windows-floor-guard: forbidden flag %s %s\n' "$prev" "$a" >&2
      return 1
    fi
    prev="$a"
  done
  return 0
}

for arg in "$@"; do
  case "$arg" in
    @*)
      rsp="${arg#@}"
      if [ -f "$rsp" ]; then
        # Whitespace-separated words are enough for the flags checked here.
        # shellcheck disable=SC2046
        check $(tr -d '\r' < "$rsp") || exit 1
      fi
      ;;
  esac
done
check "$@" || exit 1
exit 0
