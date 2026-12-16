# Intent — fluentim M007 own-composer-english (own romaji composer and English/Japanese word classes)

<!-- Written by /gsd-path-define. Every downstream agent reads this first.
     Constraints and vetoes here override everything downstream. -->

Lane: milestone   <!-- derived from ROADMAP.md M007 (re-slice approved 2026-12-15, checkpoint 42e33f0); the entry lists no open questions, so research and decide are skipped -->

Review panel: off

Finding skeptics: off

Surfaces: evaluation command, fcitx5 IME

## Summary

fluentim's own romaji composer and English/Japanese word-class handling, reading the third-party SCOWL list, replace sweet-engine's for `fluentim-input` and `fluentim-eval`, proven by identical readings and classes over every corpus keystroke stream. The sweet-authored `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` are dropped from the word-class path, and the evaluation command lists every class difference each causes with its count and reports its evaluation effect. The SCOWL list moves to one fluentim-owned copy that sweet-engine also reads until M008, where Mitsume's `english.dat` is rebuilt from it.

## Problem

The IME's input side still runs on sweet-engine's composer (`sweet_engine::romaji::Composer`) and English word lookup (`sweet_engine::english::{is_known_word, split_words}`), so fluentim cannot drop sweet-engine (M009) and the program's input pieces are not its own. After the 2026-12-15 re-slice the input side is the only sweet-engine piece fluentim owns long term (dictionary and lattice go to Mitsume in M008), and Mitsume may consume kana from it.

## Users

The owner (single developer and daily user of fluentim on x86_64-linux fcitx5). Daily typing must look and commit the same; the owner reads the evaluation command's equality report.

## Success criteria

1. The committed equality report from the evaluation command shows the own composer's readings identical to the old composer's over every keystroke stream of the four corpora, and English/Japanese classes identical except the listed words that came only from the dropped `english.tsv`, `tech_terms.tsv` and `vrchat.tsv`, with the count per table.
2. The evaluation command's report on the same machine is identical to the previous default's in the non-latency sections, or differs only by the reported effect of the dropped tables with wrong-commit rate at most 0.10 percentage points higher and AJIMEE accuracy not lower, and judgment latency p95, measured back to back with the previous composer on the same quiet host, at most 5% higher.
3. In the fcitx5 IME, typing romaji and English words shows the same preedit and commits as before (D-Bus harness passes), except the spellings listed in the committed equality report as coming only from the dropped `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` (for example `GitHub` + Space now commits `ぎてゅb `), and `fluentim-input` and `fluentim-eval` contain no `sweet_engine` import.
4. The SCOWL notice stays installed, and workspace tests, the Nix output, privacy and provenance checks pass.

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | boundary | criterion SC1 | Owner ruling "行の最後だけ確かめる": a "reading" is the kana of each typed line after its last key and a flush (`kana()` after `flush()`), compared old against own composer; per-keystroke (kana, pending) states are not part of SC1's equality |
| E2 | SC1 | adjacency | criterion SC1 | Owner ruling "切れ目も入れる (推奨)": the class comparison covers both the class and the English segment start that `english_word` returns; every difference (class or start) is listed with its spelling and counted per dropped table |
| E3 | SC1 | empty | criterion SC1 | Owner ruling "3 表の綴りを打鍵列として足す (推奨)": besides the four corpora, the report has a separate section that types every ASCII spelling of `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` as keystrokes and lists each class/segment-start difference with its table; corpus results and spelling results are reported apart |
| E4 | SC1 | ordering | criterion SC1 | The equality report runs both composers side by side in one process, with the old composer still deciding which corpus lines round-trip (the corpus line set), and is committed before the old imports are removed; lines whose round-trip outcome differs between the composers are counted in the report |
| E5 | SC1 | boundary | criterion SC1 | Owner ruling "コーパスに出る範囲だけ": the own composer must match the old one on what the corpus keystroke streams type; corner rows the corpora never type (digit separator `5.5`/`1,000`, `z`-prefixed symbol rows, full-width digits) may differ, and every difference the implementer knows of is listed in the report |
| E6 | SC2 | precision | criterion SC2 | Owner ruling "誤確定率だけ 0.1 ポイントまで許す": wrong-commit rate may be at most 0.10 percentage points higher than the previous default's; AJIMEE accuracy not lower with zero tolerance; both at their printed two decimals |
| E7 | SC2 | precision | criterion SC2 | Owner ruling "続けて測り、5% まで許す": judgment latency p95 of the old and own composer builds measured back to back on the owner's quiet host after explicit owner confirmation (LESSONS 005), same arguments and thread count; the own build's p95 may be at most 5% above the old build's |
| E8 | SC3 | empty | criterion SC3 | Absence check, owner ruling "テストと Cargo.toml の直接依存まで (推奨)": search space = `crates/input/` and `crates/eval/` (src, tests, Cargo.toml); check = grep for `sweet_engine` in `*.rs` and a `sweet-engine` dependency line in the two Cargo.toml; absent = zero matches. Transitive dependency through `fluentim-rule` / `sweet-fcitx5` is outside the search space (M008/M009) |
| E9 | SC4 | empty | criterion SC4 | Owner ruling "足さない": no new automated check; the SCOWL notice is proven by the final reviewer finding `share/fluentim/licenses/english-words.txt` in `nix build .#fluentim` output with the Atkinson copyright text, and README naming SCOWL with the moved path |
| E10 | SC3 | encoding | dismissed | The IME lowercases every key before composition and the D-Bus harness types ASCII; case and width handling are unchanged code paths covered by SC3's harness run |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC1 | fetch anything from the network or use the user's input log as data | criterion SC1 | Charter privacy veto; the evaluation runs offline from Nix-pinned data |
| N2 | SC4 | drop, alter or curate the SCOWL data or its attribution | criterion SC4 | Charter veto "Third-party data keep their licenses and attribution … SCOWL"; the list moves byte-identical |
| N3 | SC3 | silently change what the owner sees or commits while typing | judgment | The reviewer checks the D-Bus harness passes and that every known composer difference outside the corpora (E5) and every dropped-table class or segment-start change (E3) is listed in the report, not hidden; any harness or test case changed because of a dropped-table spelling (C13) is replaced by a SCOWL word with the same old and own behaviour, and the change is recorded in `docs/` with its report line |
| N4 | SC2 | hide a metric that got worse | criterion SC2 | Every non-latency difference and the p95 comparison are printed; the verdict rule is E6/E7 |

