---
id: T006
title: 旧採点器を消す — sweet-zenz・sweet-zenz-pack・sweet-cli と採点器の選択（--runtime・FLUENTIM_RUNTIME・--score-delta）を削除し、文書の 2 件（small の大きさ、読みの標本の説明）を直す
wave: 4
deps: [T005]
supersedes: [T002, T003, T004, T005]
status: done
agent: build_T006
base: d07291cb0263cc61fb47580b766b830487e922a3
worktree: null
task_branch: null
files:
  - Cargo.toml
  - Cargo.lock
  - crates/zenz
  - crates/cli
  - crates/rule/Cargo.toml
  - crates/rule/src/engine.rs
  - crates/rule/src/lib.rs
  - crates/rule/tests/scorer_seam.rs
  - crates/rule/tests/length_hold.rs
  - crates/rule/tests/engine_model.rs
  - crates/rule/tests/english_model.rs
  - crates/input/src/lib.rs
  - crates/fcitx5/Cargo.toml
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/tests/runtime_env.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/eval/Cargo.toml
  - crates/eval/src/cli.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/src/machine.rs
  - crates/eval/src/latency.rs
  - crates/eval/src/replay.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/golden.rs
  - crates/eval/src/delta.rs
  - crates/eval/tests/golden.rs
  - crates/eval/tests/against.rs
  - crates/eval/tests/report_determinism.rs
  - crates/eval/tests/support/mod.rs
  - docs/evaluation.md
  - docs/walkthrough.md
  - README.md
  - nix/eval.nix
  - scripts/check-privacy.sh
  - scripts/privacy-tsv-allowlist.tsv
  - .github/pull_request_template.md
  - .github/PULL_REQUEST_TEMPLATE/japanese.md
---

# T006 — 旧採点器を消す — sweet-zenz・sweet-zenz-pack・sweet-cli と採点器の選択（--runtime・FLUENTIM_RUNTIME・--score-delta）を削除し、文書の 2 件（small の大きさ、読みの標本の説明）を直す

## Context

T005 showed the own runtime not worse than the old scorer (on T004's quiet-host latency reports; the own runtime's default is int8 activations since T004, with the f32 path kept selectable as `--activations f32`) and made it the default. M005 now deletes sweet-zenz (`crates/zenz`, with `ZenzReranker`, `generate`, the GGUF loader, the `.swz` packer, the `sweet-zenz-pack` bin and the examples) and `sweet-cli` (`crates/cli`, the only other user of sweet-zenz), together with the scorer selection — the eval `--runtime` flag, the `FLUENTIM_RUNTIME` environment variable and the `--score-delta` mode — so the old scorer is no longer selectable because it no longer exists (INTENT SC3, SC4, E7, E10; SYNTHESIS § Settled Deletion). Only `fluentim-rule` and `sweet-cli` depend on sweet-zenz; the Nix package never built `sweet-cli` or `sweet-zenz-pack`. The licence/provenance flip waits for a later milestone (`crates/engine` is still sweet-derived). Two doc fixes ruled in this milestone's inspection land here: DOCS-AUDIT queue #4 (README "導入の大きさは約 173M 増えます" — ruling "fix-doc（測った値に直す）（推奨）": state the measured `du` of the small model directory (share/fluentim/zenz-v3.1-small) in a built output) and #5 (docs/evaluation.md says the 50-sentence sample has hand-checked readings and names who checked — ruling "fix-doc（実際のやり方を書く）（推奨）": describe what the TSV header says: readings written by the GSD Path coder agent `build_t001` (Claude) on 2026-12-11 from the text alone, and the repository owner spot-checks rows). Read INTENT.md (SC3, SC4, SC5, E7, E10, N5, N7).

## Approach

