---
id: T003
title: 評価コマンドの報告を仕上げる — AJIMEE・Mozc の変換精度、スコアの分布、常駐メモリ、スレッドを固定した遅延、--compare、コマンドとデータのライセンスの文書
wave: 2
deps: [T002]
status: pending
agent: null
base: null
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
  - crates/eval/src/conversion.rs
  - crates/eval/src/stats.rs
  - crates/eval/src/memory.rs
  - crates/eval/src/latency.rs
  - crates/eval/src/compare.rs
  - crates/eval/tests/support/mod.rs
  - crates/eval/tests/report_determinism.rs
  - crates/eval/tests/conversion.rs
  - docs/evaluation.md
  - README.md
  - scripts/check-privacy.sh
---

# T003 — 評価コマンドの報告を仕上げる — AJIMEE・Mozc の変換精度、スコアの分布、常駐メモリ、スレッドを固定した遅延、--compare、コマンドとデータのライセンスの文書

## Context

T001/T002 landed the evaluation command with the header, data and typing sections. SC1 needs the rest: AJIMEE accuracy (exact match and MinCER, rewritten as own code), Mozc regression accuracy, per-segment margin and homophone-gap distributions (`SegmentView.margin`, `SegmentView.homophone_gap`, `crates/rule/src/engine.rs:57-69`), resident memory, and judgment latency p50/p95 in a separate pinned-thread pass (program SYNTHESIS § Evaluation harness and baseline recording; evidence-pitfalls § Replay metrics depend on machine speed, § Memory grows without bound in the judge memos). AJIMEE and zenz training share Wikipedia, so AJIMEE is reported relatively, with the overlap caveat next to the absolute number (SYNTHESIS § Evaluation leakage). sweet-zenz sizes its pool from `available_parallelism()` capped at 8 (`crates/zenz/src/kernels.rs:7-19`), which follows the process CPU affinity. Read INTENT.md (SC1, E1–E3, E7, N1, N4) fully.

## Approach

- Engine untouched (N3); no file outside this task's `files`; no change to `crates/eval/src/subset.rs`, `nix/` or `flake.nix` (T004 edits those in parallel). Extra crates only if already in `Cargo.lock` (`regex` for Mozc `Conversion Match`, `libc` for affinity).
- Conversion (`conversion.rs`): AJIMEE and Mozc items are judged directly with the IME's request shape — `left_context` = the last 200 characters of `context_text` (as `InputMachine` keeps it; empty for Mozc), the whole reading, `fixed: []`, `right_context` from the settings, `detect: false`, `cut: Some(reading.len())` — through `judge_spelled` with no spellings; the output is the concatenated segment surfaces. Items whose reading the T001 generator cannot type are excluded and counted. AJIMEE: exact match against any `expected`, and MinCER = min over `expected` of character edit distance ÷ expected length, as mean percentages, with a one-line overlap caveat. Mozc: `Conversion Expected` (equal), `Conversion Match` (regex matches), `Conversion Not Match` (regex does not match); other commands excluded and counted; accuracy per file and per command. Use `subset::pick` for `Reduced`/`Smoke`.
- Distributions (`stats.rs`): over every `SegmentView` of every typing judgment, margin and homophone gap as count, min, p10, p50, p90, max with 3 decimals; non-finite values counted on their own line. Fixed iteration order and fixed decimals everywhere (E1).
- Memory (`memory.rs`): peak resident memory (`VmHWM` in `/proc/self/status`) after the quality passes, before the latency pass, as whole MiB. It is in the comparable part, so two runs must print the same value; if it varies between runs, stop with `NEEDS-ORCHESTRATOR: <both values>` rather than moving it into the latency section.
- Latency (`latency.rs`, `main.rs`), E3/E7: at start, before any engine loads, restrict the process CPU affinity to the first `--threads` allowed CPUs (`sched_setaffinity`), so sweet-zenz's pool has exactly that many threads. After the quality sections, run `--latency-passes` passes over the same typing lines, each with a freshly loaded `Engine`, timing every `judge_spelled` call with `Instant`. Print `passes`, `threads`, the CPU list, the judgment count, `judgment p50`/`p95` over all passes and p95 per pass, in ms with 2 decimals. Only this section may differ between runs.
- `--compare <file>` (`compare.rs`): per the contract; ignores the header and anything from `== latency ==` on, in both files.
- Docs (`docs/evaluation.md`, Japanese like the other docs; link it from `README.md` and keep every word `scripts/check-provenance.sh` requires in README): the command (`nix run .#eval`, the offline form with `unshare -rn`, `nix run .#eval-aarch64` per the contract), every option, every section and metric definition as T002/T003 implement them, the subsets, how to compare against a baseline, and the data sources.
- N4 (judgment prohibition) — Must not: "drop or misstate the licences and attribution of the evaluation data". Detail: "The reviewer checks the docs name UD Japanese GSD (CC BY-SA 4.0), AJIMEE-Bench (CC BY-SA 3.0), Mozc regression TSVs (BSD-3) and the ITA corpus (Unlicense) with their sources, and that any vendored file carries its notice". Name each source with its repository URL and pinned commit, and point at the vendored `eval/ud-gsd-reading-sample.tsv` and its notice.
- Tests: `crates/eval/tests/report_determinism.rs` (E1, held-out) builds the full report twice from a mock judge (`crates/eval/tests/support/mod.rs`) on a small fixed subset and compares the bytes, and checks rates have 2 decimals and summaries 3; `crates/eval/tests/conversion.rs` pins exact match, MinCER, the three Mozc commands and the left-context cut on hand-computed cases.

