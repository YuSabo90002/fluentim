# Evidence — codebase

Repo root: /home/yuta/Documents/fluentim
Scanned: 2026-12-12 (Audited HEAD 0f6c97728c62e70d91096a5afe55593dd27c8a2e, verify sidecar at that revision, clean)
Checks run:
- `nix develop --command cargo test --offline --locked -p sweet-zenz -p fluentim-rule` (in the sidecar, CARGO_TARGET_DIR in scratch) → exit 0; sweet-zenz lib 13/13 pass, tests/tokenizer.rs 2/2 "pass" (both return early: model dir absent, see Finding 7); fluentim-rule tests pass (tail truncated, exit 0).
- `python3 -I` read of the two pinned `model.safetensors` headers in /nix/store → all tensors BF16; wte [6000,512] (xsmall) and [6000,768] (small).
- Read of the pinned `config.json` files in /nix/store → xsmall n_embd 512, n_head 8, n_layer 6; small n_embd 768, n_head 12, n_layer 12; both n_positions/n_ctx 1024, vocab 6000, `gelu_new`, base `ku-nlp/gpt2-small-japanese-char`.
- `diff eval/baseline/x86_64-xsmall-reduced.txt eval/baseline/aarch64-xsmall-reduced-qemu.txt`, `git log`, `grep` over crates (static reads).
- Not run: full workspace tests, `nix build .#eval`, D-Bus harness (cost; out of scope for mapping).

## Map

