# Roadmap — fluentim own engine (脱 sweet-ime)

<!-- Written and owned by /gsd-path-roadmap. Rolling-wave: milestone-granularity
     scope for EVERY milestone; waves and tasks are planned only for the active
     milestone. Never edit a shipped entry except its Status, Archive, and
     Integrated fields; never edit an abandoned entry at all. Lives at
     .project/ top
     level and persists across milestones; it never archives. -->

<!-- Order follows SYNTHESIS.md § Replacement order (Order A, inference-first)
     as amended by CHARTER.md corrections. Current order (2026-12-15):
     EVAL → RUNTIME → MITSUME MEASUREMENT + CUT-OFF CORE →
     COMPOSER/ENGLISH → MITSUME CONVERSION (replaces DICT + CANDIDATES) →
     FRONTEND + LICENCE/DOCS → CALIBRATED MARGINAL CUT-OFF.
     - 2026-12-12 correction ("ターゲットになんとなくつっこんだ俺のうっかりなのよこれは"):
       aarch64 is removed from the program target; no pending or active entry
       builds, runs or checks aarch64 (qemu or native), except M006's item
       that removes it. Shipped entries keep their recorded aarch64 text
       unchanged.
     - 2026-12-13 correction ("接頭辞確率改造は後ろ倒し。…当面のマイルストーンは一旦
       sweet-imeなしで機能が動く状態にまず持っていき、その後にモデル開発(別レポジトリ)へ
       移行する"): the sweet-ime-free milestones come before the
       prefix-probability cut-off, which is now the last entry; the conditional
       cut-off model training entry (formerly M011 cutoff-model-training) left
       the program for a separate model repository and was removed.
     LICENCE/DOCS is merged into the milestone that deletes the last
     sweet-derived file, as SYNTHESIS.md § Settled (Licence/provenance flip)
     requires. Ids equal the bound git branch numbers (gsd-path/M004 is
     M004); renumbered from roadmap-local M001–M008 by owner ruling
     「番号を +3 して出荷を続ける」 (2026-12-12). Re-slice at the M006
     boundary (2026-12-14): M006 keeps its id, heading and slug
     `prefix-cutoff` (bound branch gsd-path/M006) but now carries the former
     M007 own-composer-english scope; former M008 own-dictionary → M007,
     M009 own-candidates → M008, M010 frontend-licence-flip → M009, former
     M006 prefix-cutoff content → M010 prefix-probability-cutoff; former M011 removed.
     - Re-slice at the M006 boundary (2026-12-15, CHARTER.md corrections
       2026-12-14 and 2026-12-15: Mitsume, "評価だけ先に許可 (推奨)",
       "M006 を Mitsume に差し替え (推奨)", "今すぐ Mitsume 移行に置き換える"):
       M006 keeps id, heading, slug `prefix-cutoff`, Status, Depends on,
       Archive and Integrated, and now carries the Mitsume measurement and
       per-segment-marginal cut-off core plus the aarch64 removal; the
       2026-12-14 M006 composer/English scope → M007 own-composer-english;
       2026-12-14 M007 own-dictionary + M008 own-candidates → merged and
       replaced by M008 mitsume-conversion; M009 frontend-licence-flip keeps
       its id (now depends on M008 only); M010 prefix-probability-cutoff →
       M010 marginal-cutoff (Mitsume per-segment marginals instead of zenz
       prefix probability). Former M011 stays removed. SYNTHESIS.md
       decisions "Candidate source", "Dictionary structure and compiler",
       "Cut-off judgment formulation", "Cut-off calibration" (zenz-specific
       parts) and "Replacement order" are superseded where the 2026-12-15
       correction conflicts.
     - Re-slice at the M007 boundary (2026-12-16, owner tolerance rulings at define:
       "誤確定率だけ 0.1 ポイントまで許す — 捨てた表の影響でわずかに動いても通す",
       "続けて測り、5% まで許す — 測定のぶれで落ちないようにする"): only M007
       success criterion 2 changes (wrong-commit +0.10 pt, back-to-back p95 +5%).
     - 2026-12-16 (CHARTER.md correction 2026-12-16, "そのまま組み込む"): M008 embeds
       the pinned mitsume-engine (with ggml) in the IME; scope, SC7, risks and open
       questions updated, the NEEDS-USER question removed; no port is planned. -->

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
Integrated: fc458b1f317db7b953cb7d4fac699ce9c2f36f06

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

Goal: The evaluation command measures the pinned mitsume-v1-nano against zenz-v3.1-xsmall under identical conditions, prototypes a per-segment cut-off confidence from Mitsume's marginals against today's margin, and sweeps the fixed `hold` rule, with the outcome committed as a report, while the IME stays unchanged and the aarch64 target is removed.
Depends on: [M005]
Surfaces: evaluation command, fcitx5 IME
Status: shipped
Archive: .project/archive/006-prefix-cutoff
Integrated: 383113d98543dc7050a73a52ee01f2f42142a2e1

Scope: in
- Pinning mitsume-engine (commit plus hash, with its ggml) and the mitsume-v1-nano weights (plus the lexicon and data files the engine needs) through Nix fixed-output fetches, built and run only inside the evaluation crate/command (2026-12-15 veto exception "評価だけ先に許可 (推奨)"); nothing in the IME, the C ABI or any installed run-time path
- Evaluating mitsume-v1-nano against zenz-v3.1-xsmall (the current default) under identical conditions on the same machine: AJIMEE-Bench, the Mozc regression TSVs, the UD GSD typing replay (wrong-commit rate, hold rate, keystrokes until flush), judgment latency p50/p95 and resident memory, in the existing report layout
- A prototype per-segment confidence built from Mitsume's per-edge marginals (`attn_marginal` matched to the candidate path's segment start, end and surface) and from the top-1/top-2 segment-candidate score gap, compared with today's margin on the UD GSD replay as risk-coverage (wrong-commit versus hold) curves
- A `hold` sweep of 1, 2 and 3 on the current engine and thresholds, reporting how much the fixed rule drives flushing (hold rate, keystrokes until flush, wrong-commit rate per setting)
- Removing the aarch64 target from the build and checks (charter correction 2026-12-12): the flake's aarch64-linux system and `eval-aarch64` package/app, the qemu cross-evaluation and its baseline files, and docs that name them (the runtime's NEON kernel source may stay as unbuilt code)
- Evaluation-only attribution for the pinned Mitsume parts (mitsume-engine and weights Apache-2.0, embedded Mozc BSD-3-Clause and Unicode License v3 tables, ggml MIT) documented with the evaluation command
- A committed report stating the outcome of each measurement and whether mitsume-v1-nano is not worse than zenz-v3.1-xsmall on every reported metric, as input to the M008 ruling

