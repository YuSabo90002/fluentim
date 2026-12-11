# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Repo root: /home/yuta/Documents/fluentim
Review base: 1a189dc128da9fcf800012571253a84c350df6e5
Inspection mode: immutable patch — the supplied sidecar is the combined checkout at the review base. Identity: (a) `git rev-parse b16a8fb^` = `a7bfd30ccac2012d25b2385c457f16f1deed7c37` = T001 `base`; `git rev-parse 66da0cf^` = `e5d0e064f9e3655ebb7c7eed0819e0326fea18ec` = T002 `base`. (b) `git diff 66da0cf 1a189dc` and `git diff b16a8fb e5d0e06` change only `.project/build/verify-ledger.jsonl`, so every T002 file in the sidecar equals its landing blob; T001 files judged from the sidecar (`keys.rs`, `reading.rs`, `corpus/*.rs`, `machine.rs`, `main.rs`, `subset.rs`, tests, sample TSV, nix files) are not touched by T002 (`git diff --stat e5d0e06 66da0cf`) and equal their T001 landing blobs. Verify evidence: the orchestrator's isolated runs in `.project/build/verify-ledger.jsonl` (T001 commit b16a8fb, exit 0; T002 commit 66da0cf, exit 0), full stdout read from the ledger.

## T001 — 評価クレートの土台を作る — 評価データの固定取得、UD GSD の読みの復元、ローマ字の打鍵の生成と往復検査、手で確かめた標本、オフラインの評価コマンド（header と data）: pass

