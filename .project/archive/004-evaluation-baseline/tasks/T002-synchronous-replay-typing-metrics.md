---
id: T002
title: InputMachine と今のエンジンを打鍵ごとに同期で判定して再生し、誤確定率・保留率・確定までの打鍵数を決まった形で出す
wave: 1
deps: [T001]
status: done
agent: build_T002
base: e5d0e064f9e3655ebb7c7eed0819e0326fea18ec
worktree: null
task_branch: null
files:
  - Cargo.lock
  - crates/eval/Cargo.toml
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/report.rs
  - crates/eval/src/replay.rs
  - crates/eval/src/typing.rs
  - crates/eval/tests/replay.rs
  - crates/eval/tests/support/mod.rs
---

# T002 — InputMachine と今のエンジンを打鍵ごとに同期で判定して再生し、誤確定率・保留率・確定までの打鍵数を決まった形で出す

## Context

Wave-1 burn-down of the second risk (program SYNTHESIS § Evaluation harness and baseline recording): replay typed lines through `fluentim_input::InputMachine` and the current `fluentim_rule::Engine` exactly as the IME does, but judging synchronously at every keystroke (no worker, no dropped results), so the numbers do not depend on machine speed. The IME's request shape is `JudgeTicket::request()` — `detect: false`, `cut: Some(reading.len())` (`crates/input/src/lib.rs:309-320`) — and the worker asks `judge.judge_spelled(&ticket.request(), &ticket.spellings)` (`crates/fcitx5/src/worker.rs:205`). The IME loads `Engine::load(dict, model, EngineOptions::default())` (`crates/fcitx5/src/lib.rs:146-151`) with the measured defaults of `sweet_fcitx5::Settings::default()` (threshold 3.0, strong 1.39, hold 3, right_context 3, all conditions on, punct/comma attach, stable_k 1; `crates/fcitx5/src/config.rs:153-174`). T001 landed the crate, the typed lines (`TypedLine`), the CLI and the report's header and data sections. Read INTENT.md (E3, N3) before starting.

## Approach