Scope: out
- Any default switch: the IME's converter, scorer, thresholds and `hold` stay as shipped in M005
- Mitsume or ggml in the IME, the C ABI or the installed package (external-inference-library veto still binds them; how Mitsume runs in the IME is decided after this measurement, M008)
- Rebuilding `english.dat` from SCOWL and installed Mitsume licence notices (M008)
- The calibrated cut-off judgment with depth thresholds and its switch-in (M010)
- The own romaji composer and English word classes (M007)
- Training a model or head (separate model repository, 2026-12-13 correction)

Success criteria
1. The evaluation command, run offline from the repository with networking disabled, builds the pinned mitsume-engine and loads the pinned mitsume-v1-nano files whose hashes match the Nix pins, and a second run on the same machine prints byte-identical non-latency sections for both engines.
2. The committed comparison report produced by the evaluation command shows, for mitsume-v1-nano and zenz-v3.1-xsmall on the same machine, AJIMEE-Bench accuracy, Mozc regression accuracy, UD GSD replay wrong-commit rate, hold rate and keystrokes until flush, judgment latency p50/p95 and resident memory.
3. The evaluation command prints risk-coverage curves on the UD GSD replay for the per-segment marginal confidence, the top-1/top-2 score gap and today's margin, and the committed report states which separates correct from wrong flushes better.
4. The evaluation command prints hold rate, keystrokes until flush and wrong-commit rate for `hold` = 1, 2 and 3 on the current engine, and the committed report states how much the fixed rule drives flushing.
5. The committed outcome report states for each metric whether mitsume-v1-nano is not worse than zenz-v3.1-xsmall, and names the evidence the M008 NEEDS-USER ruling needs (engine latency, memory, determinism, marginal exposure).
6. In the fcitx5 IME installed from the Nix package, typing with the default configuration behaves as before and the D-Bus harness passes; the installed package and the addon link no mitsume or ggml library or symbol, and workspace tests, the Nix output, privacy and provenance checks pass.
7. `nix flake show` lists no aarch64-linux output and no `eval-aarch64` package or app, no tracked aarch64 baseline file remains, and README.md and docs/ name no aarch64 or qemu command.

