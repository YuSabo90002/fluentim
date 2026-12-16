# Review — wave 2, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: reconstructed product. Sidecar HEAD b81deb802bd748b17eb59d638469e496808c619d (clean); T003 landing 7eab3315274f0541f2c027aa32cb2734156a6fee has parent cb6151a0a475bd313193852c8c60a614e4643e75 = T003 `base`; T004 landing 83752e00c50943bc9c9ac21b9a2ab19c10b43138 has parent 1c9538e99c108c5045e09f703c6f731f145e907f = T004 `base`; both landings are ancestors of the review base. Verify evidence: `.project/build/verify-ledger.jsonl` entries for commit 7eab331 (base cb6151a, result pass) and 83752e0 (base 1c9538e, result pass) plus the orchestrator Verify entries (exit 0) in each task Log. No task Verify or full evaluation was re-run; checks below are read-only (git show/diff, grep, cmp, reading reports).

## T003 — 入力の状態機械と評価の打鍵生成を自前の合成器と SCOWL だけの英日判別に切り替え、fluentim-input・fluentim-eval から sweet_engine の import と直接の依存を外す（等価の報告は残し、それを作るモードと古い比べのテストは消す）: pass

- ✅ T003/AC1 — orchestrator Verify (ledger 7eab331, pass) ran the D-Bus harness on the switched package after `cargo test --workspace` and all greps; harness diff (`crates/fcitx5/tests/dbus_harness.py:46`, `:735-738`) only replaces `GitHub` by `KeyBoard` in check (29) and the module docstring; `english_space.rs` changes only `held_segments_left_of_the_word_flush_first`, `case_is_restored_and_not_used`, `period_and_enter_flush_the_word_without_a_space`, `log_events.rs` only `english_word_and_space` (case-as-typed piece) and `english_word_before_period_and_enter`; `keyboard` is a word line of `crates/input/src/english_words.txt` (line 18737) and absent from `eval/baseline/composer-equality.txt` (grep -i empty); Log records the old-path proof at base cb6151a (`english_space` 10 passed, `log_events` 17 passed, harness 218 ok incl. (29) `KeyBoard`); `docs/evaluation.md` section 「捨てた表のために変えたテストとハーネスの確かめ（M007 の T003）」 lists every changed case with report line `GitHub	GitHub	old English@0	own English@5` (present at report line 1327); `grep -n GitHub` on the harness and `log_events.rs` empty; `grep -rn sweet_engine crates/input crates/eval --include='*.rs'` empty; neither Cargo.toml has a `sweet-engine` line (only `sweet-fcitx5` in eval, outside E8).
- ✅ T003/AC2 — `crates/input/src/lib.rs` `use kana::Composer;` replaces `sweet_engine::romaji::Composer` (all `Composer` sites now resolve to the own type); `english.rs` reads only `kana::to_hiragana` and `words::{is_known_word, split_words}`; `crates/eval/src/keys.rs` `use fluentim_input::kana::Composer;`; report `total:` line (composer-equality.txt:15) `round-trip differs 0, reading differs 0, class differs 5, start differs 1280, unexplained 0`; `git diff cb6151a b81deb8 -- eval/baseline/composer-equality.txt` empty.
- ✅ T003/AC3 — the four files are absent in the sidecar; `--equality` parse branch, option field, USAGE alternative and `main.rs` dispatch removed (cli.rs, main.rs diff), Verify checked exit 2; `pending_romaji.rs` and `keystrokes.rs` switched to `fluentim_input::kana` with no rule change; workspace tests passed in the ledger run.
- ✅ T003/AC4 — ledger Verify checked both `--compare` lines `compare: identical`; `git show 85b2180:crates/engine/src/english_words.txt | cmp - crates/input/src/english_words.txt` identical; `docs/evaluation.md` records the removal and the report's provenance (3ea86c5); `git diff --stat cb6151a b81deb8 -- crates/engine crates/rule crates/fcitx5/src crates/fcitx5/cpp nix` empty (no default, converter, scorer, threshold or `hold` change).
- ✅ T003/IF1 — `fluentim_input::kana::Composer` and `to_hiragana` are the composer used by `InputMachine`, `english.rs`, `keys.rs`, `keystrokes.rs` and `pending_romaji.rs`; equality on corpus streams is the committed report (reading differs 0).
- ✅ T003/IF2 — `fluentim_input::words::{is_known_word, split_words}` back `classify`/`english_word`; `warm()` added so the index is built at `InputMachine::with_config`, not inside a judgment.
- ✅ T003/IF3 — `own_english.rs` and its `pub mod` deleted; `fluentim_input::{classify, english_word}` are now the own path.
- ✅ T003/IF4 — SCOWL path: `crates/engine/src/english_words.txt` absent; `crates/input/src/english_words.txt` cmp-identical to 85b2180's engine copy (moved in wave 1, untouched here).
- ✅ T003/IF5 — the `--equality` mode is deleted and the committed report is unchanged, as the contract states for T003.
- ✅ T003/IF6 — switch effect delivered as stated; consumed by T004 (old build at cb6151a, `commit:` line of the old report).

