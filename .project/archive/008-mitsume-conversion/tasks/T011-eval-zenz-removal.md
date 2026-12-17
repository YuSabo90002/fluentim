---
id: T011
title: 評価から前の既定 (zenz) の経路と fluentim-runtime の使用を消し、zenz の報告を読むだけの記録にする
wave: 5
deps: [T010]
supersedes: [T001, T003, T006, T010]
status: done
agent: build_T011
base: dbe2812ee008a7d52d01650d194654c3542a9a7c
worktree: null
task_branch: null
files:
  - crates/eval/Cargo.toml
  - crates/eval/src
  - crates/eval/tests
  - nix/eval.nix
  - Cargo.lock
  - docs/evaluation.md
---

# T011 — 評価から前の既定 (zenz) の経路と fluentim-runtime の使用を消し、zenz の報告を読むだけの記録にする

## Context

SC5 (owned by T012) requires that `fluentim-runtime` and zenz are gone from the build; the evaluation is their largest user (PLAN.md LESSONS 005 grep: `crates/eval/{Cargo.toml,src/cli.rs,src/golden.rs,src/lib.rs,src/machine.rs,src/replay.rs,tests/golden.rs,tests/golden_bits.rs,tests/report_determinism.rs}`; `Engine::load|EngineOptions|ScoreCall|EngineStats` in `crates/eval/src/{golden,lib,replay}.rs`, `crates/eval/tests/{cutoff_curves,golden}.rs`; `FLUENTIM_DICT|FLUENTIM_ZENZ|system.dict` in `crates/eval/src/{lib,replay}.rs`, `nix/eval.nix`). E8: no read path to sweet-engine conversion/dictionary code or the dropped tables remains (the table- and phrase-based slices read them; interpretation (g)). INTENT E1 ordering: every zenz-path report (E1 previous default, T008 dev reference) is committed before this task (SYNTHESIS pitfall "Zenz-path data lost before measured"). INTENT "Do not break": committed reports remain readable; file-only modes keep working; M006 Mitsume reports and `m008-mitsume-reduced.txt` stay reproducible. Supersedes (plan build-repair 2026-12-17): the Verifies of T001, T003, T006 and T010 each rerun `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` (zenz), which this task turns into a read-only record by design (INTENT E1; PLAN.md Dependency notes "until T011"), so they cannot pass after it; T011 retires them and its own Verify carries every other check they made (it runs in their place for T012 and any later landing that shares their files).

## Approach

