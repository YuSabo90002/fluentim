# Review — wave 4, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: immutable patch (combined checkout at review HEAD 7f7a117fee857653b48cbbbc095bfd83940e8a11; report-write authority only). This is the review record of build recovery base bb8cb3a6b50e9792ae48072f4b7211a75ac6a30a. It is judged against the current INTENT.md (C1–C12). No task Verify, project Verify, nix build, evaluation, D-Bus harness or latency measurement was re-run. The evidence is the verify ledger (`.project/build/verify-ledger.jsonl`, entries for 528dcab, 079d8ce and 9368bc4, all `result: pass`, `exit_code: 0`, run in a sidecar at the recorded base), the task Logs, `git show` and `git diff`, and file reads.

## T009 — 静かな機械で前の既定と Mitsume の最終の構成を同じ引数で続けて測り、ファイルだけを読む --default-check の判定と、持ち込んだもの・捨てたものとその効果の一覧を記録する: pass

- ✅ Identity: `git rev-parse 528dcab8^` is `28c81e84f82690d59396bdeb014b3c7fe56695c2`, which equals the task `base`. The blobs at HEAD equal the landing blobs for `default_check.rs`, `main.rs`, `tests/default_check.rs` and the three `eval/baseline/m008-*` reports. T010 (9368bc4) later changed `cli.rs`, `lib.rs`, `docs/evaluation.md` and `docs/m008-mitsume.md`, so the reviewer judged those files with `git show 528dcab:…`.
- ✅ Changed paths: `git show --stat 528dcab` lists only declared `files` and the task file. The task-file hunks are `@@ -6,3 +6,3` (status, agent and base) and one append after the last Log line. The earlier Verify repair (it now uses `grep -qx 'model: zenz-v3.1-xsmall'` instead of `--engine zenz`) is a documented plan defect. The owner ruling is quoted verbatim in the Log ("Verify だけ直す (推奨) — 再計測なし…"), and the repair was made before this landing. AC1 never required `--engine` in the zenz `args:`.
- ✅ T009/AC1: The quiet-host confirmation is in the Log verbatim: "(a) 静か、測ってよい — 重い作業を止めてあり、1〜1.5 時間そのままにできる。" The runs were back to back under `unshare -rn`: previous 22:17:26–22:47:31 and Mitsume 22:47:31–22:54:34 JST, with per-pass p95 recorded (60.05/59.92/59.74 and 13.97/13.96/14.01).
  - Both reports have `machine: AMD Ryzen 7 9800X3D 8-Core Processor`, `seed: 20261211` and `subset: full`, and both carry `--slices --ablation`. Each `== latency ==` has `passes: 3` and `threads: 8`.
  - The Mitsume `args:` is `--engine mitsume --adapter ime … --threshold-nats 1.0 --strong-nats 3.0 --slices --ablation`. These equal `chosen: threshold-nats 1.0 strong-nats 3.0` in `m008-mitsume-dev-sweep.txt`.
  - The reports are unedited. Their sha256 values (36194203…2ab3ac, 49fa757d…b210d174, 1dacc76f…ca40823) equal the full hashes the orchestrator recorded for the preserved backup.
  - `x86_64-xsmall.txt` was last changed in e51cb0c (T005), so it is unedited.
  - `m008-default-check.txt` ends with `verdict: pass`, and all seven `yes|no` lines are `yes`. Hold rate, keystrokes, Mozc regression and RSS are reported for all three files.
  - The ledger Verify for 528dcab (exit 0, `set -o pipefail`, a chain joined by `&&`) rebuilt `.#eval`. It re-ran `--default-check`, and `cmp` matched the committed file byte for byte.
