# Evidence — stack

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: stack
Questions assigned: Own CPU runtime for the zenz-v3.1 (GPT-2-style) weights: file format (safetensors/GGUF), incremental KV reuse across keystrokes, int8 or f32, determinism across x86_64/aarch64, staying within the current latency.; Is a lattice plus dictionary still needed for candidates, or can the model's generation supply candidates? What dictionary format and compiler fit Mozc OSS and SudachiDict?

## Finding: zenz-v3.1 is a plain GPT-2 shipped only as safetensors, CC BY-SA 4.0, with no model card

- **Claim**: `Miwa-Keita/zenz-v3.1-xsmall` config is `GPT2LMHeadModel`, 6 layers, 8 heads, 512 embedding, 1024 context, vocab 6000, `gelu_new`, layer-norm eps 1e-5, BOS 1 / EOS 2 / PAD 1, 22.5M params; `zenz-v3.1-small` is 90.5M params. Both repos hold `config.json`, `vocab.json`, `merges.txt`, `model.safetensors` (small: 181 MB) and tokenizer configs, no GGUF file, licence `cc-by-sa-4.0`, and an empty README (no official prompt or training-data documentation).
- **Source**: https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall ; https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/raw/main/config.json ; https://huggingface.co/Miwa-Keita/zenz-v3.1-small ; https://huggingface.co/Miwa-Keita/zenz-v3.1-small/tree/main ; `nix/package.nix:36-76` (pins exactly these four files by revision and SHA-256)
- **Confidence**: high
- **Why it matters here**: The own runtime only needs a standard pre-LN GPT-2 forward (no rotary, no MQA) over a 6000-token byte-BPE vocab; the pinned safetensors are the canonical source, and the CC BY-SA notice in `nix/package.nix` must survive the rewrite.

## Finding: The zenz-v3 prompt format is only documented in azooKey's code, and it has a right-context tag

- **Claim**: azooKey's `ZenzPromptBuilder.swift` builds the v3 evaluation prompt as `conditions + U+EE02 + leftContext.suffix(40) + U+EE07 + rightContext.prefix(40) + U+EE00 + katakana(input) + U+EE01`, with conditions tagged U+EE03–EE06 (profile/topic/style/preference, 25 chars each) and an optional U+EE08 alignment separator at the cursor. fluentim's `crates/zenz/src/lib.rs:1-25` uses the same `[EE02 ctx] EE00 reading EE01` form and 40-char left context.
- **Source**: https://github.com/azooKey/AzooKeyKanaKanjiConverter/blob/6da817432df43103904332a237a424a1ff015d14/Sources/KanaKanjiConverterModule/ConversionAlgorithms/Zenzai/Zenz/ZenzPromptBuilder.swift ; `crates/zenz/src/lib.rs:1-25`
- **Confidence**: medium
- **Why it matters here**: The prompt is a de-facto contract the own runtime must reproduce byte-for-byte to keep the conversion-context judgment at current quality; the EE07 right-context tag maps directly onto "the reading visible to its right", but no source states that zenz-v3.1 (rather than a later zenz) was trained with EE07 or EE08 — that needs a measured check, not an assumption.

## Finding: safetensors is the simpler load format; GGUF would be a derived artefact

- **Claim**: safetensors is an 8-byte little-endian header length, a UTF-8 JSON header (name → dtype, shape, offsets) and raw tensor bytes (Apache-2.0); GGUF v3 is magic `GGUF`, version, metadata KV, tensor infos, data aligned to `general.alignment` (default 32), and defines `gpt2.*` architecture keys plus `tokenizer.ggml.tokens`/`merges`. The existing crate already parses both (`model.rs` loads HF safetensors F32/BF16/F16; `model/gguf.rs` 920 lines) and packs a `.swz` file.
- **Source**: https://github.com/huggingface/safetensors ; https://github.com/ggml-org/ggml/blob/master/docs/gguf.md ; `crates/zenz/src/model.rs:1`, `crates/zenz/src/model/gguf.rs`, `crates/zenz/src/lib.rs:47-80`
- **Confidence**: high
- **Why it matters here**: Since v3.1 is published only as safetensors, an own runtime can read the pinned file directly (no conversion step, no GGUF parser needed) and drop the 920-line GGUF loader and `.swz` packer that exist only for upstream's sweet-zenz models; any quantised/packed form must be produced at Nix build time, because upstream's `q8cache.rs` writes to `$XDG_CACHE_HOME`, which the privacy invariant forbids (zenz-usage-report §3.6).