Risks
- The author-published 90% AJIMEE for mitsume-v1-nano (against 76.43% on AJIMEE v2) is the author's own measurement; fluentim's numbers may differ and the replay's wrong-commit and hold rates are unpublished
- ggml CPU results may vary across runs or thread counts; the determinism criterion may need a pinned single thread or a fixed thread count in the evaluation pass
- The per-edge marginals may not be exposed by mitsume-engine's public API (the C API gives the pruner CRF values; the fused marginals are internal), forcing a narrower prototype or a patched pinned build inside the evaluation only
- M005's checks state that `Cargo.lock` has no ggml package; wiring the engine into the evaluation crate must keep the IME build and closure free of it, and any check scoped to the whole lockfile must be re-scoped to the IME
- Mitsume's `english.dat` has no recorded source; the evaluation may need to run without it or with a SCOWL-built copy, which must be stated in the report
- LESSONS.md: OS-measured quantities (RSS, latency) belong in measured sections exempt from repeat-identity, and latency runs need a quiet-host owner confirmation

Open questions
- None

### M007 — own-composer-english

Goal: fluentim's own romaji composer and English/Japanese word-class handling, reading the third-party SCOWL list, replace sweet-engine's for `fluentim-input` and `fluentim-eval`, proven by identical readings and classes over every corpus keystroke stream.
Depends on: [M005]
Surfaces: evaluation command, fcitx5 IME
Status: shipped
Archive: .project/archive/007-own-composer-english
Integrated: 10d82a9cda5ae7de221c53fe7f2387d917b6439d

Scope: in
- An own romaji composer reproducing the default table's behaviour, with kana conversion helpers used by the input crate (still needed with Mitsume, which may consume kana)
- Own English word lookup and word splitting over the SCOWL list, SCOWL attribution kept
- `fluentim-input` and `fluentim-eval` stop importing `sweet_engine::romaji` (including `Composer`) and `sweet_engine::english`; the evaluation's keystroke generator round-trips against the own composer
- An equality report over every keystroke stream of the evaluation corpora (readings and classes, diff = 0), produced by the evaluation command and committed before the old imports are removed
- Dropping the sweet-authored `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` where the replaced word-class path (`is_known_word`) read them, with every class difference each causes listed with its count and its evaluation effect reported (user ruling "すべて捨て、影響を評価で示す（推奨）")

Scope: out
- The user romaji table (`read_romaji_table`, `set_rules`) — never wired into fluentim, not carried over
- sweet-engine's internal composer copy used by its `build.rs` and lattice — removed with the engine in M009
- The dictionary's use of `tech_terms.tsv` and `vrchat.tsv` (replaced with the sweet-engine dictionary in M008)
- Rebuilding or curating the SCOWL data (charter veto)
- Mitsume measurement and the cut-off judgment (M006, M010)

Success criteria
1. The committed equality report from the evaluation command shows the own composer's readings identical to the old composer's over every keystroke stream of the four corpora, and English/Japanese classes identical except the listed words that came only from the dropped `english.tsv`, `tech_terms.tsv` and `vrchat.tsv`, with the count per table.
2. The evaluation command's report on the same machine is identical to the previous default's in the non-latency sections, or differs only by the reported effect of the dropped tables with wrong-commit rate at most 0.10 percentage points higher and AJIMEE accuracy not lower, and judgment latency p95, measured back to back with the previous composer on the same quiet host, at most 5% higher.
3. In the fcitx5 IME, typing romaji and English words shows the same preedit and commits as before (D-Bus harness passes), and `fluentim-input` and `fluentim-eval` contain no `sweet_engine` import.
4. The SCOWL notice stays installed, and workspace tests, the Nix output, privacy and provenance checks pass.

