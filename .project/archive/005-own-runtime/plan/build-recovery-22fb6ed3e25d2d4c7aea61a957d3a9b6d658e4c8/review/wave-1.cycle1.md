# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: immutable patch. Review checkout `verify/wave-1-cycle-2` at 355efcf5a6bf76d77c895c92902fae2bb11e639a (current approved plan after the fourth build plan repair). Identity: `git rev-parse 3bf246a^` = 30662eab44e1b9d5a223cd7271be2a0162752a02 (T001 `base`), `f9be895^` = 07283cbc518fd9bb5d8add82ec6a8701e3a30ccc (T002 `base`), `07ef0a7^` = fc3b39d0ae09991e73a9abcba47a19dff7c752f1 (T003 `base`); `git diff --stat 07ef0a7 HEAD -- . ':!.project'` is empty and `git log 07ef0a7..HEAD -- . ':!.project'` lists no commit, so every product file read from the checkout has its landing blob. INTENT.md, T001–T003 task files and `.project/build/verify-ledger.jsonl` are byte-identical to the previous wave-1 review base 5a342a6 (`git diff --stat 5a342a6 HEAD` over those paths is empty). Verify evidence: the three ledger entries (commits 3bf246a, f9be895, 07ef0a7; `result: pass`, `exit_code: 0`; each `command` equals the task file's Verify block verbatim); no task Verify and no project Verify was re-run.

Re-review reason: PLAN.md's only contract-relevant change since 5a342a6 is Surface contract "fcitx5 IME — T006" step 3 (`crates/fcitx5/tests/config_txt.rs unchanged` → `the config key list pinned by crates/fcitx5/tests/config_txt.rs gains no key; only the two threshold default values may change with a recorded re-fit`; owner ruling 「文言も直して承認（推奨）」). That surface is delivered by T006 (wave 4) and proves SC3, which no wave-1 task owns. Checked against wave 1 anyway: `git diff --stat 30662ea 07ef0a7 -- crates/fcitx5/tests/config_txt.rs crates/fcitx5/src/config.rs crates/rule/src/values.rs crates/fcitx5/tests/dbus_harness.py` is empty, so wave 1 adds no config.txt key and changes no threshold default; T002's IME change is the `FLUENTIM_RUNTIME` environment variable only (crates/fcitx5/src/lib.rs), consistent with the new wording. Wave 1's own surface ("evaluation command — T003", SC1) is unchanged in PLAN.md and is judged below. Intent coverage (SC1 → T003/AC1, SC5 → T001/AC1) and Held-out checks (E1 → T003, E8/E9 → T001) are unchanged.

## T001 — 自前のランタイムのクレートを書く — safetensors を直接読み int8 に量子化、決定的な scalar・AVX2・NEON の計算、トークナイザ、候補の木の採点、族ごとの KV の枠、1024 トークンの上限: pass

