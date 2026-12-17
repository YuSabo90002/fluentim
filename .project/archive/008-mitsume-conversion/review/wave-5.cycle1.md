# Review — wave 5, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: immutable patch. The review used the combined checkout at review HEAD bebe9a0da14f0de327ddce362f220d7ba7afa7c9 (branch `gsd-path-verify/wave-5-cycle-1`) with report-write authority only. The reviewer re-ran no task Verify, project Verify, nix build, evaluation, D-Bus harness or latency measurement. The evidence is the recorded ledger output, `git show`/`git diff` of the landing commits, file reads, and E8 greps at the review HEAD.

## T011 — 評価から前の既定 (zenz) の経路と fluentim-runtime の使用を消し、zenz の報告を読むだけの記録にする: pass

- ✅ Identity: `git rev-parse 6a9d4b0^` is `dbe2812ee008a7d52d01650d194654c3542a9a7c`, which equals the task `base` and the brief.
  - `git diff --stat 6a9d4b0 HEAD -- crates/eval nix/eval.nix Cargo.lock docs/evaluation.md` changes only `Cargo.lock`. That change is T012's own deletion of 79 lines.
  - Every other judged T011 file at HEAD therefore has the same blob as the landing commit. `Cargo.lock` was judged at 6a9d4b0.
- ✅ Changed paths: `git show --stat 6a9d4b0` lists 22 product paths. All are under `crates/eval/src`, `crates/eval/tests`, `crates/eval/Cargo.toml`, `nix/eval.nix`, `Cargo.lock` and `docs/evaluation.md`, which are the declared `files`.
  - No files were added (`--diff-filter=AR` is empty). Two files were deleted: `src/golden.rs` and `tests/golden_bits.rs`.
  - The task-file hunks are `@@ -4,9 +4,9` (status, agent and base) and `@@ -259,3 +259,100` (Log append only).
- ✅ Verify evidence: the ledger entry for 6a9d4b0 has `result: pass` and `exit_code: 0`, in sidecar `gsd-path-verify/task-t011-verify` at base dbe2812. Its `command` is byte-identical to the task's Verify block.
  - The evidence file `T011/manual-2026-12-17T064635+0000/verify.json` contains three regression Verifies, T005, T008 and T009, each with exit 0.
  - It also records the retirements T001, T003, T006 and T010 → T011, which match the plan-approved `supersedes`.
  - The stdout contains `check-nix-output: ok`, `check-inference-libs: ok`, harness `ALL PASSED` and `check-provenance: ok`. All 37 `test result:` lines report 0 failed.
- ✅ T011/AC1: the ledger shows `cargo test --locked -p fluentim-eval` passing. At 6a9d4b0, `git grep -nE 'fluentim[-_]runtime|Engine::load|EngineOptions|FLUENTIM_DICT|FLUENTIM_ZENZ|system\.dict' -- crates/eval nix/eval.nix` returns nothing (rc 1). `crates/eval/Cargo.toml` no longer lists `fluentim-runtime`.
- ✅ T011/AC2: the recorded Verify passed each of these steps in its `set -o pipefail` chain joined by `&&`:
  - `--compare` printed `compare: identical` for `m008-mitsume-reduced.txt` and for `mitsume-v1-nano-x86_64-reduced.txt`.
  - `cmp` of the `--default-check` output matched `m008-default-check.txt`.
  - `cmp` of the sweep `command:` rerun matched `m008-mitsume-dev-sweep.txt`.
  - `--engine zenz` exited 2.
  - `args:` of `m008-mitsume-reduced.txt` is `--engine mitsume --adapter ime … --threshold-nats 1.0 --strong-nats 3.0`, read at HEAD. Its identical `--compare` therefore proves that `--strong-nats` parses with `--adapter ime`.
- ✅ T011/AC3: `docs/evaluation.md:787` lists the read-only records: every `runtime: own` report including `m008-previous*.txt`, the `sweet-zenz` and no-runtime reports, and `m008-mitsume.txt`, whose 10 removed slice lines no longer reproduce. The same section lists the removed options and the commands that still reproduce. The Verify step `grep -qi 'read-only' docs/evaluation.md` passed.
- ✅ T011/AC4: the replacement check ran in the Verify: `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` exited 1, `grep -c '^fluentim-eval: error: '` counted 1, and `read-only record` was present.
  - The recorded T001, T003, T006 and T010 regression failures from attempt 1 failed only at that same line, as the Log entries show.
  - The rest of the four retired Verifies is in the chain and passed:
    - `cargo test` of `fluentim-mitsume` and `sweet-fcitx5`, and the D-Bus harness (`ALL PASSED`).
    - `check-nix-output`, `check-inference-libs`, the `english.dat` cmp, the five notices, `check-provenance`, `check-privacy` (generated scope), and no `scripts/check-ime-free.sh`.
    - The quality-threads-8 result hash equals the hash in `mitsume-v1-nano-x86_64-reduced.txt`, and the three T001 `docs/m008-mitsume.md` lines are present.
    - The `--adapter ime --slices --ablation` reduced-run greps passed, including no `slice net_slang.tsv`, and `--sweep … --typing-split test` exited 2.
    - The T010 harness, README and doc greps passed.
