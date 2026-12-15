# Evidence — codebase

Repo root: /home/yuta/Documents/fluentim
Scanned: 2026-12-14 (Audited HEAD fc458b1f317db7b953cb7d4fac699ce9c2f36f06 = `integrate: M005`, verify sidecar at that revision, `git status --short` empty)
Checks run:
- `git ls-files` / `wc -l` over tracked files excluding `.project/**` (layout and line counts below); `.claude/**` (tracked GSD tooling, ~700 files) treated as vendored and not mapped.
- `git grep -n -i sweet` outside `.project`, `.claude`, `crates/engine`, `crates/dictc`, `Cargo.lock` → full hit list used for the sweet inventory finding.
- `grep -rn "sweet_engine::"`, `include_str!|include_bytes!|env!|option_env!|env::var` over `crates/**/*.rs`.
- `grep -rc "#[test]" crates` → 408 `#[test]` functions across 64 files.
- `git log` subjects/dates and `--name-only --since=2026-12-12` file clustering.
- `cargo metadata --offline` → not run: `cargo` is not on PATH outside `nix develop`; static Cargo.toml/Cargo.lock reads used instead.
- Not run (brief constraints: CPU cost): any `cargo test`, `nix build`, D-Bus harness, eval, qemu. No test pass/fail counts are claimed.
- Delta base: read-only `.project/archive/005-own-runtime/research/evidence-codebase.md` (audited 0f6c977); every carried statement below was re-checked at fc458b1.

## Map

- **Stack**: Rust edition 2024, workspace resolver 3, version 0.1.0, license field `MIT` (Cargo.toml:1-12). 8 workspace members (Cargo.toml:3): `sweet-engine` (crates/engine), `sweet-dictc` (crates/dictc), `sweet-fcitx5` (crates/fcitx5), `fluentim-rule`, `fluentim-input`, `fluentim-log`, `fluentim-eval`, `fluentim-runtime` (crates/runtime). `crates/zenz` and `crates/cli` no longer exist; Cargo.lock has no `sweet-zenz`/`sweet-cli` entries. External deps (Cargo.lock): fst, memmap2, regex, anyhow, serde/serde_json, rayon (+crossbeam), libc, libm 0.2.16 (runtime only, `default-features = false`). `[profile.dev.package.fluentim-runtime] opt-level = 3`; release `lto = "thin"`, `debug = 1`. C++ fcitx5 addon via CMake (crates/fcitx5/CMakeLists.txt, cpp/engine.cpp 391 lines, cpp/sweet_ime.h 69 lines). Nix flake pinned to nixpkgs 0dc498bf; systems x86_64-linux, aarch64-linux; packages `fluentim` (default), `eval-data`, `eval`, x86_64-host-only `eval-aarch64` (qemu-user); devShell sets `SWEET_TEST_DBUS_CONFIG`, `FCITX_ADDON_DIRS`, `XDG_DATA_DIRS` (flake.nix:76-86).
- **Entry points**: fcitx5 addon `fluentim.so` = C++ `SweetEngine` (engine.cpp:97, factory `SweetEngineFactory` :382) linking `libsweet_fcitx5.a` through the `sweet_*` C ABI (crates/fcitx5/src/ffi.rs, 25 `#[no_mangle]` functions); `fluentim-eval` binary (crates/eval/src/main.rs; Nix apps `.#eval`, `.#eval-aarch64`); `sweet-dictc` binary (crates/dictc/src/main.rs; run only in nix/package.nix postBuild to produce `system.dict`); one example `crates/engine/examples/romaji_probe.rs`.
- **Architecture**: fcitx5 C++ → C ABI (`SweetContext`, crates/fcitx5/src/lib.rs:246) → `fluentim_input::InputMachine` (keystrokes; romaji via `sweet_engine::romaji::Composer`, word classes via `sweet_engine::english`) → one `worker::JudgeWorker` thread → `fluentim_rule::Engine` (crates/rule/src/engine.rs:214) which holds a concrete `sweet_engine::Converter` over a `sweet_engine::Dictionary` (system.dict, `SWDICT01`) for candidates and a `fluentim_runtime::Runtime` for scoring. Per judgment: `Converter::convert` n-best and `segment_candidates` → `fluentim_runtime::prompt` + `Runtime::score` per family (`Family::Context`, `Family::Homophone`) → margins against `rule.rs` thresholds (IME default now 2.7 / 1.39). `Scored::TooLong` produces `Response::length_bound` and holds. fluentim-eval drives the same `InputMachine` + `Engine` and reaches defaults/model choice through `sweet_fcitx5::{Settings, ZenzModel}` (crates/eval/src/cli.rs:30-33, 81, 325).
- **Conventions**: owned crates `fluentim-*`; upstream-derived crates keep `sweet-*` names; `//!` module docs explain "why" and cite SYNTHESIS/user rulings; errors via `anyhow::Context` with Japanese messages in rule (engine.rs:242, 247), `io::Result` in engine; integration tests under `crates/<c>/tests/*.rs`, one behaviour per file, shared helpers in `tests/support/mod.rs`; runtime tests now fail (never skip) when `FLUENTIM_TEST_ASSETS` is unset (crates/runtime/tests/support/mod.rs:1-30). Asset lookup: env override (`FLUENTIM_DICT`, `FLUENTIM_ZENZ`) → compile-time `FLUENTIM_DATADIR` → `sweet_engine::paths::data_dir()` → `XDG_DATA_DIRS` (crates/fcitx5/src/lib.rs:107-140). Commit subjects: `T00N: <Japanese summary>`, `build: …`, `plan: …`, `ship: M00N — slug`, `integrate: M00N — merge … into main`. Docs and user-facing text are Japanese.
- **Maturity**: The own runtime (crates/runtime, 3246 src lines: kernel 1398, model 1011, lib 534, safetensors 161, tokenizer 142; 861 test lines) is the only scorer, default int8 activations, `avx2`/`neon`/`scalar` kernels, determinism and length-bound tests. sweet-engine is 6999 src lines plus ~39k lines of embedded data (english_words.txt 38147). 408 `#[test]` functions; input crate has the largest test surface (4978 lines, 25 files). sweet-engine has only 2 integration test files (paths, user romaji table) plus 28 unit tests; sweet-dictc has 2 unit tests. Build/test pass state at fc458b1 was not re-run here (see Checks run).
- **Recent activity**: 137 commits total. Since 2026-12-12 non-`.project` touches cluster in crates/eval (38), eval/baseline (16), crates/zenz (14, deletion), crates/rule (12), crates/fcitx5 (7), crates/runtime (6), crates/cli (5, deletion), docs/evaluation.md (4). crates/engine and crates/dictc last changed 2026-12-04 (4 commits ever touch them since import). M005 (2026-12-13) shipped the own runtime, recalibrated thresholds to 2.7/1.39, and deleted sweet-zenz, sweet-zenz-pack, sweet-cli, `--runtime`, `FLUENTIM_RUNTIME`, `--score-delta`.

