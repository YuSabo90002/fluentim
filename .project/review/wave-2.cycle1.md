# Review — wave 2, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Repository: /home/yuta/Documents/fluentim
Review base: 4b12902824b82994ad766295fca84a943ea1eaa7
Inspection mode: reconstructed product (verify sidecar at the review base; per-task isolated diffs `git diff <base> <landing>`; recorded orchestrator Verify used as Verify evidence, not re-run)

## T003 — 評価コマンドの報告を仕上げる — AJIMEE・Mozc の変換精度、スコアの分布、常駐メモリ、スレッドを固定した遅延、--compare、コマンドとデータのライセンスの文書: pass

Identity: task `base` ced2c133c628bd02906516ee5c0d394871451cc3 = `b333853^` (git rev-parse); landing b333853817b8ed5b4ebde1c109ec7cc3c5397277. Only the landed attempt is judged; the two stopped attempts in the Log (child memory run, CODE_COMMAND_ALLOW entry) are absent from the landed diff. Recorded evidence: Log "orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0" and verify-ledger row commit b333853 result pass.

- ✅ T003/AC1 — the Verify chain (exit 0) runs `unshare -rn` twice on `--subset reduced --latency-passes 2`, requires all six section headers, `== latency ==` as the last section, `machine/isa/feature path/model/commit` header lines, a 2-decimal `judgment p95`, and `cmp` of both reports truncated at `== latency ==`. Code: header lines crates/eval/src/lib.rs:61-74; AJIMEE exact/MinCER and Mozc accuracy crates/eval/src/conversion.rs:218-251; margin/homophone-gap summaries crates/eval/src/stats.rs:124-130; memory read after the quality passes lib.rs:189 and printed only as the last line of the latency section crates/eval/src/latency.rs:428 (C1). No `== memory ==` section remains.
- ✅ T003/AC2 — crates/eval/tests/report_determinism.rs:93-109 builds the report twice from a mock judge on a fixed 3-line/3-item/4-row subset and asserts byte equality up to `== latency ==`; :111-140 asserts every `%` has 2 decimals and margin/homophone-gap summaries 3 decimals. `cargo test --locked -p fluentim-eval` is the first step of the passing recorded Verify.
- ✅ T003/AC3 — `latency::pin` sets `sched_setaffinity` to the first `--threads` allowed CPUs at the start of `run`, before any engine loads (lib.rs:178, latency.rs:328-342); latency passes run after the quality sections, each with a freshly loaded engine (lib.rs:190-197); section prints `passes`, `threads`, `cpus`, `judgments`, p50/p95 and per-pass p95 (latency.rs:416-430).
- ✅ T003/AC4 — recorded Verify step `--compare "$t/1.txt" | grep -qx 'compare: identical'` passed; crates/eval/src/compare.rs:473-490 skips the header and stops at `== latency ==`; main.rs exits 1 on a non-empty diff; report_determinism.rs:142-156 pins that a changed `hold rate:` line is reported and a changed memory/latency/header line is ignored.
- ✅ T003/AC5 — docs/evaluation.md:146-153 names UD Japanese GSD (CC BY-SA 4.0), AJIMEE-Bench (CC BY-SA 3.0), Mozc TSVs (BSD-3), ITA corpus (Unlicense) with repository URLs and commits matching nix/eval-data.nix:16,23,37,46, and the vendored `eval/ud-gsd-reading-sample.tsv` with its notice (file header lines 2-3 carry source, commit and CC BY-SA 4.0); README.md links docs/evaluation.md twice; `check-provenance.sh` passed in the recorded Verify.
- ✅ T003/IF1 — CLI options, defaults and exit codes unchanged from T001's parser (cli.rs:122 usage error → exit 2 in main.rs); `--compare` reruns from the recorded `args:` with `latency_passes = 0` and current `--data/--assets` (compare.rs:458-470).
- ✅ T003/IF2 — section order header, data, typing, conversion, distributions, latency; latency absent when `--latency-passes 0` (lib.rs:190); memory only inside latency (C1); rates 2 decimals, summaries 3; no path or timestamp printed by the new sections (only counts, rates and CPU numbers).
- ✅ T003/IF3 — latency prefixes `passes:`, `threads:`, `judgment p50: x.xx ms`, `judgment p95: x.xx ms` at latency.rs:419-424; data/typing prefixes untouched (typing.rs, report.rs not in the diff).
- ✅ T003/IF4, T003/IF5, T003/IF6, T003/IF7, T003/IF8, T003/IF10 — consumed unchanged: `subset::pick` used for AJIMEE/Mozc (lib.rs:153-154); corpus loaders, nix/eval-data.nix, nix/eval.nix and the header's emulation/commit sources are not in T003's diff.
- ✅ T003/IF9 — `nix run .#eval-aarch64` and `bin/fluentim-eval-aarch64` documented per the contract (docs/evaluation.md:21-27); the output itself is T004's and is judged there.

