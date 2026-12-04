# Review — wave 2, cycle 1

Repo root: /home/yuta/Documents/fluentim
Review base: f55d868848bab64fe1140c1a7624addded9597bc
Inspection mode: reconstructed product — task T003 base 7c4548dd17f5bbff8d97ff2181d8ca0e95d4c900, landing 38f3c28a4b92a5c749b8dea5b5ddf1ea4dcd0fc1 (`git rev-parse 38f3c28^` = 7c4548dd…, equal to task `base`); diff `git diff 7c4548dd 38f3c28`; Verify evidence = orchestrator isolated Verify in the T003 Log and `.project/build/verify-ledger.jsonl` line 4 (commit 38f3c28…, base 7c4548dd…, result pass). Task Verify and project Verify not re-run.

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 1

## T003 — check-privacy.sh で追跡中のパイプライン検証台帳 1 本だけを許し、ほかの *.jsonl などは落とし続ける: pass

- ✅ T003/AC1 — `scripts/check-privacy.sh:134` adds `readonly INDEX_DATA_EXEMPT=".project/build/verify-ledger.jsonl"`; index loop `scripts/check-privacy.sh:238` skips only `[ "$path" = "$INDEX_DATA_EXEMPT" ]` (literal whole-string equality, no glob/prefix/basename); ok message at `:245` keeps the `check-privacy: ok index:` prefix and names the ledger path. Recorded Verify: test case `.project/build/verify-ledger.jsonl を追跡する` passes (exit 0) within `45 件すべて期待どおり`; regression T001 Verify output shows `check-privacy: ok index: ... （例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl の 1 本だけ）` and `check-privacy: すべて ok` in a checkout that tracks the ledger (`git ls-files .project/build` lists it).
- ✅ T003/AC2 — `is_data_file` (`scripts/check-privacy.sh:137-142`) unchanged, so any other tracked `*.jsonl`/`*.log`/dict/model path still enters `data_hits` and is printed under `bad "index: git ls-files に辞書・モデル・ログのファイルがあります:"`. Recorded Verify: cases `.project/other.jsonl`, `.project/build/other.jsonl`, `data/x.jsonl` each `ok (exit 1、NG index:)`; `.gitignore` ignores only `/data/*.dict` and `/data/*.swz` under data/, so `data/x.jsonl` is really tracked by `git add -A` in `run_case`.
- ✅ T003/AC3 — `scripts/tests/check-privacy-test.sh:160-170` adds `track_ledger` (creates a one-line JSON when absent, `git add -f`) and five fail-case mutators each also tracking the ledger; `:211-216` adds the pass case plus fail cases for `.project/other.jsonl`, `.project/build/other.jsonl`, `data/x.jsonl`, and exact-match cases `.project/build/verify-ledger.log` and `nested/.project/build/verify-ledger.jsonl`. Diff to this file is additions only (header comment + new functions + new `run_case` lines); 39 pre-existing cases untouched; recorded output ends `check-privacy-test: 45 件すべて期待どおり`.
- ✅ T003/AC4 — the only code change in `scripts/check-privacy.sh` is the readonly variable, the one `continue` line in the index data loop, and the ok message text; `is_data_file`, `is_generated`, tree (both scopes), `*.tsv` allowlist, out-of-scope paths, code, crates, deps checks are byte-identical in the diff. Recorded `CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh` ends `check-privacy: すべて ok` (exit 0) with every check line `ok`.
- ✅ T003/AC5 — `git grep -i -n -e sekkai -e tacitype -- scripts` in the review sidecar printed nothing (rc=1); recorded Verify's final `! git grep ...` step passed (exit 0).
- ✅ T003/IF1 — Interface contract is `None`; no cross-task shape changed.
- ✅ User ruling "この 1 本だけ許す（推奨）" — exactly one path allowed, every other tracked .jsonl/.log/dict/model (including other `.project/` paths) still rejected; both directions pinned by the test (see AC1–AC3).
- ✅ P001 resolution — the ledger entry for reviewed commit 96125fcb… (line 3, result fail) failed only in the index check on `.project/build/verify-ledger.jsonl` (task Context diagnosis); with the exemption, the same check passes on a checkout tracking the ledger (regression T001 Verify output above). Whether the full project Verify passes is left to ship's fresh final review.

Warnings (non-blocking):
- The fail-case marker check only greps `NG index:`, not the specific offending path; the listing of the path is shown by code reading (`printf '  %s\n' "${data_hits[@]}"`), not by the test. Does not defeat a criterion.

Contract violations (blocking):
- none — changed paths are `scripts/check-privacy.sh`, `scripts/tests/check-privacy-test.sh` (both in `files`) and the T003 task file, where only `status`, `agent`, `base` changed plus append-only Log entries.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: fail-case tests assert the `NG index:` marker but not the offending path name.
