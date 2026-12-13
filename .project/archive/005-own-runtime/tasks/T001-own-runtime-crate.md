---
id: T001
title: 自前のランタイムのクレートを書く — safetensors を直接読み int8 に量子化、決定的な scalar・AVX2・NEON の計算、トークナイザ、候補の木の採点、族ごとの KV の枠、1024 トークンの上限
wave: 1
deps: []
status: done
agent: build_T001
base: 30662eab44e1b9d5a223cd7271be2a0162752a02
worktree: null
task_branch: null
files:
  - Cargo.toml
  - Cargo.lock
  - crates/runtime/Cargo.toml
  - crates/runtime/src
  - crates/runtime/src/lib.rs
  - crates/runtime/tests/support/mod.rs
  - crates/runtime/tests/tokenizer.rs
  - crates/runtime/tests/length_bound.rs
  - crates/runtime/tests/determinism.rs
  - crates/runtime/tests/scoring.rs
---

# T001 — 自前のランタイムのクレートを書く — safetensors を直接読み int8 に量子化、決定的な scalar・AVX2・NEON の計算、トークナイザ、候補の木の採点、族ごとの KV の枠、1024 トークンの上限

## Context

M005 replaces the sweet-ime-derived scorer `sweet-zenz` (`crates/zenz`) with a fluentim-owned pure-Rust CPU GPT-2 runtime (program SYNTHESIS § Own runtime shape; CHARTER SC1). The pinned models are zenz-v3.1-xsmall (n_embd 512, n_head 8, n_layer 6) and zenz-v3.1-small (768, 12, 12), both vocab 6000, n_positions 1024, `gelu_new`, pre-LN GPT-2 with learned absolute positions, all tensors BF16 in `model.safetensors`, installed unmodified by `nix/package.nix` under `share/fluentim/zenz-v3.1-<size>/` with `config.json`, `vocab.json`, `merges.txt`. Settled decisions: int8 weights per output column quantized in memory at load with f32 activations (so the 3.0 / 1.39 thresholds still apply); one fixed reduction order per output element defined by the scalar reference and reproduced bit for bit by AVX2 and NEON; no fused multiply-add; `exp`/`tanh`/`ln` from the pure-Rust `libm` crate on every ISA; results independent of thread count, tokens per call and cache length (SYNTHESIS § Numerics, § Determinism). KV reuse: longest common token prefix keyed by token ids, separate slots per prompt family, candidate suffixes scored in one tree pass, slots LRU-capped (§ KV reuse). The length bound is in tokens: prompt plus longest candidate beyond 1024 positions is refused, never clamped (sweet-zenz clamps today at `crates/zenz/src/model.rs` line 341). Read INTENT.md fully (SC5, E1–E4, E8, E9, N1–N3, N7).

## Approach

