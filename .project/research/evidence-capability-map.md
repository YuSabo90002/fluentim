# Evidence — capability-map

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: capability-map
Questions assigned: Order of replacement that keeps every milestone usable and measurable.

Repository state read: branch `gsd-path/M004`, HEAD `256218083dbd0e742203af78133dd744c91d9b61` (main 2562180 lineage). Read only; no build or test was run for this dimension. Line counts are `wc -l` over `crates/<crate>/src/**/*.rs` (engine 6,999; zenz 3,920; dictc 437; cli 461; fcitx5 1,791; rule 1,333; input 2,313; log 400).

## Finding: The `Judge` trait is the single seam between the state machine and every sweet-ime inference/candidate part

- **Claim**: The input machine never calls sweet-engine conversion or sweet-zenz. It hands out a `JudgeTicket` and takes back a `Response` (`crates/input/src/lib.rs:5-7`, `crates/input/src/lib.rs:309-319`). The fcitx5 worker runs any `Box<dyn Judge + Send>` (`crates/fcitx5/src/worker.rs:25-31`), and it can already swap judges at run time between jobs (`crates/fcitx5/src/worker.rs:9-15`; this is how the `zenz_model` setting works). The trait has three methods, `judge`, `draft` and `judge_spelled` (`crates/rule/src/engine.rs:83-95`). `Response` carries per-segment `surface`, `margin`, `agree`, `homophone_gap`, `unknown`, `candidates` and `elapsed` (`crates/rule/src/engine.rs:57-78`). The only implementation that uses sweet code is `fluentim_rule::Engine` (`crates/rule/src/engine.rs:136-170`). The input tests already run the machine on a mock `Judge` with no dictionary and no model (`crates/input/tests/support/mod.rs:1-20`).
- **Source**: /home/yuta/Documents/fluentim/crates/rule/src/engine.rs:57-95,136-170; /home/yuta/Documents/fluentim/crates/fcitx5/src/worker.rs:9-31; /home/yuta/Documents/fluentim/crates/input/src/lib.rs:5-7,309-319; /home/yuta/Documents/fluentim/crates/input/tests/support/mod.rs:1-20
- **Confidence**: high
- **Why it matters here**: Each replaced part (runtime, cut-off judgment, candidates) can be built as a second `Judge` implementation. The same binary can switch to it, or back, through config, and fcitx5, `fluentim-input` and their 300+ tests stay unchanged. This is how every milestone can stay usable (charter veto on big-bang replacement).

## Finding: fluentim's runtime calls a narrow slice of sweet-engine and sweet-zenz

- **Claim**: At run time fluentim calls only: `Dictionary::open`, `Converter::new`, `configure(false,false)`, `set_english_words(false,false)`, `Converter::convert`, `Converter::segment_candidates`, `Converter::dictionary().lookup`, and `Zenz::load`, `Zenz::prompt`, `Zenz::score` (`crates/rule/src/engine.rs:5-8,155-160,197-214,237-245,286-311,326-339`). It also calls `romaji::Composer` (new, push, push_str, flush, kana, pending, clone) in the input machine (`crates/input/src/lib.rs:211,503-506,1382-1385,1735,1870`). It calls `english::is_known_word` and `english::split_words` for English/Japanese word classes (`crates/input/src/english.rs:8-9`). In the addon it calls `Dictionary::open` (only to probe the path) and `paths::{data_dir, config_file, modified}` (`crates/fcitx5/src/lib.rs:52,108-142,156,286,384-385`). It never calls `Zenz::generate` or `ZenzReranker` (only `crates/cli/src/main.rs:33` does).
- **Source**: /home/yuta/Documents/fluentim/crates/rule/src/engine.rs:5-8,155-160; /home/yuta/Documents/fluentim/crates/input/src/english.rs:8-9; /home/yuta/Documents/fluentim/crates/input/src/lib.rs:211; /home/yuta/Documents/fluentim/crates/fcitx5/src/lib.rs:52,156; `grep -rn 'sweet_engine\|sweet_zenz' crates --include=*.rs`
- **Confidence**: high
- **Why it matters here**: These are the complete interfaces that the replacements must provide. Everything else in the two crates (about 10,900 lines) only has to be matched in behaviour where it affects these calls, not reproduced as an API.