## Finding: Current crates/zenz is not deterministic across x86_64 and aarch64

- **Claim**: `matmul_q8_bias` dispatches to an AVX2+FMA kernel (`_mm256_fmadd_ps`) on x86_64 and to a scalar unfused `acc[c] += a * f32::from(qw[c])` loop elsewhere, including aarch64 (`kernels.rs:144-200, 266-330`); GELU, softmax and log-sum-exp call `f32::exp`/`ln` (`kernels.rs:966, 995, 1008-1009, 1062-1065, 1200, 1265`). Rust's std docs state that `exp`, `ln` and `tanh` precision "is non-deterministic … varies by platform, Rust version, and can even differ within the same execution", while `mul_add` and `sqrt` are guaranteed correctly rounded.
- **Source**: `crates/zenz/src/kernels.rs` (lines above); https://doc.rust-lang.org/std/primitive.f32.html
- **Confidence**: high
- **Why it matters here**: Program SC2 requires identical evaluation numbers on x86_64 and aarch64; FMA-vs-unfused accumulation and platform libm already make today's scores ISA-dependent, so determinism must be designed into the own runtime (fixed reduction order, one FMA policy, portable transcendental functions), not inherited.

## Finding: The pure-Rust `libm` crate gives portable exp/tanh; only sqrt/fma/rint use hardware

- **Claim**: `libm` (rust-lang/compiler-builtins, MIT, "libm in pure Rust", v0.2.16) overrides only `sqrt`, `fma`, `rint` (and wasm rounding ops) with architecture code on x86 and aarch64 — operations that are correctly rounded anyway — so `expf`/`tanhf`/`logf` run the same Rust code on both ISAs. RFC 3514 specifies Rust's `+ - * / sqrt mul_add` as IEEE 754-2008 exact, naming only x87, i586, old MIPS and 32-bit ARM NEON as non-conforming targets.
- **Source**: https://docs.rs/libm/latest/libm/ ; https://github.com/rust-lang/compiler-builtins/blob/master/libm/README.md ; `libm/src/math/arch/mod.rs` in that repo ; https://rust-lang.github.io/rfcs/3514-float-semantics.html
- **Confidence**: high
- **Why it matters here**: A hand-written runtime can reach bit-identical x86_64/aarch64 results with ordinary Rust floats plus `libm` for transcendentals and explicit, identical summation order in SIMD and scalar paths; RFC 3514 does not state a normative ban on automatic FMA contraction, so a cross-ISA golden test in the evaluation is still needed as proof.

## Finding: int8 weights with int8 activations and integer accumulation is the proven speed path, and integer sums are exact

- **Claim**: fluentim's crate quantises weights per output column to int8 at load and keeps f32 activations (`kernels.rs:34-71`); upstream sweet-ime later quantised activations in groups of 32 (`round_ties_even`, int32 accumulation via AVX-512-VNNI/AVX-VNNI `vpdpbusd`, AVX2, NEON-dotprod), and its commit reports AJIMEE xsmall 153→155/200 and small 170→172 versus the previous int8 version. Zenzai ships zenz as Q8_0 because the author saw no accuracy loss at that level.
- **Source**: `crates/zenz/src/kernels.rs:34-71`; upstream clone `git show 060825b` and `v1.4.1:crates/zenz/src/kernels.rs:546, 640, 679, 943-1198`; https://zenn.dev/azookey/articles/ea15bacf81521e
- **Confidence**: medium
- **Why it matters here**: Integer dot products are exact on every ISA, so int8×int8→int32 removes most cross-ISA divergence (only the per-group scale multiply and the cross-group f32 sum need a fixed order), and it is the faster path; f32 is simpler and is the accuracy reference. Any switch changes score decimals near the 3.0 / 1.39 thresholds, so it requires recalibration on the evaluation (charter constraint) — upstream code is reference only and must not be copied (SC1).

