---
id: T005
title: 今のエンジンの基準値を計ってリポジトリに入れる（x86_64 xsmall の質と遅延、small は未較正、縮めた部分集合の x86_64 と qemu-aarch64）
wave: 3
deps: [T003, T004]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - eval/baseline/x86_64-xsmall.txt
  - eval/baseline/x86_64-small.txt
  - eval/baseline/x86_64-xsmall-reduced.txt
  - eval/baseline/aarch64-xsmall-reduced-qemu.txt
  - docs/evaluation.md
---

# T005 — 今のエンジンの基準値を計ってリポジトリに入れる（x86_64 xsmall の質と遅延、small は未較正、縮めた部分集合の x86_64 と qemu-aarch64）

## Context

CHARTER requires the baseline measured on the current engine (main 2562180 lineage) before the first replacement, committed to the repository; every later replacement is switched only when not worse and with p95 not higher on the same machine and corpus. Program SYNTHESIS § Evaluation harness and baseline recording, § Cross-ISA identity requirement scope and § aarch64 test environment settle the set: x86_64 (this machine, AVX2+FMA) quality and latency for xsmall, small labelled uncalibrated, and an aarch64 quality baseline under Nix qemu-aarch64 on the fixed reduced subset, which is also recorded on x86_64 (E6). Waves 1–2 landed the complete command (`.#eval`, `.#eval-aarch64`, `--compare`). Read INTENT.md (SC3–SC5, E6, E7, N2, N3) fully.

## Approach

- Measure on this machine from a clean tree at the landed wave-2 HEAD, with networking disabled (`unshare -rn`), the built `.#eval`/`.#eval-aarch64` binaries, and the machine otherwise idle during the latency passes. Each baseline file is the command's stdout, unedited:
  - `eval/baseline/x86_64-xsmall.txt` — `--model xsmall --subset full` with the default latency passes;
  - `eval/baseline/x86_64-small.txt` — `--model small --subset full` with latency (its header says `model: zenz-v3.1-small (uncalibrated)`);
  - `eval/baseline/x86_64-xsmall-reduced.txt` — `--model xsmall --subset reduced --latency-passes 0`;
  - `eval/baseline/aarch64-xsmall-reduced-qemu.txt` — `.#eval-aarch64 --model xsmall --subset reduced --latency-passes 0`.
- Before committing, rerun each with `--compare` and keep only files that print `compare: identical` (E7: latency is recorded with its pass count and threads and need not match).
- N3: measure the engine as shipped; change nothing under `crates/`, `nix/`, `flake.nix` or `scripts/`. If a run fails or does not reproduce, stop with `NEEDS-ORCHESTRATOR: <evidence>` instead of changing code.
- `docs/evaluation.md`: add a baseline part listing the four files, the commit and machine they were measured on, the exact commands, that small is uncalibrated, that aarch64 is emulated and quality-only, the AJIMEE overlap caveat, and how to compare (`--compare`).
- N2: the baseline files hold only aggregate numbers from public corpora — no user typing, no input log, no `*.jsonl`, no new `*.tsv`.

## Interface contract

- Evaluation command (CLI): `fluentim-eval [--model xsmall|small] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--latency-passes <n>] [--data <dir>] [--assets <dir>] [--compare <file>]`. Defaults: `xsmall`, `full`, seed `20261211`, threads `8`, latency passes `3`. `--data` defaults to the `eval-data` store path and `--assets` to `.#fluentim`'s `share/fluentim` directory (holding `system.dict` and `zenz-v3.1-{xsmall,small}/`), both baked in by `nix/eval.nix`. `--compare <file>` reruns with the `args:` recorded in that file's header but without the latency pass, compares the comparable parts, prints `compare: identical` and exits 0, otherwise prints the differing lines and exits 1. Usage errors exit 2, runtime errors exit 1, each with one stderr line. Progress goes to stderr only; stdout carries only the report.
- Report format (stdout, UTF-8, LF): each section starts with a line `== <name> ==`, in the order `header`, `data`, `typing`, `conversion`, `distributions`, `latency`; `latency` is last and absent when `--latency-passes 0`. Peak resident memory is printed inside `== latency ==` (the measured section, INTENT C1), never in a section before it. Header lines are `key: value`: `tool: fluentim-eval`, `commit: <git rev>`, `machine: <CPU model name>`, `isa: x86_64|aarch64`, `feature path: avx2+fma|generic`, `emulation: none|qemu-aarch64`, `model: zenz-v3.1-xsmall` or `model: zenz-v3.1-small (uncalibrated)`, `seed: <u64>`, `subset: full|reduced|smoke`, `args: <canonical options reproducing the run, without --data/--assets/--compare>`. No timestamp and no filesystem path appears anywhere in the report. The comparable part is every line after the header section up to `== latency ==` (or the end). Rates print as percentages with 2 decimals (`12.34%`), distribution summaries with 3 decimals, counts as integers.
- Fixed line prefixes: data — `ud-gsd <train|dev|test> sentences: <n>`, `ud-gsd <split> excluded: <n>`, `keystroke lines: <n>, round-trip failures: <n>`, `reading sample: <a>/<n> agree (<pct>%)`; typing — `keystrokes: <n>, judgments: <n>, dropped: <n>`, `wrong-commit rate: <pct>%`, `hold rate: <pct>%`, `keystrokes until flush: mean <x>, p50 <x>, p95 <x>`; latency — `passes: <n>`, `threads: <n>`, `judgment p50: <x.xx> ms`, `judgment p95: <x.xx> ms`.
- `packages.<system>.eval-data` (`nix/eval-data.nix`): fixed-output fetches (commit + sha256) laid out in the store path as ud-gsd/ja_gsd-ud-{train,dev,test}.conllu, ajimee/evaluation_items.json, mozc/oss.tsv, mozc/regression.tsv and ita/ (the ITA ruby transcript files), each source's licence file beside its data.
- `packages.<system>.eval` (`nix/eval.nix`) with `bin/fluentim-eval`, and `apps.<system>.eval`, so `nix run .#eval -- <args>` runs it.
- `packages.x86_64-linux.eval-aarch64` with `bin/fluentim-eval-aarch64`: an aarch64 build of fluentim-eval run under Nix's qemu-aarch64 user emulation, taking the same options with the same data and assets; and `apps.x86_64-linux.eval-aarch64`.
- The header's `emulation:` value comes from the run-time environment variable `FLUENTIM_EVAL_EMULATION` (unset → `none`); `commit:` comes from the flake revision baked in at build time (`self.rev`, else `self.dirtyRev`, else `unknown`).

