# Review — wave 3, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: reconstructed product. Review sidecar at review base `ca7365c8f97de222b5973eb5ab79995263eb1ef7`; each task judged from its isolated landing patch (`git show commit^..commit`) plus the orchestrator's recorded isolated Verify (`verify.json`, exit 0, with regression reruns of T001–T004, all exit 0). No task Verify or project Verify was re-run.

## T005 — 切りはなしの確信度を試作して比べる — dev で Mitsume の動作点を決め、文節ごとの周辺確率・1 位と 2 位の差・今の margin の risk-coverage 曲線を印字し、どれがよく分けるかを書く: pass

Provenance: task `base` f9b84ab1ec29863f23277c2f10bac5dad52715a0; landing commit 2d43bacd37d61b4ceebe11ad702c54a2ab5ec623, parent = f9b84ab1… (matches). Recorded Verify `/home/yuta/Documents/fluentim/.git/gsd-path/dispatch/gsd-path-M006/T005/manual-2026-12-15T162723+0000/verify.json`: exit 0; `cutoff_curves` 7 passed (incl. the six named tests and `curves_flag_args_suffix_and_line_format`), `cutoff_marginal` 2 passed; regressions T001–T004 exit 0.

- ✅ T005/AC1 — `eval/baseline/mitsume-v1-nano-curves.txt` (args `--engine mitsume --subset full … --threshold-nats 2.0 --curves`, `corpus: ud-gsd test, lines: 328`) holds 20 `gap` and 14 `marginal` lines, each `marginal` line with `, unmatched 0/<s>`; `eval/baseline/own-x86_64-xsmall-curves.txt` (`--threshold-nats 2.7 --strong-nats 1.39 --curves`, test) holds 14 `margin` lines. `docs/m006-mitsume.md` 「比べ方の決まり」 documents W(H) = min wrong-commit over points with hold ≤ H at H = 70 / 72.62 / 80 / 90 %, applied to all three curves; I recomputed W(H) from the committed lines and every table value matches (margin 6.78/6.78/6.20/6.20, gap 1.85/1.81/1.67/1.14, marginal 2.84/2.72/2.53/1.47); 「結論」 states gap separates best and that marginal is worse than gap, and that margin-vs-Mitsume mixes engine and confidence.
- ✅ T005/AC2 — `crates/eval/tests/cutoff_marginal.rs::e5_unmatched_segment_gets_zero_and_is_counted` covers different surface, shifted end, empty DAG (0.0 and count), first-in-DAG-order duplicate, `ConvertJudge` margin 0.0 with `(unmatched, segments) = (1, 3)`, `HoldReason::Threshold` at every `MARGINAL_GRID` value, and `, unmatched 1/3` on the curve line; recorded Verify: `test e5_unmatched_segment_gets_zero_and_is_counted ... ok`.
- ✅ T005/AC3 — `cutoff_marginal.rs::e6_spans_are_char_indices`: on `きょうは` (12 bytes) char-span edges match, byte-offset edges give `(vec![0.0, 0.0], 2)`, and the judge view's byte span is (9, 12); `crates/eval/src/cutoff.rs` `match_marginals` compares `start`/`end`/`surface` only (no byte slicing); recorded Verify: `test e6_spans_are_char_indices ... ok`.
- ✅ T005/AC4 — `own-x86_64-xsmall-dev-m006.txt` args end `--threshold-nats 2.7 --strong-nats 1.39 --typing-split dev` (hold 69.39 %); `mitsume-v1-nano-dev-curves.txt` args end `--typing-split dev --curves`; every `threshold-nats <x>` line of `mitsume-v1-nano-dev-sweep.txt` equals the dev curves `gap <x>` line (checked all 20); last line `chosen: threshold-nats 2.0 (dev hold rate 63.82% <= zenz dev hold rate 69.39%)`; 2.0 is the largest feasible grid value (2.25 → 70.41 %); `mitsume-v1-nano-dev.txt` (`--threshold-nats 2.0 --typing-split dev`) has hold 63.82 % / wrong 2.84 % = dev curves `gap 2.0`; test curves report runs at 2.0.
- ✅ T005/AC5 — recorded Verify ran `--compare` on `mitsume-v1-nano-curves-reduced.txt`, `mitsume-v1-nano-x86_64-reduced.txt` and `own-x86_64-xsmall-reduced.txt`, each grepped for `compare: identical` (exit 0); `cutoff_curves.rs::curves_flag_args_suffix_and_line_format` pins ` --curves` last in `args:` (also after ` --typing-split dev`), round-trip parsing, `--curves=1` rejected, the curve-line format and the `== curves ==` render.
- ✅ T005/AC6 — `cutoff_curves.rs::reuse_equals_fresh_replays_{margin,gap,marginal}` assert equal curve lines and per-point totals for every grid point with and without reuse, and `calls + reused == fresh calls`; `::reuse_key_covers_every_input` varies left context, reading, fixed, right_context, detect, cut, spellings, method (and Mitsume context/reading/k) and checks real inference plus own result, identical requests reused (all ok in recorded Verify). `cutoff.rs` keys `JudgeKey`/`(String, String, usize)` with full-key `HashMap` equality, cache cleared after each line. Committed: Mitsume test `gap 2.0` = main 71.64 % / 1.81 %, zenz `margin 2.7` = main 72.62 % / 6.83 % (Verify loop), dev report = dev curves `gap 2.0`. Per-line bound documented in `docs/evaluation.md` 「推論の使い回し」.
- ✅ T005/AC7 — `cutoff_curves.rs::curves_leave_other_sections_unchanged` (both engines: sections equal to the run without `--curves` except `args:` and `== curves ==`) and `::latency_pass_never_reuses` passed; `lib.rs` `zenz_body` takes/switches off the score log before curves, `mitsume_body` takes `convert calls`/hash before curves; the latency loops still open a fresh engine and call `latency::pass` directly (unchanged in diff); Verify's `! grep -qiE 'take hours|数時間'` passed.
- ✅ T005/IF1 — consumes the T001 bundle/`FLUENTIM_TEST_MITSUME` contract unchanged (tests run with it set in the recorded Verify); `.#eval` built and used.
- ✅ T005/IF2 — `fluentim_eval::mitsume` types (`Converted`, `MitsumeSegment`, `DagEdge`) used as contracted; `crates/eval/src/mitsume.rs` not touched.
- ✅ T005/IF3 — Mitsume CLI/report contract preserved: `canonical_args` only appends ` --curves` after hold/split; `mitsume-v1-nano-x86_64-reduced.txt` `--compare` identical (no `--curves` reports unchanged).
- ✅ T005/IF4 — `MitsumeJudge` mapping unchanged: `segment_views` delegates to `segment_views_by(.., Gap)` with the same gap/INFINITY rule; request checks factored into `check_request` with identical conditions; `take_calls`/`hasher` unchanged; `engine_mut` added.
- ✅ T005/IF5 — `mitsume-v1-nano-dev-sweep.txt` ends with exactly one `chosen:` line in the contracted form (Verify `grep -c '^chosen: '` = 1); test reports run at `--threshold-nats 2.0`.