- Remove from `fluentim-eval`: `--engine zenz` (and the zenz engine code: model loading, `fluentim_rule::Engine` use, golden/cold-prefill, `--model`, `--kernel`, `--activations`, `--assets` and any other option that only feeds zenz or `system.dict`), the `fluentim-runtime` and `fluentim-rule` engine dependencies in `crates/eval/Cargo.toml`, and the table/`english.tsv`/phrase-based `--slices` lines that read sweet-engine data (the context-bearing line and the character-class slices stay; interpretation (g)). Delete tests that only exercise zenz (e.g. `golden.rs`, `golden_bits.rs`, zenz cases of `report_determinism.rs`, `cutoff_curves.rs`, `hold_sweep.rs`) or convert them to Mitsume where the same property is meaningful; list each deleted/converted test with a one-line reason in the task Log.
- Keep `--strong-nats` (owner ruling 2026-12-16: the homophone hold is carried on `--adapter ime`, its gap computed from Mitsume by `ImeJudge`, not zenz — nothing in the homophone path depends on zenz); `ZENZ_ONLY` loses it; the M006 adapter still rejects it.
- `--engine zenz` prints usage on stderr and exits 2. `--compare` of a report whose `args:` means zenz (no `--engine`, or `--engine zenz`) prints one `fluentim-eval: error:` line saying the zenz path was removed in M008 and the report is a read-only record, exit 1.
- Keep working and tested: `--against`, `--versus`, `--composer-check`, `--default-check` (file modes), `--sweep --reference` (reads the committed previous-default dev report), the M006 legacy Mitsume adapter (no `--adapter`) and `--adapter ime`.
- `nix/eval.nix`: drop zenz/dictionary inputs and env (`FLUENTIM_DICT`, `FLUENTIM_ZENZ`, models); keep `FLUENTIM_EVAL_MITSUME_IME_DIR` and the M006 bundle input. Update `Cargo.lock` with `--offline`.
- `docs/evaluation.md`: zenz reports listed as read-only records of M004–M008 (not reproducible after M008), the removed options, and the commands that still reproduce.
- Start from attempt 1: its patch passed this task's former Verify and is preserved byte for byte at `/home/yuta/.gsd-path/backup/M008-T011-20261217T131607/worktree.patch` (sha256 f217e79214bd1bdb83e8e8313e36928318d2eaa8d5f6460ef8e22ae2e54f4efa; deletions in `deleted.txt` there: `crates/eval/src/golden.rs`, `crates/eval/tests/golden_bits.rs`); re-apply it, then run the extended Verify below (it now also carries the retired checks of T001, T003, T006, T010 — IME package checks, D-Bus harness, `sweet-fcitx5`/`fluentim-mitsume` tests, the quality-threads hash, an `--adapter ime --slices --ablation` reduced run). Files outside this task's `files` (IME, scripts, `crates/mitsume`) must not change; if one of those checks fails for a reason outside them, stop and report.
- Task-local shape (no other task consumes it): `--engine zenz` → exit 2; zenz `--compare` → exit 1 with one error line.
- Task-local shape (no other task consumes it): Unchanged: `--default-check` output on the three committed files equals `eval/baseline/m008-default-check.txt`; `--compare` identical for `m008-mitsume-reduced.txt` and `mitsume-v1-nano-x86_64-reduced.txt`; the sweep `command:` reproduces `m008-mitsume-dev-sweep.txt`.

## Interface contract

- After T011 `fluentim-eval` has no direct dependency on `fluentim-runtime` and no use of `fluentim_rule::Engine` (`fluentim-rule` stays a dependency for the `Judge` seam only; the transitive `fluentim-runtime` through `fluentim-rule`/`fluentim-mitsume`/`sweet-fcitx5` remains until T012); T012 then deletes `fluentim-runtime` and `crates/rule/src/engine.rs`.
- With `--adapter ime`: `--strong-nats <y>` is accepted (it stays a usage error, exit 2, for the M006 adapter); the defaults are `--threshold-nats` = `sweet_fcitx5::MITSUME_THRESHOLD_NATS` and `--strong-nats` = `sweet_fcitx5::MITSUME_STRONG_NATS`; `args:` always carries `--threshold-nats <x> --strong-nats <y>`.
- `eval/baseline/m008-mitsume-dev-sweep.txt`: the verbatim `--sweep` stdout (T006 contract format); its first line `command: fluentim-eval <args>` is the documented sweep command; re-running it reproduces the file byte for byte.
- `eval/baseline/m008-previous-dev.txt`: verbatim previous-default dev quality report (`--engine zenz --typing-split dev --latency-passes 0`).
- `fluentim-eval --default-check <previous> --baseline <recorded baseline> --report <mitsume>`: file-only; output and exit codes as in Approach; `eval/baseline/m008-default-check.txt` is its unedited output over `eval/baseline/m008-previous.txt`, `eval/baseline/x86_64-xsmall.txt`, `eval/baseline/m008-mitsume.txt`.
- `fluentim-eval` without `--engine` ≡ `--engine mitsume --adapter ime`; written `args:` always carry `--engine` (and `--adapter` for Mitsume); `--compare` reads legacy `args:` as above.
- `eval/baseline/m008-mitsume-reduced.txt`: reproducible with `unshare -rn fluentim-eval --compare eval/baseline/m008-mitsume-reduced.txt` → `compare: identical` (used by T011 and the project Verify).