## Intent coverage

- SC3
- SC4
- SC5

## Acceptance criteria

1. (SC3) The four baseline files exist, each produced by the evaluation command on the unchanged current engine: x86_64 xsmall with a `== latency ==` section, x86_64 small with `model: zenz-v3.1-small (uncalibrated)` and latency, x86_64 xsmall reduced, and aarch64 xsmall reduced with `emulation: qemu-aarch64` and no latency section; `--compare` against each prints `compare: identical`.
2. (E6, E7) The x86_64 and aarch64 reduced files report the same subset (identical `== data ==` sections); each latency section names its passes and threads.
3. (N3) `git diff 2562180 HEAD` shows no change under `crates/engine`, `crates/zenz`, `crates/rule`, `crates/input`, `crates/fcitx5`, `crates/dictc`, `crates/cli` or `nix/package.nix`.
4. (SC4) No tracked `*.jsonl` other than the pipeline's verify ledgers; every tracked `*.tsv` is allow-listed; the pinned evaluation data (`eval-data`, `FLUENTIM_EVAL_DATA`) are referenced only by `crates/eval` and `nix/`/`flake.nix`; no JSON-reading function in `crates/fcitx5`, `crates/input` or `crates/rule`; strict `scripts/check-privacy.sh` passes against this tree, which tracks `.project/`.
5. (SC5) `cargo test --workspace`, `nix build .#fluentim` + `scripts/check-nix-output.sh`, the D-Bus harness (`ALL PASSED`), `scripts/check-privacy.sh` and `scripts/check-provenance.sh` pass.

## Verify

```bash
set -o pipefail; B=eval/baseline; for f in $B/x86_64-xsmall.txt $B/x86_64-small.txt $B/x86_64-xsmall-reduced.txt $B/aarch64-xsmall-reduced-qemu.txt; do test -s "$f" && grep -qx '== typing ==' "$f" || exit 1; done && grep -qx 'model: zenz-v3.1-small (uncalibrated)' $B/x86_64-small.txt && grep -qx '== latency ==' $B/x86_64-xsmall.txt && grep -qx '== latency ==' $B/x86_64-small.txt && grep -qx 'emulation: qemu-aarch64' $B/aarch64-xsmall-reduced-qemu.txt && ! grep -qx '== latency ==' $B/aarch64-xsmall-reduced-qemu.txt && diff <(sed -n '/^== data ==$/,/^== typing ==$/p' $B/x86_64-xsmall-reduced.txt) <(sed -n '/^== data ==$/,/^== typing ==$/p' $B/aarch64-xsmall-reduced-qemu.txt) && grep -q 'eval/baseline/x86_64-xsmall.txt' docs/evaluation.md && git diff --quiet 2562180 HEAD -- crates/engine crates/zenz crates/rule crates/input crates/fcitx5 crates/dictc crates/cli nix/package.nix && test -z "$(git ls-files '*.jsonl' | grep -vE '^\.project/(archive/[0-9]{3}-[a-z0-9-]+/)?build/verify-ledger\.jsonl$')" && test -z "$(git grep -lE 'eval-data|FLUENTIM_EVAL_DATA' -- crates scripts ':!crates/eval')" && ev=$(nix build .#eval --no-link --print-out-paths) && a=$(nix build .#eval-aarch64 --no-link --print-out-paths) && for f in x86_64-xsmall x86_64-small x86_64-xsmall-reduced; do unshare -rn "$ev/bin/fluentim-eval" --compare $B/$f.txt | tee /dev/stderr | grep -qx 'compare: identical' || exit 1; done && unshare -rn "$a/bin/fluentim-eval-aarch64" --compare $B/aarch64-xsmall-reduced-qemu.txt | tee /dev/stderr | grep -qx 'compare: identical' && out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" 2>&1 | tee /dev/stderr | grep -q 'ALL PASSED' && nix develop -c bash scripts/tests/check-privacy-test.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh
```

Heavy: yes

## Log

- 2026-12-11 — created by planner