Warnings (non-blocking):
- AC6/AC7 say "on the smoke subset"; the tests use a smoke-sized fixture (3 typed lines, 2 AJIMEE, 2 Mozc) built with the corpus code on the real zenz and Mitsume, because the test process has no evaluation data directory (task Log). The full-data cross-checks (dev report = dev curves `gap 2.0`; test main pass = own-threshold curve line, both engines) cover exactness on real data. The criterion wording should be tightened.

Contract violations (blocking):
- none (changed paths: the 16 declared files plus the task file; task-file diff only touches `status`/`agent`/`base` and appends to Log)

## T006 — mitsume-v1-nano と zenz-v3.1-xsmall を同じ機械・同じ条件で比べて結果を書く — 静かな機械で Mitsume の遅延とメモリ（zenz は M005 の記録を流用）、--versus で指標ごとの判定（許容幅 0）、数字の出所、M008 に要る証拠、評価の文書と帰属表示: pass

Provenance: task `base` 7f9bfeece2e546c8d624b4f0c98d05359007c027; landing commit 2d4bc4bcca9366bbe66fdf1b549784e1b30e9dda, parent = 7f9bfee… (matches). Recorded Verify `/home/yuta/Documents/fluentim/.git/gsd-path/dispatch/gsd-path-M006/T006/manual-2026-12-15T204518+0000/verify.json`: exit 0; `versus` 6 passed; regenerated `--versus` output printed and `cmp`-equal to the committed file; regressions T001–T004 exit 0.

