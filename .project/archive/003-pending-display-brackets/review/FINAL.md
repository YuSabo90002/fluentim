# Final Review — reused full wave

Reviewed HEAD: 29d97172a7803f0a18adb667449b6fcfadb3d30a
Overall verdict: pass
Source review: .project/review/wave-1.cycle1.md
Source commit: 300cc135ad6458bd5e60f03daa9824359fe63b9d

## Success criteria

### SC1 — In the fcitx5 D-Bus harness (`crates/fcitx5/tests/run-dbus-harness.sh` against the built package), a scene that types a sentence in which the engine holds at least one segment shows, in `UpdateFormattedPreedit`, that segment's judged surface (not its hiragana) inside 〔 〕; Enter then commits exactly that preedit text without the 〔 〕 pairs; the harness ends with `ALL PASSED` and no `FAIL` line.

- **Verdict**: met
- **Check**: `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$(nix build .#fluentim --no-link --print-out-paths)"` — recorded isolated run in .project/build/verify-ledger.jsonl (commit e83092e); read every `pending display:` check, the format check and the final line.
- **Observed**: empty — `pending display: the preedit cleared: ''` after Enter; loading — finding `'kikanwokakuninsuru' shown '期間を確認する'` (decided, no brackets) before the scene sentence; success — `'kouseiwotanomu' shown '〔構成を頼む〕'`, all 8 `pending display:` checks `ok`, Enter committed `'構成を頼む'`; error — no `FAIL` line, format check `[]`; `ALL PASSED`.
- **Reference**: .project/review/wave-1.cycle1.md — SC1; evidence: Ledger (T001 isolated Verify, built package): `kouseiwotanomu` shown `〔構成を頼む〕` (kanji, not hiragana), Enter commits `構成を頼む`, no 〔〕 committed, preedit cleared, `ALL PASSED`, no `FAIL`. E7 dismissed; N4 dismissed.
- **Finding**: none
- **Fix direction**: none
- **Surface**: fcitx5 preedit while typing

### SC2 — The input crate (`fluentim-input`, `InputMachine::preedit`) renders, in normal mode: a held judged segment (decision conditions not met, not forced by a period) as its judged surface inside 〔 〕, including a held word readable both as English and Japanese; a not-yet-judged part of the reading as hiragana inside 〔 〕; consecutive held or not-yet-judged parts as one 〔…〕 pair; a decided segment waiting for its right context, and everything up to a period, as its surface with no brackets; unresolved romaji at the end after the closing 〕; no brackets at all when nothing is held or unjudged. In candidate mode and edit mode the same rule applies to every part rendered outside the selected candidate and outside the edited romaji, and a pair never spans across them. Each rule is pinned by a unit test.

- **Verdict**: met
- **Check**: none
- **Observed**: pending_display.rs tests at l.65, 77, 88 (E1), 121 (E2), 136 (E4), 154 (E3), 174, 191, 222 all pass (ledger 13/13). `render` is called separately per side in candidate/edit mode and closes its run before returning, so no pair spans the selection or edited romaji. N5 dismissed.
- **Reference**: .project/review/wave-1.cycle1.md — SC2
- **Finding**: none
- **Fix direction**: none

### SC3 — In normal mode with no unresolved romaji at the end, the preedit text equals the text `commit_all` (Enter) commits with 〔 inserted before and 〕 after each held/unjudged run, for every unit-test scene that checks a preedit.

- **Verdict**: met
- **Check**: none
- **Observed**: `assert_preedit_is_commit_all` (pending_display.rs:47) in every normal-mode no-tail scene; `preedit_equals_commit_all_with_pairs` passes. Held-out E6: `e6_surface_with_brackets_is_committed_as_given` recorded `... ok` in the ledger — surface `〔注〕` committed exactly once as given, preedit adds only the outer pair. N6 dismissed.
- **Reference**: .project/review/wave-1.cycle1.md — SC3
- **Finding**: none
- **Fix direction**: none

### SC4 — 〔 and 〕 inserted by the display never appear in committed text (`take_commit`), in the commit log (left context sent to the judge), or in input-log events; unit tests type and flush scenes with held segments and assert this.

