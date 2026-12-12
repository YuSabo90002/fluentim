---
id: T003
title: 評価コマンドで自前のランタイムを測る — --runtime と --kernel、黄金のスコアのハッシュ（温かい・冷たい）、長さの保留の数、x86_64 と qemu-aarch64 で同じハッシュ、旧採点器の遅延の測り直しと最初の p95
wave: 1
deps: [T002]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - Cargo.lock
  - crates/eval/Cargo.toml
  - crates/eval/src/cli.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/src/machine.rs
  - crates/eval/src/latency.rs
  - crates/eval/src/replay.rs
  - crates/eval/src/typing.rs
  - crates/eval/src/stats.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/golden.rs
  - crates/eval/tests/support/mod.rs
  - crates/eval/tests/report_determinism.rs
  - crates/eval/tests/golden.rs
  - crates/eval/tests/golden_bits.rs
  - crates/runtime/src
  - docs/evaluation.md
  - eval/baseline/own-x86_64-xsmall.txt
  - eval/baseline/own-x86_64-xsmall-reduced.txt
  - eval/baseline/own-aarch64-xsmall-reduced-qemu.txt
  - eval/baseline/x86_64-xsmall-remeasured.txt
---

# T003 — 評価コマンドで自前のランタイムを測る — --runtime と --kernel、黄金のスコアのハッシュ（温かい・冷たい）、長さの保留の数、x86_64 と qemu-aarch64 で同じハッシュ、旧採点器の遅延の測り直しと最初の p95

## Context

The evaluation command (`crates/eval`, M004) replays typed UD GSD lines through `InputMachine` + `Engine` and prints a report whose comparable part (after the header, up to `== latency ==`) is byte-identical between runs; `--compare` reruns a recorded report's `args:` and diffs that part. M005 SC1 needs a golden score-dump hash for the own runtime (T001, behind T002's seam) that is equal across runs, SIMD and scalar paths, thread counts, warm and cold cache, and x86_64 versus Nix qemu-aarch64 on the reduced subset (SYNTHESIS § Cross-ISA identity, § aarch64 test environment). The header's `feature path:` today mirrors sweet-zenz's dispatch (`crates/eval/src/machine.rs`) and must name the own runtime's selected path instead. Wave 1 also takes the first latency measurement: the old scorer's p95 re-measured on this machine with nothing else running at `--threads 8` and the baseline's 3 passes (E5; the committed 65.96 ms was measured with an unrelated VM running), and the own runtime's p95 under the same conditions; if own is higher the plan inserts the int8-activation step (SYNTHESIS § Numerics). Read INTENT.md (SC1, SC2, E1–E6, N4, N6) and `.project/LESSONS.md` (measured quantities stay in `== latency ==`).

## Approach

- Keep the M004 report and `--compare` contract: sweet-zenz reports must stay byte-identical in the comparable part to `eval/baseline/x86_64-xsmall-reduced.txt` and the other M004 baselines (only the header may gain lines). Everything own-runtime-specific appears only in own-runtime reports. OS-measured quantities (timing, RSS) stay in `== latency ==`; the hashes and counts are in the compared part (LESSONS 004).
- Wire the runtime through `Engine::load_with` (T002) in `crates/eval/src/replay.rs` and the latency passes; `--threads` keeps pinning the CPU affinity first and is also the own runtime's thread count. `ZENZ_POOL_CAP` and the `avx2+fma|generic` mirror stay for sweet-zenz until T005.
- Golden hash (`crates/eval/src/golden.rs`): turn the engine's score log on for the quality passes, encode per the contract, and compute the cold-prefill hash by re-scoring the recorded entries on a separately loaded own `Runtime` with `clear_cache()` before each call. `crates/eval/tests/golden.rs` pins the encoding on hand-built `ScoreCall`s (a hand-computed FNV-1a value, `TooLong` encoding, order sensitivity) and the `--compare` runtime rule (no `runtime:` line → sweet-zenz).
- E1 (held-out): `crates/eval/tests/golden_bits.rs` loads the pinned xsmall model from `FLUENTIM_TEST_ASSETS` (panics when unset) and scores a fixed prompt set (conversion-context and homophone prompts, several candidates each, a shared prefix then a cold call) through `fluentim_runtime::Runtime` with `KernelChoice::Scalar` and `Auto`, threads 1 and 8, comparing `f32::to_bits` of every score.
- Cross-ISA: build `.#eval-aarch64` (it cross-builds the crates, so the NEON kernels compile here for the first time) and run the own runtime's reduced subset under qemu. If the aarch64 hash differs from x86_64, find the cause in `crates/runtime/src` (any change there must keep T001's Verify passing): if `libm` results differ across ISAs, replace those calls with own polynomial `exp`/`tanh` written once in scalar Rust and used by every kernel (SYNTHESIS § Determinism fallback); never relax the test. The qemu run of the old scorer's reduced subset took about 68 minutes here; if the own runtime's qemu run looks to exceed about 3 hours, stop with NEEDS-ORCHESTRATOR rather than shrinking the subset (its sizes are fixed by the M004 baselines).
- Performance work inside `crates/runtime/src` is allowed before the latency measurement (threading, cache reuse, memory layout) as long as numerics and determinism are unchanged; no int8 activations (that step needs a plan revision and its own recalibration, N4).
- Latency (E5): before measuring, stop with `NEEDS-ORCHESTRATOR: the owner must stop the unrelated Windows VM (and other heavy work) for the latency runs — readings: (a) stopped, proceed; (b) not now, wait`. Only after the answer, run back to back on the quiet host: sweet-zenz full (`--runtime sweet-zenz --subset full --threads 8 --latency-passes 3`) → `eval/baseline/x86_64-xsmall-remeasured.txt`, and own full (`--runtime own --subset full --threads 8 --latency-passes 3`) → `eval/baseline/own-x86_64-xsmall.txt`. Then tell the orchestrator the VM may run again. Log both `judgment p95:` values and the line `p95 verdict: own <x> ms vs sweet-zenz <y> ms — not higher|higher`. A higher verdict does not block landing this task; the wave-1 review then routes to the plan revision.
- Commit the four reports exactly as printed (stdout, unedited). `docs/evaluation.md` (Japanese, like the rest): `--runtime`, `--kernel`, the `runtime:` header line, the own-runtime feature paths, `length-bound holds:`, the `== golden ==` section and its hash definition, the cold-prefill check, the new baseline files and how they were measured (quiet host, VM stopped).

