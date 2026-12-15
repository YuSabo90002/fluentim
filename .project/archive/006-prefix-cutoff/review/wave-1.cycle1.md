# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: immutable patch. Supplied checkout: review sidecar at 8b84b496f5a1bf21169e6e525830129eb4f8f44c (report-write only). Identity: `c7146f84e3b8421c97a21e3d0a7670362d801009^` = 5723505a5631a7c83cb793eaa910e56c10160af6 (T001 base); `061694ae604cb0c1c1cff152ef739680406d4d29^` = 61887d2f61c7edc7415b34b54dec470c6daac809 (T002 base); `git diff --quiet <landing> HEAD -- <declared product paths>` holds for both landings, so every file read from the checkout equals the landing blob. Verify evidence: T001 `.git/gsd-path/dispatch/gsd-path-M006/T001/manual-2026-12-15T140417+0000/verify.json` (exit 0, base 5723505) and the ledger row for c7146f8; T002 ledger row for 061694a (exit 0, base 61887d2, evidence `.git/gsd-path/dispatch/gsd-path-M006/T002/manual-2026-12-15T125904+0000/verify.json`). No Verify command was re-run.

## T001 — Mitsume を評価の中だけに固定して組み込む — Nix の固定取得、ggml のビルド、1 スレッドで同じ結果、周辺確率に届く、IME には入らない、flake は x86_64 だけ: pass

- ✅ T001/AC1 — recorded Verify (exit 0): `check-nix-output: ok (/nix/store/v7fhprx…-fluentim-0.1.0)`; offline `cargo test --workspace --locked` all `test result: ok` (no failures); D-Bus harness lines `ok   model loaded from the addon output: True`; stderr `check-ime-free: ok`; `check-privacy-test: 55 件すべて期待どおり`; every `check-privacy: ok` line incl. `crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない` and `deps: … 許可リストと一致（8 件）`; `check-provenance: ok`; the `Cargo.lock` grep for candle/onnxruntime/llama/tract passed (diff adds only mitsume-core, mitsume-ggml, rustc-hash, tinyvec, unicode-normalization). `scripts/check-ime-free.sh:43-77` searches exactly the three E9 spaces (`nix-store -qR`, `cargo tree -p sweet-fcitx5 -e normal --locked --offline`, `nm -D` + `nm` of `lib/fcitx5/fluentim.so`), case-insensitive `mitsume|ggml`, and treats tool failures as failures. The strict privacy run: see Warnings.
- ✅ T001/AC2 — `nix/mitsume.nix:22-35` pins engine `2eb502377e1b4fcb04fdd3fa20f801dca2b86772` (fetchgit with submodules, SRI hash) and model rev `439969321d08f1a198bb0ce77cb933d98b35bd3f` with one sha256 per file for the four files, no `english.dat`; recorded Verify built `.#fluentim`, `.#mitsume-v1-nano` (`test ! -e "$mn/english.dat"` passed) and `.#eval`, and the grep for `mitsume|ggml` in `crates/{fcitx5,input,rule,runtime}/Cargo.toml` found none; the git dependency is declared only in `crates/eval/Cargo.toml:26-30`.
- ✅ T001/AC3 — recorded Verify ran the probe twice under `unshare -rn`, `cmp` equal, output `engine commit: 2eb502377e1b4fcb04fdd3fa20f801dca2b86772`, `model revision: 439969321d08f1a198bb0ce77cb933d98b35bd3f`, `cpu features: avx+avx2+f16c+fma`, non-empty DAGs (e.g. `dag 113`), last line `segments matching a dag edge: 75/75` (2·75 ≥ 75).
- ✅ T001/AC4 — `crates/eval/tests/mitsume_engine.rs` opens at 1 thread twice over 8 fixed readings (context/no context, ー, っ, small kana, punctuation, long) and asserts bit-equal `Converted` (`bits()` via `to_bits`), contiguous char-index tiling from 0 to `chars().count()`, non-empty alternatives sorted best first, DAG edges with `end <= n`; separate tests refuse `threads == 0` and a bundle without `lexicon.dict`. Recorded Verify: `mitsume_engine` 3 passed (`test result: ok. 3 passed`).
- ✅ T001/AC5 — `flake.nix` `systems = [ "x86_64-linux" ]`, `eval-aarch64` package/app removed; `nix/eval.nix` has no cross branch (`aarch64Cross`/`qemuUser` removed); recorded Verify's `nix flake show` aarch64 grep and `nix/eval.nix` `aarch64|qemu` grep passed.
- ✅ T001/IF1 — `flake.nix` exposes `packages.x86_64-linux.mitsume-v1-nano = mitsume.bundle`; `nix/mitsume.nix:52-61` makes a directory of exactly the four files as links to fixed-output `fetchurl`s (unmodified); `.#eval` contains `bin/fluentim-eval` and `bin/fluentim-mitsume-probe` (both run in Verify); `crates/eval/tests/support/mod.rs:89-100` panics naming `FLUENTIM_TEST_MITSUME` when unset.
- ✅ T001/IF2 — `crates/eval/src/mitsume.rs`: `default_bundle_dir`/`engine_commit`/`model_revision` via `option_env!` with `None`/`"unknown"` fallbacks (lines 24-38); `cpu_features()` fixed lowercase order, compiled AND detected (52-70); `Mitsume::open` refuses `threads == 0`, a set `MITSUME_GGML_THREADS`, and a missing bundle file naming it, CPU device with `n_threads` (124-142); `backend()` returns `backend_summary()`; `convert` returns up to `k` candidates, candidate-0 segments with char spans from `edge_info`, alternatives from `segment_candidates` filtered `!partial && !path.is_empty()` and sorted best first, and every pruned-DAG edge with `marginals`/`attn_marginals`; all three structs derive `Clone, Debug, PartialEq`; `Send` asserted (223-227). Determinism proved by AC4's test.