Warnings (non-blocking):
- PLAN.md Surface contract "States: success" still lists `== memory ==` while its own Walkthrough step 3 and INTENT C1 put memory inside `== latency ==`; the product follows C1. Plan text is stale, not a task defect.
- AC1's Verify checks section headers but not the presence of each individual body line (AJIMEE, Mozc, distributions); covered here by code inspection and by report_determinism.rs (`rates >= 10`, two summary lines).

Contract violations (blocking):
- none — changed paths (Cargo.lock, crates/eval/{Cargo.toml,src/{lib,main,compare,conversion,latency,memory,stats}.rs,tests/{conversion,report_determinism}.rs,tests/support/mod.rs}, docs/evaluation.md, README.md, own task file) are all in `files`; the task-file hunk changes only `status`, `agent`, `base` and appends Log entries. New deps `regex`/`libc` were already in Cargo.lock (+2 dependency-list lines only).

## T004 — 評価コマンドを Nix の qemu-aarch64 で動かす出力を足し、縮めた固定の部分集合を計って決める: pass

Identity: task `base` 7dba7ae45b8a480bee3e8c6fca3898474a722094 = `551ebe2^`; landing 551ebe21541ab01b100b9a33b5e8371fe2c5628c (git rev-parse). Recorded evidence: Log "orchestrator Verify (sidecar gsd-path-verify/task-t004-verify): pass, exit 0" and verify-ledger row commit 551ebe2 result pass.

- ✅ T004/AC1 — recorded Verify (exit 0) runs `unshare -rn .../fluentim-eval-aarch64 --subset reduced --latency-passes 0` and greps `isa: aarch64`, `emulation: qemu-aarch64`, `feature path: generic`, `subset: reduced`, `== typing ==` with `grep -qx`; wrapper nix/eval.nix (writeShellScriptBin) sets `FLUENTIM_EVAL_EMULATION=qemu-aarch64` and execs Nix's `qemu-aarch64` on the cross-built binary, no host binfmt.
- ✅ T004/AC2 — the final Verify step diffs the `== data ==`…`== typing ==` range of the emulated and native reduced runs; exit 0 means identical.
- ✅ T004/AC3 — crates/eval/tests/subset.rs pins sizes 15/50/100 (:37-41), determinism, ascending/in-bounds, seed and corpus dependence, short corpus, a pinned splitmix64 sample, `Full` and `Smoke`; the Log records native and emulated wall times (≈410x slowdown; 60-line run projected ~3.5 h and stopped; 15-line emulated run ≈68 min; whole Verify 4151 s) and the chosen sizes.
- ✅ T004/AC4 — `git diff 7dba7ae 551ebe2 -- nix/package.nix` is empty; flake.nix still defines `fluentim = pkgs.callPackage ./nix/package.nix { }` and `default = fluentim`; overlay and devShell hunks absent.
- ✅ Reduced-size change within contract — the Approach explicitly allows changing "only the `Reduced` size constants in `subset.rs` so the whole emulated reduced run … is expected to finish in about an hour"; only `REDUCED_UD_GSD_TEST` 60 → 15 changed (subset.rs:10), AJIMEE 50 and Mozc 100 kept, pick stays seeded and named `reduced` (E6 fixed, named, seeded; the same subset runs on x86_64).
- ✅ T004/IF9 — `packages.x86_64-linux.eval-aarch64` with `bin/fluentim-eval-aarch64` and `apps.x86_64-linux.eval-aarch64` (flake.nix, `lib.optionalAttrs` on x86_64-linux), same eval-data, `.#fluentim` assets, sample and rev; byte-order reuse evidence recorded in the Log (little-endian decoding in crates/engine/src/dict.rs and crates/zenz/src/model/weights.rs).
- ✅ T004/IF8 — `.#eval` keeps the same buildRustPackage inputs (now produced by `build rustPlatform`) and `apps.<system>.eval` is unchanged in meaning.
- ✅ T004/IF4 — `pick` signature and semantics unchanged; `Reduced` sizes remain `pub const` in subset.rs.
- ✅ T004/IF10 — `emulation:` comes from `FLUENTIM_EVAL_EMULATION` set by the wrapper at run time; `rev` passed to both builds from `self.rev or self.dirtyRev or "unknown"`.
- ✅ T004/IF1, T004/IF2, T004/IF3, T004/IF5, T004/IF6, T004/IF7 — not touched by T004's diff (report, CLI, corpus loaders, nix/eval-data.nix unchanged); the aarch64 binary is the same crate, so it takes the same options and prints the same format.

