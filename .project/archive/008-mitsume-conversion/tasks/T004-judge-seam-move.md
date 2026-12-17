---
id: T004
title: 判定の継ぎ目の型を crates/rule/src/judge.rs に移す（engine.rs を消す T012 の前に、名前も動きも変えない）
wave: 2
deps: []
status: done
agent: build_T004
base: 617fc2d8f70666237887ab6dbf7c96e667de4059
worktree: null
task_branch: null
files:
  - crates/rule/src/judge.rs
  - crates/rule/src/engine.rs
  - crates/rule/src/lib.rs
  - crates/rule/src/logic.rs
---

# T004 — 判定の継ぎ目の型を crates/rule/src/judge.rs に移す（engine.rs を消す T012 の前に、名前も動きも変えない）

## Context

SYNTHESIS § Integration shape: `fluentim-rule` stays pure (rule logic, `Judge`, `Request`) and loses `engine.rs` (sweet `Converter` + zenz) at the deletion step (T012), so the seam types move out of `engine.rs` now, while both converters still compile against them. Under INTENT C9 the IME's Mitsume judge needs no typed keys (English comes from the ticket's `spellings`, the reading is converted by public `convert`), so `Request` and `JudgeTicket` keep their fields exactly; this task is a pure move and every committed report must reproduce. Read `crates/rule/src/engine.rs:36-166` and `crates/rule/src/lib.rs`.

## Approach

- Move `SpanCandidate`, `FixedSpan`, `Request`, `SegmentView`, `Response` and the `Judge` trait (with its default methods, `judge_spelled` included) from `crates/rule/src/engine.rs` to a new `crates/rule/src/judge.rs`; `crates/rule/src/lib.rs` re-exports them under the same names (`fluentim_rule::{Judge, Request, …}` unchanged for every caller; no caller names `fluentim_rule::engine::<seam type>` — checked at plan time); `engine.rs` and `logic.rs` import them from `crate::judge`. `ScoreCall`, `Engine`, `EngineOptions`, `EngineStats` and the caps stay in `engine.rs`. No field, method, doc meaning or behaviour changes.
- No test, caller or other crate changes; if any caller outside `crates/rule/src` needs an edit, the move is wrong.

## Interface contract

- Seam types live in `crates/rule/src/judge.rs` and are re-exported from `fluentim_rule` with unchanged names: `SpanCandidate`, `FixedSpan`, `Request`, `SegmentView`, `Response`, `Judge`.

## Intent coverage

- None

## Acceptance criteria

1. The seam types are defined in `crates/rule/src/judge.rs` (not in `engine.rs`) and re-exported unchanged from `fluentim_rule`; `Request`'s fields are unchanged.
2. All tests of `fluentim-rule` and `fluentim-input`, `sweet-fcitx5`'s `worker` test and `fluentim-mitsume`'s `judge` test pass with no test edits; `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` prints `compare: identical`.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && test -f crates/rule/src/judge.rs && grep -q 'pub struct Request' crates/rule/src/judge.rs && ! grep -qE 'pub (struct|trait) (SpanCandidate|FixedSpan|Request|SegmentView|Response|Judge)\b' crates/rule/src/engine.rs && export FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true && nix develop -c cargo test --locked -p fluentim-rule && nix develop -c cargo test --locked -p fluentim-input && nix develop -c cargo test --locked -p sweet-fcitx5 --test worker && nix develop -c cargo test --locked -p fluentim-mitsume --test judge && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical'
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after C9/C10): `Request.keys`/`chunks`, `JudgeTicket.keys`/`chunks`, `KeyChunk` and `crates/input/tests/ticket_keys.rs` removed (they existed only for `open_keys`); the task is now the seam move only, deps `[T001, T003]` → `[]`, files shrunk to `crates/rule/src/{judge,engine,lib,logic}.rs`; file renamed from `T004-request-keys-seam.md`.
- 2026-12-16 — build_T004 (coder): moved `SpanCandidate`, `FixedSpan`, `Request`, `SegmentView`, `Response` and `Judge` (default `judge_spelled` included) verbatim to new `crates/rule/src/judge.rs`; `lib.rs` adds `pub mod judge` and re-exports them from `judge` under the same names; `logic.rs` imports from `crate::judge`; `engine.rs` keeps `ScoreCall`, `Engine`, `EngineOptions`, `EngineStats`, caps and imports the seam via `pub use crate::judge::{…}` so the undeclared `rule.rs`/`punct.rs` (`crate::engine::{Response, SegmentView}`) compile unedited. Only doc change: the `Response::length_bound` link now names `fluentim_runtime::Scored::TooLong` by full path. Verify (dispatch_driver verify): pass, exit 0 (not evidence).
- 2026-12-16 — orchestrator: ran `git add -N crates/rule/src/judge.rs` so the Nix flake sees the new file (intent-to-add only).
- 2026-12-16 — orchestrator Verify (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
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