- ✅ T001/AC1 — ledger stdout (isolated T001 run under `unshare -rn`, `--subset smoke --latency-passes 0`) prints `== header ==`, `== data ==`, `ud-gsd train excluded: 3078`, `ud-gsd dev excluded: 223`, `ud-gsd test excluded: 215`, `keystroke lines: 5192, round-trip failures: 0`, `reading sample: 48/50 agree (96.00%)`; `eval/ud-gsd-reading-sample.tsv:8` is `# agreement: 48/50 (96.00%)`, and the Verify `grep -Eq "^# agreement: $a "` step passed.
- ✅ T001/AC2 — `crates/eval/tests/keystrokes.rs` has one test per E5 case (`katakana_becomes_hiragana`, `long_vowel_mark_is_kept`, `half_width_forms_are_widened`, `n_before_a_vowel_is_nn`, `n_before_y_is_nn`, `small_tsu_doubles_the_next_consonant`, `punctuation_is_typed_as_the_composer_maps_it`, plus combined kana, ん before n/end, っ without consonant, untypable, whole-line token ends); every case goes through `typed()` (`keystrokes.rs:23-29`), which asserts the round trip through `sweet_engine::romaji::Composer` (`push` per key, `flush`, `kana()`). Ledger: `test result: ok. 13 passed`.
- ✅ T001/AC3 — `crates/eval/tests/reading_rebuild.rs`: kana orth (`:42`), lForm (`:48`), lForm stem + okurigana incl. lemma fallback (`:54`), pron cross-check accept/reject (`:64`, `:72`); `excluded_sentences_are_counted_by_reason_and_never_replayed` (`:122`) excludes whole sentences for missing reading, non-kana forms (digits, latin, symbol), pron mismatch and an untypable kana, counts each under its reason, and keeps only `ok-1`/`ok-2`. Fixture lines are self-written (猫が走った etc.), not corpus text. Ledger: `8 passed`.
- ✅ T001/AC4 — header prints `seed: 20261211` and `subset: smoke`; Verify `cmp` of two `unshare -rn` runs passed; `nix/eval-data.nix` pins UD GSD `33e7310b…`, AJIMEE `401666cd…` with sha256 `e9eb668f…` (equals SYNTHESIS pin), Mozc `2b9916de…`, ITA `994844bc…`, each with a hash; the command opens only read paths (`std::fs::read_to_string` in `machine.rs:5`, `sample.rs:88`, `corpus/*.rs`), no network API.
- ✅ T001/AC5 — sample TSV header lines 2-3 name UD Japanese GSD, the commit, URL and CC BY-SA 4.0 with the change made; `scripts/privacy-tsv-allowlist.tsv` has its own `eval/ud-gsd-reading-sample.tsv` row and the header comment was corrected; ledger shows check-privacy-test all `ok` and check-privacy `すべて ok` (generated scope, per the documented a7bfd30 repair); the reviewer additionally ran strict `nix develop -c bash scripts/check-privacy.sh` in the clean review sidecar at 1a189dc: `ok tree: git status --porcelain は空` … `すべて ok`; `git diff --stat a7bfd30 b16a8fb` adds no `*.jsonl`.
- ✅ T001/AC6 — `git diff --stat a7bfd30 b16a8fb` lists only declared `files` plus the task file (status/agent/base fields and appended Log only); Verify `test ! -e "$(nix build .#fluentim …)/bin"` passed; `flake.nix` diff only adds `eval-data`, `eval` and `apps.eval`.
- ✅ T001/IF1 — `cli.rs` parses every contract option with the stated defaults (header `args: --model xsmall --subset smoke --seed 20261211 --threads 8 --latency-passes 0`); `main.rs` exits 2 on usage errors and 1 on runtime errors with one stderr line. `--compare` behaviour is delivered by T003 (`crates/eval/src/compare.rs`, T003 files) per PLAN.md wave 2.
- ✅ T001/IF2 — ledger header has tool, commit, machine, isa, feature path, emulation, model, seed, subset, args in contract order; no path or timestamp in the report; rates printed `96.00%`.
- ✅ T001/IF3 — data lines `ud-gsd {train,dev,test} sentences/excluded`, `keystroke lines: …, round-trip failures: …`, `reading sample: …` match the fixed prefixes (ledger stdout).
- ✅ T001/IF4 — `TypedLine`/`TokenSpan` shape pinned by `a_whole_line_round_trips_with_token_ends` (`keystrokes.rs` last test: ascending byte ends, last equal to full lengths, keys printable ASCII).
- ✅ T001/IF5 — `corpus/mod.rs:57` `typing_lines`: Smoke = first 10 ITA recitation lines, Full/Reduced = UD GSD test non-excluded via `subset::pick`, corpus order.
- ✅ T001/IF6 — `subset.rs:8-21` `pub const` sizes (60/50/100; smoke 10/5/10/10), `Subset`, `Corpus`, `pick` at `subset.rs:129`.
- ✅ T001/IF7 — `corpus/ajimee.rs` `load`/`AjimeeItem { index, context, reading (hiragana via keys::normalize), expected }`; ledger `ajimee items: 200`.
- ✅ T001/IF8 — `corpus/mozc.rs:10,43` `MozcRow`/`load`; ledger `mozc oss rows: 500`, `mozc regression rows: 183`.
- ✅ T001/IF9 — `nix/eval-data.nix` lays out `ud-gsd/ja_gsd-ud-{train,dev,test}.conllu`, `ajimee/evaluation_items.json`, `mozc/{oss,regression}.tsv`, `ita/*_transcript_ruby_utf8.txt` with LICENSE.txt / README.md (AJIMEE has no LICENSE file; README states CC BY-SA 3.0) / LICENSE / LICENCE.txt beside each.
- ✅ T001/IF10 — `nix/eval.nix` builds `bin/fluentim-eval`; `flake.nix` exposes `packages.eval` and `apps.eval`; Verify built and ran `.#eval`.
- ✅ T001/IF11 — `eval-aarch64` is the shared contract's wave-2 output owned by T004 (PLAN.md dependency note: "T004 … adds the `eval-aarch64` output beside T001's `eval`"; T004 files `nix/eval.nix`, `flake.nix`); not a T001 deliverable.
- ✅ T001/IF12 — `machine.rs:37` reads `FLUENTIM_EVAL_EMULATION` (unset → `none`); `machine.rs:45` and `flake.nix` `rev = self.rev or self.dirtyRev or "unknown"` bake the commit (ledger `commit: a7bfd30…-dirty` in the dirty sidecar).

Warnings (non-blocking):
- `Exclusion::NonKanaReading` (`reading.rs:311`) is not exercised by a fixture (`reading_rebuild.rs:133` asserts 0); the AC's non-kana cases are covered by the digits/latin/symbol exclusions, so the criterion holds, but the defensive branch itself is untested.
- The hand-checked `checked` column was written by the coder agent, as the owner ruling of 2026-12-11 allows; the owner spot-check before shipping is still pending.
- AC5's wording says strict check-privacy; task Verify ran the generated scope per the documented plan-defect repair (a7bfd30). Strict mode passed in this review sidecar and remains in PLAN.md Project verify.

Contract violations (blocking):
- none

## T002 — InputMachine と今のエンジンを打鍵ごとに同期で判定して再生し、誤確定率・保留率・確定までの打鍵数を決まった形で出す: pass

