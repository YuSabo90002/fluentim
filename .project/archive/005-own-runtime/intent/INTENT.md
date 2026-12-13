# Intent — fluentim own engine: own-runtime

Lane: milestone

Review panel: off

Finding skeptics: off

Surfaces: evaluation command, fcitx5 IME

## Summary

Second runtime-bearing milestone of the 脱 sweet-ime program (CHARTER.md, ROADMAP.md entry M005 own-runtime). fluentim's own pure-Rust CPU GPT-2 runtime scores the pinned zenz-v3.1 weights (xsmall and small) deterministically on x86_64 and aarch64, becomes the default scorer at the current thresholds only after the evaluation shows it not worse with p95 not higher, and sweet-zenz, `sweet-zenz-pack` and `sweet-cli` are deleted.

## Problem

The scorer in use (sweet-zenz) is sweet-ime-derived code and is not deterministic: its kernels use fused multiply-add, a hand-written AVX2 `exp`, per-ISA paths and rayon splits, so the x86_64 and qemu-aarch64 baselines already differ (margin p10 0.656 vs 0.657). It also clamps positions past 1024 silently, shares one prefix-cache slot between every prompt family, and keeps unbounded memos. The charter requires fluentim-owned code and cross-ISA identity for the own engine before the cut-off judgment can be rebuilt on it.

## Users

The repository owner, typing daily through the fcitx5 IME and deciding each replacement from the evaluation report.

## Success criteria

1. The evaluation command run against the own runtime prints the same golden score-dump hash across two runs, across the SIMD and scalar paths, between warm-cache and cold-prefill scoring, and on x86_64 and under qemu-aarch64 (charter SC2 for the own engine).
2. The evaluation command's comparison against the committed baseline on the same x86_64 machine shows wrong-commit rate not higher, hold rate and keystrokes until flush not higher, AJIMEE accuracy not lower and judgment latency p95 not higher, together with the score-delta distribution against the old scorer.
3. In the fcitx5 IME installed from the Nix package, typing with the default configuration converts and flushes through the own runtime, the D-Bus harness passes, and the old scorer is no longer selectable because it is deleted.
4. The workspace contains no sweet-zenz, `sweet-zenz-pack` or `sweet-cli` crate, and `Cargo.lock` contains no candle, onnxruntime, llama.cpp, ggml or tract package.
5. The installed weights match their pinned SHA-256 unmodified, a prompt beyond the length bound yields a hold in a test rather than a clamped score, and the privacy, provenance and Nix output checks pass.

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | precision | held-out | The golden hash is computed over the exact f32 bit patterns of every candidate score (not rounded text) in a fixed iteration order; pinned by a runtime test that scores a fixed prompt set on the scalar and SIMD paths and compares bits |
| E2 | SC1 | concurrency | criterion SC1 | Results do not depend on the thread count: the hash is identical with `--threads 1` and `--threads 8` (reduction order fixed per output element, column-parallel split only) |
| E3 | SC1 | idempotency | criterion SC1 | Warm-cache scoring (prefix reused from an earlier keystroke) and cold prefill of the same prompt give bit-identical scores; the hash run covers both orders |
| E4 | SC1 | adjacency | criterion SC1 | Cross-ISA identity is required of the own runtime only; the old scorer keeps its per-ISA baselines (program SYNTHESIS § Cross-ISA identity requirement scope) |
| E5 | SC2 | boundary | criterion SC2 | "Not higher / not lower" compares against a re-measured old-scorer baseline taken on this machine with nothing else running, at the baseline's `--threads 8` and pass count (user ruling "8 スレッドのまま、基準を測り直す（推奨）"); quality numbers compare against the committed `eval/baseline/x86_64-xsmall.txt` |
| E6 | SC2 | precision | criterion SC2 | The score-delta distribution (own − old, per scored candidate) is printed with the report's fixed decimals; a nonzero delta is expected and only the rates decide the switch |
| E7 | SC3 | ordering | criterion SC3 | The switch-in (own runtime default) lands only after SC2's comparison passes; the old scorer and its selection (eval `--runtime` flag and environment variable) are deleted in the same milestone |
| E8 | SC5 | boundary | held-out | The length bound is in tokens: when prompt tokens plus the longest candidate exceed n_positions (1024) the judgment is a hold, never a clamped position; pinned by a test with a prompt just under and just over the bound (user ruling "トークン数で 1024 以内（推奨）") |
| E9 | SC5 | encoding | held-out | The tokenizer reproduces the pinned vocab.json + merges.txt ids byte for byte, including byte-fallback for characters outside the vocabulary; pinned by a test over fixed strings with reference ids, run against the Nix-pinned model files (not skipped when assets are absent in the Nix check) |
| E10 | SC4 | empty | criterion SC4 | Absence check: search space `Cargo.toml` workspace members, `crates/*/Cargo.toml` package names and `Cargo.lock` package names; check `grep` for `sweet-zenz`, `sweet-zenz-pack`, `sweet-cli`, `candle`, `onnxruntime`, `llama`, `ggml`, `tract`; absent = zero matches |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC1 | port or copy code from `crates/zenz`, sweet-ime or another GPT-2 implementation | judgment | The new crate is written from the model definition; the reviewer compares it with `crates/zenz` for copied structure, identifiers and comments, and the crate docs record what it was written from (charter SC1) |
| N2 | SC4 | use candle, onnxruntime, llama.cpp, ggml, tract or any tensor/inference framework, or a GPU | criterion SC4 | Charter veto and user ruling "入れる。使わない（推奨）" |
| N3 | SC5 | convert, pack, cache or modify the weight files at build or run time | criterion SC5 | The pinned safetensors are read directly and quantized in memory; no build-time converted file, no run-time cache file |
| N4 | SC2 | change the cut-off judgment statistic or thresholds (3.0 / 1.39) | criterion SC2 | Only a separately recorded re-calibration forced by numeric change is allowed (ROADMAP M005 scope out) |
| N5 | SC3 | break the daily IME at any landed commit | criterion SC3 | Until switch-in the old scorer stays default; every landed task keeps the D-Bus harness and workspace tests passing |
| N6 | SC2 | make typing slower than today | criterion SC2 | Charter veto "今より遅くしない": p95 not higher than the re-measured baseline |
| N7 | SC5 | add network access, learning, user dictionaries, file writes outside the input log writer, or own windows | criterion SC5 | Privacy invariants; strict privacy check passes |

