---
id: T003
title: check-privacy.sh で追跡中のパイプライン検証台帳 1 本だけを許し、ほかの *.jsonl などは落とし続ける
wave: 2
deps: []
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - scripts/check-privacy.sh
  - scripts/tests/check-privacy-test.sh
---

# T003 — check-privacy.sh で追跡中のパイプライン検証台帳 1 本だけを許し、ほかの *.jsonl などは落とし続ける

## Context

Patch wave for final-review finding P001 (`.project/review/PATCH-FINDINGS.md`, source `.project/review/final-gap-1.md`), copied verbatim:

- **Locator**: Risk: project Verify
- **Evidence**: Project Verify failed at the reviewed commit.
- **Fix direction**: Resolve the recorded command failure before shipping.

Diagnosis (project Verify ledger entry for reviewed commit 96125fcb32695ba1126e5555137e66f803e52154 in `.project/build/verify-ledger.jsonl`): every step of PLAN.md's project Verify passed except `nix develop -c bash scripts/check-privacy.sh`, whose index check failed with:

```
check-privacy: NG index: git ls-files に辞書・モデル・ログのファイルがあります:
  .project/build/verify-ledger.jsonl
check-privacy: 失敗
```

`.project/build/verify-ledger.jsonl` is the GSD Path pipeline's own verify ledger; the pipeline force-adds it and must keep it tracked. It matches the `*.jsonl` rule of `is_data_file` in `scripts/check-privacy.sh` (the function near line 134, used by the index check near line 239 and by `is_generated` for the tree check), documented in the header comment near lines 13–16.

User ruling (verbatim, 2026-12-04): "この 1 本だけ許す（推奨）" — check-privacy.sh allows exactly `.project/build/verify-ledger.jsonl` and keeps rejecting every other tracked .jsonl/.log/dict/model file (including any other path under .project/); scripts/tests/check-privacy-test.sh pins both cases.

INTENT.md SC7 requires `scripts/check-privacy.sh` (inside `nix develop`) to pass, and the INTENT constraint keeps every existing privacy invariant enforced by that script. Read `.project/intent/INTENT.md` fully before editing.

## Approach

- In `scripts/check-privacy.sh`, exempt exactly the one repository-relative path `.project/build/verify-ledger.jsonl` from the index check's "辞書・モデル・ログ" rule. Match the whole path string literally: no glob, no prefix, no directory, no basename match. .project/build/other.jsonl, .project/other.jsonl, x/.project/build/verify-ledger.jsonl, data/x.jsonl, any `*.log`, `*.dict`, `*.dic`, `*.safetensors`, `*.swz`, `*.gguf` stay rejected.
- Keep the exemption in one named place (for example a single readonly variable with a one-line reason comment) and keep `is_data_file` itself unchanged so the tree check (`is_generated`) behaves exactly as before. Do not weaken, skip or reorder any other check (tree, the `*.tsv` allowlist, out-of-scope paths, code, crates, deps).
- Update the header comment (検査 2 index, near lines 13–16) and the ok message of the index check so they state the one allowed path and why (the pipeline's tracked verify ledger). The ok message must keep its `check-privacy: ok index:` prefix.
- In `scripts/tests/check-privacy-test.sh`, keep the existing harness (copy of the working tree into a `mktemp -d` git repo, `run_case <name> <pass|fail> <marker> <mutate>`, strict default scope, `trap` cleanup, run as `nix develop -c bash scripts/tests/check-privacy-test.sh` from the repo root) and every existing case. Add cases:
  - pass: the copy tracks `.project/build/verify-ledger.jsonl` (create it in the mutate function with one JSON line when absent, so the case does not depend on whether the source checkout tracks it) — exit 0.
  - fail with marker `NG index:`: a tracked .project/other.jsonl.
  - fail with marker `NG index:`: a tracked .project/build/other.jsonl.
  - fail with marker `NG index:`: a tracked data/x.jsonl (note `/data/*.dict` is the only `data/` rule in `.gitignore`, so `git add -A` picks up data/x.jsonl).
  - fail with marker `NG index:`: a tracked .project/build/verify-ledger.log or nested/.project/build/verify-ledger.jsonl (either shows the match is exact).
- The test's base copy includes the working tree's tracked `.project/` files; today its `手を加えない写し` case fails in any checkout that tracks the ledger, and must pass after this change.
- Update the test's header comment to mention the ledger cases. Add no former product name or external project name to either file: T001's Verify, which re-runs when this task lands because the files overlap, greps `scripts` for them and runs `CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh`.
- Do not touch `.gitignore`, `.project/`, `.claude/`, `.gsd-path/`, AGENTS.md, WORKFLOW.md, or any file outside `files`.

## Interface contract

- None

## Intent coverage

- None

## Acceptance criteria

1. In a git repository copy of the project whose index tracks `.project/build/verify-ledger.jsonl` and no other data file, `bash scripts/check-privacy.sh` (strict default scope, inside `nix develop`) exits 0 and prints the `check-privacy: ok index:` line naming the one allowed ledger path.
2. A copy that additionally tracks `.project/other.jsonl`, `.project/build/other.jsonl`, or `data/x.jsonl` makes `scripts/check-privacy.sh` exit non-zero with `check-privacy: NG index:` listing that path; the exemption matches only the exact path `.project/build/verify-ledger.jsonl`.
3. `scripts/tests/check-privacy-test.sh` contains the pass case for the tracked ledger and the fail cases from AC2 (plus one exact-match case), every pre-existing case is unchanged and still meets its expectation, and the script ends with `check-privacy-test: N 件すべて期待どおり`.
4. All other checks in `scripts/check-privacy.sh` (tree in both scopes, `*.tsv` allowlist, out-of-scope paths, code, crates, deps) behave exactly as before; `CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh` exits 0 on the task worktree.
5. `git grep -i -n -e sekkai -e tacitype -- scripts` prints nothing.

## Verify

```bash
set -o pipefail; grep -qF '.project/build/verify-ledger.jsonl' scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/tests/check-privacy-test.sh 2>&1 | tee /dev/stderr | grep -q 'すべて期待どおり' && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && ! git grep -i -n -e sekkai -e tacitype -- scripts
```

Heavy: yes

## Log

- 2026-12-04 — created by planner (patch mode, finding P001)
