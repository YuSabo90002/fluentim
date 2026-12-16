# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: reconstructed product (verify sidecar at review base 6209727f050092e56066ed2442a31fdcf7659bab). T001 landing 3983dcac19dec1c497478652d5ed1cb491a7c19a has parent 2ab3d3833dc13559160757620e3762394569ebee = task `base`; T002 landing 3ea86c5ec587b4d47fa97fd486866a11368efead has parent e96851b186a99057626750a9c10e4c31553d55e3 = task `base`. Verify evidence = `.project/build/verify-ledger.jsonl` (both `result: pass`, exit 0) and each task's orchestrator Log entry; task Verify commands were not re-run.

## T001 — 自前のローマ字合成器（kana）と SCOWL だけの英単語判別（words・own_english）を fluentim-input に古いものと並べて書き、SCOWL の表を fluentim 側の 1 か所へバイト単位でそのまま移す（sweet-engine もそこを読む）: pass

- ✅ T001/AC1 — `git diff -M 2ab3d38 3983dca` shows `crates/{engine => input}/src/english_words.txt` similarity 100%; `git show 85b2180:crates/engine/src/english_words.txt | cmp - <(git show 3983dca:crates/input/src/english_words.txt)` is equal; `crates/engine/src/english_words.txt` absent at 3983dca; `crates/engine/src/english.rs:19` `include_str!("../../input/src/english_words.txt")`; `crates/engine/build.rs` reads `manifest.join("../input/src/english_words.txt")` with `cargo:rerun-if-changed=../input/src/english_words.txt`; `crates/input/src/words.rs` `include_str!("english_words.txt")`; README.md:175 and `assets/licenses/english-words.txt:1` changed only the path (one-line diffs, Atkinson copyright/permission untouched); `nix/package.nix:145` still installs `share/fluentim/licenses/english-words.txt` (file not in diff); no `scripts/` change (E9). Recorded Verify (nix build, check-nix-output, offline workspace tests, cmp, greps, `CHECK_PRIVACY_SCOPE=generated` privacy, check-provenance) passed, exit 0.
- ✅ T001/AC2 — `crates/input/src/kana.rs` defines `#[derive(Clone, Debug, Default)] pub struct Composer` with `new`/`push`/`push_str`/`flush`/`kana`/`pending` and `pub fn to_hiragana`; table is data (`ROWS`, `DOUBLED` 20 consonants, `AFTER_N` 19 without `y`); grep finds no `sweet_engine` in `kana.rs` or `tests/kana.rs`. `tests/old_new_parity.rs` `walk` asserts `kana()`/`pending()` equal after every key and after `flush` on clones, exhaustively over all 99,499 strings of length ≤3 over 46 keys plus length-5/4 tricky alphabets (incl. uppercase and full-width digits) and every SCOWL word; Log names no known difference; Verify ran these tests green.
- ✅ T001/AC3 — `words.rs` (`is_known_word` = binary search over SCOWL word lines; index in a `OnceLock`, module doc states "**no** bundled-reading exclusion") and `own_english.rs` (backend `OWN = Words { kana::to_hiragana, words::is_known_word, words::split_words }`) read no `.tsv` and no `sweet_engine`; `tests/words.rs` asserts `ime`/`ubuntu`/`api` unknown and `made`/`test` known; parity tests `classes_match_on_every_scowl_word` / `classes_match_on_mixed_runs` assert every difference is explained by a dropped-table spelling (Log: 1909 SCOWL words and 360/5947 mixed runs differ, all explained); Verify green.
- ✅ T001/AC4 — `fluentim_input::{classify, english_word}` now call `classify_with(&OLD, …)` / `english_word_with(&OLD, …)` with `OLD` = sweet-engine `read`/`is_known_word`/`split_words`; the added `to_ascii_lowercase()` before `read` is a no-op since old `read` (`english.rs:39-44`) already lowercases; `lib.rs` adds only the three `pub mod` lines, `InputMachine` still uses `sweet_engine::romaji::Composer`; `git diff --stat 2ab3d38 3983dca -- crates/input/tests` shows only the three new files (no existing test changed) and the workspace tests passed in the recorded Verify.
- ✅ T001/IF1 — `fluentim_input::kana` signatures match the contract (kana.rs); keys lowercased in `push`; corpus-stream equality proven by parity test and by T002's report (`reading differs 0`).
- ✅ T001/IF2 — `fluentim_input::words::{is_known_word, split_words}` with the contract's signatures; the known-span test in `split_words` uses only `index_word` (own SCOWL index).
- ✅ T001/IF3 — `fluentim_input::own_english::{classify, english_word}` return `WordClass` / `Option<(usize, WordClass)>` on the shared core, no `sweet_engine`.
- ✅ T001/IF4 — SCOWL path contract as checked under T001/AC1 (single copy, byte-identical to 85b2180, three readers at the stated paths).

Warnings (non-blocking):
- `kana.rs` `compose` follows the plan's behaviour rules, and its longest-leading-row search uses the same `char_indices().rev().filter(at > 0).find_map(...)` idiom as `crates/engine/src/romaji.rs:320-326`; the plan inlined that exact rule, the rest differs (BTreeMap range prefix test, no budget, separate digit-separator code), and `scripts/check-provenance.sh` passed. Not a copy finding, but worth a human eye for program SC1 provenance.
- `words.rs` exposes an extra `pub fn index_word` (test helper) beyond the interface contract; additive, harmless.

Contract violations (blocking):
- none — changed paths are all in `files` plus the task file; task-file changes are `status`/`agent`/`base` and appended Log only.

