# Review — wave 2, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: immutable patch. Supplied checkout is the review HEAD `dd91deddb319631f340690ea1c5ee359856f5386` (report-write authority only). Identity proofs: `git rev-parse be92c21^` = `617fc2d8f70666237887ab6dbf7c96e667de4059` (T004 base), `git rev-parse 3a46013^` = `5986006f0649be654d559c9b4f6e2abcfb109dab` (T005 base), `git rev-parse a1d52c6^` = `194ed9c17354b4d0ae0f4fe465bab402c9f02075` (T006 base). Every non-task commit in `617fc2d..dd91ded` (`7aff13d`, `f051f5f`, `6577ea2`, `fa1c304`, `308f5d6`, `88544ae`, `5986006`, `194ed9c`, `dd91ded`) touches only `.project/` paths, so each product file judged at the review HEAD has the blob of the last task landing that changed it. Verify evidence: `.project/build/verify-ledger.jsonl` entries for `be92c21…`, `3a46013…`, `a1d52c6…` (schema v2, `result: pass`, `exit_code: 0`, sidecars `gsd-path-verify/task-t00N-verify` at the recorded bases), the evidence files they name (`…/T004/manual-2026-12-16T053747+0000/verify.json`, `…/T005/manual-2026-12-16T092449+0000/verify.json`, `…/T006/manual-2026-12-16T100112+0000/verify.json`, each with `exit_code 0` and every regression entry `exit_code 0`), and each task Log. No task Verify or project Verify was re-run and no latency was measured. The checks below are `git show`/`git diff`, `grep` and reads of the recorded output.

## T004 — 判定の継ぎ目の型を crates/rule/src/judge.rs に移す（engine.rs を消す T012 の前に、名前も動きも変えない）: pass

- ✅ T004/AC1 — `crates/rule/src/judge.rs` (new, 78 lines) defines `SpanCandidate`, `FixedSpan`, `Request`, `SegmentView`, `Response` and `trait Judge` (default `judge_spelled` included); `git show be92c21` shows the bodies removed from `engine.rs` are identical to those added, field for field (`Request`: `left_context`, `reading`, `fixed`, `right_context`, `detect`, `cut`). `crates/rule/src/lib.rs` adds `pub mod judge` and `pub use judge::{FixedSpan, Judge, Request, Response, SegmentView, SpanCandidate}`; `engine.rs` keeps `ScoreCall`, `Engine`, `EngineOptions`, `EngineStats` and the caps, and re-imports the seam with `pub use crate::judge::{…}`. The recorded Verify's `! grep -qE 'pub (struct|trait) (SpanCandidate|…|Judge)\b' crates/rule/src/engine.rs` passed. The only non-move text change is the `Response::length_bound` doc link, which now names `fluentim_runtime::Scored::TooLong` by full path.
- ✅ T004/AC2 — recorded isolated Verify (ledger, commit `be92c21…`, exit 0): `cargo test -p fluentim-rule`, `-p fluentim-input`, `-p sweet-fcitx5 --test worker` (11 passed) and `-p fluentim-mitsume --test judge` (4 passed) all `test result: ok`, with no failure line. The chain ends with `--compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical'`, exit 0. `git show --stat be92c21` changes no test file.
- ✅ T004/IF1 — the six seam types live in `crates/rule/src/judge.rs` and are re-exported from `fluentim_rule` under the same names (`crates/rule/src/lib.rs`). No caller outside `crates/rule/src` changed.

Warnings (non-blocking):
- The `engine.rs` re-export `pub use crate::judge::{…}` keeps `crate::engine::{Response, SegmentView}` working for the undeclared `rule.rs`/`punct.rs`, so they compile unedited. T012 deletes `engine.rs`, so it must point those imports at `crate::judge`.
- The `judge.rs` doc link `fluentim_runtime::Scored::TooLong` will dangle when T012 removes `fluentim-runtime`. This is a rustdoc warning only.

