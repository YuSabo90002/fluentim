# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect. Read by define
     (brownfield mode), researchers (fifth standard dimension), the planner
     (conventions are binding), and reviewers. -->

Repo root: /home/yuta/Documents/fluentim
Scanned: 2026-12-16 (HEAD 10d82a9cda5ae7de221c53fe7f2387d917b6439d, "integrate: M007 — merge gsd-path/M007 into main", read in a clean verify sidecar)
Checks run: No build, test, or eval commands were run. The brief prefers static evidence, and the full evaluation takes hours. The read-only commands were: `git rev-parse HEAD` (10d82a9…), `git ls-files`, `git log`, `git grep`, a `#[test]` count per crate (`grep -rh '#\[test\]' crates/<c> | wc -l`: dictc 2, engine 36, eval 105, fcitx5 62, input 163, log 17, rule 51, runtime 22), and reads of the already-built pinned Nix store paths: the mitsume-engine source `/nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023`, the bundle `/nix/store/zyl35nlsx8baic1gg8vqzgzcdk5lrqdn-mitsume-v1-nano-4399693` (its `config.json` scalars), and the eval data `/nix/store/4r73d87768fbqvyay3a9fc0gw069f7ga-fluentim-eval-data/ajimee/evaluation_items.json`. In that AJIMEE file, `python3` counted 200 items, of which 100 have a non-empty `context_text`.

## Map