## Interface contract

- Evaluation command (CLI): `fluentim-eval [--model xsmall|small] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--latency-passes <n>] [--data <dir>] [--assets <dir>] [--compare <file>]`. Defaults: `xsmall`, `full`, seed `20261211`, threads `8`, latency passes `3`. `--data` defaults to the `eval-data` store path and `--assets` to `.#fluentim`'s `share/fluentim` directory (holding `system.dict` and `zenz-v3.1-{xsmall,small}/`), both baked in by `nix/eval.nix`. `--compare <file>` reruns with the `args:` recorded in that file's header but without the latency pass, compares the comparable parts, prints `compare: identical` and exits 0, otherwise prints the differing lines and exits 1. Usage errors exit 2, runtime errors exit 1, each with one stderr line. Progress goes to stderr only; stdout carries only the report.
- Report format (stdout, UTF-8, LF): each section starts with a line `== <name> ==`, in the order `header`, `data`, `typing`, `conversion`, `distributions`, `memory`, `latency`; `latency` is last and absent when `--latency-passes 0`. Header lines are `key: value`: `tool: fluentim-eval`, `commit: <git rev>`, `machine: <CPU model name>`, `isa: x86_64|aarch64`, `feature path: avx2+fma|generic`, `emulation: none|qemu-aarch64`, `model: zenz-v3.1-xsmall` or `model: zenz-v3.1-small (uncalibrated)`, `seed: <u64>`, `subset: full|reduced|smoke`, `args: <canonical options reproducing the run, without --data/--assets/--compare>`. No timestamp and no filesystem path appears anywhere in the report. The comparable part is every line after the header section up to `== latency ==` (or the end). Rates print as percentages with 2 decimals (`12.34%`), distribution summaries with 3 decimals, counts as integers.
- Fixed line prefixes: data — `ud-gsd <train|dev|test> sentences: <n>`, `ud-gsd <split> excluded: <n>`, `keystroke lines: <n>, round-trip failures: <n>`, `reading sample: <a>/<n> agree (<pct>%)`; typing — `keystrokes: <n>, judgments: <n>, dropped: <n>`, `wrong-commit rate: <pct>%`, `hold rate: <pct>%`, `keystrokes until flush: mean <x>, p50 <x>, p95 <x>`; latency — `passes: <n>`, `threads: <n>`, `judgment p50: <x.xx> ms`, `judgment p95: <x.xx> ms`.
- `fluentim_eval::subset::Subset { Full, Reduced, Smoke }`, `fluentim_eval::subset::Corpus { UdGsdTest, Ajimee, Mozc }` and `fluentim_eval::subset::pick(subset: Subset, seed: u64, corpus: Corpus, len: usize) -> Vec<usize>`: ascending indices into a corpus of `len` items; `Full` = all, `Smoke` = the first few in corpus order, `Reduced` = a seeded pick whose size per corpus is a `pub const` in `crates/eval/src/subset.rs`.
- `fluentim_eval::corpus::ajimee::load(data: &Path) -> anyhow::Result<Vec<AjimeeItem>>`, `AjimeeItem { pub index: String, pub context: String, pub reading: String, pub expected: Vec<String> }` (`reading` already normalised to hiragana).
- `fluentim_eval::corpus::mozc::load(data: &Path) -> anyhow::Result<Vec<MozcRow>>`, `MozcRow { pub file: String, pub label: String, pub key: String, pub value: String, pub command: String }` (`file` is `oss` or `regression`; `oss` rows first, each file in line order).
- `packages.<system>.eval-data` (`nix/eval-data.nix`): fixed-output fetches (commit + sha256) laid out in the store path as ud-gsd/ja_gsd-ud-{train,dev,test}.conllu, ajimee/evaluation_items.json, mozc/oss.tsv, mozc/regression.tsv and ita/ (the ITA ruby transcript files), each source's licence file beside its data.
- `packages.<system>.eval` (`nix/eval.nix`) with `bin/fluentim-eval`, and `apps.<system>.eval`, so `nix run .#eval -- <args>` runs it.
- `packages.x86_64-linux.eval-aarch64` with `bin/fluentim-eval-aarch64`: an aarch64 build of fluentim-eval run under Nix's qemu-aarch64 user emulation, taking the same options with the same data and assets; and `apps.x86_64-linux.eval-aarch64`.
- The header's `emulation:` value comes from the run-time environment variable `FLUENTIM_EVAL_EMULATION` (unset → `none`); `commit:` comes from the flake revision baked in at build time (`self.rev`, else `self.dirtyRev`, else `unknown`).

