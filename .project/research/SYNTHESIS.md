# Synthesis

<!-- Written by the decider role. Milestone scope: M008 mitsume-conversion.
     The planner treats Decisions as settled. Program decisions in
     .project/SYNTHESIS.md bind except where CHARTER Corrections 2026-12-15 and
     2026-12-16 supersede them (Candidate source, Dictionary structure and
     compiler, Replacement order, zenz-specific cut-off parts, and the Settled
     line "Conversion-context judgment — carried over unchanged: prompt …",
     which the 2026-12-15 correction replaces with "carried over onto the
     Mitsume path at no lower quality"). -->

## Settled

- Runtime shape — the pinned mitsume-engine (mitsume-core, mitsume-ggml and its ggml) is embedded in the IME as built; no port to `fluentim-runtime` (CHARTER.md § Corrections 2026-12-16; INTENT.md C1, Scope: out)
- Pins — mitsume-engine `2eb502377e1b4fcb04fdd3fa20f801dca2b86772` (ggml submodule `4b326040…`), mitsume-v1-nano `439969321d08f1a198bb0ce77cb933d98b35bd3f` with SHA-256 for its four files; nothing other than this revision is built, loaded or fetched (`nix/mitsume.nix`; INTENT.md N9; evidence-codebase.md § Mitsume is pinned three ways in Nix and is built only into `.#eval`)
- Replacement seam — Mitsume enters behind `fluentim_rule::Judge`, selectable beside the old converter, and becomes default only after the evaluation shows it not worse (INTENT.md § Summary; program SYNTHESIS.md § Settled "Replacement seam"; `crates/fcitx5/src/worker.rs` boxes any `Judge`)
- Back-to-back measurement — previous default (sweet-engine + zenz, current thresholds) and the Mitsume default are measured back to back, same args, on the owner's quiet host after explicit owner confirmation; both reports are committed before the old converter path, `sweet-dictc` and `system.dict` are deleted; later comparisons only read committed reports (INTENT.md E1, C3; LESSONS 005)
- Verdict tolerance — zero at the printed two decimals against both the E1 previous-default report and `eval/baseline/x86_64-xsmall.txt` (INTENT.md E2, C8)
- Context-bearing items — the AJIMEE items with non-empty `context_text` (100 of 200; 89 typable), exact match for both converters, zero tolerance (INTENT.md E3; evidence-codebase.md § The eval reports no accuracy figure for context-bearing items)
- Required IME paths on Mitsume before it is default — edit-mode fixed spans and English spellings; D-Bus harness edit-mode and English + Space scenes pass with Mitsume default (INTENT.md E5, C4)
- Determinism scope — identical repeated results at the IME's thread setting, no two Mitsume engines converting at once; equality across thread counts not required (INTENT.md E6, C6, Scope: out)
- `english.dat` — built in Nix (not committed) from fluentim's SCOWL list with `mitsume-english` and one uniform count; two builds byte-identical; count chosen by English commits and evaluation numbers, reason in `docs/` (INTENT.md E7, C7)
- Threshold re-fit — one documented command, dev split only, grid plus a written selection rule, prints the chosen values, stdout reproduced byte for byte; test split only for the final report; its own step (INTENT.md E9, C5, N8)
- Absence checks — SC5 search space and patterns as INTENT.md E8; SC7 as E10 (INTENT.md E8, E10)
- Tables — `compounds.tsv`, `cost_adjustments.tsv`, `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`, `emoji.tsv`, `eval/everyday.tsv`, `eval/newwords.tsv` leave every fluentim read path; the two `eval/*.tsv` files themselves stay (DOCS-AUDIT #1, #2 queued, planned no) (INTENT.md § Scope: in/out; program SYNTHESIS.md § User rulings 2026-12-11)
- No learning — Mitsume history, user lexicon, extra dictionaries and any commit/record feedback stay unfed; nothing typed is persisted (CHARTER.md vetoes; INTENT.md N2; evidence-codebase.md § Mitsume has its own history and learning features)
- Third-party data — Mozc, SudachiDict and Mitsume data are used as pinned, never rebuilt or curated; only `english.dat` is built (CHARTER.md veto; INTENT.md N3)
- Left context shape — the IME already sends the last 200 chars of its own commits as `left_context`, the same shape the eval passes to Mitsume (evidence-stack.md § Mitsume's left context enters three places)
- Segment confidence — the Mitsume margin stays the top-1/top-2 alternative gap (`MitsumeConfidence::Gap`); marginals are M010 (docs/m006-mitsume.md § 切りはなしの確信度の曲線 結論; INTENT.md § Scope: out "A change of the cut-off judgment statistic")
- `hold` — stays 3; only the margin thresholds are re-fitted here (INTENT.md § Scope: in, re-fit names `threshold_nats` / `strong_nats` only; M010 replaces `hold`)
- Out of M008 — moving `paths`, renaming the C ABI and deleting the sweet-engine crate (M009); `sweet-fcitx5` keeps its sweet-engine dependency for `paths` only (INTENT.md § Scope: out; evidence-codebase.md § sweet-engine's types reach fluentim in exactly three crates)
- Docs — DOCS-AUDIT #9, #10, #11 (`GitHub` + Space in README.md:24 and docs/walkthrough.md) are fixed as docs in this milestone (INTENT.md C2)
- Process — task Verifies use `CHECK_PRIVACY_SCOPE=generated`; strict privacy tree check runs only in the project Verify; a new tracked `.tsv` needs a `scripts/privacy-tsv-allowlist.tsv` row; latency only on the quiet host after owner confirmation; OS-measured values only in measured sections (INTENT.md § Constraints; LESSONS 004, 005, 006)
- Integration — `direct` onto `main` of github.com/YuSabo90002/fluentim on bound branch `gsd-path/M008` (INTENT.md § Constraints)

## Decisions

### Conversion-context judgment (the RESEARCH question)

- **Decision**: Mitsume's own left-context conditioning carries the conversion-context judgment. The Mitsume path passes `Request.left_context` (last 200 chars) to Mitsume unchanged; no zenz scorer is kept for context. The evaluation command prints the E3 line for both converters from its own run (the research probe is not the evidence of record).
- **Runner-up**: Keep zenz-v3.1-xsmall to re-score Mitsume's candidates with the 40-char context prompt — lost because on the 89 typable E3 items there is no item zenz gets right and Mitsume wrong (0 zenz-only), Mitsume with context scores 77/89 vs 58/89, and Mitsume without any context (71/89) already beats zenz with context; a hybrid has nothing to recover and adds a second model and runtime.
- **Evidence**: evidence-stack.md § On the 89 judged E3 items Mitsume scores 77/89 (86.52 %) against the previous default's 58/89 (65.17 %); § Mitsume is a strict superset of the previous default on the E3 items; § Mitsume uses left context measurably, at least as much as zenz does; § Mitsume's left context enters three places
- **Confidence**: high — 89 items is small; the margin is +19 items

### zenz and fluentim-runtime leave the installed package in M008

- **Decision**: Option (a): after the E1 reports and every zenz-path measurement (E3 previous-default figures, E4 ablations, E4 slices, the previous-default dev reference report for E9) are committed, one deletion step removes from `.#fluentim` and the IME both zenz model dirs, `licenses/zenz.txt` and `zenz-small.txt`, `ZenzModel`, `model_paths`/`FLUENTIM_ZENZ`, `load_model`, `select_model`, the `zenz_model` settings key, the addon's "zenz model" message; updates `scripts/check-nix-output.sh`, `scripts/check-provenance.sh` (no `zenz`/`CC BY-SA 4.0` README requirement) and README. The same step deletes the eval's previous-default (zenz) path and the `fluentim-runtime` crate, which has no caller left. Until then `.#eval` keeps reading the zenz models and `system.dict` from `${fluentim}/share/fluentim`, so nothing in that chain is removed earlier.
- **Runner-up**: (b) keep zenz-xsmall in the IME only for the homophone gap — lost: a second model, its CC BY-SA notice, the own runtime and a model load solely for `strong_nats`, which E4 lets M008 drop with measured effect; (c) keep the models built for `.#eval` only — unnecessary once the zenz-path reports are committed, since post-deletion comparisons read committed reports (E1). Deferring `fluentim-runtime` deletion to M009 lost because M009 is behaviour-neutral renames and its tests would need zenz models no longer installed.
- **Evidence**: evidence-stack.md § What zenz occupies in the installed package, the IME configuration and the checks; § `fluentim-runtime` is used only by the zenz path; § The conversion-context scoring is only one of three zenz uses; evidence-codebase.md § Deleting the dictc step removes `system.dict` from `.#fluentim`, and the eval's zenz path reads it from there
- **Confidence**: medium — high for removing zenz; medium for deleting `fluentim-runtime` (callers found by text search only); the deletion task greps `fluentim_runtime` and `fluentim-runtime` across crates, nix, scripts and docs at plan time

### Hold conditions under E4

- **Decision**: Rule: a hold condition is carried onto the Mitsume path when it can be computed from the pinned public Mitsume API without a second model and, on the dev split, turning it on does not raise wrong-commit; otherwise it is dropped. Applied: `Homophones` and `strong_nats` — dropped (the gap needs zenz or a second, context-free Mitsume conversion per segment); `Disagreement` — dropped (defined against sweet-engine's draft, which SC5 deletes); `Reselected` — carried unchanged (input-level reading set, converter-independent); `UnknownWord` — carried if wave 1 finds a lexicon-coverage signal per segment in the pinned API (e.g. the segment's path has no lexicon edge) and the dev on/off rule passes, else dropped. Measured effect of each dropped condition = the previous default (zenz) on the test split, quality only, with that one condition off versus the E1 previous-default report (all on): wrong-commit, hold rate, keystrokes until flush deltas. A carried condition reports Mitsume on vs off. An eval argument disables one condition; its absence means all on, so recorded reports reproduce. `strong_nats` is recorded as dropped and is not swept.
- **Runner-up**: Carry the homophone condition with a Mitsume-native context-free gap — lost: one extra conversion per segment against SC1's p95, and M006 measured Mitsume at 1.81 % wrong-commit without it; carry every condition via zenz — lost as in the zenz decision.
- **Evidence**: evidence-stack.md § The conversion-context scoring is only one of three zenz uses in the IME's judgment; evidence-codebase.md § The Mitsume `Judge` adapter covers only part of the IME's request and response contract; § M006's measured comparison already favours Mitsume on every metric; `crates/rule/src/rule.rs` `hold_reasons`
- **Confidence**: low — high for homophone, disagreement and reselected; low for unknown-word (signal availability not checked) ⇒ wave 1

### Measured effect of lattice extras and dropped tables (E4, N6)

- **Decision**: Item slices from the E1 back-to-back runs, printed by the evaluation command under a new argument: for each live sweet-engine extra (numbers, English spellings, long vowels, release/greeting/casual phrases, katakana and katakana-name candidates) and width, and for each dropped table (five sweet-authored tables, `emoji.tsv`), the AJIMEE and Mozc items whose expected output exercises it (numbers: digits or kanji numerals; katakana; Latin letters; long-vowel marks; full-width alnum; table: expected surface contains a table entry), with exact-match counts for the previous default and Mitsume. Verdict per line: carried (Mitsume not lower on the slice) or dropped with the delta; a zero-item slice is printed as "not exercised (0 items)". `eval/everyday.tsv`/`eval/newwords.tsv` and dead-path extras (`special.rs` emoji/date/calculator, width conversion) are listed with effect 0 and the static reason (no reader / not on fluentim's path). The list is committed in `docs/` beside the E4 hold-condition lines.
- **Runner-up**: Ablating each extra and table inside sweet-engine (one full zenz run per item) — lost: needs toggles added to a crate M009 deletes, about 14 multi-hour runs, and it measures the old converter, not whether Mitsume carries the behaviour SC2 asks about.
- **Evidence**: evidence-codebase.md § Several sweet-engine lattice extras are active on the IME path; others are dead code there; § Where each sweet-authored table is read today; § Mitsume has its own history and learning features, numeric and width variants (UD GSD excludes digit/Latin lines); evidence-stack.md § Mitsume uses left context measurably (context-induced numeral changes on 3 items)
- **Confidence**: medium — slice definitions are by expected output; some slices will be small

### Integration shape of the embedded engine

- **Decision**: A new workspace crate `fluentim-mitsume` (`crates/mitsume`) depends on `mitsume-core` and `mitsume-ggml` at the pinned rev and implements `fluentim_rule::Judge`; the eval's `mitsume.rs` and `mitsume_judge.rs` mapping move into it so the IME and the evaluation judge with one adapter. `sweet-fcitx5` and `fluentim-eval` depend on it; `fluentim-rule` stays pure (rule logic, `Judge`, `Request`) and loses `engine.rs` (sweet `Converter` + zenz) at the deletion step. The eval keeps its call counter and `result hash` as a wrapper so the M006 hash definition is unchanged.
- **Runner-up**: Mitsume inside `fluentim-rule` — lost: every rule-logic test would then build ggml/C++, and the rule crate would carry both converters during the selectable phase.
- **Evidence**: evidence-codebase.md § sweet-engine's types reach fluentim in exactly three crates; § The Mitsume `Judge` adapter covers only part of the IME's request and response contract; § Map (Architecture: worker → `Judge::judge_spelled`); `crates/fcitx5/src/worker.rs` (`BoxedJudge = Box<dyn Judge + Send>`)
- **Confidence**: high

### Nix build of ggml for the addon

- **Decision**: Factor the eval's Mitsume build setup into `nix/mitsume.nix` and use it from both `nix/package.nix` and `nix/eval.nix`: the pinned ggml linked at `$NIX_BUILD_TOP/third_party/ggml`, `cmake` in `nativeBuildInputs`, and `NIX_CFLAGS_COMPILE = "-mavx -mavx2 -mfma -mf16c"` (neutralises the forced `GGML_NATIVE`, same code as M006 measured). mitsume-ggml's build script statically links `ggml`, `ggml-base`, `ggml-cpu` and its bridge (PIC, OpenMP off, CUDA/Vulkan/Metal features off) into the `sweet-fcitx5` staticlib; the addon links `stdc++`, `m`, `pthread`. `.#fluentim` installs the bundle's four files plus `english.dat` under `share/fluentim/mitsume-v1-nano/`; `.#eval` reads that same installed bundle so IME and evaluation use identical data. `scripts/check-ime-free.sh` is replaced in the same step by the E10 check (no `candle`/`onnxruntime`/`llama`/`tract` in `Cargo.lock` or the closure; ggml only from the pinned mitsume-ggml).
- **Runner-up**: `GGML_NATIVE` off with a baseline x86-64 build or ggml's dynamic CPU-variant backends — lost: different kernels than M006 measured (latency and possibly results), and dynamic backends add run-time library loading to the addon.
- **Evidence**: evidence-codebase.md § Mitsume is pinned three ways in Nix and is built only into `.#eval` (check-ime-free must be inverted); `nix/eval.nix:49-74`; mitsume-engine `crates/mitsume-ggml/build.rs:83-131`, `cpp/CMakeLists.txt:7,14-15` (decider's static read)
- **Confidence**: medium — linking the ggml static libs into `fluentim.so` inside the fcitx5 CMake build is unproven ⇒ wave 1

### English spellings on the Mitsume path (E5, E7)

- **Decision**: The IME's Mitsume judge converts with `Engine::open_keys(context, keys, chunks, k)` (keys and the composer's key→kana chunks) followed by the same three-tier LM fusion `GgmlRuntime::convert` runs, assembled from the pinned crates' public items (`GgmlRuntime.engine` is public, `mitsume_core::lm_plan::run_three_tier` is public); `english.dat` (E7) then adds Mitsume's own English edges. `JudgeTicket`/`Request` gain the typed keys and chunks; a request without keys (AJIMEE, Mozc) converts the reading as today. The ticket's `spellings` restore the typed case on a Mitsume English segment over the same span and are added to that segment's candidates; a spelling crossing a fixed boundary is unused, as on the old path.
- **Runner-up**: Force each spelling span as its own segment with the typed spelling as top candidate — lost: removes Mitsume's English-vs-Japanese choice (e.g. `made`), makes the E7 count irrelevant, and contradicts E7's selection by English commits. Plain `GgmlRuntime::convert` — lost: it never adds English edges (`open_reading` passes no keys), so `english.dat` would have no effect.
- **Evidence**: evidence-codebase.md § `mitsume-english` needs input in "word TAB count" format; § The Mitsume `Judge` adapter covers only part of the IME's request (spellings ignored today); mitsume-engine `crates/mitsume-core/src/english.rs:1-10` (English edges need keys and `romaji::Chunk`s), `engine.rs:1268-1285,1431-1440`, `mitsume-ggml/src/lib.rs:833-838,913-916,1029-1078`, `mitsume-core/src/lm_plan.rs:1077` (decider's static read, not in the evidence files)
- **Confidence**: low — whether the three-tier fusion can be driven from public items at the pinned rev without copying private glue, and whether `open_keys` without Latin keys reproduces `convert` byte for byte, are unverified ⇒ wave 1; if it cannot, stop for an owner ruling (Still unknown)

### Fixed spans on the Mitsume path (E5)

- **Decision**: The adapter honours `Request.fixed` by splitting the reading at every fixed end: a decided span (`surface: Some`) is emitted as given; each unfixed stretch is converted separately with left context = request context + the surfaces before it; boundary-only spans (`surface: None`) become hard segment boundaries. Segment views are mapped back to byte offsets of the whole reading.
- **Runner-up**: Mitsume's in-lattice constraints (`fix_user_span`, `resize`, `choose`) — lost: `fix_user_span` works only through registered user words (user lexicon is vetoed, N2) and `resize`/`choose` edit existing segments rather than impose arbitrary fixed surfaces.
- **Evidence**: evidence-codebase.md § The Mitsume `Judge` adapter covers only part of the IME's request and response contract (Mitsume exposes `Conversion::split` and segment editing); `crates/rule/src/engine.rs` `FixedSpan`, `logic::fixed_layout`; mitsume-engine `crates/mitsume-core/src/engine.rs:2226-2253` (decider's static read)
- **Confidence**: medium — behaviour differs from the old in-lattice constraint at stretch edges; N5 requires any changed harness/test case recorded in `docs/`

### Converter selection and the model switch (E6)

- **Decision**: A settings key `converter = sweet|mitsume` (default `sweet` until the flip, then `mitsume`) switches through the existing `JudgeWorker::replace`: the Mitsume loader only opens the runtime (no warm-up conversion), the worker thread swaps judges between jobs and drops the old one, so at most one judge converts at any time. Mitsume runs at the IME's thread setting `available_parallelism().clamp(1, 8)` (the own runtime's rule; 8 on the owner's host, the eval's `--threads 8`). The adapter calls only `convert`/`open_keys` — never `convert_live`, `record_input`, `commit`, `set_user_lexicon`, `add_extra_dict`. Tests: (1) the same input converted on a fresh engine and after unrelated conversions gives identical results at the IME thread count; (2) a mock-judge worker test proves no overlap of `judge` calls across a replace; (3) the settings parser ignores (with one log line) the removed `zenz_model` and, after deletion, `converter` keys in existing config files. When the converter is `mitsume` and `threshold_nats` is not set by the user, the Mitsume default threshold applies.
- **Runner-up**: Load-time exclusion (stop the old engine before loading the new) — lost: blocks judgments for the load time, and M006 observed non-repeatability for concurrent conversion, not for loading; 1 thread in the IME — lost: p95 at 1 thread is unmeasured while SC1 is measured at 8.
- **Evidence**: evidence-codebase.md § Two Mitsume runtimes converting at the same time in one process do not repeat; the IME's model switch runs two engines at once; § The IME and the eval have different default thresholds; `crates/fcitx5/src/worker.rs:100-160` (`replace`); `crates/runtime/src/lib.rs:164-172` (`Options::default` threads)
- **Confidence**: medium — repeat identity at 8 threads is unmeasured ⇒ wave 1

### Evaluation thread count for Mitsume quality

- **Decision**: Wave 1 compares the Mitsume `result hash` at 1 thread and at the IME thread count on the `reduced` subset. If equal, the quality pass stays at 1 thread. If not, the new Mitsume reports run their quality pass at the IME thread count through a new recorded argument (absent ⇒ 1 thread, so M006 reports still `--compare`), so the reported accuracy is what the IME computes.
- **Runner-up**: Always switch the quality pass to 8 threads — lost: breaks M006 `--compare` reproducibility (INTENT "Do not break") for no gain if results are equal.
- **Evidence**: evidence-codebase.md § Two Mitsume runtimes converting at the same time …; `eval/baseline/mitsume-v1-nano-x86_64.txt` (`quality threads: 1`, latency `threads: 8`); docs/m006-mitsume.md § M008 に要る証拠 (決定性 row)
- **Confidence**: medium

### Evaluation report changes and the SC1/SC2 comparison

- **Decision**: Every new behaviour enters behind a recorded argument whose absence reproduces earlier reports (the `--hold`/`--typing-split` convention): the IME-grade Mitsume adapter (keys path, `english.dat`, fixed/unknown handling), the E3 and E4 slice lines, and condition ablation. A new file-only mode, `--default-check <previous default report> --baseline <recorded baseline> --report <Mitsume report>` (pattern of M007's `--composer-check`), prints wrong-commit, AJIMEE exact match and judgment p95 against both files with zero tolerance (E2), the E3 context line against the previous default, and reports hold rate, keystrokes until flush, Mozc regression accuracy and peak RSS for both; it runs no model, so it reproduces after the deletion. It must accept the sweet-zenz `x86_64-xsmall.txt` (no `runtime:` line, different `model:`) and require equal subset, seed and split. `--versus` stays as is for the full E1 pair. When the eval's default engine flips, an `args:` line without `--engine` keeps meaning zenz (and new reports always print `--engine`).
- **Runner-up**: Reuse `--against` unchanged — lost: it refuses reports whose `model:` differs and its verdict gates hold rate and keystrokes, which SC1 only reports; extending `--versus` — lost: it requires `runtime: own` on one side and cannot read the sweet-zenz baseline.
- **Evidence**: docs/evaluation.md § `--against`, § `--versus`, § 基準との比べ方 (`--compare` compares header-to-latency; absent args mean old defaults); evidence-codebase.md § The eval reports no accuracy figure for context-bearing items; LESSONS 004, 005
- **Confidence**: high

### Threshold re-fit (E9)

- **Decision**: One command (a `--sweep` mode modelled on `--curves`) on the dev split replays the Mitsume default configuration once and evaluates the fixed `GAP_GRID` of `threshold_nats`; rule (M006's, written in its output): choose the largest threshold whose dev hold rate is ≤ the previous default's dev hold rate read from a committed previous-default dev report (fresh, quality only, produced with the E1 binary before deletion), so the sweep reproduces after the zenz path is gone. It prints every grid line and `chosen: threshold-nats <x> (…)`; that stdout is committed verbatim (no hand-copied summary) and the IME and eval Mitsume defaults are set to the printed value. `strong_nats` is not swept (dropped, E4). Runs after the IME-grade adapter and the chosen `english.dat` count exist, before E1.
- **Runner-up**: M005's manual dev grid plus test-split descent — lost: not one command and selected on test (N8 forbids); minimise dev wrong-commit outright — lost: picks extreme thresholds (dev curve minimum 1.09 % at 8.0 with 96.81 % hold).
- **Evidence**: evidence-codebase.md § M005's threshold "sweep method" is a sequence of manual runs, not one command, and the final pick was made on the test split; `eval/baseline/mitsume-v1-nano-dev-sweep.txt` (rule and `chosen: threshold-nats 2.0`); `eval/baseline/own-x86_64-xsmall-dev-m006.txt` (hold rate 69.39 %)
- **Confidence**: high

### english.dat build and count (E7)

- **Decision**: A Nix derivation builds `mitsume-english` from the pinned `engineSrc` (`crates/mitsume-tools`, offline, the source's own lock), writes the input as every non-`#` line of `crates/input/src/english_words.txt` as `word<TAB>C`, and runs `mitsume-english --dictionary <pinned lexicon.dict> --words <input> --out english.dat`; `.#fluentim` installs the result in the bundle dir. The documented rebuild command builds it again and `cmp`s it with the installed file; `nix build --rebuild` proves two builds identical. Candidate counts C ∈ {5, 50, 500, 5000} (5 is `MIN_COUNT`, below it every word is dropped). Selection rule, recorded in `docs/`: among values that pass every pinned English commit case (D-Bus English + Space scenes, `kyouhatest` → `今日はtest`, and kana-colliding words such as `made` in Japanese context), take the one with the lowest dev wrong-commit and no AJIMEE or Mozc loss against the same configuration without `english.dat`; ties go to the smallest C. If none passes every case, stop for an owner ruling.
- **Runner-up**: Committing a prebuilt `english.dat` — vetoed by E7; per-word counts from another corpus — vetoed by E7 (uniform count) and would add an unpinned data source.
- **Evidence**: evidence-codebase.md § `mitsume-english` needs input in "word TAB count" format plus the Mitsume dictionary, but fluentim's SCOWL list is bare words; INTENT.md C7
- **Confidence**: medium — output determinism of `mitsume-english` and the count's effect are unmeasured ⇒ wave 1 for determinism

### Licence notices timing

- **Decision**: The task that first installs Mitsume in `.#fluentim` also installs its notices and updates `check-nix-output.sh` and `check-provenance.sh` for them: mitsume-engine and weights Apache-2.0 (`LICENSE`), `single_kanji.LICENSE` (Mozc BSD-3-Clause), `signs.LICENSE` (Unicode License v3), ggml MIT (`third_party/ggml/LICENSE`), all from `engineSrc`; the Mozc and SudachiDict notices are rewritten to describe Mitsume's lexicon (not "Sweet IME selects nouns…") when `system.dict` goes. The SCOWL notice stays (it covers `english.dat`).
- **Runner-up**: Install notices last, after deletions — lost: every intermediate commit of `.#fluentim` would ship Apache/MIT/BSD/Unicode code without its notice (charter constraint: third-party data keep attribution).
- **Evidence**: evidence-codebase.md § Installed licence notices and the provenance check cover none of Mitsume's components; INTENT.md § Constraints
- **Confidence**: high

### Mitsume input length bound

- **Decision**: The adapter returns `Response.length_bound = true` (rule: `HoldReason::LengthBound`) when a reading exceeds what Mitsume's pruner sequence admits (`256 − 3` tokens with the context tail shrinking first), instead of an error that drops the judgment.
- **Runner-up**: Error out (today's eval behaviour for unexpected requests) — lost: the IME worker would lose the judgment and the preedit would stall.
- **Evidence**: evidence-stack.md § Mitsume's left context enters three places (`min(MAX_CONTEXT=120, 256 − n − 3)`); `crates/rule/src/rule.rs` (`LengthBound`)
- **Confidence**: medium — exact bound per reading to be pinned by a test

### Milestone order

- **Decision**: (1) spikes; (2) embed and make selectable — `fluentim-mitsume` crate, IME `converter` key, Nix ggml build, bundle install, notices, E10 check replacing `check-ime-free.sh`, `english.dat` derivation; (3) IME-grade adapter in the eval and IME (fixed spans, keys/English, unknown-word decision, length bound) plus the new eval arguments, the E3/E4 slice lines, condition ablation and `--default-check`; (4) `english.dat` count selection, then the E9 dev re-fit (own step, after the converter configuration is final); (5) owner-confirmed quiet-host E1 back-to-back runs of the previous default and the final Mitsume configuration, the E4 ablation runs and the previous-default dev reference report, all committed, plus the `docs/` carried/dropped list; (6) default flip in IME and eval with the D-Bus harness and N5 records; (7) deletions: sweet converter/dictionary imports, `sweet-dictc`, the Nix dictc step, `system.dict`, zenz (models, notices, settings, `select_model`), the eval's previous-default path, `fluentim-runtime`, table read paths, check updates, README/walkthrough #9–#11. This deviates from "flip → re-fit → … → notices/english.dat last" because E1 must measure the configuration that becomes default (LESSONS 005: re-fit together with the change, latency after the last change) and notices must ship with the first installed Mitsume.
- **Runner-up**: Flip, then re-fit and build `english.dat` — lost: the re-fitted, English-enabled default would never be measured back to back with the previous default, and its comparison would rest on different-day latency, the M006 weakness E1 exists to remove.
- **Evidence**: INTENT.md E1, E9; LESSONS 005 (latency after the optimisation step; re-fit planned with the numeric change); evidence-codebase.md § M006's measured comparison already favours Mitsume on every metric, with caveats (different days, thread counts)
- **Confidence**: high

## For the planner

- **Wave-1 blockers**: (a) Link proof: `.#fluentim` builds `sweet-fcitx5` with `mitsume-ggml` statically linked, `fluentim.so` loads in fcitx5 (D-Bus harness smoke) and `nm` shows ggml from the pinned build only. (b) English path: drive `open_keys` + the three-tier LM fusion from the pinned crates' public items; prove `open_keys` with no Latin keys gives the same candidates and score bits as `GgmlRuntime::convert` on the `reduced` subset, and that `kyouhatest` yields `今日はtest` with an `english.dat`; if the fusion is not reachable without copying private glue or patching, stop and ask the owner (Still unknown). (c) Determinism: repeat identity at the IME thread count (fresh engine vs after other conversions) and the 1-vs-IME-thread hash comparison on `reduced`. (d) Unknown-word signal: whether a Mitsume segment's lexicon coverage is readable from the pinned API. (e) `mitsume-english` output determinism across two builds.
- **Walking skeleton**: `converter = mitsume` in the installed `.#fluentim` addon: typing `kyouha` in the D-Bus harness converts through `fluentim-mitsume` (log line names the bundle path and thread count), with the Mitsume notices installed and the E10 check passing, while the default stays `sweet`.
- **Pitfalls → tasks**:
  - Default flip breaks tests pinning the old default (LESSONS 005, T005) → flip task greps `crates/*/tests`, `scripts/tests`, the D-Bus harness and `crates/eval/tests/report_determinism.rs`-style pins for `zenz`, `sweet`, `2.7`, `1.39`, `--engine` defaults and puts those files in its files.
  - Deleting files leaves allowlist rows and test inputs (LESSONS 005, T006) → deletion task greps `scripts/privacy-tsv-allowlist.tsv`, `scripts/privacy-allowlist.tsv`, `scripts/check-*.sh`, `nix/`, `flake.nix`, docs and tests for every deleted path (`system.dict`, `zenz-v3.1-*`, `zenz.txt`, `zenz-small.txt`, `sweet-dictc`, the five tables, `emoji.tsv`, `FLUENTIM_ZENZ`, `FLUENTIM_DICT`, `FLUENTIM_TEST_ASSETS`) and owns those files.
  - Dropping a word or data source changes pinned inputs (LESSONS 007) → the adapter/English task and the deletion task list, at plan time, every D-Bus harness scene and test whose expected commit comes from `english.tsv`/`tech_terms.tsv`/`vrchat.tsv`/`net_slang.tsv`/sweet extras (e.g. `GitHub`, VRChat terms, number and long-vowel cases) and record each changed case in `docs/` (N5).
  - Latency on a busy host (LESSONS 005) → the E1 task starts only after an explicit owner quiet-host confirmation; all other tasks run quality only (`--latency-passes 0`).
  - OS-measured values in byte-compared sections (LESSONS 004) → RSS and timing for the new modes stay in `== latency ==`; `--default-check` reads them from there.
  - Strict privacy check on uncommitted patches (LESSONS 006, 001) → task Verifies use `CHECK_PRIVACY_SCOPE=generated`; the deletion task touching `scripts/check-privacy.sh` engine paths adds a strict check against a tree tracking `.project/` only in the project Verify.
  - New tracked `.tsv` → allowlist row in the same task.
  - `--compare` of M005/M006 baselines must stay identical until the deletion step → every eval task's Verify includes `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` (and `own-x86_64-xsmall-reduced.txt` while zenz exists); the deletion step documents which baselines become read-only records.
  - Zenz-path data lost before measured → nothing under `share/fluentim/{system.dict,zenz-*}` or the eval's zenz path is removed before the E1/E4/dev-reference reports are committed (ordering constraint).
  - Existing user config files with `zenz_model` or `converter` → settings task ignores removed keys with one log line, tested.
  - Concurrent Mitsume engines → no warm-up conversion in the loader; test the replace path with a mock judge; the eval keeps running engines sequentially.
  - Learning veto (N2) → adapter test asserts identical results for the same input before and after many conversions, and code review checks no `record_input`/`commit`/`convert_live`/user-lexicon call.
  - Mitsume segmentation shifts rival sets → re-fit task runs after the final adapter and `english.dat`; E1 runs after the re-fit.
  - Context-induced numeral/width style changes (3 AJIMEE items) → the slice task's numbers/width lines show them; N5 docs record it.
  - Absence checks (E8, E10) → final deletion task's Verify runs the exact E8 grep and the E10 lock/closure check.
  - SudachiDict/Mozc notices describing sweet's dictionary → rewritten in the deletion task when `system.dict` goes.

## User rulings

- How does Mitsume run in the IME? → "そのまま組み込む — 固定版の mitsume-engine（ggml を含む）を IME に入れます。…" (CHARTER.md Corrections 2026-12-16; INTENT.md C1)
- Measure before deleting? → "消す前に測って報告を残す (推奨)" (INTENT.md C3)
- Fixed spans, English, hold conditions → "固定区間と英語は必須、保留条件は測って決める (推奨)" (INTENT.md C4)
- Re-fit method → "開発分割で1コマンドの格子探索 (推奨)" (INTENT.md C5)
- Determinism → "IME の設定で繰り返し同じ・同時実行しない (推奨)" (INTENT.md C6)
- `english.dat` counts → "全語に同じ頻度を付け、値は評価で選ぶ (推奨)" (INTENT.md C7)
- DOCS-AUDIT #9–#11 → "fix-doc（M008 で文書を直す）(推奨)" (INTENT.md C2)
- No new NEEDS-USER item at this synthesis.

## Still unknown

- Whether the pinned mitsume-ggml lets fluentim run `open_keys` with the three-tier LM fusion from public items — wave-1 spike; if not, NEEDS-USER at that point with options: (1, recommended) English via fluentim's `spellings` forced as their own segments on the plain `convert` path, `english.dat` built and installed but recorded as unused by the IME, with the E7 count selection waived by owner ruling — keeps the pinned engine unmodified; (2) `open_keys` on the pruner-only path for readings with Latin keys — Mitsume's English choice without LM fusion, measured; (3) a charter-level ruling to pin a different mitsume-engine revision that exposes the keys path with LM — needs N9 amended.
- Repeat identity of Mitsume at 8 threads and equality with 1 thread — wave-1 spike.
- Unknown-word signal on the Mitsume path — wave-1 spike; carried or dropped by the E4 rule.
- Linking ggml into `fluentim.so` inside the fcitx5 CMake build — wave-1 spike.
- `mitsume-english` output determinism — wave-1 spike.
- Size of some E4 slices (numbers, English, tables) in AJIMEE/Mozc may be near zero — accept risk; printed as counts, "not exercised" when 0.
- `fluentim-runtime` callers beyond the text search — deletion task greps at plan time.
- M010 lists "ablation of the homophone gap"; with the homophone condition dropped here, M010 must re-slice that item — carried forward to M010 planning.
- Mitsume's context occasionally hurts (3 AJIMEE items: numerals, 1953, 2108) — accept risk; visible in E3/E4 lines.
