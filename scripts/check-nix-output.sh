#!/usr/bin/env bash
# Checks the layout of `nix build .#default` output for sekkai.
#
#   bash scripts/check-nix-output.sh <out>
#
# Exits 0 when every required file is present, no installed path carries a
# Sweet IME name (except share/sekkai/licenses/sweet-ime.txt), there is no $out/bin, curl is not in the closure, the fcitx5
# addon and input method are named `sekkai`, and the zenz models (xsmall and
# small) match their pinned SHA-256 values. Otherwise prints every failure and exits 1.
set -u

out="${1:?usage: check-nix-output.sh <out>}"
out="${out%/}"
fail=0
bad() { echo "check-nix-output: $*" >&2; fail=1; }

ZENZ_MODEL_SHA256=83d614498cd4cffead7c030539e37e802559db25843e8caf7a551e8549653210
# zenz-v3.1-small, revision 344612e331bf3ba752a9bfef6633c93c6b933ebb; the
# values match tacitype's scripts/fetch-assets.sh (ZENZ_SMALL_SHA256).
declare -A ZENZ_SMALL_SHA256=(
  [config.json]=1d8a326f5f6d20036467e37391239bf32d23e8a52c651242c6518bc5b85b17cd
  [vocab.json]=67fd752abb091e649a9bb08bcb2b52b27cd6e3893ff5ee6e391e5555c0a90e0f
  [merges.txt]=dde8cf4cc72f4d6eb7461a1c7dde6847916f0ad405395238aaf67501e2803ca7
  [model.safetensors]=e167291de8e276ec30c5753a58fa5de39222a3829ff3ff433d347499f17b5e8f
)

[ -d "$out" ] || { echo "check-nix-output: $out is not a directory" >&2; exit 1; }

required=(
  lib/fcitx5/sekkai.so
  share/fcitx5/addon/sekkai.conf
  share/fcitx5/inputmethod/sekkai.conf
  share/sekkai/system.dict
  share/sekkai/zenz-v3.1-xsmall/config.json
  share/sekkai/zenz-v3.1-xsmall/vocab.json
  share/sekkai/zenz-v3.1-xsmall/merges.txt
  share/sekkai/zenz-v3.1-xsmall/model.safetensors
  share/sekkai/licenses/sweet-ime.txt
  share/sekkai/licenses/dictionary-oss.txt
  share/sekkai/licenses/sudachidict.txt
  share/sekkai/zenz-v3.1-small/config.json
  share/sekkai/zenz-v3.1-small/vocab.json
  share/sekkai/zenz-v3.1-small/merges.txt
  share/sekkai/zenz-v3.1-small/model.safetensors
  share/sekkai/licenses/zenz.txt
  share/sekkai/licenses/zenz-small.txt
)
for f in "${required[@]}"; do
  [ -f "$out/$f" ] && [ -s "$out/$f" ] || bad "missing or empty: $f"
done

[ -e "$out/bin" ] && bad "\$out/bin must not exist"

# Names that would collide with an installed Sweet IME.
while IFS= read -r rel; do
  [ -n "$rel" ] || continue
  # The upstream MIT notice is an attribution file, not an install name that
  # could collide with Sweet IME; it is the only exempt path.
  [ "$rel" = "share/sekkai/licenses/sweet-ime.txt" ] && continue
  case "$rel" in
    *sweet-ime*|*sweetime*|*sweetui*|*sweet-settings*|*SweetIME*) bad "forbidden name in path: $rel" ;;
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
addon="$out/share/fcitx5/addon/sekkai.conf"
im="$out/share/fcitx5/inputmethod/sekkai.conf"
expect "$addon" Addon Name sekkai
expect "$addon" Addon Library sekkai
expect "$addon" Addon Category InputMethod
expect "$im" InputMethod Name sekkai
expect "$im" InputMethod Addon sekkai
expect "$im" InputMethod LangCode ja

model="$out/share/sekkai/zenz-v3.1-xsmall/model.safetensors"
if [ -f "$model" ]; then
  got="$(sha256sum "$model" | cut -d' ' -f1)"
  [ "$got" = "$ZENZ_MODEL_SHA256" ] || bad "model.safetensors sha256 $got, expected $ZENZ_MODEL_SHA256"
fi

for name in "${!ZENZ_SMALL_SHA256[@]}"; do
  f="$out/share/sekkai/zenz-v3.1-small/$name"
  [ -f "$f" ] || continue
  got="$(sha256sum "$f" | cut -d' ' -f1)"
  [ "$got" = "${ZENZ_SMALL_SHA256[$name]}" ] || bad "zenz-v3.1-small/$name sha256 $got, expected ${ZENZ_SMALL_SHA256[$name]}"
done

small_license="$out/share/sekkai/licenses/zenz-small.txt"
if [ -f "$small_license" ]; then
  grep -qF 'zenz-v3.1-small' "$small_license" && grep -qF 'CC BY-SA 4.0' "$small_license" \
    || bad "licenses/zenz-small.txt does not name zenz-v3.1-small under CC BY-SA 4.0"
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "check-nix-output: ok ($out)"