## Finding: Remaining sweet-engine API surface used by fluentim crates is small and enumerable

- **Claim**: Outside crates/engine and crates/dictc, production code imports exactly: `sweet_engine::{Conversion, Converter, Dictionary}` (crates/rule/src/engine.rs:35; calls `Dictionary::open` :242, `Converter::new` :243, `configure(false,false)` :244, `set_english_words(false,false)` :245, `segment_candidates` :351, `convert` :361, `dictionary().lookup` :510-514, `Conversion.segments[].{reading,surface,words[].reading}` :518-535, and public `Engine::converter()` :292); `sweet_engine::romaji::Composer` (crates/input/src/lib.rs:211, used at :503, :1383, :1871; crates/input/src/english.rs:9; crates/eval/src/keys.rs:13, :298) with methods `new`, `push`, `push_str`, `flush`, `kana`, `pending`, and `Clone`; `sweet_engine::english::{is_known_word, split_words}` (crates/input/src/english.rs:8); `sweet_engine::{Dictionary, paths}` (crates/fcitx5/src/lib.rs:52: `Dictionary::open` probe :162, `paths::data_dir` :116/:136, `paths::config_file` and `paths::modified` :297, :395-396). Tests additionally use `sweet_engine::romaji::to_hiragana` (crates/input/tests/pending_romaji.rs:7) and `Composer` (crates/eval/tests/keystrokes.rs:11).
- **Source**: `grep -rn "sweet_engine::"` and the call-site greps above
- **Confidence**: high
- **Why it matters here**: These are the complete seams M007 (romaji/english), M008 (Dictionary), M009 (Converter/Conversion) and M010 (paths) must replace; nothing else in fluentim crates touches sweet-engine. `Engine::converter()` is public and exposes the concrete sweet type, so it must change or go with M009.