## Finding: In the IME the truncated and `detect` judgments never run

- **Claim**: The IME always sends `detect: false` and `cut: Some(reading.len())` (`crates/input/src/lib.rs:309-319`). With `c == reading.len()`, `cut_points_at` maps every judged segment to the full length (`crates/rule/src/logic.rs:267-273`), and `judge_with` skips that cut (`crates/rule/src/engine.rs:397-399`). The `detect` scoring sits behind `if req.detect` (`crates/rule/src/engine.rs:463`). Each IME judgment is therefore: one full-reading `decide`, made of two `score` calls on the same prompt (`crates/rule/src/engine.rs:264-311`), plus one context-free homophone `score` per new segment reading, memoized (`crates/rule/src/engine.rs:313-327`).
- **Source**: /home/yuta/Documents/fluentim/crates/input/src/lib.rs:309-319; /home/yuta/Documents/fluentim/crates/rule/src/logic.rs:267-273; /home/yuta/Documents/fluentim/crates/rule/src/engine.rs:264-327,390-399,463-474
- **Confidence**: high
- **Why it matters here**: A replacement judge only has to reproduce the full-reading path, the homophone gap and the spelled candidates. The truncated/`detect` machinery need not be carried over. The baseline harness must drive the same request shape as the IME, not the test-only shapes.

## Finding: About a third of sweet-engine is compiled into the addon but unreachable from it

- **Claim**: With `configure(false,false)` and an empty `UserDictionary::new()`, the following code never runs in the addon: `learned_extras` returns at once (`crates/engine/src/converter/extras.rs:782-784`), and `user_extras` returns when the dictionary is empty (`extras.rs:125-128`).
  - The rest of each part below has no runtime caller:
    - `rerank.rs` (710 lines): only `sweet-cli` uses it, through `convert_best` (`crates/cli/src/main.rs:76,119`, `crates/cli/src/ajimee.rs:101`).
    - `learning.rs` (271) and `user_dict.rs` (517).
    - `special.rs` (528): its only caller is `is_ephemeral_candidate` inside `Converter::learn` (`crates/engine/src/converter/lattice.rs:1050-1053`), and nothing in rule, input or fcitx5 calls `learn`.
    - `emoji.tsv`: only `special.rs:327` reads it.
    - `text_file.rs` (105).
    - The romaji-table file functions in `paths.rs:45-130`: no caller outside the engine crate.
    - `predict*` in `converter.rs:222-385`.
  - Together these are about 2,400 of 6,999 lines.
  - They hold all of the engine's file-writing code (`learning.rs:149-157`, `user_dict.rs:393-397`, `paths.rs:117`).
- **Source**: /home/yuta/Documents/fluentim/crates/engine/src/converter/extras.rs:125-128,270-280,782-784; /home/yuta/Documents/fluentim/crates/engine/src/converter/lattice.rs:1050-1053; /home/yuta/Documents/fluentim/crates/engine/src/learning.rs:149-157; /home/yuta/Documents/fluentim/crates/engine/src/user_dict.rs:393-397; /home/yuta/Documents/fluentim/crates/engine/src/paths.rs:45-130; `grep -rn '\.learn(\|\.predict\|convert_best' crates/rule crates/input crates/fcitx5`
- **Confidence**: medium
- **Why it matters here**: The candidate replacement does not need learning, user dictionaries, prediction, rerank, emoji, dates or the calculator. These are already vetoed or unused. Dropping them removes dormant file writers, which helps the privacy invariant. The line split is approximate (reachability judged by grep, not by a coverage run).

## Finding: Hidden live behaviour in the lattice that a candidate replacement must match or prove unnecessary

- **Claim**: `extras()` still runs several extras with English and katakana off (`crates/engine/src/converter/extras.rs:270-280`):
  - number readings to kanji or Arabic digits (`extras.rs:160-215`, `number.rs` 400 lines)
  - marked spellings and romaji-spelled English words (`extras.rs:413-538`)
  - long-vowel variants
  - the release phrase, greetings and casual phrases

  `set_english_words(false,false)` turns off only the common-word list, typed words and loanwords (`extras.rs:539`, `extras.rs:746`). `segment_candidates` adds katakana names, numbers, spellings and long vowels, the katakana form, and a hiragana insertion at index ≤6 (`crates/engine/src/converter/lattice.rs:1087-1148`). `build_lattice` adds Arabic counter variants and the context bonus and penalty heuristics (`lattice.rs:203,410-520`).
