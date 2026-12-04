# Synthesis

<!-- Quick lane: research and decide skipped (INTENT.md Lane: quick). Settled-only. -->

## Settled

- Lane — quick: research and decide skipped; no open questions (INTENT.md Lane, Open questions: none)
- Fix shape — extend the index-check exemption to the archived ledger shape `.project/archive/NNN-slug/build/verify-ledger.jsonl`, NNN three digits, slug lowercase letters/digits/hyphens; everything else stays rejected (INTENT.md Summary, SC2, E1–E4)
- Existing exemption — one readonly `INDEX_DATA_EXEMPT` exact-path compare in `scripts/check-privacy.sh` (line 134, used at 238, message at 245) from M001 T003 (evidence-codebase.md § Finding: The strict privacy check fails at the shipped HEAD)
- Test harness — `scripts/tests/check-privacy-test.sh` `run_case <name> <pass|fail> <marker> <mutate>` in throwaway git copies, strict scope (evidence-codebase.md § Map: Conventions; current file lines 209–216)
- Vetoes — all M001 vetoes carried; no comment cleanup; no whole-`.project/` exemption (INTENT.md Scope: out)

## For the planner

- **Wave-1 blockers**: none.
- **Walking skeleton**: T001 changes the exemption and its tests; the project Verify at ship runs the strict script on a HEAD that tracks both the active and the archived ledger.
- **Pitfalls → tasks**: shell `case` globs (`*`) also match `/`, so a glob like `.project/archive/*/build/verify-ledger.jsonl` would accept deeper paths — T001 must match with an anchored regular expression or equivalent exact parse (SC2 negative cases).

## User rulings

- none beyond INTENT.md

## Still unknown

- none