- ✅ T011/IF1: `crates/eval/Cargo.toml` (HEAD = landing) has no `fluentim-runtime`. Its `fluentim-rule` dependency is commented "Only the judge seam". The only `fluentim_rule` imports in `crates/eval` are `Judge`, `Request`, `Response`, `SpanCandidate`, `SegmentView` and `FixedSpan`, and there is no `Engine` (git grep at 6a9d4b0). T012 later deleted `crates/runtime` and `crates/rule/src/engine.rs`.
- ✅ T011/IF2: `crates/eval/src/cli.rs:60` has `IME_ONLY = ["--strong-nats"]`, and `cli.rs:442-444` makes it a usage error without `--adapter ime`. `cli.rs:83-92` takes the IME-adapter defaults from `sweet_fcitx5::MITSUME_THRESHOLD_NATS` and `MITSUME_STRONG_NATS`. The `args:` of the run produced by the Verify matched `--strong-nats [0-9]`.
- ✅ T011/IF3: the sweep file's line 1 is `command: fluentim-eval --engine mitsume --adapter ime --subset full … --sweep --reference eval/baseline/m008-previous-dev.txt`. The Verify reran it and `cmp` matched byte for byte. The file is not in the T011 diff, so it is unedited.
- ✅ T011/IF4: `eval/baseline/m008-previous-dev.txt` is not changed by 6a9d4b0 or adaa299, so the committed verbatim report stays as recorded. It is a read-only record now (docs/evaluation.md:787).
- ✅ T011/IF5: the `--default-check` file-only output equals `m008-default-check.txt` (cmp in the Verify). None of the three input files is changed by this wave.
- ✅ T011/IF6: `cli.rs:204-222` sets the no-argument default to `--engine mitsume --adapter ime`. `canonical_args` always writes `--engine mitsume` (coder Log, and the `args:` of `m008-mitsume-reduced.txt`). Legacy `args:`/`runtime: own` reports are refused with one line (`compare.rs:55,83`).
- ✅ T011/IF7: `unshare -rn fluentim-eval --compare eval/baseline/m008-mitsume-reduced.txt` printed `compare: identical`. This was recorded in the T011 Verify and again in the T012 Verify and its T011 regression.
- ✅ Judgment prohibition N7 (SC5): T011 adds no file. It removes the 10 slices that read sweet-engine tables and phrases together with their `include_str!` (coder Log). The E8 grep at HEAD finds no table name in a `crates/eval` read path.

Warnings (non-blocking):
- `eval/baseline/m008-mitsume.txt` (committed in wave 4) no longer reproduces under `--compare`, because the 10 removed slice lines are no longer printed. This follows planned interpretation (g) and is documented as a read-only record. `--default-check` still reads it, and the INTENT "Do not break" list names only `m008-mitsume-reduced.txt` and the M006 reports as reproducible.

Contract violations (blocking):
- none

## T012 — IME とパッケージから sweet-engine の変換と辞書、sweet-dictc、system.dict、zenz、converter キー、fluentim-runtime を消し、通知と検査と文書を直す: pass

- ✅ Identity: `git rev-parse adaa299^` is `5c7b70dc2b022b92b9c669e74b555b7be3a13f32`, which equals the task `base` and the brief. `git diff --stat adaa299 HEAD` over every T012 product path is empty: bebe9a0 touches only `.project/`. Every judged file at HEAD therefore has the same blob as the landing commit.
- ✅ Changed paths: `git show --stat adaa299` lists 46 product paths.
  - All are within the declared `files`: `crates/fcitx5/{Cargo.toml,CMakeLists.txt,cpp/engine.cpp,src/{lib,config,worker}.rs,tests/{config_txt.rs,worker.rs,dbus_harness.py}}`, `crates/rule/**`, `crates/runtime/**`, `crates/dictc/**`, `Cargo.toml`, `Cargo.lock`, `nix/package.nix`, `scripts/{check-nix-output.sh,check-provenance.sh,privacy-tsv-allowlist.tsv}`, `assets/licenses/sudachidict.txt`, `README.md`, `docs/walkthrough.md` and `docs/m008-mitsume.md`.
  - No files were added.
  - The task-file hunks are `@@ -4,9 +4,9` (status, agent and base) and `@@ -97,3 +97,154` (Log append only).
  - `git diff --stat dbe2812 HEAD -- crates/engine` is empty.