## T002 — 評価コマンドに古い合成器・判別と自前のものを並べて比べる等価の報告（--equality）を足し、4 つのコーパスの全打鍵列と 3 表の綴りで測った報告を古い import を外す前にコミットする（DOCS-AUDIT: pass

- ✅ T002/AC1 — recorded Verify ran `unshare -rn "$ev/bin/fluentim-eval" --equality` from the landed tree and `cmp` against `eval/baseline/composer-equality.txt` (equal), and the `total:` regex; file line 15: `total: round-trip differs 0, reading differs 0, class differs 5, start differs 1280, unexplained 0`; `== corpus differences ==` has 1260 lines, each with a `<table>:<spelling>` list (none `unexplained`), counts summing to 1285 = 5 + 1280; `by table: english.tsv 1236, tech_terms.tsv 381, vrchat.tsv 0, unexplained 0`; `keys.rs` not in the diff (`keys::round_trip` unchanged); `crates/eval/src/equality.rs:56` still imports `sweet_engine::romaji::Composer` (committed before the old imports go, E4); no network/log reading in `equality.rs` (N1).
- ✅ T002/AC2 — `== table spellings ==` (file lines 1278-1366): `english.tsv: spellings 287, class differs 25, start differs 18`, `tech_terms.tsv: spellings 189, class differs 18, start differs 17`, `vrchat.tsv: spellings 34, class differs 2, start differs 5`, each followed by its `<spelling>\t<keys>\told …\town …` lines, separate from corpus results.
- ✅ T002/AC3 — `== composer corner cases ==` lists `5.5`, `1,000`, `5.`, `5,`, full-width `５．５`/`１，０００`/`５。`, every `z` row (`z/ z. z, zh zj zk zl z- z[ z]`), `zz`/`zzh`/`zzz`/`zz.`, `n'`, `n1` etc. each after keys and after ` flush`, all `same`; T001's Log names no difference, so none is missing.
- ✅ T002/AC4 — `crates/eval/tests/equality.rs` has format/counts/explanation, determinism (1 vs 4 threads), spelling match, `equality_takes_only_data` and `usage_errors_exit_2` tests; recorded Verify ran `--test equality --test keystrokes` green, `--equality --subset full` exit 2, and `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` → `compare: identical`.
- ✅ T002/AC5 — `docs/evaluation.md`: usage line `fluentim-eval --equality [--data <dir>]`, new § M007 equality report naming `composer-equality.txt`; § 基準との比べ方 now says `runtime: own` か `runtime: mitsume` reports rerun (Mitsume with `--mitsume-assets`), only reports with neither line are refused (#7); § 基準 lists three groups incl. `mitsume-v1-nano-*` and the header-less `*-sweep.txt`/`*-versus.txt`/`composer-equality.txt` as non-reports (#8). Old sentence removed (Verify negative grep passed).
- ✅ T002/IF1 — consumes `fluentim_input::kana::Composer` with the T001 contract (as T001/IF1).
- ✅ T002/IF2 — consumes `fluentim_input::own_english::english_word` (as T001/IF3).
- ✅ T002/IF3 — report sections in contract order (lines 1, 8, 16, 1278, 1367); header has no commit/machine/timing line; corpora lines in order `ud-gsd train`, `ud-gsd dev`, `ud-gsd test`, `ita`, `ajimee`, `mozc` in the contract shape; `cli.rs` rejects any option but `--data` with `--equality` (exit 2), `main.rs` exits 0 when written, 1 on error.

Warnings (non-blocking):
- The explanation rule's reading-occurrence branch also lists weak short spellings (e.g. `tech_terms.tsv:C#`, `C++` → `c`); a check over the 1260 difference lines found none explained only by single-letter spellings, 696 explained only by ≤2-letter spellings (mostly `english.tsv:NG`, which is the old cut tail itself). Matches the planned rule; flagged for the owner's reading of the report.

Contract violations (blocking):
- none — changed paths are all in `files` plus the task file; task-file changes are `status`/`agent`/`base` and appended Log only.

## Intent coverage

### SC1 — The committed equality report from the evaluation command shows the own composer's readings identical to the old composer's over every keystroke stream of the four corpora, and English/Japanese classes identical except the listed words that came only from the dropped `english.tsv`, `tech_terms.tsv` and `vrchat.tsv`, with the count per table.: pass
- ✅ `eval/baseline/composer-equality.txt` (reproduced byte for byte by the recorded T002 Verify under `unshare -rn`): `total: round-trip differs 0, reading differs 0, class differs 5, start differs 1280, unexplained 0`; every difference listed with its explaining table spelling and `by table` counts. E1: readings compared line-final (`kana()` after keys and `flush`, header line 5). E2: class and start both compared (`class differs` / `start differs`). E3: `== table spellings ==` section per table. E4: one process with both composers, old round trip decides line set, committed while `fluentim-eval` imports sweet-engine. E5: corner-case section all `same`, no known difference omitted. N1: offline under `unshare -rn`, reads only pinned data dir.

### SC4 — The SCOWL notice stays installed, and workspace tests, the Nix output, privacy and provenance checks pass.: pass
- ✅ T001 recorded Verify: `nix build .#fluentim`, `scripts/check-nix-output.sh`, offline `cargo test --workspace`, `CHECK_PRIVACY_SCOPE=generated` privacy (`check-privacy: すべて ok`) and `scripts/check-provenance.sh` all passed, exit 0; `nix/package.nix:145` install line unchanged. N2: list moved byte-identical (cmp vs 85b2180) with header attribution intact. E9: no new check added to `scripts/` (not in diff); installed-notice proof is left to the final reviewer per ruling.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: kana.rs longest-row search idiom resembles romaji.rs (plan-dictated rule; provenance check passed); report explanation rule admits short spellings (NG, C#) as explanations.