## Scope: in

- An own romaji composer reproducing the default table's behaviour on what the corpora type (E5), with kana conversion helpers used by the input crate (still needed with Mitsume, which may consume kana)
- Own English word lookup and word splitting over the SCOWL list, SCOWL attribution kept
- Moving the SCOWL list (`crates/engine/src/english_words.txt`) byte-identical to one fluentim-owned path; sweet-engine's `include_str!` and `build.rs` read that path until M008; README.md and `assets/licenses/english-words.txt` name the new path (owner ruling "fluentim 側に 1 つだけ置き、エンジンもそれを読む (推奨)")
- `fluentim-input` and `fluentim-eval` stop importing `sweet_engine::romaji` (including `Composer`) and `sweet_engine::english`, in src and tests, and drop their direct `sweet-engine` dependency (E8); the evaluation's keystroke generator round-trips against the own composer
- An equality report over every keystroke stream of the evaluation corpora (readings and classes, diff = 0) plus the dropped-table spelling section (E3), produced by the evaluation command and committed before the old imports are removed (E4)
- Dropping the sweet-authored `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` where the replaced word-class path (`is_known_word`) read them, with every class difference each causes listed with its count and its evaluation effect reported (user ruling "すべて捨て、影響を評価で示す（推奨）")
- DOCS-AUDIT #7 and #8 (`docs/evaluation.md`: `--compare` reruns `runtime: mitsume` reports too; the baseline grouping lacks the `mitsume-v1-nano-*` group and the header-less summaries): fix-doc in this milestone

## Scope: out (vetoes)