Contract violations (blocking):
- none — the changed paths are `crates/rule/src/{engine,judge,lib,logic}.rs` plus the task file. The task-file diff changes only `status`/`agent`/`base` (hunk `@@ -3,9`) and appends Log entries after `## Log`.

## T005 — IME 向けの Mitsume の判定（固定区間・SCOWL で英語と決めた綴りを区切りとして大文字小文字のまま通し残りを convert・長さの上限・未知語）を作り、converter = mitsume の IME で使い、編集と英語＋Space の場面を D-Bus ハーネスで確かめる: pass

- ✅ T005/AC1 — `crates/mitsume/src/ime.rs`:
  - Splitting: `judge_spelled` runs `logic::check_spellings`, `logic::fixed_layout`, `logic::usable_spellings` and `logic::truncate_spellings`, then `pieces` splits the reading at every fixed end and at both ends of each usable spelling (`ime.rs:157-181,375-401`).
  - Decided spans: each is emitted as given, with margin `INFINITY` and candidates `[surface]` (`ime.rs:198-201`).
  - Spellings: each is its own segment with the typed surface. The spelling is listed first, then Mitsume's candidates for its kana under the same left context. A trailing spelling (`sp.end == reading.len()`) gets margin `0.0`; an earlier one gets the top-1/top-2 gap (`ime.rs:202-226`).
  - Stretches: every other stretch goes through `Mitsume::convert(context, stretch, K)`. Its context is the left context plus the earlier surfaces, the views come from `segment_views_by(…, Gap)` and the offsets are moved to the whole reading (`ime.rs:227-237,267-297`).
  - Length bound: an over-long stretch gives `bound_response` with `length_bound: true` and converts nothing (`ime.rs:185-192,317-338`).
  - Unknown word: `unknown = CARRY_UNKNOWN_WORD && seg.unknown == Some(true)` (`ime.rs:291`).
  - Homophone gap: only when the last piece is a Stretch and the last segment ends at `reading.len()`, set to `logic::homophone_gap` over `convert("", seg_reading)` candidates (`ime.rs:240-250`). Every other segment is `INFINITY`.
  - Recorded Verify (ledger `3a46013…`, exit 0): `cargo test -p fluentim-mitsume` passed, ime 13/13 including `trailing_spelling_is_held`, `homophone_gap_of_the_last_segment`, `length_bound_at_the_boundary`, `decided_fixed_span_is_kept`, `boundary_only_fixed_span_splits`, `spelling_keeps_case_and_lists_kana` and `other_cuts_and_bad_spellings_are_errors`. Engine 4, judge 4, repeat 2 and stretch 2 also passed.
- ✅ T005/AC2 — the loader `mitsume_judge` in `crates/fcitx5/src/lib.rs` now builds `fluentim_mitsume::ImeJudge::open(dir, ime_threads())`, and the log line is unchanged.
  - `MITSUME_STRONG_NATS = 1.39` is in `crates/fcitx5/src/config.rs`. It is applied in `parse_config` when `converter = mitsume` and no valid `strong_nats` line is given, and it is re-exported at the crate root.
  - The new test `mitsume_without_strong_line_uses_the_mitsume_strong_nats` is in `config_txt.rs`; no existing assertion changed.
  - The recorded harness output ends `ALL PASSED`. It includes every `mitsume: edit: …` check of (19)–(22), and `mitsume: English + Space (kyouha, then test|kyouhatest|KeyBoard)`, `English before a period`, `English before Enter` and `both ways` of (28)–(32). Scene (29) records `ok   mitsume: English + Space (KeyBoard): the commit ends with 'KeyBoard ': True` without a changed expectation.
  - The changed expectations, the relative edit-mode commit count and the `made` spelling are in the N5 table of `docs/m008-mitsume.md`.
