# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Repository: /home/yuta/Documents/fluentim
Review base: 5d0f0f99d90e0a41f7d7a51219c2b1f23b47eaff
Inspection mode: reconstructed product (verify sidecar at the review base; `git diff` from each task base to its landing; each landing's parent equals the task file's recorded base: b16a8fb8 parent = a7bfd30c, 66da0cfc parent = e5d0e064). Verify evidence: orchestrator isolated Verify Log entries plus .project/build/verify-ledger.jsonl (both rows `result: pass`, commit = landing, execution.base = task base). No Verify command was re-run.
Context: re-review after INTENT correction C1 (peak resident memory moved into the measured section with latency; SC1, SC3, E3, E7 revised). Judged fresh against the corrected INTENT.md.

## T001 — 評価クレートの土台を作る — 評価データの固定取得、UD GSD の読みの復元、ローマ字の打鍵の生成と往復検査、手で確かめた標本、オフラインの評価コマンド（header と data）: pass

- ✅ T001/AC1 — ledger row commit b16a8fb841a275ac3b8ab577ff3507ab77d56509 `result: pass`; Verify is one `&&` chain that greps `^ud-gsd test excluded: [0-9]+$`, `^keystroke lines: [1-9][0-9]*, round-trip failures: 0$`, and requires the printed `reading sample: a/n` to equal `# agreement: a/n` in eval/ud-gsd-reading-sample.tsv, all under `unshare -rn` with `--subset smoke --latency-passes 0`; coder Log records `keystroke lines: 5192, round-trip failures: 0`, `reading sample: 48/50 agree (96.00%)` = `# agreement: 48/50 (96.00%)` (sample header line 8).
- ✅ T001/AC2 — crates/eval/tests/keystrokes.rs has one test per E5 case (katakana_becomes_hiragana, long_vowel_mark_is_kept, half_width_forms_are_widened, n_before_a_vowel_is_nn, n_before_y_is_nn, small_tsu_doubles_the_next_consonant, punctuation, whole-line round-trip), each composing through `sweet_engine::romaji::Composer` (keystrokes.rs:11-24); Verify ran `--test keystrokes` (13/13 per Log) and passed.
- ✅ T001/AC3 — crates/eval/tests/reading_rebuild.rs pins kana orth (:42), lForm (:48), lForm stem + okurigana (:54), pron cross-check accept/reject (:64, :72), and whole-sentence exclusion counted by reason on self-written fixtures (:95-122); passed in Verify.
- ✅ T001/AC4 — header carries `seed:`/`subset:` (Verify greps `^seed: [0-9]+$`); two `unshare -rn` runs `cmp` equal; nix/eval-data.nix pins UD GSD rev 33e7310b + hash, AJIMEE 401666cd + sha256 e9eb668f…, Mozc 2b9916de + hash, ITA 994844bc + hash (nix/eval-data.nix:16-47); runs had no network (N1).
- ✅ T001/AC5 — sample file carries source, commit and CC BY-SA 4.0 notice with changes made (tsv lines 2-3, N4 for this file); allowlist row grep passed; check-privacy-test.sh and check-privacy.sh (generated scope, per the orchestrator's recorded plan repair; strict run is in PLAN.md project Verify) printed `すべて ok`; no `*.jsonl` added (diff --stat).
- ✅ T001/AC6 — diff --stat a7bfd30c..b16a8fb8: 25 product paths, all in `files`, plus the task file (only status/agent/base and appended Log); nothing under crates/engine, zenz, rule, input, fcitx5, cli or nix/package.nix; Verify's `test ! -e .#fluentim/bin` passed.
- ✅ T001/IF1 — crates/eval/src/cli.rs parses every contract option with the stated defaults (ledger header `args: --model xsmall --subset smoke --seed 20261211 --threads 8 --latency-passes 0`); crates/eval/src/main.rs exits 2 on a usage error and 1 on a runtime error, each with one stderr line, and writes only the report to stdout. `--compare` behaviour is T003's deliverable (PLAN.md wave 2).
- ✅ T001/IF2 — ledger stdout of the T001 run: `== header ==` with tool, commit, machine, isa, feature path, emulation, model, seed, subset, args in contract order, then `== data ==`; no path or timestamp; rates as `96.00%`. Later sections (and where peak resident memory sits, now governed by C1) are T003's.
- ✅ T001/IF3 — ledger stdout data lines `ud-gsd {train,dev,test} sentences/excluded: n`, `keystroke lines: 5192, round-trip failures: 0`, `reading sample: 48/50 agree (96.00%)` match the fixed prefixes.
- ✅ T001/IF4 — crates/eval/src/corpus/mod.rs:15-23 defines `TokenSpan`/`TypedLine` with the contract fields; keystrokes.rs `a_whole_line_round_trips_with_token_ends` pins ascending ends, last equal to full lengths, printable-ASCII keys round-tripping.
- ✅ T001/IF5 — crates/eval/src/corpus/mod.rs:57 `typing_lines(data, subset, seed)`; T002 ledger shows `corpus: ud-gsd test, lines: 60` for reduced.
- ✅ T001/IF6 — crates/eval/src/subset.rs:8-21 `pub const` sizes (60/50/100, smoke 10/5/10/10), `Subset` (:24), `Corpus` (:50), `pick` (:129).
- ✅ T001/IF7 — crates/eval/src/corpus/ajimee.rs `load`/`AjimeeItem`; ledger `ajimee items: 200, typable readings: 184`.
- ✅ T001/IF8 — crates/eval/src/corpus/mozc.rs `load`/`MozcRow`; ledger `mozc oss rows: 500`, `mozc regression rows: 183` (oss first).
- ✅ T001/IF9 — nix/eval-data.nix:50-62 lays out ud-gsd/ja_gsd-ud-{train,dev,test}.conllu, ajimee/evaluation_items.json, mozc/{oss,regression}.tsv, ita/*_transcript_ruby_utf8.txt, each with its licence file (AJIMEE has no LICENSE at the pinned commit; its README stating CC BY-SA 3.0 is installed).
- ✅ T001/IF10 — nix/eval.nix builds `bin/fluentim-eval`; flake.nix:19-31 exposes `packages.eval-data`, `packages.eval`, `apps.eval`; Verify built and ran `.#eval`.
- ✅ T001/IF11 — `eval-aarch64` is owned by T004 (PLAN.md dependency note: T004 "adds the `eval-aarch64` output beside T001's `eval`"; T004 Approach and AC1); not a T001 deliverable.
- ✅ T001/IF12 — crates/eval/src/machine.rs:35-40 reads `FLUENTIM_EVAL_EMULATION` (unset or empty → `none`); machine.rs:45 bakes `FLUENTIM_EVAL_COMMIT`, set from `self.rev or self.dirtyRev or "unknown"` (flake.nix:23); ledger `commit: a7bfd30…-dirty` in the dirty sidecar.

Warnings (non-blocking):
- The task Interface contract's report-format text (shared with T002/T003) still lists a separate `memory` section before `latency` and defines the comparable part as everything up to `== latency ==`; under C1 peak resident memory belongs to the measured section. Wave 1 prints no memory section (git grep of `memory|rss|resident` in crates/eval at 66da0cfc: no hit), so nothing landed contradicts C1; T003 must follow C1.

Contract violations (blocking):
- none

## T002 — InputMachine と今のエンジンを打鍵ごとに同期で判定して再生し、誤確定率・保留率・確定までの打鍵数を決まった形で出す: pass

- ✅ T002/AC1 — ledger row commit 66da0cfcd7c91d7eb51e99e729316d5369ff05df `result: pass`; Verify greps `^keystrokes: [1-9][0-9]*, judgments: [1-9][0-9]*, dropped: 0$`, the wrong-commit/hold-rate `%` lines with 2 decimals and the keystrokes-until-flush line with 3 decimals on a `--subset reduced --latency-passes 0` run under `unshare -rn`; Log: keystrokes 3902, judgments 2240, dropped 0, wrong-commit 6.90%, hold 74.03%. crates/eval/src/replay.rs:47-74 judges on the calling thread after each key with `judge.judge_spelled(&ticket.request(), &ticket.spellings)` and `apply_judgment` (E3 quality path synchronous).
- ✅ T002/AC2 — Verify `cmp "$t/1.txt" "$t/2.txt"` passed on the reduced run.
- ✅ T002/AC3 — crates/eval/tests/replay.rs pins the driver on a mock judge (:32, :55), wrong commit counted once per line (:94, :129), hold rate and keystrokes until flush on a hand-computed line (:65), fixed decimals (:180); `cargo test -p fluentim-eval` passed in Verify (replay 8/8).
- ✅ T002/AC4 — diff --stat e5d0e064..66da0cfc: 8 product paths all in `files` plus the task file (status/agent/base and appended Log only); crates/eval/src/lib.rs takes `sweet_fcitx5::Settings::default().input` and `Model::dir()` delegates to `sweet_fcitx5::ZenzModel::dir_name()`; no engine/input/rule/fcitx5/nix change (N3).
- ✅ T002/IF1 — CLI shape unchanged by T002 (cli.rs only swaps `Model::dir` to delegate to `sweet_fcitx5::ZenzModel::dir_name`); ledger `args: --model xsmall --subset reduced --seed 20261211 --threads 8 --latency-passes 0`.
- ✅ T002/IF2 — ledger stdout of the T002 run: sections `header`, `data`, `typing` in contract order; no path or timestamp.
- ✅ T002/IF3 — typing lines use the contract prefixes exactly (all four Verify greps passed); extra lines (`corpus:`, `implicit flushes:`, `lines with a wrong commit:`, `tokens flushed on a gold prefix:`) are additive.
- ✅ T002/IF4 — `TypedLine`/`TokenSpan` consumed unchanged (crates/eval/src/typing.rs uses `tokens[].gold_end/key_end`).
- ✅ T002/IF5 — `typing_lines` used as contracted in lib.rs `typing_section`; ledger `corpus: ud-gsd test, lines: 60`.

Warnings (non-blocking):
- none

Contract violations (blocking):
- none

## Intent coverage

### SC2 — The evaluation command's report states how many UD GSD sentences were excluded by the reading-rebuild check, every replayed keystroke line round-trips through the composer, and a committed hand-checked sample of rebuilt readings records its agreement rate.: pass
- ✅ T001 isolated Verify (ledger pass at b16a8fb8) required `ud-gsd test excluded: <n>` (train/dev too, lib.rs data section), `keystroke lines: 5192, round-trip failures: 0` and `reading sample: 48/50 agree (96.00%)` matching the committed `# agreement: 48/50 (96.00%)`. E4 (criterion SC2): reading_rebuild.rs:122 shows excluded sentences counted by reason and never replayed. E5 (held-out): keystrokes.rs ran green in the same Verify, one test per ruled case with composer round-trip. N5 dismissed. Nothing in SC2's scope prints memory, so C1 does not touch it.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T001/T002 Interface contract report-format text and PLAN.md Surface contract `success` state still name a separate `== memory ==` section and "same bytes up to `== latency ==`", while PLAN walkthrough step 3 and C1 put peak resident memory only in `== latency ==`; reconcile before T003 lands (no wave-1 code prints memory).
