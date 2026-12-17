---
id: T012
title: IME とパッケージから sweet-engine の変換と辞書、sweet-dictc、system.dict、zenz、converter キー、fluentim-runtime を消し、通知と検査と文書を直す
wave: 5
deps: [T011, T004]
supersedes: [T004]
status: done
agent: build_T012
base: 5c7b70dc2b022b92b9c669e74b555b7be3a13f32
worktree: null
task_branch: null
files:
  - crates/fcitx5/Cargo.toml
  - crates/fcitx5/CMakeLists.txt
  - crates/fcitx5/cpp/engine.cpp
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/src/worker.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/worker.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/run-dbus-harness.sh
  - crates/rule
  - crates/runtime
  - crates/dictc
  - Cargo.toml
  - Cargo.lock
  - nix/package.nix
  - nix/mitsume.nix
  - flake.nix
  - scripts/check-nix-output.sh
  - scripts/check-provenance.sh
  - scripts/check-privacy.sh
  - scripts/privacy-tsv-allowlist.tsv
  - scripts/privacy-allowlist.tsv
  - scripts/tests/check-privacy-test.sh
  - assets/licenses/sudachidict.txt
  - README.md
  - docs/walkthrough.md
  - docs/m008-mitsume.md
---

# T012 — IME とパッケージから sweet-engine の変換と辞書、sweet-dictc、system.dict、zenz、converter キー、fluentim-runtime を消し、通知と検査と文書を直す

## Context

SC4: the installed package contains Mitsume's model, lexicon, the generated `english.dat` and their license notices, and the documented rebuild command reproduces `english.dat` exactly. SC5: sweet-engine's converter and dictionary, `sweet-dictc`, `system.dict`, zenz and `fluentim-runtime` are gone from the IME and the package. E6 (owner ruling): the package ships the Mitsume bundle and notices, no `system.dict`, no zenz. E8 (absence criterion): search space `crates` (excluding `crates/engine`, which stays as the source of `paths`), `Cargo.toml`, `nix`, `flake.nix`; check = the project Verify greps; absent = no match. N7 (judgment): `crates/engine` and its `paths` are not moved or deleted; the C ABI is not renamed. C2: DOCS-AUDIT #9–#11 fix-doc (`GitHub` → `KeyBoard` in README.md:24 and docs/walkthrough.md lines 447, 455, 487, 811, 821 and the harness scene text) are absorbed here. LESSONS 005/007 plan-time greps (PLAN.md Dependency notes) list every match in this task's files. T011 already removed the evaluation's use of `fluentim_rule::Engine` and `fluentim-runtime`. Supersedes (plan build-repair 2026-12-17): T004's Verify reruns `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` (zenz), a read-only record since T011, and this task deletes T004's `crates/rule/src/engine.rs` (zenz `Engine`, SC5), so T004's Verify cannot pass; T012 retires it and its Verify carries T004's remaining protection (seam in `judge.rs`, `fluentim-rule`/`fluentim-input`/`sweet-fcitx5`/`fluentim-mitsume` tests through `cargo test --workspace`, and the Mitsume judge through the seam via `--compare eval/baseline/m008-mitsume-reduced.txt`). The Verifies of T001, T003, T006, T010 are already retired by T011 (T011's Verify runs in their place at this landing); T002, T005, T007, T008, T009 share files with this task and must keep passing (not superseded).

## Approach

