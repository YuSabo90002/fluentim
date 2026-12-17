#!/usr/bin/env bash
# Checks that fluentim records where it came from. Run from the repository root;
# it only reads the repository.
#
#   1. The only root commit is the import of sweet-ime v0.8.6 (no parent, the
#      Source/Commit/Version lines in its message, the upstream tree).
#   2. LICENSE keeps the upstream MIT copyright notice and text.
#   3. README.md names every source and license (including Mitsume, ggml and
#      the Unicode License of Mitsume's signs table).
#   4. No dictionary or model file is tracked.
set -u

IMPORT=e9c02cabf85b1d70bb4f05fcf9c89f1601b67afe
UPSTREAM_COMMIT=aff073b69154d25b11965e54181141508e1abb9c
UPSTREAM_TREE=37ff47ba54b9b2f72735555f460f06c08749ea3c
fail=0
bad() { echo "check-provenance: $*" >&2; fail=1; }

# 1. The import commit.
roots="$(git rev-list --max-parents=0 HEAD)" || { echo "check-provenance: not a git repository" >&2; exit 1; }
[ "$roots" = "$IMPORT" ] || bad "root commits are '$(echo "$roots" | tr '\n' ' ')', expected exactly $IMPORT"
if git cat-file -e "$IMPORT^{commit}" 2>/dev/null; then
  parents="$(git rev-list --parents -n 1 "$IMPORT" | wc -w)"
  [ "$parents" -eq 1 ] || bad "$IMPORT has a parent"
  body="$(git log -1 --format=%B "$IMPORT")"
  for line in \
    "Source: https://github.com/frost-1256/sweet-ime" \
    "Commit: $UPSTREAM_COMMIT" \
    "Version: v0.8.6"; do
    grep -qxF "$line" <<<"$body" || bad "import commit message lacks the line '$line'"
  done
  tree="$(git rev-parse "$IMPORT^{tree}")"
  [ "$tree" = "$UPSTREAM_TREE" ] || bad "import tree is $tree, expected $UPSTREAM_TREE"
else
  bad "import commit $IMPORT is missing"
fi

# 2. LICENSE.
if [ -f LICENSE ]; then
  for line in \
    "MIT License" \
    "Copyright (c) 2026 Sweet IME contributors" \
    "Permission is hereby granted, free of charge, to any person obtaining a copy" \
    "The above copyright notice and this permission notice shall be included in all" \
    "THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR"; do
    grep -qxF "$line" LICENSE || bad "LICENSE lacks '$line'"
  done
else
  bad "LICENSE is missing"
fi

# 3. README.md.
if [ -f README.md ]; then
  # Mitsume (Apache-2.0) with its ggml (MIT) and Unicode-licensed table is
  # built into the IME (charter correction 2026-12-16).
  # zenz (CC BY-SA 4.0) left the package in M008 T012.
  for word in sweet-ime MIT Mozc SudachiDict Apache-2.0 "$UPSTREAM_COMMIT" \
    Mitsume ggml Unicode; do
    grep -qF -- "$word" README.md || bad "README.md does not mention '$word'"
  done
else
  bad "README.md is missing"
fi

# 4. No dictionary or model is tracked.
tracked="$(git ls-files -- '*.dict' '*.dic' '*.safetensors' '*.swz' '*.gguf')"
[ -z "$tracked" ] || bad "dictionary or model files are tracked: $(echo "$tracked" | tr '\n' ' ')"

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "check-provenance: ok"