## Interface contract

- Crate `fluentim-runtime` (lib `fluentim_runtime`) at `crates/runtime`, a workspace member; dependencies only from crates already in `Cargo.lock` plus `libm` 0.2.16.
- `pub struct Options { pub threads: usize, pub kernel: KernelChoice }`; `Default`: `threads` = `std::thread::available_parallelism()` clamped to 1..=8, `kernel` = `KernelChoice::Auto`; `threads == 0` is treated as 1.
- `pub enum KernelChoice { Auto, Scalar }`; `pub enum Kernel { Scalar, Avx2, Neon }` with `pub fn label(self) -> &'static str` returning `scalar`, `avx2` or `neon`. `Auto` selects `Avx2` on x86_64 when AVX2 is detected at run time, `Neon` on aarch64, otherwise `Scalar`. Both derive Clone, Copy, Debug, PartialEq, Eq.
- `pub enum Family { Context, Homophone }` (Clone, Copy, Debug, PartialEq, Eq, Hash): each family has its own KV slot(s); `Context` for conversion-context prompts (with or without left context, including the unconstrained detect scoring), `Homophone` for the context-free homophone prompts.
- `pub enum Scored { Scores(Vec<f32>), TooLong { tokens: usize } }` (Clone, Debug, PartialEq). `Scores`: one value per candidate in input order, the natural-log probability of the candidate's tokens followed by the end-of-sequence token, given the prompt (the quantity `sweet_zenz::Zenz::score` returns). `TooLong`: prompt tokens + the longest candidate's tokens > `n_positions`; `tokens` is that sum. An empty candidate list gives `Scores(vec![])`.
- `pub struct Runtime` (`Send`): `pub fn load(model_dir: &std::path::Path, opts: Options) -> anyhow::Result<Runtime>` (reads `config.json`, `vocab.json`, `merges.txt`, `model.safetensors` unmodified from a Hugging Face style directory; zenz-v3.1-xsmall and zenz-v3.1-small); `pub fn kernel(&self) -> Kernel`; `pub fn n_positions(&self) -> usize`; `pub fn encode(&self, text: &str) -> Vec<u32>`; `pub fn score(&mut self, family: Family, prompt: &str, candidates: &[String]) -> Scored`; `pub fn clear_cache(&mut self)` (drops every KV slot; the next `score` is a cold prefill).
- `pub fn prompt(reading: &str, left_context: &str) -> String`: byte for byte the conversion-context prompt `sweet_zenz::Zenz::prompt` builds — `[U+EE02 + the last 40 characters of the left context with spaces → U+3000 and CR/LF dropped, omitted when empty] U+EE00 + the reading with hiragana → katakana, space → U+3000, CR/LF dropped + U+EE01`. Candidates are normalized the same way (space → U+3000, CR/LF dropped) before tokenizing.
- Determinism: for one model, `score` returns bit-identical values for the same (family, prompt, candidates) whatever `Options.threads`, `KernelChoice`, ISA (x86_64, aarch64) and cache state (warm prefix or cold prefill).
- `fluentim_rule::ScorerKind { SweetZenz, Own }` (Clone, Copy, Debug, PartialEq, Eq) with `pub const DEFAULT: ScorerKind` (`SweetZenz` until T004 sets it to `Own`), `pub fn key(self) -> &'static str` (`sweet-zenz` or `own`) and `pub fn parse(s: &str) -> Option<ScorerKind>`.
- `Engine::load_with(dict: &Path, model: &Path, opts: EngineOptions, scorer: ScorerKind, runtime: fluentim_runtime::Options) -> anyhow::Result<Engine>`; `Engine::load(dict, model, opts)` keeps its signature and equals `load_with(dict, model, opts, ScorerKind::DEFAULT, fluentim_runtime::Options::default())`; `runtime` is ignored for `SweetZenz`. `Engine::scorer(&self) -> ScorerKind`; `Engine::kernel(&self) -> Option<fluentim_runtime::Kernel>` (`None` for `SweetZenz`).
- Score log: `Engine::set_score_log(&mut self, on: bool)` (off by default; turning it off clears it) and `Engine::take_score_log(&mut self) -> Vec<ScoreCall>` (drains, in call order); `pub struct ScoreCall { pub family: fluentim_runtime::Family, pub prompt: String, pub candidates: Vec<String>, pub scored: fluentim_runtime::Scored }` (Clone, Debug, PartialEq): one entry per scorer call actually made (memo hits are not logged); sweet-zenz calls log `Scored::Scores`. `ScorerKind` and `ScoreCall` are re-exported from the crate root.
- Length bound: `Response` gains `pub length_bound: bool`, true when a scoring of that judgment returned `Scored::TooLong`; `HoldReason` gains the last variant `LengthBound`, and `hold_reasons` gives every segment of a `length_bound` response exactly `[HoldReason::LengthBound]`.
- Evaluation CLI: `fluentim-eval` gains `--runtime own|sweet-zenz` (default `fluentim_rule::ScorerKind::DEFAULT`) and `--kernel auto|scalar` (default `auto`; `--kernel scalar` with the sweet-zenz runtime is a usage error, exit 2). The own runtime gets `fluentim_runtime::Options { threads: <--threads>, kernel }`. The canonical `args:` value is the M004 form followed by ` --kernel <auto|scalar>`; `--runtime` is not part of `args:`.
- Report header: a line `runtime: own|sweet-zenz` right after `emulation:`; `feature path:` is the loaded own runtime's `Kernel::label()` (`avx2`, `neon` or `scalar`) and stays the M004 `avx2+fma|generic` mirror for sweet-zenz.
- `--compare <file>` reruns with the file's `args:` and the runtime its `runtime:` header line names; a header without a `runtime:` line means `sweet-zenz` (every M004 baseline). Sweet-zenz reports stay byte-identical to the M004 baselines in the comparable part.
- Own-runtime reports only: `== typing ==` ends with the line `length-bound holds: <n>` (typing-replay judgments whose `Response.length_bound` is true), and a `== golden ==` section follows `== distributions ==` (before `== latency ==`, so it is compared) with exactly the lines `score calls: <n>`, `too-long calls: <n>`, `score-dump hash: <16 lowercase hex digits>`, `cold-prefill hash: <16 lowercase hex digits>`.
- Hash: 64-bit FNV-1a (offset basis 0xcbf29ce484222325, prime 0x100000001b3) over the score-log entries of the quality sections (typing replay, AJIMEE, Mozc) in call order; per entry one byte family (0 `Context`, 1 `Homophone`), u32 LE byte length then the UTF-8 bytes of the prompt, u32 LE candidate count, per candidate u32 LE byte length then its UTF-8 bytes, then for `Scores` each value's `f32::to_bits()` as u32 LE, for `TooLong` the u32 0xFFFFFFFF followed by `tokens` as u32 LE. `cold-prefill hash` encodes the same entries re-scored in the same order on a separately loaded own `Runtime` with `clear_cache()` before every call.
- Committed reports (stdout of the command, unedited): `eval/baseline/own-x86_64-xsmall.txt` (`--runtime own --subset full --threads 8 --latency-passes 3`, quiet host), `eval/baseline/own-x86_64-xsmall-reduced.txt` (`--runtime own --subset reduced --latency-passes 0`), `eval/baseline/own-aarch64-xsmall-reduced-qemu.txt` (eval-aarch64, `--runtime own --subset reduced --latency-passes 0`), `eval/baseline/x86_64-xsmall-remeasured.txt` (`--runtime sweet-zenz --subset full --threads 8 --latency-passes 3`, quiet host).