- ✅ T009/AC2: The default-check reads `context-bearing exact match: mitsume 77/89 (86.52%) vs previous 58/89 (65.17%): not lower: yes`. `docs/m008-mitsume.md` at 528dcab has 23 lines in the exact `- <name>: carried|dropped — <effect>` format, one for each named item. `homophones` and `strong_nats` are carried, and `strong_nats` cites the swept value 3.0 from `chosen:`.
  - The reviewer checked each number against the committed report lines.
  - homophones: Mitsume main 2.79/52.73/16.019 minus `homophones off` 2.75/52.94/16.012.
  - disagreement: previous `disagreement off` 7.00/64.47/35.336 minus main 6.83/72.62/34.425.
  - unknown_word and reselected: zero deltas from the identical lines.
  - The slice lines (numbers, english-spellings, long-vowels, katakana, katakana-names, width, compounds.tsv, cost_adjustments.tsv, tech_terms.tsv) match both reports. The not-exercised slices (release/greeting/casual phrases, vrchat.tsv, net_slang.tsv, emoji.tsv) are listed as dropped, as `not exercised (0 items)`.
  - special.rs, eval/everyday.tsv and eval/newwords.tsv each have a static reason.
  - N6: nothing is marked carried without a measured line.
- ✅ T009/AC3: The ledger shows `default_check.rs` passing: `test result: ok. 8 passed; 0 failed`. This covers order and format, zero-tolerance boundaries for each file, context taken from `== slices ==`, acceptance of the committed `x86_64-xsmall.txt`, mismatch and missing-line errors, and exit codes 0/1/2.
  - `cli.rs` (528dcab) accepts `--default-check`/`--baseline`/`--report` only together. Any other seen option is a usage error, exit 2, and the Verify step `--default-check "$p" --report "$m"` returned 2.
  - `default_check::run` only calls `std::fs::read_to_string` on the three paths. `main.rs` dispatches it before any model load.
  - `docs/evaluation.md` § `--default-check` documents the options, output lines, E2/E3 rules, exit codes and the three-file table.
- ✅ T009/IF1: The `--default-check` behaviour and `m008-default-check.txt` match AC1 and AC3 above.
- ✅ T009/IF2: `cli.rs` (528dcab) `MITSUME_ONLY` includes `--quality-threads`, which makes it a usage error with zenz. It is checked for `n >= 1` (line 446) and is in `args:` only when it is not 1 (line 592). The Mitsume report shows `quality threads: 1` and has no `--quality-threads` in `args:` (docs record `equal`).
- ✅ T009/IF3: Both reports record `--slices --ablation`, and the Mitsume report records `--adapter ime` in `args:`.
- ✅ T009/IF4: Both reports have `== slices ==`, then the context line, then the fifteen `slice <name>:` lines in the stated order.
- ✅ T009/IF5: The `== ablation ==` lines for `homophones`, `reselected`, `disagreement` and `unknown_word` are in the stated format in both reports.
- ✅ T009/IF6: `crates/fcitx5/src/config.rs:51` sets `MITSUME_THRESHOLD_NATS = 1.0` and `:59` sets `MITSUME_STRONG_NATS = 3.0`. Both equal the sweep's `chosen:` line.
- ✅ T009/IF7: `cli.rs` (528dcab):509 allows `--strong-nats` only with `Adapter::Ime`. The Mitsume report `args:` carries both thresholds.
- ✅ N4 (judgment, SC1): § 結果 states the worse numbers plainly.
  - Lines with a wrong commit: 72/328 (21.95%) against 50/328 (15.24%).
  - Judgments: 16157 against 14295.
  - The previous default's RSS of 1513 MiB is above the baseline's 757 MiB.
  - The carried homophone hold raises wrong-commit by 0.04 pt.
  - All four numbers match the report lines. The default-check prints every metric for all three files.

Warnings (non-blocking):
- E3 says "100 of 200", but the context line counts 89. That is the judged (typable) context-bearing items, as defined in `docs/evaluation.md:651`. Both converters use the same 89, so the comparison holds.
- No regression Verify of T009 is logged at T010's landing, although T010 changed `cli.rs`. T010's own recorded Verify ran `cargo test -p fluentim-eval`, which includes `default_check`, and it checked `verdict: pass`.

Contract violations (blocking):
- none

## T010 — IME と評価の既定を Mitsume に切り替え、既定の縮小の報告を残し、変わった harness とテストを理由つきで記録する: pass

