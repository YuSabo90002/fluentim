---
id: T003
title: 評価コマンドで mitsume-v1-nano を端から端まで動かす — --engine mitsume、同じ再生・AJIMEE・Mozc を Judge の継ぎ目で、品質は 1 スレッドで同じバイト、zenz の報告は変えない
wave: 2
deps: [T001, T002]
status: done
agent: build_T003
base: 096780ae8eb93b7e14118ef0bb16f411ec29c554
worktree: null
task_branch: null
files:
  - crates/eval/src/cli.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/src/replay.rs
  - crates/eval/src/latency.rs
  - crates/eval/src/conversion.rs
  - crates/eval/src/mitsume.rs
  - crates/eval/src/mitsume_judge.rs
  - crates/eval/tests/mitsume_judge.rs
  - crates/eval/tests/support/mod.rs
  - eval/baseline/mitsume-v1-nano-x86_64-reduced.txt
---

# T003 — 評価コマンドで mitsume-v1-nano を端から端まで動かす — --engine mitsume、同じ再生・AJIMEE・Mozc を Judge の継ぎ目で、品質は 1 スレッドで同じバイト、zenz の報告は変えない

## Context

The evaluation command (`crates/eval`) replays typed UD GSD lines through `fluentim_input::InputMachine` and a `fluentim_rule::Judge` (`crates/eval/src/replay.rs`, `typing.rs`), and judges AJIMEE and Mozc readings with one `judge_spelled` call in the IME's request shape (`conversion.rs`); the report's sections after the header up to `== latency ==` repeat byte for byte and `--compare` reruns a report's recorded `args:`. T001 made the pinned mitsume-v1-nano reachable as `fluentim_eval::mitsume::Mitsume` (char-index segments, segment alternatives with scores, pruned-DAG marginals) and baked its bundle into `.#eval`. This task is the walking skeleton (SYNTHESIS § For the planner): `--engine mitsume` runs Mitsume through the same replay, AJIMEE and Mozc code by implementing `Judge`, under identical conditions (same corpora, subsets, seed, splits, request shape, IME `InputConfig`), with the quality pass at 1 thread (INTENT E1, C4 "品質の回は 1 スレッドに固定 (推奨)") and latency as a separate pass at `--threads` (the same thread count zenz uses). Mitsume's replay operating point (INTENT E3): candidates and segmentation from Mitsume, judged by its top-1/top-2 segment score gap with `hold = 3`; the gap threshold is `--threshold-nats` (T005 chooses its value on the dev split). Read INTENT.md (SC1, E1–E3, N1) and `.project/LESSONS.md` 004.

## Approach

- `--engine zenz|mitsume` (default `zenz`). With `zenz`, nothing in the output changes: every committed zenz report must still `--compare` identical. Keep T002's `--hold` and its `args:` rule (contract below).
- `crates/eval/src/mitsume_judge.rs`: `MitsumeJudge` implements `Judge` over `Mitsume` per the contract. Map Mitsume's char-index spans to byte offsets of `Request.reading` on char boundaries (a reading with multibyte kana must not be sliced by char index). Reject what the IME never sends in the replay (non-empty `fixed`, `cut` other than `None`/`Some(reading.len())`) with an error naming it rather than guessing.
- `run` for Mitsume: load only Mitsume (no zenz engine, no cold-prefill pass, no `== golden ==`), so `peak resident memory` is Mitsume's own process peak; quality sections through `quality_sections` with a `MitsumeJudge` opened at 1 thread; the `== mitsume ==` section; latency passes each on a freshly opened `Mitsume` at `--threads` threads after the existing CPU pinning, timing `judge_spelled` the way `latency::Timing` does. The AJIMEE caveat line for Mitsume must not claim zenz's training data; state Mitsume's (author-reported decontamination against AJIMEE by 12-character match; Wikipedia in its training data).
- `--mitsume-assets <dir>` overrides the baked bundle (like `--assets`); it is not part of `args:`. `--kernel`, `--activations`, `--model` and `--strong-nats` do not apply to Mitsume: reject them with `--engine mitsume` (usage error, exit 2) rather than silently ignoring.
- `--compare` reruns a Mitsume report with `--engine mitsume` and its recorded `args:`; it must no longer reject a `runtime: mitsume` header (`compare::ensure_own`), while still rejecting a report of another tool.
- `result hash`: 64-bit FNV-1a (offset 0xcbf29ce484222325, prime 0x100000001b3), the same primitive as `crates/eval/src/golden.rs`, over every `convert` call of the quality passes in call order; per call u32 LE byte length + UTF-8 bytes of context and reading, then candidate count, each candidate's text and `f32::to_bits`, then segment count and each segment's start, end (u32 LE), surface, alternative count and each alternative's text and score bits, then DAG edge count and each edge's start, end, surface and `attn_marginal` bits. It pins bit-level determinism in a compared section.
- Commit `eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` (`--engine mitsume --subset reduced --latency-passes 0`, default `--threshold-nats`, stdout unedited, run with networking disabled). No full-subset or latency report is committed here (T005 picks the operating point; T006 measures on the quiet host). A latency pass you run for checking is never committed.
- Do not touch `docs/` (T004 edits `docs/evaluation.md` in this wave; T006 documents `--engine`).

