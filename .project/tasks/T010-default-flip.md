---
id: T010
title: IME と評価の既定を Mitsume に切り替え、既定の縮小の報告を残し、変わった harness とテストを理由つきで記録する
wave: 4
deps: [T009, T013]
status: done
agent: build_T010
base: 2f9f73921029e7253aa39ff8bded25037759811b
worktree: null
task_branch: null
files:
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/worker.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/cpp/engine.cpp
  - crates/fcitx5/src/ffi.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/tests/report_determinism.rs
  - crates/eval/tests/hold_sweep.rs
  - crates/eval/tests/golden.rs
  - crates/eval/tests/cutoff_curves.rs
  - crates/eval/tests/mitsume_judge.rs
  - crates/eval/tests/slices.rs
  - crates/eval/tests/sweep.rs
  - eval/baseline/m008-mitsume-reduced.txt
  - README.md
  - docs/walkthrough.md
  - docs/evaluation.md
  - docs/m008-mitsume.md
---

# T010 — IME と評価の既定を Mitsume に切り替え、既定の縮小の報告を残し、変わった harness とテストを理由つきで記録する

## Context

SC3: typing in the fcitx5 IME on its default settings converts through Mitsume, and fluentim's existing judgment, pending display, edit mode and English mixing behave as before. E5: every D-Bus harness scene and test passes, or any case changed by the converter switch is listed with its reason (N5: no harness or test case is changed to pass silently). SYNTHESIS § Milestone order: the default flips only after the evaluation shows Mitsume not worse (T009's `eval/baseline/m008-default-check.txt` ends `verdict: pass`) and before deletion, so the flip and the deletion are separate reviewable steps. SYNTHESIS § Converter key: `converter = sweet|mitsume` exists until T012 removes it; the default becomes `mitsume`. The evaluation's default becomes `--engine mitsume --adapter ime`; every committed report must still replay: an `args:` line without `--engine` keeps meaning zenz and without `--adapter` the M006 adapter, so new reports print `--engine` and `--adapter` explicitly in `args:`. LESSONS 005 plan-time grep: the tests pinning the IME defaults or the eval's default `args:` are listed in this task's files (PLAN.md Dependency notes), now including `crates/eval/tests/{mitsume_judge,slices,sweep}.rs`, which the first attempt found pinning the zenz default (Log). INTENT C11/C12 (build recovery after the first attempt): the `kyouhatest` + Space regression on the Mitsume default (harness (28), (L7)) is fixed in the composer by T013, landed before this task; thresholds stay the T008 sweep choice (N8). Owner ruling on scene (18) (verbatim): "そんな仕様知らんが。方向キーで区切り指定だで", then "N5 に記録し文書も直す (推奨) — (18) は変換器の切り替えによる変化として docs/m008-mitsume.md の N5 に理由つきで記録し、Mitsume では (18) を「区切りは方向キーで変える」確認に置き換える。README と walkthrough の「巡回で区切りの違う候補」の文も直す。" Mitsume's candidates share their segment's range (`crates/mitsume/src/judge.rs:225`), so the Ctrl+J cycle never shows another boundary; the boundary is changed with Left/Right in candidate mode (README.md:21 "左右で範囲を縮める・伸ばす", docs/walkthrough.md step 4).

## Approach