## Finding: Every remaining sweet-* name, env var, build step and embedded table, by location

- **Claim**:
  - Crate/package names: `sweet-engine` (crates/engine/Cargo.toml:2), `sweet-dictc` (crates/dictc/Cargo.toml:2), `sweet-fcitx5` (crates/fcitx5/Cargo.toml:2, staticlib `libsweet_fcitx5.a`). Dependents: dictc, eval, fcitx5, input, rule all list `sweet-engine`; eval lists `sweet-fcitx5` (crates/eval/Cargo.toml:25).
  - C ABI: header `crates/fcitx5/cpp/sweet_ime.h` — type `SweetContext`, `SweetNotifyFn`; enums `SWEET_MOD_*`, `SWEET_RESULT_*`, `SWEET_SPAN_*`; 25 functions `sweet_init`, `sweet_context_new/free/set_notify/set_info`, `sweet_process_key`, `sweet_apply_live`, `sweet_select_candidate`, `sweet_commit_all`, `sweet_reset`, `sweet_focus_out`, `sweet_click`, `sweet_is_active`, `sweet_is_open`, `sweet_set_open`, `sweet_set_left_context`, `sweet_commit_text`, `sweet_preedit_text/caret/span_count/span`, `sweet_candidate_count/candidate/cursor/aux` (crates/fcitx5/src/ffi.rs:19-292). C++ side: `SweetEngine`, `SweetState`, `SweetCandidateWord`, `SweetEngineFactory`, log category `sweet_log`, macros `SWEET_DEBUG/SWEET_WARN` (cpp/engine.cpp:38-391). Rust struct `SweetContext` (crates/fcitx5/src/lib.rs:246).
  - Build steps: CMake `FLUENTIM_RUST_LIB …/libsweet_fcitx5.a` and `cargo build --release --locked -p sweet-fcitx5` (CMakeLists.txt:21, 27); Nix postBuild `cargo build … --bin sweet-dictc` then runs `sweet-dictc <mozc dictionary_oss> system.dict <sudachi dir>` (nix/package.nix:120-128); `crates/engine/build.rs` generates `word_readings.txt`, `word_entries.bin`, `word_max_len.rs` into OUT_DIR from tech_terms.tsv, vrchat.tsv, english.tsv, english_words.txt, compiling its own copies of `romaji.rs`/`word_keys.rs` via `#[path]`.
  - Env vars: `SWEET_TEST_DBUS_CONFIG` (flake.nix:83; crates/fcitx5/tests/run-dbus-harness.sh:91-92). All runtime env vars are already `FLUENTIM_*` (`FLUENTIM_DICT`, `FLUENTIM_ZENZ`, `FLUENTIM_DATADIR` compile-time, `FLUENTIM_EVAL_*`, `FLUENTIM_TEST_ASSETS`) plus XDG vars.
  - Embedded tables in sweet-engine: `english.tsv` (298 lines, sweet-authored spellings) and `english_words.txt` (SCOWL size 35, 38147 lines) via `include_str!` (english.rs:14, 19) and build.rs index (english.rs:360-363); `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv` (dict.rs:34-39); `emoji.tsv` (special.rs:327); built-in romaji table `BASE` const (romaji.rs:11-70). In sweet-dictc: `compounds.tsv`, `cost_adjustments.tsv` (main.rs:169, 208); dictc also injects vrchat/tech/net_slang into system.dict (main.rs ~97-100) and uses `romaji::to_katakana`.
  - Dictionary format: magic `SWDICT01`, 80-byte header, error text "not a sweet-ime dictionary" (crates/engine/src/dict.rs:1-31, 148).
  - Notices/docs/scripts: LICENSE "Copyright (c) 2026 Sweet IME contributors"; nix/package.nix:134 installs it as `share/fluentim/licenses/sweet-ime.txt`; flake.nix:2 and package.nix:155 descriptions "derived from Sweet IME"; scripts/check-provenance.sh requires the sweet-ime import commit, LICENSE notice and README source lines; scripts/check-nix-output.sh:39-63 whitelists `licenses/sweet-ime.txt` and forbids other sweet names in output paths; README.md:7, 31, 166-170; docs/walkthrough.md (side-by-side sweet-ime checks, `sweet-dictc` mention :44); docs/evaluation.md (historical sweet-zenz records); assets/licenses/sudachidict.txt:11 ("Changes: Sweet IME selects…"); comments in crates/fcitx5/src/worker.rs:3, crates/log/src/paths.rs:8, crates/log/tests/paths.rs:2, crates/runtime/src/lib.rs:8.
