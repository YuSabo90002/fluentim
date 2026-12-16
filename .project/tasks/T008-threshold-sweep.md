---
id: T008
title: 前の既定の dev の報告を作り、1 つのコマンドで dev の閾値（threshold_nats と strong_nats）を格子探索して、出た値を IME と評価の Mitsume の既定の閾値にする
wave: 3
deps: [T007, T006]
status: done
agent: build_T008
base: 4e55b0516ecdeb9c1f28c35804a2fbb1745afc61
worktree: null
task_branch: null
files:
  - eval/baseline/m008-previous-dev.txt
  - eval/baseline/m008-mitsume-dev-sweep.txt
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/dbus_harness.py
  - docs/m008-mitsume.md
  - docs/evaluation.md
---

# T008 — 前の既定の dev の報告を作り、1 つのコマンドで dev の閾値（threshold_nats と strong_nats）を格子探索して、出た値を IME と評価の Mitsume の既定の閾値にする

## Context

SC6: the re-fitted margin thresholds and their sweep are committed, and the documented sweep command reproduces the chosen values exactly. E9 (owner ruling C5 "開発分割で1コマンドの格子探索 (推奨)"): one documented command searches a grid of threshold values on the dev split only, applies a written selection rule and prints the chosen values; rerunning it reproduces the committed sweep output byte for byte; the test split is used only for the final report. N8: no threshold picked on the test split, no committed value the sweep did not print. SYNTHESIS § Threshold re-fit: the rule reads the previous default's dev hold rate from a committed previous-default dev report (fresh, quality only, produced before deletion, so the sweep reproduces after the zenz path is gone); the stdout is committed verbatim (no hand-copied summary); the IME and eval Mitsume defaults are set to the printed value; SYNTHESIS's "`strong_nats` is not swept (dropped, E4)" is superseded by the owner ruling of 2026-12-16 (verbatim: "同音の保留を Mitsume で継ぐ (推奨) — 読みの最後の区切りについて、Mitsume の候補どうしの差から同音の差を作り、今の同音の保留をそのまま効かせます。E4 の「継ぐか落とすかを測って報告」の範囲内で、意図（INTENT）は変えません。計画と判断の文書の「同音は落とす」を「継ぐ」に直し、strong_nats も合わせ直しの対象に入れます。"): the one sweep command covers `threshold_nats` × `strong_nats` (T006 rule, INTENT Scope in "Re-fitting `threshold_nats` / `strong_nats` … by one committed dev-split sweep command"); runs after the final adapter and the unknown-word decision (T007), before E1 (T009). Quality only, no latency (LESSONS 005).

## Approach