## Intent coverage

- SC1

## Acceptance criteria

1. (SC1) Run offline (`unshare -rn`), the command prints a header naming machine, ISA, CPU feature path, model and commit, and a body with wrong-commit rate, hold rate, keystrokes until flush, AJIMEE accuracy (exact match, MinCER), Mozc regression accuracy, margin and homophone-gap summaries and resident memory, with latency p50/p95 only in the final `== latency ==` section; a second run prints byte-identical output up to `== latency ==`.
2. (E1, held-out) `crates/eval/tests/report_determinism.rs` pins the ruling "Every non-latency number is printed with a fixed number of decimal places (rates as percentages with 2 decimals, distribution summaries with 3) and computed in a fixed iteration order, so two runs are byte-identical": it runs the report twice on a small fixed subset and compares the bytes.
3. (E3, E7) The latency pass runs after the quality sections with a fixed thread count set by CPU affinity and fresh engines; its section names passes, threads and CPUs.
4. `--compare <report>` on a report from the same build prints `compare: identical` and exits 0; a changed comparable line makes it exit 1.
5. (N4) `docs/evaluation.md` names UD Japanese GSD (CC BY-SA 4.0), AJIMEE-Bench (CC BY-SA 3.0), the Mozc regression TSVs (BSD-3) and the ITA corpus (Unlicense) with their sources and commits, and the vendored sample and its notice; README links it and `scripts/check-provenance.sh` passes.

## Verify

