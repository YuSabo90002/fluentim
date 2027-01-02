#!/usr/bin/env bash
# Checks the layout of `nix build .#addon` output for fluentim.
#
#   bash scripts/check-nix-output.sh <out>
#
# Exits 0 when every required file is present, no installed path carries a
# name of the upstream IME (no exemption since M009: its notice is no longer
# installed) or the former product name, there is no $out/bin, curl is not in
# the closure, the fcitx5 addon and input method are named `fluentim`, the
# Mitsume bundle (share/fluentim/mitsume-v1-nano) holds the four pinned files with the SHA-256
# values of nix/mitsume.nix's `modelHashes` plus english.dat with the SHA-256 of its
# `englishDatFile` fetch, the eight notices
# are installed (the Mitsume, ggml, Mozc and SudachiDict ones carrying their
# licence texts, the Mozc and SudachiDict ones describing Mitsume's lexicon),
# and neither system.dict nor a zenz-v3.1-* model is anywhere in the output
# (M008 T012: Mitsume is the only converter). Otherwise prints every failure
# and exits 1.
set -u

out="${1:?usage: check-nix-output.sh <out>}"
out="${out%/}"
fail=0
bad() { echo "check-nix-output: $*" >&2; fail=1; }

# The Mitsume bundle's pinned SHA-256 values, read from nix/mitsume.nix
# (`modelHashes`, one `"<file>" = "<sha256>";` line each).
MITSUME_NIX="$(cd "$(dirname "$0")/.." && pwd)/nix/mitsume.nix"
declare -A MITSUME_SHA256=()
if [ -f "$MITSUME_NIX" ]; then
  while read -r name sha; do
    MITSUME_SHA256[$name]=$sha
  done < <(awk '
    /modelHashes = \{/ { inside = 1; next }
    inside && /\};/ { inside = 0 }
    inside { if (match($0, /"[^"]+" = "[0-9a-f]{64}"/)) { line = substr($0, RSTART, RLENGTH); gsub(/[" =]+/, " ", line); print line } }
  ' "$MITSUME_NIX")
fi
for name in config.json vocab.json lexicon.dict model.safetensors; do
  [ -n "${MITSUME_SHA256[$name]:-}" ] || bad "nix/mitsume.nix modelHashes lacks $name"
done
# english.dat: the sha256 of `englishDatFile` (the bundle's own, unmodified).
if [ -f "$MITSUME_NIX" ]; then
  sha="$(awk '/englishDatFile = fetchurl/ { inside = 1 } inside && match($0, /[0-9a-f]{64}/) { print substr($0, RSTART, RLENGTH); exit }' "$MITSUME_NIX")"
  if [ -n "$sha" ]; then MITSUME_SHA256[english.dat]=$sha; else bad "nix/mitsume.nix englishDatFile lacks its sha256"; fi
fi

[ -d "$out" ] || { echo "check-nix-output: $out is not a directory" >&2; exit 1; }

required=(
  lib/fcitx5/fluentim.so
  share/fcitx5/addon/fluentim.conf
  share/fcitx5/inputmethod/fluentim.conf
  share/icons/hicolor/scalable/apps/fluentim.svg
  share/icons/hicolor/16x16/apps/fluentim.svg
  share/icons/hicolor/22x22/apps/fluentim.svg
  share/icons/hicolor/24x24/apps/fluentim.svg
  share/icons/hicolor/scalable/apps/fluentim-hiragana.svg
  share/icons/hicolor/16x16/apps/fluentim-hiragana.svg
  share/icons/hicolor/22x22/apps/fluentim-hiragana.svg
  share/icons/hicolor/24x24/apps/fluentim-hiragana.svg
  share/icons/hicolor/scalable/apps/fluentim-alpha.svg
  share/icons/hicolor/16x16/apps/fluentim-alpha.svg
  share/icons/hicolor/22x22/apps/fluentim-alpha.svg
  share/icons/hicolor/24x24/apps/fluentim-alpha.svg
  share/fluentim/licenses/english-words.txt
  share/fluentim/licenses/dictionary-oss.txt
  share/fluentim/licenses/sudachidict.txt
  share/fluentim/mitsume-v1-nano/config.json
  share/fluentim/mitsume-v1-nano/vocab.json
  share/fluentim/mitsume-v1-nano/lexicon.dict
  share/fluentim/mitsume-v1-nano/model.safetensors
  share/fluentim/mitsume-v1-nano/english.dat
  share/fluentim/licenses/mitsume-engine.txt
  share/fluentim/licenses/mitsume-v1-nano.txt
  share/fluentim/licenses/mitsume-single-kanji.txt
  share/fluentim/licenses/mitsume-signs.txt
  share/fluentim/licenses/ggml.txt
)
for f in "${required[@]}"; do
  [ -f "$out/$f" ] && [ -s "$out/$f" ] || bad "missing or empty: $f"