## Scope: in

- A new fluentim runtime crate written from the model definition: safetensors loading of the unmodified pinned files with in-memory int8 per-column weight quantization, f32 activations, pre-LN GPT-2 forward pass, `gelu_new`, learned positions and the character-level byte-fallback tokenizer; covers both zenz-v3.1-xsmall and zenz-v3.1-small (user ruling "xsmall と small の両方（推奨）"; small stays labelled uncalibrated)
- Scalar reference plus AVX2 and NEON kernels with one fixed reduction order, no fused multiply-add, `libm` transcendentals, thread-count-independent results
- Tree/batched scoring of a candidate trie over a cached prefix; longest-common-token-prefix KV reuse with separate slots per prompt family; a token length bound (prompt plus longest candidate within 1024 positions) with hold past it, counted as its own hold reason in the evaluation report; LRU-capped memos and slots
- The conversion-context prompt reproduced byte for byte (conversion-context judgment carried over at no lower quality)
- The own runtime selectable beside the old scorer until the evaluation passes, through an evaluation flag (`--runtime`) and an environment variable read by the IME (user ruling "評価の旗＋環境変数（推奨）"), then made default; the selection is deleted with the old scorer
- A golden score-dump hash in the evaluation command, checked across repeated runs, SIMD and scalar paths, warm and cold cache, thread counts, and x86_64 versus qemu-aarch64; the report's feature-path line names the runtime's own selected path
- Re-measuring the old scorer's latency baseline on this machine with nothing else running, before the p95 comparison (user ruling "8 スレッドのまま、基準を測り直す（推奨）")
- If the wave-1 latency measurement shows p95 above the baseline, int8 activations with int32 accumulation as a separately measured step with its own recalibration before switch-in
- Deleting sweet-zenz (including `ZenzReranker`, `generate`, the GGUF loader), `sweet-zenz-pack` and `sweet-cli` at switch-in
- Doc fixes ruled in this milestone's inspection: README install-size claim measured (queue #4, fix-doc) and the reading-sample description in docs/evaluation.md matched to its header (queue #5, fix-doc)

