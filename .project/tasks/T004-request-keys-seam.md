---
id: T004
title: 判定の継ぎ目の型を crates/rule/src/judge.rs に移し、Request と JudgeTicket に打った鍵と鍵からかなへの対応を足す（今の経路は使わず、報告は変わらない）
wave: 2
deps: [T001, T003]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - crates/rule/src/judge.rs
  - crates/rule/src/engine.rs
  - crates/rule/src/lib.rs
  - crates/rule/src/logic.rs
  - crates/rule/tests/engine_model.rs
  - crates/rule/tests/scorer_seam.rs
  - crates/rule/tests/length_hold.rs
  - crates/rule/tests/english_model.rs
  - crates/input/src/lib.rs
  - crates/input/src/kana.rs
  - crates/input/tests/ticket_keys.rs
  - crates/fcitx5/tests/worker.rs
  - crates/mitsume/tests/judge.rs
  - crates/eval/src/conversion.rs
  - crates/eval/tests/cutoff_marginal.rs
  - crates/eval/tests/cutoff_curves.rs
---

# T004 — 判定の継ぎ目の型を crates/rule/src/judge.rs に移し、Request と JudgeTicket に打った鍵と鍵からかなへの対応を足す（今の経路は使わず、報告は変わらない）

## Context

SYNTHESIS § English spellings on the Mitsume path: the IME's Mitsume judge converts with `Engine::open_keys(context, keys, chunks, k)` plus the LM fusion, so `JudgeTicket`/`Request` gain the typed keys and chunks; a request without keys (AJIMEE, Mozc) converts the reading as today. § Integration shape: `fluentim-rule` stays pure (rule logic, `Judge`, `Request`) and loses `engine.rs` (sweet `Converter` + zenz) at the deletion step (T012), so the seam types move out of `engine.rs` now. This task only plumbs the data; no judge uses the keys yet (T005 does), so every committed report must reproduce. Read INTENT.md (E5) and `crates/rule/src/engine.rs:36-166`, `crates/input/src/lib.rs` (`JudgeTicket`, `judge_ticket`, the composer use), `crates/fcitx5/src/worker.rs`.

## Approach

- Move `SpanCandidate`, `FixedSpan`, `Request`, `SegmentView`, `Response` and the `Judge` trait from `crates/rule/src/engine.rs` to a new `crates/rule/src/judge.rs`; `crates/rule/src/lib.rs` re-exports them under the same names (`fluentim_rule::{Judge, Request, …}` unchanged for every caller); `engine.rs` and `logic.rs` import them from `crate::judge`. `ScoreCall`, `Engine`, `EngineOptions`, `EngineStats` and the caps stay in `engine.rs`. The `Response`/`SegmentView` fields and the `Judge` methods do not change.
- `Request` gains `keys` and `chunks` (Interface contract). Update every struct literal: `crates/input/src/lib.rs` (`JudgeTicket::request`), `crates/eval/src/conversion.rs` (AJIMEE/Mozc: no keys), and the tests `crates/rule/tests/{engine_model,scorer_seam,length_hold,english_model}.rs`, `crates/eval/tests/{cutoff_marginal,cutoff_curves}.rs`, `crates/mitsume/tests/judge.rs` (all: no keys). Literal-only edits in those tests; assertions unchanged. The zenz `Engine` and the M006 `MitsumeJudge` ignore `keys`/`chunks`.
- `JudgeTicket` gains `keys` and `chunks`: the machine keeps, per preedit, the keys typed since the preedit started and the own composer's key→kana chunks (`fluentim_input::kana::key_chunks` or the same composer state, `crates/input/src/kana.rs` may expose what the machine needs), and fills them only when the whole `reading` came from those keys in order with nothing fixed or replaced — the invariant in the Interface contract must hold or both are empty (edit mode, candidate-mode choices, reselected spans, a reading changed by a cut or BackSpace that the chunks no longer describe). Unfinished romaji at the end are part of the reading as the machine shows it; the chunks must describe exactly that reading. `crates/fcitx5/tests/worker.rs` builds `JudgeTicket` literals: add the fields (empty).
- `crates/input/tests/ticket_keys.rs`: typing `kyouhatest` gives keys `kyouhatest` and chunks whose kana concatenate to the ticket's reading; typing then BackSpace keeps the invariant or empties both; edit mode and candidate mode give empty keys and chunks; a sentence with a period/comma keeps the invariant; mixed case (`KeyBoard`) keeps the typed case in `keys`.
- Every existing input, rule, fcitx5 and eval test passes unchanged except the struct-literal edits listed; `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` and `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` stay identical.

## Interface contract

- Seam types live in `crates/rule/src/judge.rs` and are re-exported from `fluentim_rule` with unchanged names: `SpanCandidate`, `FixedSpan`, `Request`, `SegmentView`, `Response`, `Judge`.
- `fluentim_rule::Request<'a>` = the existing fields (`left_context`, `reading`, `fixed`, `right_context`, `detect`, `cut`) plus `pub keys: &'a str` and `pub chunks: &'a [fluentim_rule::KeyChunk]`. Both empty: no typed keys (convert the reading). Non-empty: `chunks` cover the chars of `keys` contiguously from 0 (`fluentim_rule::KeyChunk` as T001 defines it: `start..end` char indices, `end > start`, non-empty `kana`) and the concatenation of the chunks' `kana` equals `reading`.
- `fluentim_input::JudgeTicket` gains `pub keys: String` and `pub chunks: Vec<fluentim_rule::KeyChunk>` with the same invariant; `JudgeTicket::request()` passes them.
- `fluentim_rule::KeyChunk` (`crates/rule/src/keys.rs`): `#[derive(Clone, Debug, PartialEq, Eq)] pub struct KeyChunk { pub start: usize, pub end: usize, pub kana: String }` — `start..end` are char indices of the typed keys; a chunk list covers the keys contiguously from 0 to the key count, each `end > start` and `kana` non-empty; the concatenation of `kana` is the reading (hiragana, a letter the composer left over is its own chunk with itself as `kana`).
- `fluentim_input::kana::key_chunks(keys: &str) -> Vec<fluentim_rule::KeyChunk>` — the own composer's chunks for `keys` composed and flushed; concatenated `kana` equals `fluentim_input::kana::to_hiragana(keys)`.

## Intent coverage

- None

## Acceptance criteria

1. The seam types are in `crates/rule/src/judge.rs`, re-exported unchanged; `Request` and `JudgeTicket` carry `keys`/`chunks` with the contracted invariant, tested by `crates/input/tests/ticket_keys.rs` (normal typing filled; edit mode and candidate mode empty).
2. All tests of `fluentim-rule`, `fluentim-input`, `sweet-fcitx5`'s `worker`, `fluentim-mitsume`'s `judge` and the eval's cutoff tests pass with only struct-literal edits.
3. `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` and `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` print `compare: identical`.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && test -f crates/rule/src/judge.rs && test -f crates/input/tests/ticket_keys.rs && export FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true && nix develop -c cargo test --locked -p fluentim-rule && nix develop -c cargo test --locked -p fluentim-input && nix develop -c cargo test --locked -p sweet-fcitx5 --test worker && nix develop -c cargo test --locked -p fluentim-mitsume --test judge && nix develop -c cargo test --locked -p fluentim-eval --test cutoff_marginal --test cutoff_curves && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt | grep -qx 'compare: identical'
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
