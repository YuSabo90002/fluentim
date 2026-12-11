---
id: T004
title: 評価コマンドを Nix の qemu-aarch64 で動かす出力を足し、縮めた固定の部分集合を計って決める
wave: 2
deps: [T001, T002]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - nix/eval.nix
  - flake.nix
  - crates/eval/src/subset.rs
  - crates/eval/tests/subset.rs
---

# T004 — 評価コマンドを Nix の qemu-aarch64 で動かす出力を足し、縮めた固定の部分集合を計って決める

## Context

User ruling "Nix の qemu で確かめる（推奨）" (program SYNTHESIS § aarch64 test environment, § Cross-ISA identity requirement scope): the aarch64 quality baseline is measured under qemu-aarch64 user emulation from Nix, with no extra hardware; aarch64 latency is out of scope. Today's sweet-zenz takes the generic scalar matmul on aarch64 (`crates/zenz/src/kernels.rs:154-165`), so aarch64 scores may differ from x86_64; the baseline is per ISA and only repeat-identical on one machine. E6: the aarch64 baseline may use a reduced corpus subset if the full replay is too slow; the subset is fixed (named, seeded) and the same subset is also reported on x86_64. T001 created `subset.rs` with initial `Reduced` sizes (60 UD GSD test sentences, 50 AJIMEE items, 100 Mozc rows) and `nix/eval.nix`; T002 landed the typing replay. Read INTENT.md (SC3, E6, N3) fully.

## Approach