- **Stack**: Rust edition 2024, workspace resolver 3, version 0.1.0 (Cargo.toml). 9 workspace crates: `sweet-engine`, `sweet-dictc`, `sweet-cli`, `sweet-zenz`, `sweet-fcitx5`, `fluentim-rule`, `fluentim-input`, `fluentim-log`, `fluentim-eval`. External deps (Cargo.lock): fst, memmap2, regex, anyhow, serde/serde_json, rayon (+crossbeam), libc. No `libm` crate, no tensor/inference framework in the lock. C++ fcitx5 addon via CMake (crates/fcitx5/CMakeLists.txt, cpp/engine.cpp, cpp/sweet_ime.h). Nix flake pinned to nixpkgs 0dc498bf; systems x86_64-linux, aarch64-linux; packages `fluentim`, `eval-data`, `eval`, and (x86_64 host only) `eval-aarch64` under qemu-user.
- **Entry points**: fcitx5 addon `fluentim.so` (C ABI in crates/fcitx5/src/ffi.rs over `JudgeWorker`); `fluentim-eval` binary (crates/eval/src/main.rs, Nix app `.#eval` / `.#eval-aarch64`); `sweet-dictc` (builds system.dict in nix/package.nix postBuild); `sweet-cli` (crates/cli, uses `ZenzReranker`); `sweet-zenz-pack` bin and 5 examples in crates/zenz.
- **Architecture**: fcitx5 C++ → C ABI → `fluentim-input::InputMachine` (keystroke state machine) → `fluentim-rule::Judge` trait (crates/rule/src/engine.rs:81), whose only production impl `Engine` (engine.rs:140) holds a concrete `sweet_engine::Converter` (lattice + dictionary) and a concrete `sweet_zenz::Zenz`. Per judgment, `Engine::decide` converts the reading to n-best, builds `Zenz::prompt(reading, left_context)`, and calls `Zenz::score` twice per prompt (filtered n-best, then n-best + segment insertions); margins/homophone gaps feed `rule.rs` thresholds (3.0 / 1.39 nats, rule.rs:54-56). `Zenz::score` builds a token trie of candidates over the prompt and runs one tree-attention forward pass (`forward_tree_caching_with`), reusing a single-slot prefix KV cache by longest common token prefix (crates/zenz/src/lib.rs:172-296). The eval crate drives the same `InputMachine` + `Engine` synchronously and reaches the model choice through `sweet_fcitx5::ZenzModel` (crates/eval/src/cli.rs:28).
- **Conventions**: crate prefix `fluentim-` for owned crates, `sweet-` for upstream-derived ones; module docs `//!` explain the "why" and cite SYNTHESIS sections; errors via `anyhow::Context` with Japanese messages in rule (engine.rs:157-160) and `io::Result` in zenz; tests are integration files under `crates/<c>/tests/*.rs`, one behaviour per file, shared helpers in `tests/support/mod.rs`; model-dependent tests early-return when assets are absent. Commit subjects follow the GSD Path forms (`T00N: <Japanese summary>`, `build: …`, `ship: M00N — slug`, `integrate: …`). Asset lookup: env override (`FLUENTIM_DICT`, `FLUENTIM_ZENZ`) → compile-time `FLUENTIM_DATADIR` → XDG data dirs (crates/fcitx5/src/lib.rs:108-138).
- **Maturity**: The current scorer `sweet-zenz` is a complete, working pure-Rust GPT-2 runtime (≈3.6k lines: lib 581, model 459, kernels 1350, weights 331, gguf 920, tokenizer 246) used in production and measured by M004 baselines (x86_64 xsmall: wrong-commit 6.88 %, hold 73.42 %, AJIMEE 135/184, judgment p95 65.96 ms, peak RSS 757 MiB). 377 `#[test]` functions across crates. Scaffolding/dead weight relative to the roadmap: GGUF loader, `.swz` packer, `generate`, `ZenzReranker`, `sweet-cli`, examples — all slated for deletion in M005.
- **Recent activity**: 94 commits total. Last ~60 non-`.project` commits cluster in crates/input (46 file-touches), crates/eval (38), crates/fcitx5 (21), crates/rule (14); crates/zenz untouched recently. M004 (2026-12-11/12) added crates/eval, nix/eval*.nix, eval/baseline/*; M003 preedit display; M002 privacy check.

## Finding: The scorer being replaced is already a pure-Rust GPT-2 runtime, not a framework

- **Claim**: `sweet-zenz` already implements safetensors loading (F32/BF16/F16), in-memory per-column int8 weight quantization (`Q8Matrix`, kernels.rs:26-40), pre-LN forward with KV cache, tree attention over a candidate trie, and longest-common-prefix KV reuse; it depends only on rayon, memmap2, serde_json.
- **Source**: crates/zenz/src/model.rs:1, 117-136, 225-242; crates/zenz/src/model/weights.rs:124-205; crates/zenz/src/kernels.rs:26-40; crates/zenz/Cargo.toml
- **Confidence**: high
- **Why it matters here**: M005 is a from-scratch rewrite for provenance (charter SC1) and determinism, not a capability gain. SYNTHESIS forbids porting `crates/zenz`; the planner must keep the new crate's code independently written even though a structurally similar implementation sits in the tree, and reviewers need a way to judge "not ported".

## Finding: Current kernels use FMA, a custom AVX2 exp, rayon column splits and different paths per ISA

- **Claim**: x86_64 uses `_mm256_fmadd_ps` under `target_feature(enable = "avx2,fma")` and a Cody-Waite `exp_ps_avx2`; aarch64 f32 matmul uses NEON `vfmaq_f32`, while the q8 matmul has no NEON path (generic on aarch64); scalar paths use `f32::exp`. Work is split over a rayon pool sized `available_parallelism().clamp(1, 8)`.
- **Source**: crates/zenz/src/kernels.rs:7-19, 150-166, 210-330, 421-435, 765-793, 917-922, 966; model.rs:160-163
- **Confidence**: high
- **Why it matters here**: Every one of these violates the M005 determinism contract (no FMA, `libm`, one reduction order, thread-count independence), confirming nothing in the existing kernels can be reused for the golden-hash SC. It also means the old-vs-new score delta will be nonzero by construction.

## Finding: Baselines already differ between x86_64 and qemu-aarch64

- **Claim**: The reduced-subset baselines differ in one quality line: margin p10 0.656 (x86_64) vs 0.657 (aarch64 qemu); all other non-header lines are identical.
- **Source**: `diff eval/baseline/x86_64-xsmall-reduced.txt eval/baseline/aarch64-xsmall-reduced-qemu.txt` → line 88
- **Confidence**: high
- **Why it matters here**: Cross-ISA identity (M005 SC1) is new behaviour the old scorer does not meet; the eval command has no score-dump hash yet (no hash/digest code in crates/eval/src), so the hash output is net-new eval work.

## Finding: The eval "feature path" label is a mirror, not the actual dispatch, and is wrong on aarch64

- **Claim**: `machine::feature_path()` returns `avx2+fma` or `generic` by re-checking CPU features itself; on aarch64 it prints `generic` although sweet-zenz's f32 matmul takes the NEON path there (q8 matmul is generic).
- **Source**: crates/eval/src/machine.rs:22-33; crates/zenz/src/kernels.rs:429-433; eval/baseline/aarch64-xsmall-reduced-qemu.txt:6
- **Confidence**: high
- **Why it matters here**: SC1 requires comparing SIMD vs scalar paths; the new runtime should report its own selected path (and allow forcing scalar) rather than the eval crate guessing it. The eval's comment and `ZENZ_POOL_CAP = 8` (latency.rs:21) are coupled to sweet-zenz internals and must change with the switch.

## Finding: Positions are silently clamped at n_positions − 1; there is no length bound or hold

- **Claim**: The forward pass computes `pos = (...).min(self.cfg.n_positions - 1)`, so prompts past 1024 tokens reuse the last position embedding instead of failing; neither `Zenz::score` nor `Engine` bounds prompt length.
- **Source**: crates/zenz/src/model.rs:341; crates/zenz/src/lib.rs:172-296; crates/rule/src/engine.rs:270-300
- **Confidence**: high
- **Why it matters here**: M005 SC5 requires "a prompt beyond the length bound yields a hold". The hold must be plumbed through `Judge`/`Response` and `InputMachine`, not just the runtime — a cross-crate change the planner might scope as runtime-only.

## Finding: Engine is hard-wired to the concrete `Zenz` type; no scorer selection exists

- **Claim**: `fluentim_rule::Engine` stores `zenz: Zenz` and calls `Zenz::load`, `Zenz::prompt`, `Zenz::score` directly; the only runtime choice the IME exposes is model size (`zenz_model = xsmall|small`, config.rs:51,150,171; lib.rs:83-105), and the eval's `--model` maps to `sweet_fcitx5::ZenzModel`.
- **Source**: crates/rule/src/engine.rs:23, 140-170, 278, 322, 467; crates/fcitx5/src/config.rs:51-286; crates/eval/src/cli.rs:12-47
- **Confidence**: high
- **Why it matters here**: "Own runtime selectable by configuration beside the old scorer" needs a new seam (trait or enum) in fluentim-rule plus a config key in fcitx5 config parsing, config tests (crates/fcitx5/tests/config_txt.rs asserts exact key lists and log order, lines 269, 318-323), and an eval flag. Those tests will fail on any added key unless updated.

## Finding: Model-dependent zenz tests pass vacuously

- **Claim**: tests/tokenizer.rs `matches_reference` and `trie_scoring_matches_independent` load from `third_party/zenz/v3.1-xsmall`, which is not in the repository or the working tree, and `return` early, reporting "ok".
- **Source**: crates/zenz/tests/tokenizer.rs:8-9, 27-28; `ls third_party` → absent; cargo test run above
- **Confidence**: high
- **Why it matters here**: Tokenizer and trie-equivalence correctness is currently unproven by CI-style runs. The new runtime's golden tests need a real model path (the Nix store pinned files / `FLUENTIM_EVAL_ASSETS_DIR`) or they repeat this pattern; reference token ids in that file are still useful fixtures.

## Finding: The tokenizer is GPT-2 byte-level BPE with merges, over a char-level 6000 vocab

- **Claim**: sweet-zenz implements GPT-2 ByteLevel BPE from vocab.json + merges.txt; the pinned models ship merges.txt and derive from `ku-nlp/gpt2-small-japanese-char`, vocab 6000.
- **Source**: crates/zenz/src/tokenizer.rs:1, 133-220; nix/package.nix zenzXsmall/zenzSmall hashes include `merges.txt`; pinned config.json `_name_or_path`
- **Confidence**: medium (char-level behaviour inferred from the base model name and reference ids, not from reading the full vocab)
- **Why it matters here**: SYNTHESIS describes the tokenizer as "character-level byte-fallback BPE"; the new crate must still apply merges.txt to reproduce ids byte for byte (multi-byte chars outside the vocab split into byte tokens). M006's "never flush inside a byte-fallback token" depends on the runtime exposing token↔char boundaries.

## Finding: Pinned weights are BF16 safetensors, installed unmodified per model directory

- **Claim**: nix/package.nix fetches config.json, vocab.json, merges.txt, model.safetensors for zenz-v3.1-xsmall (rev a728931c…) and -small (rev 344612e3…) with SHA-256 and installs them to `share/fluentim/zenz-v3.1-<size>/`; both safetensors files contain only BF16 tensors.
- **Source**: nix/package.nix zenzModel/installZenz; safetensors header read (Checks run)
- **Confidence**: high
- **Why it matters here**: The loader needs only BF16 (F32/F16 support is optional); the eval reads these via `FLUENTIM_EVAL_ASSETS_DIR` (nix/eval.nix env), so golden tests can use the same store paths. The small model is installed too — M005 must decide whether the own runtime covers small as well.

## Finding: Prefix KV cache is a single slot shared by all prompt families

- **Claim**: `Zenz` holds `prefix_cache: Mutex<Option<PrefixCache>>`; full-reading prompts, truncated-reading prompts, and homophone prompts (`Zenz::prompt(reading, "")`) all evict each other. The `Engine` memo (`HashMap<(String, Vec<String>), Vec<f32>>`) and `segment_cands`/`homophone` maps are unbounded.
- **Source**: crates/zenz/src/lib.rs:27-40, 203-224, 287-294; crates/rule/src/engine.rs:140-150, 300-325
- **Confidence**: high
- **Why it matters here**: Explains part of the 65.96 ms p95 and is the target of the roadmap's "separate slots per prompt family" and "LRU-capped memos"; memory caps touch fluentim-rule, not just the runtime crate.

## Finding: Deletion fan-out of sweet-zenz / sweet-cli is small and known

- **Claim**: Crates depending on `sweet-zenz`: `fluentim-rule` and `sweet-cli` only. `sweet-cli` is the only user of `ZenzReranker`; `sweet_engine::Reranker` trait (converter/rerank.rs:9) is then unused by any production path. `sweet-engine` also depends on nothing from zenz, but `sweet-zenz` imports `sweet_engine::dict::{TECH_TERMS, VRCHAT_TERMS}`.
- **Source**: crates/*/Cargo.toml; crates/cli/src/main.rs:33; crates/zenz/src/lib.rs:16; crates/engine/src/converter.rs:114
- **Confidence**: high
- **Why it matters here**: Deleting sweet-zenz requires only rule's dependency swap; the now-dead `Reranker` hook in sweet-engine is not in M005 scope (sweet-engine is replaced later) and can stay. Nix package does not build sweet-cli or sweet-zenz-pack (postBuild builds only sweet-dictc), so deleting them doesn't change the package derivation.