- The user romaji table (`read_romaji_table`, `set_rules`) — never wired into fluentim, not carried over
- sweet-engine's internal composer copy used by its `build.rs` and lattice — removed with the engine in M009
- The dictionary's use of `tech_terms.tsv` and `vrchat.tsv` (replaced with the sweet-engine dictionary in M008); the converter keeps reading all three tables in this milestone
- Rebuilding or curating the SCOWL data (charter veto)
- Mitsume measurement and the cut-off judgment (M006, M010)
- Removing `eval/everyday.tsv` / `eval/newwords.tsv` (DOCS-AUDIT #1, #2 stay queued, planned no, for M008)
- Any default switch of converter, scorer, thresholds or `hold`
- Do not break: the IME's current typing, preedit, candidate and commit behaviour (D-Bus harness); existing evaluation baselines' `--compare` reproducibility; the M006 Mitsume evaluation path

## Constraints

- Linux x86_64 only, fcitx5, Rust workspace plus C++ addon, built only through the Nix flake, CPU only (charter, as corrected 2026-12-12)
- External inference libraries stay vetoed except the pinned mitsume-engine with ggml inside the evaluation crate/command (charter correction 2026-12-15)
- Third-party data keep their licences and attribution (SCOWL: Kevin Atkinson's notice)
- Latency (`judgment p50/p95`) is measured only on the owner's quiet host after an explicit owner confirmation (LESSONS 005); OS-measured quantities stay in measured sections exempt from repeat identity (LESSONS 004)
- Workspace tests need `FLUENTIM_TEST_ASSETS` from the Nix build; task Verifies use `CHECK_PRIVACY_SCOPE=generated`, the strict privacy tree check runs in the project Verify (LESSONS 006)
- A new tracked `.tsv` needs a `scripts/privacy-tsv-allowlist.tsv` row; a task that changes a default or deletes files greps tests and allowlists for it at plan time (LESSONS 005)
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`; bound branch gsd-path/M007

## Current state (brownfield only)

- **What exists**: Rust 2024 workspace (8 members) plus fcitx5 C++ addon via Nix flake (x86_64-linux only). Keystrokes → `fluentim_input::InputMachine`, composing through `sweet_engine::romaji::Composer` (crates/input/src/lib.rs:211, plus `english.rs:8-9`) and classifying English/Japanese through `sweet_engine::english::{is_known_word, split_words}` → `Judge` (`fluentim_rule::Engine`: sweet `Converter` candidates + own runtime scoring; or M006's evaluation-only `MitsumeJudge`). `fluentim-eval` generates canonical-romaji keystrokes (`keys.rs`, round-trip through `Composer`, non-round-tripping lines dropped) and replays them. The SCOWL list (`crates/engine/src/english_words.txt`, 38135 words, imported with sweet-ime, no rebuild recipe) feeds both `is_known_word` and the converter's extras. The SCOWL notice is installed (`nix/package.nix:145`) but not enforced by any check.
- **Must not break**: IME behaviour and D-Bus harness; privacy and provenance checks; existing evaluation baselines' reproducibility (zenz and Mitsume paths).
- **Doc-vs-code rulings**: DOCS-AUDIT #1, #2 fix-code, planned no (queued for M008); #3, #6 accept-drift; #4, #5 done (M005 T005); #7, #8 fix-doc "fix-doc（M007 で文書を直す）(推奨)", planned no until this milestone's plan absorbs them.
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` may carry common words whose loss changes English hold behaviour more than the evaluation corpora show (scratch estimate: about 39 distinct spellings drop from Both to Japanese, e.g. IME, GUI, API, Ubuntu, OpenAI; E3 measures it)
- Undocumented corner cases in the old composer (`n'`, doubled consonants, symbols) must be matched exactly on corpus streams or the diff = 0 gate fails
- With line-final comparison (E1), a mid-stream (kana, pending) difference can change preedit or segment cuts without failing SC1; SC3's D-Bus harness and the input crate's existing tests are the guard
- The evaluation's keystroke streams are validated against the composer under test; the equality report must run with both composers side by side before the old import goes (E4)
- M006 adds a Mitsume path to the evaluation crate; the equality report must cover the default engine path the IME uses
- The converter keeps the three tables while the class path drops them, so SC2's evaluation effect mixes both paths

## Open questions

- None

## Corrections

- C1 2026-12-16: "切れ目も入れる (推奨)" (E2)
- C2 2026-12-16: "3 表の綴りを打鍵列として足す (推奨)" (E3)
- C3 2026-12-16: "コーパスに出る範囲だけ" (E5)
- C4 2026-12-16: "fluentim 側に 1 つだけ置き、エンジンもそれを読む (推奨)" (SCOWL location)
- C5 2026-12-16: "テストと Cargo.toml の直接依存まで (推奨)" (E8)
- C6 2026-12-16: "足さない" (E9, SCOWL notice check)
- C7 2026-12-16: "行の最後だけ確かめる" (E1)
- C8 2026-12-16: "fix-doc（M007 で文書を直す）(推奨)" (DOCS-AUDIT #7, #8)
- C9 2026-12-16: "誤確定率だけ 0.1 ポイントまで許す — 捨てた表の影響でわずかに動いても通す" (E6)
- C10 2026-12-16: "続けて測り、5% まで許す — 測定のぶれで落ちないようにする。ロードマップの「高くならない」を少し緩めるので、文面との差を Corrections に記録する" (E7)
- C11 2026-12-16: "承認して計画へ (推奨)" — given together with C9/C10; held until the ROADMAP M007 SC2 conflict was resolved
- C12 2026-12-16: "1" — ROADMAP re-slice of M007 SC2 to carry E6/E7 (approved "承認して M007 を再開 (推奨)", checkpoint 85b2180); SC2 above now matches the roadmap text
- C13 2026-12-16: (build recovery, T003 blocked) "変化を受け入れる (推奨) — 「すべて捨て、影響を評価で示す」の決定どおり。成功条件 3 を「同一性の報告に載せた差を除いて同じ」に直し（INTENT の訂正＋ロードマップの小さな差し替え）、ハーネスと log_events.rs の GitHub の確かめを SCOWL にある単語に差し替えて T003 に含める。英単語は M008 以降で自分の表を持つか別途決める" — SC3 now excepts the dropped-table spellings listed in the equality report (38 table spellings change their English segment start, e.g. GitHub, Firefox, Intel, PowerShell, Reddit; 5 change class: gui, ide, ime, moe, debian). ROADMAP M007 SC3 cannot be re-sliced mid-milestone; this correction reads it together with ROADMAP M007 Scope in (the drop of the three tables with every difference listed), which the roadmap itself mandates. Whether fluentim keeps an own English spelling list is left to M008 or later.
- C14 2026-12-16: "承認して計画の直しへ (推奨) — あなたの決定どおり。ロードマップの文面は次の区切りまでそのままだが、その範囲がこの差を求めている" (C13 approved)