- ✅ Identity: `git rev-parse 9368bc46^` is `2f9f73921029e7253aa39ff8bded25037759811b`, which equals the task `base`. Every changed path has the same blob at HEAD as at the landing.
- ✅ Changed paths: all 22 product paths in `git show --stat 9368bc4` are declared `files` (`crates/eval/src/main.rs` was not touched). The task-file hunks are `@@ -6,3 +6,3` (status, agent and base) and one Log append. The preconditions hold at the base: `verdict: pass` and `english_decided_boundary.rs` is present (T013 at 079d8ce).
- ✅ T010/AC1: The ledger 9368bc4 harness output (run on `.#fluentim` with no config.txt) ends with `ALL PASSED`.
  - Start-up: `ok start-up: exactly one Mitsume load line, from the addon output, with english.dat: True` and `ok start-up: no zenz model or system.dict line: []`.
  - Pending display (`ok pending display: …`) and edit mode pass on the default.
  - English + Space passes with expectations unchanged. The harness diff touches only the docstrings of `english_scenes`. Results: `ok English + Space (kyouhatest): the Japanese on the left flushed first, without letters: True` (finding `'今日はtest '`), `ok English + Space (KeyBoard): the commit ends with 'KeyBoard ': True`, and (L7) `ok English: one English piece, length only: [(None, None, None, 5)]`.
  - Scene (18) on the default is now `boundary_scene()`. All `candidate range: Right` and `candidate range: Left` checks pass: `'は' -> Right 'はあ' -> Left 'は'`, candidates rebuilt, first one selected, nothing committed. `cycle_scene()` runs only on the `sweet: ` repeat.
  - N5: each changed expectation in the diff of `dbus_harness.py`, `config_txt.rs`, `worker.rs`, `golden.rs`, `hold_sweep.rs`, `report_determinism.rs`, `cutoff_curves.rs` (including the new `--curves` usage error), `mitsume_judge.rs`, `slices.rs` and `sweep.rs` has a row in `docs/m008-mitsume.md` § N5 with old expected, new expected and reason. This includes (1), (1a), (1b) `DEFAULT_LINE`, (14) `Escape: nothing committed` (now counted from Ctrl+J on), `edit_commit()`, (10)/(10a)/(10b)/(10c), the input-log config, and (18), which cites `judge.rs:225` and quotes the owner ruling verbatim. (28)/(L7) are also recorded, as unchanged.
  - No check was weakened to "any commit". (14) still requires that Escape commit nothing.
- ✅ T010/AC2: The ledger 9368bc4 `cargo test --locked -p sweet-fcitx5 -p fluentim-eval` shows every `test result: ok`, with 0 failed. The chain went on to the harness and three `--compare` steps, each gated by `grep -qx 'compare: identical' || exit 1`, and finished with exit 0. `eval/baseline/m008-mitsume-reduced.txt` `args:` is `--engine mitsume --adapter ime --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 1.0 --strong-nats 3.0`.
- ✅ T010/AC3: The README says `converter = mitsume|sweet`（既定 `mitsume`…）, and `docs/evaluation.md` gives the `--engine` default as `mitsume`（`--adapter ime` と同じ）, with a new § M008 の既定の切り替え. `grep -c '区切りの違う候補\|範囲の違う候補'` on README.md and docs/walkthrough.md returns 0 and 0. README.md:21 and the walkthrough lines now say the boundary is changed with Left/Right.
- ✅ T010/IF1: `config.rs` `Settings::default()` has `converter: Converter::Mitsume` and thresholds `MITSUME_THRESHOLD_NATS` and `MITSUME_STRONG_NATS`. The test `config_txt.rs` `e7_defaults_are_the_measured_values` asserts this and passed.
- ✅ T010/IF2: In `cli.rs`, `EngineChoice` and `Adapter` both default to Mitsume/Ime. Zenz `canonical_args` now start with `--engine zenz`. `compare.rs` `rerun_options` adds `--engine zenz` when the recorded `args:` has no `--engine`. An explicit `--engine mitsume` without `--adapter` parses as M006, so legacy `args:` still mean the M006 adapter. `mitsume_judge.rs` asserts that the default args start with `--engine mitsume --adapter ime `. The three `--compare` checks passed.
- ✅ T010/IF3: The `m008-mitsume-reduced.txt` `--compare` reported `identical` (AC2).
- ✅ T010/IF4: `docs/m008-mitsume.md` § N5 has the T005 rows and the T010 rows (AC1).
- ✅ T010/IF5: T010 does not touch `crates/input`. T013 changes only a private `Seg` field and the body of `english_tail`, and no `pub` item in `crates/input/src/lib.rs`. With the default, `kyouhatest` + Space commits `今日はtest `, and (L7) has 5 chars.
- ✅ T010/IF6: `KEYS` has `"converter"` right before `"zenz_model"` (`config.rs:108-109`). `Converter`, `MITSUME_THRESHOLD_NATS` and the rest are re-exported at `lib.rs:73-76`. The default is now `mitsume`, as T010 was meant to change it. `converter_key_sits_right_before_zenz_model` passed.
- ✅ T010/IF7: `crates/fcitx5/src/lib.rs:208` prints `fluentim: {MITSUME_DIR} loaded from {} (threads: {threads}; english.dat: {})`, and `:215` prints `fluentim: {MITSUME_DIR} not found`. The harness start-up check matched the format.
- ✅ T010/IF8: The constants are 1.0 and 3.0, equal to the sweep's `chosen:` line (see T009/IF6).
- ✅ T010/IF9: With `--adapter ime`, `--strong-nats` is accepted, and the M006 adapter rejects it. `default_thresholds(Mitsume, Ime)` returns the `MITSUME_*` values, and the reduced report `args:` carries both thresholds.
- ✅ T010/IF10: `--default-check` is unchanged by T010 (`default_check.rs` blob is the same as at 528dcab). Its tests passed in this Verify, and `verdict: pass` was grep-checked first.