Warnings (non-blocking):
- `crates/input/tests/english_edit.rs:76` (`kyouhaGitHub `) and `english_classify.rs:20` (`GitHub`) still use the dropped-table spelling; they were not edited and pass (GitHub stays English with leftover letters), consistent with the Approach rule that passing tests are not edited.

Contract violations (blocking):
- none (all 21 changed product paths are in `files`; the task file changes only `status`, `agent`, `base` and appended Log entries)

## T004 — 静かな機械で古い合成器の版と自前の合成器の版を同じ引数で続けて全体を測り、前の既定の報告との違い・誤確定率・AJIMEE・判定の遅延 p95 の判定（--composer-check、ファイルを読むだけ）を記録して文書にする: pass

- ✅ T004/AC1 — Log records owner confirmation verbatim (「静かにした、測ってよい (推奨) …」, 10:05 JST) and back-to-back runs old 10:06:36→10:31:25, own 10:31:25→10:56:14; `own-x86_64-xsmall-m007-old.txt` `commit: cb6151a0a475bd313193852c8c60a614e4643e75` (= T003 base); `machine:`, `seed:`, `subset:`, `args:` lines of both files equal `own-x86_64-xsmall.txt`; both have `passes: 3`, `threads: 8`; ledger Verify (83752e0, pass) rebuilt the check output and `cmp` matched the committed `own-x86_64-xsmall-m007-check.txt`, which ends `verdict: pass` with old composer non-latency `identical`, wrong-commit `+0.00 pt … ok`, AJIMEE `73.37% vs 73.37% … yes`, p95 `59.95 ms vs 59.86 ms: +0.16% … ok`, and its 4 differing lines printed verbatim.
- ✅ T004/AC2 — `crates/eval/tests/composer_check.rs` covers order/format, verbatim diff lines, wrong-commit boundary 6.93 ok / 6.94 over, AJIMEE one item lower, p95 63.48 ok / 63.49 over, old-report failure, header/latency errors, option exclusivity and built-command exits 0/1/2; passed in the ledger run; `composer_check.rs` only reads three files (`run` uses `read_to_string`), integer hundredths with ceiling for p95; cli.rs rejects any other option with `--composer-check` and requires all three.
- ✅ T004/AC3 — `docs/evaluation.md` adds the `--composer-check` section (options, lines, E6/E7 rules, exits), the three M007 files with builds, commits and session commands, the result block and 「捨てた表の影響」 with per-corpus and per-table counts from `composer-equality.txt`; baseline grouping updated (check output listed as header-less); ledger Verify checked `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` `compare: identical`; no IME source touched.
- ✅ T004/IF1 — consumes T003's switch: the own build runs the switched tree (`commit: 1c9538e…-dirty`, T003 landed) and the old build is `.#eval` at T003's base.

