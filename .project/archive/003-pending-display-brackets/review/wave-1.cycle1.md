# Review — wave 1, cycle 1

Reviewed HEAD: 300cc135ad6458bd5e60f03daa9824359fe63b9d
Review scope: final
Repo: /home/yuta/Documents/fluentim

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: reconstructed product (verify sidecar at review base 300cc135; isolated diffs `git diff <base> <landing>`; recorded isolated Verify from task Logs and .project/build/verify-ledger.jsonl; no task or project Verify re-run).

Identity: T001 landing e83092eb905950e7637a45050061d386b6f08232 has parent dc6fc2382baddde13f23c056d29a0d5e79e6a669 = task `base`. T002 landing 831101775f09faeb96cb4f443e9b5e7cd66e3b94 has parent 5804c7ed84ac942bf6961307d3f24b6ecdf8d54b = task `base`. `git diff --name-only dc6fc23 300cc13` lists only the two tasks' declared files, the two task files and the verify ledger.

## T001 — preedit の保留中と未判定の部分を確定時の表記で出し、〔〕で囲う（状態機械・テスト・D-Bus の確認）: pass

- ✅ T001/AC1 — ledger entry for e83092e (exit 0, sidecar task-t001-verify at base dc6fc23): `ok pending display: a held segment shown as its judged surface inside 〔 〕: True`, `finding: pending display: 'kouseiwotanomu' shown '〔構成を頼む〕'`, `ok pending display: Enter commits the preedit without the 〔 〕 pairs: '構成を頼む'`, `ok pending display: no 〔 〕 committed: False`, 217 `ok` lines, final `ALL PASSED`, no `FAIL` line.
- ✅ T001/AC2 — crates/input/tests/pending_display.rs:65-248 pins held→〔surface〕 (l.65), unjudged→〔hiragana〕 (l.77), adjacent runs one pair and decided splits pairs (l.88, E1), decided-waiting and empty preedit unbracketed (l.121, E2), period (l.136, E4), romaji after 〕 (l.154, E3), both-way word (l.174), candidate mode (l.191), edit mode (l.222); ledger: `test result: ok. 13 passed; 0 failed`.
- ✅ T001/AC3 — `assert_preedit_is_commit_all` (pending_display.rs:47-57) asserts no romaji tail, `assert_pairs` well-formed pairs inside Pending spans, and `unbracketed(shown) == commit_all` output; used by every normal-mode scene plus `preedit_equals_commit_all_with_pairs` (l.253, 7 key sequences × judged/unjudged); passed in ledger.
- ✅ T001/AC4 — `brackets_never_reach_the_text_the_log_or_the_events` (pending_display.rs:284-336) covers Judgment, Period, Enter, Approve (Ctrl+K), Move, CommitAll, Candidate, Limit and asserts no 〔/〕 in committed text, `format!("{events:?}")` of all LogEvents, and every judge request's left context and reading; passed in ledger.
- ✅ T001/AC5 — every `-`/`+` line of the existing-test diff (`git diff dc6fc23 e83092e -- crates/input/tests crates/fcitx5/tests/worker.rs`, excluding pending_display.rs/support) is a `preedit().text`/`parts(...)` expectation or doc comment; all `take_commit`, trigger and log-event expectations are untouched (e.g. candidate.rs keeps `take_commit() == format!("を食べた{tail}")`, worker.rs keeps `take_commit() == "かなん"`); preedit_limit.rs only wraps the preedit side in `unbracketed`. lib.rs diff touches only module/enum docs, two consts, `close_run`, `render`, and removes the now-unused `is_both_word`; `text_units`, `flush_prefix`, `enforce_limit` (lib.rs:1656-1689) unchanged. Ledger cargo totals: 339 passed (326 workspace + 13 duplicate pending_display run), 0 failed, 4 ignored; `failed 0`.
- ✅ T001/AC6 — `limit_counts_the_shown_text_with_held_segments` (pending_display.rs:342-364) alternates held 蚊 / decided 木 for 2400 keys, asserts every preedit `<= PREEDIT_MAX_BYTES`, max `> 4000-12`, lossless output; `enforce_limit` still measures `self.preedit().text.len()` (lib.rs:1661); passed in ledger.
- ✅ T001/AC7 — render pushes 〔 into the run's first `SpanKind::Pending` span and `close_run` extends the last span over 〕 (lib.rs diff); no new SpanKind; crates/fcitx5/src unchanged. Harness: MARKS drops only 〔〕; ledger `ok pending display: the format check accepts 〔 〕 and still rejects every other mark: ([], [])`, `ok pending display: underlined, no highlight: True`, `ok every preedit update: only underline and the leading highlight, no marks: []`.
- ✅ T001/AC8 — held-out E6 `e6_surface_with_brackets_is_committed_as_given` (pending_display.rs:370-400): mock surface `〔注〕` held → preedit `〔〔注〕〕` as one Pending span, Enter commits `〔注〕` exactly once, Flush event surface `〔注〕`; decided case shows and commits the surface unwrapped; ledger `test e6_surface_with_brackets_is_committed_as_given ... ok`.
- ✅ T001/IF1 — harness labels begin with `pending display:` (dbus_harness.py scene `# --- pending display`), 8 such `ok` lines in the ledger.