## Scope: out (vetoes)

- Any change to the cut-off judgment statistic or thresholds beyond a recorded re-calibration forced by numeric change (M006)
- candle, onnxruntime, llama.cpp, tract or any tensor/inference framework; GPU inference (charter veto, user ruling "入れる。使わない（推奨）")
- Build-time converted or cached weight files, run-time cache files
- Model generation, reranking and prediction paths (not carried over)
- A config.txt key for scorer selection (user ruling "評価の旗＋環境変数（推奨）")
- Removing `eval/everyday.tsv` / `eval/newwords.tsv` — queued for M009 (queue #1–#2, fix-code, planned: no)
- Do not break: the daily IME, the preedit display (〔 〕), the input log writer, the evaluation command's existing report and `--compare` contract, privacy invariants
- Carried from CHARTER.md: the user's input log or network services as evaluation or training data; network access, learning, user dictionaries, file writes outside the input log writer, own windows

## Constraints

- Inherited from CHARTER.md: Linux/fcitx5, Rust workspace plus C++ addon, Nix flake only; x86_64-linux and aarch64-linux, CPU only; every milestone daily-usable; replacements switched only when not worse and not slower; third-party data keep their licences and attribution; no sweet-ime code at program end.
- Program SYNTHESIS.md decisions bind: Runtime implementation, candle veto, Weights format, Numerics and first-step precision, Determinism method, KV reuse strategy, Cross-ISA identity scope, aarch64 via Nix qemu.
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`; bound branch gsd-path/M005.

## Current state (brownfield only)

- **What exists**: main 0f6c977. `fluentim_rule::Engine` holds a concrete `sweet_zenz::Zenz` and calls `load`/`prompt`/`score`; `Zenz::score` runs one tree-attention pass over a candidate trie with a single shared prefix-cache slot. sweet-zenz (~3.6k lines) loads BF16 safetensors, quantizes to int8 per column, uses `_mm256_fmadd_ps`, an AVX2 Cody-Waite `exp`, NEON `vfmaq_f32` for f32 matmul only, rayon split capped at 8; positions past 1024 are clamped (model.rs:341). Only `fluentim-rule` and `sweet-cli` depend on sweet-zenz. `crates/zenz/tests/tokenizer.rs` passes vacuously (model dir absent). config_txt.rs pins the config key list. M004 baselines: x86_64 xsmall wrong-commit 6.88 %, hold 73.42 %, AJIMEE 135/184, judgment p95 65.96 ms (measured with an unrelated VM running), peak RSS 757 MiB.
- **Must not break**: daily IME behaviour, the evaluation command's report contract and baselines, privacy invariants, all existing checks.
- **Doc-vs-code rulings**: #1–#2 README.md:199 / docs/evaluation.md:191 "評価ファイルは ud-gsd-reading-sample.tsv だけ" — "fix-code（M009 で消すまで待ち行列）（推奨）"; #3 README 対象の経路 — "accept-drift（記録はリポジトリ外）（推奨）"; #6 docs/walkthrough.md 記録欄 — "accept-drift（記録はリポジトリ外）（推奨）"; #4 README 約 173M — "fix-doc（測った値に直す）（推奨）"; #5 docs/evaluation.md 見本の説明 — "fix-doc（実際のやり方を書く）（推奨）".
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- Deterministic kernels (fixed order, no FMA, `libm`) may cost enough latency to break the "今より遅くしない" veto; int8 activations then move scores and need recalibration
- `libm` may not be bit-identical across ISAs; the fallback is own polynomial `exp`/`tanh`, more code to keep identical
- Small score deltas against sweet-zenz move flushes at the uncalibrated 3.0/1.39 thresholds
- Sliding 40-character left context forces cold prefills after flushes; their cost shows up in p95
- The qemu-aarch64 hash run takes about an hour per pass on this machine (M004 timing); only the reduced subset is practical there
- The old-scorer latency re-measure needs the owner to stop the Windows VM while it runs
- LESSONS.md: OS-measured quantities (RSS, timing) belong in the measured section from the start

## Open questions

- none

## Corrections