- ✅ T006/AC1 — `eval/baseline/own-x86_64-xsmall.txt` is not in the T006 diff (last changed by M005 `0f58828`, 2026-12-13), args `--model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 3 … --threshold-nats 2.7 --strong-nats 1.39`, `judgment p95: 60.46 ms`; `eval/baseline/mitsume-v1-nano-x86_64.txt` args `--engine mitsume --subset full --seed 20261211 --threads 8 --latency-passes 3 --threshold-nats 2.0` (= T005 `chosen:`), `quality threads: 1`, `machine: AMD Ryzen 7 9800X3D 8-Core Processor` equal to the zenz report; Log records the owner's verbatim quiet-host answer (reading a) and the 2026-12-16 05:11–05:17 JST session; `mitsume-v1-nano-versus.txt` lists all ten metrics with both values and is reproduced byte-for-byte by the Verify `cmp`.
- ✅ T006/AC2 — `docs/m006-mitsume.md` 「結果」 table lists all ten metrics with both values, `not worse: yes` each (matching the versus file) and a source column naming both report files; author-published numbers (90.0 %, 76.43 %, p50 8.1 ms) sit in a separate 「作者の公表値（測った数ではありません）」 table citing the owner memo; states zenz quality/latency/memory come from M005 `own-x86_64-xsmall.txt` (commit `0f58828`, 2026-12-13, quiet host) and Mitsume latency from the 2026-12-16 session; 「M008 に要る証拠」 table covers engine latency, memory, determinism, marginal exposure with measured/not-measured columns; hold and curves sections kept. Verify's per-metric verdict grep and keyword greps passed.
- ✅ T006/AC3 — `crates/eval/tests/versus.rs` (6 tests ok): order/format, one-step-worse per metric incl. `wrong-commit rate: mitsume 6.84% vs zenz 6.83%: not worse: no`, equality → yes, missing line and differing subset/seed/split → error, built command exit 0 when worse, 1 on bad report, 2 on extra option; `main.rs` returns `ExitCode::SUCCESS` regardless of verdicts.
- ✅ T006/AC4 — recorded Verify: `unshare -rn … --compare eval/baseline/mitsume-v1-nano-x86_64.txt` → `compare: identical`, `--compare own-x86_64-xsmall-reduced.txt` → identical, no zenz full rerun; `docs/evaluation.md` documents `--engine`, `--mitsume-assets`, `--versus` and the attribution table (Apache-2.0, BSD-3-Clause, Unicode License v3, MIT, `english.dat` not used); `! grep -rqiE 'aarch64|qemu' README.md docs/` passed; diff touches only `crates/eval`, `eval/baseline`, `docs` (no IME default).
- ✅ T006/IF1 — bundle/test variable contract used unchanged (Verify sets `FLUENTIM_TEST_MITSUME`).
- ✅ T006/IF2 — Mitsume report in `mitsume-v1-nano-x86_64.txt` follows the contracted header order (`feature path: avx+avx2+f16c+fma`, `runtime: mitsume`, `model: mitsume-v1-nano`, engine/revision/backend lines, seed, subset, args), `== mitsume ==` lines (`convert calls`, `english.dat: not used`, `quality threads: 1`, `result hash: 6e2b304ff2bdd10d`), `== latency ==` last in zenz format.
- ✅ T006/IF3 — reads the `chosen: threshold-nats 2.0 …` line; the Mitsume test report runs at `--threshold-nats 2.0`.

Warnings (non-blocking):
- none

Contract violations (blocking):
- none (changed paths: the 9 declared files plus the task file; task-file diff only touches `status`/`agent`/`base` and appends to Log)

## Intent coverage