- ✅ T001/AC1 — ledger (commit 3bf246a, sidecar task-t001-verify, exit 0): `check-nix-output: ok` (the script pins `model.safetensors` SHA-256 at scripts/check-nix-output.sh:25,104-112), `bound_is_in_tokens_and_holds_past_it ... ok`, `check-provenance: ok`, `check-privacy: すべて ok`. Weights are mmapped read-only and decoded in memory (crates/runtime/src/safetensors.rs `SafeTensors::open`/`f32`); `TooLong` is returned before any forward pass (crates/runtime/src/lib.rs `score`, `total > self.model.dims.positions`).
- ✅ T001/AC2 — crates/runtime/tests/length_bound.rs: 1017+7 = 1024 gives finite `Scores`, 1017+8 and 1024+1 and 1025+0 give `TooLong { tokens: 1025 }`; ledger `bound_is_in_tokens_and_holds_past_it ... ok`.
- ✅ T001/AC3 — crates/runtime/tests/tokenizer.rs: 12 fixed cases incl. byte fallback (U+20BB7, regional indicators, U+F0000) with reference ids from HF tokenizers 0.22.2 (command in the doc comment); tests/support/mod.rs panics naming `FLUENTIM_TEST_ASSETS` when unset or files missing; ledger `matches_reference_ids ... ok`, `small_shares_the_vocabulary ... ok`.
- ✅ T001/AC4 — crates/runtime/tests/determinism.rs `check()`: scalar threads 1 reference vs scalar threads 8, Auto (AVX2) threads 1 and 8, warm and cold after `clear_cache`, repeated calls, for xsmall and small; tests/scoring.rs trie-vs-alone; ledger `xsmall_bits_are_fixed`, `small_bits_are_fixed`, `xsmall_loads_and_scores_trie_as_alone`, `small_loads_and_scores_trie_as_alone`, `simd_matches_scalar_bits` all ok.
- ✅ T001/AC5 — Verify grep for `mul_add|fmadd|vfma|.exp()|.tanh()|.ln()|f32::exp…|candle|onnxruntime|ggml|tract` over crates/runtime/src passed (exit 0); kernel.rs uses `_mm256_mul_ps`+`_mm256_add_ps` and `vmulq_f32`+`vaddq_f32`; transcendentals are `libm::expf/logf/tanhf` (model.rs attention softmax, `log_probs`, `gelu`); crates/runtime/Cargo.toml has `libm` 0.2.16 only beyond existing lock entries; lib.rs `//!` "What this crate was written from" names sources and states it is not derived from `crates/zenz`.
- ✅ T001/IF1 — Cargo.toml members gain `crates/runtime`; Cargo.lock gains `fluentim-runtime` and `libm` 0.2.16 only.
- ✅ T001/IF2, T001/IF3, T001/IF4, T001/IF5 — lib.rs: `Options` with `Default` clamping `available_parallelism` to 1..=8 and `threads.max(1)` at load; `KernelChoice`/`Kernel` derive Clone, Copy, Debug, PartialEq, Eq with `label()`; `Kernel::detect` picks AVX2 by run-time detection, NEON on aarch64; `Family` derives Hash; `Scored` derives Clone, Debug, PartialEq; empty candidates return `Scores(vec![])`; ledger `options_default`, `empty_candidate_list` ok.
- ✅ T001/IF6 — `Runtime::load/kernel/n_positions/encode/score/clear_cache` present with the contracted signatures; `Send` proven by T002's `engine_is_send ... ok` (Engine holds a `Runtime`).
- ✅ T001/IF7 — `prompt` in lib.rs (40-char tail, U+EE02/EE00/EE01, hiragana U+3041..=U+3096 → +0x60, `clean` for spaces/CR/LF); candidates `clean`ed before tokenizing; ledger `prompt_bytes`, `candidates_are_cleaned_like_the_prompt` ok; byte equality with sweet-zenz proven by T002 `prompt_matches_sweet_zenz_byte_for_byte ... ok`.
- ✅ T001/IF8 — determinism tests above plus T003's qemu-aarch64 hash equality (same `score-dump hash: bfceb4f8fd0daa2f`).

Warnings (non-blocking):
- crates/runtime/tests/determinism.rs `families_keep_their_own_slots` cannot fail on eviction (its own comment: "the scores are the same either way"); per-family slot separation is shown only by code reading (lib.rs `slots: HashMap<Family, Vec<Slot>>`, `KV_SLOTS_PER_FAMILY = 2`). Not a stated acceptance criterion.
- The coder Log records reading the `crates/zenz` load/prompt/score interface, prompt format and EOS token; the task allowed reusing that interface and the prompt bytes. N1 comparison (below) found no copied structure.