```bash
set -o pipefail; test -f crates/eval/tests/report_determinism.rs && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 2 > "$t/1.txt" && unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 2 > "$t/2.txt" && cat "$t/1.txt" && for s in header data typing conversion distributions memory latency; do grep -qx "== $s ==" "$t/1.txt" || exit 1; done && test "$(tail -n +2 "$t/1.txt" | grep -n '^== ' | tail -1 | cut -d: -f2)" = '== latency ==' && for k in machine isa 'feature path' model commit; do grep -Eq "^$k: .+" "$t/1.txt" || exit 1; done && grep -Eq '^judgment p95: [0-9]+\.[0-9]{2} ms$' "$t/1.txt" && cmp <(sed '/^== latency ==$/,$d' "$t/1.txt") <(sed '/^== latency ==$/,$d' "$t/2.txt") && unshare -rn "$ev/bin/fluentim-eval" --compare "$t/1.txt" | grep -qx 'compare: identical' && for w in 'CC BY-SA 4.0' 'CC BY-SA 3.0' 'BSD-3' 'Unlicense' 'eval/ud-gsd-reading-sample.tsv'; do grep -qF "$w" docs/evaluation.md || exit 1; done && grep -q 'docs/evaluation.md' README.md && bash scripts/check-provenance.sh && nix develop -c bash scripts/tests/check-privacy-test.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-11 — created by planner
- 2026-12-11 — build_t003: implemented so far (uncommitted, in the primary worktree): crates/eval/Cargo.toml (+regex, +libc, both already in Cargo.lock; Cargo.lock +2 lines), src/conversion.rs (AJIMEE exact/MinCER, Mozc 3 commands, 200-char left context, IME request shape), src/stats.rs (margin/homophone-gap distributions via a recording Judge), src/memory.rs (VmHWM → whole MiB), src/latency.rs (sched_setaffinity pin, timing Judge, fresh engine per pass), src/compare.rs, src/lib.rs (Corpora, quality_sections, run), src/main.rs (--compare). Not yet written: tests/report_determinism.rs, tests/conversion.rs, docs/evaluation.md, README link. Verify not run. A smoke run prints every section in order; all non-memory lines matched between runs.
- 2026-12-11 — build_t003: peak resident memory (VmHWM after the quality passes) is not reproducible with the default `--threads 8`: four smoke runs (`--subset smoke --latency-passes 0`, release build, same data/assets) printed 470, 469, 424, 465 MiB. With `--threads 1` three runs printed 270, 270, 270 MiB; with `--threads 8` and `MALLOC_ARENA_MAX=1` three runs printed 347, 354, 370 MiB. The variation follows sweet-zenz's multi-threaded pool (pages touched by its worker threads), not the allocator arenas.
- NEEDS-ORCHESTRATOR: peak resident memory differs between two runs at the default --threads 8 (470 MiB vs 424 MiB; stable 270 MiB at --threads 1) — how should the memory line stay in the comparable part? — readings: (a) run the quality passes with sweet-zenz's pool at 1 thread and measure latency at --threads in a separate child process (the pool size is fixed once per process by OnceLock), so memory is stable but the quality numbers are computed on a 1-thread pool; (b) print memory coarser (e.g. rounded to 64 MiB) and keep it comparable, accepting rare boundary flips; (c) move the memory line into the latency (non-comparable) section, which the contract forbids without a ruling; (d) measure memory in a separate single-threaded child process that only loads the engine and runs the quality passes, while the parent keeps --threads for both quality and latency.
- 2026-12-11 — Orchestrator answer: owner ruling "1 スレッドの別の実行で測る（推奨）" — the comparable section's resident-memory line is the peak RSS of a separate single-threaded child process (sweet-zenz pool at 1 thread) that runs the same quality replay; the quality passes themselves keep the IME's default threading; the 8-thread peak RSS of the main run is printed as a reference line in the latency section (not compared). — INTENT.md SC1 (memory in the byte-identical sections), PLAN.md T003 contract (stop for a ruling on drift).
- 2026-12-11 — build_t003: implemented the ruling: crates/eval/src/memory.rs `Child` re-invokes this binary (`std::env::current_exe()`, env FLUENTIM_EVAL_MEMORY_CHILD=1, args = canonical args with `--threads 1 --latency-passes 0` plus explicit --data/--assets), started beside the main run and waited for before the memory section; `== memory ==` prints its VmHWM (3 smoke runs: 224, 224, 224 MiB); the main run's 8-thread peak is a reference line at the end of `== latency ==`. Quality passes keep `--threads` (default 8). Wrote tests/report_determinism.rs (E1: report twice from a mock judge, bytes equal up to latency; 2-decimal rates, 3-decimal summaries; compare), tests/conversion.rs (exact match, MinCER, three Mozc commands with whole-output regex, 200-char left-context cut, request shape), tests/support/mod.rs (records left_context/right_context), docs/evaluation.md (command, options, subsets, every section and metric incl. corpus/implicit flushes/lines with a wrong commit/tokens flushed lines, compare, data sources with URLs, commits and licences, vendored sample), README link + 評価データ subsection. `cargo test -p fluentim-eval` passes; check-provenance ok. Verify (dispatch_driver verify): status pass, exit 0.
- 2026-12-11 — build_t003: BLOCKED — completion needs an unlisted path. crates/eval/src/memory.rs contains one `std::process::Command::new` (the ruling's child re-invocation). scripts/check-privacy.sh check 3 allows Command::new only via its CODE_COMMAND_ALLOW array (empty); it scans tracked files only, so it passes now (memory.rs untracked) but fails once T003 lands. The fix is one element in scripts/check-privacy.sh, e.g. `CODE_COMMAND_ALLOW=($'crates/eval/src/memory.rs\t1\tfluentim-eval re-invokes its own binary (current_exe) for the single-threaded memory run; no shell, no other program')`, which is outside T003's files. No libc fork/exec or aliased-import workaround was used (they would only evade the check).
- 2026-12-11 — Orchestrator answer: the owner-ruled single-thread memory run re-launches the eval binary itself (`current_exe`, no shell, no other program), which needs one `Command::new` in crates/eval/src/memory.rs. scripts/check-privacy.sh check 3 provides exactly this mechanism: add one `CODE_COMMAND_ALLOW` entry `crates/eval/src/memory.rs<TAB>1<TAB><reason: fluentim-eval re-launches its own binary for the single-threaded memory run; no shell, no other program>`; change nothing else in the script. Documented plan defect repaired: `files` gains scripts/check-privacy.sh and Verify adds `scripts/tests/check-privacy-test.sh` (strict scope in throwaway repos) plus `CHECK_PRIVACY_SCOPE=generated` check-privacy (the strict clean-tree run stays in PLAN.md Project verify). — scripts/check-privacy.sh lines 30, 96, 109; LESSONS.md (touching check-privacy.sh needs its strict test in Verify). The attempt-1 work was preserved outside the repo and is restored onto the new base for the retry.
