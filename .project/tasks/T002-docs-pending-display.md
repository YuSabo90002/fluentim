---
id: T002
title: README と手順書に、保留中と未判定の部分を〔〕で囲って確定時の表記で出す表示を書く
wave: 1
deps: [T001]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - README.md
  - docs/walkthrough.md
---

# T002 — README と手順書に、保留中と未判定の部分を〔〕で囲って確定時の表記で出す表示を書く

## Context

T001 changed the preedit display: every part shows the form it would be committed as if everything flushed now; held segments (decision conditions not met) and the not-yet-judged reading are wrapped in 〔 〕, consecutive runs joined into one pair; decided segments waiting for their right context and everything up to a period stay as their surface without brackets; unresolved romaji at the end follows the 〕; the same rule applies in candidate and edit mode; the brackets are display-only (never committed, never in the left context or the input log); there is no config switch. The docs still say the opposite: README.md:20 「preedit は全区間に下線がつき、決定済みの文節は漢字かな交じり、保留中の文節はひらがなで出る（印の文字も色も使わない）。」 and docs/walkthrough.md:159 「preedit が全体に下線つきで出る。決定済みの文節は漢字かな交じり、保留中の文節はひらがなで出る。印の文字（`▽`・`▼`・`[ ]` など）も色もない。」 Read .project/intent/INTENT.md (SC8 and the display rules in SC2) and the landed code (`InputMachine::render` in crates/input/src/lib.rs) and harness (crates/fcitx5/tests/dbus_harness.py) before writing; take every rule from the code, not from this brief.

## Approach

- README.md: rewrite the preedit sentence of the 暗黙確定 bullet to describe the new display (commit form shown; held and not-yet-judged parts in 〔 〕, consecutive ones joined; waiting segments unchanged; romaji after 〕; display-only; no colour or own window). Check the rest of README for any sentence that says pending segments are hiragana, or that no mark characters are used, and fix it.
- docs/walkthrough.md: update step 159 and any other line describing pending segments as hiragana or banning marks; add to the manual check what the user should see (a held segment's kanji surface inside 〔 〕, Enter committing it without the brackets) and cite the harness checks whose labels start with `pending display:` in the 機械で確かめる部分 description.
- Keep Japanese style and everything else unchanged; add no former product name or external project name.

## Interface contract

- The D-Bus harness checks for the new display have labels beginning with the exact prefix `pending display:` in crates/fcitx5/tests/dbus_harness.py; T002's walkthrough cites that prefix.

## Intent coverage

- SC8

## Acceptance criteria

1. (SC8) README.md and docs/walkthrough.md describe the new display as in Context, matching the landed code.
2. Neither file says pending/held segments are shown as hiragana or that no mark characters are used.
3. docs/walkthrough.md cites the harness checks labelled `pending display:`.

## Verify

```bash
grep -q '〔' README.md && grep -q '〔' docs/walkthrough.md && grep -q 'pending display:' docs/walkthrough.md && grep -q 'pending display:' crates/fcitx5/tests/dbus_harness.py && ! grep -n -E '保留中の文節はひらがな|印の文字も色も使わない' README.md docs/walkthrough.md && ! git grep -n -i -e sekkai -e tacitype -- docs/walkthrough.md
```

Heavy: no

## Log

- 2026-12-04 — created by orchestrator (quick lane)