done

[ -e "$out/bin" ] && bad "\$out/bin must not exist"

# The previous converter's assets are gone (M008 T012): no system.dict and no
# zenz model or notice anywhere in the output.
while IFS= read -r rel; do
  [ -n "$rel" ] && bad "removed converter asset in the output: $rel"
done < <(cd "$out" && find . -mindepth 1 \( -name system.dict -o -name 'zenz-v3.1-*' -o -name 'zenz*.txt' \) | sed 's|^\./||')

former="sek""kai" # former product name
upstream="sweet" # the upstream IME's name stem
# Names that would collide with an installed upstream IME, compared
# case-folded; every installed path is checked, with no exemption.
while IFS= read -r rel; do
  [ -n "$rel" ] || continue
  folded="$(printf '%s' "$rel" | tr '[:upper:]' '[:lower:]')"
  case "$folded" in
    *"$upstream"-ime*|*"$upstream"ime*|*"$upstream"ui*|*"$upstream"-settings*) bad "forbidden name in path: $rel" ;;
  esac
  # Nothing is installed under the former product name.
  case "$folded" in
    *"$former"*) bad "former product name in path: $rel" ;;
  esac
done < <(cd "$out" && find . -mindepth 1 | sed 's|^\./||')

# No curl anywhere in the runtime closure.
if closure="$(nix-store -qR "$out")"; then
  if grep -E '^/nix/store/[a-z0-9]{32}-curl-' <<<"$closure" >/dev/null; then
    bad "curl is in the closure: $(grep -E '^/nix/store/[a-z0-9]{32}-curl-' <<<"$closure" | tr '\n' ' ')"
  fi
else
  bad "nix-store -qR failed for $out"
fi

# ini_value <file> <section> <key>
ini_value() {
  awk -v sec="[$2]" -v key="$3" '
    /^\[/ { in_sec = ($0 == sec); next }
    in_sec { i = index($0, "="); if (i > 0 && substr($0, 1, i - 1) == key) { print substr($0, i + 1); exit } }
  ' "$1"
}
expect() { # file section key value
  [ -f "$1" ] || return 0
  local got
  got="$(ini_value "$1" "$2" "$3")"
  [ "$got" = "$4" ] || bad "${1#"$out"/} [$2] $3=$got, expected $4"
}
addon="$out/share/fcitx5/addon/fluentim.conf"
im="$out/share/fcitx5/inputmethod/fluentim.conf"
expect "$addon" Addon Name fluentim
expect "$addon" Addon Library fluentim
expect "$addon" Addon Category InputMethod
expect "$im" InputMethod Name fluentim
expect "$im" InputMethod Addon fluentim
expect "$im" InputMethod LangCode ja
expect "$im" InputMethod Icon fluentim

for name in "${!MITSUME_SHA256[@]}"; do
  f="$out/share/fluentim/mitsume-v1-nano/$name"
  [ -f "$f" ] || continue
  got="$(sha256sum "$f" | cut -d' ' -f1)"
  [ "$got" = "${MITSUME_SHA256[$name]}" ] || bad "mitsume-v1-nano/$name sha256 $got, expected ${MITSUME_SHA256[$name]}"
done
extra="$(cd "$out/share/fluentim/mitsume-v1-nano" 2>/dev/null && ls -A | grep -vxE 'config\.json|vocab\.json|lexicon\.dict|model\.safetensors|english\.dat' || true)"
[ -z "$extra" ] || bad "mitsume-v1-nano has other files: $(echo "$extra" | tr '\n' ' ')"

# notice <file> <fixed string>...: every string is in the notice.
notice() {
  local f="$out/share/fluentim/licenses/$1"
  shift
  [ -f "$f" ] || return 0
  local s
  for s in "$@"; do
    grep -qF -- "$s" "$f" || bad "licenses/${f##*/} lacks '$s'"
  done
}
notice mitsume-engine.txt "Apache License" "Version 2.0, January 2004"
notice mitsume-v1-nano.txt "mitsume-v1-nano" "Apache-2.0" "unmodified" "english.dat" "sizumita/mitsume-v1-dataset"
notice mitsume-single-kanji.txt "Mozc" "Redistribution and use in source and binary forms" "Neither the name of Google Inc."
notice mitsume-signs.txt "Unicode" "UNICODE LICENSE V3" "Mozc" "Neither the name of Google Inc."
notice ggml.txt "MIT License" "The ggml authors"
notice dictionary-oss.txt "Mitsume's lexicon" "IPAdic is licensed as follows"
notice sudachidict.txt "Mitsume's lexicon" "Apache License"

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "check-nix-output: ok ($out)"
