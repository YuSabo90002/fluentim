# Evidence — pitfalls

Dimension: pitfalls
Questions assigned: Own CPU runtime for the zenz-v3.1 (GPT-2-style) weights: file format (safetensors/GGUF), incremental KV reuse across keystrokes, int8 or f32, determinism across x86_64/aarch64, staying within the current latency.; Order of replacement that keeps every milestone usable and measurable.

## Finding: Today's zenz scores already differ by ISA — x86_64 AVX2+FMA kernels vs a scalar path on aarch64

- **Claim**: The int8-weight matmul in `crates/zenz/src/kernels.rs:144-165` takes `matmul_q8_avx2` (FMA accumulation, `_mm256_fmadd_ps`, lines 211-330) only when the x86 CPU reports `avx2` and `fma`; every other CPU, including all aarch64, takes `matmul_q8_generic` (lines 168-209: scalar `acc[c] += a * f32::from(qw[c])`, separate multiply and add, a different accumulation order). There is no aarch64 SIMD path for the q8 matmul. So the same weights and prompt yield different f32 log-probabilities on x86_64-AVX2, on x86_64 without AVX2, and on aarch64.
- **Source**: `crates/zenz/src/kernels.rs:144-165, 168-209, 211-330` (read at HEAD 2562180 lineage, branch gsd-path/M004)
- **Confidence**: high
- **Why it matters here**: Charter success criterion 2 requires the evaluation to print the same numbers on x86_64 and aarch64; the current engine cannot meet that, so the baseline is per-ISA, and a margin near threshold 3.0 or gap near 1.39 can flip a flush decision by machine.

## Finding: Transcendentals come from two different sources — a custom AVX2 polynomial and glibc's runtime-selected expf

- **Claim**: On x86 with AVX2+FMA, GELU and the log-normalizer use `exp_ps_avx2`, a Cody-Waite + degree-5 polynomial "accurate to < 1e-6 relative error" (`kernels.rs:917-937, 956-999, 1001-1010`); otherwise they call Rust `f32::exp`, which links the platform libm. glibc's x86_64 `expf` is an ifunc that selects an FMA-compiled or SSE2 build at load time (`sysdeps/x86_64/fpu/multiarch/e_expf.c`: `#include "ifunc-fma.h"`, `libc_ifunc_redirected (__redirect_expf, __expf, IFUNC_SELECTOR ())`), and aarch64 uses yet another build. Rust's own semantics (RFC 3514) guarantee IEEE results only for `+ - * / sqrt mul_add`, not for libm functions, and Rust does not contract `a*b+c` into FMA by default.
- **Source**: `crates/zenz/src/kernels.rs:917-1010`; https://raw.githubusercontent.com/bminor/glibc/master/sysdeps/x86_64/fpu/multiarch/e_expf.c (mirror of glibc master, opened); https://rust-lang.github.io/rfcs/3514-float-semantics.html; https://users.rust-lang.org/t/on-getting-floating-points-deterministic/142232
- **Confidence**: high
- **Why it matters here**: A bit-identical own runtime must implement exp/tanh/ln itself in plain IEEE ops (fixed operation order, explicit `mul_add` or none, same code on both ISAs) instead of calling libm or per-ISA polynomial variants; otherwise SC2 fails in the last ulp and calibration near the threshold is machine-dependent.

## Finding: Bit-identical results need a fixed reduction order per output element, independent of how many tokens are processed or cached

- **Claim**: Thinking Machines attribute LLM inference nondeterminism to floating-point non-associativity when the reduction order changes with batch shape, and require that "the reduction order for each element must be fixed regardless of the batch-size of the kernel", including identical order whether 0 or 999 tokens are already in the KV cache; reducing cached K/V separately from new tokens breaks it. Their batch-invariant kernels gave 1000 identical completions versus 80 distinct ones, at about 20% matmul slowdown.
- **Source**: https://thinkingmachines.ai/blog/defeating-nondeterminism-in-llm-inference/
- **Confidence**: high
- **Why it matters here**: With KV reuse across keystrokes, a score computed from a warm cache must equal the score from a cold prefill, or the cut-off judgment depends on the typing history (BackSpace, model reload, cache eviction) and the replay is not reproducible. fluentim's attention already varies the row count per call (tree attention over candidates, `model.rs:280-330`, micro-kernels per row count R=1..6 at `kernels.rs:234-257`), so the own runtime should test cached-vs-uncached equality bit for bit.

