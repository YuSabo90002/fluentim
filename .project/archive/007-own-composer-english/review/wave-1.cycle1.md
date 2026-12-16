# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: immutable patch (re-review after build recovery; supplied sidecar at review base 51745b4afcea05f636d403f78ff822ad8bf8d62a). Identity: T001 landing 3983dcac19dec1c497478652d5ed1cb491a7c19a has parent 2ab3d3833dc13559160757620e3762394569ebee = task `base`; T002 landing 3ea86c5ec587b4d47fa97fd486866a11368efead has parent e96851b186a99057626750a9c10e4c31553d55e3 = task `base`; every non-`.project` file changed by either landing has the same blob at 51745b4 as at its landing commit (blob-by-blob check, zero mismatches; `git diff --stat 3ea86c5 51745b4` over the wave's paths is empty), so wave 1's product is unchanged by the recovery. Verify evidence = `.project/build/verify-ledger.jsonl` (T001 commit 3983dca and T002 commit 3ea86c5, both `result: pass`, exit 0) plus each task's landing Log entry; task Verify commands were not re-run. Judged afresh against the current INTENT.md (C13/C14: SC3 and N3 changed; neither is owned by a wave-1 task). Prior pre-correction review consulted read-only at `.project/plan/build-recovery-7d71b107181e8b26b484013b906c6041e9702a92/review/wave-1.cycle1.md`.

## T001 — 自前のローマ字合成器（kana）と SCOWL だけの英単語判別（words・own_english）を fluentim-input に古いものと並べて書き、SCOWL の表を fluentim 側の 1 か所へバイト単位でそのまま移す（sweet-engine もそこを読む）: pass

- ✅ T001/AC1 — `git diff --name-status 2ab3d38 3983dca` shows `R100 crates/engine/src/english_words.txt -> crates/input/src/english_words.txt`; `git show 85b2180:crates/engine/src/english_words.txt | cmp - crates/input/src/english_words.txt` equal; `crates/engine/src/english_words.txt` absent; `crates/engine/src/english.rs:19` `include_str!("../../input/src/english_words.txt")`; `crates/engine/build.rs:23-24` reads and reruns on `../input/src/english_words.txt`; README.md and `assets/licenses/english-words.txt` change only the path (Atkinson copyright/permission untouched); `nix/package.nix:145` still installs `share/fluentim/licenses/english-words.txt`. Recorded Verify (nix build, check-nix-output, offline workspace tests, cmp, `CHECK_PRIVACY_SCOPE=generated` privacy `すべて ok`, check-provenance) passed, exit 0.
- ✅ T001/AC2 — `crates/input/src/kana.rs` defines `Composer` (`new`/`push`/`push_str`/`flush`/`kana`/`pending`) and `to_hiragana`; table held as data; grep finds no `sweet_engine` in `kana.rs` or `tests/kana.rs`; `tests/old_new_parity.rs` asserts `kana()`/`pending()` equal after every key and after `flush` over its exhaustive bound; Log names no known difference; recorded Verify ran these tests green.
- ✅ T001/AC3 — `words.rs` and `own_english.rs` read only the SCOWL list (no `.tsv`, no `sweet_engine`; grep clean), module doc states no bundled-reading exclusion; `tests/words.rs` asserts `ime`/`ubuntu`/`api` unknown and `made`/`test` known; parity tests assert every class difference on SCOWL words and mixed runs is explained by a dropped-table spelling; Verify green.
- ✅ T001/AC4 — `fluentim_input::{classify, english_word}` still run on the old sweet-engine path (`OLD` backend); `lib.rs` adds only `pub mod` lines; `InputMachine` still uses `sweet_engine::romaji::Composer`; the only test files added are the three new ones (no existing `crates/input/tests/*.rs` changed) and the workspace tests passed in the recorded Verify.
- ✅ T001/IF1 — `fluentim_input::kana` signatures match the contract; line-final equality on every corpus stream confirmed by T002's report (`reading differs 0`).
- ✅ T001/IF2 — `fluentim_input::words::{is_known_word, split_words}` with the contract's signatures over the own SCOWL index.
- ✅ T001/IF3 — `fluentim_input::own_english::{classify, english_word}` return the contract types with no `sweet_engine`.
- ✅ T001/IF4 — SCOWL path contract as checked under T001/AC1 (single copy, byte-identical to 85b2180, three readers at the stated paths).

Warnings (non-blocking):
- `kana.rs` longest-leading-row search uses the same iterator idiom as `crates/engine/src/romaji.rs:320-326`; the plan inlined that exact rule, the rest of the code differs and `scripts/check-provenance.sh` passed. Not a copy finding; worth a human eye for program provenance.
- `words.rs` exposes an extra `pub fn index_word` beyond the interface contract; additive.

