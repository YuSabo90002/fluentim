---
id: T012
title: IME とパッケージから sweet-engine の変換と辞書、sweet-dictc、system.dict、zenz、converter キー、fluentim-runtime を消し、通知と検査と文書を直す
wave: 5
deps: [T011, T004]
supersedes: [T004]
status: pending
agent: null
base: null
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