## Finding: Integer accumulation is the practical route to cross-ISA identity, with a saturation trap on plain AVX2

- **Claim**: Upstream sweet-ime v1.4.1 moved activations to int8 (group 32, int32 accumulation) and dispatches per CPU among `avx512-vnni`, `avx-vnni`, `avx2`, `neon-dotprod`, `neon`, `generic` (`upstream crates/zenz/src/kernels.rs:793-865`); its AVX2 path uses `_mm256_maddubs_epi16` (lines 1731-1741), and PMADDUBSW adds adjacent u8×s8 products and saturates to int16. With symmetric weights in ±127 and |x| ≤ 127, 2·127·127 = 32258 stays below 32767, so exact integer sums are equal across kernels; a weight or activation of −128 or an asymmetric scheme can saturate on AVX2 only. The f32 dequantization (scale multiply, group sums) must then still follow one fixed order. Upstream reports AJIMEE xsmall 153→155 and small 170→172/200 after the change (per the prior comparison report).
- **Source**: /tmp/claude-1000/s/310953196983/scratchpad/upstream/sweet-ime/crates/zenz/src/kernels.rs:25-45, 793-865, 1731-1741; https://www.felixcloutier.com/x86/pmaddubsw; /tmp/claude-1000/s/310953196983/scratchpad/zenz-usage-report.md §2
- **Confidence**: medium
- **Why it matters here**: int8 activations can give both speed (latency veto) and determinism, but they shift scores, so switching f32→int8 is itself a calibration-changing step; the equality of integer kernels across ISAs is unverified until a cross-ISA test runs (no source shows it measured).

## Finding: The cut-off thresholds are uncalibrated against anything in the repository and break on any numeric change

- **Claim**: Defaults `threshold_nats 3.0`, `strong_nats 1.39` (`crates/rule/src/rule.rs:56`, documented in `crates/fcitx5/src/config.rs:15-18` and `README.md` 設定 section as "測定で決めた既定値") were measured on zenz-v3.1 xsmall with v0.8.6 f32 kernels, n-best 10, k 5, no mix; neither data nor script is in the repository. `zenz_model = small` is selectable (`config.rs:259-262`) with the same thresholds, while upstream uses per-model margins differing up to 3× (xsmall 3.0 vs small 1.0 generate margin). Tests only pin the default values, not their correctness.
- **Source**: `crates/rule/src/rule.rs:43-57, 88-92`; `crates/fcitx5/src/config.rs:15-18, 259-262`; /tmp/claude-1000/s/310953196983/scratchpad/zenz-usage-report.md §4
- **Confidence**: high
- **Why it matters here**: Any replacement of kernels, tokenizer, candidate set or the cut-off statistic (prefix probability) invalidates the margin scale; the baseline must record margin/gap distributions and the calibration method (SC4), and the small-model path should be treated as uncalibrated in the baseline.

## Finding: KV reuse is invalidated at the front by the sliding 40-character left context and absolute positions

- **Claim**: The prompt is `[EE02 + last 40 chars of committed text] EE00 + reading EE01` (`crates/zenz/src/lib.rs:21-25, 82-104`); the cache is reused only for the common token prefix (`lib.rs:127-141, 206-220`). Each commit that slides the 40-char window changes the first tokens, so the whole prefix is recomputed; GPT-2 uses absolute (learned) position embeddings, so cached K/V cannot be shifted to a new offset. BackSpace or edit-mode changes inside the reading are handled correctly today because the comparison is on token ids, not characters. The single cache slot is shared between the full prompt and the context-free homophone prompt (`lib.rs:36-39`, `crates/rule/src/engine.rs:314-326`), so they evict each other.
- **Source**: `crates/zenz/src/lib.rs:21-39, 82-141, 206-220, 284-292`; `crates/rule/src/engine.rs:314-326`; https://huggingface.co/docs/transformers/model_doc/gpt2 ("Pad inputs on the right because GPT-2 uses absolute position embeddings.")
- **Confidence**: high
- **Why it matters here**: An own runtime should key caches by token ids (BPE can re-tokenize the last tokens when a character is appended), keep separate slots per prompt family, and consider a context window that changes only at commit boundaries, or latency after every flush is a cold prefill.

## Finding: Positions beyond n_positions are silently clamped