- **Source**: `git grep -n -i sweet` (Checks run); files cited inline
- **Confidence**: high
- **Why it matters here**: This is the M010 rename/licence-flip inventory and the M007/M008 table inventory. check-provenance.sh and check-nix-output.sh currently *require* the sweet-ime notice, so M010 must change those checks, not just the files.

## Finding: `is_known_word` reads tech_terms.tsv and vrchat.tsv, not only english.tsv and SCOWL

- **Claim**: `is_known_word(word)` = `canonical_spelling(word).is_some() || in_word_list(lowercase)`; `canonical_spelling` iterates `spellings()` = `word_keys::bundled_spellings(TECH_TERMS, VRCHAT_TERMS, ENGLISH_WORDS)`, i.e. tech_terms.tsv and vrchat.tsv rows first, then english.tsv; `in_word_list` binary-searches the SCOWL `english_words.txt`.
- **Source**: crates/engine/src/english.rs:20-24, 58-63, 72-90; crates/engine/src/word_keys.rs:10-25
- **Confidence**: high
- **Why it matters here**: ROADMAP M007 scope names only "dropping the sweet-authored `english.tsv`". The input crate's word classes (`Both` vs `Japanese`) also depend on two more sweet-authored tables (tech_terms 296 lines, vrchat 73 lines). An own implementation reading only SCOWL will show class differences from those tables too, which M007 SC1's "identical except the listed words that came only from the dropped english.tsv" does not account for.

## Finding: The Composer table is process-global; the user-table path is never wired

- **Claim**: `Composer::new()`/`push_str` read the active table (`builtin()` or `CUSTOM` RwLock set by `set_rules`) (romaji.rs:218-260, 286-289). No fluentim crate calls `set_rules`, `apply_romaji_table`, `load_romaji_rules` or reads `romaji.tsv`; only crates/engine/tests/romaji_table.rs does. `Composer` derives `Clone` (romaji.rs:245) and the input crate relies on cloning mid-stream to flush (input/src/lib.rs:1383-1389, 1871-1877).
- **Source**: grep for `set_rules|apply_romaji_table|romaji.tsv` outside crates/engine/src (only the engine test hits)
- **Confidence**: high
- **Why it matters here**: Confirms M007's "user romaji table out of scope" is safe: only the built-in `BASE` table plus its doubled-consonant / `n` handling need reproducing. The own composer needs a cheap `Clone` (or equivalent) because readings are recomputed per keystroke cut.

## Finding: sweet-engine's composer is used in three distinct places, one of them inside the engine build

- **Claim**: Besides fluentim-input, (a) crates/eval/src/keys.rs `compose`/`round_trip` checks generated keystrokes against `sweet_engine::romaji::Composer` ("the composer the IME uses"), so the eval's corpus keystroke streams are validated against the old composer; (b) crates/engine/build.rs compiles `src/romaji.rs` to build the English word index; (c) the converter/lattice and dictc use `romaji::to_katakana` (lattice.rs:1135, extras.rs:378, 753, 772; dictc main.rs ~128).
- **Source**: crates/eval/src/keys.rs:1-13, 294-309; crates/engine/build.rs:6-9; greps above
- **Confidence**: high
- **Why it matters here**: Replacing the composer in fluentim-input alone leaves eval's keystroke generator tied to sweet-engine; M007's "identical readings over every corpus keystroke stream" needs both composers side-by-side in eval during the comparison, and eval's own import must switch before sweet-engine can be deleted. (b)/(c) disappear only with the engine (M010 per ROADMAP M007 scope-out).

## Finding: `Converter` still applies hand-written sweet heuristics even with rerank/learning/English off

