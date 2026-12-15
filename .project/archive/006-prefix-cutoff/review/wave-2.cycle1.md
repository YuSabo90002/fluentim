# Review — wave 2, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: immutable patch. Review sidecar at review base 30c1c582cc3f33663403ad5572905e50f69fe718 (combined checkout, report-write authority only). Identity: `git rev-parse e7b19a243860a7a3fb061dff207aa783a45a211c^` = 096780ae8eb93b7e14118ef0bb16f411ec29c554 (T003 recorded `base`); `git rev-parse a6957ca^` = cf6e93edb702abeb66eca44f01e8bd9949e63b8c (T004 recorded `base`); T004 landing resolves to a6957ca062a7994b53db7e7c8be2726044541159. Patches judged from `git diff <base> <landing>`; Verify evidence from the orchestrator's isolated verify.json receipts (T003: `.git/gsd-path/dispatch/gsd-path-M006/T003/manual-2026-12-15T143818+0000/verify.json`, exit 0, base 096780a, plus regression reruns of T001 and T002 Verify, both exit 0; T004: `.git/gsd-path/dispatch/gsd-path-M006/T004/manual-2026-12-15T144226+0000/verify.json`, exit 0, base cf6e93e, plus regression rerun of T002 Verify, exit 0). No task Verify or project Verify was re-run.

## T003 — 評価コマンドで mitsume-v1-nano を端から端まで動かす — --engine mitsume、同じ再生・AJIMEE・Mozc を Judge の継ぎ目で、品質は 1 スレッドで同じバイト、zenz の報告は変えない: pass

