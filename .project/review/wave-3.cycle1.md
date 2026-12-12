# Review — wave 3, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 1

Repo: /home/yuta/Documents/fluentim
Review base: b069f15c323f4cc635fb8af80223a11ba3e44adc
Inspection mode: reconstructed product (verify sidecar at review base; task base 17a6e12f39b3b6f2580d02b694e60377279fd7cb = `e51cb0c^`, landing e51cb0cb74200e69fcf0500b1c8dba206e163b67; isolated diff `git diff 17a6e12 e51cb0c`). Task Verify and project Verify not re-run; evidence is the T005 Log entry "orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0" and `.project/build/verify-ledger.jsonl` last record (commit e51cb0c, execution.base 17a6e12, result pass, recorded_at 2026-12-12T00:36:48+00:00).

## T005 — 今のエンジンの基準値を計ってリポジトリに入れる（x86_64 xsmall の質と遅延、small は未較正、縮めた部分集合の x86_64 と qemu-aarch64）: pass

- ✅ T005/AC1 — the four files exist in the landing (`eval/baseline/x86_64-xsmall.txt` 106 lines with `== latency ==` passes 3 / threads 8 / p50 12.62 / p95 65.96 ms / 757 MiB; `x86_64-small.txt` header `model: zenz-v3.1-small (uncalibrated)` plus `== latency ==` p95 218.89 ms; `x86_64-xsmall-reduced.txt`; `aarch64-xsmall-reduced-qemu.txt` with `emulation: qemu-aarch64`, `isa: aarch64`, no latency section). Recorded orchestrator Verify (exit 0) includes the four `--compare` runs gated on `grep -qx 'compare: identical'`; coder Verify Log line names all four as `compare: identical`. Engine unchanged: `git diff 2562180 e51cb0c -- crates/engine crates/zenz crates/rule crates/input crates/fcitx5 crates/dictc crates/cli nix/package.nix` is empty.
- ✅ T005/AC2 — `diff` of the two reduced files differs only in header lines 4–7 (machine/isa/feature path/emulation) and `== distributions ==` line 88 `margin:` p10 0.656 vs 0.657; `== data ==` sections identical (also gated by Verify's `diff <(sed …)`); both latency sections print `passes: 3`, `threads: 8`, `cpus: 0-7`. The p10 difference is the per-ISA numeric path the program SYNTHESIS § Cross-ISA identity requirement scope settles ("baseline is recorded per ISA and is repeat-identical on one machine only"); E6 requires only the same subset.
- ✅ T005/AC3 — N3 diff above empty; additionally `git diff --stat 17a6e12 e51cb0c -- crates nix flake.nix scripts` is empty (task touched nothing under crates/, nix/, flake.nix, scripts/).
- ✅ T005/AC4 — recorded orchestrator Verify output: `check-privacy: ok index: … *.jsonl …（例外はパイプラインの検証台帳 … だけ）`, `ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ`, `ok code: … serde_json の読む関数の参照はない`, `check-privacy: すべて ok`; Verify gates also cover `git ls-files '*.jsonl'` and the `eval-data|FLUENTIM_EVAL_DATA` grep outside `crates/eval`. Baseline files contain only aggregate counts/rates over public corpora: `grep '/'` finds only `n/m` ratios, no filesystem path; no timestamp pattern matches (N2).
- ✅ T005/AC5 — recorded orchestrator Verify exit 0 covers `cargo test --workspace --locked`, `nix build .#fluentim` + `scripts/check-nix-output.sh`, D-Bus harness (`ALL PASSED` in the output tail), strict and generated-scope `check-privacy.sh` plus its test, and `check-provenance.sh`.
- ✅ T005/IF1 — T005 consumes the landed CLI unchanged (no diff under crates/, nix/, flake.nix): each baseline header's `args:` records the defaults seed `20261211`, threads `8`, latency passes `3` (or `0` for reduced), without `--data`/`--assets`/`--compare`; recorded Verify `--compare` runs exit 0 with `compare: identical`.
- ✅ T005/IF2 — all four files have sections in order `header`, `data`, `typing`, `conversion`, `distributions`, then `latency` only in the two `--latency-passes 3` files; `peak resident memory` appears only inside `== latency ==` (C1); header keys tool/commit/machine/isa/feature path/emulation/model/seed/subset/args present; no filesystem path or timestamp; rates with 2 decimals (`6.88%`), distributions with 3 (`p10 0.778`).
- ✅ T005/IF3 — fixed prefixes present, e.g. `x86_64-xsmall.txt`: `ud-gsd test sentences: 543`, `keystroke lines: 5192, round-trip failures: 0`, `reading sample: 48/50 agree (96.00%)`, `keystrokes: 24812, judgments: 14244, dropped: 0`, `wrong-commit rate: 6.88%`, `hold rate: 73.42%`, `keystrokes until flush: mean 34.800, p50 33.000, p95 52.000`, `passes: 3`, `threads: 8`, `judgment p50: 12.62 ms`, `judgment p95: 65.96 ms`.
- ✅ T005/IF4, T005/IF5, T005/IF6 — recorded orchestrator Verify (exit 0) builds `.#eval` and `.#eval-aarch64` and runs `bin/fluentim-eval` / `bin/fluentim-eval-aarch64` `--compare` against the pinned data; the `== data ==` counts (UD GSD splits, AJIMEE 200, Mozc oss 500 / regression 183, ITA 324/100) come from the eval-data layout. No change to these packages in this task.
- ✅ T005/IF7 — aarch64 file header `emulation: qemu-aarch64`, x86_64 files `emulation: none`; `commit: 17a6e12f39b3b6f2580d02b694e60377279fd7cb-dirty` is the `self.dirtyRev` branch of the stated rule (tree dirty only in `.project/`).
- ✅ Approach / docs completeness — `docs/evaluation.md` gains `## 基準（baseline）` listing the four files, the commit (`17a6e12`, with explanation of the `-dirty` suffix) and machine (AMD Ryzen 7 9800X3D, AVX2+FMA), the exact four commands under `unshare -rn`, small uncalibrated, aarch64 emulated and quality-only, the AJIMEE/Wikipedia overlap caveat, and `--compare` usage. The `reduced` table fix 60 → 15 matches `crates/eval/src/subset.rs:10` `REDUCED_UD_GSD_TEST: usize = 15` and the report's `corpus: ud-gsd test, lines: 15`.
- ✅ Changed paths — landing touches only the five declared `files` plus `.project/tasks/T005-measured-baseline.md`, where only `status`, `agent`, `base` frontmatter and appended Log entries changed.

Warnings (non-blocking):
- Latency measured with an unrelated Windows VM (qemu-system-x86_64, ~10% CPU) running, against the Approach's "machine otherwise idle during the latency passes" (T005 Log). Not blocking: no AC, SC or E7 requires an idle host (E7 explicitly exempts latency from reproduction), the deviation is recorded honestly, and the three per-pass p95 values cluster tightly (xsmall 65.66–66.14 ms, small 218.25–219.36 ms). Risk: an inflated baseline p95 makes the later charter "p95 not higher" gate more lenient. Direction: before the first replacement's latency comparison (RUNTIME milestone), re-measure the baseline latency on an idle host on the same machine alongside the candidate, or record the host state of both runs.
- Header `commit: 17a6e12f39b3b6f2580d02b694e60377279fd7cb-dirty` comes from `self.dirtyRev` because only `.project/` was dirty; the code is byte-equal to 17a6e12 (task diff touches no code). Not a violation: `--compare` ignores the header, SC3 asks for the commit label and it names the correct revision, and docs/evaluation.md explains the suffix. A future re-baseline should run from a clean tree so the label is unambiguous.

Contract violations (blocking):
- none

## Intent coverage

### SC3 — The committed baseline holds the x86_64 xsmall quality and latency numbers, the small-model numbers labelled uncalibrated, and the aarch64 quality numbers from qemu emulation, each produced by the evaluation command on the unchanged current engine; rerunning the command on the same machine reproduces the committed numbers outside the measured section exactly.: pass
- ✅ Four baseline files as in T005/AC1; recorded orchestrator Verify reruns `--compare` against each (three x86_64, one qemu-aarch64) and requires `compare: identical`, exit 0. Engine unchanged (N3: empty diff from 2562180 over engine/frontend paths; nothing under crates/, nix/, flake.nix, scripts/ in this task). E6: reduced subset fixed by seed `20261211` and `subset.rs` constants, reported on both ISAs with identical `== data ==`. E7: latency and peak resident memory recorded only in `== latency ==` with `passes: 3`, `threads: 8`, `cpus: 0-7` (C1), outside the compared part.

### SC4 — Evaluation data JSON is read only inside the evaluation crate, no `*.jsonl` is tracked, any tracked `*.tsv` is allow-listed, and `scripts/check-privacy.sh` passes in its strict mode against a tree that tracks `.project/`.: pass
- ✅ Recorded orchestrator Verify: strict `check-privacy.sh` all ok (jsonl, tsv allowlist, no JSON-reading in fcitx5/input/rule), plus Verify's jsonl and eval-data reference gates; T005 adds only `.txt` baseline files of aggregate public-corpus numbers with no paths, timestamps or user typing (N2).

### SC5 — The daily IME is unchanged and usable: workspace tests, the D-Bus harness, the Nix output check, and the privacy and provenance checks pass.: pass
- ✅ Recorded orchestrator Verify exit 0 covering workspace tests, D-Bus harness `ALL PASSED`, `check-nix-output.sh`, privacy and provenance checks; the task changes no product code.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: latency baseline measured with a ~10% CPU Windows VM running (deviation from "otherwise idle"; re-measure latency on an idle host before the first replacement's p95 comparison); `commit:` header carries `-dirty` from `.project/`-only changes (code equals 17a6e12; documented)