## Intent coverage

- SC1

## Acceptance criteria

1. (SC1) Run against the own runtime, the evaluation command prints the same `score-dump hash:` line across two runs, with `--kernel scalar` and `auto` (AVX2), with `--threads 1` and `8`, equal to its own `cold-prefill hash:` (warm versus cold), and on x86_64 and under qemu-aarch64 (`feature path: neon`) on the reduced subset.
2. (E1, held-out) `crates/eval/tests/golden_bits.rs` pins the ruling "The golden hash is computed over the exact f32 bit patterns of every candidate score (not rounded text) in a fixed iteration order; pinned by a runtime test that scores a fixed prompt set on the scalar and SIMD paths and compares bits": it compares `f32::to_bits` of every score between `KernelChoice::Scalar` and `Auto` (and threads 1 and 8) on the pinned model.
3. Sweet-zenz reports are unchanged: `--compare eval/baseline/x86_64-xsmall-reduced.txt` prints `compare: identical`, and the comparable part of `eval/baseline/x86_64-xsmall-remeasured.txt` equals that of `eval/baseline/x86_64-xsmall.txt`.
4. Own-runtime reports carry `runtime: own`, the runtime's own `feature path:`, `length-bound holds: <n>` and the `== golden ==` section; the four reports are committed and `--compare` against the own reduced and own full reports prints `compare: identical`.
5. (E5) Both latency reports were measured back to back on the quiet host after the owner's answer, and the Log records both p95 values and the `p95 verdict:` line; `docs/evaluation.md` documents the new options, lines, section and files.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && test -f crates/eval/tests/golden_bits.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-runtime -p fluentim-eval && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --runtime own --subset reduced --latency-passes 0 > "$t/a.txt" && unshare -rn "$ev/bin/fluentim-eval" --runtime own --subset reduced --latency-passes 0 > "$t/b.txt" && unshare -rn "$ev/bin/fluentim-eval" --runtime own --subset reduced --latency-passes 0 --kernel scalar > "$t/s.txt" && unshare -rn "$ev/bin/fluentim-eval" --runtime own --subset reduced --latency-passes 0 --threads 1 > "$t/1.txt" && cat "$t/a.txt" && h=$(grep -E '^score-dump hash: [0-9a-f]{16}$' "$t/a.txt") && grep -qx "cold-prefill hash: ${h#score-dump hash: }" "$t/a.txt" && cmp <(sed '1,/^== data ==$/d' "$t/a.txt") <(sed '1,/^== data ==$/d' "$t/b.txt") && grep -qx "$h" "$t/s.txt" && grep -qx "$h" "$t/1.txt" && grep -qx 'feature path: scalar' "$t/s.txt" && grep -qx 'feature path: avx2' "$t/a.txt" && grep -qx 'runtime: own' "$t/a.txt" && grep -Eq '^length-bound holds: [0-9]+$' "$t/a.txt" && grep -qx '== golden ==' "$t/a.txt" && grep -qx "$h" eval/baseline/own-x86_64-xsmall-reduced.txt && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall.txt | grep -qx 'compare: identical' && grep -qx 'runtime: sweet-zenz' eval/baseline/x86_64-xsmall-remeasured.txt && cmp <(sed -n '/^== data ==$/,/^== latency ==$/p' eval/baseline/x86_64-xsmall.txt) <(sed -n '/^== data ==$/,/^== latency ==$/p' eval/baseline/x86_64-xsmall-remeasured.txt) && grep -Eq '^judgment p95: [0-9]+\.[0-9]{2} ms$' eval/baseline/x86_64-xsmall-remeasured.txt && grep -Eq '^judgment p95: [0-9]+\.[0-9]{2} ms$' eval/baseline/own-x86_64-xsmall.txt && ea=$(nix build .#eval-aarch64 --no-link --print-out-paths) && unshare -rn "$ea/bin/fluentim-eval-aarch64" --runtime own --subset reduced --latency-passes 0 > "$t/arm.txt" && grep -qx "$h" "$t/arm.txt" && grep -qx 'feature path: neon' "$t/arm.txt" && grep -qx 'emulation: qemu-aarch64' "$t/arm.txt" && grep -qx "$h" eval/baseline/own-aarch64-xsmall-reduced-qemu.txt && for w in '--runtime' '--kernel' 'score-dump hash' 'cold-prefill hash' 'length-bound holds' 'own-aarch64-xsmall-reduced-qemu.txt' 'x86_64-xsmall-remeasured.txt'; do grep -qF -- "$w" docs/evaluation.md || exit 1; done && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-12 — created by planner
