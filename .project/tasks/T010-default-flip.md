---
id: T010
title: IME と評価の既定を Mitsume に切り替え、既定の縮小の報告を残し、変わった harness とテストを理由つきで記録する
wave: 4
deps: [T009]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/worker.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/eval/src/cli.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/tests/report_determinism.rs
  - crates/eval/tests/hold_sweep.rs
  - crates/eval/tests/golden.rs
  - crates/eval/tests/cutoff_curves.rs
  - eval/baseline/m008-mitsume-reduced.txt
  - README.md
  - docs/evaluation.md
  - docs/m008-mitsume.md
---

# T010 — IME と評価の既定を Mitsume に切り替え、既定の縮小の報告を残し、変わった harness とテストを理由つきで記録する

## Context

SC3: typing in the fcitx5 IME on its default settings converts through Mitsume, and fluentim's existing judgment, pending display, edit mode and English mixing behave as before. E5: every D-Bus harness scene and test passes, or any case changed by the converter switch is listed with its reason (N5: no harness or test case is changed to pass silently). SYNTHESIS § Milestone order: the default flips only after the evaluation shows Mitsume not worse (T009's `eval/baseline/m008-default-check.txt` ends `verdict: pass`) and before deletion, so the flip and the deletion are separate reviewable steps. SYNTHESIS § Converter key: `converter = sweet|mitsume` exists until T012 removes it; the default becomes `mitsume`. The evaluation's default becomes `--engine mitsume --adapter ime`; every committed report must still replay: an `args:` line without `--engine` keeps meaning zenz and without `--adapter` the M006 adapter, so new reports print `--engine` and `--adapter` explicitly in `args:`. LESSONS 005 plan-time grep: the tests pinning the IME defaults or the eval's default `args:` are listed in this task's files (PLAN.md Dependency notes).

## Approach

- Precondition: `grep -qx 'verdict: pass' eval/baseline/m008-default-check.txt` in the base; if not, stop with NEEDS-ORCHESTRATOR.
- IME: `Settings::default()` gets `converter: Converter::Mitsume`, threshold `MITSUME_THRESHOLD_NATS` and `strong_nats` `MITSUME_STRONG_NATS` (the sweep's values from T008; the homophone hold is carried by owner ruling 2026-12-16), other defaults unchanged; the config/load log lines print the new defaults. `converter = sweet` still selects the previous path (removed in T012). Update `crates/fcitx5/tests/config_txt.rs` (defaults), `crates/fcitx5/tests/worker.rs` (default converter cases) and `crates/fcitx5/tests/dbus_harness.py` (`DEFAULT_LINE`, load-line checks (1)/(1a) now naming `mitsume-v1-nano` under the package; the T005 Mitsume repeats of (19)–(22), (28)–(32) now run on the default, the `converter = sweet` variants kept until T012).
- N5 (judgment): every harness check or test assertion whose expected value changes because the converter changes is listed in `docs/m008-mitsume.md` § N5 (scene/test, old expected, new expected, reason in one line); a changed expected value with no line is a review failure. Never weaken a check (e.g. replacing an exact commit by "any commit") to pass; if a behaviour regresses (pending display, edit mode, English + Space, implicit commit), stop with NEEDS-ORCHESTRATOR instead of editing the expectation.
- Evaluation: with no `--engine`, run Mitsume with `--adapter ime` and the IME's `MITSUME_THRESHOLD_NATS` and `MITSUME_STRONG_NATS` (read from `sweet_fcitx5`, as today's `ime_thresholds`); every newly written report prints `--engine <e>` and, for Mitsume, `--adapter <a>` in `args:` even when defaulted; `--compare` keeps interpreting a committed `args:` line without `--engine` as zenz and without `--adapter` as the M006 adapter (`crates/eval/src/compare.rs`). Update `report_determinism.rs`, `hold_sweep.rs`, `golden.rs`, `cutoff_curves.rs` so tests that relied on the zenz default pass `--engine zenz` explicitly (their expected values unchanged).
- Commit `eval/baseline/m008-mitsume-reduced.txt` = the unedited stdout of `unshare -rn fluentim-eval --subset reduced --latency-passes 0` with the new defaults (about 3–5 min); its `args:` shows `--engine mitsume --adapter ime`. This is the post-deletion `--compare` target (project Verify).
- README.md and `docs/evaluation.md`: default converter and default evaluation engine are Mitsume; `converter = sweet` documented as temporary until removal. No latency run; no re-measurement of any committed report.

