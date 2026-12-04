# Review — wave 1, cycle 1

Repo: /home/yuta/Documents/fluentim
Reviewed HEAD: 98ae1b71a830cde741dcbc6ad6b5e533a48adfa0
Review scope: final

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 1

Inspection mode: reconstructed product — verify sidecar at reviewed HEAD 98ae1b71a830cde741dcbc6ad6b5e533a48adfa0; T001 base d502c6358456e36a2fddc3cb71fa8e518ed78d6a, landing 32b6aba805c0156c8e5d646efdd3a402dfaac895 (`git rev-parse 32b6aba8^` = base); 32b6aba8..98ae1b71 changes only `.project/build/verify-ledger.jsonl` (+1 line, orchestrator ledger), so the product files at HEAD equal the landing blobs.

## T001 — check-privacy.sh でアーカイブされた検証台帳の形も許し、ほかのデータファイルは落とし続ける: pass

- ✅ T001/AC1 — in the clean sidecar (`git status --short --untracked-files=all` empty; `git ls-files` tracks `.project/build/verify-ledger.jsonl` and `.project/archive/001-rename-to-fluentim/build/verify-ledger.jsonl`) the reviewer ran `nix develop -c bash scripts/check-privacy.sh` (strict default scope): `check-privacy: ok tree: git status --porcelain は空`, `check-privacy: ok index: ... 例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ`, final `check-privacy: すべて ok`, EXIT=0.
- ✅ T001/AC2 — recorded orchestrator Verify (T001 Log, sidecar task-t001-verify, exit 0) ends `check-privacy-test: 55 件すべて期待どおり`; diff adds pass cases `track_archived_ledger` (001-x) and `track_two_archived_ledgers` (001-x + 002-y-z) at scripts/tests/check-privacy-test.sh:249-250 and `run_index_path_case` for all 8 SC2 fail paths at :251-258; `run_index_path_case` (:185-202) tracks the active ledger plus both archived ledgers, then requires non-0 exit, `check-privacy: NG index:` and the exact `  <path>` line (`grep -qxF`). Pre-existing pass case `.project/build/verify-ledger.jsonl を追跡する` (:243) and all other `run_case` lines are untouched (diff is additions only, besides the header comment).
- ✅ T001/AC3 — `is_data_file` and `is_generated` are unchanged in the diff; only the index-loop exemption test changed (`is_index_data_exempt`, scripts/check-privacy.sh:138-145, used at the index loop); existing cases all still pass in the recorded 55-case run; reviewer ran `bash scripts/check-provenance.sh` → `check-provenance: ok`, exit 0.
- ✅ Approach constraints — anchored, case-sensitive regex `^\.project/archive/[0-9]{3}-[a-z0-9-]+/build/verify-ledger\.jsonl$` matched with bash `=~` under `local LC_ALL=C` (no `case` glob); allowance kept in one named place with a reason comment; header 検査 2 comment and `ok index:` message updated, `check-privacy: ok index:` prefix kept.

Warnings (non-blocking):
- Task Verify used `CHECK_PRIVACY_SCOPE=generated` (required by the constraint on uncommitted patches); the strict run was supplied by this review, as above.

Contract violations (blocking):
- none — `git diff --stat d502c635 32b6aba8` touches only `scripts/check-privacy.sh`, `scripts/tests/check-privacy-test.sh` and the T001 task file; task-file changes are limited to `status`, `agent`, `base` and append-only Log entries.

## Intent coverage

### SC1 — In a checkout of the reviewed HEAD — which tracks both `.project/build/verify-ledger.jsonl` and `.project/archive/001-rename-to-fluentim/build/verify-ledger.jsonl` — running `nix develop -c bash scripts/check-privacy.sh` (strict default scope) exits 0, and its `check-privacy: ok index:` line names the allowed ledger paths (the active path and the archived shape).: pass
- ✅ Strict run in the clean reviewed-HEAD sidecar exited 0 with every line `check-privacy: ok ...` and the `ok index:` line naming `.project/build/verify-ledger.jsonl` and `.project/archive/NNN-slug/build/verify-ledger.jsonl`. E5 (dismissed) and N2 (dismissed): no rulings to judge beyond this command.
- **Surface**: `scripts/check-privacy.sh` command
- **Check**: `nix develop -c bash scripts/check-privacy.sh` (walkthrough step 1, clean checkout at 98ae1b71a830cde741dcbc6ad6b5e533a48adfa0)
- **Observed**: success state — `ok tree: git status --porcelain は空`, `ok index: ... 例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ`, all other checks ok, `check-privacy: すべて ok`, exit 0.

