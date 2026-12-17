# Review — wave 2, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: immutable patch. Review HEAD 4f28e3f0bf4fc17878e61aa959ec99eba70e634f (recovery base bb8cb3a, INTENT as corrected by C11/C12). Every judgment below reads the landing commit objects (`git show`, `git diff <base> <commit>`), not the combined checkout. Identity: `git rev-parse be92c21^` = 617fc2d8f70666237887ab6dbf7c96e667de4059 (T004 base), `git rev-parse 3a46013^` = 5986006f0649be654d559c9b4f6e2abcfb109dab (T005 base), `git rev-parse a1d52c6^` = 194ed9c17354b4d0ae0f4fe465bab402c9f02075 (T006 base). All three landings are ancestors of review HEAD. T004's landing is in T005's base, and T005's landing is in T006's base. Verify evidence is `.project/build/verify-ledger.jsonl` lines 4–6 (one entry for each landing commit, exit 0, isolated sidecars `gsd-path-verify/task-t00N-verify` at the recorded base), the evidence `verify.json` files they name, and each task's `orchestrator Verify` Log entry. No task Verify was re-run.

## T004 — 判定の継ぎ目の型を crates/rule/src/judge.rs に移す（engine.rs を消す T012 の前に、名前も動きも変えない）: pass

- ✅ T004/AC1 — `be92c21:crates/rule/src/judge.rs` defines `SpanCandidate`, `FixedSpan`, `Request`, `SegmentView`, `Response` and `Judge` (with the default `judge_spelled`). A whitespace-insensitive diff against `617fc2d:crates/rule/src/engine.rs` lines 30–170 shows only the module doc and one doc-link rewording (`[`Scored::TooLong`]` became `[`fluentim_runtime::Scored::TooLong`]`). The diff changes no field or method. The landing diff deletes those definitions from `engine.rs`. `lib.rs` now has `pub mod judge;` and `pub use judge::{FixedSpan, Judge, Request, Response, SegmentView, SpanCandidate};`. `engine.rs` and `logic.rs` import the types from `crate::judge`. The `Request` fields `left_context, reading, fixed, right_context, detect, cut` are unchanged. The Verify greps (`pub struct Request` in judge.rs, no seam definition in engine.rs) passed in the ledger.
- ✅ T004/AC2 — Ledger line 4 records commit be92c21, base 617fc2d, exit 0. It ran `cargo test -p fluentim-rule`, `-p fluentim-input`, `sweet-fcitx5 --test worker` (11 passed) and `fluentim-mitsume --test judge` (4 passed), followed by `--compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical'` under `set -o pipefail`. The landing diff touches no test file.
- ✅ T004/IF1 — The seam types live in `crates/rule/src/judge.rs`, and `fluentim_rule` re-exports them under unchanged names (`be92c21:crates/rule/src/lib.rs`).

Warnings (non-blocking):
- `engine.rs` also re-exports the seam with `pub use crate::judge::{…}` so that the undeclared `rule.rs`/`punct.rs` paths `crate::engine::{Response, SegmentView}` compile unedited (Log). This is harmless now. T012 must move those imports when it deletes `engine.rs`.

Contract violations (blocking):
- none. The changed paths are `crates/rule/src/{engine,judge,lib,logic}.rs` (all declared) and the task file. The task file changes only the frontmatter `status`/`agent`/`base` and appends to the Log (hunk at line 51, after `## Log` at line 50).

## T005 — IME 向けの Mitsume の判定（固定区間・SCOWL で英語と決めた綴りを区切りとして大文字小文字のまま通し残りを convert・長さの上限・未知語）を作り、converter = mitsume の IME で使い、編集と英語＋Space の場面を D-Bus ハーネスで確かめる: pass