## Interface contract

- Mitsume bundle and test variable: flake output `packages.x86_64-linux.mitsume-v1-nano` is a store directory holding exactly `config.json`, `vocab.json`, `lexicon.dict` and `model.safetensors` of `sizumita/mitsume-v1-nano` at the pinned 40-hex revision, each from a fixed-output fetch and unmodified (no `english.dat`); `nix/mitsume.nix` holds the pins (engine commit as 40 hex, engine source hash, model revision as 40 hex, one hash per file); `.#eval` is fluentim-eval built with Mitsume and contains `bin/fluentim-eval` and `bin/fluentim-mitsume-probe`. The environment variable `FLUENTIM_TEST_MITSUME` names the bundle directory (`$(nix build .#mitsume-v1-nano --no-link --print-out-paths)`); a test that needs the model panics with a message naming the variable when it is unset.
- Module `fluentim_eval::mitsume` (file `crates/eval/src/mitsume.rs`): `pub fn default_bundle_dir() -> Option<std::path::PathBuf>` (the bundle path baked into `.#eval`, `None` in other builds); `pub fn engine_commit() -> &'static str` and `pub fn model_revision() -> &'static str` (the baked 40-hex pins, `"unknown"` in other builds); `pub fn cpu_features() -> Vec<&'static str>` (the ggml CPU features compiled in and available on this CPU, lowercase, fixed order, e.g. `["avx", "avx2", "f16c", "fma"]`); `pub struct Mitsume` (`Send`) with `pub fn open(dir: &std::path::Path, threads: usize) -> anyhow::Result<Mitsume>` (CPU only, exactly `threads` ggml threads, `threads == 0` is an error, an error when `MITSUME_GGML_THREADS` is set, a missing file is an error naming it), `pub fn backend(&self) -> String` (`GgmlRuntime::backend_summary()`) and `pub fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted>` (`reading` in hiragana as the IME composes it, `context` the committed left text, may be empty); `pub struct Converted { pub candidates: Vec<(String, f32)>, pub segments: Vec<MitsumeSegment>, pub dag: Vec<DagEdge> }` (up to `k` whole-reading candidates best first with scores; the segments of candidate 0 in reading order; every pruned-DAG edge in stored order, empty when none); `pub struct MitsumeSegment { pub start: usize, pub end: usize, pub surface: String, pub alternatives: Vec<(String, f32)> }` (`start`/`end` in Unicode scalar (char) indices of `reading`; `surface` the segment's text in candidate 0; `alternatives` the segment's full-span candidates from `Engine::segment_candidates` with the neighbouring segments as they are, best first with scores, excluding partial candidates and candidates with an empty path); `pub struct DagEdge { pub start: usize, pub end: usize, pub surface: String, pub marginal: f32, pub attn_marginal: f32 }` (reading span in char indices and surface from `Conversion::edge_info`, values from `PrunedDag.marginals` / `attn_marginals`). All three structs derive Clone, Debug, PartialEq. Determinism: for one bundle and `threads == 1`, two freshly opened `Mitsume` values given the same sequence of `convert` calls return equal `Converted` values (scores compared by bits).
- `fluentim-eval --hold <h>`: `h` in 1..=4 (`fluentim_rule::check_hold`), default the IME's `hold` (3); sets `InputConfig.rule.hold` for the typing replay and the latency passes. The canonical `args:` is the M005 form with ` --hold <h>` appended after the threshold part (after `--strong-nats <y>` when present, else after `--activations <a>`) and before ` --typing-split dev`, only when `h != 3`. `--compare` reruns a recorded `args:` without `--hold` as `--hold 3`.
- Mitsume CLI and report: `--engine zenz|mitsume` (default `zenz`; zenz `args:` and reports unchanged); `--mitsume-assets <dir>` (default `mitsume::default_bundle_dir()`, not in `args:`); with `--engine mitsume`, `--threshold-nats <x>` is the segment gap threshold (default the IME's `threshold_nats`) and `--kernel`, `--activations`, `--model`, `--strong-nats` are usage errors (exit 2). Mitsume canonical `args:`: `--engine mitsume --subset <s> --seed <n> --threads <t> --latency-passes <l> --threshold-nats <x>` (`x` formatted with `{:?}` like the zenz thresholds), then ` --hold <h>` when `h != 3`, then ` --typing-split dev` for the dev split. Mitsume report: header lines in the zenz order with `feature path: <cpu_features joined by +>`, `runtime: mitsume`, `model: mitsume-v1-nano`, then `mitsume engine: <40-hex>`, `mitsume model revision: <40-hex>`, `mitsume backend: <backend()>`, then `seed:`, `subset:`, `args:`; sections `== data ==`, `== typing ==` (the zenz lines without `length-bound holds:`), `== conversion ==`, `== distributions ==` (margin = gap), `== mitsume ==` with exactly the lines `convert calls: <n>`, `english.dat: not used`, `quality threads: 1`, `result hash: <16 lowercase hex>`, then `== latency ==` last when latency passes run (the zenz format: passes, threads, cpus, judgments, judgment p50, judgment p95, per-pass p95, peak resident memory). The quality passes run Mitsume at 1 thread and the latency passes at `--threads`; everything after the header before `== latency ==` is byte-identical between runs with the same `args:`.
- `pub struct MitsumeJudge` in `fluentim_eval::mitsume_judge` (file `crates/eval/src/mitsume_judge.rs`): `pub fn new(engine: Mitsume) -> MitsumeJudge`; implements `fluentim_rule::Judge`; `pub fn take_calls(&mut self) -> u64` (convert calls since the last take); `pub fn hasher(&self) -> u64` (the running `result hash` state). Each `judge`/`judge_spelled` converts `Request.reading` after `Request.left_context` with `k = 10` and returns one `SegmentView` per Mitsume segment of candidate 0, in order: `start`/`end` byte offsets of the segment's char span in `Request.reading`; `reading` that slice; `surface` the segment surface; `margin` = alternatives[0].score − alternatives[1].score as f64 (`f64::INFINITY` when fewer than two alternatives); `agree: true`; `homophone_gap: f64::INFINITY`; `unknown: false`; `candidates` one `SpanCandidate` per alternative over the segment's byte span; `unconstrained_differs: None`. `Response.length_bound` false, `draft` the segments as `SpanCandidate`s, `fallback_used` false, `memo` false; `draft(reading)` returns candidate 0's segments the same way. With the IME's `RuleConfig`, only the Threshold condition (margin < `threshold_nats`) and `hold` can hold a Mitsume segment.

## Intent coverage

- SC1

## Acceptance criteria

1. (SC1, E1, E2, N1) `.#eval` run with networking disabled (`unshare -rn`) and `--engine mitsume` loads the Nix-pinned bundle (header `mitsume engine:` and `mitsume model revision:` equal the 40-hex pins in `nix/mitsume.nix`) and prints a report whose sections after the header up to `== latency ==` are byte-identical across two runs with the same arguments, with `quality threads: 1`, `english.dat: not used` and a `result hash:`; the committed `eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` passes `--compare`; zenz reports are unchanged (`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` identical, and a reduced `--hold 1` run still ends its `args:` with `--threshold-nats 2.7 --strong-nats 1.39 --hold 1`; no full zenz run, per the owner correction "zenz は記録を流用、測り直しは最小限で").
2. The Mitsume report has the zenz layout's typing, conversion and distributions lines (wrong-commit rate, hold rate, keystrokes until flush, AJIMEE exact match and MinCER, Mozc accuracies, margin distribution) and, with latency passes, `judgment p50`, `judgment p95` and `peak resident memory` in `== latency ==`.
3. `crates/eval/tests/mitsume_judge.rs` (needs `FLUENTIM_TEST_MITSUME`) pins the mapping: byte spans equal the char spans mapped through the reading (checked on a reading with multibyte kana where char and byte offsets differ), margins equal the alternative gap (∞ for a single alternative), `agree`/`unknown`/`homophone_gap` as contracted, the concatenated surfaces equal candidate 0's text, a request with non-empty `fixed` is an error, and the Mitsume `args:` form.
4. Error states: `--engine bogus` and `--engine mitsume --kernel scalar` exit 2 with usage; `--engine mitsume --mitsume-assets <empty dir>` fails with an error line on stderr naming the missing file and exits 1 with nothing on stdout.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && test -f crates/eval/tests/mitsume_judge.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset reduced --latency-passes 1 > "$t/a.txt" && unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset reduced --latency-passes 0 > "$t/b.txt" && cmp <(sed -n '/^== data ==$/,$p' "$t/a.txt" | sed '/^== latency ==$/,$d') <(sed -n '/^== data ==$/,$p' "$t/b.txt") && cat "$t/a.txt" && for l in 'runtime: mitsume' 'model: mitsume-v1-nano' '== mitsume ==' 'quality threads: 1' 'english.dat: not used' '== latency =='; do grep -qx "$l" "$t/a.txt" || exit 1; done && c=$(grep -E '^mitsume engine: [0-9a-f]{40}$' "$t/a.txt" | sed 's/^mitsume engine: //') && grep -q "$c" nix/mitsume.nix && r=$(grep -E '^mitsume model revision: [0-9a-f]{40}$' "$t/a.txt" | sed 's/^mitsume model revision: //') && grep -q "$r" nix/mitsume.nix && grep -Eq '^result hash: [0-9a-f]{16}$' "$t/a.txt" && grep -Eq '^args: --engine mitsume --subset reduced ' "$t/a.txt" && for l in 'wrong-commit rate: ' 'hold rate: ' 'keystrokes until flush: ' 'ajimee exact match: ' 'mozc accuracy: ' 'judgment p50: ' 'judgment p95: ' 'peak resident memory: '; do grep -q "^$l" "$t/a.txt" || exit 1; done && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 --hold 1 > "$t/h1.txt" && grep -Eq '^args: .* --threshold-nats 2\.7 --strong-nats 1\.39 --hold 1$' "$t/h1.txt" && { "$ev/bin/fluentim-eval" --engine bogus >/dev/null 2>&1; test $? -eq 2; } && { "$ev/bin/fluentim-eval" --engine mitsume --kernel scalar >/dev/null 2>&1; test $? -eq 2; } && mkdir "$t/empty" && { unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset smoke --latency-passes 0 --mitsume-assets "$t/empty" > "$t/e.out" 2> "$t/e.err"; test $? -eq 1; } && test ! -s "$t/e.out" && grep -qE 'config\.json|vocab\.json|lexicon\.dict|model\.safetensors' "$t/e.err"
```

Heavy: yes

## Log

- 2026-12-15 — created by planner
- 2026-12-15 — revised by planner for the owner correction "zenz は記録を流用、測り直しは最小限で": the full zenz `--compare eval/baseline/own-x86_64-xsmall-hold1.txt` in Verify and AC1 is replaced by a reduced `--hold 1` args check; the reduced zenz `--compare` stays.
- 2026-12-15 — coder build_T003: `--engine zenz|mitsume` and `--mitsume-assets` in cli.rs (zenz-only `--kernel/--activations/--model/--strong-nats` are usage errors with mitsume; Mitsume canonical `args:` per contract); `MitsumeJudge` in mitsume_judge.rs (char→byte span mapping, margin = (alt0−alt1) as f64 or ∞, fixed/cut refused, convert counter, FNV-1a `result hash` via golden::Fnv1a); lib.rs `run_mitsume` (Mitsume only, quality at 1 thread, `== mitsume ==`, latency passes on fresh Mitsume at `--threads`), Mitsume header; conversion.rs Mitsume AJIMEE caveat; compare.rs accepts `runtime: mitsume` and reruns its args. replay.rs, latency.rs, main.rs unchanged. Tests: crates/eval/tests/mitsume_judge.rs. Finding: two Mitsume runtimes converting concurrently in one process gave different result hashes (parallel cargo tests); the test file serialises model use with a mutex; the command never runs two at once. Baseline eval/baseline/mitsume-v1-nano-x86_64-reduced.txt made with `unshare -rn` by a devShell `cargo build --release` carrying the `.#eval` env values (FLUENTIM_EVAL_* incl. COMMIT `096780a…-dirty`), because the untracked new module is invisible to the git flake until landing; stdout unedited; `--compare` of it identical. Verify (dispatch_driver verify): pass, exit 0. No latency report committed.
- 2026-12-15 — orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  fluentim-eval: re-scoring 2193 calls from a cold cache
  
  fluentim-eval: cold-prefill call 1/2193
  fluentim-eval: cold-prefill call 257/2193
  fluentim-eval: cold-prefill call 513/2193
  fluentim-eval: cold-prefill call 769/2193
  fluentim-eval: cold-prefill call 1025/2193
  fluentim-eval: cold-prefill call 1281/2193
  fluentim-eval: cold-prefill call 1537/2193
  fluentim-eval: cold-prefill call 1793/2193
  fluentim-eval: cold-prefill call 2049/2193
  fluentim-eval: cold-prefill call 2193/2193
  ```
- 2026-12-15 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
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
- 2026-12-15 — orchestrator regression Verify of T002 (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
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