- Previous-default dev reference: `unshare -rn "$ev/bin/fluentim-eval" --engine zenz --typing-split dev --latency-passes 0` (the IME's previous default: sweet-engine + zenz-v3.1-xsmall, 2.7 / 1.39, hold 3, all conditions on) with `.#eval` built from this task's tree; stdout verbatim → `eval/baseline/m008-previous-dev.txt` (about 20 min).
- Sweep: `unshare -rn "$ev/bin/fluentim-eval" --sweep --reference eval/baseline/m008-previous-dev.txt --engine mitsume --adapter ime --typing-split dev` (plus `--quality-threads 8` only when `docs/m008-mitsume.md` records `quality threads 1 vs 8 (reduced result hash): differs`) on the final configuration (`CARRY_UNKNOWN_WORD` as T007 set it; the installed `english.dat` is unused by the IME, INTENT C9); stdout verbatim → `eval/baseline/m008-mitsume-dev-sweep.txt` (about 15–20 min). Run it a second time and `cmp` before committing; record both wall times in the Log. If `chosen: none`, stop with NEEDS-ORCHESTRATOR with the output.
- Set `MITSUME_THRESHOLD_NATS` and `MITSUME_STRONG_NATS` in `crates/fcitx5/src/config.rs` to the printed choice (the eval's `--adapter ime` defaults read these constants, T006). Add a test in `crates/fcitx5/tests/config_txt.rs` that reads `eval/baseline/m008-mitsume-dev-sweep.txt` (path relative to the crate manifest) and asserts its `chosen: threshold-nats <x> strong-nats <y>` equals (`MITSUME_THRESHOLD_NATS`, `MITSUME_STRONG_NATS`); update any assertion pinning the old 2.0 / provisional 1.39 Mitsume values in `config_txt.rs` and `crates/fcitx5/tests/dbus_harness.py` (the `converter = mitsume` scenes' config line). If the harness's Mitsume English + Space scene (29) fails at the chosen values, stop with NEEDS-ORCHESTRATOR quoting the sweep's chosen line and the failing check; never hand-pick a value the sweep did not print (N8).
- `strong_nats`: swept and chosen with `threshold_nats` (owner ruling 2026-12-16); it feeds only the homophone condition, which the Mitsume path carries on the last segment (T005).
- `docs/m008-mitsume.md`: a section with the documented sweep command (exactly the `command:` line's arguments), the rule, the reference file and how it was produced, the chosen values, and that `strong_nats` is swept with `threshold_nats` (the owner ruling quoted). `docs/evaluation.md`: list the two new baseline files and how to reproduce the sweep (`a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && fluentim-eval $a | cmp - eval/baseline/m008-mitsume-dev-sweep.txt`).
- Do not change `hold` (3), the zenz defaults (2.7 / 1.39) or the default converter.

## Interface contract

- `eval/baseline/m008-mitsume-dev-sweep.txt`: the verbatim `--sweep` stdout (T006 contract format); its first line `command: fluentim-eval <args>` is the documented sweep command; re-running it reproduces the file byte for byte.
- `eval/baseline/m008-previous-dev.txt`: verbatim previous-default dev quality report (`--engine zenz --typing-split dev --latency-passes 0`).
- `sweet_fcitx5::MITSUME_THRESHOLD_NATS` and `sweet_fcitx5::MITSUME_STRONG_NATS` = the values of the sweep's `chosen: threshold-nats <x> strong-nats <y>` line.
- `pub const MITSUME_STRONG_NATS: f64` in `sweet_fcitx5::config`, re-exported at the crate root (`sweet_fcitx5::MITSUME_STRONG_NATS`; provisional `1.39` until T008 sets the sweep's choice): with `converter = mitsume` and no `strong_nats` line, the rule's `strong_nats` is `MITSUME_STRONG_NATS`.
- Arguments (recorded in `args:` when given; absence reproduces earlier reports): `--adapter ime` (with `--engine mitsume` only); `--slices`; `--ablation`; `--sweep --reference <file>` (Mitsume, `--typing-split dev` only).
- `--sweep` stdout: first line `command: fluentim-eval <args>` (re-running `fluentim-eval <args>` reproduces the whole stdout), then `rule: …`, `reference …`, the grid lines `threshold-nats <x> strong-nats <y>: wrong-commit rate <w>%, hold rate <h>%, keystrokes until flush mean <k>, feasible: yes|no` (every pair of `GAP_GRID` × `STRONG_GRID`, threshold ascending, then strong ascending), last line `chosen: threshold-nats <x> strong-nats <y> (dev hold rate <h>% <= reference dev hold rate <r>%)`.

## Intent coverage

- SC6

## Acceptance criteria

1. (SC6, E9, N8) `eval/baseline/m008-mitsume-dev-sweep.txt` is the unedited stdout of the documented dev-only sweep, whose reference is the committed `eval/baseline/m008-previous-dev.txt`; re-running the command in its `command:` line reproduces it byte for byte; `MITSUME_THRESHOLD_NATS` and `MITSUME_STRONG_NATS` equal its `chosen:` values (asserted by `crates/fcitx5/tests/config_txt.rs`).
2. `docs/m008-mitsume.md` documents the command, rule, reference and choice, and records `strong_nats` as swept with `threshold_nats` (owner ruling 2026-12-16); the D-Bus harness passes, including the Mitsume English + Space scene (29).

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p sweet-fcitx5 --test config_txt && r=eval/baseline/m008-previous-dev.txt && grep -qx 'model: zenz-v3.1-xsmall' "$r" && grep -Eq '^args: .*--typing-split dev' "$r" && grep -Eq '^args: .*--latency-passes 0' "$r" && ! grep -qx '== latency ==' "$r" && s=eval/baseline/m008-mitsume-dev-sweep.txt && a=$(sed -n '1s/^command: fluentim-eval //p' "$s") && test -n "$a" && printf '%s\n' "$a" | grep -qF -- "--reference $r" && printf '%s\n' "$a" | grep -qF -- '--typing-split dev' && grep -Eq '^chosen: threshold-nats [0-9.]+ strong-nats [0-9.]+ ' "$s" && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" $a > "$t/s.txt" && cmp "$t/s.txt" "$s" && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && grep -qF 'm008-mitsume-dev-sweep.txt' docs/m008-mitsume.md && grep -q 'strong_nats' docs/m008-mitsume.md && grep -qF 'm008-mitsume-dev-sweep.txt' docs/evaluation.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after C9/C10): references to T007's `english.dat` count removed (C9); T008 → T007 now waits only for the unknown-word decision.
- 2026-12-16 — planner (build repair after the homophone ruling): `strong_nats` is now swept with `threshold_nats` in the same command (T006 `GAP_GRID` × `STRONG_GRID`, written rule) and `MITSUME_STRONG_NATS` is set to the printed choice; "strong_nats not swept/dropped" removed; AC/Verify follow.
- 2026-12-16 — coder (build_T008): preflight clean (`docs/m008-mitsume.md` records `quality threads 1 vs 8 (reduced result hash): equal`, so no `--quality-threads 8`; `CARRY_UNKNOWN_WORD = false` from T007). Quality only, `--latency-passes 0`, no latency measured (LESSONS 005).
  - Previous-default dev reference: `.#eval` of this task's tree (base 4e55b05 + task edits), `unshare -rn "$ev/bin/fluentim-eval" --engine zenz --typing-split dev --latency-passes 0` → stdout verbatim `eval/baseline/m008-previous-dev.txt` (exit 0, wall 545 s). `wrong-commit rate: 6.19%`, `hold rate: 69.39%`, `keystrokes until flush: mean 35.747`.
  - Sweep: `unshare -rn "$ev/bin/fluentim-eval" --sweep --reference eval/baseline/m008-previous-dev.txt --engine mitsume --adapter ime --typing-split dev` → stdout verbatim `eval/baseline/m008-mitsume-dev-sweep.txt` (exit 0, wall 792 s). Last line `chosen: threshold-nats 1.0 strong-nats 3.0 (dev hold rate 47.68% <= reference dev hold rate 69.39%)`; chosen point `wrong-commit rate 2.94%, hold rate 47.68%`; previous provisional Mitsume point `threshold-nats 2.0 strong-nats 1.39: wrong-commit rate 3.05%, hold rate 64.83%`. Second run of the `command:` line's args with `.#eval` rebuilt after the constant change: exit 0, wall 785 s, `cmp` identical.
  - `MITSUME_THRESHOLD_NATS = 1.0`, `MITSUME_STRONG_NATS = 3.0` (config.rs). config_txt.rs: new `mitsume_defaults_are_the_dev_sweep_choice` reads the sweep's `chosen:` line; pinned 2.0 / 1.39 Mitsume assertions now use the constants; two tests that implicitly assumed `MITSUME_STRONG_NATS` == the sweet default (1.39) now expect the Mitsume strong default (invalid `strong_nats` under `converter = mitsume`; "nothing else changes" excludes `strong_nats`, checked in its own test). dbus_harness.py pins no Mitsume threshold value: unchanged. D-Bus harness: ALL PASSED, incl. `mitsume: English + Space (KeyBoard)` (29). docs/m008-mitsume.md section 「閾値の合わせ直し」, docs/evaluation.md baseline table + reproduce command.
  - Verify (`dispatch_driver.py verify --task-id T008`): exit 0 — config_txt 26 passed, report greps pass, sweep rerun `cmp` identical, D-Bus harness ALL PASSED, doc greps pass. (First attempt failed in config_txt on two tests that assumed MITSUME_STRONG_NATS == 1.39; fixed as above.)
- 2026-12-16 — orchestrator: ran `git add -N eval/baseline/m008-previous-dev.txt eval/baseline/m008-mitsume-dev-sweep.txt` (new files, intent-to-add for landing).
- 2026-12-16 — orchestrator Verify (sidecar gsd-path-verify/task-t008-verify): pass, exit 0; output tail:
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
  fluentim-eval: sweep: 38023 inference calls, 2919949 reused
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t008-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:2865940): GLib-GIRepository-WARNING **: 21:14:37.781: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-16 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t008-verify): pass, exit 0; output tail:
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
- 2026-12-16 — orchestrator regression Verify of T003 (sidecar gsd-path-verify/task-t008-verify): pass, exit 0; output tail:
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
- 2026-12-16 — orchestrator regression Verify of T005 (sidecar gsd-path-verify/task-t008-verify): pass, exit 0; output tail:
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
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t008-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:2887747): GLib-GIRepository-WARNING **: 21:47:43.867: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-16 — orchestrator regression Verify of T006 (sidecar gsd-path-verify/task-t008-verify): pass, exit 0; output tail:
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