Risks
- `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` may carry common words whose loss changes English hold behaviour more than the evaluation corpora show
- Undocumented corner cases in the old composer (`n'`, doubled consonants, symbols) must be matched exactly or the diff = 0 gate fails
- The evaluation's keystroke streams are validated against the composer under test; the equality report must run with both composers side by side before the old import goes
- M006 adds a Mitsume path to the evaluation crate; the equality report must cover the default engine path the IME uses

Open questions
- None

### M008 — mitsume-conversion

Goal: Mitsume becomes the default converter in the IME and the evaluation, replacing the sweet-engine dictionary, lattice/converter and zenz reranking, switched in only when the evaluation shows it not worse, with `english.dat` rebuilt from fluentim's SCOWL list, Mitsume's licence notices installed and the conversion-context judgment carried over at no lower quality.
Depends on: [M006, M007]
Surfaces: evaluation command, fcitx5 IME, installed package
Status: shipped
Archive: .project/archive/008-mitsume-conversion
Integrated: 40de13406a9d282a6f954d3af846cf8882450ea2

Scope: in
- Running the pinned Mitsume (engine, weights and its Mozc OSS + SudachiDict lexicon) as the IME's converter by the embedded pinned mitsume-engine (mitsume-core, mitsume-ggml and ggml at the pinned revision) per the 2026-12-16 charter correction, selectable beside the old converter until the evaluation passes, then made default
- `fluentim-rule` and the addon's dictionary probe stop using `sweet_engine::{Conversion, Converter, Dictionary}`; `sweet-dictc` and the Nix dictc step deleted once Mitsume is default
- Number, width, spelling and katakana handling taken from Mitsume or explicitly dropped, with the measured effect of each sweet-engine lattice extra reported (charter Full scope "Input pieces")
- The conversion-context judgment carried over onto the Mitsume path at no lower quality (by Mitsume's own left-context conditioning or by keeping the zenz scorer for it, per the RESEARCH question)
- Re-fitting the current margin thresholds (`threshold_nats`, `strong_nats`) after the converter change by the same committed threshold-sweep method M005 used, recorded as its own step
- `english.dat` rebuilt from fluentim's SCOWL list with `mitsume-english`, reproducibly from the repository
- Installed licence notices for mitsume-engine and weights (Apache-2.0), the embedded Mozc BSD-3-Clause and Unicode License v3 tables and ggml (MIT) when shipped, the Mozc and SudachiDict notices aligned to Mitsume's lexicon, and the provenance check updated for them
- Removing the sweet-authored dictionary tables (`compounds.tsv`, `cost_adjustments.tsv`, `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`), `emoji.tsv`, `eval/everyday.tsv` and `eval/newwords.tsv` from every fluentim read path, with their evaluation effect reported (user ruling "すべて捨て、影響を評価で示す（推奨）")

Scope: out
- fluentim's own dictionary compiler and own candidate generator (2026-12-15 correction "今すぐ Mitsume 移行に置き換える")
- Rebuilding or curating Mozc, SudachiDict or Mitsume data beyond the `english.dat` rebuild from SCOWL (charter veto)
- A change of the cut-off judgment statistic (M010)
- Moving `paths`, renaming the C ABI and deleting the sweet-engine crate (M009)
- Learning and user dictionaries (charter veto); prediction (not carried over)

Success criteria
1. The evaluation command's comparison on the same machine shows Mitsume as default with wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher than the previous default and the recorded baseline, with hold rate, keystrokes until flush, Mozc regression accuracy and resident memory reported.
2. The evaluation command reports the conversion-context judgment's accuracy on the context-bearing evaluation items not lower than the previous default's, and lists every sweet-engine lattice extra and dropped table as carried by Mitsume or dropped with its measured effect.
3. In the fcitx5 IME installed from the Nix package, typing with the default configuration converts through Mitsume, and the D-Bus harness passes.
4. The installed package carries the Mitsume, Mozc, SudachiDict, Unicode and (when shipped) ggml notices and an `english.dat` whose documented rebuild command from the SCOWL list reproduces it byte for byte; the provenance, Nix output and privacy checks pass.
5. No fluentim crate imports sweet-engine's converter or dictionary types, no `sweet-dictc` crate or Nix dictc step remains, and no fluentim crate reads any of the sweet-authored tables or the two `eval/*.tsv` files.
6. The re-fitted margin thresholds and their sweep are committed, and the documented sweep command reproduces the chosen values exactly.
7. The IME's run-time path links no external inference library other than the pinned mitsume-engine (with its ggml) permitted by the 2026-12-16 charter correction.

Risks
- A negative or mixed M006 result (Mitsume worse than zenz-v3.1-xsmall on the replay or latency) invalidates this milestone and requires a re-slice before its planning
- Embedding mitsume-engine brings its ggml/C++ build into the Nix IME package and the fcitx5 addon; M006 found two Mitsume engines converting concurrently in one process not repeatable while the IME's model switch runs two engines at once, and showed determinism only at 1 thread
- Mitsume may lack left-context conditioning equal to today's conversion-context judgment, keeping the zenz scorer (and its CC BY-SA notice) in the IME
- Mitsume's segmentation changes the cut-off rival sets; uncaught, this raises wrong commits before the re-fit
- Hidden sweet-engine lattice heuristics and dropped tables may carry more everyday accuracy than the public corpora exercise

Open questions
- [RESEARCH] Does Mitsume carry left-context conditioning equivalent to the conversion-context judgment, or must fluentim keep zenz for it?

### M009 — frontend-licence-flip

Goal: The fcitx5 addon, C ABI, crate names and environment variables carry no sweet-ime naming, `paths` lives in the new `fluentim-paths` crate, the last sweet-derived file (the sweet-engine crate) is deleted, and LICENSE, installed notices, provenance/Nix-output/privacy checks and docs are updated so no sweet-ime code or notice remains.
Depends on: [M008]
Surfaces: fcitx5 IME, installed package, evaluation command
Status: shipped
Archive: .project/archive/009-frontend-licence-flip
Integrated: f83a39452e25563cef27906045c810b0e4f30728

Scope: in
- Renaming the `sweet_*` C ABI functions, `cpp/sweet_ime.h`, `libsweet_fcitx5.a`/`sweet-fcitx5` and `SWEET_TEST_DBUS_CONFIG` to fluentim names, including the evaluation crate's use of the renamed settings crate
- Renaming the sweet-derived names the SC1 grep does not match (`SweetContext`, `SweetState`, `SweetCandidateWord`, `SweetNotifyFn`, `Converter::Sweet`); `Converter::Sweet` keeps its 2.7/1.39 values and evaluation output is unchanged
- Moving `paths` into a new crate `fluentim-paths` (with a `scripts/check-privacy.sh` allowance for it) and deleting the sweet-engine crate, its `build.rs` and remaining embedded tables
- Rewriting LICENSE, `scripts/check-provenance.sh`, `scripts/check-nix-output.sh`, the `scripts/check-privacy.sh` engine-path references and the installed notices in one step; LICENSE becomes MIT `Copyright (c) 2026 YuSabo90002` without the sweet-ime notice; dropping the installed sweet-ime licence notice; keeping the upstream MIT notice in README's history section
- Updating README and docs for the own engine, Mitsume conversion, the evaluation command and the third-party data notices, including DOCS-AUDIT fix-doc items #12–#22, deleting the walkthrough's side-by-side sweet-ime comparison steps, and moving README line 7's sweet-ime sentence into the history section
- The final program comparison against the recorded baseline

Scope: out
- Behaviour changes to judgment or conversion (rename and moves are behaviour-neutral)
- Rebuilding third-party data (charter veto)

Success criteria
1. The charter SC1 `git grep` with the 2026-12-17 exclusion, `git grep -n -i -E 'sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_' -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project' ':!eval/baseline'`, prints only lines in README.md's history section (the existing `### sweet-ime` subsection under `## 出典とライセンス`); committed reports under `eval/baseline/` are byte-unchanged; and the workspace has no sweet-derived crate, file, symbol (including `SweetContext`, `SweetState`, `SweetCandidateWord`, `SweetNotifyFn`, `Converter::Sweet`), C ABI name or environment variable.
2. The evaluation command's non-latency output on the same machine is identical to M008's default, and its comparison against the recorded baseline shows wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher (charter SC3).
3. In the fcitx5 IME installed from the renamed Nix package, the addon loads, converts and commits, and the D-Bus harness passes with the renamed environment variable.
4. The installed package contains no `licenses/sweet-ime.txt` and keeps the Mitsume, Mozc, SudachiDict, Unicode, SCOWL notices and every other notice M008 ships (including ggml MIT); the rewritten provenance, Nix output and privacy checks pass.
5. The flake builds for x86_64-linux with CPU only, and the installed package links no external inference library other than one a recorded charter correction permits (charter SC5).

Risks
- The SC1 grep pattern collides with history text, pipeline files and committed evaluation reports; exclusions must stay exactly as the charter states (including `':!eval/baseline'` from the 2026-12-17 correction)
- Renaming the C ABI and library breaks the addon load silently if the CMake and C++ sides miss a symbol
- Gate scripts are edited in the same milestone they verify; the strict privacy check must run against a tree that tracks `.project/` (LESSONS.md)
- If M008 kept any sweet-engine path selectable as a fallback, its deletion here is the first time the IME runs without it

Open questions
- None

### M010 — marginal-cutoff

Goal: The cut-off judgment is computed from Mitsume's calibrated per-segment marginal probabilities with right-context-depth thresholds, replacing the fixed `hold` rule and `threshold_nats`, and becomes default only when the replay shows it not worse than the margin judgment, with calibration data, method, parameters and curve committed; a negative measurement is recorded and the margin judgment stays default.
Depends on: [M008]
Surfaces: evaluation command, fcitx5 IME
Status: shipped
Archive: .project/archive/010-marginal-cutoff
Integrated: null

Scope: in
- The per-segment marginal statistic from the M006 prototype computed by fluentim on the default Mitsume path in both the evaluation and the IME
- Depth thresholds ρ_d replacing `threshold_nats` plus the fixed `hold` rule; LocalAgreement as an optional extra condition evaluated on the replay
- Ablation of the top-1/top-2 score gap and the homophone gap; unknown-word and reselection holds kept
- Calibration per right-context depth: fit on the UD GSD train subset, threshold choice on dev, report on test, from the wrong-commit-versus-hold risk-coverage curve, with exact reproduction
- A first measurement comparing the calibrated marginal judgment against the margin judgment on the replay before the switch is wired
- The margin judgment kept selectable until the new one is shown not worse; a negative result is recorded and the margin judgment stays default
- Judge memo and slot caps reported by the harness

Scope: out
- Monte Carlo marginalisation over sampled reading continuations (cost forbidden by the CPU-only and latency vetoes)
- Training a model or head — out of this program, moved to a separate model repository (2026-12-13 charter correction)
- Mitsume's `prefix_window` as a commit mechanism (it bounds live-conversion compute, it does not commit)
- Changes to the converter or the conversion-context judgment

Success criteria
1. The evaluation command prints risk-coverage curves of the calibrated marginal judgment and of the margin judgment on the UD GSD test split for the default converter, and states which one is better.
2. The evaluation command's comparison against the baseline on the same machine shows the default cut-off judgment with wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher, with hold rate and keystrokes until flush reported.
3. The calibration data selection, script, fitted parameters per depth and curve are committed, and rerunning the documented calibration command reproduces the committed parameters exactly (charter SC4).
4. In the fcitx5 IME with the default configuration the default cut-off judgment decides flushes without the fixed `hold` rule when the marginal judgment is default, the alternative judgment is selectable by configuration, and the D-Bus harness passes.
5. The repository records the outcome of the marginal-judgment measurement, and when it is negative the record states that the margin judgment stays default.

Risks
- Mitsume's marginals are uncalibrated CRF values from the pruner, not the internal fused marginals; they may not separate correct from wrong flushes better than the margin, which keeps the margin judgment default
- Marginals over a partial reading mid-sentence may be unstable; calibration must absorb it per depth
- UD GSD text may overlap Mitsume's Wikipedia and Common Crawl training data, flattering absolute numbers (reported relatively)

Open questions
- None
