# Synthesis

<!-- Quick lane: research and decide skipped (INTENT.md Lane: quick). Settled-only. -->

## Settled

- Lane — quick: no open questions (INTENT.md Lane, Open questions: none)
- Display rule — commit form for every part; held judged segments and not-yet-judged reading wrapped in 〔 〕, consecutive runs joined; decided-waiting segments and up-to-period unchanged; romaji tail outside; same rule in candidate and edit mode; no config switch (INTENT.md Summary, SC2, E1–E4, Scope: out)
- Commit form source — flushing already emits judged segments as their surface and the rest as hiragana via `text_units` (evidence-codebase.md § Map: Architecture; crates/input/src/lib.rs `text_units`, `render`)
- Limit — `enforce_limit` measures `preedit().text`, so brackets count automatically; the 4000 bytes come from the Wayland input-method-unstable-v2 message limit (INTENT.md E5)
- Flush behaviour — unchanged (INTENT.md SC5, N2)
- Harness — `crates/fcitx5/tests/dbus_harness.py` checks every `UpdateFormattedPreedit` against `MARKS` (which today includes 〔〕) and the span formats (evidence-codebase.md § Map: Maturity)

## For the planner

- **Wave-1 blockers**: none.
- **Walking skeleton**: T001 changes `render` and its tests and the harness; T002 updates README and the walkthrough to the landed harness scene.
- **Pitfalls → tasks**: updating ~23 test files must touch only preedit expectations, never commit text (T001, SC5); 〔〕 must be removed from the harness `MARKS` set but every other mark kept (T001, SC7).

## User rulings

- none beyond INTENT.md

## Still unknown

- none