- ✅ T005/AC1 — Fixed spans, spellings and stretches, from `3a46013:crates/mitsume/src/ime.rs`:
  - `ImeJudge::pieces` cuts the reading at every fixed end and at both ends of every usable spelling (`logic::check_spellings`, `usable_spellings`, `truncate_spellings`).
  - A decided span becomes a single-candidate segment with infinite margin.
  - A spelling becomes its own segment. Its surface is the spelling as typed, with the spelling first among its candidates and then Mitsume's kana alternatives. Its margin is `0.0` when `sp.end == reading.len()`; otherwise it is the top-1/top-2 gap.
  - Every other stretch is converted with `self.engine.convert(&context, stretch, K)`, where the context is the request context plus the earlier surfaces.

  Length bound, unknown and homophone gap:
  - `bound_response` sets `length_bound: true` instead of returning an error.
  - `unknown = CARRY_UNKNOWN_WORD && seg.unknown == Some(true)`.
  - The homophone gap is computed only when the last piece is a `Stretch` and its last segment ends at `reading.len()`: `logic::homophone_gap` over `convert("", seg_reading)`, counted and hashed after the stretch conversions.

  Evidence that this works: ledger line 5 and its `verify.json` (exit 0) show `ime` 13/13 passed. Those tests include `trailing_spelling_is_held`, `homophone_gap_of_the_last_segment`, `length_bound_at_the_boundary`, `spelling_across_a_fixed_boundary_is_unused`, `decided_fixed_span_is_kept` and `boundary_only_fixed_span_splits`.
- ✅ T005/AC2 — `3a46013:crates/fcitx5/src/lib.rs` `mitsume_judge` now builds `fluentim_mitsume::ImeJudge::open(dir, threads)`. The `verify.json` harness output ends `ALL PASSED` with 279 `ok` lines. These include every `mitsume: edit: …` repeat of (19)–(22) and every `mitsume: English + Space …`, period, Enter and `both ways` repeat of (28)–(32), with `ok   mitsume: English + Space (KeyBoard): the commit ends with 'KeyBoard ': True`. `config.rs` adds `pub const MITSUME_STRONG_NATS: f64 = 1.39` and applies it when `converter = mitsume` and no valid `strong_nats` line is set. The test `mitsume_without_strong_line_uses_the_mitsume_strong_nats` passed in `cargo test -p sweet-fcitx5`. Two expectations changed, and both are in the N5 table of `3a46013:docs/m008-mitsume.md`:
  - The edit-mode commit check under Mitsume now uses `edit_commit()`, which counts only what is committed from BackSpace on. The default-converter scenes keep `state["commit"]` because `LABEL` is empty there.
  - (31)(32) now always commit the spelling.