Warnings (non-blocking):
- The harness scene is model-dependent (first of PENDING_SENTENCES whose settled preedit holds a non-hiragana run); if no sentence qualifies the check fails rather than passing silently, so it remains a real gate.
- test helper `unbracketed` strips every 〔/〕, so SC3's equality would not distinguish engine-provided brackets; E6 is covered separately without it.

Contract violations (blocking):
- none

## T002 — README と手順書に、保留中と未判定の部分を〔〕で囲って確定時の表記で出す表示を書く: pass

- ✅ T002/AC1 — README.md:20 states commit-form display, held and not-yet-judged in 〔 〕 joined into one pair, waiting/period parts unbracketed, romaji after 〕, candidate/edit mode outside the selection/edited romaji with no spanning pair, display-only (not in text, left context, input log), no colour/window/other marks, no switch — each matches `render` (lib.rs diff) and pending_display.rs tests. docs/walkthrough.md:160-163, 178, 282, 505, 641, 668-671, 705-706, 741-742, 753 updated consistently.
- ✅ T002/AC2 — `grep -n -E '保留中の文節はひらがな|印の文字も色も使わない'` over both files returns nothing; remaining ひらがな mentions (walkthrough 164, 167, 429, 438, 486) concern the candidate aux line or pre-judgment flush text, not pending display.
- ✅ T002/AC3 — docs/walkthrough.md:163 and 668 cite `pending display:`; orchestrator Verify (ledger 831101775f, exit 0) pass.
- ✅ T002/IF1 — walkthrough cites the same `pending display:` prefix landed by T001.

Warnings (non-blocking):
- none

Contract violations (blocking):
- none

## Intent coverage

### SC1 — In the fcitx5 D-Bus harness (`crates/fcitx5/tests/run-dbus-harness.sh` against the built package), a scene that types a sentence in which the engine holds at least one segment shows, in `UpdateFormattedPreedit`, that segment's judged surface (not its hiragana) inside 〔 〕; Enter then commits exactly that preedit text without the 〔 〕 pairs; the harness ends with `ALL PASSED` and no `FAIL` line.: pass
- ✅ Ledger (T001 isolated Verify, built package): `kouseiwotanomu` shown `〔構成を頼む〕` (kanji, not hiragana), Enter commits `構成を頼む`, no 〔〕 committed, preedit cleared, `ALL PASSED`, no `FAIL`. E7 dismissed; N4 dismissed.
- **Surface**: fcitx5 preedit while typing
- **Check**: `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$(nix build .#fluentim --no-link --print-out-paths)"` — recorded isolated run in .project/build/verify-ledger.jsonl (commit e83092e); read every `pending display:` check, the format check and the final line.
- **Observed**: empty — `pending display: the preedit cleared: ''` after Enter; loading — finding `'kikanwokakuninsuru' shown '期間を確認する'` (decided, no brackets) before the scene sentence; success — `'kouseiwotanomu' shown '〔構成を頼む〕'`, all 8 `pending display:` checks `ok`, Enter committed `'構成を頼む'`; error — no `FAIL` line, format check `[]`; `ALL PASSED`.

### SC2 — The input crate (`fluentim-input`, `InputMachine::preedit`) renders, in normal mode: a held judged segment (decision conditions not met, not forced by a period) as its judged surface inside 〔 〕, including a held word readable both as English and Japanese; a not-yet-judged part of the reading as hiragana inside 〔 〕; consecutive held or not-yet-judged parts as one 〔…〕 pair; a decided segment waiting for its right context, and everything up to a period, as its surface with no brackets; unresolved romaji at the end after the closing 〕; no brackets at all when nothing is held or unjudged. In candidate mode and edit mode the same rule applies to every part rendered outside the selected candidate and outside the edited romaji, and a pair never spans across them. Each rule is pinned by a unit test.: pass
- ✅ pending_display.rs tests at l.65, 77, 88 (E1), 121 (E2), 136 (E4), 154 (E3), 174, 191, 222 all pass (ledger 13/13). `render` is called separately per side in candidate/edit mode and closes its run before returning, so no pair spans the selection or edited romaji. N5 dismissed.