- ✅ T005/AC3 — `english_dat_is_unused` (in the passing ime 13/13) compares `ImeJudge` on `FLUENTIM_TEST_MITSUME_IME` (with `english.dat`) and on `FLUENTIM_TEST_MITSUME` (without) over spellings, fixed spans and Latin-bearing readings. `docs/m008-mitsume.md` has the exact line `english.dat in the IME: unused` (Verify `grep -qx` passed), with C9 quoted verbatim.
- ✅ T005/AC4 — the recorded Verify passed `! grep -rnE 'open_keys|record_input|convert_live|set_history_items|set_user_lexicon|add_extra_dict|remove_extra_dict|\.commit\(' crates/mitsume/src` and `! git grep -n 'sweet_engine' -- crates/mitsume`; both were re-checked at the review HEAD with zero matches. `repeat_identity` passed (fresh judge compared with a judge after many other conversions, scores by bits).
- ✅ T005/IF1 — `pub struct ImeJudge` with `open(&Path, usize)`, `impl Judge` (`judge`, `draft`, `judge_spelled`), `take_calls`, `hasher`, `has_english` and `backend` (`ime.rs:78-143,359-402`). `assert_send` keeps it `Send`. It is re-exported as `fluentim_mitsume::ImeJudge` (`crates/mitsume/src/lib.rs`). Every conversion goes through the private `convert`, which counts it and calls `judge::hash_call(h, context, reading, &c)` in call order (`ime.rs:150-155`).
- ✅ T005/IF2 — `pub const CARRY_UNKNOWN_WORD: bool = true` (`ime.rs:71`), matching `unknown-word signal: yes` in `docs/m008-mitsume.md`.
- ✅ T005/IF3 — in the `ImeJudge` responses:
  - Every view sets `agree: true` and `unconstrained_differs: None` (`stretch_views`, `fixed_view`, `bound_response`).
  - `homophone_gap` is finite only as described in AC1.
  - `length_bound` replaces an error for an inadmissible reading.
  - Responses are identical with and without `english.dat` (`english_dat_is_unused`).
  - The trailing-spelling `0.0` margin and the earlier-spelling gap hold, checked by bits in `trailing_spelling_is_held`.
- ✅ T005/IF4 — `pub const MITSUME_STRONG_NATS: f64 = 1.39` is in `sweet_fcitx5::config` and re-exported as `sweet_fcitx5::MITSUME_STRONG_NATS` (`crates/fcitx5/src/lib.rs` `pub use config::{…, MITSUME_STRONG_NATS, …}`). `default_value`/`parse_config` apply it under Mitsume (Verify `grep -q 'pub const MITSUME_STRONG_NATS: f64'` passed).
- ✅ T005/IF5, T005/IF6, T005/IF7, T005/IF8, T005/IF9, T005/IF10, T005/IF11 — crate `fluentim-mitsume` keeps the T001 items unchanged: `THREADS_ENV`, `BUNDLE_FILES`, `ime_threads`, `cpu_features`, `Mitsume::{open, backend, has_english, convert}`, `Converted`/`MitsumeSegment`/`DagEdge` and `pub mod judge`.
  - `git show 3a46013 -- crates/mitsume/src/lib.rs` only adds `pub mod ime; pub use ime::ImeJudge;` and doc lines.
  - `Cargo.toml` adds `serde_json` (reads `pruner.max_tokens`) and the dev-dependency `fluentim-input` (tests only).
  - The mitsume-engine pins stay at rev `2eb502377e1b…`.
- ✅ T005/IF12 — installed bundle: the harness load line `mitsume: exactly one load line, from the addon output, with english.dat: True` passed. The tests read the installed bundle through `FLUENTIM_TEST_MITSUME_IME`; `installed()` falls back to `$FLUENTIM_TEST_ASSETS/mitsume-v1-nano` when that is unset, so the T001 regression Verify passes again (Log, exit 0).
- ✅ T005/IF13 — the T003 private loader `mitsume_judge(dir)` was replaced in place. It now returns `ImeJudge`, opens without converting and keeps the same log line.
- ✅ N2 (judgment, learning veto) — the IME path reaches Mitsume only through `ImeJudge` → `Mitsume::convert` → `GgmlRuntime::convert`.
  - No learning or commit API is called anywhere in `crates/mitsume/src`, `crates/fcitx5/src` or `crates/eval/src/{mitsume,slices,sweep}.rs` (grep, zero matches).
  - `crates/mitsume/src` has no `fs::write`/`File::create`/`OpenOptions`.
  - `ImeJudge`'s state between requests is only `calls` and the FNV hash; nothing typed is kept for conversion.
  - `repeat_identity` passed: identical `Response` bits on a fresh judge and after many other conversions.
