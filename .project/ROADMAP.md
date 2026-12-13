# Roadmap — fluentim own engine (脱 sweet-ime)

<!-- Written and owned by /gsd-path-roadmap. Rolling-wave: milestone-granularity
     scope for EVERY milestone; waves and tasks are planned only for the active
     milestone. Never edit a shipped entry except its Status, Archive, and
     Integrated fields; never edit an abandoned entry at all. Lives at
     .project/ top
     level and persists across milestones; it never archives. -->

<!-- Order follows SYNTHESIS.md § Replacement order (Order A, inference-first):
     EVAL → RUNTIME → CUTOFF → COMPOSER/ENGLISH → DICT → CANDIDATES →
     FRONTEND + LICENCE/DOCS, plus the conditional own-model milestone.
     LICENCE/DOCS is merged into the milestone that deletes the last
     sweet-derived file, as SYNTHESIS.md § Settled (Licence/provenance flip)
     requires. Ids equal the bound git branch numbers (gsd-path/M004 is
     M004); renumbered from roadmap-local M001–M008 by owner ruling
     「番号を +3 して出荷を続ける」 (2026-12-12). -->

## Milestones

### M004 — evaluation-baseline

Goal: One documented offline Nix command replays pinned public corpora through `InputMachine` and the current engine's `Judge` exactly as the IME does and prints a deterministic report, and the baseline measured on the current, untouched engine is committed.
Depends on: []
Surfaces: evaluation command
Status: shipped
Archive: .project/archive/004-evaluation-baseline
Integrated: 0f6c97728c62e70d91096a5afe55593dd27c8a2e

Scope: in
- A fluentim-owned evaluation crate that judges synchronously at every keystroke with the IME's request shape (`detect: false`, `cut: Some(reading.len())`), superseding the role of `sweet-cli eval`/`eval-ajimee`/`bench`
- Nix fixed-output fetches (commit plus sha256) of UD Japanese GSD, AJIMEE-Bench `evaluation_items.json`, Mozc `quality_regression_test` TSVs and the ITA corpus; nothing fetched at run time
- UD GSD typed-reading rebuild from UniDic fields with excluded sentences counted, bunsetsu ground truth, seeded train/dev/test splits
- A fluentim-authored kana-to-romaji keystroke generator, every line round-trip-checked against the composer in use
- Metrics: wrong-commit rate, hold rate, keystrokes until flush, AJIMEE exact match and MinCER, Mozc regression accuracy, per-segment margin and homophone-gap distributions, resident memory; judgment latency p50/p95 in a separate pinned-thread pass
- Baseline of the current engine (main 2562180 lineage) labelled with machine, ISA, CPU feature path, model and commit: x86_64 (AVX2+FMA) quality and latency for xsmall, small labelled uncalibrated, and an aarch64 quality baseline under Nix qemu-aarch64 emulation; committed to the repository
- Documentation of the command and of the data licences and attribution (UD GSD CC BY-SA 4.0, AJIMEE-Bench CC BY-SA 3.0, Mozc BSD-3, ITA Unlicense)

Scope: out
- Any behaviour change to sweet-engine, sweet-zenz, the judge or the frontend — the baseline measures the engine as shipped
- Deleting `sweet-cli` — it depends on `ZenzReranker` and goes with sweet-zenz in M005
- aarch64 latency — measured on x86_64 only (user ruling "Nix の qemu で確かめる（推奨）")
- The user's input log, network services, the zenz-v2.5 dataset or any tracked `*.jsonl` as evaluation data (charter veto)