- New workspace member `crates/runtime` (package `fluentim-runtime`); add it to `Cargo.toml` `members`. Dependencies only from crates already in `Cargo.lock` (e.g. `anyhow`, `serde_json`, `memmap2`, `rayon` if wanted) plus `libm` 0.2.16 (already in the local cargo cache, so `--offline` works). No tensor/inference framework, no GPU (N2). Nothing in this task touches `crates/zenz`, `crates/rule` or any other crate: sweet-zenz stays the scorer everywhere (N5).
- N1 (judgment prohibition) — Must not: "port or copy code from `crates/zenz`, sweet-ime or another GPT-2 implementation". Detail: "The new crate is written from the model definition; the reviewer compares it with `crates/zenz` for copied structure, identifiers and comments, and the crate docs record what it was written from (charter SC1)". Do not open `crates/zenz/src` while writing; work from the GPT-2 architecture description (pre-LN blocks, `gelu_new` tanh form, learned position embeddings, tied output projection), the safetensors format (8-byte LE header length, JSON header, raw little-endian data), the GPT-2 byte-level BPE description (bytes→unicode map, merges by rank) and the pinned `config.json`. The `//!` docs of `crates/runtime/src/lib.rs` name those sources and state the crate is not derived from `crates/zenz`.
- N3: read `model.safetensors` directly (BF16 decode, explicit little-endian so the x86_64-built assets serve aarch64 unchanged); quantize to int8 per output column in memory; write no file, no cache, no converted weights. No network, no file writes, no `Command::new` (N7; `scripts/check-privacy.sh` check 3 also matches the substrings `curl`, `hyper`, `reqwest` in non-comment source lines — avoid identifiers such as `hyperparam`).
- Determinism: the scalar kernel defines the per-output-element reduction order; AVX2 and NEON reproduce it bit for bit (e.g. lane-parallel accumulators summed in a fixed order that the scalar code also uses). No `mul_add`, no `_mm256_fmadd_ps`, no `vfmaq_f32`, no `f32::exp`/`tanh`/`ln` methods — `libm::expf`/`tanhf`/`logf` (or `f64` variants) only. Thread splits are by output column only, so the thread count never changes an element's arithmetic. Prefill of many tokens and one-token decode use the same per-row arithmetic, so warm and cold give equal bits. Attention softmax reduces over positions in index order. The SIMD path is selected at run time (`is_x86_feature_detected!("avx2")`; NEON is baseline on aarch64) and can be forced to scalar through `Options.kernel`.
- Tokenizer: GPT-2 byte-level BPE from `vocab.json` + `merges.txt`, no prefix space; characters outside the vocabulary fall back to their byte tokens. It must reproduce the reference ids byte for byte (E9). Reference ids: the four cases with ids in `crates/zenz/tests/tokenizer.rs` came from the Hugging Face `tokenizers` reference and may be reused as data; add byte-fallback cases (characters absent from `vocab.json`, e.g. rare kanji, emoji, a private-use tag) whose ids you produce once with the HF `tokenizers` reference on the pinned files (for example a `nix shell` of the flake's pinned nixpkgs `python3Packages.tokenizers`) and record that command in the test's doc comment. Do not derive expected ids from your own tokenizer.
- Scoring: `score` tokenizes prompt and candidates, refuses `TooLong` before any forward pass, reuses the family's cached prefix by longest common token prefix, prefills the rest, and scores all candidates in one tree-attention pass over their token trie (each node attends to the prompt and its ancestors only). Per family, keep LRU-capped slot(s) (a `pub const` cap) so the context-free homophone prompts never evict the context prompts.
- Tests read the Nix-pinned assets from `FLUENTIM_TEST_ASSETS` (the `share/fluentim` directory of `nix build .#fluentim`) through `crates/runtime/tests/support/mod.rs`, and panic with a message naming the variable when it is unset or the files are missing — never skip (E9 ruling). `determinism.rs`: warm vs cold, threads 1 vs 8, scalar vs auto, repeated calls, bit equality; `scoring.rs`: xsmall and small load, a candidate scored in a trie equals it scored alone (bits), `prompt` bytes against hand-written expected strings (spaces, CR/LF, context longer than 40 chars, hiragana→katakana, empty context), empty candidate list.

## Interface contract

- Crate `fluentim-runtime` (lib `fluentim_runtime`) at `crates/runtime`, a workspace member; dependencies only from crates already in `Cargo.lock` plus `libm` 0.2.16.
- `pub struct Options { pub threads: usize, pub kernel: KernelChoice }`; `Default`: `threads` = `std::thread::available_parallelism()` clamped to 1..=8, `kernel` = `KernelChoice::Auto`; `threads == 0` is treated as 1.
- `pub enum KernelChoice { Auto, Scalar }`; `pub enum Kernel { Scalar, Avx2, Neon }` with `pub fn label(self) -> &'static str` returning `scalar`, `avx2` or `neon`. `Auto` selects `Avx2` on x86_64 when AVX2 is detected at run time, `Neon` on aarch64, otherwise `Scalar`. Both derive Clone, Copy, Debug, PartialEq, Eq.
- `pub enum Family { Context, Homophone }` (Clone, Copy, Debug, PartialEq, Eq, Hash): each family has its own KV slot(s); `Context` for conversion-context prompts (with or without left context, including the unconstrained detect scoring), `Homophone` for the context-free homophone prompts.
- `pub enum Scored { Scores(Vec<f32>), TooLong { tokens: usize } }` (Clone, Debug, PartialEq). `Scores`: one value per candidate in input order, the natural-log probability of the candidate's tokens followed by the end-of-sequence token, given the prompt (the quantity `sweet_zenz::Zenz::score` returns). `TooLong`: prompt tokens + the longest candidate's tokens > `n_positions`; `tokens` is that sum. An empty candidate list gives `Scores(vec![])`.
- `pub struct Runtime` (`Send`): `pub fn load(model_dir: &std::path::Path, opts: Options) -> anyhow::Result<Runtime>` (reads `config.json`, `vocab.json`, `merges.txt`, `model.safetensors` unmodified from a Hugging Face style directory; zenz-v3.1-xsmall and zenz-v3.1-small); `pub fn kernel(&self) -> Kernel`; `pub fn n_positions(&self) -> usize`; `pub fn encode(&self, text: &str) -> Vec<u32>`; `pub fn score(&mut self, family: Family, prompt: &str, candidates: &[String]) -> Scored`; `pub fn clear_cache(&mut self)` (drops every KV slot; the next `score` is a cold prefill).
- `pub fn prompt(reading: &str, left_context: &str) -> String`: byte for byte the conversion-context prompt `sweet_zenz::Zenz::prompt` builds — `[U+EE02 + the last 40 characters of the left context with spaces → U+3000 and CR/LF dropped, omitted when empty] U+EE00 + the reading with hiragana → katakana, space → U+3000, CR/LF dropped + U+EE01`. Candidates are normalized the same way (space → U+3000, CR/LF dropped) before tokenizing.
- Determinism: for one model, `score` returns bit-identical values for the same (family, prompt, candidates) whatever `Options.threads`, `KernelChoice`, ISA (x86_64, aarch64) and cache state (warm prefix or cold prefill).

## Intent coverage

- SC5

## Acceptance criteria

1. (SC5) The runtime reads the installed weights unmodified (`scripts/check-nix-output.sh` passes on the built package, which pins their SHA-256), a prompt whose tokens plus the longest candidate exceed 1024 yields `Scored::TooLong` (the hold) in a test instead of a clamped score, and the privacy and provenance checks pass.
2. (E8, held-out) `crates/runtime/tests/length_bound.rs` pins the ruling "The length bound is in tokens: when prompt tokens plus the longest candidate exceed n_positions (1024) the judgment is a hold, never a clamped position; pinned by a test with a prompt just under and just over the bound": with the pinned xsmall model, a prompt/candidate pair totalling exactly 1024 tokens returns finite `Scores`, and 1025 returns `TooLong { tokens: 1025 }`.
3. (E9, held-out) `crates/runtime/tests/tokenizer.rs` pins the ruling "The tokenizer reproduces the pinned vocab.json + merges.txt ids byte for byte, including byte-fallback for characters outside the vocabulary; pinned by a test over fixed strings with reference ids, run against the Nix-pinned model files (not skipped when assets are absent in the Nix check)": fixed strings, including byte-fallback cases, encode to reference ids from the HF `tokenizers` reference, and the test fails when `FLUENTIM_TEST_ASSETS` is unset.
4. Determinism tests pass on x86_64: the same calls give bit-identical scores with threads 1 and 8, with `KernelChoice::Scalar` and `Auto` (AVX2), warm after a shared-prefix call and cold after `clear_cache`, and a candidate scored inside a trie equals it scored alone. Both xsmall and small load and score.
5. The crate uses no fused multiply-add and no std float transcendental methods in non-comment code, depends on no framework, and `crates/runtime/src/lib.rs` docs record what it was written from (N1).

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && test -f crates/runtime/tests/length_bound.rs && test -f crates/runtime/tests/tokenizer.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-runtime && ! grep -rnE 'mul_add|fmadd|vfma|\.exp\(\)|\.tanh\(\)|\.ln\(\)|f(32|64)::(exp|tanh|ln)\b|\b(candle|onnxruntime|ggml|tract)\b' crates/runtime/src | grep -vE '^[^:]+:[0-9]+:[[:space:]]*//' && grep -q 'libm' crates/runtime/Cargo.toml && bash scripts/check-provenance.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-12 — created by planner
- 2026-12-12 — build_T001 (coder): new crate `crates/runtime` (`fluentim-runtime`): safetensors mmap reader (BF16 LE decode), int8 per-output-column quantization in memory, pre-LN GPT-2 forward with `gelu_new` (libm::tanhf), libm expf/logf, one fixed 8-lane reduction order (scalar reference; AVX2 and NEON reproduce it, no FMA), column-split threading via a rayon pool, byte-level BPE tokenizer (per-character merges; load rejects merges crossing a character boundary), per-family LRU KV slots (`KV_SLOTS_PER_FAMILY` = 2) with longest-common-token-prefix reuse, single tree pass over the candidate trie, `TooLong` before any forward pass. Workspace member added; Cargo.lock gains libm 0.2.16 only; `[profile.dev.package.fluentim-runtime] opt-level = 3` so the model tests run in seconds. Tokenizer reference ids generated with HF tokenizers 0.22.2 from the pinned nixpkgs (command in tests/tokenizer.rs). Crate docs record sources (N1); from crates/zenz only the load/prompt/score interface, prompt format (lib.rs prompt fn) and EOS = `</s>`, no BOS were read.
- 2026-12-12 — build_T001 (coder): Verify via `dispatch_driver.py verify`: pass (exit 0; nix build, check-nix-output ok, 14 runtime tests pass, grep clean, check-provenance ok, check-privacy all ok). Extra, not evidence: aarch64 test binaries cross-built from the pinned nixpkgs and run under qemu-aarch64 — NEON kernel == scalar bits unit test, tokenizer, scoring, length_bound and determinism (NEON vs scalar, threads 1/8, warm/cold, xsmall+small) tests pass; scores within ~0.007 of sweet-zenz on 3 sample prompts (scratch comparison).
- 2026-12-12 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
       Running tests/scoring.rs (target/debug/deps/scoring-72be1f56abed239f)
       Running tests/tokenizer.rs (target/debug/deps/tokenizer-3fa3a2109ea75f4e)
     Doc-tests fluentim_runtime
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t001-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