- **Stack**: Rust 2024 edition, Cargo workspace with resolver 3 and 8 crates (`Cargo.toml:3`). The crates are `sweet-engine` (crates/engine), `sweet-dictc` (crates/dictc), `sweet-fcitx5` (crates/fcitx5, staticlib + rlib), `fluentim-rule`, `fluentim-input`, `fluentim-log`, `fluentim-eval`, and `fluentim-runtime`. The fcitx5 addon is C++ built with CMake (`crates/fcitx5/CMakeLists.txt`, `cpp/engine.cpp`, `cpp/sweet_ime.h`). The flake pins nixpkgs `0dc498bf…` and targets x86_64-linux only (`flake.nix:4,11`). Mitsume is a git dependency of `fluentim-eval` only: `mitsume-core` and `mitsume-ggml` at rev `2eb50237…` (`crates/eval/Cargo.toml`). Inside `nix develop`, `.cargo/config.toml` points that dependency at the Nix-store vendor dir (`target/nix-mitsume/vendor`). There is no CI workflow (`.github/` holds only issue and PR templates).
- **Entry points**: (1) The fcitx5 addon `lib/fcitx5/fluentim.so`, built from `crates/fcitx5`. `load_engine()` probes `system.dict` with `sweet_engine::Dictionary::open` (`crates/fcitx5/src/lib.rs:161-178`), then loads `fluentim_rule::Engine` (sweet-engine `Converter` + own-runtime zenz scorer). (2) `fluentim-eval` (`crates/eval/src/main.rs`; flake app `.#eval`). Its `--engine zenz|mitsume` flag chooses the converter. (3) `fluentim-mitsume-probe` (`crates/eval/src/bin/fluentim-mitsume-probe.rs`). (4) `sweet-dictc`, which runs only inside the Nix `postBuild` to compile `system.dict` (`nix/package.nix:130-138`).
- **Architecture**: `fluentim-input` (state machine) builds a `JudgeTicket` with `left_context` (the last 200 chars of its own commit log, not the document's surrounding text), the reading, `fixed` spans (from edit mode), `cut`, and English `spellings`. A worker thread sends the ticket to `Judge::judge_spelled` (`crates/fcitx5/src/worker.rs:205`). `fluentim_rule::Engine` (`crates/rule/src/engine.rs`) implements `Judge`. It calls `Converter::convert`/`segment_candidates` (sweet-engine lattice, n-best 10, 5 segment candidates) and scores the candidates twice per reading with the own runtime (`Family::Context` prompt `[EE02+last 40 chars] EE00 katakana EE01`, `crates/runtime/src/lib.rs:506-534`). It also computes homophone gaps (`Family::Homophone`, no context) and an optional unconstrained `detect` scoring. `fluentim_rule::hold_reasons`/`flush_count` (`crates/rule/src/rule.rs:78-148`) then apply `threshold_nats`, `strong_nats`, reselected, disagreement, unknown-word, and `hold`. The eval drives the same `Judge` seam through typing replay (UD GSD), AJIMEE, and Mozc.
- **Conventions**: Rust doc comments state contracts precisely, with numbered sources (INTENT/SYNTHESIS sections). Errors use `anyhow` with `with_context`, and user-facing messages are often Japanese. Tests are integration tests under `crates/*/tests/`. Tests that need models or data read env vars and panic when the var is unset: `FLUENTIM_TEST_ASSETS` (14 refs), `FLUENTIM_TEST_MITSUME` (6), `FLUENTIM_TEST_PKG` (2). Determinism is pinned with FNV-1a result hashes and `f32::to_bits` comparisons. Reports are byte-compared with `--compare`. Baselines are stdout saved verbatim to `eval/baseline/*.txt`, and sweep summaries are hand-copied `*-sweep.txt` files. Commit subjects follow the pipeline form (`T00N: <Japanese description>`, `build: …`, `ship: M00N — slug`, `integrate: …`). Docs are Japanese.
- **Maturity**: The IME runs end to end on the sweet-engine converter + own zenz runtime (M005 default; thresholds `2.7 / 1.39`, `hold 3`, `crates/fcitx5/src/config.rs:158-170`). Mitsume runs only in the evaluation and is measured (M006). There are about 458 `#[test]` functions, with most of the logic in input (163) and eval (105). Of the IME's request shape, the Mitsume `Judge` adapter covers only what the typing replay sends (see the findings below).
- **Recent activity**: The last 40 commits cover M006 (Mitsume pinned into eval, `--hold`, the confidence curves, the `--versus` comparison) and M007 (the own composer in `fluentim-input::kana` and SCOWL-only English classification, with sweet_engine removed from input and eval). Since 2026-12-01 the most-touched files are `crates/eval/src/lib.rs` (14), `docs/evaluation.md` (13), `crates/eval/src/cli.rs` (13), and `Cargo.lock` (10).

## Finding: Mitsume is pinned three ways in Nix and is built only into `.#eval`

- **Claim**: `nix/mitsume.nix` pins mitsume-engine `2eb502377e1b4fcb04fdd3fa20f801dca2b86772` (hash `sha256-J583…`, with submodules; ggml is the submodule `4b326040…`) and mitsume-v1-nano rev `439969321d08f1a198bb0ce77cb933d98b35bd3f`, with per-file SHA-256 for exactly four files (`config.json`, `vocab.json`, `lexicon.dict`, `model.safetensors`). `.#mitsume-v1-nano` symlinks those four files into a bundle. `.#eval` builds `mitsume-ggml` with CMake, pins `NIX_CFLAGS_COMPILE=-mavx -mavx2 -mfma -mf16c`, and bakes `FLUENTIM_EVAL_MITSUME_DIR/ENGINE/MODEL` into the binary. `.#fluentim` imports `mitsume.nix` only for `cargoOutputHashes`, because the shared `Cargo.lock` lists the git dependency. `english.dat` is not fetched ("no recorded source").
- **Source**: `nix/mitsume.nix:1-80`, `nix/eval.nix:226-244`, `nix/package.nix:21-25,103-106`, `flake.nix:13-33,57-69`, `crates/eval/src/mitsume.rs:20-39`
- **Confidence**: high
- **Why it matters here**: To move Mitsume into the IME, `.#fluentim` must build mitsume-ggml's CMake (or a port), add the ggml CFLAGS pinning, install the bundle, and change `scripts/check-ime-free.sh`. That script currently fails on any `mitsume|ggml` match in the closure, in `cargo tree -p sweet-fcitx5`, or in `nm` of `fluentim.so`. It is written as an absence check and must be inverted or retired under the owner ruling.

## Finding: Mitsume's left context goes into its LM's forward prefix, up to 120 characters

- **Claim**: `GgmlRuntime::convert(context, reading, k)` passes `context` to `Engine::open`, where it seeds the bracket stack and the style fallback, and to `run_three_tier`, where `encode_forward_prefix` encodes `[<bos>] + tail(context, max_context) + [<sep>]` for the char LM. The pinned bundle sets `lm.shared.max_context = 120`, `shared_bidir = false`, `arch = apex_v7_decoupled_fwd`. fluentim's eval already passes `Request.left_context` through (`MitsumeJudge::judge` → `convert(req.left_context, req.reading)`). The zenz prompt, by contrast, keeps only the last 40 characters.
- **Source**: mitsume-engine `crates/mitsume-ggml/src/lib.rs:1029-1067`, `crates/mitsume-core/src/lm_plan.rs:99-116`, `crates/mitsume-core/src/engine.rs:1268-1282,1551-1581`; bundle `config.json` (`lm.shared.max_context: 120`); `crates/eval/src/mitsume_judge.rs:236-241`; `crates/runtime/src/lib.rs:506-534`
- **Confidence**: high for the mechanism; there is no evidence yet on quality equivalence
- **Why it matters here**: This bears on the RESEARCH question. Mitsume does have left-context conditioning; it is not a context-free converter. No measurement yet compares it with zenz on the context-bearing items specifically.

## Finding: The eval reports no accuracy figure for context-bearing items, though half of AJIMEE has context

- **Claim**: Of the pinned AJIMEE items, 100 of 200 have a non-empty `context_text`. `judge_ajimee` passes the last 200 chars of it as `left_context`. The report prints only the overall `ajimee exact match` and `MinCER`, with no context or no-context split. Mozc rows always use an empty context. UD GSD replay uses the per-line commit log as context.
- **Source**: `crates/eval/src/conversion.rs:34-75,154-202`, `crates/eval/src/corpus/ajimee.rs:14,24,44`, `eval/baseline/mitsume-v1-nano-x86_64.txt:66-70`; python count over `/nix/store/4r73d87768fbqvyay3a9fc0gw069f7ga-fluentim-eval-data/ajimee/evaluation_items.json`
- **Confidence**: high
- **Why it matters here**: M008 SC2 requires "the conversion-context judgment's accuracy on the context-bearing evaluation items". No such metric or item set exists yet, so define and plan must name it (for example, AJIMEE items with `context_text`).

## Finding: The Mitsume `Judge` adapter covers only part of the IME's request and response contract

- **Claim**: `MitsumeJudge` rejects any request with non-empty `fixed` or with `cut` other than `None`/`Some(len)`. It ignores English `spellings`. It returns `agree: true`, `homophone_gap: +inf`, `unknown: false`, and `unconstrained_differs: None`. As a result, only `threshold_nats` (on the top-1/top-2 segment gap) and `hold` can hold a Mitsume segment. The IME's edit mode does send `fixed` spans (`crates/input/src/lib.rs:1011`), and the worker always calls `judge_spelled` with the ticket's spellings (`crates/fcitx5/src/worker.rs:205`). Mitsume's report shows `homophone gap: count 0 … non-finite: 120570 (+inf …)`.
- **Source**: `crates/eval/src/mitsume_judge.rs:1-15,66-80,208-221`, `eval/baseline/mitsume-v1-nano-x86_64.txt:88-91`, `crates/eval/src/cli.rs:37` (`ZENZ_ONLY` includes `--strong-nats`)
- **Confidence**: high
- **Why it matters here**: An IME-grade adapter needs decided/fixed spans (Mitsume exposes `Conversion::split` and segment editing), English spellings or Mitsume's own `english.dat` path, and a decision on the homophone, disagreement, and unknown conditions. `strong_nats` has no effect on the current Mitsume path, which affects SC6's "re-fit `threshold_nats`, `strong_nats`". M006's numbers were measured without those IME paths.

## Finding: M005's threshold "sweep method" is a sequence of manual runs, not one command, and the final pick was made on the test split

- **Claim**: M005's re-fit followed a pre-declared rule. A dev-split grid (threshold 2.6–4.0, then strong 0.99–1.79, then ±0.1) chose `2.5 / 1.39`, which then failed on test (wrong-commit 7.13 % vs 6.88 %). By owner ruling, a test-split descent from 3.0 in 0.05 steps followed, stopping at the first passing point, `2.7`. The summaries are hand-copied files (`own-x86_64-xsmall-dev-sweep.txt`, `own-x86_64-xsmall-test-sweep.txt`, the latter ending `chosen: threshold_nats 2.7 strong_nats 1.39 (selected on the test split)`). Each point was a separate `fluentim-eval --threshold-nats x --strong-nats y` run. M006 then used a different method for Mitsume: a one-run `--curves` grid (`GAP_GRID` fixed in `crates/eval/src/cutoff.rs`) on dev, choosing the largest gap whose dev hold rate ≤ zenz dev hold rate (`2.0`, from `mitsume-v1-nano-dev-sweep.txt`).
- **Source**: `docs/evaluation.md:322-326,384-416,447,463-489`, `eval/baseline/own-x86_64-xsmall-dev-sweep.txt`, `eval/baseline/own-x86_64-xsmall-test-sweep.txt`, `docs/m006-mitsume.md` §「Mitsume の打鍵の再生の動作点」
- **Confidence**: high
- **Why it matters here**: SC6 asks for "the same committed threshold-sweep method M005 used" plus "the documented sweep command reproduces the chosen values exactly". M005 has no single sweep command, and its last step was selected on test. The M006 `--curves` method is the only one-command, reproducible sweep that exists. Define has to say which method is meant.

## Finding: The IME and the eval have different default thresholds from `RuleConfig::default()`

- **Claim**: `fluentim_rule::RuleConfig::default()` is `3.0 / 1.39 / hold 3`. The IME default (`sweet_fcitx5::Settings::default()`) is `2.7 / 1.39`, and `fluentim-eval` reads its defaults from `sweet_fcitx5::Settings` (`ime_thresholds()`, `ime_hold()`). Reports made before T004 are interpreted at `RECORDED_THRESHOLD_NATS = 3.0`.
- **Source**: `crates/rule/src/rule.rs:53-57`, `crates/fcitx5/src/config.rs:158-170`, `crates/eval/src/cli.rs:97-117`
- **Confidence**: high
- **Why it matters here**: A Mitsume default needs its own default threshold (currently `2.0` on gap, eval-only through `--threshold-nats`), and the setting lives in the fcitx5 crate. The eval depends on `sweet-fcitx5` for this.

## Finding: sweet-engine's types reach fluentim in exactly three crates

- **Claim**: Outside crates/engine, `sweet_engine` is imported only by `crates/rule/src/engine.rs:35` (`Conversion, Converter, Dictionary`), `crates/fcitx5/src/lib.rs:52` (`Dictionary, paths`; `Dictionary::open` is the startup probe for `system.dict`), and `crates/dictc/src/{main.rs:10-11,sudachi.rs:16}` (`dict::{NET_SLANG, SourceEntry, TECH_TERMS, VRCHAT_TERMS, build}`, `romaji`). `fluentim-input` and `fluentim-eval` have no sweet_engine import (M007). The rule crate uses `Converter::new/configure(false,false)/set_english_words(false,false)/convert/segment_candidates/dictionary().lookup` (the last for the `unknown` hold condition).
- **Source**: `git grep -n sweet_engine -- crates ':!crates/engine'`; `crates/rule/src/engine.rs:1-15,236-260,347-371,509-516`
- **Confidence**: high
- **Why it matters here**: These are the exact M008 SC5 removal points. `paths` stays in sweet-engine until M009, so `sweet-fcitx5` keeps its dependency on the sweet-engine crate even after the Dictionary probe goes.

## Finding: Several sweet-engine lattice extras are active on the IME path; others are dead code there

- **Claim**: `Converter::extras` runs, in order, learned extras (no-op, learning off), user extras (no-op, empty user dict), `number_extras`, `spelling_extras`, `long_vowel_extras`, `release_phrase_extra`, `greeting_extra`, and `casual_phrase_extra` (`extras.rs:270-280`). In `spelling_extras`, only the English word-list part checks `english_words_enabled()`. The marked spellings, the kana-spelled readings, and the romaji readings run regardless, and they read `english.tsv`, `tech_terms.tsv`, and `vrchat.tsv` through `crate::english` and `word_keys`. `segment_candidates` also adds `english::katakana_name` (from `english.tsv`), number, spelling, and long-vowel extras, plus `romaji::to_katakana(reading)` (the katakana candidate) and the plain hiragana. `width.rs` is used only by `english.rs`. `special.rs` (`emoji_candidates`, `date_candidates`, `calculator_candidates`) is not called on fluentim's path; only `is_ephemeral_candidate` runs, inside `learn`, which is disabled.
- **Source**: `crates/engine/src/converter/extras.rs:1-60,270-280,413-545`, `crates/engine/src/converter/lattice.rs:985-1050,1087-1149`, `crates/engine/src/english.rs:9-35`, `crates/engine/src/special.rs:283,327-343`, `git grep "width::\|special::" crates/engine/src`
- **Confidence**: high for the static call graph; medium on whether each extra actually fires on the corpora
- **Why it matters here**: SC2 requires listing each lattice extra with its measured effect. The live extras are numbers (kanji or Arabic), English spellings (three tables), long vowels, release, greeting, and casual phrases, plus the katakana and katakana-name candidates. Emoji and width conversion are not on the current IME path, so "dropping" them has zero effect today. M007's drop of `english.tsv`/`tech_terms.tsv`/`vrchat.tsv` applied only to `is_known_word`; those tables still feed the converter through spelling extras, `katakana_name`, and the dictc-compiled dictionary.

## Finding: Where each sweet-authored table is read today

- **Claim**: `compounds.tsv` and `cost_adjustments.tsv` are read only by `sweet-dictc` (`include_str!`, `crates/dictc/src/main.rs:169,206-222`), so they reach the IME through `system.dict`. `vrchat.tsv`, `tech_terms.tsv`, and `net_slang.tsv` are `include_str!`'d in `crates/engine/src/dict.rs:34-39` and added to `system.dict` as nouns by dictc (`main.rs:94-100`). `vrchat.tsv`, `tech_terms.tsv`, and `english.tsv` are also read by `crates/engine/build.rs:21` (word index) and `english.rs:9-35` (spellings, `katakana_name`). `emoji.tsv` is read only by `special.rs:327`, which is not on fluentim's path. `eval/everyday.tsv` and `eval/newwords.tsv` have no reader in any crate. Their headers name `sweet-cli <dict> eval …`, and `crates/cli` was deleted in M005. Only `scripts/privacy-tsv-allowlist.tsv:5-13` and a comment in `cost_adjustments.tsv:4` still name them.
- **Source**: `git grep -n <table>` per table (excluding `.project`, `.claude`, `*.md`, `eval/baseline`)
- **Confidence**: high
- **Why it matters here**: Removing `eval/*.tsv` from "every read path" changes no behavior and has nothing to measure. Their removal and the other tables' removal must also update `scripts/privacy-tsv-allowlist.tsv` (LESSONS 005: grep allowlists when deleting files).

## Finding: `mitsume-english` needs input in "word TAB count" format plus the Mitsume dictionary, but fluentim's SCOWL list is bare words

- **Claim**: `mitsume-english --dictionary <lexicon> --words <file> --out english.dat` calls `EnglishLexicon::build`. That function parses each line as `word\tcount` (it errors otherwise), keeps words with count ≥ `MIN_COUNT = 5` and length ≤ 24, and builds an English letter model plus a Japanese romaji model from every fifth dictionary reading. fluentim's SCOWL list `crates/input/src/english_words.txt` (38,147 lines) is one lowercase word per line with `#` comment headers and has 0 tab characters. The runtime loads `english.dat` from the bundle dir if present (`mitsume-ggml/src/lib.rs:913-916`). The eval reports `english.dat: not used`.
- **Source**: mitsume-engine `crates/mitsume-tools/src/bin/mitsume-english.rs:1-57`, `crates/mitsume-core/src/english.rs:112-131`; `crates/input/src/english_words.txt:1-5`; `grep -c $'\t'` → 0; `eval/baseline/mitsume-v1-nano-x86_64.txt:93`
- **Confidence**: high
- **Why it matters here**: Rebuilding `english.dat` "from fluentim's SCOWL list" needs a conversion step that invents counts (SCOWL has none), and the output depends on the pinned `lexicon.dict`. Byte-for-byte reproducibility (SC4) therefore depends on that conversion rule and on the pinned lexicon. `mitsume-tools` is not currently built or vendored by fluentim. `check-provenance.sh` bans tracked `*.dict`/`*.safetensors` but not `*.dat`.

## Finding: The own runtime (M005) handles only GPT-2 with a BPE tokenizer; Mitsume's networks differ in architecture and include a second, non-LM network

- **Claim**: `fluentim-runtime` implements only the GPT-2 forward pass (pre-LN LayerNorm, MHA, learned absolute positions, `gelu_new`, tied output). It reads byte-level BPE (`vocab.json` + `merges.txt`), uses int8 weights per column and grouped int8 activations, follows a deterministic reduction order, and has AVX2/NEON/scalar kernels and a per-family KV cache. mitsume-v1-nano is two networks. One is a pruner (2 layers, d_model 96, rank 32, `self_cond`, hashed int8 word embeddings, an `edge_stack` head, CRF marginals over a lattice). The other is a char LM (`apex_v7_decoupled_fwd`, d_model 512, 6 layers, 8 heads with `kv_heads: 2`, i.e. GQA, shared attention and FFN maps, `emb_cutoff`/`tail_dim` split embedding, vocab 7459), whose C++ kernels use RoPE, RMSNorm, and SwiGLU. mitsume-core (pure Rust; deps memmap2, rustc-hash, serde_json, unicode-normalization; about 16k lines of `src/`) owns the lexicon, lattice, k-best, history, English, and signs code. mitsume-ggml adds about 1.3k lines of Rust plus about 7.2k lines of C++ (ggml pruner, ggml/direct char LM, CPU kernels) on top of ggml.
- **Source**: `crates/runtime/src/lib.rs:1-60`, `crates/runtime/src/model.rs:1-40`; bundle `config.json` (pruner/lm scalars); `grep -o rope|rms_norm|swiglu …` over `crates/mitsume-ggml/cpp/*`; `wc -l` over mitsume-engine sources; `crates/mitsume-core/Cargo.toml` deps
- **Confidence**: high for the facts; the porting effort is inference
- **Why it matters here**: This bears on the NEEDS-USER choice between embedding and porting. A port would reuse little of the runtime beyond safetensors reading, the int8/kernel infrastructure, and the determinism discipline. It needs new layers (RoPE, RMSNorm, SwiGLU, GQA), a char tokenizer, the pruner network, and either mitsume-core as a pure-Rust dependency or a port of it too. A hybrid exists in the code structure: mitsume-core is pure Rust with no ggml, so the veto question concerns mitsume-ggml and ggml only. Measured latency (M006) was 3.25/16.55 ms p50/p95 at 8 threads with F16 LM weights. LESSONS 005 says that matching an optimised reference in pure Rust needed int8 and a re-fit.

## Finding: Two Mitsume runtimes converting at the same time in one process do not repeat; the IME's model switch runs two engines at once

- **Claim**: M006 found that two Mitsume engines converting concurrently in one process give non-repeatable results, so the tests run engines sequentially. Determinism was shown only at 1 thread (`quality threads: 1`, `result hash 6e2b304ff2bdd10d`). 8-thread equality with 1 thread was not measured. The IME's `select_model` loads a new model off the main loop "while the current one keeps judging", then swaps.
- **Source**: `docs/m006-mitsume.md` §「M008 に要る証拠」 (決定性 row), `crates/eval/tests/mitsume_engine.rs:1-5`, `crates/fcitx5/src/lib.rs:180-200`
- **Confidence**: medium (cause not identified; observation recorded by M006)
- **Why it matters here**: Mitsume in the IME must keep the overlap-free load-and-swap or accept non-repeatable results. The IME's threads setting and the latency measurement setup (8 threads) need a determinism check that M006 did not make.

## Finding: Deleting the dictc step removes `system.dict` from `.#fluentim`, and the eval's zenz path reads it from there

- **Claim**: `.#eval` bakes `FLUENTIM_EVAL_ASSETS_DIR = ${fluentim}/share/fluentim`. The zenz replay loads `assets/system.dict` and the zenz models from there (`crates/eval/src/replay.rs:79-83`, `crates/eval/src/lib.rs:50-55`). `system.dict` exists only because `nix/package.nix:130-141` runs `sweet-dictc` over Mozc `dictionary_oss` (rev `1527a4cd…`) and three SudachiDict raw lexicons (`20261015`). `scripts/check-nix-output.sh` requires `share/fluentim/system.dict` and both zenz model dirs.
- **Source**: `nix/eval.nix:231-238`, `nix/package.nix:26-41,130-150`, `scripts/check-nix-output.sh` (`required=` list)
- **Confidence**: high
- **Why it matters here**: To compare "previous default vs Mitsume" after dictc is deleted, the old path must be built somewhere else for eval, or the comparison must use committed reports (`--against`/`--versus` read files). The nix-output check and the installed Mozc/Sudachi notices (`dictionary-oss.txt` comes from the Mozc README; `assets/licenses/sudachidict.txt` describes "Sweet IME selects nouns…") must be rewritten for Mitsume's lexicon.

## Finding: Installed licence notices and the provenance check cover none of Mitsume's components

- **Claim**: `.#fluentim` installs these notices: `sweet-ime.txt`, `english-words.txt` (SCOWL), `sudachidict.txt`, `dictionary-oss.txt`, `zenz.txt`, and `zenz-small.txt`. `check-provenance.sh` checks the import commit, the LICENSE MIT text, README keywords (`sweet-ime MIT Mozc SudachiDict Apache-2.0 zenz "CC BY-SA 4.0" <upstream commit>`), and that no `*.dict|*.dic|*.safetensors|*.swz|*.gguf` file is tracked. Mitsume's README requires reproducing the Mozc BSD-3 notice for `single_kanji.tsv` and the Unicode License v3 notice for `signs.tsv`/`emoji_versions.tsv`, both compiled into mitsume-core. The engine is Apache-2.0, and ggml is MIT.
- **Source**: `nix/package.nix:140-150`, `scripts/check-provenance.sh:1-67`, mitsume-engine `README.md:121-127`, `LICENSE`
- **Confidence**: high
- **Why it matters here**: These are the SC4 deliverables. The notice files (`crates/mitsume-core/data/single_kanji.LICENSE`, `signs.LICENSE`) are in the pinned source and can be installed from `engineSrc`. Shipping mitsume-core alone (port variant) still embeds the Mozc and Unicode tables.

## Finding: Mitsume has its own history and learning features, numeric and width variants, emoji/signs, and romaji-English handling

- **Claim**: mitsume-core `EngineConfig` defaults include `input_history: true`, `HistoryScoring`, `CharWidth::Auto`, `emoji: signs::Version::ALL`, and a `UserLexicon`. The lexicon is described as "augmented with rendaku rules, numeric/width variants, user-registered custom words, … and romaji-typed English words". The eval never calls a commit or learning API, so its history is empty.
- **Source**: mitsume-engine `crates/mitsume-core/src/engine.rs:160-183,983-1011,1088`, `README.md:14`
- **Confidence**: medium (defaults read statically; runtime behaviour in the IME not exercised)
- **Why it matters here**: Learning is vetoed by the charter, so an IME integration must keep history and user features unfed. Numbers, width, and English may be "carried by Mitsume" (SC2), but this must be measured, not assumed. UD GSD replay excludes lines with digits (94 test lines) or Latin letters (37), so numbers and English are barely exercised there (`eval/baseline/mitsume-v1-nano-x86_64.txt:41-49`).

## Finding: M006's measured comparison already favours Mitsume on every metric, with caveats

- **Claim**: Mitsume vs the zenz default (`full`, test): AJIMEE 90.76 % vs 73.37 %, Mozc 86.51 % vs 76.34 %, wrong-commit 1.81 % vs 6.83 %, hold rate 71.64 % vs 72.62 %, keystrokes until flush 16.040 vs 34.425, p95 16.55 vs 60.46 ms, RSS 308 vs 865 MiB (`--versus`: "not worse on every metric: yes"). The caveats: latency was measured on different days, zenz quality ran at 8 threads and Mitsume at 1, Mitsume cuts finer segments (120570 vs 60852), and the result excludes fixed, spellings, homophone, and unknown handling.
- **Source**: `eval/baseline/mitsume-v1-nano-versus.txt`, `eval/baseline/mitsume-v1-nano-x86_64.txt`, `docs/m006-mitsume.md`
- **Confidence**: high (numbers copied from committed reports)
- **Why it matters here**: The risk "negative M006 result invalidates M008" did not happen. The open measurement gaps are the context-bearing accuracy, the IME-only request paths, and the multi-thread determinism.

## Apparent intent

- (Inference) fluentim wants Mitsume as its only converter, with fluentim owning just the commit/cut-off judgment ("変換は Mitsume に任せ、fluentim は確定の判断に集中する"). The basis is CHARTER Corrections 2026-12-14/15, the `Judge` seam already wrapping Mitsume in eval, and M006's marginal and curve work aimed at M010.
- (Inference) The zenz scorer would leave the IME once Mitsume is default unless the context judgment needs it. The basis is that Mitsume already consumes the left context in its LM (120 chars) and that `MitsumeJudge` uses no zenz scoring.
- (Inference) The project prefers pure-Rust, deterministic, bit-reproducible inference (the M005 runtime design), which leans toward a port or a hybrid (mitsume-core as a dependency + own kernels). The measured speed and accuracy, however, are from the ggml/C++ engine as pinned.

## Open questions for define

- [NEEDS-USER, roadmap] How does Mitsume run in the IME? (a) Embed pinned mitsume-engine incl. mitsume-ggml + ggml, which needs a charter veto exception and an SC5 amendment. (b) Port everything to `fluentim-runtime`. (c) A hybrid not named in the roadmap: depend on pure-Rust `mitsume-core` (lexicon, lattice, k-best) and port only the two networks (pruner + char LM) to the own runtime. Option (c) changes what the veto exception would cover.
- [RESEARCH, roadmap] Is Mitsume's left-context conditioning (char-LM forward prefix, 120 chars, plus bracket and style context) at least as good as the zenz conversion-context judgment? Which items count as "context-bearing evaluation items": the 100 AJIMEE items with `context_text`, or something else?
- Which threshold re-fit method does SC6 mean? M005's mixed dev-then-test manual descent, or M006's dev `--curves` grid with hold-rate matching? What reproducible "sweep command" must exist? On the Mitsume path, does `strong_nats` stay inert (homophone gap +inf), get dropped, or get re-implemented?
- Which IME behaviours must the Mitsume path support before it becomes default: edit-mode `fixed` spans, English spellings from `judge_spelled`, and the homophone, disagreement, unknown-word, and reselected hold conditions? Is dropping a condition a measured "drop"?
- How is the SCOWL list turned into Mitsume's `word TAB count` input (counts invent data, and `MIN_COUNT = 5` filters)? Is `english.dat` built in Nix (with `mitsume-tools` vendored) or committed (the provenance check does not cover `*.dat`)?
- After dictc and `system.dict` are deleted, how does the eval keep measuring the "previous default"? Options are a committed report only (`--against`/`--versus`) or an eval-only build of the old dictionary.
- Mitsume threads in the IME: must results be bit-identical across thread counts, as with the own runtime? M006 showed determinism only at 1 thread and found that concurrent engines in one process diverge.
- Are the zenz models (xsmall and small, CC BY-SA notices, the `zenz_model` config key, `select_model`) removed from `.#fluentim` in M008 if Mitsume handles context, or kept?

## Blocked areas

- Runtime behaviour was not executed. Tests, `nix build`, the D-Bus harness, and `fluentim-eval` were not run (static inspection only, per the brief), so "what passes today" relies on M007's ship record, not on a fresh run.
- The mitsume-engine internals were read from the pinned Nix store source (`/nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023`), outside the repo. Statements about its history defaults and English build are static reads of a large codebase (`engine.rs` is 4498 lines) and were not run.
- The cause of the non-repeatable concurrent-engine results is not identified in the repo; only M006's observation is recorded.