- **Claim**: zenz-v3.1-xsmall `config.json` has `n_positions 1024`, `n_layer 6`, `n_embd 512`, `n_head 8`, `vocab_size 6000`, `gelu_new`; the forward pass clamps `pos = (...).min(self.cfg.n_positions - 1)` (`crates/zenz/src/model.rs:341`) instead of failing, so a prompt plus candidate over 1024 tokens reuses the last position embedding and yields meaningless scores without an error.
- **Source**: https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/blob/main/config.json; `crates/zenz/src/model.rs:61, 341`
- **Confidence**: high
- **Why it matters here**: A held (unflushed) reading grows; the own runtime needs an explicit length bound and a defined judgment (e.g. hold or force) past it, and the evaluation should include long-reading cases.

## Finding: Memory grows without bound in the judge memos; KV memory is modest but multiplies per slot

- **Claim**: `segment_cands: HashMap<String, Vec<String>>` and `homophone: HashMap<String, f64>` (`crates/rule/src/engine.rs:145-147`) are inserted at lines 216 and 325 and never cleared (only `memo` is cleared, line 178). f32 KV per token is 2·n_layer·n_embd·4 bytes = 24 KiB for xsmall (6×512) and 72 KiB for small (12×768), i.e. 24 / 72 MiB per full 1024-token slot.
- **Source**: `crates/rule/src/engine.rs:145-147, 175-180, 211-218, 314-326`; config values from https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/blob/main/config.json and the 12/768 small shape in /tmp/claude-1000/s/310953196983/scratchpad/zenz-usage-report.md §2
- **Confidence**: high
- **Why it matters here**: An IME process lives for the whole session; the own runtime and judge should cap memos (LRU) and slots, and the evaluation should report resident memory alongside latency so a "not worse" switch does not hide growth.

## Finding: Replay metrics depend on machine speed if they go through the asynchronous worker

- **Claim**: The judge worker keeps only the latest request and never cancels a running job (`crates/fcitx5/src/worker.rs:91-98`); stale results are discarded by generation/reading comparison (`crates/input/src/lib.rs:1014-1017`). Matmuls run on a rayon pool of min(cores, 8) threads (`crates/zenz/src/kernels.rs:7-19`).
- **Source**: `crates/fcitx5/src/worker.rs:85-98`; `crates/input/src/lib.rs:1014-1017`; `crates/zenz/src/kernels.rs:7-19`
- **Confidence**: high
- **Why it matters here**: For SC2 the replay must judge synchronously at every keystroke (no dropped results), and latency p50/p95 must be measured separately with a pinned thread count on the same machine; column-parallel splitting keeps numeric results independent of thread count today, and the own runtime must keep that property.

## Finding: Evaluation leakage — zenz training data includes Japanese Wikipedia, and AJIMEE-Bench comes from Wikipedia edit history

- **Claim**: The zenz-v3.1 xsmall and small model cards are empty (license cc-by-sa-4.0, 22.5M / 90.5M params, BF16 tensors); the earlier zenz-v2.5 card says it was built from zenz-v2.5-dataset, whose sources are a Japanese Wikipedia archive retrieved February 2024 and llm-jp-corpus-v3 `ja_cc/level0/CC-MAIN-2023-40` (~190M context–input–output pairs). AJIMEE-Bench's 200 items are sampled from the test data of the 日本語Wikipedia入力誤りデータセット (v2), which was extracted from Wikipedia's revision history; no source states that evaluation sentences were excluded from training.
- **Source**: https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall; https://huggingface.co/Miwa-Keita/zenz-v3.1-small; https://huggingface.co/Miwa-Keita/zenz-v2.5-small; https://huggingface.co/datasets/Miwa-Keita/zenz-v2.5-dataset; https://github.com/azooKey/AJIMEE-Bench; https://aclanthology.org/2020.acl-srw.31
- **Confidence**: medium
- **Why it matters here**: v3.1's training set is undocumented, so overlap is a likely risk, not a proven one. A Wikipedia- or Common-Crawl-derived typing corpus would show inflated confidence (larger margins), and thresholds calibrated on it would flush too eagerly on unseen text; relative baseline-vs-new comparisons on the same weights are less affected than calibration. Prefer replay text outside those sources or dated after February 2024, and report AJIMEE as a relative, not absolute, number.

## Finding: Pre-converting the weights at build time may turn "installed unmodified" into an adaptation under CC BY-SA 4.0