### SC2 — `scripts/tests/check-privacy-test.sh` (run as `nix develop -c bash scripts/tests/check-privacy-test.sh`) ends with `check-privacy-test: N 件すべて期待どおり`, keeps every existing case unchanged, and pins these cases: pass — a copy tracking `.project/build/verify-ledger.jsonl`; pass — a copy tracking `.project/archive/001-x/build/verify-ledger.jsonl`; pass — a copy tracking two archived ledgers `.project/archive/001-x/build/verify-ledger.jsonl` and `.project/archive/002-y-z/build/verify-ledger.jsonl`; fail with `NG index:` naming the path — each of `.project/archive/01-x/build/verify-ledger.jsonl`, `.project/archive/0001-x/build/verify-ledger.jsonl`, `.project/archive/001-X/build/verify-ledger.jsonl`, `.project/archive/001-x/sub/build/verify-ledger.jsonl`, `.project/archive/001-x/build/other.jsonl`, `.project/archive/001-x/build/verify-ledger.log`, `.project/archive/build/verify-ledger.jsonl`, `nested/.project/archive/001-x/build/verify-ledger.jsonl`.: pass
- ✅ Recorded orchestrator Verify ends `check-privacy-test: 55 件すべて期待どおり` (exit 0), with tail lines e.g. `ok   .project/archive/build/verify-ledger.jsonl を追跡に足す（exit 1、NG index: と .project/archive/build/verify-ledger.jsonl）` and the `nested/.project/archive/001-x/...` equivalent; all 3 pass cases and 8 fail cases present (scripts/tests/check-privacy-test.sh:243, :249-258); existing cases unchanged. E1 (criterion SC2): `01-x` and `0001-x` fail cases pass the harness. E2 (criterion SC2): `001-X` fails; match is anchored on the whole path with `LC_ALL=C`. E3 (criterion SC2): `sub/`, `archive/build/`, `nested/` prefix, `other.jsonl` and `.log` all fail with `NG index:` and the path line. E4 (criterion SC2): two archived ledgers pass together. N1 (criterion SC2): every non-ledger `.jsonl`/`.log` under `.project/archive/` in the cases fails with `NG index:`, and `is_data_file` is unchanged so all other data extensions still fail.
- **Surface**: `scripts/check-privacy.sh` command
- **Check**: `nix develop -c bash scripts/tests/check-privacy-test.sh` (walkthrough step 2; recorded isolated orchestrator Verify output reused, not re-run)
- **Observed**: each SC2 case reports `ok` (fail cases: exit 1, `NG index:` and the offending path); final line `check-privacy-test: 55 件すべて期待どおり`.

### SC3 — Every other check in `scripts/check-privacy.sh` (tree in both scopes, `*.tsv` allowlist, out-of-scope paths, code, crates, deps) behaves as before, and `bash scripts/check-provenance.sh` still passes.: pass
- ✅ Diff changes only the index data-file exemption, header comment and `ok index:` message; `is_data_file`/`is_generated` and all other checks unchanged; pre-existing cases (tree both scopes, tsv, out-of-scope, code, crates, deps) still pass in the recorded 55-case run; strict and generated-scope runs both show all other checks ok; `bash scripts/check-provenance.sh` → `check-provenance: ok`, exit 0. E6 (dismissed) and N3 (dismissed): nothing further to judge.
- **Surface**: `scripts/check-privacy.sh` command
- **Check**: `bash scripts/check-provenance.sh` (walkthrough step 3) plus the strict `nix develop -c bash scripts/check-privacy.sh` run
- **Observed**: `check-provenance: ok`, exit 0; strict check-privacy lines for tree, tsv, out-of-scope, code, crates and deps all `ok`.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: none
