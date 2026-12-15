---
id: T004
title: aarch64 をリポジトリから外す — qemu の基準のファイルを消し、README と docs から aarch64・qemu の手順と記述をなくす
wave: 2
deps: [T001, T002]
status: done
agent: build_T004
base: cf6e93edb702abeb66eca44f01e8bd9949e63b8c
worktree: null
task_branch: null
files:
  - eval/baseline/aarch64-xsmall-reduced-qemu.txt
  - eval/baseline/own-aarch64-xsmall-reduced-qemu.txt
  - eval/baseline/own-aarch64-xsmall-smoke-qemu-f32.txt
  - eval/baseline/own-aarch64-xsmall-smoke-qemu.txt
  - docs/evaluation.md
  - README.md
  - crates/eval/src/subset.rs
  - crates/eval/tests/subset.rs
---

# T004 — aarch64 をリポジトリから外す — qemu の基準のファイルを消し、README と docs から aarch64・qemu の手順と記述をなくす

## Context

The owner removed aarch64 from the program target (CHARTER correction 2026-12-12, "ターゲットになんとなくつっこんだ俺のうっかりなのよこれは"; memory ruling "remove aarch64 from program after M005 ships"). T001 already made the flake x86_64-linux only and removed the `eval-aarch64` package and app. What remains is the tracked qemu baseline files under `eval/baseline/` and the text that names aarch64 or qemu in `docs/evaluation.md` (the `.#eval-aarch64` commands, the qemu baselines' rows and paragraphs, the `emulation: none|qemu-aarch64` value, the `--kernel` note about NEON on aarch64, the cross-ISA identity notes). INTENT SC7/E10 absence check: search space = `nix flake show` output, `git ls-files eval/baseline`, `README.md` and `docs/`; check = case-insensitive grep for `aarch64` and `qemu`; absent = zero matches. The runtime's NEON kernel source may stay (outside the search space). N7: the removal affects no person.

## Approach

- Delete the four tracked aarch64 baseline files listed in `files`. Before deleting, grep the repository outside `.project/` for each file name (scripts, allowlists, tests, docs; LESSONS 005); the planner found references only in `docs/evaluation.md`. If you find another reader, stop with NEEDS-ORCHESTRATOR rather than editing a file outside `files`.
- Rewrite `docs/evaluation.md` so it no longer contains `aarch64` or `qemu` in any case: drop the aarch64 run section and commands, the qemu baseline rows and their explanation, and cross-ISA claims; describe the header's `emulation:` line as always `none` now (the line stays in the code because the header is not compared; do not change `crates/eval/src/machine.rs`, T003 owns the eval code in this wave); describe `--kernel` without NEON. Keep every x86_64 baseline row, command and explanation intact and accurate, including T002's `--hold` text. Keep the Japanese style of the file. Where history matters, say plainly that M005 also checked another ISA under emulation and that this target was removed in M006, without naming it.
- `README.md` currently has no aarch64 or qemu text; keep it that way (listed only so a stray mention can be removed).
- `crates/eval/src/subset.rs` and `crates/eval/tests/subset.rs` mention the emulated run in comments only; reword those comments without changing any code or subset size (the `reduced` sizes are fixed by committed baselines).
- Do not touch `docs/m006-mitsume.md`, `flake.nix`, `nix/`, or `crates/runtime` (its NEON kernel stays as unbuilt code per INTENT).

## Interface contract

- None

## Intent coverage

- SC7

## Acceptance criteria

1. (SC7, E10, N7) `nix flake show` output has no line matching `aarch64` or `qemu` (case-insensitive) and still lists `eval`, `fluentim` and `mitsume-v1-nano`; `git ls-files eval/baseline` lists no file whose name matches `aarch64` or `qemu`; `grep -riE 'aarch64|qemu' README.md docs/` finds nothing.
2. No file outside `.project/` references a deleted baseline file name; every x86_64 baseline file still listed in `docs/evaluation.md` exists.
3. Only comments change in `crates/eval/src/subset.rs` and `crates/eval/tests/subset.rs`; `cargo test -p fluentim-eval --test subset` passes.

## Verify

```bash
set -o pipefail; fs=$(nix flake show 2>&1) && echo "$fs" && ! grep -qiE 'aarch64|qemu' <<<"$fs" && grep -q 'mitsume-v1-nano' <<<"$fs" && grep -q 'eval' <<<"$fs" && test -z "$(git ls-files eval/baseline | grep -iE 'aarch64|qemu')" && ! grep -rniE 'aarch64|qemu' README.md docs/ && test ! -e eval/baseline/own-aarch64-xsmall-reduced-qemu.txt && ! git grep -nE '(own-)?aarch64-xsmall-(reduced|smoke)' -- . ':!.project' ':!.claude' && for f in $(grep -oE 'eval/baseline/[A-Za-z0-9._-]+\.txt' docs/evaluation.md | sort -u); do test -f "$f" || { echo "missing $f"; exit 1; }; done && out=$(nix build .#fluentim --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test subset && ! grep -niE 'aarch64|qemu' crates/eval/src/subset.rs crates/eval/tests/subset.rs
```

Heavy: no

## Log

- 2026-12-15 — created by planner
- 2026-12-15 — coder (build_T004): preflight clean; git grep outside .project/.claude found the four deleted baseline names only in docs/evaluation.md (crates/eval/src/machine.rs:17 doc comment names aarch64 but is outside the SC7 search space and owned by T003; not edited). Deleted the four eval/baseline/*aarch64*qemu* files; rewrote docs/evaluation.md (removed eval-aarch64 run section, commands, qemu baseline rows and notes, cross-ISA claims; `--kernel`/`feature path` without NEON; `emulation:` described as always `none`; M005 history kept without naming the ISA); reworded comments only in crates/eval/src/subset.rs and crates/eval/tests/subset.rs (sizes unchanged); README.md unchanged (no matches). Coder Verify (dispatch_driver verify): status pass, exit 0, subset tests 7 passed (not evidence).
- 2026-12-15 — orchestrator Verify (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
  ```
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
  
     Compiling fluentim-rule v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t004-verify/crates/rule)
     Compiling fluentim-log v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t004-verify/crates/log)
     Compiling fluentim-input v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t004-verify/crates/input)
  warning: `sweet-engine` (lib) generated 11 warnings
     Compiling sweet-fcitx5 v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t004-verify/crates/fcitx5)
     Compiling fluentim-eval v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t004-verify/crates/eval)
      Finished `test` profile [unoptimized + debuginfo] target(s) in 26.16s
       Running tests/subset.rs (target/debug/deps/subset-4a0a324e7e36c8b4)
  ```
- 2026-12-15 — orchestrator regression Verify of T002 (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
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