- ✅ T002/AC1 — ledger stdout of the isolated T002 run (`unshare -rn … --subset reduced --latency-passes 0`): `== typing ==`, `keystrokes: 3902, judgments: 2240, dropped: 0`, `wrong-commit rate: 6.90%`, `hold rate: 74.03%`, `keystrokes until flush: mean 32.457, p50 31.000, p95 50.000`; `replay.rs:47-60` judges each ticket on the calling thread with `judge.judge_spelled(&ticket.request(), &ticket.spellings)` then `apply_judgment`, after every `Key::Char` (`replay.rs:66-71`); no thread/worker in `crates/eval/src`.
- ✅ T002/AC2 — Verify `cmp "$t/1.txt" "$t/2.txt"` passed (exit 0); totals are integers, `fixed3`/`report::pct` use integer arithmetic (`typing.rs`), no `HashMap` in `crates/eval/src`.
- ✅ T002/AC3 — `crates/eval/tests/replay.rs` with mock `TableJudge` (`tests/support/mod.rs`): judgment per ticket with IME request shape and none dropped, no judgment without reading, hold rate and keystrokes until flush on a hand-computed line, wrong flush counted once per line, wrong flush after a right one, TypedLine keys round trip; ledger `8 passed`.
- ✅ T002/AC4 — `git diff --stat e5d0e06 66da0cf` lists only declared files plus the task file (status/agent/base and appended Log); `lib.rs` typing section uses `sweet_fcitx5::Settings::default().input`, `cli.rs` `Model::dir()` delegates to `ZenzModel::dir_name()`, `load_engine` = `Engine::load(dict, dir, EngineOptions::default())` as `crates/fcitx5/src/lib.rs` `load_model`.
- ✅ T002/IF1 — CLI unchanged in shape; `args:` line identical form in the T002 run.
- ✅ T002/IF2 — section order `header`, `data`, `typing` in the ledger stdout; no path or timestamp.
- ✅ T002/IF3 — typing lines use the contract prefixes exactly (Verify greps for all four passed); extra lines (`corpus:`, `implicit flushes:`, `lines with a wrong commit:`, `tokens flushed on a gold prefix:`) are additive.
- ✅ T002/IF4 — `TypedLine`/`TokenSpan` consumed unchanged (`typing.rs` uses `tokens[].gold_end/key_end`).
- ✅ T002/IF5 — `typing_lines` used as contracted (`lib.rs` `typing_section`); reduced run shows `corpus: ud-gsd test, lines: 60`.

Warnings (non-blocking):
- `keystrokes until flush` mean 32.457 with hold rate 74.03% reflects the current engine holding most text until Enter; measurement, not a defect.

Contract violations (blocking):
- none

## Intent coverage

### SC2 — The evaluation command's report states how many UD GSD sentences were excluded by the reading-rebuild check, every replayed keystroke line round-trips through the composer, and a committed hand-checked sample of rebuilt readings records its agreement rate.: pass
- ✅ T001 isolated run (ledger stdout, networking disabled): `ud-gsd test excluded: 215` with per-reason lines (missing-reading 1, digits 94, latin 37, symbol 29, pron-mismatch 54), train 3078, dev 223; `keystroke lines: 5192, round-trip failures: 0` over UD GSD all splits, ITA and typable AJIMEE; committed `eval/ud-gsd-reading-sample.tsv` records `# agreement: 48/50 (96.00%)` and the command recomputes `reading sample: 48/50 agree (96.00%)`; `reading_sample.rs` (`--ignored`, real data) passed 2/2, proving the `rebuilt` column and agreement line equal the current rebuild.
- ✅ E4 (criterion SC2): whole-sentence exclusion counted by reason — `reading_rebuild.rs:122` (ledger ok) and `lib.rs` data section printing `excluded by` lines; excluded sentences never become `TypedLine`s (`ids == ["ok-1","ok-2"]`).
- ✅ E5 (held-out): `crates/eval/tests/keystrokes.rs` recorded output `test result: ok. 13 passed` (ledger, T001 run), each case asserting the Composer round trip.
- ✅ N5 dismissed; no judgment prohibition attaches to SC2.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: owner spot-check of `eval/ud-gsd-reading-sample.tsv` before shipping (owner ruling); `NonKanaReading` exclusion branch has no fixture. Checks requested by the brief: no code copied from `crates/cli` (`ajimee.rs` structurally different; only two generic shared lines with `crates/cli`/`romaji.rs`: a derive and a digit test), `keys.rs` independent of `display_romaji` (different tables, `nn` vs `n'`, `xtu` vs `xtsu`); N3 — neither diff touches `crates/engine`, `crates/zenz`, `crates/rule`, `crates/input`, `crates/fcitx5`, `crates/dictc`, `crates/cli` or `nix/package.nix`; privacy — no network API, no file write, `serde_json` used only in `crates/eval/src/corpus/ajimee.rs`.