Success criteria
1. The evaluation command, run offline from the repository with networking disabled, prints a report whose header names machine, ISA, CPU feature path, model and commit, and whose body shows wrong-commit rate, hold rate, keystrokes until flush, AJIMEE accuracy, Mozc regression accuracy, score-distribution summaries and resident memory, with latency p50/p95 in a separate section; a second run prints byte-identical non-latency sections.
2. The evaluation command's report states how many UD GSD sentences were excluded by the reading-rebuild check, every replayed keystroke line round-trips through the composer, and a committed hand-checked sample of rebuilt readings records its agreement rate.
3. The committed baseline holds the x86_64 xsmall quality and latency numbers, the small-model numbers labelled uncalibrated, and the aarch64 quality numbers from qemu emulation, each produced by the evaluation command on the unchanged current engine; rerunning the command on the same machine reproduces the committed non-latency numbers exactly.
4. Evaluation data JSON is read only inside the evaluation crate, no `*.jsonl` is tracked, any tracked `*.tsv` is allow-listed, and `scripts/check-privacy.sh` passes in its strict mode against a tree that tracks `.project/`.
5. The daily IME is unchanged and usable: workspace tests, the D-Bus harness, the Nix output check, and the privacy and provenance checks pass.

Risks
- The UD GSD reading-rebuild rules are untested; a low agreement rate would weaken every later replay number (wave-1 blocker per SYNTHESIS.md)
- Latency numbers are noisy on a desktop machine; p95 comparisons need a pinned thread count and repeated passes to be meaningful
- Running the replay under qemu-aarch64 emulation may be slow enough to need a reduced but fixed corpus subset for the aarch64 baseline
- LESSONS.md: a privacy check run in a narrowed scope once missed a tracked `.project` file; touching `scripts/check-privacy.sh` (tsv allowlist) needs the strict check in Verify

Open questions
- None

### M005 — own-runtime

Goal: fluentim's own pure-Rust CPU GPT-2 runtime scores the pinned zenz-v3.1 weights deterministically on x86_64 and aarch64, becomes the default scorer at the current thresholds only after the evaluation shows it not worse with p95 not higher, and sweet-zenz, `sweet-zenz-pack` and `sweet-cli` are deleted.
Depends on: [M004]
Surfaces: evaluation command, fcitx5 IME
Status: shipped
Archive: .project/archive/005-own-runtime
Integrated: null

Scope: in
- A new fluentim runtime crate written from the model definition: safetensors loading of the unmodified pinned files with in-memory int8 per-column weight quantization, f32 activations, pre-LN GPT-2 forward pass, `gelu_new`, learned positions and the character-level byte-fallback tokenizer
- Scalar reference plus AVX2 and NEON kernels with one fixed reduction order, no fused multiply-add, `libm` transcendentals, thread-count-independent results
- Tree/batched scoring of a candidate trie over a cached prefix; longest-common-token-prefix KV reuse with separate slots per prompt family; an explicit length bound with hold past it; LRU-capped memos and slots
- The conversion-context prompt reproduced byte for byte (conversion-context judgment carried over at no lower quality)
- The own runtime selectable by configuration beside the old scorer until the evaluation passes, then made default
- A golden score-dump hash in the evaluation command, checked across repeated runs, SIMD and scalar paths, warm and cold cache, and x86_64 versus qemu-aarch64
- If the wave-1 latency measurement shows p95 above the baseline, int8 activations with int32 accumulation as a separately measured step with its own recalibration before switch-in
- Deleting sweet-zenz (including `ZenzReranker`, `generate`, the GGUF loader), `sweet-zenz-pack` and `sweet-cli` at switch-in

Scope: out
- Any change to the cut-off judgment statistic or thresholds beyond a recorded re-calibration forced by numeric change (M006)
- candle, onnxruntime, llama.cpp, tract or any tensor/inference framework; GPU inference (charter veto, user ruling "入れる。使わない（推奨）")
- Build-time converted or cached weight files, run-time cache files
- Model generation, reranking and prediction paths (not carried over)