- **Claim**: HF zenz-v3.1-xsmall ships only `model.safetensors` (45 MB, BF16 for 22.5M params), `vocab.json`, `merges.txt` and config files — no GGUF. CC BY-SA 4.0 §2(a)(4) says technical modifications to use the material in other media and formats "never produces Adapted Material", but Adapted Material is material "translated, altered, arranged, transformed, or otherwise modified"; §3(a)(1) requires indicating modifications, and §3(b) requires the same licence for adaptations. `nix/package.nix:47-55` currently installs a notice saying "The model files are installed unmodified" (quantization happens in memory at load, `crates/zenz/src/model.rs:170-200`).
- **Source**: https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/tree/main; https://creativecommons.org/licenses/by-sa/4.0/legalcode.en; `nix/package.nix:40-56`; `crates/zenz/src/model.rs:1, 170-200`
- **Confidence**: medium
- **Why it matters here**: If the own runtime ships a build-time converted or int8-quantized file (format or GGUF-like), the installed zenz notice must change to state the modification and keep CC BY-SA 4.0 on that file; whether quantization is a mere format shift is a legal judgment no source settles. Keeping safetensors as the shipped artifact and quantizing in memory avoids the question.

## Finding: The privacy and provenance gates constrain the runtime and the evaluation data

- **Claim**: `scripts/check-privacy.sh` forbids tracked `*.jsonl` (except pipeline ledgers) and any `*.tsv` not named in `scripts/privacy-tsv-allowlist.tsv` (lines 13-21, 151, 260-271), file-write APIs in `crates/fcitx5`, `crates/input/src`, `crates/rule/src` (check 3), and audits dependency sources for `Command::new`, sockets and `Library::new` dlopen (check 5). `scripts/check-provenance.sh:61` forbids tracked `*.dict *.dic *.safetensors *.swz *.gguf`. Upstream v1.4.1's `q8cache.rs` writes quantized weights to `$XDG_CACHE_HOME/sweet-ime/*.q8`.
- **Source**: `scripts/check-privacy.sh:1-75, 151, 257-271`; `scripts/check-provenance.sh:60-62`; /tmp/claude-1000/s/310953196983/scratchpad/zenz-usage-report.md §2 (q8cache)
- **Confidence**: high
- **Why it matters here**: A weight cache file at run time is vetoed; any pre-packed format must be produced at Nix build time and read from the store. Vendored corpora or AJIMEE data need an allowlist row (or a non-banned extension), and new crates (safetensors/half/gemm-style) will change the check-5 allowlist.

## Finding: The final "no sweet-ime" grep collides with the provenance gate and two licence files

- **Claim**: `LICENSE:3` reads "Copyright (c) 2026 Sweet IME contributors" and `scripts/check-provenance.sh` requires that exact line, the import commit message, and README mentions of `sweet-ime` (lines 36-56); `assets/licenses/sudachidict.txt:11` says "Changes: Sweet IME selects nouns…". The charter SC1 regex (case-insensitive `sweet[-_ ]?(ime|…)`) matches both lines. MIT requires the notice in "all copies or substantial portions of the Software", and the git history keeps the imported code.
- **Source**: `LICENSE:1-8`; `scripts/check-provenance.sh:1-56`; `assets/licenses/sudachidict.txt:1-11`; `git grep -n -i -c -E 'sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_'` (largest counts: `crates/fcitx5/cpp/engine.cpp` 52, `sweet_ime.h` 34, `ffi.rs` 30)
- **Confidence**: high
- **Why it matters here**: The last milestone must rewrite check-provenance.sh, LICENSE and the SudachiDict changes note together, and keep the MIT notice in README's history section (the SC1 exemption) for as long as any derived code or history is distributed; removing the notice while a ported kernel remains would breach MIT.

## Finding: Third-party data notices must survive the dictionary-tool replacement