- **Source**: /home/yuta/Documents/fluentim/crates/engine/src/converter/extras.rs:160-215,270-280,413-560,746; /home/yuta/Documents/fluentim/crates/engine/src/converter/lattice.rs:203,358-558,1087-1148
- **Confidence**: high
- **Why it matters here**: The candidate set decides the competitors behind `margin`, and so the cut-off judgment. A new generator that drops these rules changes margins on numbers and English input. The evaluation corpus needs such inputs, or the regression stays invisible.

## Finding: The sweet-zenz path used at run time is about 2,300 lines, and its only engine coupling is in dead code

- **Claim**: The addon uses these parts of sweet-zenz:
  - `Zenz::load` from a Hugging Face directory (`crates/zenz/src/lib.rs:48-66`; the fcitx5 model paths are directories, `crates/fcitx5/src/lib.rs:128-142`)
  - `prompt`: the last 40 characters of context, tags EE00/EE01/EE02, kana converted to katakana (`lib.rs:21-25,82-108`)
  - `score`: one tree-attention pass over a candidate trie, a single-slot prefix KV cache, and the summed log-probability with EOS, not length-normalised (`lib.rs:172-296`)
  - `model.rs` (459) with the safetensors loader `weights.rs` (331)
  - `kernels.rs` (1,350; AVX2+FMA on x86, NEON on aarch64, `kernels.rs:154-158,421-431`)
  - `tokenizer.rs` (246)

  These parts are unused in the IME: `generate` (`lib.rs:121-170`), `ZenzReranker` (`lib.rs:299-500`), `gguf.rs` (920) and the `sweet-zenz-pack` bin. sweet-zenz depends on sweet-engine only for `TECH_TERMS`/`VRCHAT_TERMS` inside `ZenzReranker` (`lib.rs:16,324-326`).
- **Source**: /home/yuta/Documents/fluentim/crates/zenz/src/lib.rs:16-25,48-108,121-296,299-500; /home/yuta/Documents/fluentim/crates/zenz/src/kernels.rs:154-158,421-431; /home/yuta/Documents/fluentim/crates/fcitx5/src/lib.rs:128-142; /home/yuta/Documents/fluentim/crates/zenz/Cargo.toml
- **Confidence**: high
- **Why it matters here**: An own runtime has to replace only `load`/`prompt`/`score` plus the incremental cache. It can be switched in while sweet-engine still supplies candidates, so inference-first (the charter order) has no hidden dependency on the dictionary or lattice.

## Finding: The current cut-off thresholds are calibrated to sweet-zenz's exact numbers, and the calibration data is not in the repository

- **Claim**: The defaults are `threshold_nats 3.0`, `strong_nats 1.39`, `hold 3` and `right_context 3` (`crates/rule/src/rule.rs:53-57`). The README calls them values "測定で決めた" (`README.md:55`). Their scale is the summed, unnormalised log-probability of `Zenz::score` (`crates/zenz/src/lib.rs:172-174,282-289`), computed with int8 per-column weights and f32 activations. The context report records that the raw measurement data and scripts are not in the repository, and that existing tests check only that the default values stay the same (`/tmp/claude-1000/s/310953196983/scratchpad/zenz-usage-report.md` §4). `Engine::set_memo` exists for threshold sweeps (`crates/rule/src/engine.rs:178-185`).
- **Source**: /home/yuta/Documents/fluentim/crates/rule/src/rule.rs:53-57; /home/yuta/Documents/fluentim/README.md:55; /home/yuta/Documents/fluentim/crates/rule/src/engine.rs:178-185; /tmp/claude-1000/s/310953196983/scratchpad/zenz-usage-report.md §4
- **Confidence**: medium
- **Why it matters here**: A new runtime that does not reproduce these scores closely shifts every margin near the 3.0 and 1.39 edges. The harness must record score and margin distributions alongside the rates, so that runtime parity can be told apart from a threshold re-calibration. The runtime switch and the prefix-probability cut-off should be separate, separately measured steps.