Success criteria
1. The evaluation command run against the own runtime prints the same golden score-dump hash across two runs, across the SIMD and scalar paths, between warm-cache and cold-prefill scoring, and on x86_64 and under qemu-aarch64 (charter SC2 for the own engine).
2. The evaluation command's comparison against the committed baseline on the same x86_64 machine shows wrong-commit rate not higher, hold rate and keystrokes until flush not higher, AJIMEE accuracy not lower and judgment latency p95 not higher, together with the score-delta distribution against the old scorer.
3. In the fcitx5 IME installed from the Nix package, typing with the default configuration converts and flushes through the own runtime, the D-Bus harness passes, and the old scorer is no longer selectable because it is deleted.
4. The workspace contains no sweet-zenz, `sweet-zenz-pack` or `sweet-cli` crate, and `Cargo.lock` contains no candle, onnxruntime, llama.cpp, ggml or tract package.
5. The installed weights match their pinned SHA-256 unmodified, a prompt beyond the length bound yields a hold in a test rather than a clamped score, and the privacy, provenance and Nix output checks pass.

Risks
- Deterministic kernels (fixed order, no FMA, `libm`) may cost enough latency to break the "今より遅くしない" veto; int8 activations then move scores and need recalibration
- `libm` may not be bit-identical across ISAs; the fallback is own polynomial `exp`/`tanh`, more code to keep identical
- Small score deltas against sweet-zenz move flushes at the uncalibrated 3.0/1.39 thresholds
- Sliding 40-character left context forces cold prefills after flushes; their cost shows up in p95

Open questions
- None

### M006 — prefix-cutoff

Goal: The cut-off judgment is computed from the own runtime's calibrated prefix probability with right-context-depth thresholds and becomes default only when the replay shows it not worse than the margin judgment, with calibration data, method, parameters and curve committed; a negative measurement is recorded and activates M011.
Depends on: [M005]
Surfaces: evaluation command, fcitx5 IME
Status: pending
Archive: null
Integrated: null

Scope: in
- The prefix log-probability statistic read from the own runtime's trie pass with no EOS term, never flushing inside a byte-fallback token
- Depth thresholds ρ_d replacing `threshold_nats` plus fixed `hold = 3`; LocalAgreement as an optional extra condition evaluated on the replay
- Ablation of draft agreement and the homophone gap; unknown-word and reselection holds kept
- Calibration per model (xsmall and small) and per depth: fit on the UD GSD train subset, threshold choice on dev, report on test, from the wrong-commit-versus-hold risk-coverage curve
- A first measurement comparing calibrated prefix probability against today's margin on the replay before the switch is wired
- The margin judgment kept selectable until the new one is shown not worse; if prefix probability is not better, the margin judgment on the own runtime is recalibrated by the same committed method and the negative result is recorded
- Judge memo and slot caps reported by the harness

Scope: out
- Monte Carlo marginalisation over sampled reading continuations (cost forbidden by the CPU-only and latency vetoes)
- Training a model or head (M011)
- Changes to the conversion-context prompt or the candidate source

Success criteria
1. The evaluation command prints risk-coverage curves of calibrated prefix probability and of the margin judgment on the UD GSD test split for xsmall and small, and states which one is better.
2. The evaluation command's comparison against the baseline on the same machine shows the default cut-off judgment with wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher, with hold rate and keystrokes until flush reported.
3. The calibration data selection, script, fitted parameters and curve are committed, and rerunning the documented calibration command reproduces the committed parameters exactly (charter SC4).
4. The replay reports zero flushes inside a multi-byte byte-fallback token.
5. In the fcitx5 IME with the default configuration the calibrated cut-off judgment decides flushes, the alternative judgment is selectable by configuration, and the D-Bus harness passes.
6. The repository records the outcome of the prefix-probability measurement, and when it is negative the record states that M011 is live.

Risks
- Prefix probability may not separate correct from wrong flushes better than the margin (unmeasured); that outcome makes M011 live
- Mid-sentence prefixes are out of zenz-v3.1's training distribution; calibration must absorb it per depth
- UD GSD text may overlap zenz training data, flattering absolute numbers (reported relatively)

Open questions
- None

### M007 — own-composer-english