- ✅ Verify evidence: the ledger entry for adaa299 has `result: pass` and `exit_code: 0`, in sidecar `gsd-path-verify/task-t012-verify` at base 5c7b70d. Its `command` is byte-identical to the task's Verify block.
  - The evidence file `T012/manual-2026-12-17T090000+0000/verify.json` contains regression Verifies for T002, T005, T007, T008 and T009, each with exit 0.
  - It also contains a T011 regression (exit 0, `supersedes: [T001, T003, T010]`) whose command is byte-identical to T011's Verify.
  - It records the retirements T001, T003 and T010 → T011, and T004 → T012. T006 shares no file with T012, so it needs neither a rerun nor a retirement.
  - The stdout contains `check-nix-output: ok`, `check-inference-libs: ok`, harness `ALL PASSED`, `check-privacy-test: 55 件すべて期待どおり` and `check-provenance: ok`. All 83 `test result:` lines report 0 failed.
- ✅ T012/AC1: the Verify chain passed every step:
  - `check-nix-output.sh` and `check-inference-libs.sh` printed ok.
  - `nix build .#mitsume-english-dat --rebuild` succeeded, and `cmp` with the installed `english.dat` matched.
  - All nine notices are present and non-empty (`test -s`).
  - `sudachidict.txt` no longer contains `Sweet IME selects`.
  - The Mozc notice head (`nix/package.nix:66-77`) and `assets/licenses/sudachidict.txt:10-14` both describe Mitsume's lexicon, installed unmodified, with the original notices following unchanged (N3 attribution kept).
  - `scripts/check-nix-output.sh` checks both texts (`notice dictionary-oss.txt "Mitsume's lexicon" …`).
  - README.md:198 documents `nix build .#mitsume-english-dat --rebuild`, and README.md:196 documents `englishCount`.
  - `docs/m008-mitsume.md:90` reads exactly `english.dat in the IME: unused`.
- ✅ T012/AC2: the Verify's `find "$out" -name system.dict -o -name 'zenz-v3.1-*'` found nothing. `check-nix-output.sh` now also rejects `system.dict`, `zenz-v3.1-*` and `zenz*.txt`.
  - `crates/runtime` and `crates/dictc` are absent at HEAD (`ls crates`: engine, eval, fcitx5, input, log, mitsume, rule). `crates/engine` and `crates/engine/src/paths.rs` remain.
  - The two E8 greps in the Verify passed, and the reviewer's E8 greps at HEAD also find nothing (see SC5).
  - `cargo test --workspace --locked`, the D-Bus harness, `check-privacy-test.sh`, `check-privacy.sh` (generated scope) and `check-provenance.sh` passed in the chain.
  - adaa299 appends a 21-row T012 table to `docs/m008-mitsume.md` § N5 and deletes nothing from that file. The table lists every removed or changed harness scene and test with its reason: (1a), (1b), (10)–(10c), (18) `cycle_scene`, the `sweet: ` repeats, (L3)/(L5), the `config_txt.rs` and `worker.rs` cases, the four `crates/rule/tests` files, `engine_is_send`, and the `crates/runtime` and `crates/dictc` tests.
- ✅ T012/AC3: `git grep -nF '`GitHub`' -- README.md docs/walkthrough.md` finds nothing (Verify step). The text now shows `KeyBoard` at README.md:24 and docs/walkthrough.md:435, 443, 475, 663, 799 and 809. DOCS-AUDIT rows 9–11 carry `T012` (bebe9a0).
- ✅ T012/AC4: `crates/rule/src/engine.rs` is absent, and `crates/rule/src/judge.rs:22` has `pub struct Request`.
  - The Verify ran `cargo test --workspace --locked`, which passed. It also ran `--compare eval/baseline/m008-mitsume-reduced.txt`, which printed `compare: identical`. That `--compare` replaces T004's zenz compare, and T004 is retired → T012 in the evidence.
  - The regression Verifies of T002, T005, T007, T008 and T009 passed (exit 0).
  - The `docs/m008-mitsume.md` diff only adds lines, so the E4 `carried|dropped` lines and the T005, T007 and T008 lines are untouched.
  - README keeps `englishCount` and the rebuild command (README.md:196, 198).
