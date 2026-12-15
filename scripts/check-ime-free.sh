#!/usr/bin/env bash
# Absence check of Mitsume and ggml in the IME (INTENT SC6, E9, N2).
#
# Run inside the devShell from the repository root, with the output of
# `nix build .#fluentim`:
#   nix develop -c bash scripts/check-ime-free.sh "$(nix build .#fluentim --no-link --print-out-paths)"
#
# Search spaces (exactly INTENT E9):
#   1. closure — the store paths of the package closure (`nix-store -qR <out>`);
#   2. cargo   — the IME crate's normal dependencies
#                (`cargo tree -p sweet-fcitx5 -e normal --locked --offline`);
#   3. symbols — the dynamic and static symbols of <out>/lib/fcitx5/fluentim.so
#                (`nm -D`, `nm`).
# Check: case-insensitive grep for `mitsume` and `ggml`. Zero matches in all
# three prints `check-ime-free: ok` and exits 0; otherwise every match is
# printed and the exit status is 1. A tool failure (nix-store, cargo tree or
# nm failing, a missing addon) is a failure, never a pass. `nm` reporting
# "no symbols" for a stripped file counts as zero static matches only when
# `nm -D` succeeded.
set -uo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: check-ime-free.sh <out of nix build .#fluentim>" >&2
  exit 2
fi
out="$1"
so="$out/lib/fcitx5/fluentim.so"
re='mitsume|ggml'
fail=0
bad() { printf 'check-ime-free: NG %s\n' "$*" >&2; fail=1; }

# Prints the lines of $2 (text) that match, prefixed by the search space $1.
matches() {
  local space="$1" text="$2" hits
  hits="$(printf '%s\n' "$text" | grep -iE -- "$re" || true)"
  if [ -n "$hits" ]; then
    bad "$space: matches for mitsume/ggml:"
    printf '%s\n' "$hits" | sed "s|^|  $space: |" >&2
  fi
}

# 1. The closure.
if closure="$(nix-store -qR "$out" 2>&1)"; then
  matches closure "$closure"
else
  bad "closure: nix-store -qR $out failed: $closure"
fi

# 2. The IME crate's normal dependencies.
if tree="$(cargo tree -p sweet-fcitx5 -e normal --locked --offline 2>&1)"; then
  matches cargo "$tree"
else
  bad "cargo: cargo tree -p sweet-fcitx5 -e normal --locked --offline failed: $tree"
fi

# 3. The addon's symbols.
if [ ! -f "$so" ]; then
  bad "symbols: $so is missing"
elif ! command -v nm > /dev/null 2>&1; then
  bad "symbols: nm is missing"
else
  if dyn="$(nm -D "$so" 2>&1)"; then
    matches "nm -D" "$dyn"
    if static="$(nm "$so" 2>&1)"; then
      matches nm "$static"
    elif [ "$(printf '%s\n' "$static" | grep -c 'no symbols')" -gt 0 ] \
      && [ -z "$(printf '%s\n' "$static" | grep -v 'no symbols' || true)" ]; then
      : # stripped: no static symbols, and nm -D succeeded
    else
      bad "symbols: nm $so failed: $static"
    fi
  else
    bad "symbols: nm -D $so failed: $dyn"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "check-ime-free: failed" >&2
  exit 1
fi
echo "check-ime-free: ok"