- ✅ N5 (judgment) — `docs/m008-mitsume.md` `### N5: Mitsume で変わる場面` records each Mitsume difference with its scene, old expectation, Mitsume behaviour and reason:
  - (19)(20) `nothing committed`/`Escape commits nothing`/`Enter commits nothing` are counted from BackSpace on (`edit_commit()`), because Mitsume implicitly commits `今日` before edit mode opens.
  - (31)(32) `made` always comes out as the spelling (C9).

  The harness diff only wraps the default scenes (19)–(22) and (28)–(32) in `edit_scenes()`/`english_scenes()`. Their assertions are textually unchanged; `edit_commit()` returns `state["commit"]` when `LABEL` is empty, and (29) gains only a `finding` print. The Mitsume repeats run under `LABEL = "mitsume: "`. (29) passes unchanged and is correctly not listed. The trailing-spelling hold and the carried homophone hold are recorded with the owner rulings verbatim. No dropped hold condition or extra is introduced by T005 beyond `Disagreement` (`agree = true`), which SYNTHESIS drops; the SC2 carried/dropped list is T009's deliverable.
- ✅ N7 (judgment) — `ImeJudge` uses only Mitsume's own conversion and `fluentim_rule::logic` helpers (`check_spellings`, `fixed_layout`, `usable_spellings`, `truncate_spellings`, `homophone_gap`). These are fluentim's own converter-independent rule code, and the contract permits them. No `sweet_engine` reference exists in `crates/mitsume`, and no lattice or dictionary code from `crates/engine` was copied.

Warnings (non-blocking):
- An earlier spelling segment takes its margin from the top-1/top-2 gap of Mitsume's kana candidates, which is `INFINITY` with fewer than two of them. The contract reads "gap of its candidate list (spelling first, …)", but the spelling has no score, so "fewer than two" can only mean Mitsume's candidates. The implementation, module doc, `docs/m008-mitsume.md` and `trailing_spelling_is_held` agree on that reading.
- The T005 Log's Verify tail stops at a GLib-GIRepository warning. The full evidence JSON contains `ALL PASSED` and exit 0.

Contract violations (blocking):
- none — the changed paths are `Cargo.lock`, `crates/fcitx5/src/{config,lib}.rs`, `crates/fcitx5/tests/{config_txt.rs,dbus_harness.py}`, `crates/mitsume/{Cargo.toml,src/ime.rs,src/lib.rs,tests/ime.rs}` and `docs/m008-mitsume.md`, all in `files`, plus the task file. The task-file diff changes only `status`/`agent`/`base` (hunk `@@ -3,9`); the second hunk `@@ -93,3 +93,144` appends Log entries after the existing ones (`## Log` at line 84 of the base).

## T006 — 評価に IME 向けの Mitsume（--adapter ime）、文脈つきの項目と拡張・表の切り出し（--slices）、保留条件を 1 つずつ外した結果（--ablation）、dev だけの閾値の格子探索（--sweep）を足す: pass

