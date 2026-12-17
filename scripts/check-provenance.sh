#!/usr/bin/env bash
# Checks that fluentim records where it came from. Run from the repository root;
# it only reads the repository.
#
#   1. The only root commit is the import of the upstream IME v0.8.6 (no
#      parent, the Source/Commit/Version lines in its message, the upstream
#      tree).
#   2. LICENSE is fluentim's own MIT notice (Copyright (c) 2026 YuSabo90002)
#      and does not carry the upstream copyright line.
#   3. README.md names every source and license (including Mitsume, ggml and
#      the Unicode License of Mitsume's signs table), and its history section
#      (the upstream's subsection under "## 出典とライセンス") keeps the
#      upstream MIT notice: source URL, commit and copyright line.
#   4. No dictionary or model file is tracked.
#
# The upstream's name is split below so this script names it only in the form
# the history section uses; its source URL and copyright line are read from
# the immutable import commit.
set -u

IMPORT=e9c02cabf85b1d70bb4f05fcf9c89f1601b67afe
UPSTREAM_COMMIT=aff073b69154d25b11965e54181141508e1abb9c
UPSTREAM_TREE=37ff47ba54b9b2f72735555f460f06c08749ea3c
UPSTREAM_NAME="sweet""-ime"
UPSTREAM_URL="https://github.com/frost-1256/$UPSTREAM_NAME"
OWN_COPYRIGHT="Copyright (c) 2026 YuSabo90002"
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
    "Source: $UPSTREAM_URL" \
    "Commit: $UPSTREAM_COMMIT" \
    "Version: v0.8.6"; do
    grep -qxF "$line" <<<"$body" || bad "import commit message lacks the line '$line'"
  done
  tree="$(git rev-parse "$IMPORT^{tree}")"
  [ "$tree" = "$UPSTREAM_TREE" ] || bad "import tree is $tree, expected $UPSTREAM_TREE"
else
  bad "import commit $IMPORT is missing"
fi

# 2. LICENSE: fluentim's own MIT notice, without the upstream copyright line
# (read from the import commit's LICENSE).
upstream_copyright="$(git show "$IMPORT:LICENSE" 2>/dev/null | grep -m1 '^Copyright ')"
[ -n "$upstream_copyright" ] || bad "cannot read the upstream copyright line from $IMPORT:LICENSE"
if [ -f LICENSE ]; then
  for line in \
    "MIT License" \
    "$OWN_COPYRIGHT" \
    "Permission is hereby granted, free of charge, to any person obtaining a copy" \
    "The above copyright notice and this permission notice shall be included in all" \
    "THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR"; do
    grep -qxF "$line" LICENSE || bad "LICENSE lacks '$line'"
  done
  if [ -n "$upstream_copyright" ] && grep -qF -- "$upstream_copyright" LICENSE; then
    bad "LICENSE carries the upstream copyright line '$upstream_copyright'"
  fi
else
  bad "LICENSE is missing"
fi

# 3. README.md.
if [ -f README.md ]; then
  # Mitsume (Apache-2.0) with its ggml (MIT) and Unicode-licensed table is
  # built into the IME (charter correction 2026-12-16).
  # zenz (CC BY-SA 4.0) left the package in M008 T012.
  for word in "$UPSTREAM_NAME" MIT Mozc SudachiDict Apache-2.0 "$UPSTREAM_COMMIT" \
    Mitsume ggml Unicode; do
    grep -qF -- "$word" README.md || bad "README.md does not mention '$word'"
  done
  # The history section: "### <upstream name>" under "## 出典とライセンス",
  # up to the next heading.
  start="$(grep -n -x -F "### $UPSTREAM_NAME" README.md | head -n1 | cut -d: -f1)"
  if [ -z "$start" ]; then
    bad "README.md has no '### $UPSTREAM_NAME' history section"
  else
    parent="$(awk -v s="$start" 'NR < s && /^## / { t = $0 } END { print t }' README.md)"
    [ "$parent" = "## 出典とライセンス" ] || bad "README.md history section sits under '$parent', expected '## 出典とライセンス'"
    section="$(awk -v s="$start" 'NR > s && /^#/ { exit } NR > s { print }' README.md)"
    for word in "$UPSTREAM_URL" "$UPSTREAM_COMMIT" "$upstream_copyright"; do
      [ -n "$word" ] || continue
      grep -qF -- "$word" <<<"$section" || bad "README.md history section does not carry '$word'"
    done
  fi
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