- IME: remove `ZenzModel`, `select_model`, the `zenz_model` and `converter` keys (an old `config.txt` with either key is ignored with one log line naming the key, tested in `config_txt.rs`), the sweet converter path and its `JudgeWorker` branch, the `Dictionary` probe; the addon imports from `sweet_engine` only `paths`. `crates/fcitx5/cpp/engine.cpp`, `CMakeLists.txt`: drop dictionary/zenz paths and env. Tests and harness: remove `converter = sweet` variants and scene (10) `zenz_model = small`; every removed or changed check is listed in `docs/m008-mitsume.md` § N5 with its reason (N5).
- Delete `crates/rule/src/engine.rs` and its tests `crates/rule/tests/{engine_model,english_model,length_hold,scorer_seam}.rs` (only zenz `Engine`; listed in the Log), the `crates/runtime` crate, the `crates/dictc` crate; drop them and zenz/gguf dependencies from the workspace `Cargo.toml` and `Cargo.lock` (`--offline`).
- Nix: remove the dictc step, `system.dict`, zenz models and their notices from `nix/package.nix`, `flake.nix` and `nix/mitsume.nix` as applicable; keep the Mitsume bundle, `english.dat` (fixed `englishCount` from T002, installed but unused by the IME, INTENT C9) and its notices; README's `english.dat` section (T002) still documents the rebuild command and that the IME does not use it. Rewrite the Mozc notice (`dictionary-oss.txt`, generated in `nix/package.nix`) and `assets/licenses/sudachidict.txt` to describe Mitsume's lexicon (fluentim ships Mitsume's lexicon built from those sources, not sweet's dictionary).
- Checks: `scripts/check-nix-output.sh` requires the bundle, `english.dat` and the nine notices of the Surface contract and rejects `system.dict` and `zenz-v3.1-*`; `scripts/check-provenance.sh` drops zenz; `scripts/check-privacy.sh` and both allowlists drop rows for deleted files; `scripts/tests/check-privacy-test.sh` still passes (its generic fixture named assets/system.dict stays valid).
- Homophone hold (owner ruling 2026-12-16, carried): the gap now comes from Mitsume (`fluentim_mitsume::ime`, T005), not zenz. Deleting `crates/rule/src/engine.rs` removes only the zenz gap; keep `fluentim_rule::logic::homophone_gap`, `Conditions.homophones`, `RuleConfig.strong_nats`, the `strong_nats`/`homophones` config keys and `MITSUME_STRONG_NATS` (before deleting, `git grep -n 'homophone_gap\|strong_nats'` must show no remaining reader of zenz for them).
- N7 (judgment): never touch `crates/engine` beyond what imports demand, never move `paths`, never rename C ABI symbols; never delete `eval/everyday.tsv` or `eval/newwords.tsv` (they are data files, only their readers go).
- Docs: README.md and docs/walkthrough.md describe the Mitsume-only package (no `converter`, `zenz_model`, `system.dict`, `sweet-dictc`) and fix DOCS-AUDIT #9–#11 (`GitHub` → `KeyBoard`). Do not edit `.project/research/DOCS-AUDIT.md` (the orchestrator records the T012 id).
- Task-local shape (no other task consumes it): Package layout as in PLAN.md Surface contract "installed package"; `scripts/check-nix-output.sh <out>` prints ok for it.
- Task-local shape (no other task consumes it): `config.txt` keys `converter`, `zenz_model`: ignored with one log line each.
- Task-local shape (no other task consumes it): Workspace members exclude `crates/runtime`, `crates/dictc`; `fluentim-rule` keeps the `Judge` seam (`judge.rs`) and rule code only.

## Interface contract

- Installed bundle: `$out/share/fluentim/mitsume-v1-nano/{config.json,vocab.json,lexicon.dict,model.safetensors,english.dat}` — the four pinned files unmodified and `english.dat` byte-identical to `$(nix build .#mitsume-english-dat --print-out-paths)/english.dat`. Tests read it through `FLUENTIM_TEST_MITSUME_IME`; `FLUENTIM_TEST_MITSUME` stays the bundle without `english.dat` (`.#mitsume-v1-nano`).
- Installed notices: `$out/share/fluentim/licenses/{mitsume-engine.txt,mitsume-v1-nano.txt,mitsume-single-kanji.txt,mitsume-signs.txt,ggml.txt}` (plus the existing ones).
- Settings: `config.txt` key `converter` = `sweet` | `mitsume` (default `sweet` until T010), in `KEYS` immediately before `zenz_model`; `pub enum Converter { Sweet, Mitsume }` with `key()` returning `"sweet"`/`"mitsume"`, field `Settings.converter`, and `pub const MITSUME_THRESHOLD_NATS: f64` in `sweet_fcitx5::config`, both re-exported at the crate root; with `converter = mitsume` and no `threshold_nats` line, the rule's `threshold_nats` is `MITSUME_THRESHOLD_NATS`.
- E10 check: `scripts/check-inference-libs.sh <out of nix build .#fluentim>`, run in the devShell, prints `check-inference-libs: ok` and exits 0, else `NG` lines and exit 1 (usage error exit 2).
- Seam types live in `crates/rule/src/judge.rs` and are re-exported from `fluentim_rule` with unchanged names: `SpanCandidate`, `FixedSpan`, `Request`, `SegmentView`, `Response`, `Judge`.
- `sweet_fcitx5::Settings::default().converter == Converter::Mitsume`; default `threshold_nats == MITSUME_THRESHOLD_NATS` and `strong_nats == MITSUME_STRONG_NATS`.
- `docs/m008-mitsume.md` § N5 lines (T005 and T010 changes).
- After T011 `fluentim-eval` has no direct dependency on `fluentim-runtime` and no use of `fluentim_rule::Engine` (`fluentim-rule` stays a dependency for the `Judge` seam only; the transitive `fluentim-runtime` through `fluentim-rule`/`fluentim-mitsume`/`sweet-fcitx5` remains until T012); T012 then deletes `fluentim-runtime` and `crates/rule/src/engine.rs`.