- Delete `crates/zenz` and `crates/cli` and remove them from `Cargo.toml` `members`; drop the `sweet-zenz` dependency from `crates/rule/Cargo.toml`; regenerate `Cargo.lock` offline (`--offline`/`--locked` must work; packages only sweet-zenz used, such as `rayon`, may leave the lock if nothing else needs them). The search space of E10 must then be empty: `Cargo.toml` members, `crates/*/Cargo.toml` package names and `Cargo.lock` package names contain no `sweet-zenz`, `sweet-zenz-pack`, `sweet-cli`, `candle`, `onnxruntime`, `llama`, `ggml`, `tract`.
- `fluentim-rule`: the engine has one backend, the own runtime; remove `ScorerKind`, the sweet-zenz path and the sweet-zenz-backed delta scorer. Keep `Engine::load`, `Engine::load_with(dict, model, opts, runtime)` (without the `scorer` argument), `Engine::kernel` (now always `Some`/plain `Kernel`, coder's choice), the score log, `Response.length_bound` and `HoldReason::LengthBound` (the hold stays, SC5). Rewrite or delete `crates/rule/tests/scorer_seam.rs` (its sweet-zenz comparisons go; keep the own-runtime family/score-log checks) and keep `crates/rule/tests/length_hold.rs` passing.
- IME (`crates/fcitx5/src/lib.rs`): stop reading `FLUENTIM_RUNTIME`; delete `crates/fcitx5/tests/runtime_env.rs`; the load line keeps `(runtime: own, kernel: <label>; system.dict: …)` so the harness check from T005 keeps passing. `crates/fcitx5/tests/config_txt.rs` stays untouched (T005 may have changed only its default threshold values to T004's re-calibration record; its key list, which the Surface contract's walkthrough step 3 checks, is unchanged since M005 began). `crates/fcitx5/tests/dbus_harness.py` changes only if a check names the old selector.
- Evaluation command: remove `--runtime` (now an unknown option, usage error exit 2) and `--score-delta`, the sweet-zenz `feature path` mirror and `ZENZ_POOL_CAP`; the header keeps `runtime: own`. `--compare` against a report whose header lacks `runtime: own` (the M004 sweet-zenz baselines, the remeasured report, the score-delta record) fails with one stderr line saying it was recorded with the deleted sweet-zenz scorer, exit 1. The committed reports stay as records; own-runtime reports must compare identical (the committed `eval/baseline/own-x86_64-xsmall-reduced.txt` (f32), `eval/baseline/own-x86_64-xsmall-reduced-int8.txt` and `eval/baseline/own-x86_64-xsmall-smoke.txt` and their golden hashes do not change, since the own runtime and the replay are untouched). `--against`, `--activations`, `--threshold-nats`, `--strong-nats` and `--typing-split` (not scorer selection) stay, and so do the `--compare` rules that an own report without `--activations` in `args:` reruns with `f32` and one without the threshold or split suffix reruns at 3.0 / 1.39 on the test split (the sweet-zenz dev reference `eval/baseline/x86_64-xsmall-dev.txt`, when T004 committed one, is a sweet-zenz record like the other sweet-zenz reports). Any run that must reproduce a 3.0 / 1.39 record after T005 switched the defaults passes `--threshold-nats 3.0 --strong-nats 1.39` explicitly.
- Comments and docs naming the deleted code: `crates/input/src/lib.rs` (sweet-zenz prompt comments), `crates/rule/tests/engine_model.rs` and `crates/rule/tests/english_model.rs` (`.swz` mentions), `nix/eval.nix` (the little-endian note now points at `crates/runtime`), `scripts/check-privacy.sh` (only the comment that says crates/zenz's `ZenzReranker` source is kept; change no check), `scripts/privacy-tsv-allowlist.tsv` (only remove the row naming the deleted `crates/cli/data/terms.tsv`), the two `.github` templates (crate list), `docs/walkthrough.md` (`FLUENTIM_RUNTIME` gone; `FLUENTIM_ZENZ` takes a model directory, no `.swz`), `docs/evaluation.md` (options, header, sections, the baseline table naming which files are sweet-zenz records and which are own-runtime baselines). Because `scripts/check-privacy.sh` is touched, its strict-scope test runs in Verify (LESSONS 001).
- Doc fix #4: measure `du -sh` of the small model directory (share/fluentim/zenz-v3.1-small) in the `nix build .#fluentim` output and write that value in README.md's line about the small model (the audit's claim check re-runs the same `du`). Doc fix #5: reword docs/evaluation.md's description of `eval/ud-gsd-reading-sample.tsv` to match its `#` header (who wrote the checked readings, how, and the owner's spot-check); do not edit the TSV.
- Final shapes (replacing T002–T005's selection): no `ScorerKind`, no `FLUENTIM_RUNTIME`, no eval `--runtime` or `--score-delta` (`--kernel` and `--activations` stay); the header's `runtime:` line is always `runtime: own`; `--compare` against a report without `runtime: own` exits 1 with one stderr line; `Engine::load_with(dict: &Path, model: &Path, opts: EngineOptions, runtime: fluentim_runtime::Options) -> anyhow::Result<Engine>`; the IME load line stays `fluentim: zenz model loaded from <model dir> (runtime: own, kernel: <label>; system.dict: <dict>)`.
- Waiting on long runs: never leave a wait loop that can match itself. A previous `until ! pgrep -f '<pattern>'` loop matched its own command line and never ended. Wait on the process id you started (`wait <pid>`, or `while kill -0 <pid>; do sleep 30; done`), or use `pgrep -x` on an exact process name; stop every loop and background run you started before you return.
- N5: this commit must leave the daily IME working: workspace tests, the D-Bus harness and the Nix output check pass.

## Interface contract

- Crate `fluentim-runtime` (lib `fluentim_runtime`) at `crates/runtime`, a workspace member; dependencies only from crates already in `Cargo.lock` plus `libm` 0.2.16.
- `pub struct Options { pub threads: usize, pub kernel: KernelChoice, pub activations: Activations }`; `Default`: `threads` = `std::thread::available_parallelism()` clamped to 1..=8, `kernel` = `KernelChoice::Auto`, `activations` = `Activations::Int8`; `threads == 0` is treated as 1.
- `pub enum KernelChoice { Auto, Scalar }`; `pub enum Kernel { Scalar, Avx2, Neon }` with `pub fn label(self) -> &'static str` returning `scalar`, `avx2` or `neon`. `Auto` selects `Avx2` on x86_64 when AVX2 is detected at run time, `Neon` on aarch64, otherwise `Scalar`. Both derive Clone, Copy, Debug, PartialEq, Eq.
- `pub enum Activations { Int8, F32 }` (Clone, Copy, Debug, PartialEq, Eq) with `pub fn label(self) -> &'static str` returning `int8` or `f32`. `F32`: int8 per-column weights with f32 activations, the scores of T003's committed reduced reports. `Int8`: int8 activations with int32 accumulation (SYNTHESIS § Numerics) — each matmul input row, or each fixed-size group of consecutive elements within one row, quantized on its own to −127..=127 (never −128), the int32 sums dequantized and combined in one fixed order; which matmuls keep f32 activations is fixed per model, the same on every ISA and kernel; different scores from `F32`.
- Determinism: for one model and one `Activations`, `score` returns bit-identical values for the same (family, prompt, candidates) whatever `Options.threads`, `KernelChoice`, ISA (x86_64, aarch64), tokens per call and cache state (warm prefix or cold prefill).
- `pub enum Scored { Scores(Vec<f32>), TooLong { tokens: usize } }` (Clone, Debug, PartialEq). `Scores`: one value per candidate in input order, the natural-log probability of the candidate's tokens followed by the end-of-sequence token, given the prompt (the quantity `sweet_zenz::Zenz::score` returns). `TooLong`: prompt tokens + the longest candidate's tokens > `n_positions`; `tokens` is that sum. An empty candidate list gives `Scores(vec![])`.
- Length bound: `Response` gains `pub length_bound: bool`, true when a scoring of that judgment returned `Scored::TooLong`; `HoldReason` gains the last variant `LengthBound`, and `hold_reasons` gives every segment of a `length_bound` response exactly `[HoldReason::LengthBound]`.
- Activations option (T004): `fluentim-eval --activations int8|f32` (default `int8`; `--activations f32` with the sweet-zenz runtime is a usage error, exit 2); the own runtime gets `Options { threads: <--threads>, kernel: <--kernel>, activations: <--activations> }`. An own-runtime report's canonical `args:` ends with ` --activations <int8|f32>` right after ` --kernel <auto|scalar>`; sweet-zenz reports' `args:` is unchanged. `--compare` of an own-runtime report whose `args:` has no `--activations` reruns with `f32` (every own report made before T004). The option is not scorer selection and stays after T006.
- Threshold and split options (T004): `fluentim-eval --threshold-nats <x> --strong-nats <y>` (finite and ≥ 0, the same rule as config.txt's keys, else usage error exit 2; default: the IME's defaults, `sweet_fcitx5::Settings::default().input.rule`) set the judgment thresholds of the run's replay and latency passes; `--typing-split test|dev` (default `test`; `dev` only with `--subset full`, else usage error exit 2) replays the non-excluded UD GSD dev sentences instead of test (`corpus: ud-gsd dev, lines: <n>`; AJIMEE and Mozc unchanged). Canonical `args:` appends ` --threshold-nats <x> --strong-nats <y>` (Rust `{:?}` of the f64, e.g. `3.2`) exactly when (x, y) ≠ (3.0, 1.39), after ` --activations <a>` for own reports and after ` --kernel <k>` for sweet-zenz reports, and then ` --typing-split dev` when dev. `--compare` of a report whose `args:` lacks them reruns with 3.0 / 1.39 and the test split, whatever the current defaults (every report before T004, and the sweet-zenz baselines). These options are not scorer selection and stay after T006.
- Report header: a line `runtime: own|sweet-zenz` right after `emulation:`; `feature path:` is the loaded own runtime's `Kernel::label()` (`avx2`, `neon` or `scalar`) and stays the M004 `avx2+fma|generic` mirror for sweet-zenz.
- Own-runtime reports only: `== typing ==` ends with the line `length-bound holds: <n>` (typing-replay judgments whose `Response.length_bound` is true), and a `== golden ==` section follows `== distributions ==` (before `== latency ==`, so it is compared) with exactly the lines `score calls: <n>`, `too-long calls: <n>`, `score-dump hash: <16 lowercase hex digits>`, `cold-prefill hash: <16 lowercase hex digits>`.
- Hash: 64-bit FNV-1a (offset basis 0xcbf29ce484222325, prime 0x100000001b3) over the score-log entries of the quality sections (typing replay, AJIMEE, Mozc) in call order; per entry one byte family (0 `Context`, 1 `Homophone`), u32 LE byte length then the UTF-8 bytes of the prompt, u32 LE candidate count, per candidate u32 LE byte length then its UTF-8 bytes, then for `Scores` each value's `f32::to_bits()` as u32 LE, for `TooLong` the u32 0xFFFFFFFF followed by `tokens` as u32 LE. `cold-prefill hash` encodes the same entries re-scored in the same order on a separately loaded own `Runtime` with `clear_cache()` before every call.
- Committed reduced reports (stdout of the command, unedited): f32 path — `eval/baseline/own-x86_64-xsmall-reduced.txt` and `eval/baseline/own-aarch64-xsmall-reduced-qemu.txt` (T003; `args:` without `--activations`, i.e. f32, at 3.0 / 1.39; equal `score-dump hash: bfceb4f8fd0daa2f`); int8 path — `eval/baseline/own-x86_64-xsmall-reduced-int8.txt` (T004; `--runtime own --subset reduced --latency-passes 0` at the recorded thresholds, `args:` ending ` --activations int8` plus the re-calibration's threshold suffix when there is one).
- Committed smoke reports (stdout, unedited, T004): int8 — `eval/baseline/own-x86_64-xsmall-smoke.txt` and `eval/baseline/own-aarch64-xsmall-smoke-qemu.txt` (`--runtime own --subset smoke --latency-passes 0` at the recorded thresholds; equal `score-dump hash:` lines); f32 records from the speed-up tree — `eval/baseline/own-x86_64-xsmall-smoke-f32.txt` and `eval/baseline/own-aarch64-xsmall-smoke-qemu-f32.txt` (3.0 / 1.39, `score-dump hash: 1fcb198368c457a5`).
- Committed latency reports (stdout, unedited, quiet host with the owner's Windows VM stopped, same machine): `eval/baseline/x86_64-xsmall-remeasured.txt` (sweet-zenz, `--runtime sweet-zenz --subset full --threads 8 --latency-passes 3`, 2026-12-12; comparable part equal to `eval/baseline/x86_64-xsmall.txt`); `eval/baseline/own-x86_64-xsmall-f32.txt` (own f32, same command with `--runtime own`, 2026-12-13, the separately measured f32 step); `eval/baseline/own-x86_64-xsmall.txt` (own int8, `--runtime own --subset full --threads 8 --latency-passes 3` at the recorded thresholds, `args:` ending ` --activations int8` plus the re-calibration's threshold suffix when there is one). Each has `judgment p95: <x.xx> ms` in `== latency ==`; the int8 value is not higher than the re-measured sweet-zenz value, and the int8 report's four quality lines are not worse than `eval/baseline/x86_64-xsmall.txt`.
- `--against <quality baseline> --latency-against <latency baseline> --report <report>`: all three together (with any other option except `--data`/`--assets` it is a usage error, exit 2); reads the three report files, runs nothing, and prints to stdout exactly: `== against ==`, `wrong-commit rate: <report>% vs <baseline>%: not higher: yes|no`, `hold rate: <report>% vs <baseline>%: not higher: yes|no`, `keystrokes until flush mean: <report> vs <baseline>: not higher: yes|no`, `ajimee exact match: <report>% vs <baseline>%: not lower: yes|no`, `judgment p95: <report> ms vs <latency baseline> ms: not higher: yes|no`, `verdict: not worse|worse` (one per line, values as printed in the files; quality from `--against`, p95 from `--latency-against`; equal counts as not higher / not lower). Exit 0 for `not worse`, 1 for `worse`; a missing line, or reports of different model or subset, is one stderr line and exit 1.
- `--score-delta` (own runtime only; usage error with sweet-zenz): canonical `args:` gains ` --score-delta`; the report gains a `== score delta ==` section right after `== golden ==` with exactly the lines `scored candidates: <n>`, `nonzero deltas: <n>`, `delta (own - sweet-zenz): min <x>, p10 <x>, p50 <x>, p90 <x>, max <x>`, `abs delta: p50 <x>, p95 <x>, max <x>` (3 decimals; one delta per candidate of each `Scored::Scores` entry; `TooLong` entries are skipped). Removed by T006.
- From T005 on `ScorerKind::DEFAULT == ScorerKind::Own`; `crates/fcitx5/tests/dbus_harness.py` checks that the start-up load line contains `(runtime: own, kernel: `. Committed: `eval/baseline/own-xsmall-score-delta.txt` (`--runtime own --score-delta --subset full --latency-passes 0`) and `eval/baseline/own-x86_64-small.txt` (`--runtime own --model small --subset full --latency-passes 0`).

## Intent coverage

- SC3
- SC4

## Acceptance criteria

1. (SC3) The fcitx5 IME built from the Nix package converts and flushes through the own runtime with the default configuration: the D-Bus harness passes and its check that the IME loaded `runtime: own` passes even with `FLUENTIM_RUNTIME=sweet-zenz` set, because the old scorer and its selection are deleted (eval `--runtime` exits 2).
2. (SC4, E10) Search space `Cargo.toml` workspace members, `crates/*/Cargo.toml` package names and `Cargo.lock` package names: `grep` for `sweet-zenz`, `sweet-zenz-pack`, `sweet-cli`, `candle`, `onnxruntime`, `llama`, `ggml`, `tract` finds zero matches, and `crates/zenz` and `crates/cli` do not exist.
3. (Replacement for T002–T005's Verifies) Workspace tests pass with the pinned assets (including `crates/runtime/tests/length_bound.rs`, `crates/runtime/tests/tokenizer.rs`, `crates/eval/tests/golden_bits.rs` and the length-hold tests); the evaluation command's `--compare` of `eval/baseline/own-x86_64-xsmall-reduced.txt` (f32), `eval/baseline/own-x86_64-xsmall-reduced-int8.txt` and `eval/baseline/own-x86_64-xsmall-smoke.txt` prints `compare: identical`; T004's int8 x86_64 and qemu-aarch64 smoke reports carry the same `score-dump hash:`, and so do its two f32 smoke records; a reduced run with `--activations f32 --kernel scalar --threads 1` prints the `score-dump hash:` line recorded in `eval/baseline/own-aarch64-xsmall-reduced-qemu.txt`; `--against` on the committed reports still prints `verdict: not worse`.
4. (DOCS-AUDIT #4) README.md states the measured size of the small model directory (share/fluentim/zenz-v3.1-small) as `du -sh` prints it; (#5) docs/evaluation.md describes the reading sample as its header does (the coder agent `build_t001` wrote the checked readings; the owner spot-checks).
5. The Nix output, privacy (generated scope and the strict-scope test) and provenance checks pass.

## Verify

```bash
set -o pipefail; test ! -e crates/zenz && test ! -e crates/cli && ! grep -nE 'crates/(zenz|cli)' Cargo.toml && ! grep -nE '^name = "[^"]*(sweet-zenz|sweet-cli|candle|onnxruntime|llama|ggml|tract)' Cargo.lock crates/*/Cargo.toml && ! grep -rnE 'sweet_zenz|ScorerKind|FLUENTIM_RUNTIME|score-delta' crates --include=*.rs --include=*.toml && out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && FLUENTIM_RUNTIME=sweet-zenz nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && grep -qF '(runtime: own, kernel: ' crates/fcitx5/tests/dbus_harness.py && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced-int8.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-smoke.txt | grep -qx 'compare: identical' && grep -qx "$(grep -E '^score-dump hash: [0-9a-f]{16}$' eval/baseline/own-x86_64-xsmall-smoke.txt)" eval/baseline/own-aarch64-xsmall-smoke-qemu.txt && grep -qx "$(grep -E '^score-dump hash: [0-9a-f]{16}$' eval/baseline/own-x86_64-xsmall-smoke-f32.txt)" eval/baseline/own-aarch64-xsmall-smoke-qemu-f32.txt && unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 --activations f32 --kernel scalar --threads 1 --threshold-nats 3.0 --strong-nats 1.39 > "$t/s.txt" && grep -qx 'runtime: own' "$t/s.txt" && grep -qx "$(grep -E '^score-dump hash: [0-9a-f]{16}$' eval/baseline/own-aarch64-xsmall-reduced-qemu.txt)" "$t/s.txt" && { unshare -rn "$ev/bin/fluentim-eval" --runtime own --subset smoke > /dev/null 2>&1; test $? -eq 2; } && unshare -rn "$ev/bin/fluentim-eval" --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt | grep -qx 'verdict: not worse' && grep -qF "$(du -sh "$out/share/fluentim/zenz-v3.1-small" | cut -f1)" README.md && grep -qF 'build_t001' docs/evaluation.md && ! grep -q 'FLUENTIM_RUNTIME' docs/walkthrough.md && nix develop -c bash scripts/tests/check-privacy-test.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh
```

Heavy: yes

## Log

- 2026-12-12 — created by planner
- 2026-12-12 — plan build-repair (planner): renumbered from T005 (file `T005-delete-sweet-zenz-cli-docs.md`) to T006 in wave 4; deps [T005]; supersedes gains T004 (its Verify runs `--runtime own`, which this task deletes; this task's Verify checks the replacement: workspace runtime tests, the golden hash at `--kernel scalar --threads 1` against the committed aarch64 hash, and `--against` on T004's latency reports); the reduced and latency report lines added to the contract.
- 2026-12-12 — plan build-repair 2 (planner): supersedes list unchanged ([T002, T003, T004, T005]; T003 is also retired earlier by T004); as the replacement for T004's Verify this Verify also compares T004's smoke report (`--compare eval/baseline/own-x86_64-xsmall-smoke.txt`) and checks the committed x86_64 and qemu-aarch64 smoke hashes are equal (no qemu run here).
- 2026-12-13 — plan build-repair 3 (planner): owner ruling 「計画を直し int8 化を入れる（推奨）」 — T004 makes int8 activations the default and keeps f32 selectable (`--activations`, which stays here); the scalar golden check now runs `--activations f32 --kernel scalar --threads 1` against the committed f32 aarch64 reduced hash (no new qemu run), the int8 reduced report is compared as well, the f32 smoke records' hashes are checked equal, and the contract gains `Activations`, the `--activations` line and the updated report lines.
- 2026-12-13 — plan build-repair 4 (planner): owner ruling 「計画を直し精度＋しきい値（推奨）」 — T004 may re-fit the thresholds (recorded in its reports' `args:`) and T005 then switches the IME defaults; the scalar f32 golden run in Verify now passes `--threshold-nats 3.0 --strong-nats 1.39` so it still reproduces the committed f32 aarch64 hash after a default switch; contract gains T004's threshold/split options and the updated `Activations` and report lines; the threshold/split options stay after the deletion; explicit rule against self-matching `pgrep -f` wait loops.
- 2026-12-13 — build_T006 (coder): deleted crates/zenz and crates/cli (plain rm -r) and their workspace members; dropped sweet-zenz from crates/rule; Cargo.lock updated offline by cargo (sweet-zenz, sweet-cli removed; rayon stays, crates/runtime uses it). Engine has one backend (own Runtime): no ScorerKind, no sweet_zenz_scores; `Engine::load_with(dict, model, opts, runtime)`; `Engine::kernel() -> Kernel`. IME no longer reads the old env var; runtime_env.rs deleted; load line keeps `(runtime: own, kernel: <label>; …)`. Eval: --runtime and the score-delta option are unknown arguments (exit 2); delta.rs, the sweet-zenz feature-path mirror and ZENZ_POOL_CAP removed; header always `runtime: own`; `args:` always carries `--activations`; `--compare` of a report without `runtime: own` fails in `compare::ensure_own` with one stderr line, exit 1 (new test `the_command_refuses_the_deleted_scorer`). scorer_seam.rs keeps family/score-log and load==load_with checks; sweet-zenz comparisons removed. Docs: evaluation.md (options, header, compare, sweet-zenz records vs own baselines, removed score-delta section, #5 reading-sample wording from its header naming build_t001 and the owner's spot-check), walkthrough.md (env var section removed; FLUENTIM_ZENZ is a model directory), README #4 (measured `du -sh` of share/fluentim/zenz-v3.1-small in /nix/store/gm9aljhq0kf6ancdxs17l5cyirbkpv6k-fluentim-0.1.0: 173M), nix/eval.nix, check-privacy.sh comment only, both PR templates.
- 2026-12-13 — build_T006 (coder run, not evidence): dispatch_driver verify — fail, exit 1. Every step up to the privacy strict-scope test passed (absence greps, nix build + check-nix-output, workspace tests, D-Bus harness with the old env var set, three `--compare` identical, smoke hash equalities, scalar f32 reduced hash, `--runtime` exit 2, `--against` not worse, du/README, build_t001, walkthrough). `scripts/tests/check-privacy-test.sh` then failed 6/55 because `scripts/privacy-tsv-allowlist.tsv` line 5 still names `crates/cli/data/terms.tsv` (deleted with crates/cli; not read by anything else). That file is outside `files` and on the orchestrator's do-not-edit list: NEEDS-ORCHESTRATOR.
- 2026-12-13 — Orchestrator answer: the fix needs a task contract change (`files`), so build plan repair: add `scripts/privacy-tsv-allowlist.tsv` to `files` (only its line naming the deleted `crates/cli/data/terms.tsv` is removed). Orchestrator probe with that line removed and the deletions staged in a temporary index: `check-privacy-test.sh` 55/55, `CHECK_PRIVACY_SCOPE=generated check-privacy.sh` すべて ok, `check-provenance.sh` ok. Work preserved at `refs/gsd-preserve/T006-wip` (fc4efaefdc3eded869e7f3651c1be98b2edc4728, parent f0ced02) and `~/.gsd-path/preserve/fluentim-M005-T006-wip.patch`.
- 2026-12-13 — build_T006 (coder run, not evidence): restored `git diff f0ced02 refs/gsd-preserve/T006-wip -- . ':!.project'` onto base d07291c (deletions unstaged, real index == HEAD); removed only the `crates/cli/data/terms.tsv` row from `scripts/privacy-tsv-allowlist.tsv`. Cheap checks with the changes staged in a scratch index: `check-privacy-test.sh` 55/55 ok; `CHECK_PRIVACY_SCOPE=generated check-privacy.sh` すべて ok (a first run reused the scratch index after check-privacy-test.sh had written its fixture paths into it via the inherited GIT_INDEX_FILE and failed on `nested/.project/archive/...`; rerun on a fresh scratch index passed); `check-provenance.sh` ok; `cargo check --workspace --tests --offline --locked` ok. Full task Verify not run (orchestrator's isolated landing reruns it).
- 2026-12-13 — orchestrator Verify (sidecar gsd-path-verify/task-t006-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: cold-prefill call 2049/2160
  fluentim-eval: cold-prefill call 2160/2160
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t006-verify' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t006-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
- 2026-12-13 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t006-verify): pass, exit 0; output tail:
  ```
       Running tests/scoring.rs (target/debug/deps/scoring-72be1f56abed239f)
       Running tests/tokenizer.rs (target/debug/deps/tokenizer-3fa3a2109ea75f4e)
     Doc-tests fluentim_runtime
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t006-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
- 2026-12-13 — orchestrator regression Verify of T002 retired: superseded by T006
- 2026-12-13 — orchestrator regression Verify of T003 retired: superseded by T006
- 2026-12-13 — orchestrator regression Verify of T004 retired: superseded by T006
- 2026-12-13 — orchestrator regression Verify of T005 retired: superseded by T006