- Add `packages.x86_64-linux.eval-aarch64` and `apps.x86_64-linux.eval-aarch64` per the contract: build fluentim-eval for aarch64-linux (e.g. `pkgs.pkgsCross.aarch64-multiplatform`'s Rust platform over the same workspace and `Cargo.lock`) and wrap it so `bin/fluentim-eval-aarch64` runs it under Nix's `qemu-aarch64` (e.g. from `pkgs.qemu`) with `FLUENTIM_EVAL_EMULATION=qemu-aarch64`, the same `eval-data`, the same `.#fluentim` assets and the same sample; no host binfmt setup required. Before reusing the x86_64-built `system.dict` and the fetched zenz files, confirm from the dictionary reader that the file format is byte-order fixed (record the evidence in the Log); if it is not, build the dictionary for aarch64 instead.
- Do not change `.#fluentim`, `.#default`, the overlay, the devShell or `nix/package.nix`; keep `.#eval` working as T001 left it.
- Time the emulated replay on `--subset reduced --latency-passes 0` with T003-independent sections (data, typing) and, if needed, change only the `Reduced` size constants in `subset.rs` so the whole emulated reduced run (typing plus the AJIMEE and Mozc picks T003 adds) is expected to finish in about an hour on this machine; keep the pick seeded and named `reduced`. Record the measured wall times and the chosen sizes in the Log.
- `crates/eval/tests/subset.rs`: `pick` is deterministic for a seed, ascending, within bounds, of the documented `Reduced` size per corpus, and `Full`/`Smoke` behave as the contract says.
- Engine untouched (N3); no file outside this task's `files`.

## Interface contract

- Evaluation command (CLI): `fluentim-eval [--model xsmall|small] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--latency-passes <n>] [--data <dir>] [--assets <dir>] [--compare <file>]`. Defaults: `xsmall`, `full`, seed `20261211`, threads `8`, latency passes `3`. `--data` defaults to the `eval-data` store path and `--assets` to `.#fluentim`'s `share/fluentim` directory (holding `system.dict` and `zenz-v3.1-{xsmall,small}/`), both baked in by `nix/eval.nix`. `--compare <file>` reruns with the `args:` recorded in that file's header but without the latency pass, compares the comparable parts, prints `compare: identical` and exits 0, otherwise prints the differing lines and exits 1. Usage errors exit 2, runtime errors exit 1, each with one stderr line. Progress goes to stderr only; stdout carries only the report.
- Report format (stdout, UTF-8, LF): each section starts with a line `== <name> ==`, in the order `header`, `data`, `typing`, `conversion`, `distributions`, `latency`; `latency` is last and absent when `--latency-passes 0`. Peak resident memory is printed inside `== latency ==` (the measured section, INTENT C1), never in a section before it. Header lines are `key: value`: `tool: fluentim-eval`, `commit: <git rev>`, `machine: <CPU model name>`, `isa: x86_64|aarch64`, `feature path: avx2+fma|generic`, `emulation: none|qemu-aarch64`, `model: zenz-v3.1-xsmall` or `model: zenz-v3.1-small (uncalibrated)`, `seed: <u64>`, `subset: full|reduced|smoke`, `args: <canonical options reproducing the run, without --data/--assets/--compare>`. No timestamp and no filesystem path appears anywhere in the report. The comparable part is every line after the header section up to `== latency ==` (or the end). Rates print as percentages with 2 decimals (`12.34%`), distribution summaries with 3 decimals, counts as integers.
- Fixed line prefixes: data — `ud-gsd <train|dev|test> sentences: <n>`, `ud-gsd <split> excluded: <n>`, `keystroke lines: <n>, round-trip failures: <n>`, `reading sample: <a>/<n> agree (<pct>%)`; typing — `keystrokes: <n>, judgments: <n>, dropped: <n>`, `wrong-commit rate: <pct>%`, `hold rate: <pct>%`, `keystrokes until flush: mean <x>, p50 <x>, p95 <x>`; latency — `passes: <n>`, `threads: <n>`, `judgment p50: <x.xx> ms`, `judgment p95: <x.xx> ms`.
- `fluentim_eval::subset::Subset { Full, Reduced, Smoke }`, `fluentim_eval::subset::Corpus { UdGsdTest, Ajimee, Mozc }` and `fluentim_eval::subset::pick(subset: Subset, seed: u64, corpus: Corpus, len: usize) -> Vec<usize>`: ascending indices into a corpus of `len` items; `Full` = all, `Smoke` = the first few in corpus order, `Reduced` = a seeded pick whose size per corpus is a `pub const` in `crates/eval/src/subset.rs`.
- `fluentim_eval::corpus::ajimee::load(data: &Path) -> anyhow::Result<Vec<AjimeeItem>>`, `AjimeeItem { pub index: String, pub context: String, pub reading: String, pub expected: Vec<String> }` (`reading` already normalised to hiragana).
- `fluentim_eval::corpus::mozc::load(data: &Path) -> anyhow::Result<Vec<MozcRow>>`, `MozcRow { pub file: String, pub label: String, pub key: String, pub value: String, pub command: String }` (`file` is `oss` or `regression`; `oss` rows first, each file in line order).
- `packages.<system>.eval-data` (`nix/eval-data.nix`): fixed-output fetches (commit + sha256) laid out in the store path as ud-gsd/ja_gsd-ud-{train,dev,test}.conllu, ajimee/evaluation_items.json, mozc/oss.tsv, mozc/regression.tsv and ita/ (the ITA ruby transcript files), each source's licence file beside its data.
- `packages.<system>.eval` (`nix/eval.nix`) with `bin/fluentim-eval`, and `apps.<system>.eval`, so `nix run .#eval -- <args>` runs it.
- `packages.x86_64-linux.eval-aarch64` with `bin/fluentim-eval-aarch64`: an aarch64 build of fluentim-eval run under Nix's qemu-aarch64 user emulation, taking the same options with the same data and assets; and `apps.x86_64-linux.eval-aarch64`.
- The header's `emulation:` value comes from the run-time environment variable `FLUENTIM_EVAL_EMULATION` (unset → `none`); `commit:` comes from the flake revision baked in at build time (`self.rev`, else `self.dirtyRev`, else `unknown`).

## Intent coverage

- None

## Acceptance criteria

1. (E6) `unshare -rn "$(nix build .#eval-aarch64 --no-link --print-out-paths)/bin/fluentim-eval-aarch64" --subset reduced --latency-passes 0` completes and prints `isa: aarch64`, `emulation: qemu-aarch64`, `feature path: generic`, `subset: reduced` and a `== typing ==` section.
2. (E6) The same `--subset reduced` run of `.#eval` on x86_64 prints a `== data ==` section byte-identical to the emulated run's, so both ISAs report the same fixed subset.
3. `crates/eval/tests/subset.rs` pins `pick` and the `Reduced` sizes; the Log records the emulated wall time and the sizes chosen.
4. (N3) `.#fluentim` and `nix/package.nix` are unchanged.

## Verify

```bash
set -o pipefail; test -f crates/eval/tests/subset.rs && grep -q 'eval-aarch64' flake.nix && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test subset && a=$(nix build .#eval-aarch64 --no-link --print-out-paths) && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$a/bin/fluentim-eval-aarch64" --subset reduced --latency-passes 0 > "$t/arm.txt" && cat "$t/arm.txt" && grep -qx 'isa: aarch64' "$t/arm.txt" && grep -qx 'emulation: qemu-aarch64' "$t/arm.txt" && grep -qx 'feature path: generic' "$t/arm.txt" && grep -qx 'subset: reduced' "$t/arm.txt" && grep -qx '== typing ==' "$t/arm.txt" && unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 > "$t/x86.txt" && grep -qx 'isa: x86_64' "$t/x86.txt" && diff <(sed -n '/^== data ==$/,/^== typing ==$/p' "$t/arm.txt") <(sed -n '/^== data ==$/,/^== typing ==$/p' "$t/x86.txt")
```

Heavy: yes

## Log

- 2026-12-11 — created by planner