- ✅ T003/AC1 — recorded Verify (exit 0) ran `.#eval` under `unshare -rn` with `--engine mitsume --subset reduced` twice (`--latency-passes 1` and `0`) and `cmp` of everything from `== data ==` up to `== latency ==` succeeded; printed report header has `mitsume engine: 2eb502377e1b4fcb04fdd3fa20f801dca2b86772` and `mitsume model revision: 439969321d08f1a198bb0ce77cb933d98b35bd3f`, both grepped from `nix/mitsume.nix` by the Verify; `quality threads: 1`, `english.dat: not used`, `result hash: 0dfff88400b45175`; `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` and `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` both `compare: identical`; reduced `--hold 1` zenz `args:` matched `--threshold-nats 2\.7 --strong-nats 1\.39 --hold 1$`. Committed baseline `result hash: 0dfff88400b45175` equals the Verify run's. Code: `crates/eval/src/lib.rs` `run_mitsume` opens Mitsume at 1 thread for quality, latency passes on fresh `Mitsume::open(&dir, o.threads)`; zenz `run` path untouched except the early dispatch.
- ✅ T003/AC2 — Verify report shows `wrong-commit rate: 5.45%`, `hold rate: 79.69%`, `keystrokes until flush: mean 15.776, …`, `ajimee exact match: 41/45 (91.11%)`, `ajimee MinCER: 0.71%`, Mozc oss/regression/total accuracies, `margin: count 4103, …`, and `== latency ==` with `judgment p50: 3.50 ms`, `judgment p95: 13.91 ms`, `peak resident memory: 260 MiB`; the Verify greps for each line prefix passed. `length-bound holds:` absent as contracted (`quality_sections_caveat(..., false, ...)`).
- ✅ T003/AC3 — `crates/eval/tests/mitsume_judge.rs` ran 6 tests ok in the recorded Verify: `judge_maps_mitsume_segments_onto_the_reading` (byte span = char span mapped through multibyte readings, asserts some byte start differs from char start; margin bits = alternative gap; `agree`/`unknown`/`homophone_gap`/`unconstrained_differs`; surfaces concatenate to candidate 0), `single_alternative_margin_is_infinite_and_spans_are_bytes` (∞ margin, bytes 0..6/6..9), `requests_the_replay_never_sends_are_errors` (non-empty `fixed`, partial `cut`), `mitsume_command_line_and_args` (canonical Mitsume `args:` incl. `--hold 1 --typing-split dev`).
- ✅ T003/AC4 — Verify checked `--engine bogus` exit 2, `--engine mitsume --kernel scalar` exit 2, and `--mitsume-assets <empty dir>` exit 1 with empty stdout and stderr naming a bundle file; `cli.rs` `ZENZ_ONLY` rejection applies regardless of option order (test covers both orders).
- ✅ T003/IF1 — consumes T001's bundle/`FLUENTIM_TEST_MITSUME` via `support::mitsume_bundle()`; T001 regression Verify at T003's landing exit 0 (`segments matching a dag edge: 75/75`).
- ✅ T003/IF2 — `fluentim_eval::mitsume` API used as contracted (`Mitsume::open`, `convert(context, reading, K)`, `Converted`, `MitsumeSegment`, `cpu_features`, `engine_commit`, `model_revision`, `default_bundle_dir`, `backend`); not modified by this patch.
- ✅ T003/IF3 — `--hold` default 3, `args:` suffix only when `h != 3`, placed before `--typing-split dev` via shared `push_hold_and_split` (`cli.rs`); `compare::rerun_options` prepends `--hold 3 --typing-split test` for Mitsume reports and keeps the zenz prefix logic; T002 regression Verify exit 0 at the landing.
- ✅ T003/IF4 — `--engine zenz|mitsume` default zenz (zenz `args:` has no `--engine`, tested); `--mitsume-assets` not in `args:`; Mitsume canonical `args:` format `--engine mitsume --subset … --threshold-nats {:?}`; header order matches `header_section_with` with `feature path: avx+avx2+f16c+fma`, `runtime: mitsume`, `model: mitsume-v1-nano`, then engine/revision/backend, seed, subset, args; `== mitsume ==` has exactly the four contracted lines (`mitsume_section`); `== latency ==` last.
- ✅ T003/IF5 — `MitsumeJudge::new`, `take_calls`, `hasher` present; `judge` converts with `K = 10`, maps segments to `SegmentView` per contract (margin gap or ∞, `agree: true`, `homophone_gap: ∞`, `unknown: false`, candidates over the byte span, `unconstrained_differs: None`); `Response.length_bound`/`fallback_used`/`memo` false, `draft` = segment spans; `draft(reading)` same mapping (`crates/eval/src/mitsume_judge.rs`).
- ✅ Changed paths: `crates/eval/src/{cli,compare,conversion,lib,mitsume_judge}.rs`, `crates/eval/tests/mitsume_judge.rs`, `eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` (all in `files`) plus the task file, where only `status`, `agent`, `base` and appended Log entries changed.

Warnings (non-blocking):
- Coder finding: two Mitsume runtimes converting concurrently in one process gave different result hashes; tests serialise with a mutex (`MODEL` in `crates/eval/tests/mitsume_judge.rs`). The command never runs two at once (quality judge dropped before latency passes; latency engines opened one at a time), and the recorded two-run `cmp` plus `--compare` prove SC1's repeat identity, so this does not defeat a criterion. It is determinism evidence the M008 ruling needs (INTENT SC5) and T005's shared-inference cache must keep single-engine use; worth recording in T006's outcome report.
- Committed baseline header `commit: 096780ae8eb93b7e14118ef0bb16f411ec29c554-dirty` comes from a devShell release build, not `.#eval`; the header is outside the compared part and the recorded Verify's `.#eval --compare` of the file printed `compare: identical`, so the compared content is proven. Cosmetic only.
- Surface walkthrough step 3's full-subset `eval/baseline/mitsume-v1-nano-x86_64.txt` does not exist yet; by plan it is produced later (T005/T006, project Verify), and T003's contract commits only the reduced report.

Contract violations (blocking):
- none

## T004 — aarch64 をリポジトリから外す — qemu の基準のファイルを消し、README と docs から aarch64・qemu の手順と記述をなくす: pass