- ✅ T012/IF1: `check-nix-output.sh` passed. It checks the four pinned files against `modelHashes` and checks that `english.dat` is present. The Verify's `cmp` with `.#mitsume-english-dat` matched. The T011 regression used `FLUENTIM_TEST_MITSUME="$mn"` (`.#mitsume-v1-nano`) and `FLUENTIM_TEST_MITSUME_IME` set to the installed bundle.
- ✅ T012/IF2: the Verify's loop over the notices passed `test -s` for `mitsume-engine`, `mitsume-v1-nano`, `mitsume-single-kanji`, `mitsume-signs` and `ggml`, plus the four existing notices. They are installed at `nix/package.nix:126-136`.
- ✅ T012/IF3: this item is read under the task Approach and the PLAN Wave 5 goal, which remove the `converter` key. `KEYS` (`config.rs:88-108`) no longer holds `converter` or the zenz key, and `REMOVED_KEYS` (`config.rs:115`) ignores both with one warning each.
  - The rest of the bullet holds: `pub enum Converter { Sweet, Mitsume }` (`config.rs:70`), `key()` returns `"sweet"`/`"mitsume"` (`config.rs:83-88`), and `Settings.converter` (`config.rs:208`).
  - `MITSUME_THRESHOLD_NATS` is at `config.rs:48`. Both `Converter` and `MITSUME_THRESHOLD_NATS` are re-exported at `lib.rs:63-64`.
  - With no `threshold_nats` line the value is `MITSUME_THRESHOLD_NATS` (`config.rs:218`; test `without_threshold_or_strong_line_the_mitsume_values_hold`, listed in N5).
- ✅ T012/IF4: the Verify stdout contains `check-inference-libs: ok`, run in the devShell against `nix build .#fluentim`.
- ✅ T012/IF5: `crates/rule/src/judge.rs` defines `SpanCandidate`, `FixedSpan`, `Request`, `SegmentView`, `Response` and `Judge` (lines 9-65). `crates/rule/src/lib.rs:39` re-exports them with unchanged names.
- ✅ T012/IF6: `Settings::default()` sets `converter: Converter::Mitsume`, `threshold_nats: MITSUME_THRESHOLD_NATS` and `strong_nats: MITSUME_STRONG_NATS` (`config.rs:216-229`). `worker.rs` `the_judge_is_mitsume` passed under `cargo test --workspace`.
- ✅ T012/IF7: the § N5 lines of T005 and T010 are kept because the `docs/m008-mitsume.md` diff only adds lines (0 removed). The T012 lines are appended.
- ✅ T012/IF8: `crates/runtime` is deleted and `crates/rule/src/engine.rs` is deleted. `Cargo.toml` members are engine, fcitx5, rule, input, log, eval and mitsume. `git grep 'fluentim[-_]runtime'` over crates, `Cargo.toml`, nix and `flake.nix` (excluding `crates/engine`) is empty.
- ✅ Owner-ruled key spelling: `REMOVED_KEYS = &["converter", concat!("zenz", "_model")]` (`config.rs:115`) and the harness `ZENZ_KEY = "zenz" + "_model"` (`dbus_harness.py:1017`) are accepted under the orchestrator-recorded owner ruling in the T012 Log, so this is not a finding.
  - No zenz model handling code remains. `git grep -nE 'FLUENTIM_DICT|FLUENTIM_ZENZ|gguf|fluentim_runtime|Engine::load|rule::Engine|engine::Engine'` over crates, nix and `flake.nix` (excluding `crates/engine`) matches only the harness's `unset FLUENTIM_DICT FLUENTIM_ZENZ` (`run-dbus-harness.sh:52`).
  - Every other `zenz` hit in `crates/fcitx5`, `crates/rule` and `crates/mitsume` is a comment, the removed-key warning, or an absence assertion. The `logic.rs:171` "zenz top" is a doc comment on the generic top-candidate rule.
  - `lib.rs` (`+` lines) loads only `load_mitsume()` into `JudgeWorker::with_key(MITSUME_KEY, …)`.