- **Claim**: Mozc `dictionary_oss/README.txt` requires that every copy, original or modified, keep the NAIST IPAdic copyright notice and that ICOT's "NO WARRANTY" section always appear; SudachiDict is Apache-2.0 ("includes UniDic and a part of NEologd"), and from v202610 its binary format moved V0→V1 with raw sources under `sudachidict-raw/v1` and V0 to be discontinued; SCOWL/ESDB requires its copyright and permission notice in all copies and supporting documentation. fluentim already fetches Sudachi raw `v1/20261015` (`nix/package.nix:26-29`) and installs the Mozc README, SudachiDict and English-word notices (`nix/package.nix:134-139`).
- **Source**: https://github.com/google/mozc/blob/master/src/data/dictionary_oss/README.txt; https://github.com/WorksApplications/SudachiDict; `assets/licenses/english-words.txt:1-12`; `nix/package.nix:19-29, 122-139`
- **Confidence**: high
- **Why it matters here**: An own dictionary compiler must keep installing these notices and update the Apache-2.0 "Changes" statement (it currently describes Sweet IME's selection), and should read the v1 raw CSV layout, since V0 sources will disappear.

## Finding: Gradual replacement with coexistence is the documented low-risk pattern

- **Claim**: Fowler's Strangler Fig note says big rewrites "go down in flames most of the time", prefers moving behaviour piece by piece into new code while the legacy runs, and accepts the cost of transitional architecture that lets old and new coexist because "the reduced risk and earlier value from the gradual approach outweigh its costs".
- **Source**: https://martinfowler.com/bliki/StranglerFigApplication.html
- **Confidence**: medium
- **Why it matters here**: Matches the charter veto on big-bang replacement; in fluentim the coexistence seam is the `Judge` boundary (`fluentim-rule` over `sweet-zenz`) so old and new runtimes can be compared on identical replays before switching.

## Assigned questions — answers

- Own CPU runtime for the zenz-v3.1 (GPT-2-style) weights: file format (safetensors/GGUF), incremental KV reuse across keystrokes, int8 or f32, determinism across x86_64/aarch64, staying within the current latency. → Pitfalls: (1) format — HF publishes only BF16 `model.safetensors` (no GGUF); reading it directly and quantizing in memory avoids both a runtime cache file (privacy veto; upstream q8cache) and the CC BY-SA adaptation question; any pre-packed format must be built in Nix and carry a modification notice (CC BY-SA 4.0 legal code; `nix/package.nix:47-55`). (2) KV reuse — key by token ids, keep separate slots for the context prompt and the homophone prompt, and expect a full recompute whenever the 40-char context window slides, since GPT-2 positions are absolute (`zenz/src/lib.rs:82-141`; HF GPT-2 docs); enforce the 1024-position limit instead of clamping (`model.rs:341`). (3) determinism — today x86 AVX2+FMA, x86 non-AVX2 and aarch64 compute different numbers (`kernels.rs:144-209, 917-1010`) and glibc's expf is ifunc-selected; bit identity needs one fixed reduction order per element independent of token count and cache state (Thinking Machines), own exp/tanh in plain IEEE ops, no libm, and cross-ISA golden tests. int8 activations with exact int32 accumulation are a plausible route to identical results and speed, but PMADDUBSW saturation must be ruled out (±127) and the shift in scores requires recalibration (upstream AJIMEE 153→155). (4) latency — measure p50/p95 synchronously with pinned threads; deterministic kernels can cost around 20% (Thinking Machines), which the "not slower" veto must absorb, e.g. via int8. Sources as cited in the findings.
- Order of replacement that keeps every milestone usable and measurable. → From the pitfall view: (a) first build the synchronous replay evaluation and record the baseline per ISA, including margin/gap distributions and memory, because thresholds have no data in the repository and today's scores differ by ISA; (b) replace the runtime with the same weights and f32 semantics first and prove it against golden logits of the old runtime on x86_64 AVX2 (where the baseline is), so calibration carries over; (c) change numerics (deterministic kernels, int8) as a separate measured step with recalibration; (d) then switch the cut-off statistic (prefix probability) with its calibration committed; (e) dictionary/candidate replacement changes the rival sets behind margins, so it needs its own recalibration step; (f) renames, check-provenance/LICENSE/SudachiDict notice rewrite last and together. Keep old and new behind the `Judge` seam so each switch is a comparison, per Strangler Fig. Sources: Fowler Strangler Fig; findings above. The capability-map dimension owns the concrete code inventory.

## Dead ends

- zenz-v3.1 model cards (xsmall, small) — README is empty; training data for v3.1 specifically is not documented anywhere found, only v2.5's dataset.
- glibc source on sourceware.org and sources.debian.org — blocked by bot protection / 404; used the GitHub mirror of glibc master instead.
- Martin Fowler "parallel run" pages (`/bliki/ParallelRun.html`, `/articles/patterns-legacy-displacement/parallel-running.html`) — 404.
- Search for a llama.cpp issue documenting x86 vs ARM CPU divergence — none found; only generic PyTorch/Whisper reports (e.g. GELU differing between x86 and Cortex-A53, no cause given), not used as evidence.
- Whether the pure-Rust `libm` crate is bit-identical across x86_64/aarch64 — no authoritative source found; must be verified by a cross-ISA test.