Contract violations (blocking):
- none — changed paths are Cargo.toml, Cargo.lock, crates/runtime/** (all under declared `files`, `crates/runtime/src` covers kernel.rs, model.rs, safetensors.rs, tokenizer.rs) and the task file (only status/agent/base and appended Log).

## T002 — 判定の層に採点器の継ぎ目を入れる — sweet-zenz と自前のランタイムを選べる ScorerKind、採点の記録、長さの上限の保留（HoldReason::LengthBound）、IME の環境変数 FLUENTIM_RUNTIME、メモの LRU 上限: pass

- ✅ T002/AC1 — crates/rule/src/engine.rs `ScorerKind::DEFAULT = SweetZenz`, `Engine::load` delegates to `load_with(…, DEFAULT, Options::default())`; the sweet-zenz path keeps call order and `Zenz::prompt`; own backend passes `Family::Context` for full/truncated/detect and `Family::Homophone` in `homophone_gap`; ledger (commit f9be895, exit 0) `sweet_zenz_engine_logs_scores_and_load_is_sweet_zenz`, `own_engine_judges_with_families_and_agrees_with_sweet_zenz` ok; "judges exactly as before" also shown by T003's `--compare eval/baseline/x86_64-xsmall-reduced.txt` → `compare: identical`.
- ✅ T002/AC2 — `bound_response` returns the draft segmentation with `length_bound: true` after any `TooLong`; rule.rs `hold_reasons` returns `[LengthBound]` per segment; crates/input/src/lib.rs skips the leading-punctuation flush when `length_bound`; ledger `length_bound_holds_every_segment_with_only_length_bound`, `own_engine_past_the_bound_returns_length_bound`, `length_bound_never_flushes_implicitly` (no commit while typing, Enter commits all) ok.
- ✅ T002/AC3 — crates/rule/tests/scorer_seam.rs asserts byte equality of prompts over the fixed set and `d <= 0.05` per candidate; ledger `prompt_matches_sweet_zenz_byte_for_byte`, `own_engine_judges_with_families_and_agrees_with_sweet_zenz` ok (Log: max |Δ| 0.011 nats).
- ✅ T002/AC4 — crates/fcitx5/src/lib.rs `RUNTIME_ENV`, `scorer_from_env`, read in `load_model` (start and `select_model`); ledger shows both D-Bus harness runs passing (`ALL PASSED`; own run logs `zenz model small loaded from … (runtime: own, kernel: avx2)`), `runtime_env_values ... ok`, config_txt tests ok; crates/fcitx5/tests/config_txt.rs not in the diff.
- ✅ T002/AC5 — `MEMO_CAP`, `SEGMENT_CANDS_CAP`, `HOMOPHONE_CAP` (4096) `pub const` with `Lru` eviction of the oldest-used entry; Verify ran `cargo test -p fluentim-rule -p fluentim-input -p sweet-fcitx5 -p fluentim-eval -p fluentim-runtime`, exit 0.
- ✅ T002/IF1, T002/IF2, T002/IF3, T002/IF4, T002/IF5, T002/IF6, T002/IF7, T002/IF8 — consumed unchanged from T001 (crates/rule/Cargo.toml gains the `fluentim-runtime` path dependency); see T001 evidence.
- ✅ T002/IF9 — `ScorerKind { SweetZenz, Own }` with derives, `DEFAULT`, `key`, `parse`; `scorer_kind_parse_and_key_round_trip ... ok`.
- ✅ T002/IF10 — `load_with`, `scorer()`, `kernel()` (None for sweet-zenz) in engine.rs; asserted in scorer_seam.rs.
- ✅ T002/IF11 — `set_score_log`/`take_score_log`, `ScoreCall` with the four fields and derives; logged in `call_scorer` only (memo hits excluded); sweet-zenz logs `Scored::Scores`; re-exported in crates/rule/src/lib.rs.
- ✅ T002/IF12 — `Response.length_bound`, `HoldReason::LengthBound` added last; `hold_reasons` behaviour as above.
- ✅ T002/IF13 — unknown value prints `fluentim: unknown FLUENTIM_RUNTIME {v}; using {default}`; load lines carry `(runtime: key[, kernel: label]; system.dict: …)` and the small-model form; no config.txt key; docs/walkthrough.md documents `FLUENTIM_RUNTIME`.

Warnings (non-blocking):
- No test exercises LRU eviction or the "evicted entry recomputes to the same value" claim; `Lru::insert` scans the whole map (4096 entries) on every insert once full, which runs on the IME judgment path for `segment_cands`/`homophone`. Worth a look when T004 measures p95.
- An own-runtime `FLUENTIM_ZENZ` pointing at a `.swz` file fails to load and the IME reports `zenz model not found` without saying why; documented in docs/walkthrough.md.

Contract violations (blocking):
- none — all 18 changed product paths are in `files`; task file changed only status/agent/base and appended Log.

## T003 — 評価コマンドで自前のランタイムを測る — --runtime と --kernel、黄金のスコアのハッシュ（温かい・冷たい）、長さの保留の数、x86_64 と qemu-aarch64 で同じハッシュ: pass

- ✅ T003/AC1 — ledger (commit 07ef0a7, sidecar task-t003-verify, exit 0): the Verify chain ran two own reduced runs (comparable parts `cmp` equal), `--kernel scalar` (`feature path: scalar`) and `--threads 1` with `grep -qx "$h"`, `cold-prefill hash` equal to `score-dump hash`, and a fresh `.#eval-aarch64` qemu run with `feature path: neon`, `emulation: qemu-aarch64` and the same hash line; printed report shows `score-dump hash: bfceb4f8fd0daa2f`, `cold-prefill hash: bfceb4f8fd0daa2f`.
- ✅ T003/AC2 — crates/eval/tests/golden_bits.rs compares `to_bits` of every score for (1, Scalar) vs (8, Scalar), (1, Auto), (8, Auto), incl. a shared prefix then `clear_cache` cold call; ledger `scalar_and_simd_paths_give_the_same_bits_at_any_thread_count ... ok`.
- ✅ T003/AC3 — Verify `--compare eval/baseline/x86_64-xsmall-reduced.txt | grep -qx 'compare: identical'` in the exit-0 chain; header-less reports rerun as sweet-zenz (compare.rs `recorded_runtime`).
- ✅ T003/AC4 — printed report has `runtime: own`, `feature path: avx2`, `length-bound holds: 0`, `== golden ==` with four lines; eval/baseline/own-x86_64-xsmall-reduced.txt and own-aarch64-xsmall-reduced-qemu.txt committed, differing only in header lines 4–7 (`diff`), both `score-dump hash: bfceb4f8fd0daa2f`; `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` identical in the Verify chain.
- ✅ T003/AC5 — docs/evaluation.md documents `--runtime`, `--kernel`, `runtime:`, feature paths, `length-bound holds:`, `== golden ==` with the hash definition, cold-prefill, and the two reduced files; `grep -nE 'own-x86_64-xsmall\.txt|remeasured|測り直' docs/evaluation.md` finds nothing; no `crates/runtime` path and no latency report in 07ef0a7.
- ✅ T003/IF1, T003/IF2, T003/IF3, T003/IF4, T003/IF5, T003/IF6, T003/IF7, T003/IF8, T003/IF9, T003/IF10, T003/IF11, T003/IF12 — consumed from T001/T002 unchanged (crates/eval uses `Engine::load_with`, `kernel()`, `set_score_log`/`take_score_log`, `Response.length_bound`); see T001 and T002 evidence.
- ✅ T003/IF13 — cli.rs `--runtime`, `--kernel`, usage error for `--kernel scalar` with sweet-zenz, `canonical_args` ends ` --kernel auto|scalar`, `runtime_options()` = `{ threads: --threads, kernel }`; report `args: … --latency-passes 0 --kernel auto`.
- ✅ T003/IF14 — lib.rs `header_section_with`: `runtime:` after `emulation:`, own `feature path:` from the loaded `Kernel::label()`, sweet-zenz keeps `machine::feature_path()`; `the_header_names_the_runtime_after_the_emulation_line ... ok`.
- ✅ T003/IF15 — compare.rs prepends `--runtime` from the header (none → sweet-zenz); crates/eval/tests/golden.rs pins the rule.
- ✅ T003/IF16 — typing.rs `section_with_length_bound` counts `Recording.length_bound` over the typing replay only; golden section after `distributions`, before `latency`, exactly four lines (golden.rs `section`).
- ✅ T003/IF17 — golden.rs encoding matches the contract byte for byte (family byte, u32 LE lengths, `to_bits` LE, `0xFFFFFFFF` + tokens); `rescore_cold` uses a separately loaded `Runtime` with `clear_cache()` before each call; ledger `the_cold_prefill_hash_encodes_the_rescored_results ... ok`.
- ✅ T003/IF18 — both reduced reports committed with equal `score-dump hash:` lines.

Warnings (non-blocking):
- Both committed reduced reports carry `commit: …-dirty` in the header (preserved-run provenance); the header is outside the compared part, so `--compare` is unaffected.
- The Verify's `mktemp -d` directory is never removed.

Contract violations (blocking):
- none — all 18 changed product paths are in `files`; task file changed only status/agent/base and appended Log.

## Intent coverage

### SC1 — The evaluation command run against the own runtime prints the same golden score-dump hash across two runs, across the SIMD and scalar paths, between warm-cache and cold-prefill scoring, and on x86_64 and under qemu-aarch64 (charter SC2 for the own engine).: pass
- ✅ T003 Verify (ledger 07ef0a7, exit 0): two runs, `--kernel scalar` vs auto (`avx2`), warm `score-dump hash` = `cold-prefill hash`, fresh qemu-aarch64 (`neon`) run — all `score-dump hash: bfceb4f8fd0daa2f`; committed x86_64 and aarch64 reduced reports carry the same line.
- ✅ E1 (held-out): crates/eval/tests/golden_bits.rs `scalar_and_simd_paths_give_the_same_bits_at_any_thread_count ... ok` in the T003 ledger; the hash encodes `f32::to_bits` (golden.rs `entry`).
- ✅ E2 (criterion SC1): `--threads 1` run printed the same hash as the default `--threads 8`; projections split by output column only (model.rs `project`), attention by (row, head).
- ✅ E3 (criterion SC1): `cold-prefill hash` equals `score-dump hash` in the Verify run and both committed reports.
- ✅ E4 (criterion SC1): cross-ISA identity is shown for the own runtime only; sweet-zenz baselines (`eval/baseline/aarch64-xsmall-reduced-qemu.txt`, `x86_64-xsmall-reduced.txt`) unchanged in this wave.
- ✅ N1 (judgment): compared crates/runtime/src with crates/zenz/src. No shared type or function names beyond the GPT-2 vocabulary (`Tokenizer`, `encode`, `load`): zenz has `Q8Matrix`, `KvCache`, `forward_tree(tokens, parents, cache, logits_from)`, `ForwardScratch`, `pre_tokenize` with character classes, `bytes_to_unicode` built from chained ranges plus `bs.contains`; the runtime has `Linear` (per-output int8 + scale), `Memory`, `Row { token, position, sees }`, a single `dot` with a fixed 8-lane fold, a per-character BPE with a load-time merge-boundary check, and `byte_chars` from a single loop. `prompt` differs in structure (shared `clean` helper vs inline match). lib.rs `//!` records the sources and that it is not derived from `crates/zenz`.

### SC5 — The installed weights match their pinned SHA-256 unmodified, a prompt beyond the length bound yields a hold in a test rather than a clamped score, and the privacy, provenance and Nix output checks pass.: pass
- ✅ T001 Verify (ledger 3bf246a, exit 0): `check-nix-output: ok` (SHA-256 pinned at scripts/check-nix-output.sh:25,104-112), `check-provenance: ok`, `check-privacy: すべて ok`; length bound refused as `Scored::TooLong` and, through T002, held as `[HoldReason::LengthBound]` (`own_engine_past_the_bound_returns_length_bound ... ok`).
- ✅ E8 (held-out): crates/runtime/tests/length_bound.rs `bound_is_in_tokens_and_holds_past_it ... ok` (1024 scores, 1025 → `TooLong { tokens: 1025 }`).
- ✅ E9 (held-out): crates/runtime/tests/tokenizer.rs `matches_reference_ids ... ok`, `small_shares_the_vocabulary ... ok`, against the Nix-pinned files; fails when `FLUENTIM_TEST_ASSETS` is unset (support/mod.rs panic).
- ✅ N3 (criterion SC5): safetensors mmapped read-only, BF16 decoded and quantized in memory; `git grep -nE 'File::create|fs::write|OpenOptions|create_dir|std::net|Command'` over crates/runtime and crates/eval/src/golden.rs finds nothing.
- ✅ N7 (criterion SC5): strict-generated privacy check `すべて ok` in all three task ledgers (no network, `Command::new` count 0, no file-write API outside the log writer, no windows).

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T002 LRU eviction untested and O(n) per insert when full (check in T004's p95 measurement); T001 `families_keep_their_own_slots` cannot detect eviction; committed own reduced reports carry a `-dirty` commit in the header.
- surface contract: the changed fcitx5 IME step 3 wording is owned by T006/SC3; wave 1 touches neither the pinned config key list nor the threshold defaults, so it remains consistent.
- prohibitions checked: N2 (Cargo.lock gains only `libm`, `fluentim-runtime`; no framework, no GPU), N4 (no change to thresholds or crates/rule/src/values.rs in any task diff), N5 (sweet-zenz stays default; both D-Bus harness runs pass in the T002 ledger).