### SC3 — In normal mode with no unresolved romaji at the end, the preedit text equals the text `commit_all` (Enter) commits with 〔 inserted before and 〕 after each held/unjudged run, for every unit-test scene that checks a preedit.: pass
- ✅ `assert_preedit_is_commit_all` (pending_display.rs:47) in every normal-mode no-tail scene; `preedit_equals_commit_all_with_pairs` passes. Held-out E6: `e6_surface_with_brackets_is_committed_as_given` recorded `... ok` in the ledger — surface `〔注〕` committed exactly once as given, preedit adds only the outer pair. N6 dismissed.

### SC4 — 〔 and 〕 inserted by the display never appear in committed text (`take_commit`), in the commit log (left context sent to the judge), or in input-log events; unit tests type and flush scenes with held segments and assert this.: pass
- ✅ `brackets_never_reach_the_text_the_log_or_the_events` passes for 8 flush triggers (E8), checking take_commit output, judge request left context/reading and all LogEvents. N1 observed: brackets exist only in `render`'s output; `text_units`/`flush_prefix` unchanged.

### SC5 — What flushes and when does not change: every existing test's expected committed text, flush trigger and log event is unchanged; existing tests change only expected preedit text and spans, and only where held or not-yet-judged parts now show their surface and 〔 〕. `cargo test --workspace` (devShell) passes with no failures.: pass
- ✅ Existing-test diff contains only preedit text/span expectations and comments; no `take_commit`, trigger or event expectation changed. N2 observed: `text_units`, `flush_prefix`, `enforce_limit` bodies unchanged in the lib.rs diff. Ledger: workspace 326 passed, 0 failed, 4 ignored (`failed 0`). E9 dismissed.

### SC6 — The preedit limit keeps counting the bytes of the preedit text actually sent (brackets and surfaces included): no preedit text longer than `PREEDIT_MAX_BYTES` (4000) is ever returned, pinned by a unit test near the limit with held segments.: pass
- ✅ E5: `enforce_limit` measures `self.preedit().text.len()` (lib.rs:1661); `limit_counts_the_shown_text_with_held_segments` asserts `<= 4000` at every step with max > 3988; preedit_limit.rs 5/5 pass. N7 dismissed.

### SC7 — The display uses no new colour, highlight kind or window: 〔 〕 are part of the underlined pending span, the only highlight is still the leading candidate-mode target, and the harness format check accepts 〔 〕 and still rejects every other mark.: pass
- ✅ N3 observed: no new SpanKind, crates/fcitx5/src untouched; brackets inside Pending spans (`assert_pairs`). Harness ledger: format-check self-test `([], [])`, `underlined, no highlight: True`, `every preedit update: only underline and the leading highlight, no marks: []`. E10 dismissed.
- **Surface**: fcitx5 preedit while typing
- **Check**: `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$(nix build .#fluentim --no-link --print-out-paths)"` — recorded isolated run (ledger, commit e83092e); read the format check "every preedit update: only underline and the leading highlight, no marks" and the `pending display:` format checks.
- **Observed**: every `UpdateFormattedPreedit` across the whole run had only underline and the leading highlight and no marks (`[]`); 〔 〕 accepted, every other MARKS entry still rejected (`([], [])`); the pending scene's spans underlined with no highlight; `ALL PASSED`.

### SC8 — README.md and docs/walkthrough.md describe the new display (held and not-yet-judged parts in 〔 〕 with their commit form, waiting segments unchanged, brackets display-only) and no longer say pending segments are hiragana or that no mark characters are used; their walkthrough step for the preedit matches the harness scene.: pass
- ✅ README.md:20 and docs/walkthrough.md:160-163 describe the rules matching `render`; no hiragana-pending or no-marks claims remain; walkthrough step 2 uses `kouseiwotanomu` → `〔構成を頼む〕`, the same sentence and preedit the harness recorded, and cites `pending display:` (l.163, 668-671). E11 dismissed; N8 dismissed (privacy text unchanged).
- **Surface**: README.md and docs/walkthrough.md
- **Check**: read README.md:20 (暗黙確定 bullet) and docs/walkthrough.md step 2 (l.158-163), mousepad step 2 (l.282), 機械で確かめる部分 (l.641, 668-671), record table (l.741-742) at reviewed HEAD 300cc135.
- **Observed**: success — both describe commit form, 〔 〕 for held/unjudged joined runs, waiting/period parts unbracketed, romaji after 〕, display-only, no colour/other marks; walkthrough example `〔構成を頼む〕` equals the harness finding; `grep -E '保留中の文節はひらがな|印の文字も色も使わない'` finds nothing.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: harness pending scene depends on the model holding a segment in one of PENDING_SENTENCES (fails loudly if not)