Warnings (non-blocking):
- The Approach asks that Mitsume reports print `--adapter` "even when defaulted". An explicit `--engine mitsume` without `--adapter` (the M006 adapter) still prints no `--adapter`, because that absence is how legacy `args:` encode M006 (T009/IF3). The default run prints `--adapter ime`. This passes as a reasonable reading, but the wording should be tightened.
- The engine.cpp warning and the ffi.rs doc changes are text only, as the contract requires.

Contract violations (blocking):
- none

## T013 — 入力側の english_tail が、打っている途中の綴りのために判定が入れた決定の区切りを英単語の探し始めに使わないようにし、kyouhatest + Space が左の日本語のあと test を流すことを Mitsume に依らないテストで確かめる: pass

- ✅ Identity: `git rev-parse 079d8ceb^` is `efdbc2976ad99aef5b20e3028244240d04dbf9f6`, which equals the task `base`. All changed paths have the same blob at HEAD as at the landing.
- ✅ Changed paths: `crates/input/src/lib.rs` and `crates/input/tests/english_decided_boundary.rs` (declared), plus the task file with `@@ -6,3 +6,3` frontmatter and a Log append. `support/mod.rs`, `english.rs`, `english_space.rs`, `crates/mitsume`, thresholds and the addon are untouched.
- ✅ T013/AC1: `english_decided_boundary.rs::boundary_decided_for_the_spelling_is_not_a_word_start` uses only `Mock` judges.
  - First a mock with nothing decided runs on `kyouhate`. Then a mock with `きょう`→`橋` SURE and `spell_first = ["hates"]`. The test asserts the preedit `橋hatest` and that `hates` was a spelled segment.
  - After Space it asserts `out == "橋はtest "`, `ends_with("test ")` and `!contains("hatest")`. So `は` stays Japanese and no keystroke is lost.
  - The fix adds `Seg::spelled_cut`, which is set when a judgment's ticket has a spelling that starts at the segment end. `english_tail` filters `s.decided && !s.spelled_cut`.
  - The ledger 079d8ce shows `boundary_decided_for_the_spelling_is_not_a_word_start ... ok` (2 passed).
  - The pre-fix failure is recorded in the Log: `left: "橋hatest "` vs `right: "橋はtest "`.