Goal: fluentim's own romaji composer and English/Japanese word-class handling, reading the third-party SCOWL list, replace sweet-engine's for `fluentim-input`, proven by identical readings and classes over every corpus keystroke stream.
Depends on: [M004]
Surfaces: evaluation command, fcitx5 IME
Status: pending
Archive: null
Integrated: null

Scope: in
- An own romaji composer reproducing the default table's behaviour, with kana conversion helpers used by the input crate
- Own English word lookup and word splitting over the SCOWL list, SCOWL attribution kept
- `fluentim-input` stops importing `sweet_engine::romaji` and `sweet_engine::english`
- An equality report over every keystroke stream of the evaluation corpora (readings and classes, diff = 0)
- Dropping the sweet-authored `english.tsv` where the replaced part read it, with every class difference it causes listed and its evaluation effect reported (user ruling "すべて捨て、影響を評価で示す（推奨）")

Scope: out
- The user romaji table (`read_romaji_table`, `set_rules`) — never wired into fluentim, not carried over
- sweet-engine's internal composer copy used by its `build.rs` and lattice — removed with the engine in M010
- Rebuilding or curating the SCOWL data (charter veto)

Success criteria
1. The evaluation command's equality report shows the own composer's readings identical to the old composer's over every keystroke stream of the four corpora, and English/Japanese classes identical except the listed words that came only from the dropped `english.tsv`, with their count.
2. The evaluation command's report on the same machine is identical to the previous default's in the non-latency sections, or differs only by the reported effect of the dropped table with wrong-commit rate not higher and AJIMEE accuracy not lower, and judgment latency p95 not higher.
3. In the fcitx5 IME, typing romaji and English words shows the same preedit and commits as before (D-Bus harness passes), and `fluentim-input` contains no `sweet_engine` import.
4. The SCOWL notice stays installed, and workspace tests, the Nix output, privacy and provenance checks pass.

Risks
- `english.tsv` may carry common words whose loss changes English hold behaviour more than the evaluation corpora show
- Undocumented corner cases in the old composer (`n'`, doubled consonants, symbols) must be matched exactly or the diff = 0 gate fails

Open questions
- None

### M008 — own-dictionary

Goal: fluentim's own dictionary compiler and reader, built from Mozc OSS and SudachiDict raw v1 as-is through a documented POS/cost mapping, replace `sweet-dictc` and the `SWDICT01` reader, proven by lookup equality, and the old compiler and Nix dictc step are deleted.
Depends on: [M004]
Surfaces: evaluation command, fcitx5 IME
Status: pending
Archive: null
Integrated: null

Scope: in
- An own compiler reading Mozc `id.def`, `connection_single_column.txt`, `dictionary00-09.txt` and SudachiDict raw v1 `*_lex.csv` through a documented POS/cost mapping layer
- An own mmap layout (`fst` reading map, fixed-size entries, string pool, connection matrix) with an own common-prefix walk, serving the existing converter until M009
- A lookup-equality report over every reading against today's `SWDICT01` content
- Dropping the sweet-authored dictionary tables (`compounds.tsv`, `cost_adjustments.tsv`, `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`) where the replaced parts read them, with their entries listed and evaluation effect reported
- The addon's dictionary probe using the own reader; `sweet-dictc` and the Nix dictc step deleted; the SudachiDict "Changes" statement rewritten for the own compiler

Scope: out
- Curation or rebuilding of Mozc or SudachiDict data (charter veto)
- The candidate generator, lattice and segmentation rules (M009)
- crawdad or LOUDS layouts (SYNTHESIS.md § Dictionary structure and compiler)

Success criteria
1. The evaluation command's lookup-equality report shows the own reader returning the same entries as `SWDICT01` for every reading, except the listed entries that came only from the dropped sweet-authored tables, with their count.
2. The evaluation command's comparison against the baseline on the same machine shows wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher, with the dropped tables' effect reported.
3. The fcitx5 IME installed from the Nix package converts with the dictionary built by the own compiler, and the D-Bus harness passes.
4. No `sweet-dictc` crate or Nix dictc step remains, the installed SudachiDict and Mozc notices describe the own compiler's changes, and the provenance, Nix output and privacy checks pass.