Warnings (non-blocking):
- AC1 says `scripts/check-privacy.sh` (strict); the recorded task Verify ran it with `CHECK_PRIVACY_SCOPE=generated` after the orchestrator's pre-base Verify repair (commit ad65264, task Log). The scope changes only check 1 (tree: clean `git status` vs. no generated paths); every other check passed strictly. The strict tree check stays in PLAN.md project Verify at ship.
- `Mitsume::open` uses `RuntimeOptions::default()` whose `lm_quant` is F16 at the pinned commit (coder Log), not the Q8_0 stated in the task Context; backend summary `lm.shared(bidir=false, direct-cpu(avx2-f16c,f16))`. Within the contract ("default quantisation"), but T006 should state F16 when comparing memory/latency.
- The devShell sets `NIX_CFLAGS_COMPILE="-mavx -mavx2 -mfma -mf16c"` and `NIX_ENFORCE_NO_NATIVE=1` for all C/C++ compiled in the shell, not only ggml; `.#fluentim` is unaffected (`check-nix-output` unchanged).
- `scripts/tests/check-privacy-test.sh` gained a copy of the `target/nix-mitsume` link; the test itself still reports 55/55 expected outcomes.

Contract violations (blocking):
- none (changed paths: the 16 declared product files plus the task file; task-file diff only touches `status`, `agent`, `base` and appends Log entries)

## T002 — 固定の hold の規則を測る — 評価コマンドに --hold、今の変換器で hold = 1・2・3 を 2.7 / 1.39 で再生し、流れ方をどれだけ決めているかを報告に書く: pass

