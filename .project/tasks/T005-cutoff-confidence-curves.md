---
id: T005
title: 切りはなしの確信度を試作して比べる — dev で Mitsume の動作点を決め、文節ごとの周辺確率・1 位と 2 位の差・今の margin の risk-coverage 曲線を印字し、どれがよく分けるかを書く
wave: 3
deps: [T002, T003, T004]
status: done
agent: build_T005
base: f9b84ab1ec29863f23277c2f10bac5dad52715a0
worktree: null
task_branch: null
files:
  - crates/eval/src/cli.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/mitsume_judge.rs
  - crates/eval/src/cutoff.rs
  - crates/eval/tests/cutoff_marginal.rs
  - crates/eval/tests/cutoff_curves.rs
  - eval/baseline/own-x86_64-xsmall-dev-m006.txt
  - eval/baseline/mitsume-v1-nano-dev.txt
  - eval/baseline/mitsume-v1-nano-dev-sweep.txt
  - eval/baseline/mitsume-v1-nano-dev-curves.txt
  - eval/baseline/mitsume-v1-nano-curves.txt
  - eval/baseline/own-x86_64-xsmall-curves.txt
  - eval/baseline/mitsume-v1-nano-curves-reduced.txt
  - docs/evaluation.md
  - docs/m006-mitsume.md
---

# T005 — 切りはなしの確信度を試作して比べる — dev で Mitsume の動作点を決め、文節ごとの周辺確率・1 位と 2 位の差・今の margin の risk-coverage 曲線を印字し、どれがよく分けるかを書く

## Context

The program's cut-off judgment is to be rebuilt on Mitsume's per-segment marginal probabilities (CHARTER correction 2026-12-15; M010 calibrates it). This milestone only prototypes and measures (INTENT scope-in): a per-segment confidence from Mitsume's pruned-DAG `attn_marginal` matched to the best candidate path's segments by (start, end, surface), compared with Mitsume's top-1/top-2 segment score gap and today's zenz margin as risk-coverage (wrong-commit versus hold) curves on the UD GSD test replay (SC3). Unmatched segments get confidence 0 and are counted (E5, held-out); spans are matched in Unicode scalar (char) indices of the reading, not bytes (E6, held-out). This task also fixes Mitsume's replay operating point (E3, owner ruling "保留率をそろえて誤確定を比べる (推奨)"): the gap threshold is chosen on the UD GSD dev split so Mitsume's dev hold rate is not higher than zenz-v3.1-xsmall's dev hold rate at the shipped 2.7 / 1.39 with `hold = 3`; numbers are then reported on test. T003 gave `--engine mitsume` with the gap as `SegmentView.margin`; T001's `Converted.dag` carries `attn_marginal` per DAG edge in char indices. N5: curves appear in the evaluation output only. Read INTENT.md (SC3, E3, E5, E6, N5) and `.project/LESSONS.md` 004.

## Approach