Risks
- The SudachiDict POS/cost mapping is fluentim's own; mismatches against today's merged costs show up as non-zero lookup diffs
- Dropping `tech_terms.tsv`, `vrchat.tsv` and `net_slang.tsv` may visibly lower conversion of those words in daily use while the public evaluation barely moves
- SudachiDict V0 sources going away upstream; only raw v1 is read

Open questions
- None

### M009 — own-candidates

Goal: fluentim's own Viterbi n-best lattice over Mozc connection costs, with bunsetsu boundaries from Mozc `segmenter.def`/`boundary.def` and own number, width, spelling and katakana handling, replaces sweet-engine's converter as the candidate source and becomes default only when the evaluation shows it not worse.
Depends on: [M006, M007, M008]
Surfaces: evaluation command, fcitx5 IME
Status: pending
Archive: null
Integrated: null

Scope: in
- Own lattice construction and n-best search over the own dictionary, scored by the own runtime
- Segment boundaries from Mozc's published rule files replacing the hand-coded PosClass rules
- Each live extra of today's lattice (number readings to kanji or Arabic digits, counters, romaji-spelled English, long-vowel variants, katakana forms, hiragana insertion, width handling, context bonus and penalty heuristics) rewritten or explicitly dropped with its measured effect
- `fluentim-rule` stops importing `sweet_engine::{Conversion, Converter, Dictionary}`; the old converter selectable until the new one passes
- Recalibrating the cut-off judgment after the segmentation change with the committed M006 method
- Removing `eval/everyday.tsv`, `eval/newwords.tsv` and `emoji.tsv` from every fluentim read path (user ruling "すべて捨て、影響を評価で示す（推奨）")

Scope: out
- Model generation as the sole candidate source (SYNTHESIS.md § Candidate source)
- A Zenzai-style verifier adding rivals — a later, separately measured step outside this charter's required scope
- Learning, user dictionaries, prediction and `special.rs` (not carried over)
- Moving `paths` and deleting the sweet-engine crate (M010)

Success criteria
1. The evaluation command reports per-category deltas (numbers, English spellings, katakana, long vowels) on the Mozc regression TSVs and AJIMEE-Bench, and its comparison against the baseline on the same machine shows the default candidates with wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher.
2. The evaluation command's report lists every lattice extra as rewritten or dropped with its measured effect.
3. The recalibrated cut-off parameters are committed and the documented calibration command reproduces them exactly.
4. In the fcitx5 IME, typing numbers, English words and katakana loanwords converts through the own candidates by default, and the D-Bus harness passes.
5. No fluentim crate other than sweet-engine itself imports sweet-engine's converter or dictionary types, and no fluentim crate reads any of the seven sweet-authored tables or the two imported `eval/*.tsv` files.

Risks
- `segmenter.def` boundaries change segmentation and so the cut-off rival sets; uncaught, this raises wrong commits
- Hidden lattice heuristics may carry more accuracy than the public evaluation corpora exercise
- Largest replacement of the program; if it cannot reach "not worse", the old converter stays default and sweet-engine cannot be deleted in M010

Open questions
- None

### M010 — frontend-licence-flip

Goal: The fcitx5 addon, C ABI, crate names and environment variables carry no sweet-ime naming, `paths` lives in a fluentim crate, sweet-engine is deleted, and LICENSE, installed notices, provenance/Nix-output/privacy checks and docs are updated so no sweet-ime code or notice remains.
Depends on: [M005, M009]
Surfaces: fcitx5 IME, installed package, evaluation command
Status: pending
Archive: null
Integrated: null