- ✅ Judgment prohibition N7 (SC5): adaa299 adds no file and does not touch `crates/engine`. `use sweet_engine::paths;` (`crates/fcitx5/src/lib.rs:55`) is the only `sweet_engine::` import outside `crates/engine`, and no C ABI symbol was renamed (`ffi.rs` is not in the diff).
  - The Mitsume path reintroduces no lattice or dictionary code: the diff deletes 6713 lines and adds 493, and the additions are config, test, harness, docs and nix edits.

Warnings (non-blocking):
- T012/IF3 still describes the pre-T012 `converter` key contract ("in `KEYS` immediately before `zenz_model`", "default `sweet` until T010"), and that contradicts the task's own Approach. It passed on the Approach reading. The interface text needs tightening if the task file is reused.
- `crates/fcitx5/src/ffi.rs:19-20` still has a stale doc comment ("system.dict and the zenz models are loaded only for `converter = sweet`"). The file is outside T012's `files` (the coder Log notes it), and the E8 greps do not match it. It is a comment, not code.

Contract violations (blocking):
- none

## Intent coverage

### SC4 — The installed package carries the Mitsume, Mozc, SudachiDict, Unicode and (when shipped) ggml notices and an `english.dat` whose documented rebuild command from the SCOWL list reproduces it byte for byte; the provenance, Nix output and privacy checks pass.: pass
- ✅ The T012 Verify (ledger adaa299, exit 0) covered every part of the criterion:
  - Notices: `test -s` passed for `mitsume-engine`, `mitsume-v1-nano`, `mitsume-single-kanji` (Mozc BSD-3-Clause), `mitsume-signs` (Unicode), `ggml`, `dictionary-oss` (Mozc), `sudachidict`, `english-words` and `sweet-ime`.
  - `english.dat`: `nix build .#mitsume-english-dat --rebuild` succeeded and `cmp` with the installed `english.dat` matched. The rebuild command is documented at README.md:198.
  - Checks: `check-nix-output: ok`, `check-provenance: ok`, `check-privacy.sh` (generated scope) passed, and `check-privacy-test` passed 55/55.
- ✅ E7 (criterion SC4): `english.dat` is built in Nix from SCOWL with the fixed `englishCount` (README.md:196). Two builds are identical (`--rebuild`), and it is recorded as unused (`docs/m008-mitsume.md:90`).
- ✅ N3 (criterion SC4): the Mozc and SudachiDict notices keep their original texts (Mozc README appended unchanged at `nix/package.nix:78-80`; SudachiDict notice follows the header). The lexicon is installed unmodified.

### SC5 — No fluentim crate imports sweet-engine's converter or dictionary types, no `sweet-dictc` crate or Nix dictc step remains, and no fluentim crate reads any of the sweet-authored tables or the two `eval/*.tsv` files.: pass
- ✅ E8 absence check over its stated search space: every workspace crate except `crates/engine` (src, tests, build.rs, Cargo.toml), plus `nix/` and `flake.nix`, at review HEAD bebe9a0.
  - `git grep -nE 'sweet_engine::'` matches only `crates/fcitx5/src/lib.rs:55: use sweet_engine::paths;`, so there is no `Conversion`, `Converter`, `Dictionary`, `lattice` or `dict` import.
  - `git grep -nE 'sweet[-_]dictc|crates/dictc|dictc'` finds no match.
  - `git grep -nE 'compounds\.tsv|cost_adjustments\.tsv|vrchat\.tsv|tech_terms\.tsv|net_slang\.tsv|emoji\.tsv|everyday\.tsv|newwords\.tsv'` matches only two comments that say those tables are not read: `crates/input/src/english.rs:4` and `crates/input/tests/words.rs:14`. Neither is a read path.
  - The result is zero matches in read paths, which is absent. The ledger Verify's two E8 greps also passed.
- ✅ N7 (judgment): no file was added in this wave. `crates/engine` is unchanged since the milestone start (dbe2812), `paths` was not moved, and `ffi.rs` (the C ABI) is untouched. No fluentim crate has lattice or dictionary code under another name: `crates/runtime` and `crates/dictc` are deleted, `crates/rule/src` is `judge`/`logic`/`punct`/`rule`/`stable`/`values`, and `sweet-engine` is a dependency only of `crates/fcitx5/Cargo.toml:12`, for `paths`.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T012/IF3 has stale `converter`-key interface text that contradicts its Approach (passed on the Approach reading). `crates/fcitx5/src/ffi.rs:19-20` has a stale comment about `converter = sweet`, outside T012's files. `m008-mitsume.txt` no longer reproduces under `--compare` because of the planned slice removal (interpretation (g); it stays readable by `--default-check`).