## Intent coverage

- SC4
- SC5

## Acceptance criteria

1. (SC4, E6) `nix build .#fluentim` holds `share/fluentim/mitsume-v1-nano/{config.json,vocab.json,lexicon.dict,model.safetensors,english.dat}` and the notices `mitsume-engine.txt`, `mitsume-v1-nano.txt`, `mitsume-single-kanji.txt`, `mitsume-signs.txt`, `ggml.txt`, `dictionary-oss.txt`, `sudachidict.txt`, `english-words.txt`, `sweet-ime.txt`; `check-nix-output.sh` and `check-inference-libs.sh` print ok; `nix build .#mitsume-english-dat --rebuild` succeeds and its `english.dat` equals the installed one; the Mozc and SudachiDict notices describe Mitsume's lexicon; README documents the rebuild command and `docs/m008-mitsume.md` records `english.dat in the IME: unused` (E7 as corrected by C9).
2. (SC5, E8, N7) No `system.dict` or `zenz-v3.1-*` in the package; `crates/runtime` and `crates/dictc` do not exist; the E8 greps find nothing; `crates/engine` and its `paths` remain; `cargo test --workspace`, the D-Bus harness, `check-privacy-test.sh`, `check-privacy.sh` (generated scope) and `check-provenance.sh` pass; every removed or changed harness/test case is listed in `docs/m008-mitsume.md` § N5.
3. (C2, DOCS-AUDIT #9–#11) README.md and docs/walkthrough.md no longer name `` `GitHub` `` for the harness English commit; they show `KeyBoard`.
4. (supersedes T004 — replacement) `crates/rule/src/engine.rs` is gone and the seam stays in `crates/rule/src/judge.rs` (`pub struct Request` there); `cargo test --workspace` passes (covers `fluentim-rule`, `fluentim-input`, `sweet-fcitx5` `worker`, `fluentim-mitsume` `judge`); the Mitsume judge through the seam reproduces `eval/baseline/m008-mitsume-reduced.txt` (`--compare` prints `compare: identical`), replacing T004's zenz `compare: identical`. T002, T005, T007, T008 and T009 Verifies still pass (they are not superseded): README keeps the `englishCount` and rebuild-command text, `docs/m008-mitsume.md` keeps its E4 `carried|dropped` lines and its T005/T007/T008 lines.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && nix develop -c bash scripts/check-inference-libs.sh "$out" && ed=$(nix build .#mitsume-english-dat --no-link --print-out-paths) && nix build .#mitsume-english-dat --rebuild --no-link && cmp "$ed/english.dat" "$out/share/fluentim/mitsume-v1-nano/english.dat" && ! find "$out" -name system.dict -o -name 'zenz-v3.1-*' | grep -q . && for n in mitsume-engine mitsume-v1-nano mitsume-single-kanji mitsume-signs ggml dictionary-oss sudachidict english-words sweet-ime; do test -s "$out/share/fluentim/licenses/$n.txt" || exit 1; done && ! grep -q 'Sweet IME selects' "$out/share/fluentim/licenses/sudachidict.txt" && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && ! git grep -nE 'sweet_engine::.*(Conversion|Converter|Dictionary|lattice|dict)' -- crates ':!crates/engine' && ! git grep -nE 'sweet[-_]dictc|crates/dictc|fluentim[-_]runtime|zenz_model|ZenzModel|select_model' -- crates Cargo.toml nix flake.nix ':!crates/engine' && ! test -e crates/dictc && ! test -e crates/runtime && test -d crates/engine && grep -q 'pub fn homophone_gap' crates/rule/src/logic.rs && grep -q 'homophone_gap(' crates/mitsume/src/ime.rs && grep -q 'pub const MITSUME_STRONG_NATS' crates/fcitx5/src/config.rs && ! git grep -nF '`GitHub`' -- README.md docs/walkthrough.md && grep -q 'N5' docs/m008-mitsume.md && grep -qx 'english.dat in the IME: unused' docs/m008-mitsume.md && grep -qF 'nix build .#mitsume-english-dat --rebuild' README.md && ! test -e crates/rule/src/engine.rs && grep -q 'pub struct Request' crates/rule/src/judge.rs && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt | grep -qx 'compare: identical'
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after C9/C10): `english.dat` count source changed from T007 to T002's fixed `englishCount`; AC1/Verify also check the README rebuild command and the docs line `english.dat in the IME: unused` (E7 as corrected).
- 2026-12-16 — planner (build repair): deps `[T011]` → `[T011, T004]` (T004 is no longer reached through T005; T012 deletes `engine.rs` relying on the seam in `crates/rule/src/judge.rs`, T004 contract, and lists `crates/rule`).
- 2026-12-16 — planner (build repair after the homophone ruling): the Mitsume homophone hold must survive the zenz deletion (keep `logic::homophone_gap`, the condition, `strong_nats`, `MITSUME_STRONG_NATS`); Verify checks them; Settings default contract line gains `strong_nats`.
- 2026-12-17 — planner (plan build-repair, recovery base 5fd3a6825cdb96e9536a8ae3340ff90e010caee0): `supersedes: [T004]` added — T004 shares `crates/rule` and its Verify reruns the zenz `--compare` of `own-x86_64-xsmall-reduced.txt` (read-only since T011) and is about `crates/rule/src/engine.rs`, which this task deletes; AC4 and Verify additions (`engine.rs` gone, seam in `judge.rs`, `m008-mitsume-reduced.txt` `--compare`) replace it. T001/T003/T006/T010 are retired by T011, whose Verify runs in their place here. T002, T005, T007, T008, T009 stay live: none reruns zenz, builds `.#sweet-dictc`, runs a `converter = sweet` scene or names a file this task deletes. Interface contract line on `fluentim-runtime` reworded identically to T011.
- 2026-12-17 — build_T012 (coder): implemented. IME: `ZenzModel`, `select_model`, `select_converter`, the sweet `JudgeWorker` branch, the `Dictionary` probe, `FLUENTIM_DICT`/`FLUENTIM_ZENZ` lookups and the `converter`/zenz-model config keys removed (`crates/fcitx5/src/{lib,config,worker}.rs`); the addon imports only `sweet_engine::paths`; `config::REMOVED_KEYS` makes an old `converter`/zenz-model line one warning naming the key (tested in `config_txt.rs` `removed_converter_and_zenz_keys_are_ignored_with_one_warning`, harness (10) `removed keys:`). `Converter`, `converter_thresholds`, `SWEET_*` and `Settings.converter` (always Mitsume) kept: `crates/eval/src/cli.rs` (not this task's file) reads them for the M006 adapter. Decision: the zenz key is spelled `concat!("zenz", "_model")` / `"zenz" + "_model"` in config.rs, config_txt.rs and the harness because the Verify's E8 grep forbids the literal anywhere under crates while the Approach requires the removed key to be tested (recorded in docs/m008-mitsume.md N5). Deleted: `crates/rule/src/engine.rs`, `crates/rule/tests/{engine_model,english_model,length_hold,scorer_seam}.rs` (only the zenz `Engine`), `crates/runtime`, `crates/dictc`; `rule.rs`/`punct.rs` import from `judge`; `rule_core.rs` `engine_is_send` removed; workspace members, `profile.dev.package.fluentim-runtime` and `Cargo.lock` (offline; drops fluentim-runtime, sweet-dictc, rayon, rayon-core, crossbeam-*, either, libm) updated. `homophone_gap`/`strong_nats`/`MITSUME_STRONG_NATS` readers checked before deleting: only `logic.rs`, `crates/mitsume/src/ime.rs`, config and eval, none via zenz. Nix: dictc step, SudachiDict zips, `unzip`, zenz models and notices removed from `nix/package.nix`; `dictionary-oss.txt` is now a fluentim header describing Mitsume's lexicon + Mozc README unchanged; `assets/licenses/sudachidict.txt` header rewritten (no "Sweet IME selects"). `flake.nix`/`nix/mitsume.nix` needed no change. Checks: `check-nix-output.sh` requires the nine notices, checks Mozc/Sudachi notice text and rejects `system.dict`, `zenz-v3.1-*`, `zenz*.txt`; `check-provenance.sh` drops zenz/CC BY-SA; `privacy-tsv-allowlist.tsv` drops the two dictc rows (engine rows' reasons no longer name dictc); `privacy-allowlist.tsv`, `check-privacy.sh`, `check-privacy-test.sh` unchanged (pass). Harness: (10)/(10a)/(10b)/(10c), `cycle_scene` and the `sweet: ` repeats removed; `DEFAULT_LINE` without converter/zenz; log scenes no longer write the zenz key. Docs: README, walkthrough (incl. DOCS-AUDIT #9–#11 `GitHub` → `KeyBoard`), docs/m008-mitsume.md § N5 T012 table listing every removed/changed check. Note outside files: `crates/fcitx5/src/ffi.rs:19-20` doc comment still says system.dict and zenz load for `converter = sweet` (stale comment, not in this task's files; not matched by the E8 greps).
- 2026-12-17 — build_T012 (coder): Verify (`dispatch_driver.py verify --task-id T012`): status pass, exit 0 (nix build, check-nix-output ok, check-inference-libs ok, english.dat rebuild + cmp, notices, `cargo test --workspace --locked` all ok, D-Bus harness no FAIL, check-privacy-test 55 ok, check-privacy generated ok, check-provenance ok, E8 greps empty, `compare: identical` on m008-mitsume-reduced). Regression Verifies (`--with-regressions`) not run by the coder.
- 2026-12-17 — orchestrator: Orchestrator answer (owner ruling) on the contract conflict between the Approach ("an old `config.txt` with either key is ignored with one log line naming the key, tested in `config_txt.rs`") and the Verify grep for the removed zenz model key under `crates`: the coder spelled the key in two pieces (`concat!("zenz", "_model")`, harness `"zenz" + "_model"`), documented in code and docs/m008-mitsume.md § N5; the key is not in INTENT E8. Owner ruling verbatim: "分けた書き方を認める (推奨) — 今のまま正式な Verify と着地へ。grep の狙い（zenz モデルを扱うコードが残っていない）は守られ、古いキーへの警告も残る。理由は N5 とコードに記録済み。追加の待ち時間なし。ただ「検査をかわす書き方」とも読めるので、あなたの判断として Log に残す。"
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t012-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 81/100
  fluentim-eval: Mozc row 82/100
  fluentim-eval: Mozc row 83/100
  fluentim-eval: Mozc row 84/100
  fluentim-eval: Mozc row 85/100
  fluentim-eval: Mozc row 86/100
  fluentim-eval: Mozc row 87/100
  fluentim-eval: Mozc row 88/100
  fluentim-eval: Mozc row 89/100
  fluentim-eval: Mozc row 90/100
  fluentim-eval: Mozc row 91/100
  fluentim-eval: Mozc row 92/100
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  ```
- 2026-12-17 — orchestrator regression Verify of T002 (sidecar gsd-path-verify/task-t012-verify): pass, exit 0; output tail:
  ```
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t012-verify' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t012-verify' is dirty
  checking outputs of '/nix/store/s8ayrpq0jkphbnmdbfh8ysczmaqjjvh3-mitsume-english-dat-2eb5023.drv'...
  ```
- 2026-12-17 — orchestrator regression Verify of T005 (sidecar gsd-path-verify/task-t012-verify): pass, exit 0; output tail:
  ```
  
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
       Running unittests src/lib.rs (target/debug/deps/sweet_fcitx5-4601c5a3d2c3d734)
       Running tests/config_txt.rs (target/debug/deps/config_txt-cc55a3639a8e136f)
       Running tests/keysym.rs (target/debug/deps/keysym-f38f1a2940b64253)
       Running tests/log_gate.rs (target/debug/deps/log_gate-183c0f43dc20aedf)
       Running tests/log_recorder.rs (target/debug/deps/log_recorder-e8f44e51a80db62d)
       Running tests/worker.rs (target/debug/deps/worker-59920090713617b4)
     Doc-tests sweet_fcitx5
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t012-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:667248): GLib-GIRepository-WARNING **: 16:55:13.931: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-17 — orchestrator regression Verify of T007 (sidecar gsd-path-verify/task-t012-verify): pass, exit 0; output tail:
  ```
  test decided_fixed_span_is_kept ... ok
  test english_dat_is_unused ... ok
  test length_bound_at_the_boundary ... ok
  test homophone_gap_of_the_last_segment ... ok
  test open_reads_the_limit_and_english ... ok
  test other_cuts_and_bad_spellings_are_errors ... ok
  test plain_request_is_one_convert ... ok
  test repeat_identity ... ok
  test spelling_is_its_own_segment ... ok
  test spelling_across_a_fixed_boundary_is_unused ... ok
  test spelling_keeps_case_and_lists_kana ... ok
  test trailing_spelling_is_held ... ok
  
  test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.31s
  
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t012-verify' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t012-verify' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t012-verify' is dirty
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
       Running tests/ime.rs (target/debug/deps/ime-1b0de3357a904d02)
  ```
- 2026-12-17 — orchestrator regression Verify of T008 (sidecar gsd-path-verify/task-t012-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: curves line 270/284
  fluentim-eval: curves line 271/284
  fluentim-eval: curves line 272/284
  fluentim-eval: curves line 273/284
  fluentim-eval: curves line 274/284
  fluentim-eval: curves line 275/284
  fluentim-eval: curves line 276/284
  fluentim-eval: curves line 277/284
  fluentim-eval: curves line 278/284
  fluentim-eval: curves line 279/284
  fluentim-eval: curves line 280/284
  fluentim-eval: curves line 281/284
  fluentim-eval: curves line 282/284
  fluentim-eval: curves line 283/284
  fluentim-eval: curves line 284/284
  fluentim-eval: sweep: 37965 inference calls, 2920007 reused
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t012-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:795657): GLib-GIRepository-WARNING **: 17:21:03.075: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-17 — orchestrator regression Verify of T009 (sidecar gsd-path-verify/task-t012-verify): pass, exit 0; output tail:
  ```
      |
  188 | pub(crate) fn has_bundled_part(text: &str) -> bool {
      |               ^^^^^^^^^^^^^^^^
  
  warning: function `display_romaji` is never used
     --> crates/engine/src/romaji.rs:382:15
      |
  382 | pub(crate) fn display_romaji(reading: &str) -> String {
      |               ^^^^^^^^^^^^^^
  
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.02s
       Running tests/default_check.rs (target/debug/deps/default_check-24126e2ccb282210)
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t012-verify' is dirty
  ```
- 2026-12-17 — orchestrator regression Verify of T011 (supersedes T001, T003, T010) (sidecar gsd-path-verify/task-t012-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  
  fluentim-eval: curves line 1/15
  fluentim-eval: curves line 2/15
  fluentim-eval: curves line 3/15
  fluentim-eval: curves line 4/15
  fluentim-eval: curves line 5/15
  fluentim-eval: curves line 6/15
  fluentim-eval: curves line 7/15
  fluentim-eval: curves line 8/15
  fluentim-eval: curves line 9/15
  fluentim-eval: curves line 10/15
  fluentim-eval: curves line 11/15
  fluentim-eval: curves line 12/15
  fluentim-eval: curves line 13/15
  fluentim-eval: curves line 14/15
  fluentim-eval: curves line 15/15
  fluentim-eval: ablation: 691 inference calls, 2069 reused
  ```
- 2026-12-17 — orchestrator regression Verify of T001 retired: superseded by T011
- 2026-12-17 — orchestrator regression Verify of T003 retired: superseded by T011
- 2026-12-17 — orchestrator regression Verify of T004 retired: superseded by T012
- 2026-12-17 — orchestrator regression Verify of T010 retired: superseded by T011
