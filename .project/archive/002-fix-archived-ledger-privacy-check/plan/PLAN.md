# Plan — fluentim

<!-- Quick lane: written by the orchestrator (no planner agent). One wave, one task. -->

Project verify: `out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh`

## Config

- max_review_cycles: 3
- wave_budget: none
- review_panel: off
- finding_skeptics: off

## Wave 1 — allow archived verify ledgers in the privacy check

Goal: strict `scripts/check-privacy.sh` passes on a HEAD that tracks the active and archived verify ledgers, while every other tracked data file is still rejected.
Review depth: full

## Surface contract

### `scripts/check-privacy.sh` command — T001

Criteria: SC1, SC2, SC3
Entry: `nix develop -c bash scripts/check-privacy.sh` from the repository root (strict scope), and `nix develop -c bash scripts/tests/check-privacy-test.sh`
States: error — any `check-privacy: NG ...` line and `check-privacy: 失敗`, exit 1; success — every line `check-privacy: ok ...`, the `ok index:` line naming the active ledger path and the archived ledger shape, exit 0.
Walkthrough:
1. At the reviewed HEAD (which tracks `.project/build/verify-ledger.jsonl` and `.project/archive/001-rename-to-fluentim/build/verify-ledger.jsonl`) run the strict script in a clean checkout and read the `ok index:` line and exit 0.
2. Run the test script and read each SC2 case's result and the final `すべて期待どおり` line.
3. Run `bash scripts/check-provenance.sh` and read exit 0.

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T001 | AC1 |
| SC2 | T001 | AC2 |
| SC3 | T001 | AC3 |

## Dependency notes

- None: one task.
