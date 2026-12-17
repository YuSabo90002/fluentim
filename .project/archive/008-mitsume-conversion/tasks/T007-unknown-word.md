---
id: T007
title: 未知語の保留条件を Mitsume に持ち込むかを dev の評価で決める（english.dat の頻度選びは C9 でやめた）
wave: 3
deps: [T006, T005]
status: done
agent: build_T007
base: 174488ec8db496ed8b117d6cdd9dcdb6f7508a36
worktree: null
task_branch: null
files:
  - crates/mitsume/src/ime.rs
  - eval/baseline/m008-mitsume-dev-ablation.txt
  - docs/m008-mitsume.md
---

# T007 — 未知語の保留条件を Mitsume に持ち込むかを dev の評価で決める（english.dat の頻度選びは C9 でやめた）

## Context

INTENT E4 (owner ruling C4 "固定区間と英語は必須、保留条件は測って決める (推奨)"): each hold condition is carried onto the Mitsume path or dropped with its measured effect. SYNTHESIS § Hold conditions under E4 — `UnknownWord` is carried if the pinned API gives a per-segment signal (T001's `unknown-word signal:` line in `docs/m008-mitsume.md`) and, on the dev split, turning it on does not raise wrong-commit; otherwise dropped. This must be fixed before the threshold sweep (T008) and the E1 measurement (T009) replay the final configuration (LESSONS 005: re-fit with the change). The former `english.dat` count selection of this task is withdrawn by INTENT C9 ("…頻度を評価で選ぶ手順（E7）はやめます。"): the count is the fixed `englishCount` of T002 and the IME does not use `english.dat`. Quality only, no latency (LESSONS 005). The homophone condition and `strong_nats` are carried by owner ruling (2026-12-16, "同音の保留を Mitsume で継ぐ (推奨) …", PLAN.md Dependency notes; T005 computes the gap, T008 re-fits `strong_nats`); this task does not decide them — the dev run here uses the provisional `MITSUME_STRONG_NATS` 1.39 and its `homophones off` line is informational. Read INTENT.md (E4, C9), `docs/m008-mitsume.md`, docs/evaluation.md (`--adapter`, `--ablation`), `crates/mitsume/src/ime.rs`.

## Approach

- If `docs/m008-mitsume.md` records `unknown-word signal: no`: record `unknown_word on Mitsume: dropped` with the reason (no signal in the pinned public API, citing T001's line), keep `CARRY_UNKNOWN_WORD = false`, run nothing and commit no report.
- Otherwise run once (quality only, `unshare -rn`, `--latency-passes 0`): `fluentim-eval --engine mitsume --adapter ime --typing-split dev --ablation` (plus `--quality-threads 8` only when `docs/m008-mitsume.md` records `quality threads 1 vs 8 (reduced result hash): differs`) with `.#eval` built from this task's tree and `CARRY_UNKNOWN_WORD = true`; save stdout verbatim as `eval/baseline/m008-mitsume-dev-ablation.txt` (about 15–20 min; record wall time in the Log). Carried when the main pass's wrong-commit rate is ≤ its `unknown_word off` line's; record `unknown_word on Mitsume: carried` or `…: dropped` with both numbers and the report line they come from, and set `CARRY_UNKNOWN_WORD` in `crates/mitsume/src/ime.rs` accordingly.
- No threshold, default, harness or Nix change here (the sweep is T008); dev only — the test split is not used for any choice (N8 spirit).
- Task-local shape (no other task consumes it): `fluentim_mitsume::ime::CARRY_UNKNOWN_WORD` set by the E4 dev rule (T005 contract).
- Task-local shape (no other task consumes it): `docs/m008-mitsume.md` line `unknown_word on Mitsume: carried|dropped`.

## Interface contract

- `pub const CARRY_UNKNOWN_WORD: bool` in `fluentim_mitsume::ime` — whether `SegmentView.unknown` reflects Mitsume's unknown-word signal (`false` ⇒ always `false`).
- Arguments (recorded in `args:` when given; absence reproduces earlier reports): `--adapter ime` (with `--engine mitsume` only); `--slices`; `--ablation`; `--sweep --reference <file>` (Mitsume, `--typing-split dev` only).
- `== ablation ==` lines: `<condition> off: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>` for `homophones`, `reselected`, `disagreement`, `unknown_word`.

## Intent coverage

- None

## Acceptance criteria

1. (E4) `docs/m008-mitsume.md` records `unknown_word on Mitsume: carried|dropped` with the dev numbers from the committed unedited `eval/baseline/m008-mitsume-dev-ablation.txt` (`--adapter ime`, `--typing-split dev`, `== ablation ==`), or with the missing signal when T001 recorded `unknown-word signal: no`; `CARRY_UNKNOWN_WORD` matches it.
2. No count-selection artefact exists (no `eval/baseline/m008-english-dev-*.txt`, no per-count Nix package).

## Verify

```bash
set -o pipefail; d=docs/m008-mitsume.md && grep -Eqx 'unknown_word on Mitsume: (carried|dropped)' "$d" && if grep -qx 'unknown_word on Mitsume: carried' "$d"; then grep -q 'CARRY_UNKNOWN_WORD: bool = true' crates/mitsume/src/ime.rs; else grep -q 'CARRY_UNKNOWN_WORD: bool = false' crates/mitsume/src/ime.rs; fi && if grep -qx 'unknown-word signal: yes' "$d"; then f=eval/baseline/m008-mitsume-dev-ablation.txt && grep -Eq '^args: .*--adapter ime' "$f" && grep -Eq '^args: .*--typing-split dev' "$f" && grep -qx '== ablation ==' "$f" && grep -Eq '^unknown_word off: wrong-commit rate ' "$f"; else grep -qx 'unknown-word signal: no' "$d"; fi && test -z "$(git ls-files 'eval/baseline/m008-english-dev-*')" && out=$(nix build .#fluentim --no-link --print-out-paths) && FLUENTIM_TEST_MITSUME="$(nix build .#mitsume-v1-nano --no-link --print-out-paths)" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-mitsume --test ime
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after C9/C10): `english.dat` count selection (candidate counts, five dev reports, `english_commits.rs`, `englishCount` edit) removed per C9; task keeps the unknown-word E4 decision with one dev ablation report `eval/baseline/m008-mitsume-dev-ablation.txt` (only when T001 found a signal); deps `[T006, T005, T002]` → `[T006, T005]`; file renamed from `T007-english-count-unknown.md`.
- 2026-12-16 — planner (build repair after the homophone ruling): Context notes that the homophone condition is carried by owner ruling and not decided here; contract and Verify unchanged.
- 2026-12-16 — coder (build_T007): T001 records `unknown-word signal: yes` and `quality threads 1 vs 8 (reduced result hash): equal` (so no `--quality-threads 8`). Built `.#eval` from the task tree with `CARRY_UNKNOWN_WORD = true` (/nix/store/xgjfwpmm7lsv4q1cf7jfbvhqsia0591s-fluentim-eval-0.1.0) and ran once, quality only: `unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --adapter ime --subset full --typing-split dev --latency-passes 0 --ablation` (exit 0, wall time 180 s); stdout saved verbatim as `eval/baseline/m008-mitsume-dev-ablation.txt` (`args: --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.0 --strong-nats 1.39 --typing-split dev --ablation`). Main pass `wrong-commit rate: 3.06%` > `unknown_word off: wrong-commit rate 3.05%, hold rate 64.83%, keystrokes until flush mean 17.298` ⇒ `unknown_word on Mitsume: dropped`; `CARRY_UNKNOWN_WORD` set to `false` in `crates/mitsume/src/ime.rs`; decision recorded in `docs/m008-mitsume.md` § 未知語の保留の持ち込み. No count-selection artefact. Verify (dispatch_driver verify, not evidence): status pass, exit 0, `cargo test -p fluentim-mitsume --test ime` 13 passed.
- 2026-12-16 — orchestrator: ran `git add -N eval/baseline/m008-mitsume-dev-ablation.txt` (new file, intent-to-add for landing).
- 2026-12-16 — orchestrator Verify (sidecar gsd-path-verify/task-t007-verify): pass, exit 0; output tail:
  ```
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
  
     Compiling fluentim-rule v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t007-verify/crates/rule)
     Compiling fluentim-input v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t007-verify/crates/input)
  warning: `sweet-engine` (lib) generated 11 warnings
     Compiling fluentim-mitsume v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t007-verify/crates/mitsume)
      Finished `test` profile [unoptimized + debuginfo] target(s) in 24.95s
       Running tests/ime.rs (target/debug/deps/ime-6491d3c06aa46024)
  ```
- 2026-12-16 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t007-verify): pass, exit 0; output tail:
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
- 2026-12-16 — orchestrator regression Verify of T005 (sidecar gsd-path-verify/task-t007-verify): pass, exit 0; output tail:
  ```
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
     Compiling sweet-fcitx5 v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t007-verify/crates/fcitx5)
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.95s
       Running unittests src/lib.rs (target/debug/deps/sweet_fcitx5-d4cd581e64ce7daf)
       Running tests/config_txt.rs (target/debug/deps/config_txt-e6ffec3907138688)
       Running tests/keysym.rs (target/debug/deps/keysym-f61b9a359983e9b4)
       Running tests/log_gate.rs (target/debug/deps/log_gate-84b1ed32438344ba)
       Running tests/log_recorder.rs (target/debug/deps/log_recorder-2984b855d7008a86)
       Running tests/worker.rs (target/debug/deps/worker-cb16bfa0063a57cc)
     Doc-tests sweet_fcitx5
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t007-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:2274290): GLib-GIRepository-WARNING **: 19:14:46.619: Failed to load shared library '/nix/store/72hvf71q0vfmbyms50qgf59cnzabawm9-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/72hvf71q0vfmbyms50qgf59cnzabawm9-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