## Finding: The existing evaluation tools measure upstream's rerank pipeline, not fluentim's judgment, and nothing measures judgment latency

- **Claim**: `sweet-cli eval` and `eval-ajimee` attach a `ZenzReranker` with upstream `mix`/`n` and call `Converter::convert_best` (`crates/cli/src/main.rs:30-43,119`; `crates/cli/src/ajimee.rs:99-103`). Neither runs `fluentim_rule::Engine`, the `Judge` path or the `InputMachine`, so neither measures commits, holds or keystrokes before a flush. `Response.elapsed` is filled (`crates/rule/src/engine.rs:461`), but no code outside tests reads it (`grep -rn '\.elapsed' crates/fcitx5/src crates/input/src crates/log/src` → none). `eval/everyday.tsv` (175 lines) and `eval/newwords.tsv` (51) are Mozc-format conversion cases, not typing streams.
- **Source**: /home/yuta/Documents/fluentim/crates/cli/src/main.rs:30-43,95-170; /home/yuta/Documents/fluentim/crates/cli/src/ajimee.rs:85-130; /home/yuta/Documents/fluentim/crates/rule/src/engine.rs:461; /home/yuta/Documents/fluentim/eval/everyday.tsv
- **Confidence**: high
- **Why it matters here**: The baseline the charter requires (wrong-commit rate, hold rate, keystrokes until flush, judgment p50/p95, AJIMEE accuracy) cannot come from sweet-cli. It has to be a new fluentim-owned harness over `InputMachine` + `Judge` + `Engine::load`. That harness is also the natural replacement for `sweet-cli`, so the dev tool can be deleted once it exists. The AJIMEE scoring code (`ajimee.rs:19-45`, exact match + MinCER) is small enough to rewrite.

## Finding: The evaluation harness can be built with no change to any sweet-ime part

- **Claim**: `Engine::load(dict, model, EngineOptions)` is public (`crates/rule/src/engine.rs:150-170`). The input tests drive `InputMachine` with keys and a judge, in-process and without fcitx5 (`crates/input/tests/support/mod.rs:7-9`). The worker's `Judge` trait object is the same type (`crates/fcitx5/src/worker.rs:31`). Romaji keystrokes become readings through `sweet_engine::romaji::to_hiragana` (used in a test today, `crates/input/tests/pending_romaji.rs:7`).
- **Source**: /home/yuta/Documents/fluentim/crates/rule/src/engine.rs:150-170; /home/yuta/Documents/fluentim/crates/input/tests/support/mod.rs:1-20; /home/yuta/Documents/fluentim/crates/fcitx5/src/worker.rs:31; /home/yuta/Documents/fluentim/crates/input/tests/pending_romaji.rs:7
- **Confidence**: high
- **Why it matters here**: Milestone 1 (the harness plus the recorded baseline) leaves the shipped engine byte-identical, so it is usable by construction. Every later milestone runs the same harness against `Engine` and against the new judge in one process, on the same machine, which gives the "same machine" p95 comparison.

## Finding: The dictionary file format couples the compiler, the reader and the lattice

- **Claim**: `sweet-dictc` (437 lines) reads the Mozc `id.def`, `connection_single_column.txt` and `dictionary00-09.txt`, plus the Sudachi raw lexicons (`crates/dictc/src/main.rs:23-60`, `sudachi.rs`). It mixes in the sweet tables `VRCHAT_TERMS`, `TECH_TERMS`, `NET_SLANG`, `compounds.tsv` and `cost_adjustments.tsv` (`main.rs:10,169,208`). It writes the `SWDICT01` layout: an FST of readings, entries (lid, rid, cost, surface), a string pool and the connection matrix (`crates/engine/src/dict.rs:29,355-420`). The lattice reads it through `common_prefix`, `connection`, `pos_id`, `pos_class` and `unknown_id` (`crates/engine/src/converter/lattice.rs:410-470`, `converter.rs:140-152`). Nix runs the compiler at build time and installs `system.dict` (`nix/package.nix` postBuild/postInstall).
- **Source**: /home/yuta/Documents/fluentim/crates/dictc/src/main.rs:10-60,169,208; /home/yuta/Documents/fluentim/crates/engine/src/dict.rs:29,141-320,355-420; /home/yuta/Documents/fluentim/nix/package.nix
- **Confidence**: high
- **Why it matters here**: Replacing the dictionary alone is only cheap if the new compiler first emits a file that the old lattice can read, checked by a lookup-equality diff over every reading. Otherwise the dictionary and the candidate generator must switch together in one milestone. Either way, the step is measured by equality (diff = 0) before any eval delta is allowed.