- **Verdict**: met
- **Check**: none
- **Observed**: `brackets_never_reach_the_text_the_log_or_the_events` passes for 8 flush triggers (E8), checking take_commit output, judge request left context/reading and all LogEvents. N1 observed: brackets exist only in `render`'s output; `text_units`/`flush_prefix` unchanged.
- **Reference**: .project/review/wave-1.cycle1.md — SC4
- **Finding**: none
- **Fix direction**: none

### SC5 — What flushes and when does not change: every existing test's expected committed text, flush trigger and log event is unchanged; existing tests change only expected preedit text and spans, and only where held or not-yet-judged parts now show their surface and 〔 〕. `cargo test --workspace` (devShell) passes with no failures.

- **Verdict**: met
- **Check**: none
- **Observed**: Existing-test diff contains only preedit text/span expectations and comments; no `take_commit`, trigger or event expectation changed. N2 observed: `text_units`, `flush_prefix`, `enforce_limit` bodies unchanged in the lib.rs diff. Ledger: workspace 326 passed, 0 failed, 4 ignored (`failed 0`). E9 dismissed.
- **Reference**: .project/review/wave-1.cycle1.md — SC5
- **Finding**: none
- **Fix direction**: none

### SC6 — The preedit limit keeps counting the bytes of the preedit text actually sent (brackets and surfaces included): no preedit text longer than `PREEDIT_MAX_BYTES` (4000) is ever returned, pinned by a unit test near the limit with held segments.

- **Verdict**: met
- **Check**: none
- **Observed**: E5: `enforce_limit` measures `self.preedit().text.len()` (lib.rs:1661); `limit_counts_the_shown_text_with_held_segments` asserts `<= 4000` at every step with max > 3988; preedit_limit.rs 5/5 pass. N7 dismissed.
- **Reference**: .project/review/wave-1.cycle1.md — SC6
- **Finding**: none
- **Fix direction**: none

### SC7 — The display uses no new colour, highlight kind or window: 〔 〕 are part of the underlined pending span, the only highlight is still the leading candidate-mode target, and the harness format check accepts 〔 〕 and still rejects every other mark.

- **Verdict**: met
- **Check**: `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$(nix build .#fluentim --no-link --print-out-paths)"` — recorded isolated run (ledger, commit e83092e); read the format check "every preedit update: only underline and the leading highlight, no marks" and the `pending display:` format checks.
- **Observed**: every `UpdateFormattedPreedit` across the whole run had only underline and the leading highlight and no marks (`[]`); 〔 〕 accepted, every other MARKS entry still rejected (`([], [])`); the pending scene's spans underlined with no highlight; `ALL PASSED`.
- **Reference**: .project/review/wave-1.cycle1.md — SC7; evidence: N3 observed: no new SpanKind, crates/fcitx5/src untouched; brackets inside Pending spans (`assert_pairs`). Harness ledger: format-check self-test `([], [])`, `underlined, no highlight: True`, `every preedit update: only underline and the leading highlight, no marks: []`. E10 dismissed.
- **Finding**: none
- **Fix direction**: none
- **Surface**: fcitx5 preedit while typing

### SC8 — README.md and docs/walkthrough.md describe the new display (held and not-yet-judged parts in 〔 〕 with their commit form, waiting segments unchanged, brackets display-only) and no longer say pending segments are hiragana or that no mark characters are used; their walkthrough step for the preedit matches the harness scene.

- **Verdict**: met
- **Check**: read README.md:20 (暗黙確定 bullet) and docs/walkthrough.md step 2 (l.158-163), mousepad step 2 (l.282), 機械で確かめる部分 (l.641, 668-671), record table (l.741-742) at reviewed HEAD 300cc135.
- **Observed**: success — both describe commit form, 〔 〕 for held/unjudged joined runs, waiting/period parts unbracketed, romaji after 〕, display-only, no colour/other marks; walkthrough example `〔構成を頼む〕` equals the harness finding; `grep -E '保留中の文節はひらがな|印の文字も色も使わない'` finds nothing.
- **Reference**: .project/review/wave-1.cycle1.md — SC8; evidence: README.md:20 and docs/walkthrough.md:160-163 describe the rules matching `render`; no hiragana-pending or no-marks claims remain; walkthrough step 2 uses `kouseiwotanomu` → `〔構成を頼む〕`, the same sentence and preedit the harness recorded, and cites `pending display:` (l.163, 668-671). E11 dismissed; N8 dismissed (privacy text unchanged).
- **Finding**: none
- **Fix direction**: none
- **Surface**: README.md and docs/walkthrough.md