- ✅ T005/AC3 — `english_dat_is_unused` opens the installed bundle (asserting `has_english()`) and `.#mitsume-v1-nano` (asserting `!has_english()`). It compares the bit-level responses for the whole fixed list, including spellings, fixed spans and Latin-bearing readings, and also compares the hash. The test passed in ledger line 5. `docs/m008-mitsume.md` contains the exact line `english.dat in the IME: unused` (Verify `grep -qx` passed).
- ✅ T005/AC4 — The Verify `! grep -rnE 'open_keys|record_input|convert_live|set_history_items|set_user_lexicon|add_extra_dict|remove_extra_dict|\.commit\(' crates/mitsume/src` and `! git grep -n 'sweet_engine' -- crates/mitsume` both passed (ledger line 5, exit 0). `ime.rs` calls only `Mitsume::convert`. `repeat_identity` compares a fresh judge, the same judge after other conversions, and a second fresh judge at the bit level, and it passed. N2 (judgment): no history, user lexicon or commit API is fed, and `ImeJudge` keeps only a call counter and a hash between requests. N7 (judgment): `ime.rs` uses only Mitsume's `convert` and `fluentim_rule::logic` helpers, and contains no code from `crates/engine`.
- ✅ T005/IF1 — `ImeJudge::open(&Path, usize)`, `impl Judge` (`judge`, `draft`, `judge_spelled`), `take_calls`, `hasher` (FNV-1a via `judge::hash_call` in call order), `has_english` and `backend` are all present. `assert_send::<ImeJudge>()` checks `Send`. `lib.rs` has `pub use ime::ImeJudge;`.
- ✅ T005/IF2 — `pub const CARRY_UNKNOWN_WORD: bool = true;` in `fluentim_mitsume::ime`. It matches `unknown-word signal: yes` in `docs/m008-mitsume.md`.
- ✅ T005/IF3 — `stretch_views` and `fixed_view` set `agree = true` and `unconstrained_differs = None`. The homophone gap is finite only on the last Mitsume-converted segment, and length-bound responses use `fixed_view` with infinite gaps. The spelling margin follows the rule in AC1. `english_dat_is_unused` proves identity with and without `english.dat`.
- ✅ T005/IF4 — `sweet_fcitx5::config::MITSUME_STRONG_NATS = 1.39` is re-exported at the crate root (`pub use config::{…, MITSUME_STRONG_NATS, …}`) and applied in `parse_config`.
- ✅ T005/IF5 — T005 depends on crate `fluentim-mitsume` (`crates/mitsume`, lib `fluentim_mitsume`). The `mitsume-core`/`mitsume-ggml` git rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`, `fluentim-rule` and `anyhow` are unchanged in `3a46013:crates/mitsume/Cargo.toml` (the patch only adds `serde_json` and the dev-dependency `fluentim-input`; see Warnings).
- ✅ T005/IF6 — The landing diff of `crates/mitsume/src/lib.rs` does not touch `THREADS_ENV` or `BUNDLE_FILES`; it only adds `pub mod ime` and `pub use ime::ImeJudge`.
- ✅ T005/IF7 — `ime_threads()` is unchanged by the patch, and the IME loader calls it (`mitsume_judge` in `crates/fcitx5/src/lib.rs`).
- ✅ T005/IF8 — `cpu_features()` is unchanged (not in the `lib.rs` diff).
- ✅ T005/IF9 — The `Mitsume` items `open`, `backend`, `has_english` and `convert` are unchanged (not in the diff). `ImeJudge` calls only `Mitsume::open`, `has_english`, `backend` and `convert`.
- ✅ T005/IF10 — `Converted`, `MitsumeSegment` and `DagEdge` are unchanged (not in the diff). `ime.rs` reads `candidates`, `segments` and `unknown` as contracted.
- ✅ T005/IF11 — `crates/mitsume/src/judge.rs` is not in the landing diff, so `MitsumeJudge`, `hash_call` and `segment_views_by` keep M006 behaviour and the hash definition. `tests/judge.rs` 4/4 and `result_hash_repeats_on_a_fresh_judge` passed (ledger line 5).
- ✅ T005/IF12 — The tests read the installed bundle through `FLUENTIM_TEST_MITSUME_IME` (Verify exports `$out/share/fluentim/mitsume-v1-nano`) and the bundle without `english.dat` through `FLUENTIM_TEST_MITSUME`. The harness check `mitsume: exactly one load line, from the addon output, with english.dat` passed.
- ✅ T005/IF13 — The private loader `mitsume_judge` in `crates/fcitx5/src/lib.rs` was replaced (it returns `ImeJudge`), and `load_mitsume` returns `Option<fluentim_mitsume::ImeJudge>`. The load line text is unchanged.

Warnings (non-blocking):
- `crates/mitsume/Cargo.toml` adds the runtime dependency `serde_json` (to read `pruner.max_tokens`) and the dev-dependency `fluentim-input`. Neither is in the Interface contract's dependency list. This does not affect any exchanged shape.
- Later landings changed this task's files: T007 `da11951` (`crates/mitsume/src/ime.rs`, `docs/m008-mitsume.md`), T008 `86f47bf` (`crates/fcitx5/src/config.rs`, `crates/fcitx5/tests/config_txt.rs`, `docs/m008-mitsume.md`) and T009 `528dcab` (`docs/m008-mitsume.md`). This review judges only the isolated patch 5986006..3a46013.

Contract violations (blocking):
- none. The changed paths are `Cargo.lock`, `crates/fcitx5/src/{config,lib}.rs`, `crates/fcitx5/tests/{config_txt.rs,dbus_harness.py}`, `crates/mitsume/{Cargo.toml,src/ime.rs,src/lib.rs,tests/ime.rs}` and `docs/m008-mitsume.md` (all declared), plus the task file. The task file changes only the frontmatter `status`/`agent`/`base` and appends to the Log (hunk at line 93, after `## Log` at line 84).

## T006 — 評価に IME 向けの Mitsume（--adapter ime）、文脈つきの項目と拡張・表の切り出し（--slices）、保留条件を 1 つずつ外した結果（--ablation）、dev だけの閾値の格子探索（--sweep）を足す: pass