## Finding: Several data tables are sweet-ime-authored, not third-party

- **Claim**: Only `english_words.txt` (38,147 lines) is attributed to third-party SCOWL (`assets/licenses/english-words.txt:1-5`; header at `crates/engine/src/english_words.txt:1-2`). The tables `vrchat.tsv` (73), `tech_terms.tsv` (296), `net_slang.tsv` (108), `english.tsv` (298), `emoji.tsv` (83), and in dictc `compounds.tsv` (46) and `cost_adjustments.tsv` (10) carry no third-party attribution. They are embedded with `include_str!` (`crates/engine/src/dict.rs:34-39`, `english.rs:14-19`, `special.rs:327`, `crates/dictc/src/main.rs:169,208`) and also feed `build.rs` (`crates/engine/build.rs:20-25`).
- **Source**: /home/yuta/Documents/fluentim/assets/licenses/english-words.txt:1-5; /home/yuta/Documents/fluentim/crates/engine/src/dict.rs:34-39; /home/yuta/Documents/fluentim/crates/engine/src/english.rs:14-19; /home/yuta/Documents/fluentim/crates/engine/build.rs:20-25; /home/yuta/Documents/fluentim/crates/dictc/src/main.rs:169,208
- **Confidence**: medium
- **Why it matters here**: Program SC1 forbids any file derived from sweet-ime. The veto on "rebuilding third-party data" covers Mozc, Sudachi and SCOWL, not these tables. Dropping them changes conversion of tech, VRChat and slang words, which the eval may show as a regression. Rewriting them is data curation. This is a `NEEDS-USER` ruling for decide; the provenance wording "medium" reflects that no per-row origin record was checked.

## Finding: The romaji composer and English word tables are a separable input-side unit with an exact-equality check

- **Claim**: The input crate needs `Composer` and two English functions (`crates/input/src/english.rs:8-9`; `crates/input/src/lib.rs:503-506`). The same `romaji.rs` (574) is compiled into `build.rs` to index the SCOWL list (`crates/engine/build.rs:6-9,26-33`). It is also used by dictc (`to_katakana`, `crates/dictc/src/main.rs:128`) and by the lattice (`to_katakana`, `lattice.rs:1135`). Only the default table runs: no code outside the engine crate calls `set_rules`, `apply_romaji_table` or `load_romaji_rules`.
- **Source**: /home/yuta/Documents/fluentim/crates/engine/src/romaji.rs:79-377,450; /home/yuta/Documents/fluentim/crates/engine/build.rs:6-33; /home/yuta/Documents/fluentim/crates/input/src/english.rs:1-88; `grep -rn 'romaji_table\|set_rules\|apply_romaji' crates --include=*.rs | grep -v ^crates/engine`
- **Confidence**: high
- **Why it matters here**: An own composer for `fluentim-input` can be proven by replaying every corpus keystroke stream: the readings must be identical and the English/Japanese classes identical. The eval numbers then must match the baseline exactly. That makes it a cheap, safe milestone, placed anywhere after the harness. Until the engine is removed, the engine keeps its own copy for `build.rs` and the lattice.

## Finding: The frontend's sweet naming is mechanical and behaviour-neutral, but the addon still imports engine paths

- **Claim**: The sweet naming in the frontend:
  - `ffi.rs` exports 24 `sweet_*` C functions (`crates/fcitx5/src/ffi.rs:20-292`), declared in `cpp/sweet_ime.h` (69 lines) and called from `cpp/engine.cpp` (391).
  - CMake links `libsweet_fcitx5.a` and builds `-p sweet-fcitx5` (`crates/fcitx5/CMakeLists.txt:21,27`).
  - The devShell sets `SWEET_TEST_DBUS_CONFIG` (`flake.nix:38`).
  - The addon depends on sweet-engine only for the `Dictionary::open` probe and `paths` (`crates/fcitx5/src/lib.rs:52,156,286,384`).
  - Most of the crate was rewritten after the import: config.rs, logging.rs and worker.rs are new, and lib.rs changed by 686 lines (`git diff --stat e9c02ca HEAD -- crates/fcitx5`).