## Finding: KV reuse across keystrokes is a longest-common-token-prefix truncation, best with more than one slot

- **Claim**: azooKey's `ZenzContext.getLogits` keeps the previous token sequence per sequence id, removes KV from the first differing token (`removeSequence(seqId, from: commonPrefix)`), decodes only the suffix, and copies the KV prefix from a second sequence (evaluation vs input-prediction) when that gives a longer match. fluentim's `Zenz` keeps one `prefix_cache` slot (`lib.rs:27-38`) and alternates full-reading prompts with context-free homophone prompts (`crates/rule/src/engine.rs:313-327`), so the slot is likely overwritten between keystrokes (inferred in zenz-usage-report §3.4, not measured).
- **Source**: https://github.com/azooKey/AzooKeyKanaKanjiConverter/blob/main/Sources/KanaKanjiConverterModule/ConversionAlgorithms/Zenzai/Zenz/ZenzContext.swift (lines 351-396 at fetch) ; `crates/zenz/src/lib.rs:27-38` ; /tmp/claude-1000/s/310953196983/scratchpad/zenz-usage-report.md
- **Confidence**: medium
- **Why it matters here**: With the reading appended one kana per keystroke, an own runtime with per-prompt-kind KV slots (left context + reading prefix; plus a tree/batched pass for candidate suffixes as `forward_tree` already does) recomputes only the 1–2 new tokens plus candidate tokens, which is the main lever for "not slower than today" and for a prefix-probability cut-off that scores many continuations.

## Finding: The latency budget is tens of milliseconds, and fluentim has no recorded latency baseline

- **Claim**: Zenzai's author reports ~40 ms per operation on an M2 Pro as the limit for live conversion (20–30 ms feels smooth), and per-query times of 0.026 s (classical), 0.121 s (top-10 rerank) and 0.060 s (draft+verify) on his set. In fluentim the only latency tooling is `sweet-cli bench` over four fixed sentences (`crates/cli/src/main.rs:172-177`); no p50/p95 judgment latency is recorded in the repo.
- **Source**: https://zenn.dev/azookey/articles/ea15bacf81521e ; `crates/cli/src/main.rs:172-177`; `grep -rn latency README.md docs` (no hits)
- **Confidence**: medium
- **Why it matters here**: "Not slower" can only be judged after the evaluation milestone records the baseline p50/p95; fluentim's rerank-style use (full reading scored twice plus per-segment homophone scoring) resembles the slower rerank mode, so an own runtime has room to win by evaluating less, not only by faster kernels.

## Finding: candle is a pure-Rust framework without a GPT-2 model and with ISA-dispatched gemm; tract is an inference engine

- **Claim**: candle-core's non-optional dependencies include `gemm`, `half`, `rayon`, `safetensors`, `rand`, `zip`, `memmap2`, `libm` and (non-wasm) `tokenizers`; MKL/Accelerate are optional. `candle-transformers/src/models` has `bigcode.rs` (GPT-BigCode, multi-query) and `starcoder2.rs` but no `gpt2.rs`; quantisation uses "llama.cpp quantized types". tract (Sonos, Apache-2.0/MIT) is an ONNX/NNEF neural-network inference engine with hand-written SIMD kernels and LLM support.
- **Source**: https://github.com/huggingface/candle ; `gh api repos/huggingface/candle/contents/candle-core/Cargo.toml` ; `gh api repos/huggingface/candle/contents/candle-transformers/src/models` ; https://github.com/sonos/tract
- **Confidence**: high
- **Why it matters here**: A candle stack still needs a hand-written GPT-2 module and KV management, gives no cross-ISA determinism (gemm picks kernels at runtime), and adds a large dependency tree; whether a pure-Rust tensor framework counts as an "external inference library" under the charter veto is not settled by the charter text — candle is borderline and tract (a general model-graph inference engine) is squarely in the vetoed category. This is a NEEDS-USER ruling if candle is to stay an option.

## Finding: Zenzai keeps the dictionary lattice and uses the model as verifier, for reading faithfulness and partial conversion