## Interface contract

- `sweet_fcitx5::Settings::default().converter == Converter::Mitsume`; default `threshold_nats == MITSUME_THRESHOLD_NATS` and `strong_nats == MITSUME_STRONG_NATS`.
- `fluentim-eval` without `--engine` ≡ `--engine mitsume --adapter ime`; written `args:` always carry `--engine` (and `--adapter` for Mitsume); `--compare` reads legacy `args:` as above.
- `eval/baseline/m008-mitsume-reduced.txt`: reproducible with `unshare -rn fluentim-eval --compare eval/baseline/m008-mitsume-reduced.txt` → `compare: identical` (used by T011 and the project Verify).
- `docs/m008-mitsume.md` § N5 lines (T005 and T010 changes).
- Settings: `config.txt` key `converter` = `sweet` | `mitsume` (default `sweet` until T010), in `KEYS` immediately before `zenz_model`; `pub enum Converter { Sweet, Mitsume }` with `key()` returning `"sweet"`/`"mitsume"`, field `Settings.converter`, and `pub const MITSUME_THRESHOLD_NATS: f64` in `sweet_fcitx5::config`, both re-exported at the crate root; with `converter = mitsume` and no `threshold_nats` line, the rule's `threshold_nats` is `MITSUME_THRESHOLD_NATS`.
- Log lines: `fluentim: mitsume-v1-nano loaded from <dir> (threads: <n>; english.dat: yes|no)`; `fluentim: mitsume-v1-nano not found`.
- `sweet_fcitx5::MITSUME_THRESHOLD_NATS` and `sweet_fcitx5::MITSUME_STRONG_NATS` = the values of the sweep's `chosen: threshold-nats <x> strong-nats <y>` line.
- With `--adapter ime`: `--strong-nats <y>` is accepted (it stays a usage error, exit 2, for the M006 adapter); the defaults are `--threshold-nats` = `sweet_fcitx5::MITSUME_THRESHOLD_NATS` and `--strong-nats` = `sweet_fcitx5::MITSUME_STRONG_NATS`; `args:` always carries `--threshold-nats <x> --strong-nats <y>`.
- `fluentim-eval --default-check <previous> --baseline <recorded baseline> --report <mitsume>`: file-only; output and exit codes as in Approach; `eval/baseline/m008-default-check.txt` is its unedited output over `eval/baseline/m008-previous.txt`, `eval/baseline/x86_64-xsmall.txt`, `eval/baseline/m008-mitsume.txt`.

## Intent coverage

- SC3

## Acceptance criteria

1. (SC3, E5, N5) With no `config.txt`, the D-Bus harness on `nix build .#fluentim` passes and its load-line check names `mitsume-v1-nano` under the package; pending display, edit mode, English + Space (`KeyBoard ` and `kyouhatest`) and implicit commit scenes pass on the default converter; every changed expected value is listed with its reason in `docs/m008-mitsume.md` § N5.
2. `cargo test -p sweet-fcitx5` and `cargo test -p fluentim-eval` pass with the new defaults; `eval/baseline/m008-mitsume-reduced.txt` (`args:` with `--engine mitsume --adapter ime`), `eval/baseline/own-x86_64-xsmall-reduced.txt` and `eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` each `--compare` identical.
3. README.md and `docs/evaluation.md` name Mitsume as the default converter and default evaluation engine.

## Verify

```bash
set -o pipefail; grep -qx 'verdict: pass' eval/baseline/m008-default-check.txt && out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p sweet-fcitx5 -p fluentim-eval && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && ev=$(nix build .#eval --no-link --print-out-paths) && grep -Eq '^args: .*--engine mitsume .*--adapter ime' eval/baseline/m008-mitsume-reduced.txt && for b in m008-mitsume-reduced own-x86_64-xsmall-reduced mitsume-v1-nano-x86_64-reduced; do unshare -rn "$ev/bin/fluentim-eval" --compare "eval/baseline/$b.txt" | grep -qx 'compare: identical' || exit 1; done && grep -q 'N5' docs/m008-mitsume.md && grep -qi 'mitsume' README.md && grep -qF 'm008-mitsume-reduced.txt' docs/evaluation.md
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