## Intent coverage

- None

## Acceptance criteria

1. `cargo test -p fluentim-eval` passes; `git grep` finds no `fluentim_runtime`, `fluentim-runtime`, `Engine::load`, `EngineOptions`, `FLUENTIM_DICT`, `FLUENTIM_ZENZ` or `system.dict` under `crates/eval` and `nix/eval.nix`.
2. `--compare` of `m008-mitsume-reduced.txt` and `mitsume-v1-nano-x86_64-reduced.txt` prints `compare: identical`; `--default-check` reproduces `m008-default-check.txt`; the sweep command reproduces `m008-mitsume-dev-sweep.txt`; `--engine zenz` exits 2; `--strong-nats` still parses with `--adapter ime` (`m008-mitsume-reduced.txt`'s `args:` carries it, so its `--compare` proves it).
3. `docs/evaluation.md` states which reports are read-only records and which still reproduce.
4. (supersedes T001, T003, T006, T010 — replacement) `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` exits 1 with one `fluentim-eval:` error line naming the read-only record (replaces the zenz `compare: identical` of all four); the remaining checks of the four retired Verifies still pass: `cargo test` of `fluentim-eval`, `fluentim-mitsume`, `sweet-fcitx5`; the D-Bus harness; `check-nix-output.sh`, `check-inference-libs.sh`, the installed `english.dat` equal to `.#mitsume-english-dat`, the five Mitsume notices, `check-provenance.sh`, `check-privacy.sh` (generated scope), no `scripts/check-ime-free.sh` (T003); the M006 reduced run with `--quality-threads 8` has the same result hash as `mitsume-v1-nano-x86_64-reduced.txt` and the T001 lines of `docs/m008-mitsume.md` remain (T001); an `--adapter ime --subset reduced --slices --ablation` run prints `== slices ==` with the context-bearing line, no removed table slice line (`slice net_slang.tsv`), `== ablation ==` with `unknown_word off`, `adapter: ime`, the `english.dat: sha256` line and `args:` with `--adapter ime` and `--strong-nats`, and `--sweep --reference … --typing-split test` exits 2 (T006); the T010 harness/README/doc checks (`(18)`, `candidate range: Left|Right`, no `区切りの違う候補`, README names Mitsume) hold (T010).

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval && ! git grep -nE 'fluentim[-_]runtime|Engine::load|EngineOptions|FLUENTIM_DICT|FLUENTIM_ZENZ|system\.dict' -- crates/eval nix/eval.nix && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && for b in m008-mitsume-reduced mitsume-v1-nano-x86_64-reduced; do unshare -rn "$ev/bin/fluentim-eval" --compare "eval/baseline/$b.txt" | grep -qx 'compare: identical' || exit 1; done && "$ev/bin/fluentim-eval" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt > "$t/d.txt" && cmp "$t/d.txt" eval/baseline/m008-default-check.txt && a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && test -n "$a" && unshare -rn "$ev/bin/fluentim-eval" $a > "$t/s.txt" && cmp "$t/s.txt" eval/baseline/m008-mitsume-dev-sweep.txt && { "$ev/bin/fluentim-eval" --engine zenz --subset reduced >/dev/null 2>&1; test $? -eq 2; } && grep -Eq '^args: .*--strong-nats [0-9]' eval/baseline/m008-mitsume-reduced.txt && grep -qi 'read-only' docs/evaluation.md && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-mitsume -p sweet-fcitx5 && { unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt > "$t/z.txt" 2> "$t/z.err"; test $? -eq 1; } && test "$(grep -c '^fluentim-eval: error: ' "$t/z.err")" -eq 1 && grep -q 'read-only record' "$t/z.err" && ! test -e scripts/check-ime-free.sh && bash scripts/check-nix-output.sh "$out" && nix develop -c bash scripts/check-inference-libs.sh "$out" && cmp "$out/share/fluentim/mitsume-v1-nano/english.dat" "$(nix build .#mitsume-english-dat --no-link --print-out-paths)/english.dat" && for f in mitsume-engine mitsume-v1-nano mitsume-single-kanji mitsume-signs ggml; do test -s "$out/share/fluentim/licenses/$f.txt" || exit 1; done && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && bash scripts/check-provenance.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset reduced --latency-passes 0 --threshold-nats 2.7 --quality-threads 8 > "$t/q8.txt" && h1=$(sed -n 's/^result hash: //p' eval/baseline/mitsume-v1-nano-x86_64-reduced.txt) && h8=$(sed -n 's/^result hash: //p' "$t/q8.txt") && test -n "$h1" && test "$h1" = "$h8" && grep -qx 'quality threads 1 vs 8 (reduced result hash): equal' docs/m008-mitsume.md && grep -qx 'English path (spellings as own segments, remaining reading by public convert): yes' docs/m008-mitsume.md && grep -qx 'repeat at IME threads: identical' docs/m008-mitsume.md && grep -qF -- '--quality-threads' docs/evaluation.md && unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --adapter ime --subset reduced --latency-passes 0 --slices --ablation > "$t/r.txt" && grep -qx '== slices ==' "$t/r.txt" && grep -Eq '^context-bearing exact match: [0-9]+/[0-9]+ \(' "$t/r.txt" && ! grep -q '^slice net_slang\.tsv: ' "$t/r.txt" && grep -qx '== ablation ==' "$t/r.txt" && grep -Eq '^unknown_word off: wrong-commit rate ' "$t/r.txt" && grep -qx 'adapter: ime' "$t/r.txt" && grep -Eq '^english\.dat: sha256 [0-9a-f]{64}$' "$t/r.txt" && grep -Eq '^args: .*--adapter ime' "$t/r.txt" && grep -Eq '^args: .*--strong-nats [0-9]' "$t/r.txt" && { "$ev/bin/fluentim-eval" --sweep --reference eval/baseline/m008-previous-dev.txt --engine mitsume --adapter ime --typing-split test >/dev/null 2>&1; test $? -eq 2; } && grep -qF -- '--ablation' docs/evaluation.md && grep -qF -- '--sweep' docs/evaluation.md && grep -qF -- '--slices' docs/evaluation.md && grep -q 'N5' docs/m008-mitsume.md && grep -qF '(18)' docs/m008-mitsume.md && grep -qF 'candidate range: Left' crates/fcitx5/tests/dbus_harness.py && grep -qF 'candidate range: Right' crates/fcitx5/tests/dbus_harness.py && ! grep -qF '区切りの違う候補' README.md docs/walkthrough.md && grep -qi 'mitsume' README.md && grep -qF 'm008-mitsume-reduced.txt' docs/evaluation.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after the homophone ruling): `--strong-nats` is no longer removed with zenz (it feeds the carried Mitsume homophone hold on `--adapter ime`); contract line for `--adapter ime` thresholds added.
- 2026-12-17 — build_T011 (coder): removed the zenz path from `fluentim-eval`. `cli.rs`: `EngineChoice` has only `Mitsume`; `--engine zenz` is a usage error (`cli::ZENZ_REMOVED`, stderr usage, exit 2); `--model`, `--kernel`, `--activations`, `--assets` are unknown arguments (exit 2); `ZENZ_ONLY`/`MITSUME_ONLY`/`Model`/kernel/activations/`runtime_options`/`RECORDED_THRESHOLD_NATS`/`RECORDED_STRONG_NATS` removed; `IME_ONLY = ["--strong-nats"]` keeps `--strong-nats` for `--adapter ime` and rejects it for the M006 adapter; `canonical_args` always writes `--engine mitsume`. `compare.rs`: only `runtime: mitsume` reports rerun; a `runtime: own` (zenz, `args:` without `--engine` or `--engine zenz`) report fails with one line `compare::ZENZ_REMOVED` ("the zenz path was removed in M008: this zenz report is a read-only record and cannot be rerun"), exit 1; no-runtime/sweet-zenz reports keep their refusal, now also saying read-only record. `lib.rs`: `run` = `run_mitsume`; `assets_dir`, `header_section(_with)`, `zenz_body`, module `golden` deleted (`src/golden.rs` deleted). `replay.rs`: `load_engine` (`fluentim_rule::Engine`, `system.dict`) deleted. `machine.rs`: `own_feature_path` deleted. `cutoff.rs`: zenz `margin` curve (`MARGIN_GRID`, `Confidence::Margin`, `zenz_curves`) deleted. `slices.rs`: interpretation (g) — the 10 slices reading sweet-engine data (phrases from `crates/engine/src/converter`, `english.tsv` names, the six tables) and their `include_str!` removed; context-bearing line and the 5 character-class slices stay. `Cargo.toml`: `fluentim-runtime` dependency removed (`Cargo.lock` updated by `cargo check --offline`); `fluentim-rule` kept for the judge seam only (`Judge`, `Request`, `Response`, `check_hold`; `fluentim-mitsume` implements `fluentim_rule::Judge`). Note on the Interface contract "no dependency (direct or transitive within the workspace) on fluentim-runtime": the eval code no longer uses it and has no direct dependency, but `fluentim-rule` (and `fluentim-mitsume`, `sweet-fcitx5`) still depend on `fluentim-runtime` until T012 removes it there; those crates are outside T011's files. `nix/eval.nix`: `FLUENTIM_EVAL_ASSETS_DIR` and the system.dict/zenz comment removed; `FLUENTIM_EVAL_MITSUME_IME_DIR` and the M006 bundle kept. `docs/evaluation.md`: options/usage updated, new section "M008 の zenz の経路の削除（T011）" lists the read-only records (all `runtime: own` reports incl. `m008-previous*.txt`, the sweet-zenz/M004 ones, and `m008-mitsume.txt` whose 10 removed slice lines no longer reproduce), the removed options, the file-only modes, and the commands that still reproduce.
- 2026-12-17 — build_T011 tests deleted/converted: `tests/golden_bits.rs` deleted (zenz own-runtime score-bit identity only; the runtime is no longer used by eval). `tests/golden.rs`: the `== golden ==` hash tests deleted (section printed only by zenz runs; module gone); zenz parse/args tests replaced by `zenz_options_are_usage_errors` (`--engine zenz` = `ZENZ_REMOVED`, removed options unknown, usage without them); compare test converted to `compare_refuses_zenz_reports_and_old_scorer_records`; threshold/split and dev-split tests kept. `tests/cutoff_curves.rs`: `reuse_equals_fresh_replays_margin` deleted (zenz margin curve gone; same property kept on gap/marginal); zenz half of `curves_leave_other_sections_unchanged` deleted, header-suffix check moved to the Mitsume header; `latency_pass_never_reuses` converted from `zenz_curves` to `cutoff::replay_configs` over `GAP_GRID`; args/line-format test converted to M006 options and the `gap` line. `tests/report_determinism.rs`: fixture report converted to a Mitsume header (`mitsume_header_with`) on default options; kernel feature-path check replaced by rerun-of-Mitsume / refusal-of-zenz checks. `tests/hold_sweep.rs`: zenz options → M006 and default options; compare test converted to Mitsume reports plus zenz refusal. `tests/slices.rs`: five slice names; removed slices match nothing; args suffix on the default run. `tests/mitsume_judge.rs`: `--engine zenz` now an error; `--strong-nats` accepted with `--adapter ime`. `tests/sweep.rs`: `--engine zenz --sweep` error now names the M008 removal. `tests/against.rs`: `--assets` now refused; new built-command test `the_command_refuses_the_removed_zenz_path` (`--engine zenz` exit 2 with usage on stderr; `--compare` of a zenz report: one `fluentim-eval: error:` line, exit 1). `tests/versus.rs`: `--assets` refused (test renamed `versus_takes_report_and_only_data`).
- 2026-12-17 — build_T011 note: during editing the coder ran `git rm --cached crates/eval/src/golden.rs` by mistake, then immediately `git restore --staged crates/eval/src/golden.rs`; the index is back to its base state (`git diff --cached` empty) and the file is deleted only in the working tree.
- 2026-12-17 — build_T011 Verify (dispatch_driver.py verify --task-id T011, not evidence): status pass, exit 0 — `cargo test --locked -p fluentim-eval` all test binaries ok (with FLUENTIM_TEST_ASSETS/MITSUME/MITSUME_IME), forbidden-name `git grep` over crates/eval and nix/eval.nix empty, `--compare` of m008-mitsume-reduced.txt and mitsume-v1-nano-x86_64-reduced.txt identical, `--default-check` output = m008-default-check.txt, sweep command output = m008-mitsume-dev-sweep.txt, `--engine zenz` exit 2, `--strong-nats` in m008-mitsume-reduced args, `read-only` in docs/evaluation.md. No committed report was edited; no latency measured.
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t011-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: curves line 266/284
  fluentim-eval: curves line 267/284
  fluentim-eval: curves line 268/284
  fluentim-eval: curves line 269/284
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
  ```
- 2026-12-17 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t011-verify): fail, exit 1; output tail:
  ```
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
  fluentim-eval: error: the zenz path was removed in M008: this zenz report is a read-only record and cannot be rerun
  ```
- 2026-12-17 — orchestrator regression Verify of T003 (sidecar gsd-path-verify/task-t011-verify): fail, exit 1; output tail:
  ```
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
  fluentim-eval: error: the zenz path was removed in M008: this zenz report is a read-only record and cannot be rerun
  ```
- 2026-12-17 — orchestrator regression Verify of T005 (sidecar gsd-path-verify/task-t011-verify): pass, exit 0; output tail:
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
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t011-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:4190823): GLib-GIRepository-WARNING **: 12:14:14.372: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-17 — orchestrator regression Verify of T006 (sidecar gsd-path-verify/task-t011-verify): fail, exit 1; output tail:
  ```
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
       Running tests/ablation.rs (target/debug/deps/ablation-865da9cba2eb7dd0)
       Running tests/cutoff_curves.rs (target/debug/deps/cutoff_curves-0c33d89418bd3f9d)
       Running tests/report_determinism.rs (target/debug/deps/report_determinism-c7ecb1499e34465a)
       Running tests/slices.rs (target/debug/deps/slices-92009c5739d6da33)
       Running tests/sweep.rs (target/debug/deps/sweep-f26b1d325b69a362)
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t011-verify' is dirty
  fluentim-eval: error: the zenz path was removed in M008: this zenz report is a read-only record and cannot be rerun
  ```
- 2026-12-17 — orchestrator regression Verify of T008 (sidecar gsd-path-verify/task-t011-verify): pass, exit 0; output tail:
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
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t011-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:130130): GLib-GIRepository-WARNING **: 12:43:34.993: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-17 — orchestrator regression Verify of T009 (sidecar gsd-path-verify/task-t011-verify): pass, exit 0; output tail:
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
       Running tests/default_check.rs (target/debug/deps/default_check-132c425f77b8c4e8)
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t011-verify' is dirty
  ```