- ✅ T004/AC1 — recorded Verify (exit 0) printed `nix flake show` with only `x86_64-linux` systems and packages `default`, `eval`, `eval-data`, `fluentim`, `mitsume-v1-nano` (no aarch64/qemu line); `git ls-files eval/baseline | grep -ciE 'aarch64|qemu'` = 0 and `grep -rniE 'aarch64|qemu' README.md docs/` = 0 matches at the review base (read-only check).
- ✅ T004/AC2 — Verify's `! git grep -nE '(own-)?aarch64-xsmall-(reduced|smoke)' -- . ':!.project' ':!.claude'` and the existence loop over every `eval/baseline/*.txt` named in `docs/evaluation.md` passed; diff removes only the four aarch64 files and their doc rows/commands, keeping every x86_64 row and command (e.g. `own-x86_64-xsmall-reduced.txt`, `own-x86_64-xsmall-smoke.txt`).
- ✅ T004/AC3 — diff of `crates/eval/src/subset.rs` and `crates/eval/tests/subset.rs` changes doc/inline comments only (sizes 15/50/100 unchanged); Verify ran `cargo test --locked -p fluentim-eval --test subset`: 7 passed.
- ✅ T004/IF1 — Interface contract is `None`; no cross-task shapes touched.
- ✅ Changed paths: four deleted `eval/baseline/*aarch64*qemu*` files, `docs/evaluation.md`, `crates/eval/src/subset.rs`, `crates/eval/tests/subset.rs` (all in `files`) plus the task file (`status`, `agent`, `base`, appended Log only). T002's `--hold` text in `docs/evaluation.md` preserved (T002 regression Verify `grep -qF -- '--hold' docs/evaluation.md` passed).

Warnings (non-blocking):
- `crates/eval/src/machine.rs:17` doc comment still reads "`x86_64` or `aarch64` (the compile target)". Outside E10's search space and outside T004's `files`; a later cleanup can reword it.

Contract violations (blocking):
- none

## Intent coverage

### SC1 — The evaluation command, run offline from the repository with networking disabled, builds the pinned mitsume-engine and loads the pinned mitsume-v1-nano files whose hashes match the Nix pins, and a second run on the same machine with the same arguments (Mitsume's quality pass at 1 thread) prints byte-identical non-latency sections for both engines.: pass
- ✅ T003 recorded Verify: `.#eval` built through Nix (pinned engine via T001's fixed-output fetches, T001 regression Verify exit 0 at this landing); runs under `unshare -rn` (E2, N1: no network; data from the Nix eval-data store, no input log); header pins equal `nix/mitsume.nix`; Mitsume two-run `cmp` of non-latency sections identical with `quality threads: 1` while the latency pass ran at `threads: 8` (E1); committed Mitsume reduced report `--compare` identical; zenz `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` identical (zenz repeat identity). Latency/RSS stay in `== latency ==`, excluded from comparison (LESSONS 004).
- **Surface**: evaluation command
- **Check**: walkthrough steps 1, 2, 4 and the reduced/zenz parts of step 3 executed by T003's recorded Verify
- **Observed**: `runtime: mitsume`, `quality threads: 1`, `english.dat: not used`, 16-hex `result hash`, typing/conversion/distributions lines present; both `--compare` runs `compare: identical`; `--engine bogus` exit 2; empty `--mitsume-assets` exit 1 naming a missing file with empty stdout.

### SC7 — `nix flake show` lists no aarch64-linux output and no `eval-aarch64` package or app, no tracked aarch64 baseline file remains, and README.md and docs/ name no aarch64 or qemu command (absence check in Edge coverage E10).: pass
- ✅ E10 over its stated search space: T004 recorded `nix flake show` output has zero `aarch64|qemu` matches (no `eval-aarch64` package or app); `git ls-files eval/baseline` has zero `aarch64|qemu` names; `README.md` and `docs/` have zero case-insensitive matches (Verify and read-only recheck at review base). N7 dismissed per INTENT; the runtime's NEON source remains outside the search space as allowed.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: concurrent Mitsume runtimes in one process are non-deterministic (tests serialise; command is single-engine) — carry into T005's cache design and T006's M008 determinism evidence; T003 baseline header `-dirty` commit (header not compared); `crates/eval/src/machine.rs:17` aarch64 doc comment left (outside SC7 scope).
