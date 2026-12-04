# Archive — 003-pending-display-brackets

Milestone: pending-display-brackets
Shipped: 2026-12-05
Final verdict: all criteria met; project verify passed
Waves: 1  Tasks: 2 done / 2 total  Review cycles used: 1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| In the fcitx5 D-Bus harness (`crates/fcitx5/tests/run-dbus-harness.sh` against the built package), a scene that types a sentence in which the engine holds at least one segment shows, in `UpdateFormattedPreedit`, that segment's judged surface (not its hiragana) inside 〔 〕; Enter then commits exactly that preedit text without the 〔 〕 pairs; the harness ends with `ALL PASSED` and no `FAIL` line. | met | .project/review/wave-1.cycle1.md — SC1; evidence: Ledger (T001 isolated Verify, built package): `kouseiwotanomu` shown `〔構成を頼む〕` (kanji, not hiragana), Enter commits `構成を頼む`, no 〔〕 committed, preedit cleared, `ALL PASSED`, no `FAIL`. E7 dismissed; N4 dismissed. |
| The input crate (`fluentim-input`, `InputMachine::preedit`) renders, in normal mode: a held judged segment (decision conditions not met, not forced by a period) as its judged surface inside 〔 〕, including a held word readable both as English and Japanese; a not-yet-judged part of the reading as hiragana inside 〔 〕; consecutive held or not-yet-judged parts as one 〔…〕 pair; a decided segment waiting for its right context, and everything up to a period, as its surface with no brackets; unresolved romaji at the end after the closing 〕; no brackets at all when nothing is held or unjudged. In candidate mode and edit mode the same rule applies to every part rendered outside the selected candidate and outside the edited romaji, and a pair never spans across them. Each rule is pinned by a unit test. | met | .project/review/wave-1.cycle1.md — SC2 |
| In normal mode with no unresolved romaji at the end, the preedit text equals the text `commit_all` (Enter) commits with 〔 inserted before and 〕 after each held/unjudged run, for every unit-test scene that checks a preedit. | met | .project/review/wave-1.cycle1.md — SC3 |
| 〔 and 〕 inserted by the display never appear in committed text (`take_commit`), in the commit log (left context sent to the judge), or in input-log events; unit tests type and flush scenes with held segments and assert this. | met | .project/review/wave-1.cycle1.md — SC4 |
| What flushes and when does not change: every existing test's expected committed text, flush trigger and log event is unchanged; existing tests change only expected preedit text and spans, and only where held or not-yet-judged parts now show their surface and 〔 〕. `cargo test --workspace` (devShell) passes with no failures. | met | .project/review/wave-1.cycle1.md — SC5 |
| The preedit limit keeps counting the bytes of the preedit text actually sent (brackets and surfaces included): no preedit text longer than `PREEDIT_MAX_BYTES` (4000) is ever returned, pinned by a unit test near the limit with held segments. | met | .project/review/wave-1.cycle1.md — SC6 |
| The display uses no new colour, highlight kind or window: 〔 〕 are part of the underlined pending span, the only highlight is still the leading candidate-mode target, and the harness format check accepts 〔 〕 and still rejects every other mark. | met | .project/review/wave-1.cycle1.md — SC7; evidence: N3 observed: no new SpanKind, crates/fcitx5/src untouched; brackets inside Pending spans (`assert_pairs`). Harness ledger: format-check self-test `([], [])`, `underlined, no highlight: True`, `every preedit update: only underline and the leading highlight, no marks: []`. E10 dismissed. |
| README.md and docs/walkthrough.md describe the new display (held and not-yet-judged parts in 〔 〕 with their commit form, waiting segments unchanged, brackets display-only) and no longer say pending segments are hiragana or that no mark characters are used; their walkthrough step for the preedit matches the harness scene. | met | .project/review/wave-1.cycle1.md — SC8; evidence: README.md:20 and docs/walkthrough.md:160-163 describe the rules matching `render`; no hiragana-pending or no-marks claims remain; walkthrough step 2 uses `kouseiwotanomu` → `〔構成を頼む〕`, the same sentence and preedit the harness recorded, and cites `pending display:` (l.163, 668-671). E11 dismissed; N8 dismissed (privacy text unchanged). |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- review/FINAL.md
- review/final-gap-1.md
- review/wave-1.cycle1.md
- tasks/T001-pending-display-brackets.md
- tasks/T002-docs-pending-display.md

## Notes

- none