- **Claim**: Zenzai's classical 2-gram/Viterbi engine proposes a draft; zenz checks each draft token and, on disagreement, returns a prefix constraint (`fixRequired`) under which the lattice is re-searched; a model-only `wholeResult` path exists. The author's reasons for keeping the dictionary: every output stays interpretable (e.g. 志望 is known to read シボウ), it blocks unfaithful outputs such as おだのぶなり → 織田信長, and it enables partial (segment) conversion; the stated cost is that out-of-dictionary words (深掘る) cannot satisfy a constraint.
- **Source**: https://zenn.dev/azookey/articles/ea15bacf81521e ; https://github.com/azooKey/AzooKeyKanaKanjiConverter/blob/main/Sources/KanaKanjiConverterModule/ConversionAlgorithms/Zenzai/Zenz/ZenzCandidateEvaluator.swift (cases `pass`/`fixRequired`/`wholeResult`)
- **Confidence**: high
- **Why it matters here**: fluentim's cut-off judgment flushes at segment boundaries whose reading span must be known; a dictionary/lattice (or at least a reading-to-surface aligner backed by dictionary entries) is what supplies those spans, so model generation can add rival candidates but cannot alone replace the dictionary.

## Finding: Generation-supplied candidates need reading-faithfulness guards and margins

- **Claim**: upstream sweet-ime v1.4.1 adds model-generated candidates only for 10–120-char readings without ASCII, repeats or protected words, drafts from the lattice top-1, discards generations whose hiragana do not appear in the reading in order, discards kanji-changing generations under 16 chars that the dictionary cannot spell, and accepts a generation only above a score margin (xsmall 3.0). `crates/zenz/src/lib.rs:121` already has `generate`, which fluentim never calls.
- **Source**: /tmp/claude-1000/s/310953196983/scratchpad/zenz-usage-report.md §2 (citing upstream `zenz/src/lib.rs:794-920`, `rerank.rs:377-381, 447-`); `crates/zenz/src/lib.rs:121`
- **Confidence**: medium
- **Why it matters here**: Free generation as the sole candidate source would re-create upstream's hallucination guards; using generated outputs only as extra rivals in the cut-off judgment is safe-side (lower margin → hold) and fits a prefix-probability judgment, but needs its own guard design to avoid SC1-tainted copying.

## Finding: Mozc's own system dictionary uses LOUDS tries; Rust options are fst (current) or a double-array trie (crawdad)

- **Claim**: Mozc's `SystemDictionary` stores `key_trie_` and `value_trie_` as `storage::louds::LoudsTrie` plus a `BitVectorBasedArray` token array. fluentim's `SWDICT01` maps each reading via an `fst` raw FST to `(first_entry << 24) | count` with 12-byte entries and walks FST nodes by hand for `lookup`/`common_prefix`/`predictive` (`crates/engine/src/dict.rs:1-20, 261-355`); fst 0.4.7 stores u64 values, needs sorted insertion, can be mmapped, and has no built-in common-prefix search. crawdad 0.4.1 (MIT/Apache, no dependencies, no_std) is a character-wise double-array trie with exact match and common-prefix search, `serialize_to_vec`/`deserialize_from_slice`, used by the vibrato tokenizer.
- **Source**: `gh api repos/google/mozc/contents/src/dictionary/system/system_dictionary.h` (lines 119-170) ; https://docs.rs/fst/latest/fst/ ; https://github.com/daac-tools/crawdad and its `Cargo.toml`, `src/trie.rs` ; vibrato `Cargo.toml` (`crawdad = "0.3.0"`) ; `crates/engine/src/dict.rs`
- **Confidence**: high
- **Why it matters here**: fst is a third-party crate, not sweet-ime code, so an own dictionary can keep an fst-based mmap layout with the least migration (same build inputs, zero-copy load); crawdad gives a ready common-prefix search for lattice building but appears to deserialize into owned memory (not verified for zero-copy); a LOUDS port is the most work for a memory win the current dictionary size does not obviously need.

## Finding: Dictionary sources are readable as-is, but dictc and engine carry sweet-ime-authored data files