Scope: in
- Renaming the `sweet_*` C ABI functions, `cpp/sweet_ime.h`, `libsweet_fcitx5.a`/`sweet-fcitx5` and `SWEET_TEST_DBUS_CONFIG` to fluentim names
- Moving `paths` into a fluentim crate and deleting the sweet-engine crate, its `build.rs` and remaining embedded tables
- Rewriting LICENSE, `scripts/check-provenance.sh`, `scripts/check-nix-output.sh`, the `scripts/check-privacy.sh` engine-path references and the installed notices in one step; removing the installed sweet-ime notice; keeping the MIT notice in README's history section
- Updating README and docs for the own engine, the evaluation command and the third-party data notices
- The final program comparison against the recorded baseline

Scope: out
- Behaviour changes to judgment or candidates (rename and moves are behaviour-neutral)
- Rebuilding third-party data (charter veto)

Success criteria
1. The charter SC1 `git grep` for sweet-ime identifiers prints only lines in README.md's history section, and the workspace has no sweet-derived crate, file, symbol, C ABI name or environment variable.
2. The evaluation command's non-latency output on the same machine is identical to M009's default, and its comparison against the recorded baseline shows wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher (charter SC3).
3. In the fcitx5 IME installed from the renamed Nix package, the addon loads, converts and commits, and the D-Bus harness passes with the renamed environment variable.
4. The installed package contains no `licenses/sweet-ime.txt` and keeps the Mozc, SudachiDict, zenz CC BY-SA 4.0 and SCOWL notices; the rewritten provenance, Nix output and privacy checks pass.
5. The flake builds for x86_64-linux and aarch64-linux with CPU only and no external inference library (charter SC5).

Risks
- The SC1 grep pattern collides with history text and pipeline files; exclusions must stay exactly as the charter states
- Renaming the C ABI and library breaks the addon load silently if the CMake and C++ sides miss a symbol
- Gate scripts are edited in the same milestone they verify; the strict privacy check must run against a tree that tracks `.project/` (LESSONS.md)

Open questions
- None

### M011 — cutoff-model-training

Goal: Live only if M006 records that zenz-v3.1 prefix probability cannot improve the cut-off judgment: a small model or head specialised for the cut-off judgment, trained on public corpora and run by the own runtime, becomes default when the evaluation shows it better than M006's default and not worse elsewhere.
Depends on: [M006]
Surfaces: evaluation command, fcitx5 IME
Status: pending
Archive: null
Integrated: null

Scope: in
- A reproducible offline training pipeline on pinned public corpora, excluding the evaluation test split
- Running the trained model or head in the own CPU runtime with the same determinism guarantees
- Calibration by the committed M006 method and a switch behind the configuration seam
- Licence and attribution of the trained weights and their training data, installed with the package

Scope: out
- The user's input log, network services or learning from the user as training data (charter veto)
- GPU inference or external inference libraries at run time (charter veto)
- Building this milestone at all when M006 records a positive result — the entry is then abandoned at a milestone boundary by user ruling

Success criteria
1. The evaluation command shows the trained judgment's risk-coverage curve better than M006's default on the UD GSD test split, with wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher against the baseline on the same machine.
2. The training command, data pins, fitted calibration and the trained weights' SHA-256, licence and attribution are committed, and the evaluation command's golden score-dump hash is identical on x86_64 and under qemu-aarch64.
3. In the fcitx5 IME with the default configuration the trained judgment decides flushes, and the D-Bus harness, privacy and provenance checks pass.

Risks
- Public reading-annotated corpora are small; a trained head may not beat the calibrated margin either
- Training data licences (CC BY-SA share-alike) may bind the trained weights' licence
- Leakage between training data and the UD GSD test split would flatter the result

Open questions
- [RESEARCH] Which public, licence-compatible corpora and which model or head shape (separate small model versus a head on zenz-v3.1 hidden states) suit a cut-off judgment within the latency budget?
- [NEEDS-USER] The veto names GPU inference only; may offline training use a GPU, or must training also be CPU-only?
