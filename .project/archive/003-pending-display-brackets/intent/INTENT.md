# Intent — fluentim

Lane: quick   <!-- two deliverable-sized tasks in one wave (input-crate display + unit tests + D-Bus harness; README + walkthrough), disjoint files, no RESEARCH or NEEDS-USER items -->

Review panel: off

Finding skeptics: off

Surfaces: fcitx5 preedit while typing, README.md and docs/walkthrough.md

## Summary

Today the preedit shows a segment that does not meet the decision conditions (it will not flush even when its right context is complete) as hiragana, while Enter would commit it as the judgment's first surface; the not-yet-judged reading is also hiragana. This milestone changes only the display: every part of the preedit shows the form it would be committed as if everything flushed now (the judgment's first surface, or hiragana where nothing is judged yet), and the parts that are truly undecided — held segments and the not-yet-judged reading — are wrapped in 〔 〕, consecutive ones joined into one pair. Decided segments waiting for their right context keep their current look. What flushes, and when, does not change; 〔 〕 never reach the application text, the left context or the input log.

## Problem

While typing, the user cannot see what a held segment will become: the preedit shows hiragana, but Enter commits the judgment's kanji surface, and nothing distinguishes a segment the engine is genuinely unsure about from one that is only waiting for its right context. The user asked (verbatim): "保留中の表示 — sekkai の preedit の未決の文節を判定の1番目の表記（全部流したときに決まる形）で出し、右の文脈がそろっても流れない本当に迷っている文節だけを「〔 〕」で囲う" and "ひらがなとするのをやめて現在の有力候補(改行全流し時に確定する漢字候補)を表示するようにする。未判定も囲う".

## Users

The repository owner, typing Japanese daily through fcitx5 with fluentim.

## Success criteria

1. In the fcitx5 D-Bus harness (`crates/fcitx5/tests/run-dbus-harness.sh` against the built package), a scene that types a sentence in which the engine holds at least one segment shows, in `UpdateFormattedPreedit`, that segment's judged surface (not its hiragana) inside 〔 〕; Enter then commits exactly that preedit text without the 〔 〕 pairs; the harness ends with `ALL PASSED` and no `FAIL` line.
2. The input crate (`fluentim-input`, `InputMachine::preedit`) renders, in normal mode: a held judged segment (decision conditions not met, not forced by a period) as its judged surface inside 〔 〕, including a held word readable both as English and Japanese; a not-yet-judged part of the reading as hiragana inside 〔 〕; consecutive held or not-yet-judged parts as one 〔…〕 pair; a decided segment waiting for its right context, and everything up to a period, as its surface with no brackets; unresolved romaji at the end after the closing 〕; no brackets at all when nothing is held or unjudged. In candidate mode and edit mode the same rule applies to every part rendered outside the selected candidate and outside the edited romaji, and a pair never spans across them. Each rule is pinned by a unit test.
3. In normal mode with no unresolved romaji at the end, the preedit text equals the text `commit_all` (Enter) commits with 〔 inserted before and 〕 after each held/unjudged run, for every unit-test scene that checks a preedit.
4. 〔 and 〕 inserted by the display never appear in committed text (`take_commit`), in the commit log (left context sent to the judge), or in input-log events; unit tests type and flush scenes with held segments and assert this.
5. What flushes and when does not change: every existing test's expected committed text, flush trigger and log event is unchanged; existing tests change only expected preedit text and spans, and only where held or not-yet-judged parts now show their surface and 〔 〕. `cargo test --workspace` (devShell) passes with no failures.
6. The preedit limit keeps counting the bytes of the preedit text actually sent (brackets and surfaces included): no preedit text longer than `PREEDIT_MAX_BYTES` (4000) is ever returned, pinned by a unit test near the limit with held segments.
7. The display uses no new colour, highlight kind or window: 〔 〕 are part of the underlined pending span, the only highlight is still the leading candidate-mode target, and the harness format check accepts 〔 〕 and still rejects every other mark.
8. README.md and docs/walkthrough.md describe the new display (held and not-yet-judged parts in 〔 〕 with their commit form, waiting segments unchanged, brackets display-only) and no longer say pending segments are hiragana or that no mark characters are used; their walkthrough step for the preedit matches the harness scene.

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC2 | adjacency | criterion SC2 | "つなげて 1 組で囲う（推奨）": consecutive held/unjudged parts share one 〔…〕 pair |
| E2 | SC2 | empty | criterion SC2 | nothing held or unjudged → no brackets; empty preedit → nothing |
| E3 | SC2 | boundary | criterion SC2 | "外に出す（推奨）": unresolved romaji at the end goes after 〕 |
| E4 | SC2 | boundary | criterion SC2 | everything up to a period is decided → no brackets; held parts after the period are bracketed |
| E5 | SC6 | boundary | criterion SC6 | "送る文字列で数える（推奨）": the 4000-byte limit counts the sent preedit text including brackets and surfaces (Wayland input-method-unstable-v2 message limit) |
| E6 | SC3 | encoding | held-out | a judged surface that itself contains 〔 or 〕 (e.g. a symbol candidate) is committed exactly once as the engine gave it; only the display adds the outer pair. Pinned by a unit test with a mock judge returning such a surface |
| E7 | SC1 | none | dismissed | one scripted harness scene at a fixed configuration; its data shapes are covered by SC2–SC6 |
| E8 | SC4 | ordering | criterion SC4 | covered for every flush trigger already in the tests (judgment, period, Enter, Ctrl+K, moving keys, limit) |
| E9 | SC5 | none | dismissed | unchanged flush behaviour is a fixed baseline pinned by the existing tests |
| E10 | SC7 | none | dismissed | closed set of span kinds |
| E11 | SC8 | none | dismissed | doc content judged against SC2's rules |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC4 | put a display bracket into the application text, the left context or the input log | criterion SC4 | "〔〕は表示だけ（推奨）" |
| N2 | SC5 | change what flushes or when | criterion SC5 | "流れ方は変えない（推奨）"; the only allowed difference is the limit's byte count (E5) |
| N3 | SC7 | add colours, new highlight kinds or own windows | criterion SC7 | "自前の窓や色を使わない（推奨）" |
| N4 | SC1 | none | dismissed | the harness runs a private fcitx5 with temporary folders and touches no person's data |
| N5 | SC2 | none | dismissed | rendering rules affect only the display covered by N1–N3 |
| N6 | SC3 | none | dismissed | an equality check on test scenes |
| N7 | SC6 | none | dismissed | covered by N2 and E5 |
| N8 | SC8 | none | dismissed | docs describe the behaviour; privacy text in README is unchanged |