- **Claim**: `Engine::load_with` sets `configure(false,false)` and `set_english_words(false,false)`, but `Converter::extras` always runs `user_extras` (empty in-memory `UserDictionary::new()`, no file), `number_extras` (kanji/arabic numbers, gated only on POS ids present), `spelling_extras` (`english::marked_spelling_matches`), `long_vowel_extras`, `release_phrase_extra` ("でたね"→"出たね"), `greeting_extra` (こんにちわ→こんにちは), `casual_phrase_extra` (もうそろ/あーね/りょ …). Only learned extras, english-word extras and katakana names are gated off.
- **Source**: crates/engine/src/converter/extras.rs:104-110, 270-280, 314-320, 346-360, 413-420, 539, 610, 746, 769; crates/engine/src/converter.rs:140-166, 200-221; crates/rule/src/engine.rs:242-245
- **Confidence**: high (reachability); medium on how often they fire in the corpora (not measured)
- **Why it matters here**: M009's own lattice ("own number, width, spelling and katakana handling") will differ from the current candidate source wherever these ad-hoc phrase rules fire; the planner should decide explicitly which heuristics are reproduced, dropped (and measured), or are sweet-authored content that the licence flip forbids carrying.

## Finding: system.dict content includes sweet-authored entries and costs beyond Mozc/Sudachi

- **Claim**: sweet-dictc compiles Mozc `dictionary00-09.txt`, `id.def`, `connection_single_column.txt`, adds `compounds.tsv` (46 lines), applies `cost_adjustments.tsv` (10 lines), injects vrchat.tsv / tech_terms.tsv / net_slang.tsv rows, generates katakana variants via `romaji::to_katakana`, and adds filtered SudachiDict small/core/notcore words at fixed per-lexicon costs; output is `SWDICT01` (FST + 12-byte entries + i16 matrix + PosClass bytes + POS feature strings).
- **Source**: crates/dictc/src/main.rs:1-11, 60-100, 169, 208; crates/dictc/src/sudachi.rs:1-15; crates/engine/src/dict.rs:1-40; nix/package.nix:27-34, 120-128
- **Confidence**: high (inputs); medium (exact injection lines, read by grep offsets)
- **Why it matters here**: M008's "lookup equality" against the old dictionary will fail on these sweet-authored rows unless they are deliberately reproduced or listed as expected differences; the PosClass byte table (Content/Functional/Prefix/Boundary/Noun, dict.rs:42-80) is also sweet-derived logic that the lattice depends on.

## Finding: fluentim-eval depends on the sweet-fcitx5 crate for settings and model enum

- **Claim**: crates/eval uses `sweet_fcitx5::ZenzModel` (cli.rs:30-33) and `sweet_fcitx5::Settings::default()` (cli.rs:81, 325; tests replay.rs:18, report_determinism.rs:80); docs/evaluation.md documents `sweet_fcitx5::Settings::default()` as the source of default thresholds.
- **Source**: crates/eval/Cargo.toml:25; files cited
- **Confidence**: high
- **Why it matters here**: Renaming `sweet-fcitx5` (M010) ripples into eval code, eval tests, and docs; eval links the staticlib crate as an rlib.

## Finding: `paths` (XDG dirs) lives in sweet-engine and is duplicated in fluentim-log

- **Claim**: fcitx5 uses `sweet_engine::paths::{data_dir, config_file, modified}`; fluentim-log has its own `xdg_dir` copy for `XDG_STATE_HOME` whose comment says it mirrors sweet-engine's. `paths::zenz_file()` (`zenz.swz`) and the romaji-table functions in paths.rs have no fluentim caller.
- **Source**: crates/engine/src/paths.rs:1-130; crates/fcitx5/src/lib.rs:116, 136, 297, 395-396; crates/log/src/paths.rs:8-13
- **Confidence**: high
- **Why it matters here**: M010's "paths lives in a fluentim crate" needs only `data_dir`, `config_file`, `modified`; fluentim-log is a natural home already holding the same logic.

## Finding: Orphaned upstream data after M005

- **Claim**: `eval/everyday.tsv` and `eval/newwords.tsv` say they are read by `sweet-cli … eval` (line 1 of each); sweet-cli was deleted in M005 and no remaining code reads them (only scripts/privacy-tsv-allowlist.tsv:12-13 and a comment in crates/dictc/src/cost_adjustments.tsv:4 mention them). `crates/engine/src/converter/rerank.rs` (`Reranker`, `with_reranker`, `convert_best`, 710 lines) and `paths::zenz_file` have no caller in fluentim crates.
- **Source**: `git grep -n "everyday.tsv\|newwords.tsv"`; `git grep Reranker` over rule/input/fcitx5/eval → no hits
- **Confidence**: high
- **Why it matters here**: Dead upstream files carry sweet provenance into the licence flip; they can be deleted earlier at no behaviour cost, or must at least be in M010's removal list.