- **Source**: /home/yuta/Documents/fluentim/crates/fcitx5/src/ffi.rs:20-292; /home/yuta/Documents/fluentim/crates/fcitx5/CMakeLists.txt:21,27; /home/yuta/Documents/fluentim/flake.nix:38; /home/yuta/Documents/fluentim/crates/fcitx5/src/lib.rs:52,156
- **Confidence**: high
- **Why it matters here**: The rename does not change conversion, so it is measured by eval output identical to the baseline plus the D-Bus harness passing. The `paths` functions must move into a fluentim crate before sweet-engine can be deleted, so this step is a prerequisite of the final engine removal, not an optional polish.

## Finding: Licence and provenance gates require sweet-ime presence and can only change last

- **Claim**: Nix installs `licenses/sweet-ime.txt` (`nix/package.nix` postInstall). `check-provenance.sh` requires the sweet-ime source URL, its copyright line, and the word `sweet-ime` in the notices (`scripts/check-provenance.sh:5,26,41,53`). `check-nix-output.sh` exempts exactly `share/fluentim/licenses/sweet-ime.txt` (`scripts/check-nix-output.sh:39,61`). `check-privacy.sh` names engine paths (`scripts/check-privacy.sh:211-219,368-369`).
- **Source**: /home/yuta/Documents/fluentim/nix/package.nix; /home/yuta/Documents/fluentim/scripts/check-provenance.sh:5-60; /home/yuta/Documents/fluentim/scripts/check-nix-output.sh:39,56-63; /home/yuta/Documents/fluentim/scripts/check-privacy.sh:211-219,368-369
- **Confidence**: high
- **Why it matters here**: Every milestone must pass these gates (charter constraint). While any sweet-derived file remains, the sweet-ime notice is legally required, so the licence, provenance and docs flip belongs in the milestone that deletes the last sweet crate, or right after it.

## Finding: Replacement dependency graph

- **Claim**: From the call sites above, these edges hold. "X → Y" means Y needs X first.
  - `EVAL` (harness + baseline) → every other step.
  - `RUNTIME` (own `load`/`prompt`/`score` + KV reuse) → `CUTOFF` (prefix probability in own inference, program SC4).
  - `RUNTIME` → removal of `sweet-zenz`. `ZenzReranker`, `generate`, `gguf.rs` and `sweet-zenz-pack` go with it; nothing at run time needs them.
  - `DICT` (own compiler + reader) → `CANDIDATES` (own generator replacing `convert`, `segment_candidates` and `lookup`), unless `DICT` emits the old format and is equality-checked first.
  - `CANDIDATES` + `COMPOSER/ENGLISH` + `paths` move → removal of `sweet-engine`. sweet-engine also feeds `build.rs` and `dictc`.
  - `EVAL` → removal of `sweet-cli`, which `EVAL` supersedes.
  - Removal of all sweet crates + `FRONTEND` rename → `LICENSE/DOCS/PROVENANCE`.
  - `RUNTIME` and `CANDIDATES` do not depend on each other: the `Judge` impl composes them, and zenz's only engine import is in dead reranker code.
- **Source**: /home/yuta/Documents/fluentim/crates/rule/src/engine.rs:22-23,136-170; /home/yuta/Documents/fluentim/crates/zenz/src/lib.rs:16,324-326; /home/yuta/Documents/fluentim/crates/engine/build.rs:6-9; /home/yuta/Documents/fluentim/crates/dictc/src/main.rs:10-11; /home/yuta/Documents/fluentim/crates/fcitx5/src/lib.rs:52
- **Confidence**: medium
- **Why it matters here**: This graph gives the legal orders for the roadmapper. Only `EVAL` first and licence last are forced. The middle steps can be reordered by risk, provided each switch goes through a selectable `Judge` and the harness. Confidence is medium because it is inferred from static call sites, not from a build of each cut.

## Finding: Replacement orders that keep every milestone usable and measurable