### SC2 — The committed comparison report produced by the evaluation command shows, for mitsume-v1-nano and zenz-v3.1-xsmall on the same machine, AJIMEE-Bench accuracy, Mozc regression accuracy, UD GSD replay wrong-commit rate, hold rate and keystrokes until flush, judgment latency p50/p95 and resident memory; Mitsume's replay operating point is the one stated in Edge coverage E3.: pass
- ✅ `eval/baseline/mitsume-v1-nano-versus.txt` (unedited `--versus` output, reproduced by Verify `cmp`) shows `ajimee exact match` 90.76 % vs 73.37 %, `mozc regression accuracy` 78.16 % vs 72.41 % (plus oss/overall), `wrong-commit rate` 1.81 % vs 6.83 %, `hold rate` 71.64 % vs 72.62 %, `keystrokes until flush mean` 16.040 vs 34.425, `judgment p50/p95` 3.25/16.55 vs 12.94/60.46 ms, `peak resident memory` 308 vs 865 MiB; both reports carry the same `machine:` line. E3: Mitsume runs at gap threshold 2.0 with `hold = 3`, chosen on UD GSD dev as the largest grid value with dev hold 63.82 % ≤ zenz dev 69.39 %, reported on test (T005/AC4 evidence). Latency sessions differ (zenz M005, Mitsume 2026-12-16) and the outcome report says so, per the owner correction "zenz は記録を流用、測り直しは最小限で".

### SC3 — The evaluation command prints risk-coverage curves on the UD GSD replay for the per-segment marginal confidence, the top-1/top-2 score gap and today's margin, and the committed report states which separates correct from wrong flushes better.: pass
- ✅ `== curves ==` sections in `mitsume-v1-nano-curves.txt` (`gap`, `marginal`) and `own-x86_64-xsmall-curves.txt` (`margin`), UD GSD test; `docs/m006-mitsume.md` 「結論」: gap separates best, marginal worse than gap, by the documented W(H) rule (values re-derived and matching).
- ✅ E5 (held-out): `cutoff_marginal.rs::e5_unmatched_segment_gets_zero_and_is_counted ... ok` in the recorded T005 Verify; unmatched counts printed on every `marginal` line (`unmatched 0/<s>` throughout the committed curves).
- ✅ E6 (held-out): `cutoff_marginal.rs::e6_spans_are_char_indices ... ok` in the recorded T005 Verify.
- ✅ N5 (dismissed): curves appear only in evaluation output; no IME path changed.

### SC5 — The committed outcome report states for each metric whether mitsume-v1-nano is not worse than zenz-v3.1-xsmall (rule in Edge coverage E4), states the source of every number (measured by the command, or author-published), and names the evidence the M008 NEEDS-USER ruling needs (engine latency, memory, determinism, marginal exposure).: pass
- ✅ `docs/m006-mitsume.md` 「結果」 gives the E4 verdict for all ten metrics with sources; 「M008 に要る証拠」 names engine latency, memory, determinism, marginal exposure, each with what was and was not measured.
- ✅ E4 (criterion SC5): `versus.rs` compares printed values with zero tolerance (`>=` for AJIMEE/Mozc %, `<=` otherwise; equality = not worse), pinned by `tests/versus.rs` (6.84 % vs 6.83 % → no; equal → yes); the doc states the rule and that nothing is switched.
- ✅ N3 (judgment): every measured number names its file (comparison table source column, conditions, hold/curves tables, M008 table); author-published numbers appear only in the separately labelled 「作者の公表値」 table with the memo as source and an explicit "not measured by fluentim" note, and the author's AJIMEE decontamination claim is marked 作者の記載・確かめていません; all ten SC2 metrics appear with their verdict. No metric is `no`, so no unfavourable verdict was omitted; the unfavourable findings elsewhere (marginal worse than gap; hold=3 lowest wrong-commit; multi-thread determinism unverified; concurrent Mitsume instances not repeatable) are stated plainly.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T005 AC6/AC7 "smoke subset" is satisfied by a smoke-sized fixture rather than `--subset smoke` (no data dir in the test process); full-data cross-checks cover exactness.