## Scope: in

- `InputMachine::preedit` / `render` in `crates/input/src/lib.rs`: show the commit form for held and not-yet-judged parts and wrap held/unjudged runs in 〔 〕, in all modes.
- Unit tests for SC2–SC6 and E6; update existing tests' expected preedit text and spans only.
- D-Bus harness scene for SC1 and the format check for SC7 (`crates/fcitx5/tests/dbus_harness.py`).
- README.md and docs/walkthrough.md text for the new display.

## Scope: out (vetoes)

- A config switch for the display — "切り替えなし。新しい表示だけ".
- Any change to flushing, judging, decision conditions, hold, stable_k or punctuation handling — "流れ方は変えない（推奨）".
- Colours, new highlight kinds, own windows — "自前の窓や色を使わない（推奨）".
- Carried from M001/M002: renaming `sweet-*` crates, the C ABI or `SWEET_*`; migration from the former name's folders; network, learning, user dictionary; CI.
- Cleaning up bare criterion ids in comments or the `import-log` doc comment (not requested this milestone).

## Constraints

- Linux / fcitx5; tools only in `nix develop`; the D-Bus harness needs the built package.
- Privacy invariants enforced by `scripts/check-privacy.sh` stay.
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`.

## Current state (brownfield only)

- **What exists**: fluentim 0.1.0 at main 08441d3. `InputMachine::render` (crates/input/src/lib.rs ~887–920) shows decided segments (and up to a period) as surface (`SpanKind::Decided`), held segments as hiragana (`SpanKind::Pending`) except held both-way words as surface, unjudged reading as hiragana, unresolved romaji as typed; flushing (`text_units`) emits judged segments as surface and the rest as hiragana. `enforce_limit` measures `preedit().text`. Workspace tests 313 passed / 4 ignored; harness 209 ok, ALL PASSED, with a format check that rejects marks.
- **Must not break**: flush behaviour, input log, privacy checks.
- **Doc-vs-code rulings**: none new (audit queue empty; README "対象の経路" stays accept-drift).
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- About 23 input test files assert preedit text; updating them must not touch committed-text expectations (SC5).
- Apps may wrap the preedit differently with full-width brackets; the walkthrough's manual checks observe it.

## Open questions

- none

## Corrections