- ✅ T006/AC1 — `run_mitsume` dispatches to `run_ime` when `o.adapter == Adapter::Ime` (`a1d52c6:crates/eval/src/lib.rs`). `run_ime` opens `mitsume::ImeJudge` on `mitsume_dir(o)`, which is the baked `FLUENTIM_EVAL_MITSUME_IME_DIR = ${fluentim}/share/fluentim/mitsume-v1-nano` (`nix/eval.nix`) unless `--mitsume-assets` is given. `ime_section` prints `adapter: ime` and `english_dat_line` (a SHA-256 of `english.dat`, or `english.dat: none`). Without `--adapter`, the M006 `MitsumeJudge` path reads `FLUENTIM_EVAL_MITSUME_DIR` as before. Ledger line 6 (exit 0, `set -o pipefail`) includes both `--compare … | grep -qx 'compare: identical'` checks (`own-x86_64-xsmall-reduced.txt` and `mitsume-v1-nano-x86_64-reduced.txt`) and the greps `adapter: ime` and `^english\.dat: sha256 [0-9a-f]{64}$` on the reduced IME run.
- ✅ T006/AC2 — `slices::SLICES` holds the fifteen contracted names in order, and `slices::section` prints `context-bearing exact match:` first, followed by the slice lines or `not exercised (0 items)`. `sweep::CONDITIONS = ["homophones", "reselected", "disagreement", "unknown_word"]`. `ablation` uses `cutoff::replay_configs(…, reuse = true)`, which is shared inference through a per-line `JudgeCache`. The tests `shared_equals_fresh_on_a_fixture_judge`, `shared_equals_fresh_on_the_ime_mitsume_judge` and `line_format_and_order` passed, as did the five `slices` tests. The ledger greps `== slices ==`, `context-bearing exact match:`, `slice net_slang.tsv:`, `== ablation ==` and `unknown_word off: wrong-commit rate` all matched on the reduced `--adapter ime --slices --ablation` run.
- ✅ T006/AC3 — Parsing (`a1d52c6:crates/eval/src/cli.rs`):
  - `--sweep` without `--typing-split dev` is a `UsageError` (the ledger shows exit status 2 for `--typing-split test`).
  - `--compare`, `--curves`, `--slices`, `--ablation` and non-zero `--latency-passes` are refused with `--sweep`.
  - `--sweep` and `--reference` are in `MITSUME_ONLY`.
  - With `--adapter ime`, `--strong-nats` is allowed and defaults to `sweet_fcitx5::MITSUME_STRONG_NATS`, and `canonical_args` always appends `--threshold-nats <x> --strong-nats <y>` (ledger grep `^args: .*--strong-nats [0-9]` matched).

  Sweep output (`sweep::render`) prints `command:`, `RULE` (verbatim from the contract), `reference …`, one line per `grid()` point (`GAP_GRID` × `STRONG_GRID`, threshold ascending, then strong ascending) and `chosen: …`. The selection uses `w <= bw` over points in grid order, so ties go to the larger threshold and then the larger strong value, as the rule says. The tests `rule_on_a_synthetic_grid_with_ties`, `shared_equals_fresh_at_two_grid_points_and_reruns_byte_identical`, `command_line_round_trips_through_the_parser`, `exit_status_two_on_the_test_split` and `exit_status_one_on_a_reference_with_another_seed` passed, 8/8 in all. `docs/evaluation.md` documents `--adapter ime` (line 53), `--slices` (55), `--ablation` (56) and `--sweep`/`--reference` (57).