- Owner correction (verbatim, 2026-12-15): "推論を使い回す形に直して". Within one evaluation process, inference results are shared across threshold grid points and across the confidences of the same engine, so an extra grid point costs judgment and bookkeeping, not a fresh inference replay. Every number must stay bit-identical to replaying each grid point from scratch. No data is reduced: full subset, test split, the same grids, the same E3 rule, the same output formats.
- Shared inference, exactness: zenz — wrap the loaded `Engine` (as `&mut dyn Judge`) in a reuse layer keyed on every input of the call: the method (`judge` / `judge_spelled` / `draft`), `left_context` (the committed left text), `reading`, `fixed`, `right_context`, `detect`, `cut` and the `spellings`; a hit returns a clone of the stored `Response`. Mitsume — reuse below the confidence mapping, at the `Mitsume::convert` call: key `(context, reading, k)`, exactly the inputs of the inference call (the quality instance is fixed at 1 thread); the stored value is the `Converted`, and `MitsumeJudge` maps it to `SegmentView`s per request and per confidence (`gap` or `marginal`) every time, so both Mitsume curves share one set of convert calls. A request whose left context or reading differs (for example after a different flush at another grid point) is a miss and runs real inference; a wrong flush can never be answered from another context's result. Coder owns the data structures (owned-key `HashMap`, a hash of the key plus full-key equality, …) as long as equality is on the full key, never on a hash alone.
- Shared inference, loop and memory bound: replay line by line — for each typed line, run that line for every (confidence, grid point) of the engine with a fresh `InputMachine` per run, accumulate each curve point's `typing::Totals` in line order, then clear the cache before the next line. The cache therefore holds at most the distinct judgments of one line across all grid points and confidences (per-line scope); document this bound in `docs/evaluation.md`. Totals per point must equal a per-point full replay (the same lines in the same order). Report reuse on stderr only (for example `fluentim-eval: curves: <n> inference calls, <h> reused`), never on stdout.
- Shared inference, what it must not touch: the main quality pass (`quality_sections`) runs exactly as without `--curves`, on the real judge, and its derived lines — zenz `== golden ==` (take or switch off the score log before the curves replays), Mitsume `== mitsume ==` (`convert calls`, `result hash`: take the counters before the curves replays, or count only main-pass calls) and `== distributions ==` — are byte-identical to the same run without `--curves`. Latency passes keep loading a fresh engine per pass and call `latency::pass` on it directly, never through the reuse layer, so latency times real inference (`crates/eval/src/latency.rs` is not in this task's files and stays unchanged). Curves reports are committed with `--latency-passes 0`; resident memory stays in the measured `== latency ==` section (LESSONS 004).
- Shared inference, tests: the curves code exposes a way to run the same curve replay with and without reuse (for example a `reuse: bool` argument on the library function the CLI calls with `true`), so `crates/eval/tests/cutoff_curves.rs` can prove equality. If the equality test shows that Mitsume's or zenz's result for a call depends on the earlier call history (reuse changes the call sequence the engine sees), stop with NEEDS-ORCHESTRATOR and the failing case; never commit curves from a path that differs from fresh replays.
- Expected cost: each `--curves` run costs its main quality pass plus about one typing replay of inference for all curves of the engine (zenz `margin`; Mitsume `gap` and `marginal` together), plus the requests that become distinct when grid points flush differently (counted on stderr), plus judgment and bookkeeping per grid point. Exact wall time comes from the T001/T003 measurements; record the real wall time and the stderr reuse counts of each committed full run in this task's Log.
- Operating point (E3), one dev process: run zenz on the dev split at the IME defaults (`--subset full --typing-split dev --latency-passes 0`) → `eval/baseline/own-x86_64-xsmall-dev-m006.txt`. Run Mitsume once on dev with `--curves` (`--engine mitsume --subset full --typing-split dev --latency-passes 0 --curves`, default `--threshold-nats`) → `eval/baseline/mitsume-v1-nano-dev-curves.txt`; its `gap` lines are the dev sweep, computed with the shared inference. The `gap` grid is one fixed grid in code used for dev and test (so the test curve includes the operating point); it includes 0, and since extra points are cheap it should be fine near the crossing. It is fixed before any test-split run: you may refine it and rerun the dev curves after seeing dev, never after seeing test. `eval/baseline/mitsume-v1-nano-dev-sweep.txt`: first line the zenz dev reference, then one line per gap grid point (`threshold-nats <x>: wrong-commit rate <a>%, hold rate <b>%, keystrokes until flush mean <m>, feasible: yes|no`, numbers copied exactly from the `gap <x>:` line of the dev curves file), last line the contract's `chosen:` line. Choose the largest grid threshold whose dev hold rate is not higher than zenz's dev hold rate (the closest from below: "保留率をそろえて"). Commit the chosen point's dev report (`--engine mitsume --subset full --typing-split dev --latency-passes 0 --threshold-nats <x>`, no `--curves`) as `eval/baseline/mitsume-v1-nano-dev.txt`; its `wrong-commit rate:` and `hold rate:` must equal the dev curves file's `gap <x>:` line (a full-data check of exact reuse). If no grid point is feasible (even threshold 0 holds more than zenz, i.e. the `hold = 3` rule alone holds more on Mitsume's segmentation), stop with NEEDS-ORCHESTRATOR and the table; never pick a test-split threshold.
- Marginal confidence (`crates/eval/src/cutoff.rs`): for each segment of candidate 0, find a DAG edge with equal start, equal end (char indices) and equal surface; its `attn_marginal` (as f64) is the segment's confidence; when none matches, confidence 0 and the segment counts as unmatched (E5). Never compare byte offsets or slice by them (E6). If several DAG edges match, use the first in DAG order and document it. `fused_marginals` stays out of the curves (INTENT names `attn_marginal`); note in the outcome report that the Rust API also exposes `Conversion::fused_marginals()` (evidence for M008's marginal-exposure question).
- `--curves` (both engines): a `== curves ==` section printed after the quality sections and before `== mitsume ==`/`== golden ==`, with one curve point per grid value for each confidence of the engine (typing replay only, same `InputConfig` apart from the threshold), computed with the shared inference above: zenz → `margin` over a nats grid that includes 2.7; Mitsume → `gap` over the fixed gap grid (which contains the chosen threshold), and `marginal` over a probability grid of values strictly greater than 0 and at most 1 (so an unmatched segment's confidence 0 is always held, E5). Grids are fixed in code and documented. In marginal mode the Mitsume judgment sets `SegmentView.margin` to the segment's marginal confidence and the threshold is the grid value; nothing else in the Judge mapping changes. `--curves` is accepted with `--typing-split dev`. The section is compared (`--compare`), so it must be deterministic; nothing timed.
- "Which separates better" (SC3): compare the curves at equal hold rate — for example wrong-commit rate interpolated linearly between grid points at the zenz operating hold rate and at a few other hold rates both curves reach, plus whether one curve lies below the other throughout. Choose one rule, document it in `docs/m006-mitsume.md`, apply it to all three curves, and state the result plainly, including when the marginal is not better. Say that gap and marginal are two confidences on the same engine (Mitsume) while margin is on zenz, so margin-versus-Mitsume differences mix engine and confidence.
- Commit, each stdout unedited and run with networking disabled: `eval/baseline/mitsume-v1-nano-curves.txt` (Mitsume, full, test, chosen threshold, `--curves`, latency 0), `eval/baseline/own-x86_64-xsmall-curves.txt` (zenz, full, test, defaults, `--curves`, latency 0), and `eval/baseline/mitsume-v1-nano-curves-reduced.txt` (Mitsume, reduced, chosen threshold, `--curves`, latency 0; Verify's fast `--compare`). In each test curves report the curve line at the run's own threshold (`gap <x>` for Mitsume, `margin 2.7` for zenz) must repeat the `== typing ==` `hold rate:` and `wrong-commit rate:` of the same report (main pass, no reuse). Run each full report once.
- `docs/m006-mitsume.md`: add the operating-point section (grid, zenz dev reference, chosen threshold, file names including `mitsume-v1-nano-dev-curves.txt`) and the curves section (both tables or a pointer to the files, the comparison rule, the statement, the unmatched counts). Quote the owner correction and say in one sentence that curve points share inference within one run and equal fresh replays. `docs/evaluation.md`: document `--curves`, the `== curves ==` lines, the marginal matching rule, the shared inference (key, per-line scope, latency passes never reuse) and the new files. No aarch64/qemu text (SC7). No latency measurement here.
- `--curves` output format (both engines): ` --curves` is the last token of `args:` (after ` --typing-split dev` when present). The `== curves ==` section comes after `== distributions ==` and before `== mitsume ==` (Mitsume) or `== golden ==` (zenz). One line per grid point, grid ascending, curves in the order `margin` (zenz) or `gap` then `marginal` (Mitsume): `<confidence> <threshold>: hold rate <x>%, wrong-commit rate <y>%, keystrokes until flush mean <m>, implicit flushes <n>`, and for `marginal` lines followed by `, unmatched <u>/<s>` (segments without a matching DAG edge / segments judged in that replay). `<threshold>` is formatted with `{:?}` like the thresholds in `args:` (so `gap <x>` uses the same text as `--threshold-nats <x>`). Percentages two decimals, keystrokes three, as in `== typing ==`.
- Matching function: `pub fn match_marginals(segments: &[fluentim_eval::mitsume::MitsumeSegment], dag: &[fluentim_eval::mitsume::DagEdge]) -> (Vec<f64>, usize)` in `fluentim_eval::cutoff` returns one confidence per segment in order (the first DAG edge with equal start, end and surface, by char index, gives its `attn_marginal`; otherwise 0.0) and the number of unmatched segments; the E5/E6 tests call it.

## Interface contract

- Mitsume bundle and test variable: flake output `packages.x86_64-linux.mitsume-v1-nano` is a store directory holding exactly `config.json`, `vocab.json`, `lexicon.dict` and `model.safetensors` of `sizumita/mitsume-v1-nano` at the pinned 40-hex revision, each from a fixed-output fetch and unmodified (no `english.dat`); `nix/mitsume.nix` holds the pins (engine commit as 40 hex, engine source hash, model revision as 40 hex, one hash per file); `.#eval` is fluentim-eval built with Mitsume and contains `bin/fluentim-eval` and `bin/fluentim-mitsume-probe`. The environment variable `FLUENTIM_TEST_MITSUME` names the bundle directory (`$(nix build .#mitsume-v1-nano --no-link --print-out-paths)`); a test that needs the model panics with a message naming the variable when it is unset.
- Module `fluentim_eval::mitsume` (file `crates/eval/src/mitsume.rs`): `pub fn default_bundle_dir() -> Option<std::path::PathBuf>` (the bundle path baked into `.#eval`, `None` in other builds); `pub fn engine_commit() -> &'static str` and `pub fn model_revision() -> &'static str` (the baked 40-hex pins, `"unknown"` in other builds); `pub fn cpu_features() -> Vec<&'static str>` (the ggml CPU features compiled in and available on this CPU, lowercase, fixed order, e.g. `["avx", "avx2", "f16c", "fma"]`); `pub struct Mitsume` (`Send`) with `pub fn open(dir: &std::path::Path, threads: usize) -> anyhow::Result<Mitsume>` (CPU only, exactly `threads` ggml threads, `threads == 0` is an error, an error when `MITSUME_GGML_THREADS` is set, a missing file is an error naming it), `pub fn backend(&self) -> String` (`GgmlRuntime::backend_summary()`) and `pub fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted>` (`reading` in hiragana as the IME composes it, `context` the committed left text, may be empty); `pub struct Converted { pub candidates: Vec<(String, f32)>, pub segments: Vec<MitsumeSegment>, pub dag: Vec<DagEdge> }` (up to `k` whole-reading candidates best first with scores; the segments of candidate 0 in reading order; every pruned-DAG edge in stored order, empty when none); `pub struct MitsumeSegment { pub start: usize, pub end: usize, pub surface: String, pub alternatives: Vec<(String, f32)> }` (`start`/`end` in Unicode scalar (char) indices of `reading`; `surface` the segment's text in candidate 0; `alternatives` the segment's full-span candidates from `Engine::segment_candidates` with the neighbouring segments as they are, best first with scores, excluding partial candidates and candidates with an empty path); `pub struct DagEdge { pub start: usize, pub end: usize, pub surface: String, pub marginal: f32, pub attn_marginal: f32 }` (reading span in char indices and surface from `Conversion::edge_info`, values from `PrunedDag.marginals` / `attn_marginals`). All three structs derive Clone, Debug, PartialEq. Determinism: for one bundle and `threads == 1`, two freshly opened `Mitsume` values given the same sequence of `convert` calls return equal `Converted` values (scores compared by bits).
- Mitsume CLI and report: `--engine zenz|mitsume` (default `zenz`; zenz `args:` and reports unchanged); `--mitsume-assets <dir>` (default `mitsume::default_bundle_dir()`, not in `args:`); with `--engine mitsume`, `--threshold-nats <x>` is the segment gap threshold (default the IME's `threshold_nats`) and `--kernel`, `--activations`, `--model`, `--strong-nats` are usage errors (exit 2). Mitsume canonical `args:`: `--engine mitsume --subset <s> --seed <n> --threads <t> --latency-passes <l> --threshold-nats <x>` (`x` formatted with `{:?}` like the zenz thresholds), then ` --hold <h>` when `h != 3`, then ` --typing-split dev` for the dev split. Mitsume report: header lines in the zenz order with `feature path: <cpu_features joined by +>`, `runtime: mitsume`, `model: mitsume-v1-nano`, then `mitsume engine: <40-hex>`, `mitsume model revision: <40-hex>`, `mitsume backend: <backend()>`, then `seed:`, `subset:`, `args:`; sections `== data ==`, `== typing ==` (the zenz lines without `length-bound holds:`), `== conversion ==`, `== distributions ==` (margin = gap), `== mitsume ==` with exactly the lines `convert calls: <n>`, `english.dat: not used`, `quality threads: 1`, `result hash: <16 lowercase hex>`, then `== latency ==` last when latency passes run (the zenz format: passes, threads, cpus, judgments, judgment p50, judgment p95, per-pass p95, peak resident memory). The quality passes run Mitsume at 1 thread and the latency passes at `--threads`; everything after the header before `== latency ==` is byte-identical between runs with the same `args:`.
- `pub struct MitsumeJudge` in `fluentim_eval::mitsume_judge` (file `crates/eval/src/mitsume_judge.rs`): `pub fn new(engine: Mitsume) -> MitsumeJudge`; implements `fluentim_rule::Judge`; `pub fn take_calls(&mut self) -> u64` (convert calls since the last take); `pub fn hasher(&self) -> u64` (the running `result hash` state). Each `judge`/`judge_spelled` converts `Request.reading` after `Request.left_context` with `k = 10` and returns one `SegmentView` per Mitsume segment of candidate 0, in order: `start`/`end` byte offsets of the segment's char span in `Request.reading`; `reading` that slice; `surface` the segment surface; `margin` = alternatives[0].score − alternatives[1].score as f64 (`f64::INFINITY` when fewer than two alternatives); `agree: true`; `homophone_gap: f64::INFINITY`; `unknown: false`; `candidates` one `SpanCandidate` per alternative over the segment's byte span; `unconstrained_differs: None`. `Response.length_bound` false, `draft` the segments as `SpanCandidate`s, `fallback_used` false, `memo` false; `draft(reading)` returns candidate 0's segments the same way. With the IME's `RuleConfig`, only the Threshold condition (margin < `threshold_nats`) and `hold` can hold a Mitsume segment.
- Operating point record: `eval/baseline/mitsume-v1-nano-dev-sweep.txt` ends with exactly one line `chosen: threshold-nats <x> (dev hold rate <a>% <= zenz dev hold rate <b>%)`, `<x>` formatted as in `args:`; the Mitsume test reports run at `--threshold-nats <x>`.

## Intent coverage

- SC3

## Acceptance criteria

1. (SC3) The evaluation command with `--curves` prints, on the UD GSD test replay, a `margin` curve for zenz and `gap` and `marginal` curves for Mitsume in `== curves ==`, each `marginal` line with its unmatched count; `eval/baseline/mitsume-v1-nano-curves.txt` and `eval/baseline/own-x86_64-xsmall-curves.txt` hold them (full subset, test split, chosen threshold and IME defaults), and `docs/m006-mitsume.md` states, by a documented rule applied to all three curves, which confidence separates correct from wrong flushes better.
2. (E5, held-out) `crates/eval/tests/cutoff_marginal.rs::e5_unmatched_segment_gets_zero_and_is_counted` pins the ruling "A segment whose marginal cannot be matched to an edge of the candidate path (no edge with the same start, end and surface) gets confidence 0 (always held) and is counted; the count is printed with the curve": a segment with no DAG edge of equal start, end and surface (cases: different surface, shifted end, empty DAG) gets 0.0 and raises the unmatched count, and with a marginal grid threshold the replay holds it.
3. (E6, held-out) `crates/eval/tests/cutoff_marginal.rs::e6_spans_are_char_indices` pins the ruling "Segment start/end are matched in Unicode scalar values (Rust `char` indices) of the reading, not bytes": on a reading of multibyte kana, a DAG edge whose char span equals the segment's matches, and one whose numbers equal the segment's byte offsets does not.
4. (E3) `eval/baseline/own-x86_64-xsmall-dev-m006.txt` is the zenz dev report at the IME defaults; `eval/baseline/mitsume-v1-nano-dev-curves.txt` is the one Mitsume dev `--curves` run whose `gap` lines are the sweep; `mitsume-v1-nano-dev-sweep.txt` lists the grid with numbers copied from those lines and ends with the `chosen:` line; the chosen threshold is the largest grid value whose dev hold rate (in `mitsume-v1-nano-dev.txt`, equal to the dev curves `gap <x>` line) is not higher than zenz's; the test curves report runs at it.
5. `--compare eval/baseline/mitsume-v1-nano-curves-reduced.txt` prints `compare: identical`; reports without `--curves` are unchanged (`--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` and `eval/baseline/own-x86_64-xsmall-reduced.txt` identical); `crates/eval/tests/cutoff_curves.rs` pins the section's line format and the `args:` suffix.
6. (Owner correction "推論を使い回す形に直して") Within one run, curve points share inference across grid points and across the confidences of one engine, and the result is bit-identical to replaying each grid point from scratch: `crates/eval/tests/cutoff_curves.rs::reuse_equals_fresh_replays_margin`, `::reuse_equals_fresh_replays_gap` and `::reuse_equals_fresh_replays_marginal` run, on the smoke subset, every grid point of that confidence with and without reuse and assert equal curve lines and equal per-point totals; `::reuse_key_covers_every_input` shows with a fake judge that requests differing only in the committed left context (and, separately, in reading, `fixed`, `right_context`, `detect`, `cut` or spellings; for Mitsume in `context`, `reading` or `k`) each reach real inference and get their own result, while an identical request is reused. In the committed test curves reports the `gap <x>` (Mitsume) and `margin 2.7` (zenz) lines repeat the report's own `== typing ==` hold and wrong-commit rates, and the dev report at `<x>` matches the dev curves `gap <x>` line. The cache is per line (cleared after each typed line) and that bound is documented in `docs/evaluation.md`.
7. `--curves` changes nothing else and never feeds latency: `crates/eval/tests/cutoff_curves.rs::curves_leave_other_sections_unchanged` shows on the smoke subset, for both engines, that a report with `--curves` equals the same run without it on every line except `args:` and the `== curves ==` section (so `== golden ==`, `== mitsume ==` `convert calls`/`result hash` and `== distributions ==` come from the main pass only); `::latency_pass_never_reuses` shows that after a curves replay on a counting fake judge, `latency::pass` on that judge makes one real inner call per judgment it times; `run` still opens a fresh engine per latency pass and passes it to `latency::pass` without the reuse layer. The text "take hours" does not appear in this task's docs.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && test -f crates/eval/tests/cutoff_marginal.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test cutoff_marginal --test cutoff_curves && for f in reuse_equals_fresh_replays_margin reuse_equals_fresh_replays_gap reuse_equals_fresh_replays_marginal reuse_key_covers_every_input curves_leave_other_sections_unchanged latency_pass_never_reuses; do grep -q "fn $f\b" crates/eval/tests/cutoff_curves.rs || { echo "cutoff_curves.rs lacks $f"; exit 1; }; done && grep -q 'fn e5_unmatched_segment_gets_zero_and_is_counted' crates/eval/tests/cutoff_marginal.rs && grep -q 'fn e6_spans_are_char_indices' crates/eval/tests/cutoff_marginal.rs && ev=$(nix build .#eval --no-link --print-out-paths) && x=$(grep -E '^chosen: threshold-nats [0-9.]+ \(dev hold rate [0-9.]+% <= zenz dev hold rate [0-9.]+%\)$' eval/baseline/mitsume-v1-nano-dev-sweep.txt | sed -E 's/^chosen: threshold-nats ([0-9.]+) .*/\1/') && test -n "$x" && test "$(grep -c '^chosen: ' eval/baseline/mitsume-v1-nano-dev-sweep.txt)" -eq 1 && grep -Eq "^args: --engine mitsume --subset full .*--threshold-nats $x --typing-split dev$" eval/baseline/mitsume-v1-nano-dev.txt && grep -Eq '^args: .*--threshold-nats 2\.7 --strong-nats 1\.39 --typing-split dev$' eval/baseline/own-x86_64-xsmall-dev-m006.txt && dc=eval/baseline/mitsume-v1-nano-dev-curves.txt && grep -Eq '^args: --engine mitsume --subset full .*--typing-split dev --curves$' "$dc" && grep -qF "gap $x: " "$dc" && hd=$(grep -m1 '^hold rate: ' eval/baseline/mitsume-v1-nano-dev.txt | sed -E 's/^hold rate: ([0-9.]+)%$/\1/') && wd=$(grep -m1 '^wrong-commit rate: ' eval/baseline/mitsume-v1-nano-dev.txt | sed -E 's/^wrong-commit rate: ([0-9.]+)%$/\1/') && test -n "$hd" && test -n "$wd" && grep -qF "gap $x: hold rate $hd%, wrong-commit rate $wd%," "$dc" && grep -F "threshold-nats $x: " eval/baseline/mitsume-v1-nano-dev-sweep.txt | grep -qF "hold rate $hd%" && grep -Eq "^args: --engine mitsume --subset full .*--threshold-nats $x --curves$" eval/baseline/mitsume-v1-nano-curves.txt && grep -Eq '^args: .*--threshold-nats 2\.7 --strong-nats 1\.39 --curves$' eval/baseline/own-x86_64-xsmall-curves.txt && for f in eval/baseline/mitsume-v1-nano-curves.txt eval/baseline/own-x86_64-xsmall-curves.txt; do grep -qx '== curves ==' "$f" || exit 1; done && grep -Eq '^gap [0-9.]+: hold rate [0-9.]+%, wrong-commit rate [0-9.]+%, keystrokes until flush mean [0-9.]+, implicit flushes [0-9]+$' eval/baseline/mitsume-v1-nano-curves.txt && grep -Eq '^marginal [0-9.]+: hold rate [0-9.]+%, wrong-commit rate [0-9.]+%, keystrokes until flush mean [0-9.]+, implicit flushes [0-9]+, unmatched [0-9]+/[0-9]+$' eval/baseline/mitsume-v1-nano-curves.txt && grep -Eq '^margin [0-9.]+: hold rate [0-9.]+%, wrong-commit rate [0-9.]+%, keystrokes until flush mean [0-9.]+, implicit flushes [0-9]+$' eval/baseline/own-x86_64-xsmall-curves.txt && ! grep -Eq '^marginal 0(\.0+)?:' eval/baseline/mitsume-v1-nano-curves.txt && for pair in "eval/baseline/mitsume-v1-nano-curves.txt|gap $x" 'eval/baseline/own-x86_64-xsmall-curves.txt|margin 2.7'; do f=${pair%%|*}; c=${pair#*|}; h=$(grep -m1 '^hold rate: ' "$f" | sed -E 's/^hold rate: ([0-9.]+)%$/\1/') && w=$(grep -m1 '^wrong-commit rate: ' "$f" | sed -E 's/^wrong-commit rate: ([0-9.]+)%$/\1/') && test -n "$h" && grep -qF "$c: hold rate $h%, wrong-commit rate $w%," "$f" || { echo "$f: $c line differs from the main pass"; exit 1; }; done && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-curves-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && grep -qF -- '--curves' docs/evaluation.md && grep -qF 'mitsume-v1-nano-curves.txt' docs/m006-mitsume.md && grep -qF 'mitsume-v1-nano-dev-sweep.txt' docs/m006-mitsume.md && grep -qF 'mitsume-v1-nano-dev-curves.txt' docs/m006-mitsume.md && grep -qF '推論を使い回す形に直して' docs/m006-mitsume.md && ! grep -qiE 'take hours|数時間' docs/evaluation.md docs/m006-mitsume.md && ! grep -rqiE 'aarch64|qemu' docs/
```

Heavy: yes

## Log

- 2026-12-15 — created by planner
- 2026-12-15 — revised by planner for the owner correction "推論を使い回す形に直して": shared inference across grid points and confidences (bit-identical to fresh replays, per-line cache, latency never reuses); the Mitsume dev sweep is one `--curves` run on dev (`eval/baseline/mitsume-v1-nano-dev-curves.txt`).
- 2026-12-16 — coder build_T005: `--curves` flag in cli.rs (no value, ` --curves` last in `args:`, refused with `--against`); `crates/eval/src/cutoff.rs` (fixed grids MARGIN 0.0…10.0 incl. 2.7 / GAP 0.0…10.0 incl. 0 and 2.0 / MARGINAL 0.05…1.0; `match_marginals`; `JudgeCache` keyed on method+left_context+reading+fixed+right_context+detect+cut+spellings, `ConvertCache` keyed on (context, reading, k), full-key HashMap equality; line-by-line replay over all (confidence, grid) points, cache cleared per line; `reuse: false` = per-point full replay; reuse counts on stderr only); mitsume_judge.rs (`Converter` trait, `MitsumeConfidence::{Gap,Marginal}`, `ConvertJudge`, `engine_mut`; MitsumeJudge mapping unchanged); lib.rs (`zenz_body`/`mitsume_body`: quality pass unchanged, score log taken and switched off / convert calls+hash taken before curves; latency passes still fresh engine → `latency::pass`, no reuse layer); compare.rs doc; docs/evaluation.md (`--curves`, line format, matching rule, shared inference, per-line bound, files); docs/m006-mitsume.md (operating point, curves, comparison rule, result, fused_marginals note). Tests: cutoff_marginal.rs (E5, E6), cutoff_curves.rs (8 tests incl. the six named). The test process has no evaluation data dir, so the "smoke subset" tests use a fixed smoke-sized fixture (3 typed lines, 2 AJIMEE, 2 Mozc) built with the corpus code on the real zenz and Mitsume; reuse==fresh passed for margin, gap and marginal (no call-history dependence found). Grids were fixed in code before any run; a reduced test-split `--curves` timing check (19 s) ran before the dev runs, and no grid was changed afterwards.
- 2026-12-16 — coder runs (`.#eval` built from a throwaway clone of base f9b84ab plus these changes, header `commit: f9b84ab…-dirty`; all `unshare -rn`, `--latency-passes 0`, no latency measured; some runs overlapped on the host, so wall times include contention): zenz dev → own-x86_64-xsmall-dev-m006.txt (wall 1184 s; hold 69.39%, wrong 6.19%); Mitsume dev `--curves` → mitsume-v1-nano-dev-curves.txt (wall 948 s; stderr `curves: 45347 inference calls, 411206 reused`); chosen `gap` 2.0 (dev hold 63.82% <= 69.39%; 2.25 gives 70.41%) → mitsume-v1-nano-dev-sweep.txt; Mitsume dev at 2.0 → mitsume-v1-nano-dev.txt (wall 934 s; 2.84% / 63.82% = dev curves `gap 2.0`); Mitsume test 2.0 `--curves` → mitsume-v1-nano-curves.txt (wall 1758 s; `curves: 51554 inference calls, 462709 reused`; `gap 2.0` = main pass 71.64% / 1.81%); zenz test `--curves` → own-x86_64-xsmall-curves.txt (wall 2692 s; `curves: 24227 inference calls, 174782 reused`; `margin 2.7` = main pass 72.62% / 6.83%); Mitsume reduced 2.0 `--curves` → mitsume-v1-nano-curves-reduced.txt (wall 282 s; `curves: 2027 inference calls, 19642 reused`). `marginal` unmatched 0 at every point. Result by rule W(H) = min wrong-commit over points with hold <= H, at H 70 / 72.62 / 80 / 90 %: margin 6.78/6.78/6.20/6.20, gap 1.85/1.81/1.67/1.14, marginal 2.84/2.72/2.53/1.47 — gap separates best; marginal is worse than gap on the same engine.
- 2026-12-16 — coder Verify (dispatch_driver verify): exit 0, cutoff_curves 7/7 and cutoff_marginal 2/2 passed, the three `--compare` runs identical. Not evidence; landing reruns it.
- 2026-12-15 — orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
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
- 2026-12-15 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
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
- 2026-12-15 — orchestrator regression Verify of T002 (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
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
- 2026-12-15 — orchestrator regression Verify of T003 (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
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
- 2026-12-15 — orchestrator regression Verify of T004 (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
     --> crates/engine/src/english.rs:188:15
      |
  188 | pub(crate) fn has_bundled_part(text: &str) -> bool {
      |               ^^^^^^^^^^^^^^^^
  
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
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
       Running tests/subset.rs (target/debug/deps/subset-4a0a324e7e36c8b4)
  ```