- ✅ T006/AC1 — `--adapter ime` parses to `Adapter::Ime` and is in `MITSUME_ONLY` (`crates/eval/src/cli.rs`). `run_mitsume` delegates to `run_ime`, which opens `ImeJudge` on `mitsume_dir`, falling back to `FLUENTIM_EVAL_MITSUME_IME_DIR = ${fluentim}/share/fluentim/mitsume-v1-nano` (`nix/eval.nix`). `ime_section` prints `adapter: ime`, `convert calls`, `english.dat: sha256 …|none`, `quality threads` and `result hash` from `take_calls`/`hasher` (`crates/eval/src/lib.rs`). Without `--adapter` the M006 `MitsumeJudge` on `FLUENTIM_EVAL_MITSUME_DIR` runs unchanged. Recorded Verify (ledger `a1d52c6…`, exit 0):
  - both `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` and `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` matched `compare: identical`;
  - the reduced `--adapter ime --slices --ablation` run matched `adapter: ime`, `english.dat: sha256 [0-9a-f]{64}`, `args: .*--adapter ime` and `args: .*--strong-nats [0-9]`;
  - `--engine zenz --adapter ime` exits 2.
- ✅ T006/AC2 — `--slices`: `crates/eval/src/slices.rs` builds `== slices ==` from the quality pass's own per-item verdicts (`judge_ajimee_items`/`judge_mozc_rows`). It prints the `context-bearing exact match: a/b (p%)` line over judged items with a non-empty `context`, then the fifteen `SLICES` lines in the contracted order, each as `ajimee a/b, mozc c/d` or `not exercised (0 items)`.
  - `--ablation`: `sweep::ablation` switches off `homophones`, `reselected`, `disagreement` and `unknown_word` one at a time through `cutoff::replay_configs` with a per-line `JudgeCache`. The section is computed after `take_calls`/`hasher`, so it does not change the result hash.
  - Recorded test results: `slices` 6/6; `ablation` 3/3, including `shared_equals_fresh_on_a_fixture_judge` and `shared_equals_fresh_on_the_ime_mitsume_judge`.
  - The Verify greps passed: `== slices ==`, `context-bearing exact match: …`, `slice net_slang.tsv:`, `== ablation ==` and `unknown_word off: wrong-commit rate`. The run reported `ablation: 654 inference calls, 1962 reused`.
- ✅ T006/AC3 — `--sweep --reference`:
  - It is in `MITSUME_ONLY` and requires `--typing-split dev` (usage error exit 2 naming the rule). It refuses `--compare`, `--curves`, `--slices`, `--ablation` and nonzero `--latency-passes` (`cli.rs`).
  - `sweep::grid` = `GAP_GRID` × `STRONG_GRID` (11 values, ascending, positive, contains 1.39), threshold ascending then strong ascending.
  - `render` prints `command:`, `RULE` (verbatim from the contract), the `reference …` line, one line per point with `feasible: yes|no`, and `chosen: …` or `chosen: none (…)` with exit 1. Rates are compared in hundredths as printed; `<=` on later points implements the ties-to-larger-threshold-then-larger-strong rule.
  - `read_reference` requires `--typing-split dev` in `args:` and the same `seed:`/`subset:`.
  - With `--adapter ime`, `--strong-nats` is allowed, the defaults are `MITSUME_THRESHOLD_NATS`/`MITSUME_STRONG_NATS`, and `canonical_args` always writes `--threshold-nats … --strong-nats …`.
  - Recorded: `sweep` 8/8 (including `rule_on_a_synthetic_grid_with_ties`, `exit_status_two_on_the_test_split`, `exit_status_one_on_a_reference_with_another_seed`, `shared_equals_fresh_at_two_grid_points_and_reruns_byte_identical` and `command_line_round_trips_through_the_parser`), `report_determinism` 5/5 and `cutoff_curves` 7/7. The Verify's `--typing-split test` sweep exited 2.
  - `docs/evaluation.md` documents `--adapter`, `--slices`, `--ablation` and `--sweep`/`--reference` (table rows 53–57 and section `## M008 の評価の追加`).