Warnings (non-blocking):
- docs/evaluation.md:55 still says `reduced` picks 60 UD GSD sentences; it is now 15. docs/evaluation.md is not in T004's `files` (it is T003's and T005's), T004's Log records the follow-up for T005, and at T003's landing 60 was correct. Not a T004 contract violation; T005 must correct it before ship.
- AC2's data-section diff proves both ISAs report the same corpus counts; the identity of the reduced picks across ISAs rests on the platform-independent splitmix64 pick pinned by tests/subset.rs (`seeded_sample` fixed vector), which is adequate.

Contract violations (blocking):
- none — changed paths (nix/eval.nix, flake.nix, crates/eval/src/subset.rs, crates/eval/tests/subset.rs, own task file) are all in `files`; the task-file hunk changes only `status`, `agent`, `base` and appends Log entries.

## Intent coverage

### SC1 — The evaluation command, run offline from the repository with networking disabled, prints a report whose header names machine, ISA, CPU feature path, model and commit, and whose body shows wrong-commit rate, hold rate, keystrokes until flush, AJIMEE accuracy, Mozc regression accuracy and score-distribution summaries, with a separate measured section holding latency p50/p95 and peak resident memory; a second run prints byte-identical sections other than that measured section.: pass
- ✅ Recorded T003 Verify (exit 0): two `unshare -rn` reduced runs, all sections present, latency last, header keys present, `cmp` equal up to `== latency ==`, `compare: identical`. Body lines: typing (T002, unchanged), conversion.rs:218-251, stats.rs:124-130; measured section latency.rs:416-430 holds p50/p95 and `peak resident memory: <n> MiB` (C1).
- ✅ E1 (held-out): crates/eval/tests/report_determinism.rs `two_runs_are_byte_identical_up_to_latency` and `rates_have_two_decimals_and_summaries_three` ran inside the passing `cargo test --locked -p fluentim-eval` step of the recorded Verify.
- ✅ E2 (criterion SC1): header prints `seed:` (lib.rs:70); AJIMEE/Mozc picks use the seeded `subset::pick` in corpus order (lib.rs:153-154); Mozc totals in BTreeMap and fixed `mozc::FILES`/`MOZC_COMMANDS` order.
- ✅ E3 (criterion SC1): quality sections judge synchronously on the calling thread through `quality_sections` (lib.rs:161-170); latency is a separate pass after them with CPU affinity pinned (lib.rs:178,190-197); latency and memory are only in `== latency ==`, which `compare` and the Verify `cmp` exclude.
- ✅ N1 (criterion SC1): no `std::net`, socket, HTTP client, `Command::new` or file-writing API in crates/eval/src (grep); data come from nix/eval-data.nix fixed-output fetches baked in at build time; Verify runs under `unshare -rn`; `check-privacy` (generated scope) and `check-privacy-test.sh` passed in the recorded Verify, including "crates/ のソースの Command::new は許可（0 件）の外にない".
- ✅ N4 (judgment): docs/evaluation.md:146-153 names all four datasets with URL, pinned commit (equal to nix/eval-data.nix) and licence (CC BY-SA 4.0, CC BY-SA 3.0, BSD-3, Unlicense); the only vendored file eval/ud-gsd-reading-sample.tsv carries source, commit, licence and changes in its header; README "評価データ" repeats the licences and links the doc.
- ✅ Charter: evaluation code is not copied from sweet-cli — crates/eval/src/conversion.rs `edit_distance`/`cer`/`min_cer` differ in structure and semantics from crates/cli/src/ajimee.rs `cer` (two-row swap vs single row with diagonal; empty expected → 0/1 vs infinity), and the Mozc, distribution, latency and compare code has no counterpart in crates/cli.
- Excluded by C1: peak resident memory in the byte-identical sections (moved into the measured `== latency ==` section).

## Fixed since last cycle

- none (cycle 1)

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: docs/evaluation.md:55 says `reduced` = 60 UD GSD sentences, now 15 (T005 owns docs/evaluation.md; must fix before ship); PLAN.md Surface contract success state still lists `== memory ==`, superseded by INTENT C1. N3 holds for this wave: `git diff ced2c13 4b12902 -- crates/engine crates/zenz crates/rule crates/input crates/fcitx5 nix/package.nix scripts/` is empty.