## Finding: Runtime and eval are already sweet-free; scorer seam is concrete

- **Claim**: crates/runtime depends only on anyhow, memmap2, serde_json, rayon, libm and declares in its module doc that it is not derived from sweet-zenz/sweet-ime. fluentim-rule holds `Runtime` concretely (no trait seam) beside the concrete `Converter`; the eval's `compare.rs` refuses reports recorded with sweet-zenz.
- **Source**: crates/runtime/Cargo.toml; crates/runtime/src/lib.rs:1-30; crates/rule/src/engine.rs:34-35, 214, 246-247; crates/eval/src/compare.rs:7, 40-44
- **Confidence**: high
- **Why it matters here**: For M009, swapping the candidate source means a new seam in fluentim-rule (old vs own lattice selectable for the "not worse" evaluation), as M005 did for the scorer; there is currently no candidate-source abstraction.

## Finding: Runtime tests require Nix-built assets; no vacuous passes remain

- **Claim**: crates/runtime/tests/support/mod.rs panics when `FLUENTIM_TEST_ASSETS` is unset or a model file is missing ("The tests never skip"). The previous map's vacuous zenz tokenizer tests were deleted with crates/zenz.
- **Source**: crates/runtime/tests/support/mod.rs:1-30
- **Confidence**: high
- **Why it matters here**: Workspace test runs need `nix build .#fluentim` output exported; a plain `cargo test --workspace` fails the runtime tests by design. Planner Verify commands must set the variable.

## Apparent intent

- Inference: fluentim is removing sweet-ime code layer by layer — scorer done (M005); next the input-side composer/English classes (M007), dictionary compiler/reader (M008), candidate lattice (M009), then names/licence (M010) — so the final tree has `fluentim-*` crates only and an MIT notice not tied to Sweet IME. Based on Cargo.toml members, crates/runtime/src/lib.rs provenance doc, ROADMAP M007-M010, and the deletions in T006.
- Inference: the evaluation command is the acceptance gate for each replacement (equality reports, `--against`, `--compare`), so each milestone will add an old-vs-new comparison mode to crates/eval before deleting the old path. Based on M005's pattern (crates/eval/src/against.rs, compare.rs, golden.rs) and M007-M009 success criteria.

## Open questions for define

- STATE.md (uncommitted) names the active milestone `prefix-cutoff` (M006), while the brief's next-milestone context is the sweet-ime removal (M007-M010). Which milestone is being defined now, and is the re-slice (M007-M010 first, prefix-cutoff deferred) to be recorded in ROADMAP.md before define?
- M007: should `is_known_word` in the own implementation also drop tech_terms.tsv and vrchat.tsv (sweet-authored, currently part of word classes), and are their class differences listed the same way as english.tsv's?
- M007: must eval's keystroke generator (`crates/eval/src/keys.rs`) switch to the own composer in the same milestone, keeping the old one only as the comparison reference?
- M008: are sweet-authored dictionary additions (compounds.tsv, cost_adjustments.tsv, vrchat/tech/net_slang rows, katakana variants, Sudachi filtering rules) reproduced, dropped with a measured effect, or re-authored, and how does that interact with "lookup equality"?
- M009: which converter heuristics (number, long-vowel, でたね, greetings, casual phrases, marked spellings) does the own lattice reproduce, and is dropping one acceptable if the evaluation is not worse?
- M010: can dead upstream files (eval/everyday.tsv, eval/newwords.tsv, rerank.rs, romaji_probe example) be removed earlier, and what replaces check-provenance.sh's sweet-ime requirements after the licence flip (keep history-of-origin note or drop entirely)?
- M010: is the C ABI rename (`sweet_*` → new prefix) acceptable as a single breaking change, given the C++ addon and Rust staticlib are always built together?
- Owner memory notes aarch64 is to be dropped from the program after M005; flake.nix still builds aarch64 and `.#eval-aarch64`. Is removing them part of the next milestone?

## Blocked areas

- No cargo/nix commands ran: `cargo` is not on PATH outside `nix develop`, and the brief forbids test suites and Nix builds. Build and test pass state at fc458b1 is therefore unverified here (the M005 ship record is the latest evidence).
- How often the converter heuristics fire on the evaluation corpora, and how many words in the corpora are classed `Both` only through tech_terms/vrchat/english.tsv, were not measured (would require eval runs).
- `.claude/**` (tracked GSD tooling) was not mapped; treated as vendored.