- **Claim**: Mozc OSS dictionary is IPAdic 2.7.0-based plus Okinawa (public domain) and Google additions, under IPAdic/ICOT notice-preserving terms; SudachiDict is Apache-2.0 (includes UniDic and part of NEologd). dictc reads Mozc `id.def`, `connection_single_column.txt`, `dictionary00-09.txt` (reading, lid, rid, cost, surface), `aux_dictionary.tsv`, and Sudachi `small_lex/core_lex/notcore_lex.csv` with fixed costs 7500/7800/8100 and an 8-row POS mapping; it also merges sweet-ime-authored `compounds.tsv`, `cost_adjustments.tsv`, `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`.
- **Source**: https://github.com/google/mozc/blob/master/src/data/dictionary_oss/README.txt ; https://github.com/WorksApplications/SudachiDict ; `crates/dictc/src/main.rs:1-120`, `crates/dictc/src/sudachi.rs:1-45`, `crates/engine/src/dict.rs:33-40`
- **Confidence**: high
- **Why it matters here**: An own compiler over the same third-party inputs is straightforward (column formats are simple TSV/CSV), but the curated tsv files are sweet-ime data, not third-party data; dropping them may lower AJIMEE accuracy and keeping them conflicts with "no sweet-ime code" — a NEEDS-USER ruling on whether they count as code to be removed.

## Assigned questions — answers

- Own CPU runtime for the zenz-v3.1 (GPT-2-style) weights: file format (safetensors/GGUF), incremental KV reuse across keystrokes, int8 or f32, determinism across x86_64/aarch64, staying within the current latency. → Format: read the pinned safetensors directly (v3.1 has no GGUF; safetensors is trivially parseable), and do any packing/quantisation at Nix build time, never in a user cache. KV: longest-common-token-prefix truncation with separate slots per prompt kind (azooKey pattern) plus tree/batched candidate scoring. Precision: int8 weights with int8-group activations and int32 accumulation is the faster and more ISA-stable option; f32 is the reference — either needs recalibration. Determinism: current crates/zenz is not cross-ISA deterministic (FMA vs unfused, std `exp`); fix by one FMA policy, fixed reduction order, `libm` transcendentals, and a cross-ISA golden test. Latency: budget ~20–40 ms per operation (Zenzai); fluentim has no recorded baseline yet, so it must be measured first. Viable stacks: (A) hand-written pure-Rust GPT-2 with own int8 kernels (AVX2/VNNI/NEON-dotprod + scalar reference), lowest migration since crates/zenz already has this shape; (B) the same with f32-only kernels (simplest determinism, slower); (C) candle — needs own GPT-2 module, not deterministic across ISAs, and its veto status is NEEDS-USER. Sources: findings above.
- Is a lattice plus dictionary still needed for candidates, or can the model's generation supply candidates? What dictionary format and compiler fit Mozc OSS and SudachiDict? → A dictionary is still needed: it supplies reading-aligned segment spans for the cut-off judgment and blocks reading-unfaithful outputs (Zenzai rationale; upstream's hallucination guards). Viable candidate stacks: (A) own lattice (Viterbi n-best over Mozc connection costs) with zenz as scorer, as today; (B) Zenzai-style lattice draft + model verification with prefix constraints, reducing model calls; (C) model generation as extra rival candidates only, guarded for reading faithfulness. Dictionary format: (A) own mmap layout keyed by fst (current approach, least migration); (B) crawdad double-array trie (built-in common-prefix search, MIT/Apache); (C) Mozc-style LOUDS (most work, memory-oriented). Compiler: an own Rust tool reading Mozc `id.def`/`connection_single_column.txt`/`dictionary*.txt` and Sudachi `*_lex.csv`; whether the sweet-ime-authored tsv supplements are kept is NEEDS-USER.

## Dead ends

- zenz-v3.1 model cards on Hugging Face — READMEs are empty; no official prompt format, training data, or EE07/EE08 training statement.
- git.mii.dev mirror of AzooKeyKanaKanjiConverter — HTTP 503; used the GitHub repo via `gh api` instead.
- candle GPT-2 model module — searched; candle-transformers has no `gpt2.rs`, only GPT-BigCode/StarCoder.
- Recorded fluentim judgment latency (p50/p95) — none in README, docs or eval files.
