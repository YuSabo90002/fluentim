# Final Review — reused full wave

Reviewed HEAD: a2de3506821b45d4bb6a48b46a1b3d0f2ef64361
Overall verdict: pass
Source review: .project/review/wave-1.cycle1.md
Source commit: 98ae1b71a830cde741dcbc6ad6b5e533a48adfa0

## Success criteria

### SC1 — In a checkout of the reviewed HEAD — which tracks both `.project/build/verify-ledger.jsonl` and `.project/archive/001-rename-to-fluentim/build/verify-ledger.jsonl` — running `nix develop -c bash scripts/check-privacy.sh` (strict default scope) exits 0, and its `check-privacy: ok index:` line names the allowed ledger paths (the active path and the archived shape).

- **Verdict**: met
- **Check**: `nix develop -c bash scripts/check-privacy.sh` (walkthrough step 1, clean checkout at 98ae1b71a830cde741dcbc6ad6b5e533a48adfa0)
- **Observed**: success state — `ok tree: git status --porcelain は空`, `ok index: ... 例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ`, all other checks ok, `check-privacy: すべて ok`, exit 0.
- **Reference**: .project/review/wave-1.cycle1.md — SC1; evidence: Strict run in the clean reviewed-HEAD sidecar exited 0 with every line `check-privacy: ok ...` and the `ok index:` line naming `.project/build/verify-ledger.jsonl` and `.project/archive/NNN-slug/build/verify-ledger.jsonl`. E5 (dismissed) and N2 (dismissed): no rulings to judge beyond this command.
- **Finding**: none
- **Fix direction**: none
- **Surface**: `scripts/check-privacy.sh` command

### SC2 — `scripts/tests/check-privacy-test.sh` (run as `nix develop -c bash scripts/tests/check-privacy-test.sh`) ends with `check-privacy-test: N 件すべて期待どおり`, keeps every existing case unchanged, and pins these cases: pass — a copy tracking `.project/build/verify-ledger.jsonl`; pass — a copy tracking `.project/archive/001-x/build/verify-ledger.jsonl`; pass — a copy tracking two archived ledgers `.project/archive/001-x/build/verify-ledger.jsonl` and `.project/archive/002-y-z/build/verify-ledger.jsonl`; fail with `NG index:` naming the path — each of `.project/archive/01-x/build/verify-ledger.jsonl`, `.project/archive/0001-x/build/verify-ledger.jsonl`, `.project/archive/001-X/build/verify-ledger.jsonl`, `.project/archive/001-x/sub/build/verify-ledger.jsonl`, `.project/archive/001-x/build/other.jsonl`, `.project/archive/001-x/build/verify-ledger.log`, `.project/archive/build/verify-ledger.jsonl`, `nested/.project/archive/001-x/build/verify-ledger.jsonl`.

- **Verdict**: met
- **Check**: `nix develop -c bash scripts/tests/check-privacy-test.sh` (walkthrough step 2; recorded isolated orchestrator Verify output reused, not re-run)
- **Observed**: each SC2 case reports `ok` (fail cases: exit 1, `NG index:` and the offending path); final line `check-privacy-test: 55 件すべて期待どおり`.
- **Reference**: .project/review/wave-1.cycle1.md — SC2; evidence: Recorded orchestrator Verify ends `check-privacy-test: 55 件すべて期待どおり` (exit 0), with tail lines e.g. `ok   .project/archive/build/verify-ledger.jsonl を追跡に足す（exit 1、NG index: と .project/archive/build/verify-ledger.jsonl）` and the `nested/.project/archive/001-x/...` equivalent; all 3 pass cases and 8 fail cases present (scripts/tests/check-privacy-test.sh:243, :249-258); existing cases unchanged. E1 (criterion SC2): `01-x` and `0001-x` fail cases pass the harness. E2 (criterion SC2): `001-X` fails; match is anchored on the whole path with `LC_ALL=C`. E3 (criterion SC2): `sub/`, `archive/build/`, `nested/` prefix, `other.jsonl` and `.log` all fail with `NG index:` and the path line. E4 (criterion SC2): two archived ledgers pass together. N1 (criterion SC2): every non-ledger `.jsonl`/`.log` under `.project/archive/` in the cases fails with `NG index:`, and `is_data_file` is unchanged so all other data extensions still fail.
- **Finding**: none
- **Fix direction**: none
- **Surface**: `scripts/check-privacy.sh` command

### SC3 — Every other check in `scripts/check-privacy.sh` (tree in both scopes, `*.tsv` allowlist, out-of-scope paths, code, crates, deps) behaves as before, and `bash scripts/check-provenance.sh` still passes.

- **Verdict**: met
- **Check**: `bash scripts/check-provenance.sh` (walkthrough step 3) plus the strict `nix develop -c bash scripts/check-privacy.sh` run
- **Observed**: `check-provenance: ok`, exit 0; strict check-privacy lines for tree, tsv, out-of-scope, code, crates and deps all `ok`.
- **Reference**: .project/review/wave-1.cycle1.md — SC3; evidence: Diff changes only the index data-file exemption, header comment and `ok index:` message; `is_data_file`/`is_generated` and all other checks unchanged; pre-existing cases (tree both scopes, tsv, out-of-scope, code, crates, deps) still pass in the recorded 55-case run; strict and generated-scope runs both show all other checks ok; `bash scripts/check-provenance.sh` → `check-provenance: ok`, exit 0. E6 (dismissed) and N3 (dismissed): nothing further to judge.
- **Finding**: none
- **Fix direction**: none
- **Surface**: `scripts/check-privacy.sh` command