- **Claim**: Order A (inference-first): 1 EVAL — fluentim-owned typing-replay + AJIMEE harness over `InputMachine` + `Judge` (`Engine::load`) recording baseline rates, score/margin distributions and judgment p50/p95 from `Response.elapsed`, replacing the sweet-cli eval role with the shipped engine untouched; 2 RUNTIME — own `load`/`prompt`/`score` with incremental KV reuse behind a config-selectable `Judge`/scorer, measured by score deltas on harness prompts and unchanged rates at current thresholds (or a separately recorded re-calibration), p95 not higher, sweet-zenz deleted at switch-in; 3 CUTOFF — prefix-probability cut-off judgment in the own runtime, calibrated on the harness, margin judgment kept as fallback until not worse; 4 COMPOSER/ENGLISH — own romaji composer and word classes for `fluentim-input`, proven by identical readings, classes and eval numbers (may move earlier); 5 DICT + CANDIDATES — own compiler/reader (first proven by lookup equality if it emits a lattice-readable layout), then own generator covering numbers/spellings/phrases, needing a ruling on the sweet-authored tables, with sweet-engine, sweet-dictc and the Nix dictc step deleted; 6 FRONTEND — C ABI/crate/env renames and the `paths` move, measured by identical eval output plus the D-Bus harness; 7 LICENSE/DOCS — provenance and licence gate updates. Order B (risk-first): EVAL → COMPOSER/ENGLISH → FRONTEND → RUNTIME → CUTOFF → DICT+CANDIDATES → LICENSE/DOCS. Rules for every step: the old judge stays selectable until the harness shows the new one not worse; the runtime switch and the cut-off change are never one step because both move margins; equality-checkable steps (composer, rename, dictionary format) gate on diff = 0, not a tolerance.
- **Source**: /home/yuta/Documents/fluentim/crates/rule/src/engine.rs:83-95,150-170,461; /home/yuta/Documents/fluentim/crates/fcitx5/src/worker.rs:9-31; /home/yuta/Documents/fluentim/crates/zenz/src/lib.rs:16,172-296; /home/yuta/Documents/fluentim/crates/engine/build.rs:6-9; /home/yuta/Documents/fluentim/crates/dictc/src/main.rs:10-11; /home/yuta/Documents/fluentim/scripts/check-provenance.sh:26-53
- **Confidence**: medium
- **Why it matters here**: Gives the roadmapper concrete milestone sequences that satisfy the charter's "every milestone usable" and "switch only when not worse" constraints; derived from static call sites, not a build of each cut.

## Assigned questions — answers

- Order of replacement that keeps every milestone usable and measurable. → EVAL first and LICENSE/DOCS last are forced; the middle is free behind the `Judge` seam. Order A (inference-first, charter priority): EVAL → RUNTIME → CUTOFF → COMPOSER/ENGLISH → DICT+CANDIDATES → FRONTEND (renames + `paths` move) → LICENSE/DOCS; Order B (risk-first): EVAL → COMPOSER/ENGLISH → FRONTEND → RUNTIME → CUTOFF → DICT+CANDIDATES → LICENSE/DOCS; rules: each new part is a config-selectable `Judge` kept beside the old one until the harness shows it not worse with p95 not higher, the runtime switch and the cut-off change are separate steps, and equality-checkable steps gate on diff = 0 (see Finding "Replacement orders that keep every milestone usable and measurable"; sources `crates/rule/src/engine.rs:83-95,150-170,461`, `crates/fcitx5/src/worker.rs:9-31`).

## Dead ends

- Looking for an existing typing-replay or latency report to reuse as the baseline — none exists. `sweet-cli` measures `convert_best` with `ZenzReranker` (`crates/cli/src/main.rs:30-43`), and nothing reads `Response.elapsed`.
- Treating `rule`/`input`/`log` as sweet-derived — they are fluentim-authored (`fluentim-*` packages with explicit `[lib] name`, built in the tacitype milestones per `evidence-codebase.md`). Only their `use sweet_*` imports are in scope.
- Exact line-level dead-code totals — not measured with a coverage tool (no build run here). The ~2,400-line figure is grep reachability over module call sites.
- The user romaji table (`paths::read_romaji_table`, `romaji::set_rules`) — compiled but never wired into fluentim, so it is not an interface any replacement must provide.