- ✅ T013/AC2: C5 is kept. The ledger 079d8ce `english_space` test `word_after_a_boundary_flushes_with_a_space ... ok` passed (10 passed), and `english_space.rs` is not in the diff. The full `cargo test --locked -p fluentim-input` shows every `test result: ok`, and no existing test file was edited.
- ✅ T013/AC3: The ledger 079d8ce Verify finished with exit 0 under `set -o pipefail` and a chain joined by `&&`. It covers the D-Bus harness `ALL PASSED` (including the `converter = mitsume` scenes (28)–(32) present at that base), both `--compare` steps gated by `grep -qx 'compare: identical' || exit 1`, and the dev sweep re-run, whose `cmp` matched `m008-mitsume-dev-sweep.txt`.
- ✅ T013/IF1: No `pub` signature in `crates/input/src/lib.rs` changed, and `english.rs` (`english_word`) is untouched. T010's harness (28)/(L7) results on the default are shown under T010/AC1.

Warnings (non-blocking):
- The landing records no regression Verify of earlier tasks, because no earlier M008 task declares `crates/input`. The task's own Verify re-ran the reproduction checks (`--compare` and the sweep).

Contract violations (blocking):
- none

## Intent coverage

### SC1 — The evaluation command's comparison on the same machine shows Mitsume as default with wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher than the previous default and the recorded baseline, with hold rate, keystrokes until flush, Mozc regression accuracy and resident memory reported.: pass
- ✅ The committed and reproduced `eval/baseline/m008-default-check.txt` shows:
  - wrong-commit 2.79% against previous 6.83% and baseline 6.88%: `yes`/`yes`
  - AJIMEE 90.76% against 73.37% and 73.37%: `yes`/`yes`
  - p95 13.98 ms against 59.95 ms and 65.96 ms: `yes`/`yes`
  - hold rate, keystrokes until flush, Mozc regression accuracy and peak RSS for all three reports
  - `verdict: pass`
- ✅ The evidence for each edge and prohibition:
  - E1: the owner-confirmed quiet session, back to back, recorded in the T009 Log. Both reports were committed before any deletion (T011 and T012 have not landed).
  - E2: integer-hundredths zero-tolerance comparison against both files, with the boundary tests passing.
  - N1: `unshare -rn`, and no input log was used.
  - N4: the worse metrics are stated (T009 section).

### SC2 — The evaluation command reports the conversion-context judgment's accuracy on the context-bearing evaluation items not lower than the previous default's, and lists every sweet-engine lattice extra and dropped table as carried by Mitsume or dropped with its measured effect.: pass
- ✅ The evidence:
  - E3: `context-bearing exact match: mitsume 77/89 (86.52%) vs previous 58/89 (65.17%): not lower: yes`.
  - E4 and N6: `docs/m008-mitsume.md` has all 23 carried or dropped lines. They cover the hold conditions, `strong_nats`, the lattice extras and every dropped table, and each line has an effect that the reviewer checked against the report's ablation or slice lines, or a static reason (T009/AC2).

### SC3 — In the fcitx5 IME installed from the Nix package, typing with the default configuration converts through Mitsume, and the D-Bus harness passes.: pass
- ✅ The ledger 9368bc4 harness on `.#fluentim` with no config.txt shows `ALL PASSED`. The start-up loads exactly one `mitsume-v1-nano loaded from <pkg>/share/fluentim/mitsume-v1-nano` line and no zenz model or system.dict line.
- ✅ The evidence for each edge and prohibition:
  - E5: the edit-mode and English + Space scenes, including `kyouhatest` and (L7) with expectations unchanged, pass on the default.
  - E6: `worker.rs` `e6_judge_calls_never_overlap_across_a_replace` and the repeat-identity tests passed; the replace direction is recorded in N5.
  - N2 (judgment): `git grep -nE 'open_keys|record_input|convert_live|set_history_items|set_user_lexicon|add_extra_dict|remove_extra_dict' HEAD -- crates/fcitx5 crates/mitsume/src` returns no matches, and `crates/mitsume/src/ime.rs:53-54` states that no history or user lexicon is fed.
  - N5 (judgment): every harness and test expectation changed by the converter switch, including (14) and (18), has a reasoned row in § N5. (28) and (L7) are recorded as unchanged.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye:
  - E3's "100 of 200" differs from the judged count 89 in the context line, though it is the same 89 for both converters.
  - No regression Verify of T009 is logged at T010's landing; T010's own Verify covered `default_check` tests and `verdict: pass`.
  - The wording that `--adapter` is printed "even when defaulted" should be tightened for the explicit `--engine mitsume` (M006) case.