- Precondition: `grep -qx 'verdict: pass' eval/baseline/m008-default-check.txt` and `test -f crates/input/tests/english_decided_boundary.rs` (T013 landed) in the base; if not, stop with NEEDS-ORCHESTRATOR.
- Reuse: the blocked first attempt's work is preserved as `/home/yuta/.gsd-path/backup/M008-T010-20261217T002105/worktree.patch` (sha256 `fe304b48af025438693443726cf771956008eb1d3b2b7563fca4a97e505ead00`; IME/eval default flip, test updates, harness restructure (1)/(1a)/(1b), (10)/(10a)/(10b)/(10c), (14), README, docs N5 rows). It may be applied as a starting point, excluding its `.project/tasks/T010-default-flip.md` hunk; its harness scene (14) change (count commits from Ctrl+J on, N5 row) was never re-run, so it is unproven until the harness passes. Re-check every reused hunk against this contract.
- IME: `Settings::default()` gets `converter: Converter::Mitsume`, threshold `MITSUME_THRESHOLD_NATS` and `strong_nats` `MITSUME_STRONG_NATS` (the sweep's values from T008; the homophone hold is carried by owner ruling 2026-12-16), other defaults unchanged; the config/load log lines print the new defaults. `converter = sweet` still selects the previous path (removed in T012). Update `crates/fcitx5/tests/config_txt.rs` (defaults), `crates/fcitx5/tests/worker.rs` (default converter cases) and `crates/fcitx5/tests/dbus_harness.py` (`DEFAULT_LINE`, load-line checks (1)/(1a) now naming `mitsume-v1-nano` under the package; the T005 Mitsume repeats of (19)–(22), (28)–(32) now run on the default, the `converter = sweet` variants kept until T012).
- Scene (18) (owner ruling above): on the Mitsume default replace the "two or more ranges in auxDown" cycle check by a candidate-mode boundary check: after `Ctrl+J`, `Left` shrinks the head range by one reading character and `Right` extends it by one (auxDown reading shorter/longer, candidates rebuilt, selection back to the first, as docs/walkthrough.md step 4 says), with check labels starting `candidate range: Left` and `candidate range: Right`; the old cycle check may remain only on the `converter = sweet` repeat (removed in T012). Record (18) in `docs/m008-mitsume.md` § N5 as a converter-switch change (old expected, new expected, reason: Mitsume candidates share their segment's range). Fix the README.md:21 and docs/walkthrough.md (lines 166, 430, 657, 744, 791) text that says cycling shows candidates with another boundary (区切りの違う候補 / 範囲の違う候補) so it says the boundary is changed with Left/Right.
- English + Space: harness (28) `kyouhatest` and (L7) must pass on the default with the T013 fix and unchanged expectations; if they still fail, stop with NEEDS-ORCHESTRATOR (never change thresholds or weaken the check).
- Eval tests pinning the old default (`crates/eval/tests/mitsume_judge.rs` `mitsume_command_line_and_args`, `quality_threads_is_mitsume_only_and_in_args_unless_one`; `crates/eval/tests/slices.rs` `slices_and_ablation_flags_end_the_args`; `crates/eval/tests/sweep.rs` `sweep_arguments_and_usage_errors`): pass `--engine zenz` where the test meant zenz, or flip the default expectation where the test is about the default; each changed assertion gets an N5 row.
- Stale start-up text after the flip (first attempt's finding): `crates/fcitx5/cpp/engine.cpp`'s `sweet_init` failure warning and `crates/fcitx5/src/ffi.rs`'s `sweet_init` doc still describe system.dict/zenz as the start-up load; make them describe the default Mitsume start (text only).
- N5 (judgment): every harness check or test assertion whose expected value changes because the converter changes is listed in `docs/m008-mitsume.md` § N5 (scene/test, old expected, new expected, reason in one line); a changed expected value with no line is a review failure. Never weaken a check (e.g. replacing an exact commit by "any commit") to pass; if a behaviour regresses (pending display, edit mode, English + Space, implicit commit), stop with NEEDS-ORCHESTRATOR instead of editing the expectation.
- Evaluation: with no `--engine`, run Mitsume with `--adapter ime` and the IME's `MITSUME_THRESHOLD_NATS` and `MITSUME_STRONG_NATS` (read from `sweet_fcitx5`, as today's `ime_thresholds`); every newly written report prints `--engine <e>` and, for Mitsume, `--adapter <a>` in `args:` even when defaulted; `--compare` keeps interpreting a committed `args:` line without `--engine` as zenz and without `--adapter` as the M006 adapter (`crates/eval/src/compare.rs`). Update `report_determinism.rs`, `hold_sweep.rs`, `golden.rs`, `cutoff_curves.rs` so tests that relied on the zenz default pass `--engine zenz` explicitly (their expected values unchanged).
- Commit `eval/baseline/m008-mitsume-reduced.txt` = the unedited stdout of `unshare -rn fluentim-eval --subset reduced --latency-passes 0` with the new defaults (about 3–5 min); its `args:` shows `--engine mitsume --adapter ime`. This is the post-deletion `--compare` target (project Verify).
- README.md and `docs/evaluation.md`: default converter and default evaluation engine are Mitsume; `converter = sweet` documented as temporary until removal. No latency run; no re-measurement of any committed report.

## Interface contract

- `sweet_fcitx5::Settings::default().converter == Converter::Mitsume`; default `threshold_nats == MITSUME_THRESHOLD_NATS` and `strong_nats == MITSUME_STRONG_NATS`.
- `fluentim-eval` without `--engine` ≡ `--engine mitsume --adapter ime`; written `args:` always carry `--engine` (and `--adapter` for Mitsume); `--compare` reads legacy `args:` as above.
- `eval/baseline/m008-mitsume-reduced.txt`: reproducible with `unshare -rn fluentim-eval --compare eval/baseline/m008-mitsume-reduced.txt` → `compare: identical` (used by T011 and the project Verify).
- `docs/m008-mitsume.md` § N5 lines (T005 and T010 changes).
- `fluentim_input::english_word` and the public `InputMachine` API are unchanged; T010 relies only on the landed behaviour (Dependency notes): with the Mitsume default, `kyouhatest` + Space commits the Japanese left part then `test ` (harness (28), (L7) chars 5).
- Settings: `config.txt` key `converter` = `sweet` | `mitsume` (default `sweet` until T010), in `KEYS` immediately before `zenz_model`; `pub enum Converter { Sweet, Mitsume }` with `key()` returning `"sweet"`/`"mitsume"`, field `Settings.converter`, and `pub const MITSUME_THRESHOLD_NATS: f64` in `sweet_fcitx5::config`, both re-exported at the crate root; with `converter = mitsume` and no `threshold_nats` line, the rule's `threshold_nats` is `MITSUME_THRESHOLD_NATS`.
- Log lines: `fluentim: mitsume-v1-nano loaded from <dir> (threads: <n>; english.dat: yes|no)`; `fluentim: mitsume-v1-nano not found`.
- `sweet_fcitx5::MITSUME_THRESHOLD_NATS` and `sweet_fcitx5::MITSUME_STRONG_NATS` = the values of the sweep's `chosen: threshold-nats <x> strong-nats <y>` line.
- With `--adapter ime`: `--strong-nats <y>` is accepted (it stays a usage error, exit 2, for the M006 adapter); the defaults are `--threshold-nats` = `sweet_fcitx5::MITSUME_THRESHOLD_NATS` and `--strong-nats` = `sweet_fcitx5::MITSUME_STRONG_NATS`; `args:` always carries `--threshold-nats <x> --strong-nats <y>`.
- `fluentim-eval --default-check <previous> --baseline <recorded baseline> --report <mitsume>`: file-only; output and exit codes as in Approach; `eval/baseline/m008-default-check.txt` is its unedited output over `eval/baseline/m008-previous.txt`, `eval/baseline/x86_64-xsmall.txt`, `eval/baseline/m008-mitsume.txt`.

## Intent coverage

- SC3

## Acceptance criteria

1. (SC3, E5, N5) With no `config.txt`, the D-Bus harness on `nix build .#fluentim` passes and its load-line check names `mitsume-v1-nano` under the package; pending display, edit mode, English + Space (`KeyBoard ` and `kyouhatest`, (28) and (L7) with unchanged expectations) and implicit commit scenes pass on the default converter; scene (18) on the default is the `candidate range: Left` / `candidate range: Right` arrow-key boundary check and passes; every changed expected value, (18) included, is listed with its reason in `docs/m008-mitsume.md` § N5.
2. `cargo test -p sweet-fcitx5` and `cargo test -p fluentim-eval` pass with the new defaults (including `mitsume_judge.rs`, `slices.rs`, `sweep.rs`); `eval/baseline/m008-mitsume-reduced.txt` (`args:` with `--engine mitsume --adapter ime`), `eval/baseline/own-x86_64-xsmall-reduced.txt` and `eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` each `--compare` identical.
3. README.md and `docs/evaluation.md` name Mitsume as the default converter and default evaluation engine; README.md and docs/walkthrough.md no longer say that cycling candidates shows another boundary (`区切りの違う候補`) and say the boundary is changed with Left/Right.

## Verify

```bash
set -o pipefail; grep -qx 'verdict: pass' eval/baseline/m008-default-check.txt && out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p sweet-fcitx5 -p fluentim-eval && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && ev=$(nix build .#eval --no-link --print-out-paths) && grep -Eq '^args: .*--engine mitsume .*--adapter ime' eval/baseline/m008-mitsume-reduced.txt && for b in m008-mitsume-reduced own-x86_64-xsmall-reduced mitsume-v1-nano-x86_64-reduced; do unshare -rn "$ev/bin/fluentim-eval" --compare "eval/baseline/$b.txt" | grep -qx 'compare: identical' || exit 1; done && grep -q 'N5' docs/m008-mitsume.md && grep -qF '(18)' docs/m008-mitsume.md && grep -qF 'candidate range: Left' crates/fcitx5/tests/dbus_harness.py && grep -qF 'candidate range: Right' crates/fcitx5/tests/dbus_harness.py && ! grep -qF '区切りの違う候補' README.md docs/walkthrough.md && grep -qi 'mitsume' README.md && grep -qF 'm008-mitsume-reduced.txt' docs/evaluation.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after the homophone ruling): the default flip also takes `strong_nats` = `MITSUME_STRONG_NATS` (IME and eval); contract lines updated.
- 2026-12-17 — build_T010: precondition `grep -qx 'verdict: pass' eval/baseline/m008-default-check.txt` holds at base 4f2b78c.
- 2026-12-17 — build_T010 implemented (uncommitted, in the primary worktree): IME `Settings::default()` = `Converter::Mitsume`, `MITSUME_THRESHOLD_NATS`/`MITSUME_STRONG_NATS`; new `SWEET_THRESHOLD_NATS` 2.7 / `SWEET_STRONG_NATS` 1.39 and `converter_thresholds()` (config.rs, re-exported) so `converter = sweet` alone gives the previous default; the worker starts with the default converter's judge (Mitsume, one `mitsume-v1-nano loaded` line, no zenz/system.dict at start) and `converter = sweet` loads system.dict + zenz lazily off the main loop (lib.rs). Eval: no `--engine` ≡ `--engine mitsume --adapter ime` at the IME thresholds; `--engine mitsume` without `--adapter` stays the M006 adapter (as every recorded args); zenz/M006 runs default to 2.7/1.39; zenz `args:` now start `--engine zenz`; `--compare` prepends `--engine zenz` for own-runtime reports (cli.rs, compare.rs, lib.rs doc). Tests updated: config_txt.rs, worker.rs, golden.rs, hold_sweep.rs, cutoff_curves.rs, report_determinism.rs; dbus_harness.py restructured ((1)/(1a)/(1b) Mitsume start-up, (10) sweet+small, (10a) sweet xsmall, (10b) `sweet: ` repeats, (10c) back to Mitsume, (14) counts commits from Ctrl+J on). README.md, docs/evaluation.md (§ M008 の既定の切り替え), docs/m008-mitsume.md § N5 T010 rows written. `eval/baseline/m008-mitsume-reduced.txt` NOT generated yet (waits for the blocks below, since a fix may change Mitsume output).
- 2026-12-17 — build_T010 checks: `cargo test --locked -p sweet-fcitx5 -p fluentim-eval` with FLUENTIM_TEST_ASSETS/MITSUME/MITSUME_IME from `.#fluentim` /nix/store/glv3msyrf9n1x6kdlfy8z8c4w16a5a8j-fluentim-0.1.0: all in-scope tests pass; 4 fail in undeclared files (below). D-Bus harness on that package: 179+ ok, all `sweet: ` repeats and (10)/(10a)/(10c) ok, 4 FAIL on the Mitsume default: (14) `Escape: nothing committed` '今日' (fixed afterwards by counting from Ctrl+J on, N5 row; not yet re-run), (18) `candidate cycle: two or more ranges in auxDown` False (findings: all 5 sentences 1 range, 7–8 candidates), (28) `English + Space (kyouhatest): the Japanese on the left flushed first, without letters` False (committed '今日hatest '), (L7) `English: one English piece, length only` chars 7 (want 5) — same `kyouhatest` split. Verify not run (would fail).
- 2026-12-17 — build_T010 BLOCK (plan defect, files): the eval default flip breaks tests in undeclared files that pin the zenz default (LESSONS 005 plan-time grep missed them): crates/eval/tests/mitsume_judge.rs (`mitsume_command_line_and_args`: `run(&[]).engine == Zenz`, `!canonical_args().contains("--engine")`, `parse(&[zenz-only opt, v]).is_ok()` without `--engine`; `quality_threads_is_mitsume_only_and_in_args_unless_one`: `parse(&["--quality-threads","8"]).is_err()`), crates/eval/tests/slices.rs (`slices_and_ablation_flags_end_the_args`: no-`--engine` args expected to end ` --strong-nats 1.39 --slices`), crates/eval/tests/sweep.rs (`sweep_arguments_and_usage_errors`: `--sweep` without `--engine` expected "needs --engine mitsume"). Each needs `--engine zenz` added (or the default expectation flipped) plus an N5 row; requires adding these three paths to T010 `files`.
- 2026-12-17 — NEEDS-ORCHESTRATOR: on the Mitsume default (thresholds 1.0 / 3.0 from T008; T005's passing Mitsume repeats ran at 2.0 / 1.39) `kyouhatest` + Space commits '今日hatest ' instead of the Japanese left part then 'test ' (harness (28) and (L7)), an English + Space regression named in AC1, and Ctrl+J never offers a candidate with another boundary ((18)); T010's files cannot fix either without weakening a check — how should this proceed? — readings: (a) a repair task on the Mitsume judge / composer path (crates/mitsume or crates/input, outside T010 files) fixes the `kyouhatest` split under the default thresholds, and the owner rules whether (18) is an accepted converter-switch change to record in N5 (check kept on the `sweet: ` repeat, finding on Mitsume) or a regression to fix too; (b) the owner rules both are accepted converter-switch changes (needs an INTENT correction, since AC1/SC3/E5 name English + Space `kyouhatest`); (c) the flip waits until the regression is fixed upstream of T010.
- 2026-12-17 — build_T010 finding (no edit, outside files): crates/fcitx5/cpp/engine.cpp's `sweet_init` failure warning ("system.dict or the zenz model not found …; the Mitsume bundle mitsume-v1-nano is looked up only for converter = mitsume") and crates/fcitx5/src/ffi.rs's `sweet_init` doc ("Loads the dictionary and the zenz model") are stale after the flip (start-up now opens only Mitsume); text only, printed only on a failed start.
- 2026-12-17 — orchestrator: block recorded (coder NEEDS-ORCHESTRATOR above). Owner rulings verbatim: (1) on the `kyouhatest` + Space failure of scenes (28)/(L7) under the Mitsume default 1.0 / 3.0: "切り替えを保留して調べる — build を blocked にして止め、原因（閾値 1.0 で今日が早く確定するのか、綴りの判定か）を先に調べてから決める。"; (2) on scene (18) (Ctrl+J cycle offers no candidate with another boundary): "そんな仕様知らんが。方向キーで区切り指定だで". Build set to blocked; no product commit. The attempt's work (16 changed paths, no new files) is preserved byte for byte in /home/yuta/.gsd-path/backup/M008-T010-20261217T002105 (worktree.patch sha256 fe304b48af025438693443726cf771956008eb1d3b2b7563fca4a97e505ead00); the primary was restored to HEAD and the task returned to pending. Plan defect also noted, not yet repaired: crates/eval/tests/mitsume_judge.rs, crates/eval/tests/slices.rs, crates/eval/tests/sweep.rs pin the old eval default and are outside T010 `files`.
- 2026-12-17 — orchestrator: investigation (read-only agent `investigate_t010_english`, disposable sidecar at a4f8895 with the preserved T010 patch; sidecar retired). Cause, confirmed by running: not the threshold and not start-up loading (SCOWL table is compiled into `crates/input/src/words.rs`; default Mitsume and `converter = mitsume` print the same settings line). At `kyouhates` `english_word` cuts SCOWL `hates` as a spelling; the Mitsume IME judge (`crates/mitsume/src/ime.rs:186-240`) converts the left `きょう` alone as a sentence end and decides it (preedit `橋〔hates〕t`); on the last `t`, `english_tail` (`crates/input/src/lib.rs:1964-1985`, re-scan at 1972-1978) re-scans from that decided boundary and `english_word("hatest")` (reading はてst, ≤2 kana, `SHORT_KANA` `crates/input/src/english.rs:47,64`) makes the whole `hatest` English → `今日hatest ` / `橋hatest `; (L7) chars 7 vs 5 same mechanism. Probe `kyouhatest`+Space: patched build default 1.0 fails 2/3, `converter = mitsume` 2/2, 2.0/1.39 2/2, 2.7/5.0/20.0 pass 9/9 (masks it); HEAD `converter = mitsume` 1.0/3.0 passes 3/3 only because `きょう` came out 今日 (undecided or decided with は). Verified fix candidate: `english_tail` must not start its word search at a decided boundary whose right neighbour is the pending English-spelling segment the judge cut for the word being typed; with it default 1.0 passes 4/4 and `cargo test -p fluentim-input` passes (C5 `kyouhais` → `今日はis ` kept); the alternative "prefer whole-run word" broke `english_space.rs:82` (C5). Unexplained: with empty left context Mitsume's output for `きょう` varied across builds/key histories (居/渠/虚, 今日/橋) — worth checking against E6. Pre-existing, unrelated: `kyouhais`+Space varies run to run on HEAD sweet and Mitsume. Scene (18): ran only on the sweet default at HEAD (10b repeats (19)-(22), (28)-(32) only); impossible on Mitsume (`crates/mitsume/src/judge.rs:225` candidates share the segment's range); origin f5b1d21 (2026-11-29, candidate window, "wave 1 risk"), README.md:21 and docs/walkthrough.md:166 text, state-machine test c9424a3; PLAN.md:103 lists (18) as converter-dependent → N5.
- 2026-12-17 — orchestrator: owner rulings verbatim: (3) "入力側を直す (推奨) — english_tail が「打っている途中の綴りのために判定が入れた区切り」を探し始めに使わないようにする。調査で既定 1.0 で 4/4 成功、fluentim-input のテストも全部通ることを確認済み。ただ INTENT の E11 が「入力の内側はこの milestone で変えない」としているので、define で Corrections を足してから plan で修正タスクを足す。"; (4) "N5 に記録し文書も直す (推奨) — (18) は変換器の切り替えによる変化として docs/m008-mitsume.md の N5 に理由つきで記録し、Mitsume では (18) を「区切りは方向キーで変える」確認に置き換える。README と walkthrough の「巡回で区切りの違う候補」の文も直す。" Route: build recovery → define (Corrections for E11), then plan build-repair.
- 2026-12-17 — planner (build repair after INTENT C11/C12): deps += T013 (composer fix of `english_tail`, prerequisite for harness (28)/(L7) on the default); files += `crates/eval/tests/{mitsume_judge,slices,sweep}.rs`, `docs/walkthrough.md`, `crates/fcitx5/cpp/engine.cpp`, `crates/fcitx5/src/ffi.rs`; scene (18) replaced on Mitsume by the arrow-key boundary check and recorded in N5 (owner ruling (4)); README/walkthrough boundary text fixed; first-attempt patch reusable; ACs and Verify updated.
- 2026-12-17 — build_T010 (redispatch, base 2f9f739): preconditions hold (`verdict: pass`; `crates/input/tests/english_decided_boundary.rs` present). Applied the preserved patch (sha256 fe304b48…, without its `.project/` hunk), then: eval tests `mitsume_judge.rs` (default flipped to Mitsume/ime; `--engine mitsume` = M006 at `default_thresholds(Mitsume, M006)`; zenz-only opts with `--engine zenz`; `--quality-threads 8` without `--engine` now accepted), `slices.rs` and `sweep.rs` (`--engine zenz`); harness (18) on the default replaced by `boundary_scene()` (`candidate range: Right`/`Left`: head extended/shrunk by one reading character, candidates rebuilt, first selected, nothing committed from Ctrl+J on), old cycle check kept as `cycle_scene()` on the `sweet: ` repeat only; `engine.cpp` warning and `ffi.rs` `sweet_init` doc describe the Mitsume start-up; README.md:21 and docs/walkthrough.md (166, 430, 657, 744, 791) boundary text now says Left/Right; docs/m008-mitsume.md § N5 rows added for mitsume_judge/slices/sweep, (18) and (28)/(L7) (unchanged expectations).
- 2026-12-17 — build_T010 checks: `.#fluentim` /nix/store/ilpla8n34n04h5da7hm0j0bvynbn2qd8-fluentim-0.1.0; `cargo test --locked -p sweet-fcitx5 -p fluentim-eval` with the three FLUENTIM_TEST_* vars: exit 0, no failures. D-Bus harness on it: ALL PASSED (incl. (14), (18) `candidate range:` 'は' → Right 'はあ' → Left 'は', (28) `kyouhatest` → '今日はtest ', (L7) chars 5, all `sweet: ` repeats). `eval/baseline/m008-mitsume-reduced.txt` = unedited stdout of `unshare -rn /nix/store/3yas15hq0pa8rb817glym9y674pnsqb7-fluentim-eval-0.1.0/bin/fluentim-eval --subset reduced --latency-passes 0` (args `--engine mitsume --adapter ime --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 1.0 --strong-nats 3.0`); `--compare` of it, `own-x86_64-xsmall-reduced.txt`, `mitsume-v1-nano-x86_64-reduced.txt`: all `compare: identical`. Doc greps of the Verify pass.
- 2026-12-17 — NEEDS-ORCHESTRATOR: intent-to-add eval/baseline/m008-mitsume-reduced.txt (new file; the dispatch_driver Verify not run yet, waiting for `git add -N`).
- 2026-12-17 — orchestrator: Orchestrator answer: ran `git add -N eval/baseline/m008-mitsume-reduced.txt` (new declared file, intent-to-add).
- 2026-12-17 — build_T010 Verify: `python3 /home/yuta/.claude/skills/gsd-path-build/scripts/dispatch_driver.py verify --repo /home/yuta/Documents/fluentim --task-id T010` → status pass, exit_code 0 (cargo tests, D-Bus harness ALL PASSED, three --compare identical, doc greps). Not evidence; landing reruns it.
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t010-verify): pass, exit 0; output tail:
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
- 2026-12-17 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t010-verify): pass, exit 0; output tail:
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
- 2026-12-17 — orchestrator regression Verify of T002 (sidecar gsd-path-verify/task-t010-verify): pass, exit 0; output tail:
  ```
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t010-verify' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t010-verify' is dirty
  checking outputs of '/nix/store/s8ayrpq0jkphbnmdbfh8ysczmaqjjvh3-mitsume-english-dat-2eb5023.drv'...
  ```