Contract violations (blocking):
- none — changed paths are all in `files` plus the task file; task-file changes are orchestrator fields and appended Log only.

## T002 — 評価コマンドに古い合成器・判別と自前のものを並べて比べる等価の報告（--equality）を足し、4 つのコーパスの全打鍵列と 3 表の綴りで測った報告を古い import を外す前にコミットする（DOCS-AUDIT: pass

- ✅ T002/AC1 — recorded Verify ran `unshare -rn "$ev/bin/fluentim-eval" --equality` from the landed tree and `cmp` against `eval/baseline/composer-equality.txt` (equal); line 15 `total: round-trip differs 0, reading differs 0, class differs 5, start differs 1280, unexplained 0`; line 17 `by table: english.tsv 1236, tech_terms.tsv 381, vrchat.tsv 0, unexplained 0`; `equality.rs` imports sweet-engine's composer (report committed before the old imports go, E4); no network or input-log reading (N1).
- ✅ T002/AC2 — `== table spellings ==` (line 1278): `english.tsv: spellings 287, class differs 25, start differs 18`, `tech_terms.tsv: spellings 189, class differs 18, start differs 17`, `vrchat.tsv: spellings 34, class differs 2, start differs 5`, each followed by its spelling lines (e.g. `GitHub old English@0 own English@5`, `IME old Both@0 own none`), separate from corpus results.
- ✅ T002/AC3 — `== composer corner cases ==` (line 1367) lists `5.5`, `1,000`, `5.`, `5,`, full-width `５．５`/`１，０００`/`５。`, the `z` rows, each after keys and after ` flush`, all `same`; T001's Log names no difference.
- ✅ T002/AC4 — recorded Verify ran `--test equality --test keystrokes` green, `--equality --subset full` exit 2, and `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` → `compare: identical`.
- ✅ T002/AC5 — `docs/evaluation.md:177` says `runtime: own` か `runtime: mitsume` reports rerun with `--mitsume-assets` and only reports with neither line are refused (#7); lines 231-233 list the `mitsume-v1-nano-` group and the header-less `*-sweep.txt`/`*-versus.txt`/`composer-equality.txt` as non-reports (#8); `--equality` documented with its committed file.
- ✅ T002/IF1 — consumes `fluentim_input::kana::Composer` with the T001 contract.
- ✅ T002/IF2 — consumes `fluentim_input::own_english::english_word` per T001/IF3.
- ✅ T002/IF3 — report sections in contract order (lines 1, 8, 16, 1278, 1367); `--equality` accepts only `--data` (others exit 2 per recorded Verify).

Warnings (non-blocking):
- The explanation rule's reading-occurrence branch admits short spellings (e.g. `english.tsv:NG`, `tech_terms.tsv:C#`) as explanations; matches the planned rule. Since C13 now makes this report the list of SC3's excepted spellings, the owner should read the `== table spellings ==` section (38 start and 5 class changes named in C13) as the authoritative exception list.

Contract violations (blocking):
- none — changed paths are all in `files` plus the task file; task-file changes are orchestrator fields and appended Log only.

## Intent coverage

### SC1 — The committed equality report from the evaluation command shows the own composer's readings identical to the old composer's over every keystroke stream of the four corpora, and English/Japanese classes identical except the listed words that came only from the dropped `english.tsv`, `tech_terms.tsv` and `vrchat.tsv`, with the count per table.: pass
- ✅ `eval/baseline/composer-equality.txt` (reproduced byte for byte by the recorded T002 Verify under `unshare -rn`): `total: round-trip differs 0, reading differs 0, class differs 5, start differs 1280, unexplained 0`; every difference listed with its explaining table spelling and `by table` counts. E1: line-final `kana()` after `flush`. E2: class and start both compared. E3: separate `== table spellings ==` section per table. E4: both composers in one process, old round trip decides the line set, committed while `fluentim-eval` still imports sweet-engine. E5: corner-case section all `same`. N1: offline under `unshare -rn`, pinned data only. Unaffected by C13/C14 (they change SC3 and N3 only).

### SC4 — The SCOWL notice stays installed, and workspace tests, the Nix output, privacy and provenance checks pass.: pass
- ✅ T001 recorded Verify: `nix build .#fluentim`, `scripts/check-nix-output.sh`, offline `cargo test --workspace`, `CHECK_PRIVACY_SCOPE=generated` privacy and `scripts/check-provenance.sh` passed, exit 0; `nix/package.nix:145` install line unchanged. N2: list moved byte-identical (cmp vs 85b2180) with attribution intact. E9: no new check added; installed-notice proof is left to the final reviewer per ruling C6.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: kana.rs longest-row search idiom resembles romaji.rs (plan-dictated rule; provenance check passed); report explanation rule admits short spellings (NG, C#); under C13 the report's table-spellings section is SC3's exception list.