- ✅ T002/AC1 — `eval/baseline/own-x86_64-xsmall-hold1.txt:11-12` `subset: full`, `args: … --threshold-nats 2.7 --strong-nats 1.39 --hold 1`, `corpus: ud-gsd test, lines: 328`, `wrong-commit rate: 7.02%`, `hold rate: 61.76%`, `keystrokes until flush: mean 16.911, p50 14.000, p95 35.000`; hold2 the same with `--hold 2`, 7.24% / 67.91% / 25.565; `own-x86_64-xsmall-hold-sweep.txt` rows for hold 1, 2, 3 match the reports exactly (hold 3 row 6.83% / 72.62% / 34.425 / 732 equals `own-x86_64-xsmall.txt:57-62`, whose args differ only in `--latency-passes 3`), with a note that hold 3 is copied (owner correction); `docs/m006-mitsume.md` "決まった規則がどれだけ流れ方を決めているか" states the effect from those numbers (keystrokes 34.425 → 16.911 vs. 0.192 for the 3.0 → 2.5 threshold sweep; hold rate −10.86 pt vs. −2.13 pt; wrong-commit cost). Recorded Verify greps for args and sweep rows passed.
- ✅ T002/AC2 — recorded Verify: `--hold 0` exit 2; `hold_sweep` test rejects `5` (and 0, -1, x, 1.5, empty) as `UsageError`; `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` → `compare: identical`; `report_determinism` 5 passed and the file is untouched in 61887d2..061694a.
- ✅ T002/AC3 — `crates/eval/tests/hold_sweep.rs` pins parsing (1..=4 accepted, 0/5 rejected), default from `Settings::default()` (=3), the suffix rule (only when ≠ 3, after thresholds or `--activations`, before `--typing-split dev`), `--compare`'s hold 3 default for an `args:` without `--hold`, and `input_config()` carrying the value; recorded Verify `hold_sweep` 5 passed.
- ✅ T002/AC4 — `docs/evaluation.md` adds the `--hold` option row, the `args:` rule, the `--compare` default and the three files; diff touches no file under `crates/fcitx5`, `crates/rule` (no IME default, `RuleConfig::default()` or config.txt key change).
- ✅ T002/IF1 — `crates/eval/src/cli.rs`: `--hold` parsed through `fluentim_rule::check_hold`, default `ime_hold()`, `canonical_args` appends ` --hold <h>` after the threshold part and before ` --typing-split dev` only when `h != RECORDED_HOLD (3)`, `input_config()` sets `cfg.rule.hold`; `crates/eval/src/compare.rs` prepends `--hold 3` to recorded args.

Warnings (non-blocking):
- none

Contract violations (blocking):
- none (changed paths: the 8 declared files plus the task file; task-file diff only touches `status`, `agent`, `base` and appends Log entries)

## Intent coverage

### SC4 — The evaluation command prints hold rate, keystrokes until flush and wrong-commit rate for `hold` = 1, 2 and 3 on the current engine at the shipped thresholds (2.7 / 1.39), and the committed report states how much the fixed rule drives flushing.: pass
- ✅ E7 (criterion SC4): the command printed the three metrics for exactly hold 1 and 2 (committed unedited full test-split reports at 2.7 / 1.39, zenz-v3.1-xsmall, `runtime: own`, int8) and hold 3 from the committed M005 report with the same args apart from latency passes; `docs/m006-mitsume.md` states how much the fixed rule drives flushing. N6 is `dismissed`; the IME `hold` is unchanged (no `crates/fcitx5`/`crates/rule` change).

### SC6 — In the fcitx5 IME installed from the Nix package, typing with the default configuration behaves as before and the D-Bus harness passes; the installed package and the addon link no mitsume or ggml library or symbol (absence check in Edge coverage E9), and workspace tests, the Nix output, privacy and provenance checks pass.: pass
- ✅ T001 recorded Verify: D-Bus harness passed, `check-nix-output: ok`, workspace tests offline passed, `check-ime-free: ok` over the E9 search space (closure via `nix-store -qR`, `cargo tree -p sweet-fcitx5 -e normal`, `nm -D`/`nm` of `fluentim.so`; zero `mitsume`/`ggml` matches) (E9), privacy checks ok, `check-provenance: ok`. N2 (criterion SC6): Mitsume/ggml appear only in `crates/eval` and `nix/eval.nix`; `nix/package.nix` only adds the importCargoLock output hash, and the closure check found no match. No IME source changed in this wave.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T001 strict `check-privacy.sh` tree check deferred to ship project Verify (task Verify ran `CHECK_PRIVACY_SCOPE=generated`); Mitsume runs with upstream default `lm_quant` F16, not Q8_0 — T006 should report it; devShell AVX2/FMA CFLAGS apply to all C/C++ built in the shell.
