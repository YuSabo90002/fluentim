# Synthesis

<!-- Written by the decider role. Program scope (CHARTER.md plays INTENT.md's role).
     The roadmapper and each milestone planner treat Decisions as settled. -->

## Settled

- Hardware and libraries — CPU only on x86_64-linux and aarch64-linux; no GPU, no onnxruntime, llama.cpp or tract-style model-graph engine (CHARTER.md § Full scope: out, § Constraints; evidence-stack.md § candle is a pure-Rust framework … tract is an inference engine)
- Weights — zenz-v3.1 xsmall (default) and small (selectable by `zenz_model`), the four files pinned by revision and SHA-256 in `nix/package.nix:36-76`, CC BY-SA 4.0 notice kept (CHARTER.md § Constraints; evidence-stack.md § zenz-v3.1 is a plain GPT-2)
- Conversion-context judgment — carried over unchanged: prompt `[EE02 + last 40 chars of committed text] EE00 katakana-reading EE01` reproduced byte for byte, not a focus for improvement (CHARTER.md § Full scope: in and Corrections 2026-12-11; `crates/zenz/src/lib.rs:1-25, 82-108`)
- Replacement seam — every replaced part enters as a config-selectable `Judge` (or scorer behind it) beside the old one, and becomes default only when the evaluation shows it not worse with p95 not higher on the same machine and corpus (CHARTER.md § Constraints; `crates/rule/src/engine.rs:83-95`, `crates/fcitx5/src/worker.rs:9-31`)
- Baseline — measured on the current engine (main 2562180 lineage) before the first replacement and committed to the repository (CHARTER.md § Constraints)
- Evaluation data — public corpora and AJIMEE-Bench only; never the user's input log or a network service (CHARTER.md § Full scope: out)
- Privacy — no run-time weight cache or other file writes; any JSON reading of evaluation data lives outside `crates/fcitx5`, `crates/input`, `crates/rule`; no tracked `*.jsonl`; tracked `*.tsv` only via `scripts/privacy-tsv-allowlist.tsv` (CHARTER.md § Full scope: out; `scripts/check-privacy.sh` checks 2, 3, 3c, 5)
- Third-party notices — Mozc/IPAdic/ICOT, SudachiDict (Apache-2.0, its "Changes" statement rewritten when the compiler is), zenz CC BY-SA 4.0 and SCOWL notices stay installed (CHARTER.md § Constraints; evidence-pitfalls.md § Third-party data notices must survive)
- Licence/provenance flip — LICENSE, `scripts/check-provenance.sh`, `scripts/check-nix-output.sh`, the installed sweet-ime notice and the SudachiDict note change only in the milestone that deletes the last sweet-derived file, with the MIT notice kept in README's history section (CHARTER.md SC1; evidence-pitfalls.md § The final "no sweet-ime" grep collides; evidence-capability-map.md § Licence and provenance gates)
- Not carried over — learning, user dictionaries, prediction, `ZenzReranker`, `generate`, GGUF loader, `sweet-zenz-pack`, `special.rs`, and the truncated/`detect` judgment paths the IME never runs (CHARTER.md § Full scope: out privacy invariants; evidence-capability-map.md § About a third of sweet-engine is … unreachable, § In the IME the truncated and `detect` judgments never run)
- Dictionary sources — Mozc OSS `dictionary_oss` and SudachiDict raw v1 (`20261015`, already pinned) read as-is, no curation (CHARTER.md § Full scope: out; `nix/package.nix:19-29`)
- Own-model training — only as a later conditional milestone if the evaluation shows zenz weights cannot improve the cut-off judgment (CHARTER.md § Full scope: in)
- Integration — `direct` onto `main` of github.com/YuSabo90002/fluentim (CHARTER.md § Constraints)

## Decisions

### Evaluation corpus set

- **Decision**: Four pinned public sources, each with one role. (1) UD Japanese GSD at commit `33e7310b58308e85fd2b33a2fc3ef3e434f821c7` (CC BY-SA 4.0) is the typing-replay corpus for wrong-commit rate, hold rate and keystrokes until flush; typed readings are rebuilt by rule from UniDic fields (kana orth as is, lForm for uninflected words, lForm stem plus orth okurigana for inflected words, pron as a cross-check), sentences whose rebuilt reading fails the check are excluded and counted, and its `BunsetuBILabel` supplies segment ground truth. Splits: calibration fit on `train` (a fixed, seeded subset), threshold selection on `dev`, reported numbers on `test`. (2) AJIMEE-Bench (200 items) gives conversion accuracy (exact match plus MinCER, rewritten as own code). (3) Mozc `quality_regression_test` `oss.tsv` and `regression.tsv` at commit `2b9916deb8204f121a91e6ddad7bf88f0567d706` (BSD-3) give short-phrase conversion regressions including numbers and English spellings. (4) The ITA corpus (Unlicense, 424 sentences) is a smoke test of the keystroke generator only. All four are fetched by Nix fixed-output derivations (commit plus sha256), never by the evaluation command at run time. Keystrokes are produced by a fluentim-authored kana→romaji generator in the evaluation crate (Hepburn spellings, `n'` before vowels/n/y, doubled consonant for っ) and every line is round-trip-checked against the composer in use (`to_hiragana(keys) == reading`).
- **Runner-up**: AJIMEE-Bench plus the Mozc TSVs only — lost because short phrases and 200 items carry too little right context to exercise the multi-segment cut-off judgment; JSUT (pronunciation kana), KWDLC (no licence), Tatoeba (unversioned exports) and the zenz-v2.5 dataset (zenz's own training data, `*.jsonl` banned) were rejected.
- **Evidence**: evidence-domain.md § UD Japanese GSD has 8,100 hand-annotated sentences, § Mozc's quality-regression TSVs are BSD-licensed, § the ITA corpus has inline orthographic ruby, § JSUT basic5000 kana are pronunciation, § KWDLC has readings but no licence, § the zenz-v2.5 dataset is large, § fluentim already has a kana→romaji inverse, § the privacy gate constrains; evidence-capability-map.md § Hidden live behaviour in the lattice
- **Confidence**: medium — the UD GSD reading-rebuild rules are untested (low); verify them in wave 1 of the evaluation milestone

### AJIMEE-Bench pinning

- **Decision**: Pin `JWTD_v2/v1/evaluation_items.json` from azooKey/AJIMEE-Bench commit `401666cd56d1a570c2021798b64b6da4396bfd45` with sha256 `e9eb668fd6aa14b1e26436f429b5550108af0a1dfd443b8cea0bcb3ab3028fca` as a Nix fixed-output fetch, the same way the zenz weights are pinned; record CC BY-SA 3.0 attribution in the evaluation docs; read the JSON only in the evaluation crate.
- **Runner-up**: Vendor the 132 KB file into the repository — lost because it adds a CC BY-SA 3.0 file to the tracked tree and to the provenance/licence surface, while a hash-pinned fetch gives the same reproducibility and the evaluation already depends on Nix-fetched pinned weights.
- **Evidence**: evidence-domain.md § AJIMEE-Bench is one 132 KB JSON file at a fixed commit, § the privacy gate constrains where evaluation data and JSON readers may live; `crates/cli/src/ajimee.rs:9-15` (existing schema reader)
- **Confidence**: high

### Evaluation harness and baseline recording

- **Decision**: A new fluentim-owned evaluation crate drives `InputMachine` plus a `Judge` exactly as the IME does (`detect: false`, `cut: Some(reading.len())`), judging synchronously at every keystroke (no worker, no dropped results), and supersedes `sweet-cli` eval/bench. It reports wrong-commit rate (a flush is wrong if its text is not a prefix of the gold sentence), hold rate, keystrokes until flush, AJIMEE accuracy, plus the per-segment margin/homophone-gap (later prefix-probability) distributions and resident memory. Latency p50/p95 is a separate pass on the same corpus with a pinned thread count. The baseline is recorded per ISA and CPU-feature path (x86_64 AVX2+FMA on the user's machine first; aarch64 once a machine is available), labelled with machine, ISA, feature path, model (xsmall default; small recorded as uncalibrated) and commit, and committed. Charter SC3 comparisons use the baseline from the same machine; quality numbers on each ISA are compared with that ISA's baseline.
- **Runner-up**: Reuse `sweet-cli eval`/`eval-ajimee` — lost because they measure upstream's `ZenzReranker`/`convert_best`, not fluentim's judgment, record no commits, holds or latency, and are sweet-ime code that must go.
- **Evidence**: evidence-capability-map.md § The existing evaluation tools measure upstream's rerank pipeline, § The evaluation harness can be built with no change to any sweet-ime part, § In the IME the truncated and `detect` judgments never run; evidence-pitfalls.md § Replay metrics depend on machine speed, § Today's zenz scores already differ by ISA, § Memory grows without bound in the judge memos; evidence-stack.md § The latency budget is tens of milliseconds
- **Confidence**: high

### Cross-ISA identity requirement scope

- **Decision**: User ruling "自前だけ。基準は CPU ごとに記録（推奨）": charter SC2 ("same numbers … on x86_64 and aarch64") applies to the own engine (the evaluation run against the new runtime and every engine after it); the sweet-based baseline is recorded per ISA and is repeat-identical on one machine only. Alternative: require cross-ISA identity of the baseline too — would mean changing the baseline engine's kernels before measuring it, which contradicts "baseline measured on the current engine".
- **Runner-up**: Require identity for the baseline too — lost because the current kernels take different numeric paths per ISA (AVX2+FMA with a custom exp polynomial on x86_64, a different path with platform libm on aarch64), so it cannot hold without modifying the engine being measured.
- **Evidence**: evidence-pitfalls.md § Today's zenz scores already differ by ISA, § Transcendentals come from two different sources; evidence-stack.md § Current crates/zenz is not deterministic across x86_64 and aarch64
- **Confidence**: high

### aarch64 test environment

- **Decision**: User ruling "Nix の qemu で確かめる（推奨）": run the cross-ISA identity check under `qemu-aarch64` user emulation from Nix (binfmt or an explicit emulated build), which executes the same IEEE scalar/NEON semantics and needs no extra hardware; measure aarch64 latency only if real hardware is available, since SC3 latency is a same-machine comparison. Alternatives: a real aarch64 machine the user owns or rents (stronger proof, needs access); or a hosted aarch64 CI runner (the repository has no CI today).
- **Runner-up**: Real aarch64 hardware only — stronger evidence but blocks SC2 verification on hardware access the evidence does not show the user has.
- **Evidence**: evidence-codebase.md § Map (Maturity: no CI; flake targets x86_64/aarch64-linux); evidence-pitfalls.md § Integer accumulation is the practical route to cross-ISA identity (equality across kernels unverified until a cross-ISA test runs); evidence-stack.md § The pure-Rust `libm` crate gives portable exp/tanh (cross-ISA golden test still needed)
- **Confidence**: medium

### Own runtime shape

- **Decision**: A new fluentim crate with a hand-written pure-Rust GPT-2 forward pass (pre-LN, `gelu_new`, learned absolute positions, character-level byte-fallback BPE tokenizer of 6000 entries), own SIMD kernels for x86_64 (AVX2) and aarch64 (NEON) plus a scalar reference that defines the numerics, a tree/batched pass that scores a candidate trie in one call, and exactly the interface fluentim uses today (`load`, `prompt`, `score`). It is written from the model definition, not by porting `crates/zenz` or upstream code. No third-party tensor framework.
- **Runner-up**: candle-based runtime — lost because candle has no GPT-2 module (one must still be written), dispatches gemm kernels per CPU at run time (no cross-ISA determinism), pulls a large dependency tree into the check-5 audit, and its veto status is unresolved (see next block).
- **Evidence**: evidence-stack.md § zenz-v3.1 is a plain GPT-2, § candle is a pure-Rust framework, § Current crates/zenz is not deterministic; evidence-capability-map.md § The sweet-zenz path used at run time is about 2,300 lines
- **Confidence**: high

### candle and the external-inference-library veto

- **Decision**: User ruling "入れる。使わない（推奨）": count candle (and any general tensor/inference framework) as covered by the veto and do not use it; the own runtime does not need it. Alternative: allow candle as a tensor library while still hand-writing the GPT-2 module — keeps an option open but gives up determinism control and adds dependencies. The charter text names only onnxruntime and llama.cpp, so the ruling is the user's.
- **Runner-up**: Allow candle — lost on evidence (no GPT-2 module, run-time-dispatched gemm, large dependency tree), not on the veto text.
- **Evidence**: evidence-stack.md § candle is a pure-Rust framework without a GPT-2 model and with ISA-dispatched gemm; CHARTER.md § Full scope: out
- **Confidence**: high

### Weights format

- **Decision**: Read the pinned `model.safetensors` directly (8-byte header length, JSON header, raw BF16 data) and quantize in memory at load; ship the files unmodified so the installed "installed unmodified" CC BY-SA 4.0 notice stays true. No GGUF loader, no `.swz`, no build-time converted file, no run-time cache file.
- **Runner-up**: Nix build-time packed/quantized file — lost because it would need a modification notice and could make the shipped file Adapted Material under CC BY-SA 4.0, for a load-time saving the evidence does not show is needed.
- **Evidence**: evidence-stack.md § safetensors is the simpler load format; evidence-pitfalls.md § Pre-converting the weights at build time may turn "installed unmodified" into an adaptation, § The privacy and provenance gates constrain the runtime
- **Confidence**: high

### Numerics and first-step precision

- **Decision**: The first own runtime keeps today's numeric scheme — int8 weights quantized per output column at load, f32 activations — so its scores stay within a small, measured tolerance of the current scorer and the current thresholds (3.0 / 1.39) still apply. It is deterministic from the first commit (next block). It switches in only after the evaluation shows rates not worse at the current thresholds (or with a separately recorded re-calibration) and p95 not higher. int8 activations with int32 accumulation (symmetric ±127, no −128, so AVX2 `maddubs` cannot saturate) are a later, separately measured step with its own recalibration, taken only if latency needs it.
- **Runner-up**: int8×int8→int32 from the start — faster and integer sums are exact on every ISA, but it shifts scores and would combine two margin-moving changes (runtime and numerics) in one step; pure f32 weights — simplest but likely slower than today, risking the latency veto.
- **Evidence**: evidence-stack.md § int8 weights with int8 activations and integer accumulation is the proven speed path; evidence-pitfalls.md § Integer accumulation is the practical route to cross-ISA identity, § The cut-off thresholds are uncalibrated … and break on any numeric change; evidence-capability-map.md § The current cut-off thresholds are calibrated to sweet-zenz's exact numbers
- **Confidence**: medium — whether deterministic kernels keep p95 not higher (about 20% matmul cost reported elsewhere) is unproven; measure in wave 1 of the runtime milestone

### Determinism method

- **Decision**: The scalar reference fixes one reduction order per output element (fixed-width lane-strided partial sums, then a fixed combine tree); the AVX2 and NEON paths reproduce that order bit for bit. No fused multiply-add anywhere (separate multiply and add, which Rust never contracts). Transcendentals (`exp`, `tanh`, `ln`) come from the pure-Rust `libm` crate on every ISA, never platform libm or `f32::exp`. Reduction order does not depend on thread count (column-parallel split), on how many tokens are processed per call, or on how many are already in the KV cache. Proof: a golden score-dump hash in the evaluation that must match across repeated runs, across x86_64 and aarch64, across SIMD and scalar paths, and between a warm cache and a cold prefill.
- **Runner-up**: Own SIMD polynomial `exp`/`tanh` per ISA — faster for GELU but more code to keep bit-identical; kept as fallback if `libm` fails the golden test or costs too much latency.
- **Evidence**: evidence-stack.md § Current crates/zenz is not deterministic, § The pure-Rust `libm` crate gives portable exp/tanh; evidence-pitfalls.md § Transcendentals come from two different sources, § Bit-identical results need a fixed reduction order per output element, § Replay metrics depend on machine speed
- **Confidence**: medium — no source proves `libm` bit-identical across the two ISAs; the golden test in runtime wave 1 decides

### KV reuse strategy

- **Decision**: Longest-common-token-prefix reuse keyed by token ids, with separate cache slots per prompt family (context+reading prompt; context-free homophone prompt), candidate suffixes scored in one tree pass over the cached prefix; the 40-character left-context window stays as today (a cold prefill after a flush that slides it is accepted and measured); an explicit length bound replaces today's silent clamp at 1024 positions, with "hold" as the defined judgment past it; memo maps and slots are capped (LRU).
- **Runner-up**: One shared slot as today — lost because the two prompt families evict each other on every keystroke; context window that moves only at commit boundaries — deferred as a measured optimisation, since it changes the conversion-context input.
- **Evidence**: evidence-stack.md § KV reuse across keystrokes is a longest-common-token-prefix truncation; evidence-pitfalls.md § KV reuse is invalidated at the front by the sliding 40-character left context, § Positions beyond n_positions are silently clamped, § Memory grows without bound in the judge memos
- **Confidence**: medium

### Cut-off judgment formulation

- **Decision**: For each segment boundary i, the judgment statistic is the prefix log-probability log P(y≤i | reading so far, context), read from the cumulative log-probability at that character in the own runtime's trie pass with no EOS term (exact at character boundaries because zenz-v3.1's tokenizer is character-level; a boundary inside a byte-fallback token is never a flush point). Future reading is covered by a right-context-depth threshold: segment i may flush when its calibrated prefix probability exceeds ρ_d, where d is the number of typed segments to its right (Zheng et al. adaptive wait-k form), replacing the single `threshold_nats` plus fixed `hold = 3`. LocalAgreement (`stable_k`) is evaluated as an optional extra condition on the same replay, at no inference cost. Unknown-word and reselection holds stay; draft agreement and the homophone gap are kept or dropped by ablation on the replay. The margin judgment stays selectable until the new one is shown not worse.
- **Runner-up**: Monte Carlo marginalisation over sampled reading continuations (TAF-style, n≈4–10) — closer to the charter's quantity but costs about n forward passes per step, which the CPU-only and "今より遅くしない" vetoes forbid at current speeds, and relies on zenz modelling readings, which is unverified for v3.1; LocalAgreement alone — no inference, so it cannot satisfy SC4.
- **Evidence**: evidence-domain.md § today's zenz score is a whole-sentence probability that includes EOS, § the zenz-v3.1 tokenizer is character-level, § zenz does not marginalise over future reading, § sampling future source continuations works for simultaneous MT, § an adaptive simultaneous-MT policy writes when the top-token probability exceeds a threshold, § LocalAgreement-n commits the longest common prefix, § STACL's wait-k trains prefix-to-prefix; evidence-similar.md § An autoregressive model gives output-prefix probability exactly, § Monotonic kana–kanji alignment allows commits at word boundaries, § Today's fluentim margin is a max-approximation
- **Confidence**: medium — that prefix probability separates correct from wrong flushes better than the margin is unmeasured; the cut-off milestone's wave 1 measures it on the replay before building the switch

### Cut-off calibration

- **Decision**: Labels come from the replay: a flush is correct when its text equals the gold prefix. Fit a monotone mapping (temperature scaling, or isotonic if temperature is not enough) per model and per depth d on the UD GSD `train` subset; choose ρ_d on `dev` from the wrong-commit-versus-hold risk-coverage curve at the largest coverage whose wrong-commit rate is not above the baseline's; report on `test`. Calibration data selection, script, fitted parameters and the curve are committed (SC4). Recalibrate after any numeric change of the runtime and separately for xsmall and small.
- **Runner-up**: Hand-picked thresholds as today — lost because today's 3.0/1.39 have no data or script in the repository and SC4 requires both.
- **Evidence**: evidence-domain.md § calibration should be fit on held-out replay data, § upstream sweet-ime tunes its zenz margins per model size, § re-translation and streaming-ASR literature define flicker and stability metrics; evidence-pitfalls.md § The cut-off thresholds are uncalibrated; evidence-similar.md § A product's stability score is a calibrated per-chunk probability
- **Confidence**: high

### Candidate source

- **Decision**: Keep a dictionary lattice as the candidate source: fluentim's own Viterbi n-best over Mozc connection costs, scored by the own runtime as today. Segment (bunsetsu) boundaries come from Mozc's published `segmenter.def`/`boundary.def` rules instead of the sweet-authored hand-coded PosClass rules. The live extras that today shape margins (numbers, romaji-spelled English, long-vowel variants, katakana forms, hiragana insertion) are rewritten or explicitly dropped with their effect shown in the evaluation. A Zenzai-style verifier (per-token argmax disagreement turned into a prefix constraint and a constrained lattice re-search) may add rivals as a later, separately measured step; free model generation is never the sole candidate source.
- **Runner-up**: Model generation as the candidate source — lost because it loops on repeats, drifts from the reading (おだのぶなり → 織田信長), needs hallucination guards, and cannot supply the reading-aligned segment spans the cut-off judgment flushes on.
- **Evidence**: evidence-similar.md § Zenzai keeps a dictionary lattice as the draft, § Without the lattice, pure generation loops on repeats, § azooKey's candidate evaluator turns per-token argmax checks into prefix constraints, § The Mozc OSS sources are plain TSV with id.def … and bunsetsu rule files; evidence-stack.md § Zenzai keeps the dictionary lattice, § Generation-supplied candidates need reading-faithfulness guards; evidence-capability-map.md § Hidden live behaviour in the lattice
- **Confidence**: medium — switching to `segmenter.def` boundaries changes segmentation and so the cut-off rival sets; measured in the candidates milestone

### Dictionary structure and compiler

- **Decision**: An own compiler reads Mozc `id.def`, `connection_single_column.txt`, `dictionary00-09.txt` and SudachiDict raw v1 `*_lex.csv` through an own, documented POS/cost mapping layer, and writes an own mmap layout: an `fst` map from reading to an entry range, fixed-size entries (lid, rid, cost, surface offset), a string pool and the connection matrix, with an own common-prefix walk. The step is proven first by lookup equality (diff = 0 over every reading) against today's `SWDICT01` content, then the old reader and compiler are deleted.
- **Runner-up**: crawdad double-array trie — built-in common-prefix search, but zero-copy loading is unverified and it adds migration with no shown benefit at the current dictionary size; Mozc-style LOUDS — most work for a memory win the judgments do not need.
- **Evidence**: evidence-stack.md § Mozc's own system dictionary uses LOUDS tries; Rust options are fst (current) or a double-array trie (crawdad), § Dictionary sources are readable as-is; evidence-similar.md § Mozc stores its dictionary as two LOUDS tries, § SudachiDict needs a mapping layer; evidence-capability-map.md § The dictionary file format couples the compiler, the reader and the lattice
- **Confidence**: medium

### Sweet-ime-authored data tables

- **Decision**: User ruling "すべて捨て、影響を評価で示す（推奨）": drop all seven tables (`vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`, `english.tsv`, `emoji.tsv`, `compounds.tsv`, `cost_adjustments.tsv`) when the parts reading them are replaced, and report the loss on the evaluation; `emoji.tsv` is read only by dead code, so it goes for free. The same ruling should cover `eval/everyday.tsv` and `eval/newwords.tsv`, which also arrived with the sweet-ime import (the pinned Mozc BSD TSVs replace them). Alternatives: (b) rewrite own tables — removes the sweet origin but is the data curation the charter declined ("データも作り直す" was not chosen); (c) keep with attribution — contradicts charter SC1 ("no … file … derived from sweet-ime") and would need a charter correction.
- **Runner-up**: Keep with attribution — lost on SC1, not on evidence of value; the evidence does not show how much AJIMEE accuracy the tables carry.
- **Evidence**: evidence-capability-map.md § Several data tables are sweet-ime-authored, not third-party, § About a third of sweet-engine is … unreachable; evidence-stack.md § Dictionary sources are readable as-is, but dictc and engine carry sweet-ime-authored data files; evidence-domain.md § Mozc's quality-regression TSVs are BSD-licensed
- **Confidence**: medium — per-row origin of the tables was not checked

### Evaluation leakage

- **Decision**: Calibrate and report the cut-off judgment on UD Japanese GSD, not on AJIMEE-Bench or any Wikipedia/Common-Crawl text; never use the zenz-v2.5 dataset for evaluation; report AJIMEE accuracy as a relative baseline-versus-new comparison on the same weights, with the overlap caveat written next to the absolute number.
- **Runner-up**: Item-level overlap check of AJIMEE against zenz training data — not possible because the zenz-v3.1 training set is undocumented and v2.5's is 36.5 GB; restricting replay text to post-February-2024 sources — no licensed, reading-annotated corpus of that kind was found.
- **Evidence**: evidence-domain.md § AJIMEE-Bench and zenz training share Wikipedia as a source, § the zenz-v2.5 dataset is large and reading-annotated; evidence-pitfalls.md § Evaluation leakage
- **Confidence**: medium — UD GSD's own text source was not checked against zenz training data

### Replacement order

- **Decision**: Order A (inference-first): EVAL (harness + baseline) → RUNTIME (own load/prompt/score + KV reuse, same numerics; sweet-zenz deleted at switch-in) → CUTOFF (prefix probability + calibration) → COMPOSER/ENGLISH (own romaji composer and word classes, gated on identical readings and classes; may move earlier if a slot opens) → DICT then CANDIDATES (own compiler gated on lookup equality, then own lattice; sweet-engine, sweet-dictc and the Nix dictc step deleted) → FRONTEND (C ABI, crate, env renames and the `paths` move, gated on identical evaluation output plus the D-Bus harness) → LICENSE/DOCS/PROVENANCE. Rules: the runtime switch and the cut-off change are never one step; any numeric change (int8 activations) is its own measured step; equality-checkable steps gate on diff = 0, not a tolerance.
- **Runner-up**: Order B (risk-first: EVAL → COMPOSER → FRONTEND → RUNTIME → …) — lost because the charter's vision says "inference first", and the cheap equality steps gain nothing from going first.
- **Evidence**: evidence-capability-map.md § Replacement dependency graph, § Replacement orders that keep every milestone usable and measurable, § The `Judge` trait is the single seam; evidence-pitfalls.md § Gradual replacement with coexistence, Assigned questions (order a–f); CHARTER.md § Vision
- **Confidence**: high

## For the planner

- **Wave-1 blockers**: (1) EVAL milestone: the UD GSD typed-reading rebuild rules (round-trip through the composer plus a hand-checked sample) and a synchronous replay over `InputMachine` + the current `Engine` with the IME's request shape — everything else depends on these numbers. (2) RUNTIME milestone: bit-identical scores across SIMD and scalar paths, warm cache versus cold prefill, and x86_64 versus emulated aarch64, with `libm` transcendentals; and p95 not higher than the baseline on the same machine. (3) CUTOFF milestone: measure on the replay whether calibrated prefix probability with depth thresholds gives a better wrong-commit/hold curve than today's margin before wiring the switch; if not, the conditional own-model milestone becomes live.
- **Walking skeleton**: one documented Nix command that fetches the pinned AJIMEE/Mozc/UD GSD/ITA data and zenz weights, turns a handful of ITA sentences into romaji keystrokes, replays them through `InputMachine` with the current `Engine`, and prints a deterministic report (wrong-commit rate, hold rate, keystrokes until flush, AJIMEE accuracy, latency p50/p95 in a separate section) that is byte-identical on a second run.
- **Pitfalls → tasks**: ISA-dependent baseline scores → EVAL baseline task records ISA, CPU feature path and model in the report header and stores one baseline per ISA; replay depending on worker timing → EVAL harness task judges synchronously and measures latency in a separate pinned-thread pass; uncalibrated small model → EVAL baseline task labels small as uncalibrated and CUTOFF calibrates per model; thresholds breaking on numeric change → RUNTIME switch task shows score-delta distributions and rates at current thresholds, and any int8-activation task recalibrates; warm-versus-cold cache drift → RUNTIME kernel task adds a cached-versus-uncached bit-equality test; silent 1024-position clamp → RUNTIME forward task enforces the bound and the judge holds past it; unbounded memos → RUNTIME or CUTOFF judge task caps memos and slots and the harness reports memory; CC BY-SA adaptation and q8 cache → RUNTIME loader task reads safetensors and quantizes in memory only; prefix probability out of training distribution mid-sentence → CUTOFF calibration task fits on held-out replay per depth; byte-fallback tokens → CUTOFF statistic task never flushes inside a multi-byte token; segmenter change shifting rival sets → CANDIDATES task reports per-category deltas (numbers, English, katakana) and recalibrates; dropped lattice extras → CANDIDATES task lists each extra as rewritten or dropped with its evaluation effect; SudachiDict V0 sources going away → DICT task reads raw v1 only; AJIMEE JSON reader placement and tsv allowlist → EVAL task keeps JSON in the evaluation crate and adds allowlist rows for any tracked tsv; LICENSE/provenance gates requiring sweet-ime → LICENSE/DOCS milestone rewrites LICENSE, both check scripts, the installed notice and the SudachiDict "Changes" note in one task and keeps the MIT notice in README history; `paths` living in sweet-engine → FRONTEND task moves it before engine deletion; copying upstream or current code into own crates (SC1) → every replacement task writes from the model or data definition and the provenance check greps for sweet identifiers.

## User rulings

- 2026-12-11 — Is candle a vetoed external inference library? → "入れる。使わない（推奨）": candle and any general tensor/inference framework are covered by the veto and are not used.
- 2026-12-11 — The seven sweet-ime-authored data tables and the imported `eval/everyday.tsv`, `eval/newwords.tsv` → "すべて捨て、影響を評価で示す（推奨）": all are dropped when the parts reading them are replaced; the accuracy effect is reported on the evaluation.
- 2026-12-11 — Does charter SC2 cross-ISA identity apply only to the own engine? → "自前だけ。基準は CPU ごとに記録（推奨）": yes; the sweet-based baseline is recorded per ISA.
- 2026-12-11 — Which aarch64 environment proves SC2? → "Nix の qemu で確かめる（推奨）": qemu-aarch64 emulation from Nix; latency is measured on x86_64 only.

## Still unknown

- Accuracy of the UD GSD typed-reading rebuild rules — wave-1 spike in the EVAL milestone
- Whether deterministic kernels stay within p95 of the baseline, and whether `libm` is bit-identical across ISAs — wave-1 spike in the RUNTIME milestone
- Whether prefix probability beats the margin on the replay — wave-1 measurement in the CUTOFF milestone; a negative result triggers the conditional own-model milestone
- Whether zenz-v3.1 scores reading continuations sensibly (input-token loss) — accept risk; examined only if depth thresholds prove insufficient
- Whether zenz-v3.1 was trained with the EE07 right-context tag — accept risk; not used unless a measured check shows a gain
- Item-level overlap of AJIMEE-Bench and of UD GSD with zenz training data — accept risk; AJIMEE reported relatively
- Evidence conflict on the current aarch64 matmul path (pitfalls: scalar only; capability-map: NEON) — accept risk; both mean ISA-dependent scores, and the EVAL baseline task records the path actually taken
- Recorded judgment latency budget — none exists today; set by the EVAL baseline