Warnings (non-blocking):
- The own report's `commit:` is `1c9538e99c108c5045e09f703c6f731f145e907f-dirty` (worktree with T004's uncommitted eval-only files added via `git add -N`); the dirty delta is the read-only `--composer-check` mode, which does not affect a run. Documented in `docs/evaluation.md`.
- The attribution of the `score-dump hash` / `cold-prefill hash` change to the dropped tables is an inference (old build identical to the previous default, so only T003's switch differs between the two builds, and the composer gives identical readings), not a per-call proof; quality lines are all identical.

Contract violations (blocking):
- none (all 9 changed product paths are in `files`; task file changes only orchestrator fields and appended Log entries)

## Intent coverage

### SC2 — The evaluation command's report on the same machine is identical to the previous default's in the non-latency sections, or differs only by the reported effect of the dropped tables with wrong-commit rate at most 0.10 percentage points higher and AJIMEE accuracy not lower, and judgment latency p95, measured back to back with the previous composer on the same quiet host, at most 5% higher.: pass
- ✅ `own-x86_64-xsmall-m007-check.txt` (reproduced byte for byte by the ledger Verify): own non-latency sections differ only in `score-dump hash` and `cold-prefill hash` (9f1421d1cce4bf95 → 69fabefe03c6c067); every data/typing/conversion/distribution line is identical; old composer build identical to the previous default, so the difference comes only from T003's switch, whose only class/segment effect is the dropped tables (composer-equality.txt: reading differs 0, unexplained 0) and is reported in `docs/evaluation.md` 「捨てた表の影響」.
- ✅ E6 — wrong-commit `own 6.83% vs previous 6.83%: +0.00 pt (limit +0.10): ok`; AJIMEE `73.37% vs 73.37%: not lower: yes` at printed two decimals.
- ✅ E7 — Log records owner quiet-host confirmation verbatim and back-to-back runs (old then own, same args, 8 threads, 3 passes); p95 `59.95 ms vs old 59.86 ms: +0.16% (limit +5.00%): ok`.
- ✅ N4 — every non-latency differing line is printed verbatim in the check output and the p95 comparison is printed; nothing hidden.

### SC3 — In the fcitx5 IME, typing romaji and English words shows the same preedit and commits as before (D-Bus harness passes), except the spellings listed in the committed equality report as coming only from the dropped `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` (for example `GitHub` + Space now commits `ぎてゅb `), and `fluentim-input` and `fluentim-eval` contain no `sweet_engine` import.: pass
- ✅ D-Bus harness passed in T003's ledger Verify (and in T004's regression Verify of T003); its only change is check (29) `GitHub` → `KeyBoard`, a listed dropped-table spelling (report line `GitHub	GitHub	old English@0	own English@5`).
- ✅ E8 — search space `crates/input/`, `crates/eval/` (src, tests, Cargo.toml): `grep -rn sweet_engine … --include='*.rs'` zero matches; no `sweet-engine` dependency line in either Cargo.toml (transitive path via `fluentim-rule`/`sweet-fcitx5` outside the space).
- ✅ E10 — dismissed edge; harness types ASCII and case handling is unchanged code (`english.rs` still lowercases before reading).
- ✅ N3 (judgment) — observed: every changed test/harness case (3 in `english_space.rs`, 2 in `log_events.rs`, harness (29) plus docstring) replaces the listed `GitHub` spelling by `KeyBoard`, a SCOWL word absent from the report, with the old-path run at base recorded in the T003 Log; each is listed with its report line in `docs/evaluation.md`; no other assertion or harness check changed; composer corner cases and dropped-table class/start changes remain listed in the unchanged `composer-equality.txt` (`== composer corner cases ==`, `== table spellings ==`). Nothing silently changed.
- Excluded by C13: identical commits for the spellings listed in the committed equality report as coming only from the dropped tables (e.g. `GitHub` + Space now commits `ぎてゅb `).

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: own M007 report `commit:` is `-dirty` (eval-only uncommitted files at measurement time); hash-only non-latency difference attributed to dropped tables by inference.