- 2026-12-17 — orchestrator regression Verify of T010 (sidecar gsd-path-verify/task-t011-verify): fail, exit 1; output tail:
  ```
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
  fluentim-eval: error: the zenz path was removed in M008: this zenz report is a read-only record and cannot be rerun
  ```
- 2026-12-17 — orchestrator: landing blocked (dispatch_driver finish): own Verify pass (exit 0); regression Verifies of T001, T003, T006 and T010 fail, each only at `fluentim-eval: error: the zenz path was removed in M008: this zenz report is a read-only record and cannot be rerun` — their Verifies rerun `--compare` on zenz reports (e.g. eval/baseline/own-x86_64-xsmall-reduced.txt), which this task removes by design (PLAN.md Dependency notes "until T011"; INTENT E1); T005, T008, T009 regressions pass. Plan defect: T011 carries no `supersedes` for those Verifies (a plan-approved field) → build recovery to plan (INTENT unchanged). The attempt's work (23 paths; deletes crates/eval/src/golden.rs and crates/eval/tests/golden_bits.rs; no new files) is preserved byte for byte in /home/yuta/.gsd-path/backup/M008-T011-20261217T131607 (worktree.patch sha256 f217e79214bd1bdb83e8e8313e36928318d2eaa8d5f6460ef8e22ae2e54f4efa); the primary was restored to HEAD and the task returned to pending.
- 2026-12-17 — planner (plan build-repair, recovery base 5fd3a6825cdb96e9536a8ae3340ff90e010caee0): `supersedes: [T001, T003, T006, T010]` added — their Verifies rerun the zenz `--compare` of `own-x86_64-xsmall-reduced.txt`, which this task makes a read-only record by design, so landing was blocked by the regression rule (T005, T008, T009 passed and stay live; T002, T004, T007, T013 share no file with T011). AC4 added and the Verify extended with every other check of the four retired Verifies plus the zenz-refusal replacement, because this Verify now runs in their place for T012. Interface contract line on `fluentim-runtime` reworded to what T011 can deliver (no direct dependency; transitive removal is T012's). Approach names the preserved attempt-1 patch.
- 2026-12-17 — build_T011 attempt 2 (redispatch after the supersedes repair): re-applied the preserved attempt-1 patch (sha256 f217e792…, `git apply --exclude=.project/*`; deletions of `crates/eval/src/golden.rs` and `crates/eval/tests/golden_bits.rs` in the working tree only; Git index untouched) on base dbe2812; no further source changes. Extended Verify (dispatch_driver.py verify --task-id T011, not evidence): status pass, exit 0 — fluentim-eval, fluentim-mitsume and sweet-fcitx5 tests ok; forbidden-name grep empty; the two Mitsume `--compare` identical; `--default-check` and sweep reproduce byte for byte; `--engine zenz` exit 2; zenz `--compare own-x86_64-xsmall-reduced.txt` exit 1 with one `fluentim-eval: error:` line containing "read-only record"; no check-ime-free.sh; check-nix-output, check-inference-libs, english.dat cmp, five notices, D-Bus harness (ALL PASSED), check-provenance, check-privacy (generated) ok; quality-threads 8 hash equal; `--adapter ime --slices --ablation` reduced run lines ok with no `slice net_slang.tsv`; `--sweep … --typing-split test` exit 2; doc/harness/README greps ok. No committed report edited; no latency measured.
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t011-verify): pass, exit 0; output tail:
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
- 2026-12-17 — orchestrator regression Verify of T005 (sidecar gsd-path-verify/task-t011-verify): pass, exit 0; output tail:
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
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t011-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:455404): GLib-GIRepository-WARNING **: 15:01:47.212: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-17 — orchestrator regression Verify of T008 (sidecar gsd-path-verify/task-t011-verify): pass, exit 0; output tail:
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
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t011-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:584045): GLib-GIRepository-WARNING **: 15:30:45.776: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-17 — orchestrator regression Verify of T009 (sidecar gsd-path-verify/task-t011-verify): pass, exit 0; output tail:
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
       Running tests/default_check.rs (target/debug/deps/default_check-132c425f77b8c4e8)
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t011-verify' is dirty
  ```
- 2026-12-17 — orchestrator regression Verify of T001 retired: superseded by T011
- 2026-12-17 — orchestrator regression Verify of T003 retired: superseded by T011
- 2026-12-17 — orchestrator regression Verify of T006 retired: superseded by T011
- 2026-12-17 — orchestrator regression Verify of T010 retired: superseded by T011