- ✅ T006/IF1 — `--adapter ime`, `--slices`, `--ablation` and `--sweep --reference` are parsed. The first three are recorded in `args:` (`canonical_args`, `push_curves`); a sweep is recorded in its `command:` line (`sweep_command`). When the flags are absent the `args:` line is unchanged, and the ledger shows both reduced `--compare` identical and `report_determinism` 3/3.
- ✅ T006/IF2 — See AC2: the line formats and the fifteen-name order are pinned by `the_names_are_the_contracted_fifteen_in_order` and `section_lines_format_order_and_zero_item_slices`.
- ✅ T006/IF3 — `ablation_section` prints `<condition> off: ` plus `quality(t)` = `wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>` in `CONDITIONS` order.
- ✅ T006/IF4 — `render` prints the first line `command: fluentim-eval {command}`, then `RULE`, `reference …`, the grid lines `threshold-nats {t:?} strong-nats {s:?}: …, feasible: yes|no`, and finally `chosen: threshold-nats … strong-nats … (dev hold rate …% <= reference dev hold rate …%)`. `STRONG_GRID` is exactly the contracted 11 values.
- ✅ T006/IF5 — T006 only consumes the `fluentim-mitsume` crate: the patch leaves `crates/mitsume` and `crates/eval/Cargo.toml` untouched, and `crates/eval/src/mitsume.rs` re-exports the crate items, adding `ImeJudge`.
- ✅ T006/IF6 — `THREADS_ENV` and `BUNDLE_FILES` remain in the `fluentim_eval::mitsume` re-export list (a1d52c6 diff of `crates/eval/src/mitsume.rs`).
- ✅ T006/IF7 — `ime_threads` remains re-exported (the same diff line).
- ✅ T006/IF8 — `cpu_features` remains re-exported (the same diff line).
- ✅ T006/IF9 — `Mitsume` remains re-exported. The M006 path still opens `mitsume::Mitsume`, and both reduced `--compare` runs were identical (ledger line 6).
- ✅ T006/IF10 — `Converted`, `DagEdge` and `MitsumeSegment` remain re-exported (the same diff line).
- ✅ T006/IF11 — `pub mod mitsume_judge` remains in `a1d52c6:crates/eval/src/lib.rs`, and `mitsume_body` still uses `MitsumeJudge::new`, `take_calls` and `hasher`. The M006 reduced `--compare` was identical.
- ✅ T006/IF12 — `--quality-threads` stays in `MITSUME_ONLY`, and `canonical_args` writes it only when it is not `RECORDED_QUALITY_THREADS` (1).
- ✅ T006/IF13 — `fluentim_eval::mitsume` keeps `default_bundle_dir()`, `engine_commit()` and `model_revision()` (the diff only adds `default_ime_bundle_dir`, `english_dat_line` and `sha256_hex`).
- ✅ T006/IF14 — The installed bundle `${fluentim}/share/fluentim/mitsume-v1-nano` is baked as `FLUENTIM_EVAL_MITSUME_IME_DIR` (`nix/eval.nix`), and the Verify exports `FLUENTIM_TEST_MITSUME_IME` from it. The reduced IME run reports a `^english\.dat: sha256 [0-9a-f]{64}$` line.
- ✅ T006/IF15 — `ImeJudge::open`, `take_calls` and `hasher` are used as contracted (`run_ime`, `ime_body`). `== mitsume ==` reports `convert calls` and `result hash` from them.
- ✅ T006/IF16 — The `ImeJudge` response contract is T005's and this patch does not change it. `shared_equals_fresh_on_the_ime_mitsume_judge` exercises it through the eval replay.
- ✅ T006/IF17 — `sweet_fcitx5::MITSUME_STRONG_NATS` is the `--strong-nats` default with `--adapter ime` (`cli.rs` parse).
- ✅ T006/IF18 — With `--adapter ime`, `--strong-nats` is accepted (the `allowed` closure), the defaults are the two `sweet_fcitx5` constants, and `args:` always carries both thresholds. For the M006 adapter, `--strong-nats` stays a usage error.

Warnings (non-blocking):
- `--curves` with `--adapter ime` is refused (exit 2). The contract does not ask for this restriction, and it does not defeat any criterion.
- Later landings changed this task's files: T008 `86f47bf` and T009 `528dcab` (`docs/evaluation.md`). This review judges only the isolated patch 194ed9c..a1d52c6.

Contract violations (blocking):
- none. The changed paths are `crates/eval/src/{cli,compare,conversion,cutoff,lib,main,mitsume,slices,sweep}.rs`, `crates/eval/tests/{ablation,slices,sweep}.rs`, `docs/evaluation.md` and `nix/eval.nix` (all declared), plus the task file. The task file changes only the frontmatter `status`/`agent`/`base` and appends to the Log (hunk at line 87, after `## Log` at line 84).

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye:
  - T005 added the dependency `serde_json` to `fluentim-mitsume`, which is outside the contract's dependency list.
  - T004 left a `pub use` of the seam types in `engine.rs`, which T012 must account for when it deletes that file.