- ✅ T006/IF1 — the four arguments are recorded in `args:` when given (`canonical_args`, `push_curves`: ` --curves`, ` --slices`, ` --ablation` in order). Their absence reproduces earlier reports: both compares identical, and `report_determinism` passes unchanged.
- ✅ T006/IF2 — `== slices ==` line shapes and the fifteen names in order (`SLICES`, `slice_line`, `context_line`; tests `the_names_are_the_contracted_fifteen_in_order`, `section_lines_format_order_and_zero_item_slices`).
- ✅ T006/IF3 — `== ablation ==` lines `<condition> off: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>` in `CONDITIONS` order (`sweep::ablation_section`, test `line_format_and_order`).
- ✅ T006/IF4 — sweep stdout as contracted (`sweep::render`). The first line `command: fluentim-eval <canonical args> --sweep --reference <file>` round-trips through the parser (test).
- ✅ T006/IF5, T006/IF6, T006/IF7, T006/IF8, T006/IF9, T006/IF10, T006/IF11 — the consumed `fluentim-mitsume` crate contract is unchanged by T006. `crates/eval/src/mitsume.rs` only adds `ImeJudge` to the re-export list, plus `default_ime_bundle_dir`, `english_dat_line` and an in-crate `sha256_hex` checked against the FIPS vectors.
- ✅ T006/IF12 — `--quality-threads` behaviour is unchanged (`MITSUME_ONLY` still contains it; the `args:` rule is unchanged).
- ✅ T006/IF13 — `fluentim_eval::mitsume` keeps `default_bundle_dir`, `engine_commit`, `model_revision` and the re-exports.
- ✅ T006/IF14 — the installed-bundle contract is consumed through `FLUENTIM_EVAL_MITSUME_IME_DIR`. `english_dat_line` hashes the installed `english.dat`, and the Verify's sha256 line matched.
- ✅ T006/IF15 — `ImeJudge` is used through `open`/`Judge`/`take_calls`/`hasher`/`backend` exactly as T005 provides (`run_ime`, `ime_body`, `run_sweep`).
- ✅ T006/IF16 — the `ImeJudge` response contract is consumed unchanged. With `--adapter ime`, `homophones off` measures the carried hold (`condition_off`; `rule.rs:99` reads `homophone_gap <= strong_nats`).
- ✅ T006/IF17 — `MITSUME_STRONG_NATS` is the `--strong-nats` default under `--adapter ime` (`cli.rs` parse).
- ✅ T006/IF18 — with `--adapter ime`, `--strong-nats` is accepted (`allowed` closure) and stays exit 2 for the M006 adapter (`ZENZ_ONLY` check). `args:` always carries both thresholds.

Warnings (non-blocking):
- `--curves` with `--adapter ime` is a usage error (exit 2), because `ImeJudge` exposes no `Converter`. It is not in the contract but is documented in `docs/evaluation.md:53`, and no later task needs it.
- `crates/eval/src/slices.rs` reads `crates/engine` and `crates/dictc` tables through `include_str!`. The contract allows this for the E1 runs; T011 must remove these reads (E8, SC5).
- `docs/evaluation.md:37` still says Mitsume is "評価だけで使い、IME には入らない" (pre-existing text, stale since T003). T010/T012 doc updates should correct it.

Contract violations (blocking):
- none — the changed paths are `crates/eval/src/{cli,compare,conversion,cutoff,lib,main,mitsume,slices,sweep}.rs`, `crates/eval/tests/{ablation,slices,sweep}.rs`, `docs/evaluation.md` and `nix/eval.nix`, all in `files`, plus the task file. The task-file diff changes only `status`/`agent`/`base` (hunk `@@ -3,9`) and appends Log entries (`@@ -87,3 +87,74`, after `## Log` at line 84).

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye:
  - T012 must re-point `rule.rs`/`punct.rs` imports from `crate::engine` to `crate::judge` and drop the `fluentim_runtime` doc link in `judge.rs`.
  - T011 must remove the `include_str!` table reads in `crates/eval/src/slices.rs`.
  - `docs/evaluation.md:37` has a stale "IME には入らない" sentence about Mitsume.