- Engine untouched (N3): no change under `crates/engine`, `crates/zenz`, `crates/rule`, `crates/input`, `crates/fcitx5`, `crates/cli`, `nix/`. Depend on `fluentim-input`, `fluentim-rule` and `sweet-fcitx5` (path deps) and take the configuration from `sweet_fcitx5::Settings::default()` and the model directory from `sweet_fcitx5::ZenzModel::dir_name()` rather than restating values. No new external crate.
- Driver (`replay.rs`), E3: one `InputMachine::with_config(settings.input)` per line, one `Engine` per run (the IME keeps one engine for the session); for each key of `TypedLine.keys` call `handle(Key::Char(c))`, then loop while `judge_ticket()` returns a ticket: judge with `judge_spelled(&ticket.request(), &ticket.spellings)` and `apply_judgment`; then `take_commit()`. After the last key press `Key::Enter` and take the rest. Everything runs on the calling thread (sweet-zenz's own pool may parallelise inside one score; that does not reorder results). Count keystrokes, judgments and judgments whose `apply_judgment` returned false (`dropped`, expected 0). Make the driver take `&mut dyn fluentim_rule::Judge` so tests can pass a mock.
- Metric definitions (`typing.rs`; T003 documents them as written here): an implicit flush is a non-empty `take_commit()` before the final Enter. Wrong-commit rate = implicit flushes after which the committed text is no longer a prefix of the line's gold text, counting at most the first such flush per line, ÷ implicit flushes; also print the share of lines with a wrong commit. Hold rate = gold characters not implicitly flushed (committed only by the final Enter) ÷ gold characters, over lines without a wrong commit. Keystrokes until flush = per `TokenSpan` implicitly flushed while the committed text is still a gold prefix, the keystrokes typed after the token's last key until the keystroke whose flush first covers the token's last gold character; print mean, p50, p95 with 3 decimals. Use integer counts and one fixed-format printer so two runs print the same bytes.
- Report: add `== typing ==` after `== data ==` naming its corpus (UD GSD test, or ITA for smoke) and the line count, with the contract's fixed lines. Progress (line counter) to stderr only.
- Determinism risk: if two runs of the real command differ and the cause is inside the engine (e.g. `HashMap` iteration in sweet-engine/rule), do not change the engine — stop with `NEEDS-ORCHESTRATOR: <evidence>` in the Log.
- Record in the Log the wall time of a `--subset reduced` run; T004 and T005 size their runs from it.
- Tests (`crates/eval/tests/replay.rs`, mock judge in `crates/eval/tests/support/mod.rs`, written for this crate): a judgment happens after every keystroke that yields a ticket and none is dropped; a flush that diverges from gold counts once; hold rate and keystrokes until flush on a hand-computed example; the `TypedLine`→keys path round-trips.

## Interface contract

- Evaluation command (CLI): `fluentim-eval [--model xsmall|small] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--latency-passes <n>] [--data <dir>] [--assets <dir>] [--compare <file>]`. Defaults: `xsmall`, `full`, seed `20261211`, threads `8`, latency passes `3`. `--data` defaults to the `eval-data` store path and `--assets` to `.#fluentim`'s `share/fluentim` directory (holding `system.dict` and `zenz-v3.1-{xsmall,small}/`), both baked in by `nix/eval.nix`. `--compare <file>` reruns with the `args:` recorded in that file's header but without the latency pass, compares the comparable parts, prints `compare: identical` and exits 0, otherwise prints the differing lines and exits 1. Usage errors exit 2, runtime errors exit 1, each with one stderr line. Progress goes to stderr only; stdout carries only the report.
- Report format (stdout, UTF-8, LF): each section starts with a line `== <name> ==`, in the order `header`, `data`, `typing`, `conversion`, `distributions`, `memory`, `latency`; `latency` is last and absent when `--latency-passes 0`. Header lines are `key: value`: `tool: fluentim-eval`, `commit: <git rev>`, `machine: <CPU model name>`, `isa: x86_64|aarch64`, `feature path: avx2+fma|generic`, `emulation: none|qemu-aarch64`, `model: zenz-v3.1-xsmall` or `model: zenz-v3.1-small (uncalibrated)`, `seed: <u64>`, `subset: full|reduced|smoke`, `args: <canonical options reproducing the run, without --data/--assets/--compare>`. No timestamp and no filesystem path appears anywhere in the report. The comparable part is every line after the header section up to `== latency ==` (or the end). Rates print as percentages with 2 decimals (`12.34%`), distribution summaries with 3 decimals, counts as integers.
- Fixed line prefixes: data — `ud-gsd <train|dev|test> sentences: <n>`, `ud-gsd <split> excluded: <n>`, `keystroke lines: <n>, round-trip failures: <n>`, `reading sample: <a>/<n> agree (<pct>%)`; typing — `keystrokes: <n>, judgments: <n>, dropped: <n>`, `wrong-commit rate: <pct>%`, `hold rate: <pct>%`, `keystrokes until flush: mean <x>, p50 <x>, p95 <x>`; latency — `passes: <n>`, `threads: <n>`, `judgment p50: <x.xx> ms`, `judgment p95: <x.xx> ms`.
- `fluentim_eval::corpus::TypedLine { pub id: String, pub gold: String, pub reading: String, pub keys: String, pub tokens: Vec<TokenSpan> }` and `fluentim_eval::corpus::TokenSpan { pub gold_end: usize, pub key_end: usize }` (byte ends in `gold` and `keys`, ascending, the last equal to the full lengths). `keys` is printable ASCII and round-trips to `reading` through `sweet_engine::romaji::Composer`.
- `fluentim_eval::corpus::typing_lines(data: &Path, subset: Subset, seed: u64) -> anyhow::Result<Vec<TypedLine>>`: `Full` = every non-excluded UD GSD test sentence, `Reduced` = `subset::pick` of them, `Smoke` = the first 10 ITA recitation sentences; corpus order.

## Intent coverage

- None

## Acceptance criteria

1. (E3) `unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0` prints `== typing ==` with `keystrokes: <n>, judgments: <n>, dropped: 0`, `wrong-commit rate: <pct>%`, `hold rate: <pct>%` and `keystrokes until flush: mean <x>, p50 <x>, p95 <x>`, judged synchronously on the calling thread with `JudgeTicket::request()` and `judge_spelled`.
2. (E1, E3) Two such runs print byte-identical output.
3. `crates/eval/tests/replay.rs` pins the driver and the three metric definitions on a mock judge.
4. (N3) No file outside this task's `files` changes; the configuration comes from `sweet_fcitx5::Settings::default()`.

## Verify

```bash
set -o pipefail; test -f crates/eval/tests/replay.rs && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 > "$t/1.txt" && unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 > "$t/2.txt" && cat "$t/1.txt" && cmp "$t/1.txt" "$t/2.txt" && grep -qx '== typing ==' "$t/1.txt" && grep -Eq '^keystrokes: [1-9][0-9]*, judgments: [1-9][0-9]*, dropped: 0$' "$t/1.txt" && grep -Eq '^wrong-commit rate: [0-9]+\.[0-9]{2}%$' "$t/1.txt" && grep -Eq '^hold rate: [0-9]+\.[0-9]{2}%$' "$t/1.txt" && grep -Eq '^keystrokes until flush: mean [0-9]+\.[0-9]{3}, p50 [0-9]+\.[0-9]{3}, p95 [0-9]+\.[0-9]{3}$' "$t/1.txt"
```

Heavy: yes

## Log

- 2026-12-11 — created by planner
- 2026-12-11 — build_T002 (coder): implemented `crates/eval/src/replay.rs` (`replay_keys(&mut dyn Judge, InputConfig, keys)`: one `InputMachine::with_config` per line, after each `Key::Char` judges every pending ticket on the calling thread with `judge_spelled(&ticket.request(), &ticket.spellings)` + `apply_judgment`, then `take_commit()`; final `Key::Enter`; counts keystrokes (typed keys + Enter), judgments, dropped (a false `apply_judgment` stops the loop); `load_engine` = `Engine::load(assets/system.dict, assets/<ZenzModel::dir_name()>, EngineOptions::default())`), `crates/eval/src/typing.rs` (metric definitions as in Approach; commit and gold compared after the same `fold` on both sides = `keys::widen` + `keys::typed_symbol`, so UD GSD ASCII `, ! ?` equal the composer's 、！？; integer totals; `fixed3` and nearest-rank p50/p95; extra lines `corpus: …, lines: n`, `implicit flushes`, `lines with a wrong commit: a/n (pct%)`, `tokens flushed on a gold prefix: a/n`), `== typing ==` wired after `== data ==` in `lib.rs::run` with `sweet_fcitx5::Settings::default().input` and one engine per run; `cli.rs` `Model::dir()` now delegates to `sweet_fcitx5::ZenzModel::dir_name()`; Cargo deps fluentim-input, fluentim-rule, sweet-fcitx5 (path, no new external crate; Cargo.lock +3 lines); tests `crates/eval/tests/replay.rs` (8 tests) with mock `crates/eval/tests/support/mod.rs`. No engine/input/rule/fcitx5/nix change.
- 2026-12-11 — build_T002: Verify (dispatch_driver verify) pass, exit 0: cargo test ok (replay 8/8), two `--subset reduced --latency-passes 0` runs byte-identical (cmp ok; no engine nondeterminism seen). Reduced typing result: lines 60, keystrokes 3902, judgments 2240, dropped 0, wrong-commit rate 6.90%, hold rate 74.03%, keystrokes until flush mean 32.457 p50 31.000 p95 50.000.
- 2026-12-11 — build_T002: wall time of one `unshare -rn fluentim-eval --subset reduced --latency-passes 0` run (release nix build, xsmall, AMD Ryzen 7 9800X3D, 16 threads): 34.9 s (data section + 60 typed lines).
- 2026-12-11 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: typing line 41/60
  fluentim-eval: typing line 42/60
  fluentim-eval: typing line 43/60
  fluentim-eval: typing line 44/60
  fluentim-eval: typing line 45/60
  fluentim-eval: typing line 46/60
  fluentim-eval: typing line 47/60
  fluentim-eval: typing line 48/60
  fluentim-eval: typing line 49/60
  fluentim-eval: typing line 50/60
  fluentim-eval: typing line 51/60
  fluentim-eval: typing line 52/60
  fluentim-eval: typing line 53/60
  fluentim-eval: typing line 54/60
  fluentim-eval: typing line 55/60
  fluentim-eval: typing line 56/60
  fluentim-eval: typing line 57/60
  fluentim-eval: typing line 58/60
  fluentim-eval: typing line 59/60
  fluentim-eval: typing line 60/60
  ```