- 2026-12-17 — orchestrator regression Verify of T003 (sidecar gsd-path-verify/task-t010-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  fluentim-eval: re-scoring 2160 calls from a cold cache
  
  fluentim-eval: cold-prefill call 1/2160
  fluentim-eval: cold-prefill call 257/2160
  fluentim-eval: cold-prefill call 513/2160
  fluentim-eval: cold-prefill call 769/2160
  fluentim-eval: cold-prefill call 1025/2160
  fluentim-eval: cold-prefill call 1281/2160
  fluentim-eval: cold-prefill call 1537/2160
  fluentim-eval: cold-prefill call 1793/2160
  fluentim-eval: cold-prefill call 2049/2160
  fluentim-eval: cold-prefill call 2160/2160
  ```
- 2026-12-17 — orchestrator regression Verify of T005 (sidecar gsd-path-verify/task-t010-verify): pass, exit 0; output tail:
  ```
  
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
       Running unittests src/lib.rs (target/debug/deps/sweet_fcitx5-d4cd581e64ce7daf)
       Running tests/config_txt.rs (target/debug/deps/config_txt-e6ffec3907138688)
       Running tests/keysym.rs (target/debug/deps/keysym-f61b9a359983e9b4)
       Running tests/log_gate.rs (target/debug/deps/log_gate-84b1ed32438344ba)
       Running tests/log_recorder.rs (target/debug/deps/log_recorder-2984b855d7008a86)
       Running tests/worker.rs (target/debug/deps/worker-cb16bfa0063a57cc)
     Doc-tests sweet_fcitx5
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t010-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:3749582): GLib-GIRepository-WARNING **: 10:24:12.382: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-17 — orchestrator regression Verify of T006 (sidecar gsd-path-verify/task-t010-verify): pass, exit 0; output tail:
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
- 2026-12-17 — orchestrator regression Verify of T007 (sidecar gsd-path-verify/task-t010-verify): pass, exit 0; output tail:
  ```
     --> crates/engine/src/english.rs:188:15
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
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
       Running tests/ime.rs (target/debug/deps/ime-6491d3c06aa46024)
  ```
- 2026-12-17 — orchestrator regression Verify of T008 (sidecar gsd-path-verify/task-t010-verify): pass, exit 0; output tail:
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
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t010-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:3887132): GLib-GIRepository-WARNING **: 10:54:54.207: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