## Apparent intent

- Inference: the project is mid-way through a provenance-driven replacement of every sweet-ime-derived crate with independently written fluentim crates, ordered EVAL → RUNTIME → CUTOFF → …; M005 trades an already-optimized runtime for a deterministic, cross-ISA bit-identical one, under a latency veto ("今より遅くしない") — based on .project/ROADMAP.md, CHARTER.md SC1/SC2, SYNTHESIS.md §61-77, and crate naming.
- Inference: the eval crate is meant to become the single acceptance gate for every later milestone (golden hash, `--compare`), so M005 additions to it are load-bearing for M006+ — based on crates/eval/src/compare.rs and SYNTHESIS §40.

## Open questions for define

- Does the own runtime need to support zenz-v3.1-small (installed and selectable today, labelled uncalibrated) or only xsmall? Deleting sweet-zenz removes small support unless the new runtime covers it.
- Old-vs-new selection: where should it live (fcitx5 config key, env var, eval flag only), given config_txt.rs pins the exact key list and log order?
- Which concrete length bound (tokens or characters) triggers the hold, and should the hold surface as a distinct reason in the input log/eval report?
- Is the 8-thread pinned latency pass (current `--threads 8`, `ZENZ_POOL_CAP`) the p95 comparison condition for the new runtime, or should thread count change given the determinism requirement that results are thread-count independent?
- How should "written from the model definition, not ported" be evidenced for review (e.g., authoring notes, no shared identifiers)?

## Blocked areas

- Full workspace test suite, `nix build .#fluentim`/`.#eval`, the D-Bus harness and a real eval run were not executed (time/cost; mapping does not require them). Tokenizer/trie equivalence tests could not be exercised because `third_party/zenz/v3.1-xsmall` is absent.
- .project/research/ does not exist at this revision (program SYNTHESIS evidence files are archived); evidence citations in SYNTHESIS were not re-read from the archive.
