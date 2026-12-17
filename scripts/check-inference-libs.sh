#!/usr/bin/env bash
# Absence check of every inference library other than the pinned Mitsume
# engine with its ggml (INTENT SC7, E10, N9; charter correction 2026-12-16:
# the pinned mitsume-engine with its ggml is built into the IME).
#
# Run inside the devShell from the repository root, with the output of
# `nix build .#fluentim`:
#   nix develop -c bash scripts/check-inference-libs.sh "$(nix build .#fluentim --no-link --print-out-paths)"
#
# Search space (exactly INTENT E10): `Cargo.lock` and the `.#fluentim` Nix
# closure. Check: no `candle`/`onnxruntime`/`llama`/`tract` package, and ggml
# present only as built by mitsume-ggml at the pinned revision. Absent = zero
# other inference libraries. In detail:
#   1. Cargo.lock — no package named like candle*, onnxruntime*, ort / ort-*,
#      *llama*, tract*; mitsume-ggml and mitsume-core come only from the
#      pinned git revision.
#   2. closure — no store path of `nix-store -qR <out>` names candle,
#      onnxruntime, ort, llama, tract or ggml (ggml is linked statically into
#      the addon, never a store path of its own).
#   3. the IME crate's normal dependencies
#      (`cargo tree -p fluentim-fcitx5 -e normal --locked --offline`) — exactly
#      the pinned mitsume-ggml supplies ggml; no other crate names ggml,
#      candle, onnxruntime, ort, llama or tract.
#   4. the addon <out>/lib/fcitx5/fluentim.so — `nm` shows ggml symbols (it is
#      linked statically), `nm -D` exports none, and no `llama_`, `onnx`,
#      `tract` or `candle` symbol is present.
# Zero findings prints `check-inference-libs: ok` and exits 0; otherwise every
# finding is printed as a `check-inference-libs: NG …` line and the exit
# status is 1 (2 for a usage error). A tool failure (nix-store, cargo tree or
# nm failing, a missing file) is a failure, never a pass.
set -uo pipefail

PINNED_REV=2eb502377e1b4fcb04fdd3fa20f801dca2b86772
PINNED_SOURCE="git+https://github.com/sizumita/mitsume-engine?rev=$PINNED_REV#$PINNED_REV"

if [ "$#" -ne 1 ]; then
  echo "usage: check-inference-libs.sh <out of nix build .#fluentim>" >&2
  exit 2
fi
out="${1%/}"
so="$out/lib/fcitx5/fluentim.so"
fail=0
bad() { printf 'check-inference-libs: NG %s\n' "$*"; fail=1; }

# 1. Cargo.lock.
if [ ! -f Cargo.lock ]; then
  bad "Cargo.lock: missing (run from the repository root)"
else
  # name<TAB>source of every package (source empty for path packages).
  if packages="$(awk '
      /^\[\[package\]\]/ { if (name != "") print name "\t" src; name = ""; src = ""; next }
      /^name = / { name = $3; gsub(/"/, "", name); next }
      /^source = / { src = $3; gsub(/"/, "", src); next }
      END { if (name != "") print name "\t" src }
    ' Cargo.lock)" && [ -n "$packages" ]; then
    while IFS=$'\t' read -r name src; do
      lower="$(printf '%s' "$name" | tr '[:upper:]' '[:lower:]')"
      case "$lower" in
        candle*|onnxruntime*|ort|ort-*|ort_*|*llama*|tract*)
          bad "Cargo.lock: inference package $name ($src)" ;;
        *ggml*)
          [ "$lower" = mitsume-ggml ] || bad "Cargo.lock: ggml package other than mitsume-ggml: $name ($src)" ;;
      esac
      case "$lower" in
        mitsume-ggml|mitsume-core)
          [ "$src" = "$PINNED_SOURCE" ] || bad "Cargo.lock: $name from '$src', expected $PINNED_SOURCE" ;;
      esac
    done <<<"$packages"
    grep -qx "mitsume-ggml	$PINNED_SOURCE" <<<"$packages" \
      || bad "Cargo.lock: mitsume-ggml at $PINNED_REV is missing"
  else
    bad "Cargo.lock: cannot read its packages"
  fi
fi

# 2. The closure.
if closure="$(nix-store -qR "$out" 2>&1)"; then
  while IFS= read -r path; do
    [ -n "$path" ] || continue
    name="$(basename "$path" | cut -c34- | tr '[:upper:]' '[:lower:]')"
    if printf '%s\n' "$name" | grep -qE '(candle|onnxruntime|llama|tract|ggml)|(^|[-_.])ort([-_.]|$)'; then
      bad "closure: $path"
    fi
  done <<<"$closure"
else
  bad "closure: nix-store -qR $out failed: $closure"
fi

# 3. The IME crate's normal dependencies.
if tree="$(cargo tree -p fluentim-fcitx5 -e normal --locked --offline 2>&1)"; then
  pinned_line="mitsume-ggml v0.1.0 (https://github.com/sizumita/mitsume-engine?rev=$PINNED_REV#${PINNED_REV:0:8})"
  ggml_lines="$(printf '%s\n' "$tree" | grep -iE 'ggml' || true)"
  if ! grep -qF -- "$pinned_line" <<<"$ggml_lines"; then
    bad "cargo: fluentim-fcitx5 does not depend on $pinned_line"
  fi
  while IFS= read -r line; do
    [ -n "$line" ] || continue
    grep -qF -- "$pinned_line" <<<"$line" || bad "cargo: ggml from another source: $line"
  done <<<"$ggml_lines"
  others="$(printf '%s\n' "$tree" | grep -iE '(^|[^a-z])(candle|onnxruntime|ort|ort-sys|[a-z_-]*llama[a-z_-]*|tract[a-z_-]*) v[0-9]' || true)"
  if [ -n "$others" ]; then
    while IFS= read -r line; do bad "cargo: inference crate: $line"; done <<<"$others"
  fi
else
  bad "cargo: cargo tree -p fluentim-fcitx5 -e normal --locked --offline failed: $tree"
fi

# 4. The addon's symbols.
if [ ! -f "$so" ]; then
  bad "symbols: $so is missing"
elif ! command -v nm > /dev/null 2>&1; then
  bad "symbols: nm is missing"
else
  if static="$(nm "$so" 2>&1)"; then
    if ! grep -qE '^[0-9a-f]+ [Tt] ggml_' <<<"$static"; then
      bad "symbols: no ggml symbol in $so (ggml must be linked statically)"
    fi
    forbidden="$(grep -iE '(^|[^a-z])(llama_|onnx|tract|candle)' <<<"$static" || true)"
    if [ -n "$forbidden" ]; then
      while IFS= read -r line; do bad "symbols: $line"; done < <(head -20 <<<"$forbidden")
    fi
  else
    bad "symbols: nm $so failed: $static"
  fi
  if dyn="$(nm -D "$so" 2>&1)"; then
    exported="$(grep -iE ' [A-TV-Z] .*(ggml|llama_|onnx|tract|candle)' <<<"$dyn" || true)"
    if [ -n "$exported" ]; then
      while IFS= read -r line; do bad "symbols: exported: $line"; done < <(head -20 <<<"$exported")
    fi
    needed="$(grep -iE ' U .*(llama_|onnx|candle)' <<<"$dyn" || true)"
    [ -z "$needed" ] || bad "symbols: imports an inference library: $(tr '\n' ' ' <<<"$needed")"
  else
    bad "symbols: nm -D $so failed: $dyn"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "check-inference-libs: failed"
  exit 1
fi
echo "check-inference-libs: ok"
